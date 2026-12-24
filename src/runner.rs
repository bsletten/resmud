//! `urn:resmud:verb:id:{verb}`: run a verb a player wrote.
//!
//! **Why this is code.** It checks a signature, intersects two capabilities and writes a
//! patch, and every step can refuse. Each step exists already, and the runner only joins
//! them, in this order, refusing before anything is written:
//!
//! 0. **The verb**: its source (`…:source`) must exist. A verb nobody published is
//!    `NotFound` ("there is no verb called dance"), before its author or its thing is read.
//! 1. **The signature** (`urn:sign:verify`): the verb's source (`…:source`) against its
//!    signature graph (`…:signature`) and the key of the author it names (`…:author`), the
//!    one the realm registered (`urn:resmud:author:id:{author}:key`). Anything but `valid` is
//!    `Denied`.
//! 2. **The clamp**: the caller's capability attenuated to the author's grant
//!    (`urn:resmud:author:id:{author}`, `rml:grant`): the kernel's meet, so the verb runs
//!    under no more than BOTH hold. A verb that writes a kind of atom the clamp does not cover
//!    is `Denied`, and the file write runs under the clamp too, so the file module's own
//!    path-ACL refuses it a second time.
//! 3. **The plan** (`…:plan`): the source compiled to a graph by ikigai-sexpr's transreptor,
//!    golden-threaded from the source. Its subjects name the atoms it rewrites (the stored
//!    `subject` query), except a triple that places something: a thing placed in a room or
//!    carried names the contents or carries atom, and a character placed in a room names the
//!    character's own atom, where its place is said. One under `urn:resmud:realm:`,
//!    `urn:resmud:author:` or `urn:resmud:portal:` (a way between two realms, which only the
//!    operator writes) is SEALED, and the whole verb is `Denied`.
//! 4. **Whose atom**: a character's atom and what it carries belong to that character, and
//!    to no realm (they live beside `realm/`, travel decision 1). A player may write both
//!    directories, so a verb can create a new character; but once one exists, only its own
//!    player may change it. So each such atom is judged by `condition` from the version
//!    its patch reads FIRST. One that exists is rewritten only for a caller who acts as that
//!    character. One with no file yet is written create-only (`if-none-match=*`): another
//!    character's atom only while nothing of that character exists (no carries file
//!    either), and what another character carries only in the plan that creates that
//!    character, since a character whose carries file was never written is still a
//!    character (review WR-02). Any other is `Denied` before anything is written: "the verb
//!    rename would rewrite bob's character, and only bob's own player may change it once it
//!    exists", "the verb gift would change what bob carries, and only bob's own player may
//!    change it, or the verb that creates bob". Who is asking is judged before the state the
//!    plan meets, and again on every retry of step 6.
//!
//!    **Why this is code.** No stored query sees who is asking (a composition is answered
//!    the same for every caller), only a request carries a write condition such as
//!    `if-none-match`, and only an endpoint can refuse. The moves need no such check: they
//!    only ever write the mover's own atoms, named from the caller's own principal (see
//!    [`crate::edge`]); the runner is the one writer that can name anyone's.
//! 5. **The shapes**: each rewritten atom (the stored `patch` CONSTRUCT) is checked against
//!    the realm's shapes in a corridor holding only the candidate and the shapes (the stored
//!    `validate` query: `sh:minCount`, `sh:maxCount`, `sh:not` over a class). A violation
//!    is `InvalidArgument`, naming the thing and the rule. The shapes also refuse, every
//!    write, while they use a constraint the check cannot read (the stored `unsupported`
//!    query names each: "the realm's shapes use pattern, which this check can't read yet"),
//!    so a shape it cannot read never passes a write. Both are stored queries; the runner
//!    runs the two in the same confined corridor and joins their lines, which is code only
//!    because one stored query cannot run another.
//!    A thing is refused too, as `InvalidArgument`, when the realm could not judge it as the
//!    verb would leave it, by the reasoning its customs use (`customs::closure_from`): "the
//!    verb shine does not run, because the realm could not judge the gem it would leave: it is
//!    described in words the gem's own realm does not explain". So is a character, read by the
//!    core vocabulary alone.
//!    Before that, an atom of where things are is refused as `Conflict` if the plan places a
//!    thing another holder already holds, or places one thing with two holders (the stored
//!    `held` query): "the lamp is already somewhere else, so the verb stash does not run",
//!    "the verb scatter would put the pebble in two places, so it does not run". It names the
//!    thing and the verb, never the holder, whom the player may not see. Whether a thing is
//!    held anywhere is a question over every atom of where things are, so the query reads
//!    them all but the one being written, listed from the realm's `content/` and `carries/`
//!    directories (`holding::atoms`), never from the world's list, which a hand-written or
//!    half-created atom is missing from. Step 6 checks again on every retry. A thing the same
//!    plan creates is held nowhere yet, so creating and placing it once still runs. The check
//!    reads and then the write writes, and no single file's `if-match` makes the two one step,
//!    so the runner holds its world's one turn from its first read of the world to its last
//!    write (`edge::Turn`, which the moves share): of two verbs placing one thing at once, the
//!    second is refused as it would be a moment later (bsletten/resmud#24).
//! 6. **The write**: every atom, under the clamp. A new atom also joins the world's list. A
//!    room or a character the verb creates gets its atom of where things are too (the room's
//!    contents, what the character carries), written after it, so the clamp must cover both.
//!    An atom that exists is written with `if-match`, the version its patch read, so a take,
//!    a drop or another verb that wrote it meanwhile is not lost (resmud#62); a character's
//!    atom that does not exist yet is written create-only (step 4). On a Conflict (a lost
//!    `if-match`, or a create another writer won) the atom is read, judged, patched and
//!    checked against the shapes again, a few times, and then the verb is refused as a
//!    Conflict. The atoms written before it stay written.
//!
//! Every refusal names things by the word a player sees (the verb's name, its author's, `the
//! lamp`), never by IRI. A signature's own verdict (which hash, which key) is not shown to a
//! player: it says only that the verb is not what its author signed.

