//! ResMUD: shared, programmable worlds on ikigai.
//!
//! The first playable build, as `docs/design/smallest-playable.md` designs it: one realm, the
//! text face, and one signed verb a player wrote. Almost all of it is NAMES: the atoms are Turtle
//! files under a realm directory, and every other resource is composed from them by a query, a
//! template, an alias or `urn:kernel:actions`. Code exists only where a composition cannot say
//! *no*:
//!
//! - [`edge`]: `go`, `take` and `drop`, each of which rewrites the atoms a move touches (one
//!   for `go`, two for `take` and `drop`) or refuses;
//! - the atoms of where things are (what a room contains, what a character carries), read
//!   by code because a file that is not there reads as an empty graph, on that file's own
//!   NotFound only, which no composition can say;
//! - [`runner`]: the verb runner, which checks a verb's signature, clamps it to its author's
//!   grant, validates the patch against the realm's shapes and writes it;
//! - [`query`]: one adapter, `urn:resmud:query`, that binds a NAME into a stored SPARQL query
//!   and answers its `?line` column as plain text. It is code because a named request cannot
//!   carry a SPARQL binding (see its docs); the map as built says so;
//! - [`refusal`]: what a player reads when a request is refused, one plain sentence, mapped
//!   at the edge because some refusals are the kernel's own and name resources by IRI
//!   ([`refusal_with_help`] for a door with a word for what you can do here);
//! - `sight`: what `look` and a name says, which is a refusal for anything the looker does not
//!   see, and the list of the realm's characters that what a character sees is built from;
//! - [`door`]: the first door, the `ikigai` REPL (`ikigai-engine`) opened for one player, which
//!   maps the player's words (`look`, `go east`, `polish lamp`) to REPL lines and shows every
//!   refusal as [`refusal`] of it;
//! - `home`: a host of several realms, which reads a realm's own atoms from whichever realm's
//!   directory holds the file, answers a thing's or a room's home realm from the realms' world
//!   lists, and will not open when a list and the directories disagree; and a character's place
//!   there, answered only where the realm of it admits her by its customs, so a character a
//!   realm refuses cannot act in it but to leave (D-17, D-19), which only an endpoint can say;
//! - `customs`: a thing's closure in a realm (what the realm's stored entailment says it is,
//!   in core terms) and that realm's customs over it, each run in a corridor confined to the
//!   graphs it names, which only an invocation can do; the same for a traveler, judged as a
//!   thing at a border;
//! - `sight`'s face: a thing's face in a realm, its label and description there, computed in
//!   such a corridor from the thing's closure and the realm's default face alone.
//!
//! Every ResMUD name lives under [`NAMESPACE`], and resolves through an [`ikigai_core`]
//! kernel built by [`kernel`], or by [`kernel_of`] for a world of several realms.
#![forbid(unsafe_code)]

mod customs;
pub mod door;
pub mod edge;
mod holding;
mod home;
mod plain;
pub mod query;
pub mod runner;
mod sight;
mod text;

pub use plain::{is_plain, refusal, refusal_with_help};

use std::path::{Path, PathBuf};
use std::sync::Arc;

use ikigai_core::{
    Alias, AliasTable, ArgSpec, Capability, DeclarationError, EndpointSpace, Error, Exact,
    Fallback, FixedArgument, Iri, Kernel, Level, Mount, Scope, Space, TopologyRule, UriTemplate,
    Verb,
};

pub use ikigai_core;

/// The URN prefix every ResMUD resource is named under, the type first: `urn:resmud:room:id:{room}`.
///
/// ```
/// assert!(resmud::NAMESPACE.ends_with(':'));
/// assert_eq!(format!("{}room:id:kitchen", resmud::NAMESPACE), "urn:resmud:room:id:kitchen");
/// ```
pub const NAMESPACE: &str = "urn:resmud:";

/// The core vocabulary's namespace (`rm:`), published by the `resmud-vocab` repository and
/// served at this IRI.
///
/// ```
/// assert_eq!(resmud::VOCABULARY, "https://iriref.org/resmud/core#");
/// ```
pub const VOCABULARY: &str = "https://iriref.org/resmud/core#";

/// The spatial vocabulary's namespace (`rms:`), from the same repository.
pub const SPACE_VOCABULARY: &str = "https://iriref.org/resmud/space#";

/// The namespace of the terms this build needs and `resmud-vocab` does not define yet
/// (`rml:`): `rml:grant`, `rml:key`, `rml:shapes`, `rml:allows` and `rml:pattern`. Clearly
/// local, under ResMUD's own URN, until a vocabulary change gives them a published home.
///
/// ```
/// assert_eq!(format!("{}grant", resmud::LOCAL_VOCABULARY), "urn:resmud:term:name:grant");
/// ```
pub const LOCAL_VOCABULARY: &str = "urn:resmud:term:name:";

/// The capability every player action (`go`, `take`, `drop`) requires.
pub const CAP_PLAY: &str = "urn:cap:resmud:play";

/// The capability running a verb a player wrote requires.
pub const CAP_VERB_RUN: &str = "urn:cap:resmud:verb:run";

/// The prefix of the grant tokens an author's verbs run under: `urn:cap:resmud:write:thing`
/// lets a verb rewrite things, and so on for each of [`WRITABLE_KINDS`]:
/// `urn:cap:resmud:write:content` lets it put a thing in a room (a room's contents atom)
/// without letting it rewrite the room itself.
pub const CAP_WRITE_PREFIX: &str = "urn:cap:resmud:write:";

