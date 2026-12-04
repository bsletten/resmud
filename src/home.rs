//! A host of several realms: where a realm's own atoms are read from, which realm is a thing's
//! or a room's home, and the check that keeps the two from disagreeing.
//!
//! **Why the union is code.** Each realm's atoms are files in its own directory
//! (`realm/{realm}/room/glade.ttl`), and one kernel serves them all under the same names
//! (`urn:resmud:room:id:glade`). Stacking one realm space per realm would not do it: a realm
//! space claims every `urn:resmud:room:id:{room}` by its alias, and a `Fallback` picks the
//! first space whose rule MATCHES the name, never the first that answers, so every room would
//! go to the first realm. Which realm holds a file is answered by that file's own NotFound,
//! which no composition can choose by (the same reason `holding` is code). So [`union`] sits
//! below the names, at the files: a read tries each realm's directory in host order and moves
//! on only on that file's own NotFound; any other error stops it. A write rewrites the file
//! where it is, and the only file it creates is a room's contents, in the realm that holds the
//! room. A host of one realm does not use it: its files are its directory's, as they always
//! were.
//!
//! **Why the home realm is code.** A realm's world list is a text, one name per line, and
//! nothing in a named request filters the lines of a text (the same reason
//! `sight::characters` is code). [`home`] reads each hosted realm's list and answers the key
//! of the first that names the thing or room.
//!

use ikigai_core::{
    ArgSpec, AsyncFnEndpoint, Description, Error, Invocation, Iri, Request, Result, Verb,
};

use crate::query::text;
use crate::{iri, is_key, Realm};

const XSD_STRING: &str = "http://www.w3.org/2001/XMLSchema#string";

/// The directories of a realm's own atoms, read through [`union`] in a host of several
/// realms: rooms, things, rooms' contents, authors and verbs. A character's atoms are not
/// among them: they live beside `realm/`, outside every realm.
pub(crate) const DIRECTORIES: [&str; 5] = ["room", "thing", "content", "author", "verb"];

/// The file `path` in directory `dir` of realm `realm`, by the name a host of several realms
/// serves it at.
fn in_realm(realm: &str, dir: &str, path: &str) -> Iri {
    iri(&format!("urn:file:realm/{realm}/{dir}/{path}"))
}

/// Whether the file `file` is there.
async fn there(inv: &Invocation<'_>, file: &Iri) -> Result<bool> {
    inv.issue(Request::new(Verb::Exists, file.clone()))
        .await
        .map(|answer| answer.bytes == b"true")
        .or_else(|e| match e {
            Error::NotFound(_) => Ok(false),
            e => Err(e),
        })
}

/// The files of one directory of a realm's own atoms (`dir`, one of [`DIRECTORIES`]) across
/// every realm `realms` names, in host order, bound at `urn:file:{dir}/{path}`.
pub(crate) fn union(dir: &'static str, realms: Vec<String>) -> AsyncFnEndpoint {
    let id = format!("resmud-union-{dir}");
    AsyncFnEndpoint::new(id.clone(), move |inv| {
        let realms = realms.clone();
        Box::pin(async move {
            let path = inv.bindings.get("path").unwrap_or_default().to_string();
            let forward = |realm: &str| {
                let mut request = inv.request.clone();
                request.target = in_realm(realm, dir, &path);
                request
            };
            match inv.request.verb {
                Verb::Sink | Verb::Delete => {
                    // A file that is there is rewritten where it is, its conditions
                    // (`if-match`, `if-none-match`) forwarded with it.
                    for realm in &realms {
                        if there(inv, &in_realm(realm, dir, &path)).await? {
                            return inv.issue(forward(realm)).await;
                        }
                    }
                    // The one file a move creates is a room's contents: in the realm that
                    // holds the room.
                    let room = path.strip_suffix(".ttl").filter(|key| is_key(key));
                    if let (Verb::Sink, "content", Some(room)) = (inv.request.verb, dir, room) {
                        for realm in &realms {
                            if there(inv, &in_realm(realm, "room", &format!("{room}.ttl"))).await? {
                                return inv.issue(forward(realm)).await;
                            }
                        }
                    }
                    Err(Error::Conflict(
                        "nothing decides which realm something new belongs to in a world of \
                         more than one realm yet, so it is not made"
                            .into(),
                    ))
                }
                _ => {
                    // A read: the first realm whose directory holds the file answers. Only
                    // that file's own NotFound moves on; any other answer is the answer.
                    let mut last = None;
                    for realm in &realms {
                        match inv.issue(forward(realm)).await {
                            Err(e @ Error::NotFound(_)) => last = Some(Err(e)),
                            Ok(answer)
                                if inv.request.verb == Verb::Exists && answer.bytes != b"true" =>
                            {
                                last = Some(Ok(answer))
                            }
                            done => return done,
                        }
                    }
                    last.unwrap_or_else(|| {
                        Err(Error::NotFound(format!("there is no {dir} called {path}")))
                    })
                }
            }
        })
    })
    .with_description(
        Description::new(id)
            .title("A realm's own file, from whichever realm holds it")
            .summary(
                "Reads a room, thing, contents, author or verb file from the first hosted \
                 realm whose directory holds it, and rewrites it where it is.",
            )
            .verb(Verb::Source)
            .verb(Verb::Exists)
            .verb(Verb::Sink)
            .verb(Verb::Meta),
    )
}