use std::sync::Arc;

use ikigai_core::{
    ActionSpec, ArgRef, ArgSpec, AsyncFnEndpoint, Description, Error, FailureClass, Invocation,
    Request, Result, Verb,
};
use serde_json::json;

use crate::query::{construct, reread, select, text, uri};
use crate::{
    iri, is_key, Realm, CAP_VERB_RUN, CAP_WRITE_PREFIX, SPACE_VOCABULARY, TARGET, VOCABULARY,
    WRITABLE_KINDS,
};

const XSD_STRING: &str = "http://www.w3.org/2001/XMLSchema#string";

/// One atom a plan rewrites: its kind (`thing`, or `content` for a room's contents), its key
/// (`lamp`, `kitchen`) and its name.
struct Atom {
    kind: String,
    key: String,
    name: String,
}

impl Atom {
    fn file(&self) -> String {
        format!("urn:file:{}/{}.ttl", self.kind, self.key)
    }

    /// For an atom of where things are, the holder and how it holds them (`rms:contains`
    /// for a room's contents, `rm:carries` for what a character carries).
    fn holding(&self) -> Option<(String, String)> {
        match self.kind.as_str() {
            "content" => Some((
                format!("urn:resmud:room:id:{}", self.key),
                format!("{SPACE_VOCABULARY}contains"),
            )),
            "carries" => Some((
                crate::character_iri(&self.key),
                format!("{VOCABULARY}carries"),
            )),
            _ => None,
        }
    }

    /// For a room or a character, the atom of where things are that goes with it: the
    /// room's contents, or what the character carries. A verb that creates one creates the
    /// other, so the realm never has to read a missing one as empty.
    fn holding_atom(&self) -> Option<Atom> {
        let (kind, name) = match self.kind.as_str() {
            "room" => ("content", format!("{}:content", self.name)),
            "character" => ("carries", format!("{}:carries", self.name)),
            _ => return None,
        };
        Some(Atom {
            kind: kind.to_string(),
            key: self.key.clone(),
            name,
        })
    }

    /// What the refusal calls it: the key, or where the thing goes.
    fn said(&self) -> String {
        match self.kind.as_str() {
            "content" => format!("{}'s contents", self.key),
            "carries" => format!("things {} carries", self.key),
            _ => self.key.clone(),
        }
    }
}

/// The runner's own refusal, said in `message`. Since ikigai-core 0.4.0 `Error::Denied` holds a
/// `Denial`, which also names the scopes a capability floor found missing; the runner refuses
/// for its own reasons, so it names none.
fn denied(message: String) -> Error {
    Error::Denied(message.into())
}