/// The placeholder a verb's plan names the thing it is run on by: the runner fills it with
/// `urn:resmud:thing:id:{content}`.
pub const TARGET: &str = "urn:resmud:argument:name:target";

/// The kinds of atom a move or a verb may rewrite, each the name of the directory its files
/// live in: a thing, a character and a room (`thing/lamp.ttl`), a room's contents
/// (`content/kitchen.ttl`, named `urn:resmud:room:id:kitchen:content`) and what a character
/// carries (`carries/alice.ttl`, named `urn:resmud:character:id:alice:carries`). A thing's,
/// a room's and a room's contents' directories are the realm's own; a character's two,
/// `character/` and `carries/`, sit beside `realm/`, outside every realm, because a character
/// belongs to no realm (travel decision 1). Everything under `urn:resmud:realm:` and
/// `urn:resmud:author:` is sealed: changing what may exist, or who may write, is legislation,
/// not play.
pub const WRITABLE_KINDS: [&str; 5] = ["thing", "character", "room", "content", "carries"];

/// One hosted realm: its key (`first`), the directory that holds every realm and every
/// character (its base), and the realm's own directory under it.
///
/// A base holds `realm/{realm}/` for each realm's atoms, and beside `realm/` the two
/// directories of what belongs to no realm: `character/`, each character's atom, and
/// `carries/`, what each character carries (travel decision 1: a character belongs to no
/// realm, so leaving one is only a change of place). Both must exist: the realm serves them,
/// and a file mount whose directory is missing serves nothing. A base may also hold
/// `portal/`, the ways between realms, which belong to neither realm they join; a base
/// without it has no portals, and no border in it opens.
#[derive(Clone, Debug)]
pub struct Realm {
    id: String,
    base: PathBuf,
    root: PathBuf,
}

impl Realm {
    /// The realm `id`, opened at `base`: its atoms are the files under `base/realm/{id}`, and
    /// the characters' are under `base/character` and `base/carries`.
    ///
    /// ```
    /// let realm = resmud::Realm::new("first", "/tmp/world").unwrap();
    /// assert_eq!(realm.iri(), "urn:resmud:realm:id:first");
    /// assert_eq!(realm.root(), std::path::Path::new("/tmp/world/realm/first"));
    /// assert_eq!(realm.base(), std::path::Path::new("/tmp/world"));
    /// assert!(resmud::Realm::new("First Realm", "/tmp/world").is_err());
    /// ```
    pub fn new(id: &str, base: impl Into<PathBuf>) -> ikigai_core::Result<Realm> {
        if !is_key(id) {
            return Err(ikigai_core::Error::InvalidArgument {
                name: "realm".into(),
                detail: format!("`{id}` is not a realm key: use lowercase letters, digits and `-`"),
            });
        }
        let base = base.into();
        Ok(Realm {
            id: id.to_string(),
            root: base.join("realm").join(id),
            base,
        })
    }

    /// The realm's key.
    pub fn id(&self) -> &str {
        &self.id
    }

    /// The directory holding the realm's own atoms, `{base}/realm/{realm}`. A character's
    /// atoms are not here: they belong to no realm, and live beside `realm/` (see
    /// [`Realm::base`]).
    pub fn root(&self) -> &Path {
        &self.root
    }

    /// The directory the realm was opened at: it holds `realm/`, and beside it `character/`
    /// and `carries/`, the atoms of every character, which belong to no realm.
    pub fn base(&self) -> &Path {
        &self.base
    }

    /// The realm atom's name, `urn:resmud:realm:id:{realm}`.
    pub fn iri(&self) -> String {
        format!("urn:resmud:realm:id:{}", self.id)
    }

    /// The realm's shapes, `urn:resmud:realm:id:{realm}:shape`.
    pub fn shape_iri(&self) -> String {
        format!("urn:resmud:realm:id:{}:shape", self.id)
    }

    /// The realm's world list, `urn:resmud:realm:id:{realm}:world`: the names of its rooms,
    /// their contents, its things and the characters it has placed, one per line. In a host of
    /// several realms, a thing's or a room's home realm is the realm whose list names it.
    pub fn world_iri(&self) -> String {
        format!("urn:resmud:realm:id:{}:world", self.id)
    }

    /// The realm's own vocabulary, `urn:resmud:realm:id:{realm}:vocabulary`: its classes and
    /// properties, each a subclass or subproperty of a core term, so its entailment reaches
    /// core from them.
    pub fn vocabulary_iri(&self) -> String {
        format!("urn:resmud:realm:id:{}:vocabulary", self.id)
    }

    /// The realm's entailment, `urn:resmud:realm:id:{realm}:entailment`, which the realm atom
    /// names (`rml:entailment`): the stored CONSTRUCT its customs reason with.
    pub fn entailment_iri(&self) -> String {
        format!("urn:resmud:realm:id:{}:entailment", self.id)
    }

    /// The realm's default face, `urn:resmud:realm:id:{realm}:face` (`face.ttl`, sealed): how
    /// the realm shows a thing from elsewhere in its own terms, one entry per core class. A
    /// thing's face there (`urn:resmud:realm:id:{realm}:face:thing:id:{thing}`) is computed from
    /// the thing's closure in the realm and this atom, never from another face.
    pub fn face_iri(&self) -> String {
        format!("urn:resmud:realm:id:{}:face", self.id)
    }

    /// A file-system capability scope for `action` (`read`, `write`) on `rel` under the
    /// realm's directory (the whole directory when `rel` is empty). A character's atoms are
    /// not under it: [`Realm::base_scope`] names them.
    pub fn fs_scope(&self, action: &str, rel: &str) -> String {
        scope(action, &self.root, rel)
    }

