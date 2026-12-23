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
//!   refusal as [`refusal`] of it.
//!
//! Every ResMUD name lives under [`NAMESPACE`], and resolves through an [`ikigai_core`]
//! kernel built by [`kernel`].
#![forbid(unsafe_code)]

pub mod door;
pub mod edge;
mod holding;
mod plain;
pub mod query;
pub mod runner;
mod sight;
mod text;

pub use plain::{is_plain, refusal, refusal_with_help};

use std::path::{Path, PathBuf};
use std::sync::Arc;

use ikigai_core::{
    Alias, AliasTable, ArgSpec, Capability, DeclarationError, EndpointSpace, Exact, Fallback,
    FixedArgument, Iri, Kernel, Level, Mount, Scope, Space, TopologyRule, UriTemplate, Verb,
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
/// and a file mount whose directory is missing serves nothing.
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
pub fn resource_map(realm: &Realm) -> Result<AliasTable, DeclarationError> {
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
    let rules = [
        // The atoms.
        file(&realm.iri(), "urn:file:realm.ttl"),
        file(&realm.shape_iri(), "urn:file:shape.ttl"),
        file("urn:resmud:world", "urn:file:world.txt"),
        view("urn:resmud:room:id:{room}", "urn:file:room/{room}.ttl"),
        view("urn:resmud:thing:id:{thing}", "urn:file:thing/{thing}.ttl"),
        view(
            "urn:resmud:character:id:{character}",
            "urn:file:character/{character}.ttl",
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
        // A verb as published: its source, its signature graph and its author's key.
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
        // The plan: the source, compiled to a graph by ikigai-sexpr's transreptor.
        TopologyRule::named_template("urn:resmud:verb:id:{verb}:plan", "urn:rdf:from-sexpr")
            .verb(Verb::Source)
            .fixing(FixedArgument::reference_template(
                "content",
                template("urn:resmud:verb:id:{verb}:source"),
            )),
        // Questions about the world, each a stored query with one name bound.
        query_atom(
            "urn:resmud:character:id:{character}:place",
            "place",
            "urn:resmud:character:id:{character}",
        ),
        // What a character carries: the carries atom and the atoms of the things it lists,
        // never the world.
        query_in(
            "urn:resmud:character:id:{character}:carries:graph",
            "carries-graph",
            "urn:resmud:character:id:{character}",
            "urn:resmud:character:id:{character}:carries",
        ),
        // One sentence per thing, by label then by name, joined into one line.
        query_over(
            "urn:resmud:character:id:{character}:inventory",
            "inventory",
            "urn:resmud:character:id:{character}",
            "urn:resmud:character:id:{character}:carries:graph",
        )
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
        // Look at one name: its description, if the character sees it (`sight`).
        TopologyRule::named_template(
            "urn:resmud:character:id:{character}:look:name:{name}",
            "urn:resmud:seen",
        )
        .verb(Verb::Source)
        .fixing(FixedArgument::capture("name", "name"))
        .fixing(FixedArgument::reference_template(
            "sees",
            template("urn:resmud:character:id:{character}:sees"),
        )),
        query_atom(
            "urn:resmud:room:id:{room}:description",
            "description",
            "urn:resmud:room:id:{room}",
        ),
        // What a room holds: the contents atom and the atoms of the things it lists, never
        // the world.
        query_in(
            "urn:resmud:room:id:{room}:content:graph",
            "content-graph",
            "urn:resmud:room:id:{room}",
            "urn:resmud:room:id:{room}:content",
        ),
        query_over(
            "urn:resmud:room:id:{room}:content:line",
            "content",
            "urn:resmud:room:id:{room}",
            "urn:resmud:room:id:{room}:content:graph",
        )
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
        // What can I do here: the realm's allowed actions that the caller's manifold offers.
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
    ];
    rules
        .into_iter()
        .try_fold(AliasTable::new(), |table, rule| table.with_rule(rule))
}

/// The realm as a space: the resource map over the realm's code and its atoms, inside a
/// [`Level`] under `urn:resmud:`, so the files (`urn:file:*`) are reachable only from the
/// realm's own endpoints and views, never by a caller.
pub fn realm_space(realm: &Realm) -> Result<Arc<dyn Space>, DeclarationError> {
    let code = EndpointSpace::new()
        .bind(template("urn:resmud:query:id:{query}"), text::queries())
        .bind(
            template("urn:resmud:template:id:{template}"),
            text::templates(),
        )
        .bind(Exact::new("urn:resmud:query"), query::binder())
        .bind(Exact::new("urn:resmud:seen"), sight::seen())
        .bind(
            Exact::new("urn:resmud:world:character"),
            sight::characters(),
        )
        .bind(Exact::new("urn:resmud:verb:name:go"), edge::go())
        .bind(Exact::new("urn:resmud:verb:name:take"), edge::take())
        .bind(Exact::new("urn:resmud:verb:name:drop"), edge::drop())
        .bind(
            template("urn:resmud:verb:id:{verb}"),
            runner::runner(realm.clone()),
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
    // A character's atoms belong to no realm (travel decision 1): they live beside `realm/`,
    // in `character/` and `carries/`, so leaving a realm is only a change of place. They keep
    // the names the edges, `holding` and the runner have always used for them
    // (`urn:file:character/{c}.ttl`, `urn:file:carries/{c}.ttl`), each a file mount jailed to
    // its own directory, tried before the realm's own files. Inside the realm's `Level`, like
    // those, so no caller outside the realm reaches them by these names.
    let characters = EndpointSpace::new()
        .bind(
            template("urn:file:character/{path}"),
            ikigai_fs::FileEndpoint::new(realm.base().join("character")).cacheable(),
        )
        .bind(
            template("urn:file:carries/{path}"),
            ikigai_fs::FileEndpoint::new(realm.base().join("carries")).cacheable(),
        )
        // The directory itself, so its listing (every carries atom there is) can be read:
        // the held check asks whether any character carries a thing (`holding::atoms`).
        .bind(
            Directory("carries"),
            ikigai_fs::FileEndpoint::new(realm.base()),
        );
    let atoms: Arc<dyn Space> = Arc::new(ikigai_fs::cacheable_space(realm.root()));
    let inner = Fallback::new(vec![
        Arc::new(holding),
        Arc::new(Alias::new(Arc::new(resource_map(realm)?), Arc::new(code))),
        Arc::new(characters),
        atoms,
    ]);
    Ok(Arc::new(Mount::new(
        NAMESPACE,
        Arc::new(Level::new(level_iri(realm), Arc::new(inner))),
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
/// realm and every character's atoms (what a character sees reads who else is here), and
/// writing the atoms a move or a verb may rewrite. Writing the realm's shapes, its realm atom
/// and its authors is not in it: no player holds that.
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