/// The atom `subject` names, or the refusal for verb `verb` writing it: `Denied` for a
/// sealed name, `InvalidArgument` for a name that is not an atom of the realm.
fn atom_of(verb: &str, subject: &str) -> Result<Atom> {
    // A portal, a way between two realms, is the operator's alone to write (D-04): opening a
    // border is legislation on both sides, and decisions 4 to 7 of the travel design (who
    // writes a portal, and how) stay open.
    if subject.starts_with("urn:resmud:portal:") {
        return Err(denied(format!(
            "the verb {verb} would change a way between realms, and no verb may change one: \
             that is legislation, not play"
        )));
    }
    let sealed = if subject.starts_with("urn:resmud:author:") {
        Some("who the realm's authors are")
    } else if subject.starts_with("urn:resmud:realm:") && subject.contains(":shape") {
        Some("the realm's rules")
    } else if subject.starts_with("urn:resmud:realm:") {
        Some("the realm itself")
    } else {
        None
    };
    if let Some(what) = sealed {
        return Err(denied(format!(
            "the verb {verb} would change {what}, and no verb may change the realm, its rules \
             or its authors: that is legislation, not play"
        )));
    }
    // Where things are has atoms of its own: `…:room:id:kitchen:content` is the file
    // `content/kitchen.ttl`, and `…:character:id:alice:carries` is `carries/alice.ttl`,
    // beside `realm/` with the character's own atom (travel decision 1).
    let parsed = subject
        .strip_prefix("urn:resmud:")
        .and_then(|rest| rest.split_once(":id:"))
        .map(|(kind, key)| match (kind, key.split_once(':')) {
            ("room", Some((room, "content"))) => ("content", room),
            ("character", Some((character, "carries"))) => ("carries", character),
            _ => (kind, key),
        })
        .filter(|(kind, key)| WRITABLE_KINDS.contains(kind) && is_key(key));
    match parsed {
        Some((kind, key)) => Ok(Atom {
            kind: kind.to_string(),
            key: key.to_string(),
            name: subject.to_string(),
        }),
        None if subject == TARGET => Err(Error::MissingArgument("content".into())),
        None => Err(Error::InvalidArgument {
            name: "plan".into(),
            detail: format!(
                "the verb {verb} writes something that is not a thing, character or room of this \
                 realm, so it does not run"
            ),
        }),
    }
}

/// A kind of atom as a refusal says it: "a thing", "a room's contents".
fn kind_said(kind: &str) -> &'static str {
    match kind {
        "thing" => "a thing",
        "character" => "a character",
        "room" => "a room",
        "content" => "what a room contains",
        "carries" => "what a character carries",
        _ => "that",
    }
}

/// The scopes the author's grant tokens license: each token itself, and the file-system
/// write it stands for: under the realm's directory, or for a character's two kinds beside
/// `realm/`, where a character's atoms live (travel decision 1). A new atom joins the world's
/// list, so a grant to write any kind also covers that list.
fn licensed(realm: &Realm, grant: &[String]) -> Vec<String> {
    let mut scopes = Vec::new();
    for token in grant {
        if let Some(kind) = token.strip_prefix(CAP_WRITE_PREFIX) {
            if WRITABLE_KINDS.contains(&kind) {
                scopes.push(token.clone());
                scopes.push(match kind {
                    "character" | "carries" => realm.base_scope("write", kind),
                    _ => realm.fs_scope("write", kind),
                });
            }
        }
    }
    if !scopes.is_empty() {
        scopes.push(realm.fs_scope("write", "world.txt"));
    }
    scopes
}

/// A verb's own text atom, read as trimmed text.
async fn read_text(inv: &Invocation<'_>, name: &str) -> Result<String> {
    let answer = inv.source(&iri(name)).await?;
    Ok(String::from_utf8_lossy(&answer.bytes).trim().to_string())
}

/// Whether the realm keeps a file for `atom` yet. The file, not the atom's public name: a
/// room's contents read as empty when their file is not there, but they do not exist yet.
async fn exists(inv: &Invocation<'_>, atom: &Atom) -> Result<bool> {
    inv.issue(Request::new(Verb::Exists, iri(&atom.file())))
        .await
        .map(|answer| answer.bytes == b"true")
        .or_else(|e| match e {
            Error::NotFound(_) => Ok(false),
            e => Err(e),
        })
}

/// Step 0: whether verb `verb` was published, which is whether its source exists. A verb
/// nobody published is `NotFound`, in words.
async fn published(inv: &Invocation<'_>, verb: &str) -> Result<()> {
    let source = iri(&format!("urn:resmud:verb:id:{verb}:source"));
    let exists = inv
        .issue(Request::new(Verb::Exists, source))
        .await
        .map(|answer| answer.bytes == b"true")
        .or_else(|e| match e {
            Error::NotFound(_) | Error::Unresolved(_) => Ok(false),
            e => Err(e),
        })?;
    if exists {
        Ok(())
    } else {
        Err(Error::NotFound(format!("there is no verb called {verb}")))
    }
}

