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
//! **Why the current realm is code.** What a character carries is asked again in the realm it
//! is in (D-07), so a character's inventory, a look at a name and the moves need the realm of
//! her place: [`current`], at `urn:resmud:character:id:{c}:realm`, the home realm of the room
//! her own atom places her in. Her place is an ANSWER (the room's key), and a named request
//! can fix an answer only as an argument, never splice it into the name it forwards to
//! (`urn:resmud:room:id:{room}:realm`), so one read is made after the other here.
//!
//! **Why the lists are checked when the host opens.** The union reads a file from whichever
//! directory holds it, and the home realm comes from the lists, so a hand-edited list could
//! give a thing a home whose directory does not hold it, and two realms holding one key would
//! let the union judge the wrong atom. [`check`] refuses to open such a world, in plain words.
//! Nothing in play writes a list in a host of several realms, so what it read stays true while
//! the host runs.
//!

use std::collections::BTreeMap;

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

/// The kinds of atom a world list names that the host checks against the directories.
const LISTED: [&str; 2] = ["room", "thing"];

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

/// The current realm of a character, bound at `urn:resmud:character:id:{character}:realm`: the
/// home realm of the room the character's own atom places it in
/// (`urn:resmud:character:id:{character}:place`, then `urn:resmud:room:id:{room}:realm`), as
/// plain text. A character with no place, or in a room no hosted realm lists, has none: the
/// error is the read's, so whatever needs the realm fails closed.
///
/// In a host of one realm the answer is that realm's key, and nothing is read: every room is
/// that realm's, as [`home`] answers.
pub(crate) fn current(realms: Vec<String>) -> AsyncFnEndpoint {
    let id = "resmud-home-character";
    AsyncFnEndpoint::new(id, move |inv| {
        let realms = realms.clone();
        Box::pin(async move {
            let key = inv
                .bindings
                .get("character")
                .unwrap_or_default()
                .to_string();
            if !is_key(&key) {
                return Err(Error::InvalidArgument {
                    name: "character".into(),
                    detail: format!("\"{key}\" is not the name of a character"),
                });
            }
            if let [only] = realms.as_slice() {
                return Ok(text(only.clone()).cacheable());
            }
            let place = inv
                .source(&iri(&format!("urn:resmud:character:id:{key}:place")))
                .await?;
            let room = String::from_utf8_lossy(&place.bytes).trim().to_string();
            if !is_key(&room) {
                return Err(Error::NotFound(format!("the {key} is in no room here")));
            }
            let realm = inv
                .source(&iri(&format!("urn:resmud:room:id:{room}:realm")))
                .await?;
            Ok(text(String::from_utf8_lossy(&realm.bytes).trim().to_string()).cacheable())
        })
    })
    .with_description(
        Description::new(id)
            .title("The realm a character is in")
            .summary(
                "The key of the home realm of the room the character's atom places it in, as \
                 plain text; in a host of one realm, that realm.",
            )
            .verb(Verb::Source)
            .verb(Verb::Meta)
            .input(
                ArgSpec::new("character")
                    .summary("the character's key")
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

/// Whether `realms` may be hosted together, read once from their directories when the host
/// opens: at least one realm, all at one base, no key twice. A host of several also needs:
///
/// - no room or thing key held by two realms' directories, since the union would read only
///   the first;
/// - a world list in each realm;
/// - every room or thing line of a realm's list (`urn:resmud:room:id:{key}`,
///   `urn:resmud:thing:id:{key}`) naming a file in that realm's own directory, and no realm's
///   room or thing named by another realm's list, so a thing's home is the realm that holds
///   it. Lines for characters, contents and what characters carry are not checked: a character
///   belongs to no realm, and a contents atom may not have a file yet.
///
/// - every room's contents atom (`content/{room}.ttl`) in the realm that holds the room;
/// - every thing a realm's directory holds named by that realm's own list (D-15): a thing no
///   list names would have no home realm, so no realm could judge it, and carried across a
///   border it would refuse every crossing with nothing a player could do about it.
///
/// A room no list names is allowed: it has no home realm, so whatever needs one fails closed
/// (a way into it leads nowhere this world holds).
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
    if realms.len() == 1 {
        return Ok(());
    }
    // Which realm's directory holds each room and thing key.
    let mut holders: BTreeMap<(&str, String), &str> = BTreeMap::new();
    for realm in realms {
        for kind in LISTED {
            for key in keys_in(&realm.root().join(kind)) {
                if let Some(other) = holders.insert((kind, key.clone()), realm.id()) {
                    return Err(refused(format!(
                        "{} and {} both hold the {key}, so they cannot be hosted together",
                        said(other),
                        said(realm.id())
                    )));
                }
            }
        }
    }
    // A room's contents are kept by the realm that holds the room: a stray contents atom in
    // another realm, earlier in host order, is what the union would read and write for it
    // (IN-05 of the phase 4 review).
    for realm in realms {
        for room in keys_in(&realm.root().join("content")) {
            if holders.get(&("room", room.clone())) != Some(&realm.id()) {
                return Err(refused(format!(
                    "{} keeps what the {room} contains, but {} holds no {room}",
                    said(realm.id()),
                    said(realm.id())
                )));
            }
        }
    }
    // Each room and thing key a realm's own list names, for that realm.
    let mut listed: Vec<(&str, String)> = Vec::new();
    for realm in realms {
        let list = std::fs::read_to_string(realm.root().join("world.txt")).map_err(|_| {
            refused(format!(
                "{} has no world list it can read, so it cannot be hosted with another realm",
                said(realm.id())
            ))
        })?;
        for line in list.lines().map(str::trim) {
            let Some((kind, key)) = LISTED.iter().find_map(|kind| {
                line.strip_prefix(&format!("urn:resmud:{kind}:id:"))
                    .filter(|key| is_key(key))
                    .map(|key| (*kind, key))
            }) else {
                continue;
            };
            match holders.get(&(kind, key.to_string())) {
                Some(holder) if *holder == realm.id() => {
                    listed.push((kind, key.to_string()));
                }
                Some(holder) => {
                    return Err(refused(format!(
                        "{}'s world list names the {key}, which {} holds",
                        said(realm.id()),
                        said(holder)
                    )))
                }
                None => {
                    return Err(refused(format!(
                        "{}'s world list names the {key}, but {} holds no {key}",
                        said(realm.id()),
                        said(realm.id())
                    )))
                }
            }
        }
    }
    // A thing no list names would have no home realm, so no realm could judge it, and one
    // carried across a border would refuse every crossing (D-15): refused here, by name.
    for ((kind, key), holder) in &holders {
        if *kind == "thing" && !listed.iter().any(|(k, named)| k == kind && named == key) {
            return Err(refused(format!(
                "{} holds the {key}, but no world list names it, so it would have no home realm",
                said(holder)
            )));
        }
    }
    Ok(())
}

/// The key of every `.ttl` file in `dir` whose name is a key; none for a directory that is not
/// there.
fn keys_in(dir: &std::path::Path) -> Vec<String> {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return Vec::new();
    };
    let mut keys: Vec<String> = entries
        .filter_map(|entry| entry.ok())
        .filter_map(|entry| {
            entry
                .file_name()
                .to_str()
                .and_then(|name| name.strip_suffix(".ttl"))
                .filter(|key| is_key(key))
                .map(str::to_string)
        })
        .collect();
    keys.sort();
    keys
}