/// The home realm of a `kind` (`thing` or `room`), bound at
/// `urn:resmud:{kind}:id:{key}:realm`: the key of the realm whose world list
/// (`urn:resmud:realm:id:{realm}:world`) names `urn:resmud:{kind}:id:{key}`, the first in host
/// order, as plain text. A name no hosted realm's list holds has no home: `NotFound`, in plain
/// words, so anything that needs a home fails closed.
///
/// In a host of one realm the answer is that realm's key, and the list is not read: the realm
/// whose directory holds the atom is the one realm, and a thing or room written by hand, which
/// no list names, is still that realm's (Phase 3 stopped trusting the list for what exists).
pub(crate) fn home(kind: &'static str, realms: Vec<String>) -> AsyncFnEndpoint {
    let id = format!("resmud-home-{kind}");
    AsyncFnEndpoint::new(id.clone(), move |inv| {
        let realms = realms.clone();
        Box::pin(async move {
            let key = inv.bindings.get(kind).unwrap_or_default().to_string();
            if !is_key(&key) {
                return Err(Error::InvalidArgument {
                    name: kind.into(),
                    detail: format!("\"{key}\" is not the name of a {kind}"),
                });
            }
            if let [only] = realms.as_slice() {
                return Ok(text(only.clone()).cacheable());
            }
            let name = format!("urn:resmud:{kind}:id:{key}");
            for realm in &realms {
                let list = inv
                    .source(&iri(&format!("urn:resmud:realm:id:{realm}:world")))
                    .await?;
                if String::from_utf8_lossy(&list.bytes)
                    .lines()
                    .any(|line| line.trim() == name)
                {
                    return Ok(text(realm.clone()).cacheable());
                }
            }
            Err(Error::NotFound(format!("no realm here lists the {key}")))
        })
    })
    .with_description(
        Description::new(id)
            .title("The home realm")
            .summary(
                "The key of the realm whose world list names this thing or room, as plain \
                 text; in a host of one realm, that realm.",
            )
            .verb(Verb::Source)
            .verb(Verb::Meta)
            .input(
                ArgSpec::new(kind)
                    .summary(format!("the {kind}'s key"))
                    .class(XSD_STRING)
                    .binding(),
            )
            .output("text/plain;charset=utf-8"),
    )
}

/// What a realm is called in a sentence: "the forge".
fn said(realm: &str) -> String {
    format!("the {realm}")
}

/// A refusal to open a host, in plain words.
fn refused(detail: String) -> Error {
    Error::InvalidArgument {
        name: "realm".into(),
        detail,
    }
}

/// Whether `realms` may be hosted together, read once when the host opens: at least one
/// realm, all at one base, no key twice.
pub(crate) fn check(realms: &[Realm]) -> Result<()> {
    let Some(first) = realms.first() else {
        return Err(refused("a world needs at least one realm to host".into()));
    };
    let mut seen = Vec::new();
    for realm in realms {
        if realm.base() != first.base() {
            return Err(refused(format!(
                "{} is not in the same world as {}, so they cannot be hosted together",
                said(realm.id()),
                said(first.id())
            )));
        }
        if seen.contains(&realm.id()) {
            return Err(refused(format!(
                "{} is named twice, and a world hosts each realm once",
                said(realm.id())
            )));
        }
        seen.push(realm.id());
    }
    Ok(())
}