/// Step 1: verify the verb's signature against its author's registered key, and answer the
/// author's key.
async fn verify(inv: &Invocation<'_>, verb: &str) -> Result<String> {
    let base = format!("urn:resmud:verb:id:{verb}");
    let author = match read_text(inv, &format!("{base}:author")).await {
        Ok(author) if is_key(&author) => author,
        Ok(author) => {
            return Err(denied(format!(
                "the verb {verb} names \"{author}\" as its author, and no author has that name, \
                 so its signature cannot be checked"
            )))
        }
        Err(Error::NotFound(_)) => {
            return Err(denied(format!(
                "the verb {verb} names no author, so its signature cannot be checked: its author \
                 can publish it again with their name"
            )))
        }
        Err(e) => return Err(e),
    };
    let request = Request::new(Verb::Source, iri("urn:sign:verify"))
        .with_arg("in", ArgRef::Reference(iri(&format!("{base}:source"))))
        .with_arg("sig", ArgRef::Reference(iri(&format!("{base}:signature"))))
        .with_arg(
            "key",
            ArgRef::Inline(format!("urn:resmud:author:id:{author}:key").into_bytes()),
        );
    let verdict = match inv.issue(request).await {
        Ok(answer) => String::from_utf8_lossy(&answer.bytes).trim().to_string(),
        Err(Error::NotFound(_) | Error::Unresolved(_)) => {
            return Err(denied(format!(
                "the verb {verb} names {author} as its author, and this realm has no author \
                 called {author}, so its signature cannot be checked"
            )))
        }
        Err(_) => {
            return Err(denied(format!(
                "the verb {verb}'s signature cannot be checked against {author}'s key, so it \
                 does not run"
            )))
        }
    };
    if verdict == "valid" || verdict.starts_with("valid:") {
        Ok(author)
    } else {
        Err(denied(format!(
            "the verb {verb} is not what {author} signed, so it does not run: it was changed \
             after it was signed, or someone else signed it"
        )))
    }
}

/// Step 5's guard for `atom`, an atom of where things are that `holder` holds things in by
/// `how`: refuse, as `Conflict` and before anything is written, a plan that places a thing
/// another holder already holds, or that places one thing with two holders. The stored `held`
/// query reads the plan and every other atom of where things are, listed from the realm's
/// directories (`holding::atoms`), never from the world's list, which can miss one.
///
/// It reads, then the runner writes, and no single file's `if-match` makes the two one step,
/// since two placements are to two different files. The runner's turn (`edge::Turn`) does.
async fn held_elsewhere(
    inv: &Invocation<'_>,
    verb: &str,
    atom: &Atom,
    (holder, how): (&str, &str),
    plan: &str,
    target: &str,
) -> Result<()> {
    let others = crate::holding::atoms(inv).await?;
    let mut graphs = vec![plan];
    graphs.extend(
        others
            .iter()
            .map(String::as_str)
            .filter(|name| *name != atom.name),
    );
    let graphs = graphs.join(" ");
    let held = reread(
        || {
            select(
                inv,
                ArgRef::Reference(iri("urn:resmud:query:id:held")),
                &graphs,
                json!({
                    "holder": uri(holder),
                    "how": uri(how),
                    "plan": uri(plan),
                    "target": uri(target),
                }),
            )
        },
        || kept_changing("where things are", verb),
    )
    .await?;
    match held.first().and_then(|line| line.split_once(' ')) {
        Some(("twice", thing)) => Err(Error::Conflict(format!(
            "the verb {verb} would put the {thing} in two places, so it does not run"
        ))),
        Some((_, thing)) => Err(Error::Conflict(format!(
            "the {thing} is already somewhere else, so the verb {verb} does not run"
        ))),
        None => Ok(()),
    }
}

/// The refusal for a verb whose reads of `what` kept ending in `Conflict`: nothing was written
/// by the step that read it.
fn kept_changing(what: &str, verb: &str) -> String {
    format!("{what} kept changing while the verb {verb} ran, so it did not finish: try again")
}

/// Step 4: the condition a write of `atom` carries, read at version `read` (`None` when
/// there is no file yet), or the refusal for verb `verb`: the one place that decides who may
/// write a character's atom or what it carries. `born` names the characters this plan
/// creates (their atom has no file yet).
///
/// - An atom that exists is rewritten with `if-match` its version, so a write in between is
///   not lost; for a character's atom or what it carries, only when the caller acts as that
///   character (`Capability::acts_as`, which root does for everyone).
/// - The caller's own character's atoms that do not exist yet are created create-only,
///   `if-none-match=*` (`ikigai-fs` 0.4.2), so nothing created meanwhile is overwritten:
///   that write is a `Conflict`, the atom is read again, and this rule judges it again.
/// - Another character's atom that does not exist yet is created create-only too, so a verb
///   can create a new character (#16, hiring bob), but only while nothing of that character
///   exists: not if its carries file is already there.
/// - What another character carries is created only in the plan that creates that
///   character (D-06 as revised after review). Holding reads a missing carries file as
///   empty, so a character with no carries file is still one, and handing it a thing is a
///   change to what it carries like any other (review WR-02).
/// - Anything else written to another character's atoms is `Denied`: once a character
///   exists, only its own player may change it (travel decision 2: a refusal about who is
///   asking is `Denied`).
/// - Any other atom with no file yet is created create-only too, so a thing, a room or a
///   room's contents another writer created meanwhile is never replaced (review WR-08).
///
/// Code, because no stored query sees who is asking, only a request carries a write
/// condition, and only an endpoint can refuse.
async fn condition(
    inv: &Invocation<'_>,
    verb: &str,
    atom: &Atom,
    read: &Option<String>,
    born: &[String],
) -> Result<Option<(&'static str, String)>> {
    let owned = matches!(atom.kind.as_str(), "character" | "carries");
    let key = &atom.key;
    let own = owned && inv.capability.acts_as(&crate::character_iri(key));
    let create = || Ok(Some(("if-none-match", "*".to_string())));
    match read {
        Some(id) if !owned || own => Ok(Some(("if-match", id.clone()))),
        None if !owned => create(),
        None if own => create(),
        None if atom.kind == "character" => {
            let carries = atom
                .holding_atom()
                .expect("a character's atom has a carries atom");
            if exists(inv, &carries).await? {
                Err(denied(format!(
                    "the verb {verb} would write {key}'s character, \
                     and only {key}'s own player may change it once {key} exists"
                )))
            } else {
                create()
            }
        }
        None if born.iter().any(|b| b == key) => create(),
        None => Err(denied(format!(
            "the verb {verb} would change what {key} carries, \
             and only {key}'s own player may change it, or the verb that creates {key}"
        ))),
        Some(_) => Err(denied(if atom.kind == "character" {
            format!(
                "the verb {verb} would rewrite {key}'s character, \
                 and only {key}'s own player may change it once it exists"
            )
        } else {
            format!(
                "the verb {verb} would change what {key} carries, \
                 and only {key}'s own player may change it once it exists"
            )
        })),
    }
}

