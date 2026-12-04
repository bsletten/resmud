//! `go`, `take` and `drop`: the three moves, each of which rewrites the atoms it touches or
//! refuses.
//!
//! **Why this is code.** Each changes state and can refuse, and a refusal is part of its
//! contract: a generic composer cannot say *no*. Everything else each one needs is a name:
//! the actor's place (`urn:resmud:character:id:{c}:place`), where an exit leads and whether an
//! atom holds a thing (stored queries), and each rewritten atom (the stored `relocate`, `put`
//! and `remove` CONSTRUCTs). The only things an edge does itself are decide, order the writes
//! and write the answers to the atoms' files.
//!
//! **Where things are.** A room's contents are an atom of their own
//! (`urn:resmud:room:id:{room}:content`, the file `content/{room}.ttl`), and so is what a
//! character carries (`urn:resmud:character:id:{c}:carries`, `carries/{c}.ttl`). A thing's own
//! atom says only what it is. A character's place stays in the character's atom, so `go`
//! rewrites one atom. `take` and `drop` rewrite two, the atom the thing leaves and the atom
//! it joins, and the kernel's cut of those two files is what makes the views that read them
//! recompute, and nothing else.
//!
//! **Whose atoms.** A character's atom (`character/{c}.ttl`) and what it carries
//! (`carries/{c}.ttl`) live beside `realm/`, outside every realm (travel decision 1), under
//! the same names. A move only ever writes the MOVER's own: `go` the mover's character atom,
//! `take` and `drop` the mover's carries atom, each named from the caller's own principal, so
//! no move can name another character's atom. That is why the moves need no check of whose
//! atom it is; the verb runner, which can name anyone's, has one.
//!
//! **The two writes.** Files have no transaction, so a failure between the writes must be
//! visible, never silent:
//!
//! 1. The destination is written FIRST, then the thing is removed from the source, so a
//!    failure between one move's two writes leaves the thing listed in two places, never
//!    nowhere. A player who meets it is told so, in words, and told the move that puts it
//!    right. That is a promise about one move. Two opposite moves of a thing already listed in
//!    two places, run at once, can still leave it nowhere (item 3).
//! 2. Every write carries `if-match`: the content id of the atom as the edge read it, which
//!    `ikigai-fs` (0.4.2) checks under a lock and refuses with `Conflict` when the file has
//!    changed since. A destination that changed is read again and the move retried, a few
//!    times; nothing has been written yet. A source that changed is read again too, and if the
//!    thing is still there it is removed from the new version.
//! 3. A move that does not take the thing out of its source gives back what it added. If the
//!    source no longer holds it, someone else moved it first; if the source kept changing,
//!    nothing was taken out of it. Either way the move is refused, as a lost race or as an atom
//!    that kept changing, and the thing is taken back out of the destination, but only when
//!    this move's own write is what put it there: `put` says whether it added the thing,
//!    judged from the version its `if-match` wrote over. A destination that already listed
//!    the thing gets nothing taken back. Giving back what another move added is how one player
//!    sending the same take twice at once lost the lamp (CR-01 of the phase 3 review): the
//!    second take's `put` added nothing, the first took the lamp out of the room, and the
//!    second then took the lamp the first had put back out of the carries atom.
//!
//!    So each move also reads, before it writes, whether the destination already lists the
//!    thing. One that did is mending a move that stopped halfway ("drop it to put it right"),
//!    and goes on to take the thing out of its source. One that did not, and whose `put` then
//!    finds it listed, met another move putting the same thing in the same place since it
//!    looked (the same player's, since only a player's own moves put things in what they
//!    carry, and only a move that finds the thing where it was takes it out): it leaves the
//!    source to that move and is refused as one with nothing left to do ("you already carry
//!    the lamp"). Either way the destination is left as the other move made it.
//!
//!    The take-back is judged by its `if-match` write alone, never skipped on a read saying
//!    the destination does not hold the thing: removing a thing an atom does not list writes
//!    the atom as it was, which is harmless, and a wrong read would leave the thing in two
//!    places. Only a write that truly failed (anything but a `Conflict`, which writes nothing)
//!    leaves the thing in two places, and the player is told so (bsletten/resmud#19: a loser
//!    whose read of the source ended in a `Conflict` was told "two places" and kept the thing,
//!    though the winner had it). So a refused move does not leave the thing nowhere, as far
//!    as its reads are current (item 4). It does not always leave the atoms as they were: the
//!    source may have changed under it.
//!
//!    What the mend does not cover. The same move sent twice at once is mended, in every
//!    round the tests run. One interleaving, read from the code and not observed, could still
//!    lose the thing: a second move that looks after the first move's `put` and before its
//!    remove sees the thing in both places, mends, and takes it out of the source, so the
//!    first finds the source empty and takes back what it added. Opposite moves lose it
//!    outright (bsletten/resmud#24, open, and older than this rule): while a thing is listed
//!    in two places, a `take` and a `drop` of it sent at once each find it already where they
//!    put it, so each mends by taking it out of where it was, which is where the other means
//!    to leave it. Both answer success and no atom lists the thing. `if-match` cannot see
//!    this, since each write is current against its own file. The proposed claim atom would
//!    (the design's "Open decision: one claim per thing").
//! 4. Reading a file can itself end in `Conflict`. `ikigai-fs` keeps a cached read of a
//!    file, and a read of it ends in `Conflict` ("changed while read", naming the file) when
//!    another writer replaced the file and the kernel has not yet cut that cached read, which
//!    it does only once that write returns. A version read, and a question about what an atom
//!    holds, is read again, a few times, and then refused in a sentence that names no file.
//!    Each judgment reads the file's version first and the atom's composition after it, and
//!    trusts that the composition is no older than that version: one older would pass the
//!    `if-match` with content built from what came before (deferred: WR-07 of the phase 3
//!    review, read from `ikigai-fs`'s docs and not reproduced).
//! 5. A destination the realm keeps no file for yet (a room with no contents atom, read as
//!    empty) is created by the move create-only, `if-none-match=*`, since there is no version
//!    to name: `ikigai-fs` 0.4.2 writes it only if no file is there, and answers `Conflict`
//!    (writing nothing) when another writer created it first, between this move's read and
//!    its write or while the write was in flight. The move then reads it again and puts the
//!    thing in the file that is there, as for a lost `if-match`, so nothing another writer
//!    placed there is replaced (review WR-08).
//!
//! | case | error |
//! |---|---|
//! | a caller with no character (no principal) | `Denied` |
//! | no direction or thing given, or a blank one | `MissingArgument` |
//! | `go` a bearing that is not a direction | `InvalidArgument` |
//! | `take`/`drop` a thing whose name is not a key | `InvalidArgument` |
//! | `go` where there is no exit that way | `Conflict` |
//! | `take` a thing that is not here, or does not exist | `Conflict` |
//! | `drop` a thing the actor does not carry | `Conflict` |
//! | `take`/`drop` that loses a race for the thing, or for an atom that kept changing | `Conflict` |
//! | `take`/`drop` whose thing another move put where it was going since it looked | `Conflict` |
//! | `take`/`drop` whose second write, or whose take-back, failed: the thing is in two places | `Conflict` |
//!
//! Every refusal names things by the word a player sees (`the lamp`, `the kitchen`), never
//! by IRI; a door shows a player [`crate::refusal`] of it.