    /// A file-system capability scope for `action` on `rel` under the realm's base, the twin
    /// of [`Realm::fs_scope`]: `base_scope("write", "character")` is writing every
    /// character's atom, which lives beside `realm/`.
    ///
    /// ```
    /// let realm = resmud::Realm::new("first", "/tmp/world").unwrap();
    /// assert_eq!(realm.base_scope("read", "carries"), "urn:cap:fs:read:/tmp/world/carries");
    /// assert_eq!(realm.fs_scope("read", "thing"), "urn:cap:fs:read:/tmp/world/realm/first/thing");
    /// ```
    pub fn base_scope(&self, action: &str, rel: &str) -> String {
        scope(action, &self.base, rel)
    }
}

/// `urn:cap:fs:{action}:{dir}/{rel}`, or the whole of `dir` when `rel` is empty.
fn scope(action: &str, dir: &Path, rel: &str) -> String {
    let dir = dir.to_string_lossy();
    let dir = dir.trim_end_matches('/');
    if rel.is_empty() {
        format!("urn:cap:fs:{action}:{dir}")
    } else {
        format!("urn:cap:fs:{action}:{dir}/{rel}")
    }
}

/// Whether `s` is a key: the last, named segment of a ResMUD name (`kitchen`, `lamp`,
/// `polish`). Lowercase ASCII letters, digits and `-`, starting with a letter or digit, at
/// most 64 characters.
///
/// ```
/// assert!(resmud::is_key("lamp"));
/// assert!(resmud::is_key("brass-lamp-2"));
/// assert!(!resmud::is_key("Lamp"));
/// assert!(!resmud::is_key("lamp!"));
/// assert!(!resmud::is_key(""));
/// assert!(!resmud::is_key("-lamp"));
/// ```
pub fn is_key(s: &str) -> bool {
    !s.is_empty()
        && s.len() <= 64
        && s.bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
        && !s.starts_with('-')
}

/// The six bearings of `rms:Direction`, in the order the vocabulary lists them.
pub const DIRECTIONS: [&str; 6] = ["north", "south", "east", "west", "up", "down"];

/// The name of the level the realm's internals run in.
fn level_iri(realm: &Realm) -> Iri {
    iri(&format!("urn:resmud:level:realm:id:{}", realm.id))
}

/// The name of the level a host of several realms runs in: one level for all of them, named
/// by their keys in host order.
fn host_level_iri(realms: &[Realm]) -> Iri {
    let keys: Vec<&str> = realms.iter().map(Realm::id).collect();
    iri(&format!("urn:resmud:level:realms:{}", keys.join(":")))
}

pub(crate) fn iri(s: &str) -> Iri {
    Iri::parse(s).unwrap_or_else(|e| panic!("`{s}` is a valid IRI by construction: {e}"))
}

fn template(s: &str) -> UriTemplate {
    UriTemplate::parse(s).unwrap_or_else(|e| panic!("`{s}` is a valid template: {e:?}"))
}

/// The realm's resource map: every name the design lists, as an alias table.
///
/// - **Atoms** are files, each reached by a Source-only view, so no caller can write an atom
///   by its public name: `urn:resmud:room:id:{room}` reads `room/{room}.ttl`. What a room
///   contains (`urn:resmud:room:id:{room}:content`, `content/{room}.ttl`) and what a
///   character carries are not in this table: they are read by code bound in
///   [`realm_space`], which answers an empty graph for a file that is not there.
/// - **Verb sources** (`:source`, `:signature`, `:author`) forward every verb, so a player
///   publishes a verb by writing them; nothing else about a verb is writable.
/// - **Compositions** are named requests onto `urn:resmud:query` (a stored query with one name
///   bound), `urn:iki:fn:compose` (a template), `urn:rdf:from-sexpr` (the plan) and
///   `urn:kernel:actions` (the manifold).
/// - **The realm's own resources** (its atom, its shapes, its world list, its vocabulary, its
///   entailment and its default face) each have the realm's own name
///   (`urn:resmud:realm:id:{realm}:world`), so a host of several realms names each realm's
///   apart.
pub fn resource_map(realm: &Realm) -> Result<AliasTable, DeclarationError> {
    map_of(std::slice::from_ref(realm))
}