/// Steps 4 and 5 for one atom: the atom as the plan rewrites it, checked against the realm's
/// `shapes`, the version of its file it was read at (`None` when there is no file yet, so the
/// write creates it), and the condition the write carries ([`condition`]). The version is
/// read FIRST: a later version than the one the patch read fails the write's `if-match`, so
/// the write is judged on what it rewrites. Who may write it is judged next, before the state
/// the plan meets (the held guard) and the shapes.
#[allow(clippy::too_many_arguments)]
async fn patched(
    inv: &Invocation<'_>,
    realm: &str,
    verb: &str,
    atom: &Atom,
    plan: &str,
    target: &str,
    shapes: &[u8],
    born: &[String],
) -> Result<Patched> {
    let read = crate::edge::version(inv, &atom.file()).await?;
    let condition = condition(inv, verb, atom, &read, born).await?;
    let graph = if read.is_some() {
        format!("{plan} {}", atom.name)
    } else {
        plan.to_string()
    };
    // An atom of where things are takes the plan's placements and loses nothing; every other
    // atom takes the plan's triples about its subject.
    let kept = || kept_changing(&format!("the {}", atom.said()), verb);
    let candidate = match atom.holding() {
        Some((holder, how)) => {
            held_elsewhere(inv, verb, atom, (&holder, &how), plan, target).await?;
            reread(
                || {
                    construct(
                        inv,
                        "patch-holding",
                        &graph,
                        json!({
                            "atom": uri(&atom.name),
                            "holder": uri(&holder),
                            "how": uri(&how),
                            "plan": uri(plan),
                            "target": uri(target),
                        }),
                    )
                },
                kept,
            )
            .await?
        }
        None => {
            reread(
                || {
                    construct(
                        inv,
                        "patch",
                        &graph,
                        json!({
                            "atom": uri(&atom.name),
                            "plan": uri(plan),
                            "target": uri(target),
                        }),
                    )
                },
                kept,
            )
            .await?
        }
    };
    // Step 5: the realm's shapes against the candidate, in the confined corridor customs
    // also judges a thing's closure in (`customs::violations`).
    let refused = crate::customs::violations(inv, shapes.to_vec(), candidate.clone()).await?;
    if !refused.is_empty() {
        return Err(Error::InvalidArgument {
            name: "plan".into(),
            detail: format!(
                "the realm's rules refuse the verb {verb}: {}",
                refused.join("; ")
            ),
        });
    }
    // And a thing this realm could not judge afterwards is not written: customs refuse to
    // guess at a word nothing explains, so no crossing could ever admit what the verb made.
    // Nor is such a character: a world of several realms judges one as a thing, wherever she
    // stands. The runner serves one realm, so that realm is a thing's home; a character has none.
    // Code for the same reason the shapes' check is: the candidate is in no file yet, so no name
    // answers its closure.
    if crate::customs::JUDGED.contains(&atom.kind.as_str()) {
        let home = (atom.kind == "thing").then_some(realm);
        let what = (atom.kind.as_str(), atom.key.as_str());
        let judged = crate::customs::closure_from(inv, realm, what, home, Some(&candidate)).await?;
        if let crate::customs::Closure::Unjudged(why) = judged {
            let why = why.of(&atom.kind, &atom.key);
            return Err(Error::InvalidArgument {
                name: "plan".into(),
                detail: format!(
                    "the verb {verb} does not run, because the realm could not judge {} it \
                     would leave: {why}",
                    if atom.kind == "thing" {
                        format!("the {}", atom.key)
                    } else {
                        format!("the character {}", atom.key)
                    }
                ),
            });
        }
    }
    Ok((candidate, read, condition))
}