use ikigai_core::{
    ActionSpec, ArgRef, ArgSpec, AsyncFnEndpoint, Capability, Description, Error, FailureClass,
    Invocation, ReprType, Representation, Request, Result, Verb,
};
use serde_json::json;

use crate::query::{construct, reread, select, text, uri};
use crate::{character_iri, iri, is_key, CAP_PLAY, DIRECTIONS, SPACE_VOCABULARY, VOCABULARY};

const XSD_STRING: &str = "http://www.w3.org/2001/XMLSchema#string";

/// The refusal for a caller who plays no character of this realm.
pub(crate) const NOT_PLAYING: &str =
    "you are not playing a character in this realm, so you cannot act in it";

/// The character a capability plays: its principal, if that is a character's name.
pub(crate) fn playing(capability: &Capability) -> Option<&str> {
    capability
        .principal()
        .and_then(|principal| principal.strip_prefix("urn:resmud:character:id:"))
        .filter(|key| is_key(key))
}

/// The character the caller plays: its principal, which must be a character's name.
pub(crate) fn actor(inv: &Invocation<'_>) -> Result<String> {
    playing(inv.capability)
        .map(str::to_string)
        .ok_or_else(|| Error::Denied(NOT_PLAYING.into()))
}

/// The key of the room `character` is in, read through its `:place` composition. A
/// character the realm has no atom for is not playing in it.
pub(crate) async fn place(inv: &Invocation<'_>, character: &str) -> Result<String> {
    let answer = match inv
        .source(&iri(&format!("{}:place", character_iri(character))))
        .await
    {
        Ok(answer) => answer,
        Err(Error::NotFound(_) | Error::Unresolved(_)) => {
            return Err(Error::Denied(NOT_PLAYING.into()))
        }
        Err(e) => return Err(e),
    };
    let room = String::from_utf8_lossy(&answer.bytes).trim().to_string();
    if is_key(&room) {
        Ok(room)
    } else {
        Err(Error::Conflict(
            "you are nowhere: no room in this realm holds you".into(),
        ))
    }
}