/// The resource map of a host of `realms`. Every name but the realms' own resources is the
/// same for one realm as for several. With one, its files are the realm directory's own
/// (`urn:file:shape.ttl`), and `urn:resmud:world` and `urn:resmud:affordance` are that
/// realm's, as they always were. With several, each realm's resources are files in its own
/// directory (`urn:file:realm/{realm}/shape.ttl`), and those two names, which mean one realm,
/// are not served as any one realm's. Nor are a verb's own names (`…:source`, `…:signature`,
/// `…:author`, `…:plan`): a verb a player wrote is not run, published or read in a world of
/// several realms, and those names reach the runner's refusal instead.
fn map_of(realms: &[Realm]) -> Result<AliasTable, DeclarationError> {
    let one = match realms {
        [one] => Some(one),
        _ => None,
    };
    let view = |from: &str, to: &str| TopologyRule::named_template(from, to).verb(Verb::Source);
    let file = |from: &str, to: &str| TopologyRule::named_request(from, to).verb(Verb::Source);
    // A question about one atom reads only that atom, so it hangs from that atom's thread
    // alone; no question the game asks reads the whole world, so a move cuts only the threads
    // of the atoms it rewrote.
    let ask = |from: &str, name: &str, subject: &str| {
        TopologyRule::named_template(from, "urn:resmud:query")
            .verb(Verb::Source)
            .fixing(FixedArgument::reference(
                "query",
                iri(&format!("urn:resmud:query:id:{name}")),
            ))
            .fixing(FixedArgument::reference_template(
                "subject",
                template(subject),
            ))
    };
    let query_atom = |from: &str, name: &str, subject: &str| {
        ask(from, name, subject)
            .fixing(FixedArgument::reference_template("atom", template(subject)))
    };
    // A question about one atom that is not the subject's own (a room's contents atom).
    let query_in = |from: &str, name: &str, subject: &str, atom: &str| {
        ask(from, name, subject).fixing(FixedArgument::reference_template("atom", template(atom)))
    };
    // A question over a list of graphs that another composition answers.
    let query_over = |from: &str, name: &str, subject: &str, graphs: &str| {
        ask(from, name, subject)
            .fixing(FixedArgument::reference_template("graph", template(graphs)))
    };
    // Each realm's own resources, by its own names. Its entailment names the one stored
    // reasoning query every realm in this build shares (D-06), so the realm atom says which
    // reasoning it uses and a realm that wants another names another query.
    let mut rules = Vec::new();
    for realm in realms {
        let at = |name: &str| match one {
            Some(_) => format!("urn:file:{name}"),
            None => format!("urn:file:realm/{}/{name}", realm.id),
        };
        rules.push(file(&realm.iri(), &at("realm.ttl")));
        rules.push(file(&realm.shape_iri(), &at("shape.ttl")));
        if one.is_some() {
            rules.push(file("urn:resmud:world", "urn:file:world.txt"));
        }
        rules.push(file(&realm.world_iri(), &at("world.txt")));
        rules.push(file(&realm.vocabulary_iri(), &at("vocabulary.ttl")));
        rules.push(file(&realm.face_iri(), &at("face.ttl")));
        rules.push(file(
            &realm.entailment_iri(),
            "urn:resmud:query:id:entailment",
        ));
    }
    // A verb as published: its source, its signature graph and its author's key, and its
    // plan, the source compiled to a graph by ikigai-sexpr's transreptor. Only in a host of
    // one realm: in a host of several, a verb a player wrote is not run, published or read,
    // and these names reach the runner's refusal (`runner::several_realms`) instead.
    if one.is_some() {
        rules.extend([
            TopologyRule::named_template(
                "urn:resmud:verb:id:{verb}:source",
                "urn:file:verb/{verb}.sexpr",
            ),
            TopologyRule::named_template(
                "urn:resmud:verb:id:{verb}:signature",
                "urn:file:verb/{verb}.sig.ttl",
            ),
            TopologyRule::named_template(
                "urn:resmud:verb:id:{verb}:author",
                "urn:file:verb/{verb}.author.txt",
            ),
            TopologyRule::named_template("urn:resmud:verb:id:{verb}:plan", "urn:rdf:from-sexpr")
                .verb(Verb::Source)
                .fixing(FixedArgument::reference_template(
                    "content",
                    template("urn:resmud:verb:id:{verb}:source"),
                )),
        ]);
    }
    rules.extend([
        // The atoms.
        view("urn:resmud:room:id:{room}", "urn:file:room/{room}.ttl"),
        view("urn:resmud:thing:id:{thing}", "urn:file:thing/{thing}.ttl"),
        view(
            "urn:resmud:character:id:{character}",
            "urn:file:character/{character}.ttl",
        ),
        // A portal: one way between two realms, beside `realm/` because it belongs to
        // neither. Source-only, like every atom, and written by the operator alone: no
        // player holds a grant to write `portal/`, and the verb runner seals every name
        // under `urn:resmud:portal:` (decisions 4 to 7 of the travel design stay open).
        view(
            "urn:resmud:portal:id:{portal}",
            "urn:file:portal/{portal}.ttl",
        ),
        // Where things are (what each room contains, what each character carries) is not a
        // view here: `holding` reads those files, and answers an empty graph for a file that
        // is not there (see `realm_space`).
        view(
            "urn:resmud:author:id:{author}",
            "urn:file:author/{author}.ttl",
        ),
        view(
            "urn:resmud:author:id:{author}:key",
            "urn:file:author/{author}.pub.pem",
        ),
        // Questions about the world, each a stored query with one name bound.
        query_atom(
            "urn:resmud:character:id:{character}:place",
            "place",
            "urn:resmud:character:id:{character}",
        ),
        // What a character carries: the carries atom, the atoms of the things it lists and
        // each thing's customs in the realm she is in, never the world.
        query_in(
            "urn:resmud:character:id:{character}:carries:graph",
            "carries-graph",
            "urn:resmud:character:id:{character}",
            "urn:resmud:character:id:{character}:carries",
        )
        .fixing(FixedArgument::reference_template(
            "realm",
            template("urn:resmud:character:id:{character}:realm"),
        )),
        // One sentence per thing the realm she is in admits, by label then by name, joined
        // into one line (D-07).
        query_over(
            "urn:resmud:character:id:{character}:inventory",
            "inventory",
            "urn:resmud:character:id:{character}",
            "urn:resmud:character:id:{character}:carries:graph",
        )
        .fixing(FixedArgument::reference_template(
            "realm",
            template("urn:resmud:character:id:{character}:realm"),
        ))
        .fixing(FixedArgument::value("separator", " ")),
        query_atom(
            "urn:resmud:character:id:{character}:description",
            "description",
            "urn:resmud:character:id:{character}",
        ),
        // The graphs what a character sees is read from: its own place's contents atom, what
        // it carries, and the atom of every character of the realm (a character's place is
        // said by its own atom alone, so who is here is a question over all of them).
        TopologyRule::named_template(
            "urn:resmud:character:id:{character}:sees:graph",
            "urn:iki:fn:compose",
        )
        .verb(Verb::Source)
        .fixing(FixedArgument::value(
            "src",
            "urn:resmud:template:id:sees-graph",
        ))
        .fixing(FixedArgument::capture("character", "character"))
        .fixing(FixedArgument::reference_template(
            "room",
            template("urn:resmud:character:id:{character}:place"),
        )),
        // What a character can see: its room, what is in it, who is there and what it carries,
        // one name per line. The one resource `look` and a name reads, so a corridor can rebind
        // or extend it for one character (remote viewing) without changing the realm's rule.
        query_over(
            "urn:resmud:character:id:{character}:sees",
            "sees",
            "urn:resmud:character:id:{character}",
            "urn:resmud:character:id:{character}:sees:graph",
        ),
        // Look at one name: its description, if the character sees it and, for a thing, the
        // realm she is in admits it (`sight`).
        TopologyRule::named_template(
            "urn:resmud:character:id:{character}:look:name:{name}",
            "urn:resmud:seen",
        )
        .verb(Verb::Source)
        .fixing(FixedArgument::capture("name", "name"))
        .fixing(FixedArgument::reference_template(
            "sees",
            template("urn:resmud:character:id:{character}:sees"),
        ))
        .fixing(FixedArgument::reference_template(
            "realm",
            template("urn:resmud:character:id:{character}:realm"),
        )),
        query_atom(
            "urn:resmud:room:id:{room}:description",
            "description",
            "urn:resmud:room:id:{room}",
        ),
        // What a room holds: the contents atom, the atoms of the things it lists and each
        // thing's customs in the room's own realm, never the world.
        query_in(
            "urn:resmud:room:id:{room}:content:graph",
            "content-graph",
            "urn:resmud:room:id:{room}",
            "urn:resmud:room:id:{room}:content",
        )
        .fixing(FixedArgument::reference_template(
            "realm",
            template("urn:resmud:room:id:{room}:realm"),
        )),
        // One sentence per thing the room's realm admits (D-07).
        query_over(
            "urn:resmud:room:id:{room}:content:line",
            "content",
            "urn:resmud:room:id:{room}",
            "urn:resmud:room:id:{room}:content:graph",
        )
        .fixing(FixedArgument::reference_template(
            "realm",
            template("urn:resmud:room:id:{room}:realm"),
        ))
        .fixing(FixedArgument::value("separator", " ")),
        // One row per exit, by bearing then by name, joined into one sentence.
        query_atom(
            "urn:resmud:room:id:{room}:exit",
            "exit",
            "urn:resmud:room:id:{room}",
        )
        .fixing(FixedArgument::value("separator", ", ")),
        query_atom(
            "urn:resmud:thing:id:{thing}:description",
            "description",
            "urn:resmud:thing:id:{thing}",
        ),
        // The room text: a template filled with the room's three sentences.
        TopologyRule::named_template("urn:resmud:view:room:id:{room}", "urn:iki:fn:compose")
            .verb(Verb::Source)
            .fixing(FixedArgument::value("src", "urn:resmud:template:id:room"))
            .fixing(FixedArgument::capture("room", "room")),
        // Look, for one character: the room text of its place, then what it carries. The
        // place is a REFERENCE, which the kernel settles to the place's answer (the room's
        // key), so the template names the room it is in without any code reading it.
        TopologyRule::named_template(
            "urn:resmud:character:id:{character}:look",
            "urn:iki:fn:compose",
        )
        .verb(Verb::Source)
        .fixing(FixedArgument::value("src", "urn:resmud:template:id:look"))
        .fixing(FixedArgument::capture("character", "character"))
        .fixing(FixedArgument::reference_template(
            "room",
            template("urn:resmud:character:id:{character}:place"),
        )),
        // The caller's manifold, as a graph: urn:kernel:actions under the caller's capability.
        TopologyRule::named_request("urn:resmud:manifold", "urn:kernel:actions")
            .verb(Verb::Source)
            .input(
                ArgSpec::new("as")
                    .summary("the manifold's face; Turtle, so a query can read it")
                    .one_of(["text/turtle", "text/plain"])
                    .default_value("text/turtle"),
            ),
    ]);
    // What can I do here: the realm's allowed actions that the caller's manifold offers.
    if let Some(realm) = one {
        rules.push(
            TopologyRule::named_request("urn:resmud:affordance", "urn:resmud:query")
                .verb(Verb::Source)
                .fixing(FixedArgument::reference(
                    "query",
                    iri("urn:resmud:query:id:affordance"),
                ))
                .fixing(FixedArgument::value(
                    "graph",
                    format!("urn:resmud:manifold {}", realm.iri()),
                ))
                .fixing(FixedArgument::value("subject", realm.iri())),
        );
    }
    rules
        .into_iter()
        .try_fold(AliasTable::new(), |table, rule| table.with_rule(rule))
}