/// An atom as a plan rewrites it, the version it was read at, and the condition its write
/// carries.
type Patched = (String, Option<String>, Option<(&'static str, String)>);

/// The refusal for a name that is not a verb's key.
fn not_a_verb(verb: &str) -> Error {
    Error::InvalidArgument {
        name: "verb".into(),
        detail: format!(
            "\"{verb}\" is not the name of a verb: say it the way its author published it, \
             such as polish"
        ),
    }
}

/// What a host of several realms binds at `urn:resmud:verb:id:{verb}` in the runner's place,
/// and at every name of a verb's own (`…:source`, `…:signature`, `…:author`, `…:plan`): a
/// refusal, as `Conflict`, before anything is read or written. "Verbs a player wrote do not
/// run in a world of more than one realm yet, so the verb polish does not run."
///
/// **Why.** travel.md puts verbs that cross realms out of scope, and nothing decides which
/// realm's shapes, world list and directories a verb run in a world of several uses: the
/// runner checks a plan against one realm's shapes and writes into one realm's files. So the
/// host fails closed. A verb is not run, published or read there, and so it can never write
/// into a realm it was not written for. A name that is not a verb's key is refused as the
/// runner refuses it.
///
/// **Why this is code.** It is the runner's place in a host of several realms, and an
/// endpoint is the only thing that answers a name with a refusal.
pub fn several_realms() -> AsyncFnEndpoint {
    AsyncFnEndpoint::new("resmud-verb-several-realms", |inv| {
        Box::pin(async move {
            // The name is the verb's own, or one of its parts (`polish:source`): the key is
            // what comes before the first colon.
            let name = inv.bindings.get("verb").unwrap_or_default();
            let verb = name.split(':').next().unwrap_or_default();
            if !is_key(verb) {
                return Err(not_a_verb(verb));
            }
            Err(Error::Conflict(format!(
                "verbs a player wrote do not run in a world of more than one realm yet, so the \
                 verb {verb} does not run"
            )))
        })
    })
    .with_description(
        Description::new("resmud-verb-several-realms")
            .title("No verb a player wrote, in a world of several realms")
            .summary(
                "Refuses to run, publish or read a verb a player wrote in a world of more than \
                 one realm, before anything is read or written.",
            )
            .verb(Verb::Source)
            .verb(Verb::Exists)
            .verb(Verb::Sink)
            .verb(Verb::Meta)
            .fails(FailureClass::Permanent),
    )
}

/// The runner, bound at `urn:resmud:verb:id:{verb}` in `realm`, whose moves share `turn`.
pub fn runner(realm: Realm, turn: crate::edge::Turn) -> AsyncFnEndpoint {
    let realm = Arc::new(realm);
    AsyncFnEndpoint::new("resmud-verb", move |inv| {
        let realm = Arc::clone(&realm);
        let turn = turn.clone();
        Box::pin(async move {
            let verb = inv.bindings.get("verb").unwrap_or_default().to_string();
            if !is_key(&verb) {
                return Err(not_a_verb(&verb));
            }
            // 0. The verb: one nobody published is refused as such, before its author or the
            //    thing it would run on is read, so a typo is told there is no such verb.
            published(inv, &verb).await?;
            // No thing given, or a blank one (the REPL's `sink` with nothing after its
            // target sends empty content): the target stays unbound, and a plan that names
            // it is refused as missing a word.
            let target = match crate::edge::word(inv) {
                Ok(raw) if is_key(raw) => format!("urn:resmud:thing:id:{raw}"),
                Ok(raw) => return Err(crate::edge::not_a_thing(raw)),
                Err(Error::MissingArgument(_)) => TARGET.to_string(),
                Err(e) => return Err(e),
            };

            // 1. The signature.
            let author = verify(inv, &verb).await?;

            // 2. The clamp: the caller's capability, attenuated to the author's grant.
            let author_iri = format!("urn:resmud:author:id:{author}");
            let grant = select(
                inv,
                ArgRef::Reference(iri("urn:resmud:query:id:grant")),
                &author_iri,
                json!({ "subject": uri(&author_iri) }),
            )
            .await?;
            let scopes = licensed(&realm, &grant);
            let clamp = inv.capability.attenuate(scopes.iter().map(String::as_str));

            // The world is read from here to the last write, so no move and no other verb
            // changes it in between (`edge::Turn`).
            let _turn = turn.mine().await;

            // 3. The plan, and the atoms it rewrites. Every refusal comes before any write.
            let plan = format!("urn:resmud:verb:id:{verb}:plan");
            // The plan is the source's transreption, so a source that is not a graph of
            // changes is refused there, in the transreptor's words; a player reads this.
            let subjects = select(
                inv,
                ArgRef::Reference(iri("urn:resmud:query:id:subject")),
                &plan,
                json!({ "plan": uri(&plan), "target": uri(&target) }),
            )
            .await
            .map_err(|e| match e {
                Error::InvalidArgument { .. } => Error::InvalidArgument {
                    name: "plan".into(),
                    detail: format!(
                        "the verb {verb} cannot run, because its source is not a graph of \
                         changes: its author can fix it and publish it again"
                    ),
                },
                e => e,
            })?;
            let mut atoms = subjects
                .iter()
                .map(|s| atom_of(&verb, s))
                .collect::<Result<Vec<_>>>()?;
            if atoms.is_empty() {
                return Err(Error::InvalidArgument {
                    name: "plan".into(),
                    detail: format!("the verb {verb} changes nothing"),
                });
            }
            // A room or a character the verb creates comes with its atom of where things are
            // (an empty one, unless the plan places something there), so it is a write like
            // any other: the clamp below must cover it too.
            let mut implied = Vec::new();
            for atom in &atoms {
                if let Some(holding) = atom.holding_atom() {
                    if !atoms.iter().any(|a| a.name == holding.name) && !exists(inv, atom).await? {
                        implied.push(holding);
                    }
                }
            }
            atoms.extend(implied);
            // The characters this plan creates: their atom has no file yet. What another
            // character carries is created only along with that character (step 4).
            let mut born = Vec::new();
            for atom in atoms.iter().filter(|atom| atom.kind == "character") {
                if !exists(inv, atom).await? {
                    born.push(atom.key.clone());
                }
            }
            for atom in &atoms {
                let token = format!("{CAP_WRITE_PREFIX}{}", atom.kind);
                if !clamp.allows(&token) {
                    return Err(denied(format!(
                        "the verb {verb} writes the {}, and it runs under no more than both \
                         {author}'s grant and yours, which together do not cover writing {}",
                        atom.said(),
                        kind_said(&atom.kind)
                    )));
                }
            }

            // 4 and 5. Whose atom, then the shapes, against every rewritten atom, each as it
            //    is now.
            let shapes = inv.source(&iri(&realm.shape_iri())).await?.bytes;
            let mut written = Vec::new();
            for atom in atoms {
                let patch =
                    patched(inv, &realm.id, &verb, &atom, &plan, &target, &shapes, &born).await?;
                written.push((atom, patch));
            }

            // 6. The write, under the clamp. Where things are is written last, so a thing a
            //    verb creates and places exists before any room lists it: a failure between
            //    the writes leaves a thing nowhere, never a room listing a thing that is not.
            //    Every atom that exists is written with `if-match` the version it was patched
            //    from, so a take, a drop or another verb that wrote it meanwhile is not lost
            //    (resmud#62): the atom is read, patched and checked again, as the edges do.
            written.sort_by_key(|(atom, _)| atom.holding().is_some());
            let mut created = Vec::new();
            for (atom, (mut candidate, mut read, mut condition)) in written {
                let mut attempts = 1;
                loop {
                    let mut write = Request::new(Verb::Sink, iri(&atom.file()))
                        .with_arg("content", ArgRef::Inline(candidate.clone().into_bytes()));
                    if let Some((name, value)) = &condition {
                        write = write.with_arg(*name, ArgRef::Inline(value.clone().into_bytes()));
                    }
                    let lost = match inv
                        .issue_attenuated(write, scopes.iter().map(String::as_str))
                        .await
                    {
                        Ok(_) => false,
                        // A lost `if-match`, or a create another writer won (`ikigai-fs`
                        // 0.4.2 answers both, and a create-only write to a file that is
                        // there, as Conflict, having written nothing): read it again.
                        Err(Error::Conflict(_)) => true,
                        // Creating the file, which another writer created first: `ikigai-fs`
                        // refuses to replace a file that appeared while the write was in
                        // flight, so patch the file that is there now.
                        Err(e @ Error::Endpoint(_)) if read.is_none() => {
                            if crate::edge::version(inv, &atom.file()).await?.is_none() {
                                return Err(e);
                            }
                            true
                        }
                        Err(e) => return Err(e),
                    };
                    if !lost {
                        break;
                    }
                    if attempts == crate::edge::ATTEMPTS {
                        return Err(Error::Conflict(format!(
                            "the {} kept changing while the verb {verb} ran, so it did not \
                             finish: try again",
                            atom.said()
                        )));
                    }
                    attempts += 1;
                    (candidate, read, condition) =
                        patched(inv, &realm.id, &verb, &atom, &plan, &target, &shapes, &born)
                            .await?;
                }
                if read.is_none() {
                    created.push(atom.name.clone());
                }
            }
            if !created.is_empty() {
                let mut world = read_text(inv, "urn:resmud:world").await?;
                for name in &created {
                    world.push('\n');
                    world.push_str(name);
                }
                world.push('\n');
                let write = Request::new(Verb::Sink, iri("urn:file:world.txt"))
                    .with_arg("content", ArgRef::Inline(world.into_bytes()));
                inv.issue_attenuated(write, scopes.iter().map(String::as_str))
                    .await?;
            }
            Ok(text(match target.strip_prefix("urn:resmud:thing:id:") {
                Some(thing) => format!("You {verb} the {thing}."),
                None => format!("You {verb}."),
            }))
        })
    })
    .with_description(
        Description::new("resmud-verb")
            .title("Run a verb a player wrote")
            .summary(
                "Runs a published verb: checks its signature against its author's key, clamps \
                 it to its author's grant, checks its patch against the realm's shapes, and \
                 writes it.",
            )
            .verb(Verb::Sink)
            .verb(Verb::Meta)
            .action(
                ActionSpec::new(Verb::Sink)
                    .summary("run a verb a player wrote")
                    .requires(CAP_VERB_RUN)
                    .input(
                        ArgSpec::new("verb")
                            .summary("the verb's key, such as polish")
                            .class(XSD_STRING)
                            .binding(),
                    )
                    .input(
                        ArgSpec::new("content")
                            .summary("the key of the thing to run the verb on, such as lamp")
                            .class(XSD_STRING)
                            .optional(),
                    )
                    .output("text/plain;charset=utf-8")
                    .fails(FailureClass::Denied)
                    .fails(FailureClass::Permanent),
            ),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_portal_is_sealed() {
        for portal in [
            "urn:resmud:portal:id:forge-grove",
            "urn:resmud:portal:id:grove-garden",
        ] {
            match atom_of("annex", portal) {
                Err(Error::Denied(said)) => {
                    assert!(crate::is_plain(said.message()), "{said}");
                    assert_eq!(
                        said.message(),
                        "the verb annex would change a way between realms, and no verb may change one: that is legislation, not play"
                    );
                }
                Err(other) => panic!("{portal}: {other:?}"),
                Ok(_) => panic!("{portal}: not sealed"),
            }
        }
    }

    #[test]
    fn a_sealed_name_is_denied() {
        for sealed in [
            "urn:resmud:realm:id:first:shape",
            "urn:resmud:realm:id:first:shape:item",
            "urn:resmud:realm:id:first",
            "urn:resmud:author:id:alice",
        ] {
            assert!(
                matches!(atom_of("annex", sealed), Err(Error::Denied(_))),
                "{sealed}"
            );
        }
    }

    #[test]
    fn a_name_that_is_not_an_atom_is_an_invalid_argument() {
        for name in [
            "urn:resmud:verb:id:polish",
            "urn:resmud:thing:id:Lamp",
            "urn:example:lamp",
        ] {
            assert!(
                matches!(atom_of("polish", name), Err(Error::InvalidArgument { .. })),
                "{name}"
            );
        }
        assert!(matches!(
            atom_of("polish", TARGET),
            Err(Error::MissingArgument(_))
        ));
    }

    #[test]
    fn an_atom_maps_to_its_file() {
        let atom = atom_of("polish", "urn:resmud:thing:id:lamp").unwrap();
        assert_eq!(atom.file(), "urn:file:thing/lamp.ttl");
        assert!(atom.holding().is_none());
    }

    #[test]
    fn where_things_are_maps_to_its_own_atoms() {
        let content = atom_of("conjure", "urn:resmud:room:id:kitchen:content").unwrap();
        assert_eq!(content.kind, "content");
        assert_eq!(content.file(), "urn:file:content/kitchen.ttl");
        assert_eq!(
            content.holding(),
            Some((
                "urn:resmud:room:id:kitchen".to_string(),
                format!("{SPACE_VOCABULARY}contains")
            ))
        );
        let carries = atom_of("conjure", "urn:resmud:character:id:alice:carries").unwrap();
        assert_eq!(carries.file(), "urn:file:carries/alice.ttl");
        assert_eq!(
            carries.holding().map(|(holder, _)| holder),
            Some("urn:resmud:character:id:alice".to_string())
        );
        // Any other suffix is not an atom of the realm.
        for name in [
            "urn:resmud:room:id:kitchen:description",
            "urn:resmud:room:id:kitchen:carries",
            "urn:resmud:character:id:alice:content",
        ] {
            assert!(
                matches!(atom_of("conjure", name), Err(Error::InvalidArgument { .. })),
                "{name}"
            );
        }
    }

    #[test]
    fn a_grant_licenses_only_writable_kinds() {
        let realm = Realm::new("first", "/r").unwrap();
        let scopes = licensed(
            &realm,
            &[
                "urn:cap:resmud:write:thing".to_string(),
                "urn:cap:resmud:write:shape".to_string(),
                "urn:cap:fs:write:/".to_string(),
            ],
        );
        assert_eq!(
            scopes,
            [
                "urn:cap:resmud:write:thing",
                "urn:cap:fs:write:/r/realm/first/thing",
                "urn:cap:fs:write:/r/realm/first/world.txt",
            ]
        );
        assert!(licensed(&realm, &[]).is_empty());
    }
}