/// The refusal for `raw`, given where the name of a thing was wanted.
pub(crate) fn not_a_thing(raw: &str) -> Error {
    Error::InvalidArgument {
        name: "content".into(),
        detail: format!(
            "\"{raw}\" is not the name of a thing: say it the way look shows it, such as lamp"
        ),
    }
}

/// The content argument, trimmed. A blank one is a word left out (`MissingArgument`), as an
/// absent one is: the `ikigai` REPL sends a `sink` with nothing after its target as EMPTY
/// content, never as none, so `go` alone at the door reaches an edge as `content=""`.
pub(crate) fn word<'a>(inv: &'a Invocation<'_>) -> Result<&'a str> {
    let raw = inv.inline_str("content")?.trim();
    if raw.is_empty() {
        Err(Error::MissingArgument("content".into()))
    } else {
        Ok(raw)
    }
}

/// The content argument as a key (a thing's name), or `InvalidArgument` saying why not.
fn thing_arg(inv: &Invocation<'_>) -> Result<String> {
    let raw = word(inv)?;
    if is_key(raw) {
        Ok(raw.to_string())
    } else {
        Err(not_a_thing(raw))
    }
}

/// Rewrite `atom` (whose subject is `subject`) so that `holder` holds `subject` by `how`,
/// and write it to `file`.
async fn relocate(
    inv: &Invocation<'_>,
    atom: &str,
    holder: &str,
    how: &str,
    file: &str,
) -> Result<()> {
    let turtle = construct(
        inv,
        "relocate",
        atom,
        json!({
            "atom": uri(atom),
            "subject": uri(atom),
            "holder": uri(holder),
            "how": uri(how),
        }),
    )
    .await?;
    let write = Request::new(Verb::Sink, iri(file))
        .with_arg("content", ArgRef::Inline(turtle.into_bytes()));
    inv.issue(write).await?;
    Ok(())
}

/// How many times a move, or a verb, reads an atom again after `if-match` found it changed.
pub(crate) const ATTEMPTS: usize = 4;

/// One atom of where things are: a room's contents, or what a character carries.
struct Holding {
    /// The holder's name: `urn:resmud:room:id:kitchen`, `urn:resmud:character:id:alice`.
    holder: String,
    /// How it holds a thing: `rms:contains` or `rm:carries`, as an IRI.
    how: String,
    /// The atom's public name, which every query reads.
    atom: String,
    /// The atom's file, which the edge writes.
    file: String,
    /// Where a thing it holds is, in a player's words: "in the kitchen", "with you".
    place: String,
}

impl Holding {
    /// What room `room` contains.
    fn room(room: &str) -> Holding {
        let holder = format!("urn:resmud:room:id:{room}");
        Holding {
            atom: format!("{holder}:content"),
            holder,
            how: format!("{SPACE_VOCABULARY}contains"),
            file: format!("urn:file:content/{room}.ttl"),
            place: format!("in the {room}"),
        }
    }

    /// What character `character` carries, said to that character.
    fn carried(character: &str) -> Holding {
        let holder = character_iri(character);
        Holding {
            atom: format!("{holder}:carries"),
            holder,
            how: format!("{VOCABULARY}carries"),
            file: format!("urn:file:carries/{character}.ttl"),
            place: "with you".into(),
        }
    }

    /// The bindings naming this atom and `thing` in it, for `put` and `remove`. A query is
    /// given exactly the variables it names: `urn:sparql:*` refuses any other.
    fn bindings(&self, thing: &str) -> serde_json::Value {
        json!({
            "atom": uri(&self.atom),
            "holder": uri(&self.holder),
            "how": uri(&self.how),
            "thing": uri(thing),
        })
    }
}