/// The realm as a space: the resource map over the realm's code and its atoms, inside a
/// [`Level`] under `urn:resmud:`, so the files (`urn:file:*`) are reachable only from the
/// realm's own endpoints and views, never by a caller.
pub fn realm_space(realm: &Realm) -> Result<Arc<dyn Space>, DeclarationError> {
    host_space(std::slice::from_ref(realm))
}

/// A host of `realms` as a space: [`realm_space`] for one, and for several the same names
/// over every realm's atoms at once, in one [`Level`]. `realms` is not empty, and every realm
/// in it is opened at the same base ([`kernel_of`] checks both).
fn host_space(realms: &[Realm]) -> Result<Arc<dyn Space>, DeclarationError> {
    let first = &realms[0];
    let one = realms.len() == 1;
    let keys: Vec<String> = realms.iter().map(|realm| realm.id.clone()).collect();
    // One move at a time in this world: the moves and the verb runner share one turn.
    let turn = edge::Turn::default();
    let mut code = EndpointSpace::new()
        .bind(template("urn:resmud:query:id:{query}"), text::queries())
        .bind(
            template("urn:resmud:template:id:{template}"),
            text::templates(),
        )
        .bind(
            template("urn:resmud:vocabulary:id:{vocabulary}"),
            text::vocabularies(),
        )
        .bind(Exact::new("urn:resmud:query"), query::binder())
        .bind(Exact::new("urn:resmud:seen"), sight::seen())
        .bind(
            Exact::new("urn:resmud:world:character"),
            sight::characters(keys.clone()),
        )
        .bind(
            Exact::new("urn:resmud:verb:name:go"),
            edge::go(turn.clone()),
        )
        .bind(
            Exact::new("urn:resmud:verb:name:take"),
            edge::take(turn.clone()),
        )
        .bind(
            Exact::new("urn:resmud:verb:name:drop"),
            edge::drop(turn.clone()),
        );
    // The verb runner checks a verb against one realm's shapes and writes into one realm's
    // directories, so it runs only in a host of one realm. In a host of several, a refusal
    // answers in its place, and at every name of a verb's own (the resource map has none
    // there), before anything is read or written, so no verb can write into the wrong realm
    // (`runner::several_realms` says why).
    code = code.bind(
        template("urn:resmud:verb:id:{verb}"),
        if one {
            runner::runner(first.clone(), turn)
        } else {
            runner::several_realms()
        },
    );
    // Where things are: what each room contains, and what each character carries, each an
    // atom of its own, so a move rewrites only the two it touches. A file that is not there
    // reads as empty, on its own NotFound only (`holding`). Tried before the resource map,
    // whose room and character views (`urn:resmud:room:id:{room}`) would otherwise take
    // `kitchen:content` as a room's key.
    let holding = EndpointSpace::new()
        .bind(
            template("urn:resmud:room:id:{room}:content"),
            holding::holding("content", "room"),
        )
        .bind(
            template("urn:resmud:character:id:{character}:carries"),
            holding::holding("carries", "character"),
        );
    // A thing's or a room's home realm, the realm a character is in, the closure and customs
    // in a realm of a thing, and of a character judged as a thing (the traveler at a border),
    // and a thing's face in a realm. Tried before the resource map, for the same reason: its
    // thing and room views would otherwise take `blaster:realm` as a thing's key.
    let mut realm_names = EndpointSpace::new()
        .bind(
            template("urn:resmud:thing:id:{thing}:realm"),
            home::home("thing", keys.clone()),
        )
        .bind(
            template("urn:resmud:room:id:{room}:realm"),
            home::home("room", keys.clone()),
        )
        .bind(
            template("urn:resmud:character:id:{character}:realm"),
            home::current(keys.clone()),
        );
    // Where a character is, in a host of several realms: her place, answered only where the
    // realm of it admits her (D-17), so a character a realm refuses cannot act in it however
    // she came to stand there, but to leave: `go` does not read this name (D-19, see
    // `edge::standing`). A host of one realm keeps the composition, and judges no character
    // where she stands.
    if !one {
        realm_names = realm_names.bind(
            template("urn:resmud:character:id:{character}:place"),
            home::place(),
        );
    }
    realm_names = realm_names.bind(
        template("urn:resmud:realm:id:{realm}:face:thing:id:{thing}"),
        sight::face(keys.clone()),
    );
    realm_names = realm_names.bind(
        template("urn:resmud:realm:id:{realm}:listing:thing:id:{thing}"),
        customs::listing(keys.clone()),
    );
    for kind in customs::JUDGED {
        realm_names = realm_names
            .bind(
                template(&format!(
                    "urn:resmud:realm:id:{{realm}}:closure:{kind}:id:{{{kind}}}"
                )),
                customs::closure(keys.clone(), kind),
            )
            .bind(
                template(&format!(
                    "urn:resmud:realm:id:{{realm}}:customs:{kind}:id:{{{kind}}}"
                )),
                customs::customs(keys.clone(), kind),
            );
    }
    // A character's atoms belong to no realm (travel decision 1): they live beside `realm/`,
    // in `character/` and `carries/`, so leaving a realm is only a change of place. They keep
    // the names the edges, `holding` and the runner have always used for them
    // (`urn:file:character/{c}.ttl`, `urn:file:carries/{c}.ttl`), each a file mount jailed to
    // its own directory, tried before the realm's own files. Inside the realm's `Level`, like
    // those, so no caller outside the realm reaches them by these names.
    let characters = EndpointSpace::new()
        .bind(
            template("urn:file:character/{path}"),
            ikigai_fs::FileEndpoint::new(first.base().join("character")).cacheable(),
        )
        .bind(
            template("urn:file:carries/{path}"),
            ikigai_fs::FileEndpoint::new(first.base().join("carries")).cacheable(),
        )
        // The portals, beside `realm/` too: each joins two realms and belongs to neither.
        // Read only by `go`'s border, through the portal's Source-only name; inside the
        // `Level`, so no caller reaches the files, and no player's capability writes them.
        .bind(
            template("urn:file:portal/{path}"),
            ikigai_fs::FileEndpoint::new(first.base().join("portal")).cacheable(),
        )
        // The directory itself, so its listing (every carries atom there is) can be read:
        // the held check asks whether any character carries a thing (`holding::atoms`).
        .bind(
            Directory("carries"),
            ikigai_fs::FileEndpoint::new(first.base()),
        );
    // The realm's own files: for one realm, its directory, as always. For several, a realm's
    // own atoms (`urn:file:room/{room}.ttl`, and so on) are read from whichever realm's
    // directory holds the file (`home::union`), and each realm's own resources from its own
    // directory, by a name that says which (`urn:file:realm/{realm}/shape.ttl`).
    let atoms: Arc<dyn Space> = if one {
        Arc::new(ikigai_fs::cacheable_space(first.root()))
    } else {
        let mut files = EndpointSpace::new();
        for dir in home::DIRECTORIES {
            files = files.bind(
                template(&format!("urn:file:{dir}/{{path}}")),
                home::union(dir, keys.clone()),
            );
        }
        for realm in realms {
            files = files.bind(
                template(&format!("urn:file:realm/{}/{{path}}", realm.id)),
                ikigai_fs::FileEndpoint::new(realm.root()).cacheable(),
            );
        }
        Arc::new(files)
    };
    let inner = Fallback::new(vec![
        Arc::new(holding),
        Arc::new(realm_names),
        Arc::new(Alias::new(Arc::new(map_of(realms)?), Arc::new(code))),
        Arc::new(characters),
        atoms,
    ]);
    let level = if one {
        level_iri(first)
    } else {
        host_level_iri(realms)
    };
    Ok(Arc::new(Mount::new(
        NAMESPACE,
        Arc::new(Level::new(level, Arc::new(inner))),
    )))
}