/// Whether `at` holds `thing` (a thing's name), read from that one atom. A read that ends in
/// `Conflict` is read again (`query::reread`), and then refused in words.
async fn holds(inv: &Invocation<'_>, at: &Holding, thing: &str) -> Result<bool> {
    let lines = reread(
        || {
            select(
                inv,
                ArgRef::Reference(iri("urn:resmud:query:id:holds")),
                &at.atom,
                json!({ "subject": uri(&at.holder), "how": uri(&at.how), "thing": uri(thing) }),
            )
        },
        || {
            format!(
                "everything {} kept changing while it was read: try again",
                at.place
            )
        },
    )
    .await?;
    Ok(!lines.is_empty())
}

/// The content id of the file `file` (`urn:file:…`) as it is now: the `if-match` its next
/// write carries. It is the id of the bytes alone, which `ikigai-fs` accepts whatever media
/// type it reads the file as. `None` when the realm keeps no file for it yet: an atom of
/// where things are holds nothing, and the next write creates it.
///
/// A read that ends in `Conflict` is read again, a few times: `ikigai-fs` ends a read of its
/// cached file in `Conflict` when another writer replaced the file and the kernel has not yet
/// cut that cached read, which it does once that write returns (bsletten/resmud#19). After
/// that it is `Conflict`, and nothing was written.
pub(crate) async fn version(inv: &Invocation<'_>, file: &str) -> Result<Option<String>> {
    for _ in 0..ATTEMPTS {
        match inv.source(&iri(file)).await {
            Ok(answer) => {
                return Ok(Some(
                    Representation::new(ReprType::new("application/octet-stream"), answer.bytes)
                        .content_id()
                        .to_string(),
                ))
            }
            Err(Error::NotFound(_)) => return Ok(None),
            Err(Error::Conflict(_)) => continue,
            Err(e) => return Err(e),
        }
    }
    Err(Error::Conflict("it kept changing while it was read".into()))
}

/// Rewrite `at` by the stored CONSTRUCT `query` (`put` or `remove`) with `thing`, and write
/// it, but only while the file is still the version `if_match`. With no version (the file is
/// not there) the write creates it, create-only (`if-none-match=*`): `ikigai-fs` refuses it
/// as `Conflict` if another writer created the file first.
async fn rewrite(
    inv: &Invocation<'_>,
    at: &Holding,
    query: &str,
    thing: &str,
    if_match: Option<&str>,
) -> Result<()> {
    let turtle = construct(inv, query, &at.atom, at.bindings(thing)).await?;
    let mut write = Request::new(Verb::Sink, iri(&at.file))
        .with_arg("content", ArgRef::Inline(turtle.into_bytes()));
    write = match if_match {
        Some(id) => write.with_arg("if-match", ArgRef::Inline(id.as_bytes().to_vec())),
        None => write.with_arg("if-none-match", ArgRef::Inline(b"*".to_vec())),
    };
    inv.issue(write).await?;
    Ok(())
}

/// Put `thing` in `at`, reading it again while `if-match` finds it changed: `Ok(true)` when
/// this write added it, `Ok(false)` when the version it wrote over already listed it. Whether
/// it was listed is read after the version, so a later version than the one read fails the
/// write's `if-match` and is judged again. Nothing else has been written when this fails.
async fn put(inv: &Invocation<'_>, at: &Holding, thing: &str, key: &str) -> Result<bool> {
    for _ in 0..ATTEMPTS {
        let id = match version(inv, &at.file).await {
            Err(Error::Conflict(_)) => continue,
            read => read?,
        };
        // No file: it holds nothing, so this write adds the thing.
        let listed = match id {
            None => false,
            Some(_) => match holds(inv, at, thing).await {
                Err(Error::Conflict(_)) => continue,
                read => read?,
            },
        };
        match rewrite(inv, at, "put", thing, id.as_deref()).await {
            Err(Error::Conflict(_)) => continue,
            // Creating the file, which another writer created first: `ikigai-fs` 0.4.2 answers
            // that as `Conflict` (above); an older one answered `Endpoint`. Read it again.
            Err(e @ Error::Endpoint(_)) if id.is_none() => {
                if version(inv, &at.file).await?.is_some() {
                    continue;
                }
                return Err(e);
            }
            Err(e) => return Err(e),
            Ok(()) => return Ok(!listed),
        }
    }
    Err(Error::Conflict(format!(
        "everything {} kept changing while you moved the {key}, so nothing moved: try again",
        at.place
    )))
}

/// Take `thing` out of `at`. `Ok(false)` when it is not there any more (someone else moved
/// it first); `Conflict` when the atom kept changing, and nothing was written; any other
/// error when the write failed.
async fn remove(inv: &Invocation<'_>, at: &Holding, thing: &str) -> Result<bool> {
    for _ in 0..ATTEMPTS {
        // The version first, then whether the thing is in it: a later version than the one
        // read fails the `if-match` below, so the removal is judged on what it rewrites.
        let Some(id) = version(inv, &at.file).await? else {
            // No file: it holds nothing, so the thing is not there.
            return Ok(false);
        };
        if !holds(inv, at, thing).await? {
            return Ok(false);
        }
        match rewrite(inv, at, "remove", thing, Some(&id)).await {
            Err(Error::Conflict(_)) => continue,
            Err(e) => return Err(e),
            Ok(()) => return Ok(true),
        }
    }
    Err(Error::Conflict("it kept changing".into()))
}

/// Take `thing` back out of `at`, which this move's own write added it to. Judged by the
/// `if-match` write alone, never skipped on a read saying `at` does not hold it: removing a
/// thing an atom does not list writes the atom as it was, which is harmless, and a read that
/// is wrong would leave the thing in two places.
async fn take_back(inv: &Invocation<'_>, at: &Holding, thing: &str) -> Result<()> {
    for _ in 0..ATTEMPTS {
        let id = match version(inv, &at.file).await {
            Err(Error::Conflict(_)) => continue,
            read => read?,
        };
        // No file: it holds nothing, so there is nothing to take back.
        let Some(id) = id else { return Ok(()) };
        match rewrite(inv, at, "remove", thing, Some(&id)).await {
            Err(Error::Conflict(_)) => continue,
            done => return done,
        }
    }
    Err(Error::Conflict("it kept changing".into()))
}

/// Move the thing `key` from `from` to `to`: the destination first, then the source, so a
/// failure between them leaves it in both, never in neither. `there` is whether the
/// destination listed the thing when the move looked, before it wrote anything. `mend` is the
/// word that puts a thing listed in both places right (`drop` after a take), `lost` the
/// refusal when someone else moved it first, and `already` the refusal when another move put
/// it in the destination since this one looked, so this one has nothing left to do.
#[allow(clippy::too_many_arguments)]
async fn shift(
    inv: &Invocation<'_>,
    key: &str,
    from: &Holding,
    to: &Holding,
    there: bool,
    mend: &str,
    lost: String,
    already: String,
) -> Result<()> {
    let thing = format!("urn:resmud:thing:id:{key}");
    let added = put(inv, to, &thing, key).await?;
    // Listed now, though not when this move looked: another move put it here meanwhile, and
    // that move takes it out of the source. Taking it out here too would leave that move
    // nothing to take, and its take-back would leave the thing nowhere.
    if !added && !there {
        return Err(Error::Conflict(already));
    }
    let two_places = || {
        Error::Conflict(format!(
            "the move did not finish: the {key} is in two places now, {} and {}; {mend} it to \
             put it right",
            to.place, from.place
        ))
    };
    let refused = match remove(inv, from, &thing).await {
        Ok(true) => return Ok(()),
        // Someone else moved it first.
        Ok(false) => lost,
        // The source kept changing, and nothing was taken out of it (bsletten/resmud#19).
        Err(Error::Conflict(_)) => format!(
            "everything {} kept changing while you moved the {key}, so nothing moved: try again",
            from.place
        ),
        // The write failed: the thing is in both places, and the player is told so.
        Err(_) => return Err(two_places()),
    };
    // The destination listed it before this move wrote anything: nothing there is this
    // move's to give back.
    if !added {
        return Err(Error::Conflict(refused));
    }
    // This move added it, and did not take it out of its source: give it back.
    match take_back(inv, to, &thing).await {
        Ok(()) => Err(Error::Conflict(refused)),
        Err(_) => Err(two_places()),
    }
}

fn description(id: &str, summary: &str, content: &str) -> Description {
    Description::new(id)
        .title(id)
        .summary(summary)
        .verb(Verb::Sink)
        .verb(Verb::Meta)
        .action(
            ActionSpec::new(Verb::Sink)
                .summary(summary)
                .requires(CAP_PLAY)
                .input(ArgSpec::new("content").summary(content).class(XSD_STRING))
                .output("text/plain;charset=utf-8")
                .fails(FailureClass::Denied)
                .fails(FailureClass::Permanent),
        )
}