/// One directory beside `realm/`, named by itself: `urn:file:carries` is the directory
/// `carries/`, whose listing names every carries atom there is. The template
/// `urn:file:carries/{path}` cannot name it (a template's capture is never empty), and the
/// realm's own `urn:file:{path}` would look for it under the realm's directory, where it is
/// not. It matches that one name and binds `path` to the directory's, for a file endpoint at
/// the base. Code, because no grammar in core binds a fixed value to a name it matches.
struct Directory(&'static str);

impl ikigai_core::Grammar for Directory {
    fn match_iri(&self, iri: &Iri) -> Option<ikigai_core::Bindings> {
        (iri.as_str().strip_prefix("urn:file:") == Some(self.0)).then(|| {
            let mut bindings = ikigai_core::Bindings::new();
            bindings.insert("path", self.0);
            bindings
        })
    }

    fn pattern(&self) -> String {
        format!("urn:file:{}", self.0)
    }
}

/// The published modules the realm composes with, at their conventional names:
/// `urn:sparql:*`, `urn:rdf:*` (and `urn:rdf:from-sexpr`), `urn:sign:*` and `urn:iki:fn:*`.
pub fn modules() -> Vec<Arc<dyn Space>> {
    vec![
        Arc::new(ikigai_sparql::space()),
        Arc::new(ikigai_sexpr::space()),
        Arc::new(ikigai_rdf::space()),
        Arc::new(ikigai_sign::space()),
        Arc::new(ikigai_fn::space()),
    ]
}

/// A kernel hosting `realm`, with `extra` spaces after it (a host's own names, such as a
/// player's key), and the Meta renderer every ikigai host uses.
pub fn kernel(realm: &Realm, extra: Vec<Arc<dyn Space>>) -> Result<Kernel, DeclarationError> {
    let mut spaces = vec![realm_space(realm)?];
    spaces.extend(modules());
    spaces.extend(extra);
    Ok(Kernel::with_meta_renderer(
        Arc::new(Fallback::new(spaces)),
        Arc::new(ikigai_vocab::TurtleRenderer),
    ))
}

/// A kernel hosting every realm in `realms` at once, with `extra` spaces after it, as
/// [`kernel`] hosts one: one [`Level`], one resource map, the same names. A host of one realm
/// is [`kernel`]'s exactly.
///
/// In a host of several, a realm's own resources (its atom, shapes, world list, vocabulary,
/// entailment and default face) are named by realm (`urn:resmud:realm:id:{realm}:shape`), and
/// every other atom (`urn:resmud:room:id:{room}`, `urn:resmud:thing:id:{thing}`) is read from
/// whichever realm's directory holds its file, in host order. A thing's or a room's home realm
/// is the realm whose world list names it (`urn:resmud:thing:id:{thing}:realm`).
///
/// It refuses to open, with `InvalidArgument` in plain words, when `realms` is empty, when
/// two realms are opened at different bases or share a key, when two realms hold a room or
/// thing of the same key, or when a realm's world list disagrees with the directories: it
/// names a room or thing whose file is not in that realm's directory, or one another realm
/// holds, or a realm holds a thing no list names, or a room's contents in a realm that does not
/// hold the room. Those are read once, here; nothing in play writes a world list in a host of
/// several realms, so they hold for as long as it runs.
///
/// **Legislation is read when the host starts.** A realm's atom, shapes, vocabulary and face,
/// and the portals, are written only by the operator, outside the kernel, and their reads are
/// kept until a write through the kernel cuts them, which none ever makes. So changing them
/// means restarting the host: a portal un-accepted while it runs stays open until then (WR-05 of
/// the phase 4 review, decision 8 of docs/design/travel.md, open).
///
/// ```
/// let base = tempfile::tempdir().unwrap();
/// let first = resmud::Realm::new("first", base.path()).unwrap();
/// let elsewhere = tempfile::tempdir().unwrap();
/// let forge = resmud::Realm::new("forge", elsewhere.path()).unwrap();
/// assert!(resmud::kernel_of(&[], vec![]).is_err());
/// assert!(resmud::kernel_of(&[first, forge], vec![]).is_err());
/// ```
pub fn kernel_of(realms: &[Realm], extra: Vec<Arc<dyn Space>>) -> ikigai_core::Result<Kernel> {
    home::check(realms)?;
    let mut spaces = vec![host_space(realms).map_err(|e| Error::InvalidArgument {
        name: "realm".into(),
        detail: format!("the realms' names cannot be declared: {e}"),
    })?];
    spaces.extend(modules());
    spaces.extend(extra);
    Ok(Kernel::with_meta_renderer(
        Arc::new(Fallback::new(spaces)),
        Arc::new(ikigai_vocab::TurtleRenderer),
    ))
}

/// The name of character `key`, `urn:resmud:character:id:{key}`, which is also the
/// principal a player playing it acts as.
pub fn character_iri(key: &str) -> String {
    format!("urn:resmud:character:id:{key}")
}

/// The personal corridor of the player playing `character`: `urn:resmud:look` there means
/// *here, for me*, the look of that character, and `urn:resmud:look:name:{name}` means the
/// thing, room or character of that name, if that character sees it. A door that authenticates
/// a player injects it on every request (`Kernel::issue_in`).
pub fn corridor(character: &str) -> Scope {
    let table = AliasTable::new()
        .exact_at_root(
            "urn:resmud:look",
            format!("{}:look", character_iri(character)),
        )
        .prefix_at_root(
            "urn:resmud:look:name:",
            format!("{}:look:name:", character_iri(character)),
        );
    Scope::empty().with_named(
        iri(&format!("urn:resmud:corridor:character:id:{character}")),
        Arc::new(Alias::new(Arc::new(table), Arc::new(EndpointSpace::new()))),
    )
}

/// The capability a player playing `character` in `realm` holds: the principal (the
/// character's own name), play and verb running, signing (to publish a verb), reading the
/// realm, every character's atoms (what a character sees reads who else is here) and the
/// portals beside `realm/` (a crossing reads them under the traveler's own capability), and
/// writing the atoms a move or a verb may rewrite. Writing the realm's shapes, its realm atom,
/// its authors and any portal is not in it: no player holds that.
///
/// A player may write the whole of `character/` and `carries/`, beside `realm/`, so that a
/// verb it runs can create a new character there (a verb writes no more than its caller
/// holds). What keeps it from rewriting another character's existing atoms is not this
/// capability but the verb runner, which creates such an atom only if it does not exist yet
/// and rewrites one only for that character's own player; the moves write only the mover's
/// own.
pub fn player(realm: &Realm, character: &str) -> Capability {
    let mut scopes = vec![
        CAP_PLAY.to_string(),
        CAP_VERB_RUN.to_string(),
        ikigai_sign::CAP_SIGN.to_string(),
        realm.fs_scope("read", ""),
        realm.base_scope("read", "character"),
        realm.base_scope("read", "carries"),
        realm.base_scope("read", "portal"),
        realm.fs_scope("write", "verb"),
        realm.fs_scope("write", "world.txt"),
    ];
    for kind in WRITABLE_KINDS {
        scopes.push(format!("{CAP_WRITE_PREFIX}{kind}"));
        // A character's two kinds live beside `realm/`; every other kind is the realm's own.
        scopes.push(match kind {
            "character" | "carries" => realm.base_scope("write", kind),
            _ => realm.fs_scope("write", kind),
        });
    }
    Capability::scoped(scopes)
        .with_principal(&character_iri(character))
        .expect("a character's name is a well-formed principal")
}

/// The capability a player playing `character` holds in a host of `realms`, as [`player`]
/// holds in one: the principal, play and verb running, signing, reading every hosted realm's
/// directory, every character's atoms and the portals, and writing the atoms a move rewrites: each realm's
/// things, rooms and rooms' contents, and beside `realm/` the characters and what they carry.
///
/// It writes no realm's world list, shapes, realm atom or vocabulary, no portal, and no verb: nothing in
/// play writes a world list in a host of several realms (the verb runner, the one writer that
/// registers what it creates, runs only in a host of one), and a list that changed under a
/// running host could not be checked against the directories again ([`kernel_of`] checks them
/// once, when it opens).
pub fn player_of(realms: &[Realm], character: &str) -> Capability {
    let mut scopes = vec![
        CAP_PLAY.to_string(),
        CAP_VERB_RUN.to_string(),
        ikigai_sign::CAP_SIGN.to_string(),
    ];
    if let Some(first) = realms.first() {
        scopes.push(first.base_scope("read", "character"));
        scopes.push(first.base_scope("read", "carries"));
        scopes.push(first.base_scope("read", "portal"));
    }
    for realm in realms {
        scopes.push(realm.fs_scope("read", ""));
    }
    for kind in WRITABLE_KINDS {
        scopes.push(format!("{CAP_WRITE_PREFIX}{kind}"));
        match kind {
            // A character's two kinds live beside `realm/`, outside every realm.
            "character" | "carries" => {
                if let Some(first) = realms.first() {
                    scopes.push(first.base_scope("write", kind));
                }
            }
            _ => {
                for realm in realms {
                    scopes.push(realm.fs_scope("write", kind));
                }
            }
        }
    }
    Capability::scoped(scopes)
        .with_principal(&character_iri(character))
        .expect("a character's name is a well-formed principal")
}