/// `urn:resmud:verb:name:go`: walk through the exit on one bearing (`content`: `east`).
pub fn go() -> AsyncFnEndpoint {
    AsyncFnEndpoint::new("resmud-go", |inv| {
        Box::pin(async move {
            let me = actor(inv)?;
            let bearing = word(inv)?.to_string();
            if !DIRECTIONS.contains(&bearing.as_str()) {
                return Err(Error::InvalidArgument {
                    name: "content".into(),
                    detail: format!(
                        "\"{bearing}\" is not a direction: say north, south, east, west, up or down"
                    ),
                });
            }
            let room = place(inv, &me).await?;
            let room_iri = format!("urn:resmud:room:id:{room}");
            let to = select(
                inv,
                ArgRef::Reference(iri("urn:resmud:query:id:exit-to")),
                &room_iri,
                json!({
                    "subject": uri(&room_iri),
                    "bearing": uri(&format!("{SPACE_VOCABULARY}{bearing}")),
                }),
            )
            .await?;
            let Some(to) = to.into_iter().next() else {
                return Err(Error::Conflict(format!(
                    "there is no exit {bearing} from the {room}: look to see the exits"
                )));
            };
            let me_iri = character_iri(&me);
            relocate(
                inv,
                &me_iri,
                &to,
                &format!("{SPACE_VOCABULARY}contains"),
                &format!("urn:file:character/{me}.ttl"),
            )
            .await?;
            let to_key = to.strip_prefix("urn:resmud:room:id:").unwrap_or(&to);
            Ok(text(format!("You go {bearing}, to the {to_key}.")))
        })
    })
    .with_description(description(
        "resmud-go",
        "Walk through the exit on one bearing, out of the room you are in.",
        "the bearing to walk: north, south, east, west, up or down",
    ))
}

/// `urn:resmud:verb:name:take`: pick up a thing that is in your room (`content`: `lamp`).
pub fn take() -> AsyncFnEndpoint {
    AsyncFnEndpoint::new("resmud-take", |inv| {
        Box::pin(async move {
            let me = actor(inv)?;
            let thing = thing_arg(inv)?;
            let room = place(inv, &me).await?;
            let here = Holding::room(&room);
            let mine = Holding::carried(&me);
            let name = format!("urn:resmud:thing:id:{thing}");
            let carried = holds(inv, &mine, &name).await?;
            if !holds(inv, &here, &name).await? {
                return Err(Error::Conflict(if carried {
                    format!("you already carry the {thing}")
                } else {
                    format!("the {thing} is not here: look to see what is in the {room}")
                }));
            }
            shift(
                inv,
                &thing,
                &here,
                &mine,
                carried,
                "drop",
                format!("someone else took the {thing} first: look to see what is in the {room}"),
                format!("you already carry the {thing}"),
            )
            .await?;
            Ok(text(format!("You take the {thing}.")))
        })
    })
    .with_description(description(
        "resmud-take",
        "Pick up a thing that is in the room you are in.",
        "the key of the thing to take, such as lamp",
    ))
}

/// `urn:resmud:verb:name:drop`: put down a thing you carry (`content`: `lamp`).
pub fn drop() -> AsyncFnEndpoint {
    AsyncFnEndpoint::new("resmud-drop", |inv| {
        Box::pin(async move {
            let me = actor(inv)?;
            let thing = thing_arg(inv)?;
            let room = place(inv, &me).await?;
            let mine = Holding::carried(&me);
            let here = Holding::room(&room);
            let name = format!("urn:resmud:thing:id:{thing}");
            if !holds(inv, &mine, &name).await? {
                return Err(Error::Conflict(format!(
                    "you do not carry the {thing}: look to see what you carry"
                )));
            }
            let there = holds(inv, &here, &name).await?;
            shift(
                inv,
                &thing,
                &mine,
                &here,
                there,
                "take",
                format!(
                    "the {thing} left your hands before you could drop it: look to see where it is"
                ),
                format!("the {thing} is already in the {room}"),
            )
            .await?;
            Ok(text(format!("You drop the {thing}.")))
        })
    })
    .with_description(description(
        "resmud-drop",
        "Put down a thing you carry, in the room you are in.",
        "the key of the thing to drop, such as lamp",
    ))
}
