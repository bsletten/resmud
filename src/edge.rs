//! `go`, `take` and `drop`: the three moves, each of which rewrites the atoms it touches or
//! refuses.
//!
//! **Why this is code.** Each changes state and can refuse, and a refusal is part of its
//! contract: a generic composer cannot say *no*. Everything else each one needs is a name:
//! the actor's place (`urn:resmud:character:id:{c}:place` for `take` and `drop`, which a host
//! of several realms answers only where the realm of it admits her, D-17; for `go`, the stored
//! `place` query over her own atom, never judged where she stands, D-19), where an exit leads
//! and whether an atom holds a thing (stored queries), and each rewritten atom (the stored
//! `relocate`, `put` and `remove` CONSTRUCTs). The only things an edge does itself are decide,
//! order the writes and write the answers to the atoms' files.
//!
//! **The border.** An exit whose room is in another realm is a border, and `go` is the one
//! edge that crosses it (docs/design/travel.md, "Code": the border is the only new code that
//! writes). It decides and can refuse, and it writes, so it is an edge; everything it reads is
//! a name. In order, from where the traveler is, read from her own atom and never judged there:
//! a traveler can always leave, so the realm she stands in does not stop her going (D-19), and
//! the realm she goes into judges her at its border, as every crossing is judged:
//!
//! 1. the exit on that bearing, and the room it leads to, which this world must hold, in a
//!    realm it hosts (a room's home realm, `urn:resmud:room:id:{room}:realm`); a way that leads
//!    anywhere else is refused, never walked into;
//! 2. who is asking: the grant to play itself, `urn:cap:resmud:play`, on every move (D-13),
//!    refused as `Denied` naming the grant and never the traveler. Within one realm, nothing
//!    more. Into another:
//!    1. who is asking was judged above, before any portal or customs is read;
//!    2. the way: the one portal (`urn:resmud:portal:id:{portal}`, an atom only the operator
//!       writes) that both realms' sealed atoms accept (`rml:accepts`, the stored `accepts`)
//!       and that joins this exit and an exit of the room it leads to (`rml:joins`, the stored
//!       `joins`). None is `Conflict`; two or more both realms accept that join this pair of
//!       realms are two ways between one pair of realms, which opens neither (D-04), while
//!       one that joins another pair, or that nothing serves, is not counted;
//!    3. what she is: the destination's customs over the traveler herself, judged as a thing
//!       by her own closure in that realm
//!       (`urn:resmud:realm:id:{realm}:customs:character:id:{c}`): her own atom read by the
//!       core and space vocabularies, never her player, her standing or a face (travel.md,
//!       "Customs judge what you carry, never who you are"). A refusal is `Conflict` in the
//!       shape's own words ("You cannot go west: the war golem is a weapon, and the first realm
//!       admits none."), nothing is written, and what she carries is not judged; customs that
//!       cannot judge her refuse the crossing, said of her ("cannot judge what you are");
//!    4. what she brings in: the destination's customs over each thing she carries, through
//!       its closure in that realm (`urn:resmud:realm:id:{realm}:customs:thing:id:{thing}`).
//!       Only an answer that says `rml:customs` and no `rml:refusal` admits a thing. A thing
//!       the destination refuses STAYS BEHIND (D-01): the crossing is not refused, and she is
//!       told so, one sentence per thing by the word she saw for it in the realm she leaves,
//!       its face there (Q10: "The wand stays behind in the grove."). A thing that cannot be
//!       judged refuses the whole crossing, before any write (fail closed: an error is never
//!       an admission, and never a thing left behind either);
//! 3. one write: her own character atom, and nothing else. A realm can only refuse what she
//!    brings in, never hold her: she and what she carries belong to no realm.
//!
//! **Left behind is a resolution, not a write** (D-01, D-07). The carries atom is never
//! touched by a crossing. What she carries is asked again in the realm she is in: her
//! inventory, a look at a name (`sight`), and `take` and `drop` each read the current realm's
//! customs, so a thing the realm refuses is simply not there. `take` of a refused thing in a
//! room is refused exactly as a thing that is not here, `drop` of one she carries exactly as a
//! thing she does not carry, and nothing is written; walking back into a realm that admits it,
//! it is there again. Without the moves' check, a drop would put a thing in a room past its
//! realm's customs.
//!
//! **Each attempt is the whole border** (D-08). An attempt reads the version of her atom
//! (`character/{me}.ttl`) FIRST, then her place (the stored `place` over that atom), and judges
//! every step above from that read;
//! its one write carries `if-match` with that version. A `Conflict` means her atom changed
//! after the attempt read it (another `go`, or her own verb), so nothing it judged can be
//! trusted: it is thrown away, and the next attempt starts again from the version and the
//! place. `relocate` sends one write and never retries or reads a version itself, so no write
//! lands against a place the border did not judge. After a few attempts she does not move,
//! and is told so.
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
//!    right.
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
//!    None of that orders two moves whose writes are to different files: each write is current
//!    against its own, so `if-match` cannot see the other. While a thing was listed in two
//!    places, a `take` and a `drop` of it sent at once each mended by taking it out of where
//!    the other meant to leave it, and it was nowhere (bsletten/resmud#24). So the moves take
//!    turns ([`Turn`]): `go`, `take`, `drop` and the verb runner each hold their world's one
//!    turn from their first read to their last write. What is said here of a race then holds
//!    of a writer outside the turn (an editor, or another process), and of a move that stopped
//!    halfway, which the turn does not make one write.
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
//! | `go` a way that leads to a room this world does not hold, or in no realm it hosts | `Conflict` |
//! | `go` without the grant to play itself, within a realm or into another | `Denied` |
//! | `go` into another realm through no portal both realms accept, or through two | `Conflict` |
//! | `go` into a realm whose customs refuse the traveler herself | `Conflict` |
//! | `go` into a realm whose customs cannot judge the traveler or a thing she carries | `Conflict` |
//! | `go` whose atom kept changing, attempt after attempt | `Conflict` |
//! | `take`/`drop` in a room whose realm refuses her, or cannot judge her, in a host of several realms (never `go`: D-19) | `Conflict` |
//! | `take` a thing that is not here, does not exist, or the room's realm does not admit | `Conflict` |
//! | `drop` a thing the actor does not carry, or the realm she is in does not admit | `Conflict` |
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
use crate::sight::{admits, admits_named};
use crate::{character_iri, iri, is_key, CAP_PLAY, DIRECTIONS, SPACE_VOCABULARY, VOCABULARY};

const XSD_STRING: &str = "http://www.w3.org/2001/XMLSchema#string";

/// Whose turn it is to change where things are, in one world: `go`, `take`, `drop` and the verb
/// runner each hold it from their first read of the world to their last write, so what one of
/// them judged is still so when it writes (bsletten/resmud#24). One per world, made with its
/// space (`crate::realm_space`) and shared by the four; a clone is the same turn.
///
/// **Why this is code.** A lock is not a resource: it holds no state anyone may read, and no
/// name, `if-match` or composition makes two files' writes one step. It is one
/// kernel's alone, so it orders nothing between two kernels, or two processes, on one realm
/// directory, which the design does not have.
///
/// It is async: a move that waits holds no thread. A move that is dropped gives it back.
#[derive(Clone, Default)]
pub struct Turn(std::sync::Arc<futures::lock::Mutex<()>>);

impl Turn {
    /// Wait for the turn, and hold it until the answer is dropped. Never called while the turn
    /// is held: no move and no verb issues another.
    pub(crate) async fn mine(&self) -> futures::lock::MutexGuard<'_, ()> {
        self.0.lock().await
    }
}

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

/// The key of the room `character` is in, read through her `:place`
/// (`urn:resmud:character:id:{c}:place`): a composition in a host of one realm, and in a host of
/// several answered only where the realm of that room admits her (D-17), so `take` and `drop`
/// refuse, as every way she plays but `go` does, in a room whose realm refuses her. A
/// character the realm has no atom for is not playing in it.
pub(crate) async fn place(inv: &Invocation<'_>, character: &str) -> Result<String> {
    let answer = inv
        .source(&iri(&format!("{}:place", character_iri(character))))
        .await
        .map(|answer| String::from_utf8_lossy(&answer.bytes).into_owned());
    room_of(answer)
}

/// Where character `me` stands, for `go` alone (D-19): the stored `place` query over her own
/// atom, which is how a host of one realm composes her `:place`, and never the `:place` a host
/// of several realms judges (D-17). A traveler can always leave, so a realm that refuses her
/// where she stands stops everything she does there but going: the realm she goes into still
/// judges her at its own border ([`border`]), so leaving never carries her into a realm that
/// refuses her. Within the realm she stands in there is no border, so a way that stays in it is
/// walked as any is: she may have to cross the realm to reach a way out of it.
///
/// **Why this is code and not a second name.** An unjudged place bound under a name of its own
/// would be a place any reader could read: a look, a corridor or a template pointed at it would
/// be a way around D-17 for more than leaving. Read here, inside the one edge that may leave,
/// the exemption is `go`'s and nothing else's, and there is no new name to guard. What it reads
/// is no secret: her own atom says where she is.
async fn standing(inv: &Invocation<'_>, me: &str) -> Result<String> {
    let name = character_iri(me);
    let answer = select(
        inv,
        ArgRef::Reference(iri("urn:resmud:query:id:place")),
        &name,
        json!({ "subject": uri(&name) }),
    )
    .await
    .map(|lines| lines.join("\n"));
    room_of(answer)
}

/// The room a read of her place answered: its key, `Denied` for a character the realm has no
/// atom for (she is not playing in it), or `Conflict` for an answer that is not one room's key.
fn room_of(answer: Result<String>) -> Result<String> {
    let room = match answer {
        Ok(room) => room.trim().to_string(),
        Err(Error::NotFound(_) | Error::Unresolved(_)) => {
            return Err(Error::Denied(NOT_PLAYING.into()))
        }
        Err(e) => return Err(e),
    };
    if is_key(&room) {
        Ok(room)
    } else {
        Err(Error::Conflict(
            "you are nowhere: no room in this realm holds you".into(),
        ))
    }
}

/// [`place`], for `take` and `drop`: read again while the read meets her atom being replaced
/// ([`read_again`]), as `go` reads it again by throwing an attempt away, so a move racing her
/// own `go` is never told of a file. After [`ATTEMPTS`] reads, a sentence that names no file.
async fn placed(inv: &Invocation<'_>, character: &str) -> Result<String> {
    for _ in 0..ATTEMPTS {
        match place(inv, character).await {
            Err(e) if read_again(&e) => continue,
            read => return read,
        }
    }
    Err(Error::Conflict(
        "where you are kept changing while it was read: try again".into(),
    ))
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
/// and write it to `file`, but only while the file is still the version `if_match`: one
/// write, sent once. A `Conflict` (someone changed the file since that version was read) is
/// handed back to the caller as it is: this never reads a version itself and never tries
/// again, so no write can land against a place the caller did not judge (D-08).
async fn relocate(
    inv: &Invocation<'_>,
    atom: &str,
    holder: &str,
    how: &str,
    file: &str,
    if_match: &str,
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
        .with_arg("content", ArgRef::Inline(turtle.into_bytes()))
        .with_arg("if-match", ArgRef::Inline(if_match.as_bytes().to_vec()));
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

/// Whether `e` is a read that met a file being replaced while it read it, which `ikigai-fs`
/// (0.4.2) answers in two ways, each saying to read again: `Conflict` ("… changed while read;
/// read it again") when a body's file changed between its open and its end, and `Endpoint`
/// ("… changed on disk while the request was being served; retry") when the file was swapped
/// between its walk and its open. Matched by those words, since neither has a class of its
/// own; a refusal of ResMUD's own is plain words and never ends so. Measured under 04-03's
/// race gates: at the base, a `go` racing a verb or another `go` answered the second as is.
pub(crate) fn read_again(e: &Error) -> bool {
    match e {
        Error::Conflict(m) => m.ends_with("changed while read; read it again"),
        Error::Endpoint(m) => {
            m.ends_with("changed on disk while the request was being served; retry")
        }
        _ => false,
    }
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
            Err(e) if read_again(&e) => continue,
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
    // A read of the atom that met its file being swapped is a changed atom, as a lost
    // `if-match` is: nothing has been written yet, so the caller reads it again.
    let turtle = construct(inv, query, &at.atom, at.bindings(thing))
        .await
        .map_err(|e| {
            if read_again(&e) {
                Error::Conflict(format!("{} changed while read; read it again", at.atom))
            } else {
                e
            }
        })?;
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

/// The scope `go` declares as its floor: the family form of the grant to play, a presence
/// test. See [`go`] for what it admits and why it is not the exact grant.
pub const CAP_PLAY_FAMILY: &str = "urn:cap:resmud:play*";

fn description(id: &str, requires: &str, summary: &str, content: &str) -> Description {
    Description::new(id)
        .title(id)
        .summary(summary)
        .verb(Verb::Sink)
        .verb(Verb::Meta)
        .action(
            ActionSpec::new(Verb::Sink)
                .summary(summary)
                .requires(requires)
                .input(ArgSpec::new("content").summary(content).class(XSD_STRING))
                .output("text/plain;charset=utf-8")
                .fails(FailureClass::Denied)
                .fails(FailureClass::Permanent),
        )
}

/// A refusal of `go` on `bearing`, for the state saying no: "you cannot go west: …".
fn cannot(bearing: &str, why: impl std::fmt::Display) -> Error {
    Error::Conflict(format!("you cannot go {bearing}: {why}"))
}

/// The refusal after `go`'s last attempt: every attempt read her atom, judged the whole
/// border from that read, and found the atom changed when it wrote.
fn kept_changing(bearing: &str) -> Error {
    Error::Conflict(format!(
        "everything about you kept changing while you went {bearing}, so you did not move: try \
         again"
    ))
}

/// The refusal for a session that passed `go`'s family floor but does not hold the grant to
/// play itself: Denied, naming the grant and where the move leads, never the traveler. At a
/// border it says the crossing (D-09); within a realm, the going (D-13).
fn no_grant_to_play(bearing: &str, to: &str, crossing: bool) -> Error {
    let move_ = if crossing {
        format!("crossing into the {to}")
    } else {
        format!("going to the {to}")
    };
    Error::Denied(
        format!(
            "you may not go {bearing}: {move_} takes the grant to play, which this session does \
             not hold"
        )
        .into(),
    )
}

/// Where one attempt of `go` takes the traveler, once the border (if there is one) let her
/// through: the room's name and its key, and what stays behind, one sentence per thing the
/// destination's customs refuse, in the order of the words she saw for them.
struct Way {
    to: String,
    key: String,
    behind: Vec<String>,
}

/// The answer of a name that is a line of text, trimmed.
async fn line_of(inv: &Invocation<'_>, name: &str) -> Result<String> {
    let answer = inv.source(&iri(name)).await?;
    Ok(String::from_utf8_lossy(&answer.bytes).trim().to_string())
}

/// The portals realm `realm`'s sealed atom accepts (the stored `accepts`), one name each; none
/// when the atom cannot be read, so a realm that cannot be read opens nothing.
async fn accepted(inv: &Invocation<'_>, realm: &str) -> Vec<String> {
    let atom = format!("urn:resmud:realm:id:{realm}");
    select(
        inv,
        ArgRef::Reference(iri("urn:resmud:query:id:accepts")),
        &atom,
        json!({ "subject": uri(&atom) }),
    )
    .await
    .unwrap_or_default()
}

/// Whether the exits `joins` (a portal's `rml:joins`) join realms `here` and `there`: the home
/// realms of the rooms they are exits of are those two and no other. An exit is a room's by its
/// name (`urn:resmud:room:id:{room}:exit:…`, the room's own partition). An exit whose room
/// cannot be told, or whose room has no home realm here, could be this pair's for all the
/// border can read, so it counts (fail closed: one way too many shuts the border, never opens
/// a second way).
async fn joins_pair(inv: &Invocation<'_>, joins: &[String], (here, there): (&str, &str)) -> bool {
    let mut realms = Vec::new();
    for exit in joins {
        let Some(room) = exit
            .strip_prefix("urn:resmud:room:id:")
            .and_then(|rest| rest.split_once(':'))
            .map(|(room, _)| room)
            .filter(|room| is_key(room))
        else {
            return true;
        };
        match line_of(inv, &format!("urn:resmud:room:id:{room}:realm")).await {
            Ok(realm) if is_key(&realm) => realms.push(realm),
            _ => return true,
        }
    }
    realms.sort();
    realms.dedup();
    let mut pair = vec![here.to_string(), there.to_string()];
    pair.sort();
    realms == pair
}

/// The one portal that opens the exit `exit` of a room in realm `here` into room `to` (key
/// `to_key`) of realm `there`, or the refusal. Both realms must accept it; two or more
/// portals both realms accept that join this pair of realms are two ways between one pair of
/// realms, which opens neither (D-04); and the portal must join `exit` and an exit of `to`,
/// its other side. A portal both accept that joins another pair, or that nothing serves (an
/// acceptance of no way at all), is no second way between these two (WR-04 of the phase 4
/// review: one stray acceptance shut an unrelated border). Everything here is read from
/// names: the realm atoms (the stored `accepts`), the portals' atoms (the stored `joins`), the
/// home realms of the rooms they join, and the room it leads to (the stored `holds`).
async fn portal(
    inv: &Invocation<'_>,
    bearing: &str,
    (here, there): (&str, &str),
    exit: &str,
    (to, to_key): (&str, &str),
) -> Result<()> {
    let shut = || {
        cannot(
            bearing,
            format!("the way to the {to_key} is not open from both sides"),
        )
    };
    let theirs = accepted(inv, there).await;
    let both: Vec<String> = accepted(inv, here)
        .await
        .into_iter()
        .filter(|portal| theirs.contains(portal))
        .collect();
    // The ways both accept between this pair of realms, each with the two exits it joins.
    let mut ways = Vec::new();
    for portal in both {
        let joins = match select(
            inv,
            ArgRef::Reference(iri("urn:resmud:query:id:joins")),
            &portal,
            json!({ "subject": uri(&portal) }),
        )
        .await
        {
            Ok(joins) => joins,
            // Nothing serves it: accepted, but no way at all.
            Err(Error::NotFound(_) | Error::Unresolved(_)) => continue,
            Err(_) => return Err(shut()),
        };
        if joins_pair(inv, &joins, (here, there)).await {
            ways.push(joins);
        }
    }
    if ways.len() > 1 {
        let (here, there) = (
            crate::customs::said(inv, here).await,
            crate::customs::said(inv, there).await,
        );
        return Err(cannot(
            bearing,
            format!("more than one way joins {here} and {there}, so neither is open"),
        ));
    }
    // The two exits the one way joins: this one, and one of the room it leads to.
    let Some(joins) = ways.first() else {
        return Err(shut());
    };
    let other = match joins.as_slice() {
        [a, b] if a == exit => b,
        [a, b] if b == exit => a,
        _ => return Err(shut()),
    };
    let back = select(
        inv,
        ArgRef::Reference(iri("urn:resmud:query:id:holds")),
        to,
        json!({
            "subject": uri(to),
            "how": uri(&format!("{SPACE_VOCABULARY}exit")),
            "thing": uri(other),
        }),
    )
    .await
    .map_err(|_| shut())?;
    if back.is_empty() {
        return Err(shut());
    }
    Ok(())
}

/// What thing `key` is called in a sentence when it has no face to say it by: its atom's
/// label, when that is plain words, or its key.
async fn label_of(inv: &Invocation<'_>, key: &str) -> String {
    let atom = format!("urn:resmud:thing:id:{key}");
    select(
        inv,
        ArgRef::Inline(
            "SELECT ?thing ?line WHERE { ?thing <http://www.w3.org/2000/01/rdf-schema#label> \
             ?label BIND(STR(?label) AS ?line) } ORDER BY ?line LIMIT 1"
                .as_bytes()
                .to_vec(),
        ),
        &atom,
        json!({ "thing": uri(&atom) }),
    )
    .await
    .ok()
    .and_then(|lines| lines.into_iter().next())
    .map(|label| label.trim().to_string())
    .filter(|label| crate::is_plain(label) && !label.is_empty())
    .unwrap_or_else(|| key.to_string())
}

/// What thing `key` is called in realm `realm`, in a sentence: the label of its face there
/// (`urn:resmud:realm:id:{realm}:face:thing:id:{key}`), the word a player in that realm saw for
/// it (Q10), when that is plain words; else [`label_of`]. A read that met a file being
/// replaced is handed back, so the attempt reads again.
async fn face_word(inv: &Invocation<'_>, realm: &str, key: &str) -> Result<String> {
    let face = format!("urn:resmud:realm:id:{realm}:face:thing:id:{key}");
    let words = select(
        inv,
        ArgRef::Inline(
            format!(
                "SELECT ?line WHERE {{ ?thing <{}face> ?face . ?face \
                 <http://www.w3.org/2000/01/rdf-schema#label> ?label \
                 BIND(STR(?label) AS ?line) }} ORDER BY ?line LIMIT 1",
                crate::LOCAL_VOCABULARY
            )
            .into_bytes(),
        ),
        &face,
        json!({}),
    )
    .await;
    match words {
        Ok(words) => {
            if let Some(word) = words
                .into_iter()
                .next()
                .map(|word| word.trim().to_string())
                .filter(|word| crate::is_plain(word) && !word.is_empty())
            {
                return Ok(word);
            }
        }
        Err(e) if read_again(&e) => return Err(e),
        Err(_) => {}
    }
    Ok(label_of(inv, key).await)
}

/// Whether realm `realm` admits thing `key` by its customs
/// (`urn:resmud:realm:id:{realm}:customs:thing:id:{key}`): `Ok(true)` for an answer that says
/// `rml:customs` and no `rml:refusal`, `Ok(false)` for a refusal, and the read's error when it
/// cannot be judged, which is never an admission.
async fn judged(inv: &Invocation<'_>, realm: &str, key: &str) -> Result<bool> {
    let answer = inv
        .source(&iri(&format!(
            "urn:resmud:realm:id:{realm}:customs:thing:id:{key}"
        )))
        .await?;
    Ok(admits(&answer.bytes, realm, key))
}

/// Whether the realm of room `room` admits thing `key`, for a move in that room: anything but
/// an admission (a refusal, a room with no home realm, customs that cannot judge) is no, so a
/// thing the realm does not admit is never moved there (fail closed).
async fn here_admits(inv: &Invocation<'_>, room: &str, key: &str) -> bool {
    let Ok(realm) = line_of(inv, &format!("urn:resmud:room:id:{room}:realm")).await else {
        return false;
    };
    is_key(&realm) && judged(inv, &realm, key).await.unwrap_or(false)
}

/// The refusal for a crossing into realm `there` (as [`crate::customs::said`] says it) whose
/// customs cannot judge `what` ("the rod you carry"), because of `e`: fail closed, before any
/// write. It says "try again" only when trying again can help (D-15): when `e` is of a class
/// that may succeed if repeated (`Error::is_transient`, ikigai-core's own judgment: a wait
/// that ran out, a dependency that was down). Anything else is the state of the world saying
/// no (a thing with no atom, a realm whose rules or reasoning cannot be read, a thing
/// described in words its reasoning cannot follow), which no retry changes, so the sentence
/// only names what could not be judged.
async fn could_not_judge(
    inv: &Invocation<'_>,
    there: &str,
    bearing: &str,
    what: &str,
    e: &Error,
) -> Error {
    unjudged_crossing(
        bearing,
        &crate::customs::said(inv, there).await,
        what,
        e.is_transient(),
    )
}

/// [`could_not_judge`]'s sentence, for realm `who` and `what` it could not judge.
fn unjudged_crossing(bearing: &str, who: &str, what: &str, transient: bool) -> Error {
    if transient {
        cannot(
            bearing,
            format!("{who} could not judge {what} just now, so you did not go: try again"),
        )
    } else {
        cannot(
            bearing,
            format!("{who} cannot judge {what}, so you did not go"),
        )
    }
}

/// The things character `me` carries, by key: every `rm:carries` of a thing in her own carries
/// atom (`urn:resmud:character:id:{c}:carries`), and nothing else read. Not her `:carries:graph`,
/// which asks for the customs of the realm she is in (D-07), and so her judged place (D-17): a
/// crossing judges what she carries by the customs of the realm she goes into, never the one she
/// leaves, and `go` alone is not judged where she stands (D-19, [`standing`]).
async fn carried(inv: &Invocation<'_>, me: &str) -> Result<Vec<String>> {
    let name = character_iri(me);
    let lines = select(
        inv,
        ArgRef::Inline(
            format!(
                "SELECT ?line ?subject WHERE {{ ?subject <{VOCABULARY}carries> ?thing . \
                 FILTER(STRSTARTS(STR(?thing), \"urn:resmud:thing:id:\")) \
                 BIND(STR(?thing) AS ?line) }} ORDER BY ?line"
            )
            .into_bytes(),
        ),
        &format!("{name}:carries"),
        json!({ "subject": uri(&name) }),
    )
    .await?;
    Ok(lines
        .iter()
        .filter_map(|line| line.trim().strip_prefix("urn:resmud:thing:id:"))
        .filter(|key| is_key(key))
        .map(str::to_string)
        .collect())
}

/// The customs of realm `there` over everything character `me` carries ([`carried`]), each
/// thing through its closure in that realm
/// (`urn:resmud:realm:id:{realm}:customs:thing:id:{thing}`), for a crossing out of realm
/// `here`. Only an answer that says `rml:customs` and no `rml:refusal` admits a thing. A thing
/// refused stays behind (D-01): its sentence, "The {word} stays behind in {here}.", by its face
/// in the realm she leaves (Q10), in the order of those words. A thing that cannot be judged
/// refuses the whole crossing (fail closed, [`could_not_judge`]), unless the read met a file
/// being replaced, which the attempt reads again. What the traveler carries is read, never
/// written.
async fn customs(
    inv: &Invocation<'_>,
    me: &str,
    (here, there): (&str, &str),
    bearing: &str,
) -> Result<Vec<String>> {
    let things = carried(inv, me).await?;
    if things.is_empty() {
        return Ok(Vec::new());
    }
    let mut behind = Vec::new();
    for key in &things {
        match judged(inv, there, key).await {
            Ok(true) => {}
            Ok(false) => behind.push((face_word(inv, here, key).await?, key.to_string())),
            Err(e) if read_again(&e) => return Err(e),
            Err(e) => {
                let what = format!("the {} you carry", face_word(inv, here, key).await?);
                return Err(could_not_judge(inv, there, bearing, &what, &e).await);
            }
        }
    }
    if behind.is_empty() {
        return Ok(Vec::new());
    }
    behind.sort();
    let from = crate::customs::said(inv, here).await;
    Ok(behind
        .into_iter()
        .map(|(label, _)| format!("The {label} stays behind in {from}."))
        .collect())
}

/// The customs of realm `there` over character `me` herself, judged as a thing by her own
/// closure there (`urn:resmud:realm:id:{realm}:customs:character:id:{c}`): what she is, never
/// who. An admission is `Ok`. A refusal is `Conflict`, "you cannot go {bearing}: " and then the
/// customs' lines, joined as the verb runner joins its own ("; "). Customs that cannot judge
/// her refuse the crossing (fail closed, [`could_not_judge`]), said of her ("the first realm
/// cannot judge what you are"), never of what she carries (D-15), unless the read met a file
/// being replaced, which the attempt reads again.
async fn traveler(inv: &Invocation<'_>, me: &str, there: &str, bearing: &str) -> Result<()> {
    let name = format!("urn:resmud:realm:id:{there}:customs:character:id:{me}");
    let answer = match inv.source(&iri(&name)).await {
        Ok(answer) => answer,
        Err(e) if read_again(&e) => return Err(e),
        // When it is what her own atom says that stops them, the sentence says so.
        Err(e) => {
            let because = crate::customs::because(inv, there, me).await;
            let what = format!("what you are{because}");
            return Err(could_not_judge(inv, there, bearing, &what, &e).await);
        }
    };
    if admits_named(&answer.bytes, there, &character_iri(me)) {
        return Ok(());
    }
    let lines = select(
        inv,
        ArgRef::Inline(
            format!(
                "SELECT ?line WHERE {{ ?it <{}refusal> ?refusal . BIND(STR(?refusal) AS ?line) }} \
                 ORDER BY ?line",
                crate::LOCAL_VOCABULARY
            )
            .into_bytes(),
        ),
        &name,
        json!({}),
    )
    .await;
    match lines {
        Ok(lines) if !lines.is_empty() => Err(cannot(bearing, lines.join("; "))),
        Err(e) if read_again(&e) => Err(e),
        Err(e) => Err(could_not_judge(inv, there, bearing, "what you are", &e).await),
        // An answer that neither admits her nor says why: the state saying no, never retried.
        Ok(_) => Err(could_not_judge(
            inv,
            there,
            bearing,
            "what you are",
            &Error::Conflict("customs neither admitted nor refused".into()),
        )
        .await),
    }
}

/// The border, judged for one attempt of `go` from where character `me` is (`room`, read
/// after the version of her atom): the exit on `bearing`; the room it leads to, which this
/// world must hold; both rooms' home realms. Within one realm that is all. Into another: the
/// grant to play, before anything about the crossing is read (who is asking before what); the
/// one portal both realms accept that joins this exit; the destination's customs over the
/// traveler herself; and its customs over everything she carries, which say what stays
/// behind.
async fn border(inv: &Invocation<'_>, me: &str, room: &str, bearing: &str) -> Result<Way> {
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
    // The room it leads to must be one this world holds, in a realm it hosts; a way that
    // leads anywhere else is never walked into.
    let nowhere = || cannot(bearing, "that way leads nowhere this world holds");
    let Some(key) = to
        .strip_prefix("urn:resmud:room:id:")
        .filter(|key| is_key(key))
        .map(str::to_string)
    else {
        return Err(nowhere());
    };
    match inv.source(&iri(&to)).await {
        Ok(_) => {}
        Err(Error::NotFound(_) | Error::Unresolved(_)) => return Err(nowhere()),
        Err(e) => return Err(e),
    }
    let home = |room: String| async move {
        line_of(inv, &format!("urn:resmud:room:id:{room}:realm"))
            .await
            .ok()
            .filter(|realm| is_key(realm))
    };
    let (Some(here), Some(there)) = (home(room.to_string()).await, home(key.clone()).await) else {
        return Err(nowhere());
    };
    // Who is asking: the grant to play itself, on every move (D-13), and at a border before any
    // portal or customs is read. The declared floor is the family `urn:cap:resmud:play*`,
    // which any scope merely beginning with the grant's text passes (see [`go`]).
    if !inv.capability.allows(CAP_PLAY) {
        return Err(no_grant_to_play(bearing, &key, here != there));
    }
    if here == there {
        return Ok(Way {
            to,
            key,
            behind: Vec::new(),
        });
    }
    // (b) The way: the one portal both realms accept that joins this exit.
    let exit = select(
        inv,
        ArgRef::Reference(iri("urn:resmud:query:id:exit-on")),
        &room_iri,
        json!({
            "subject": uri(&room_iri),
            "bearing": uri(&format!("{SPACE_VOCABULARY}{bearing}")),
            "to": uri(&to),
        }),
    )
    .await?;
    let Some(exit) = exit.first() else {
        return Err(nowhere());
    };
    portal(inv, bearing, (&here, &there), exit, (&to, &key)).await?;
    // (c) What she is: the destination's customs over the traveler herself, by her own
    // closure there. A refusal refuses the crossing, and what she carries is not judged.
    traveler(inv, me, &there, bearing).await?;
    // (d) What she brings in: the destination's customs over everything she carries. What
    // it refuses stays behind; what it cannot judge refuses the crossing.
    let behind = customs(inv, me, (&here, &there), bearing).await?;
    Ok(Way { to, key, behind })
}

/// `urn:resmud:verb:name:go`: walk through the exit on one bearing (`content`: `east`).
///
/// Each attempt is the whole border, judged from one read (D-08): the version of her atom
/// (`character/{me}.ttl`) is read FIRST, then her place, and everything the border judges
/// follows from that place; the one write sends `if-match` with that version. Her place is
/// where she stands (`standing`), never judged there: in a host of several realms, a
/// character the realm she stands in refuses may still go, and do nothing else (D-19), and
/// the realm she goes into judges her at its border. A `Conflict`
/// means her atom changed after the attempt read it, so nothing it judged can be trusted: the
/// attempt is thrown away and the next starts again from the version and the place. After
/// `ATTEMPTS` attempts she does not move, and is told so.
///
/// **Its floor, and the grant every move checks** (Q6, I6, D-13). `go` declares
/// [`CAP_PLAY_FAMILY`], `urn:cap:resmud:play*`, the family form: the kernel's floor, its
/// manifold and `urn:kernel:validate` all judge a declared scope by one predicate,
/// `cap_satisfies` (ikigai-core 0.3.5, `Capability::satisfies`), which reads a scope ending in
/// `*` as a presence test, a `starts_with` on the text before it. So any held scope whose
/// text begins `urn:cap:resmud:play` passes the floor, a `urn:cap:resmud:playback…` scope
/// included. ResMUD mints only two: `urn:cap:resmud:play`, the grant to play, and
/// `urn:cap:resmud:play:realm:id:{realm}`, playing in one realm (a proposal). So the floor
/// alone confines nothing (WR-01 of the phase 4 review: a session holding only another
/// realm's local grant walked anywhere inside a realm). Every move therefore checks the exact
/// grant itself, `inv.capability.allows(CAP_PLAY)`, as the floor of `take` and `drop` does:
/// within a realm once it knows where the exit leads, and at a border before any portal or
/// customs is read. It refuses `Denied` naming the grant and where she was going ("You may
/// not go west: crossing into the garden takes the grant to play, which this session does
/// not hold."; within a realm, "going to the garden"): the floor's own refusal names no grant
/// (docs/design/travel.md, Refusals), and it could not say where.
///
/// Why this is code and not a composition or a declaration: what a named request or a
/// declared floor can say about a capability is `cap_satisfies` and nothing else, and the
/// family form is the only declaration that lets the border answer its own `Denied` (below),
/// so "exactly this grant, refused with this sentence" can only be said by the edge.
///
/// Why not the exact grant beside a narrower family (`urn:cap:resmud:play` and
/// `urn:cap:resmud:play:*`): the kernel requires EVERY scope an action declares (its
/// `Floor::unsatisfied` answers the first declared scope the capability does not satisfy),
/// so the two would be demanded together, and a player who holds only `urn:cap:resmud:play`
/// holds nothing beginning `urn:cap:resmud:play:`, and could not walk at all. `take` and
/// `drop` keep the exact grant as their floor.
pub fn go(turn: Turn) -> AsyncFnEndpoint {
    AsyncFnEndpoint::new("resmud-go", move |inv| {
        let turn = turn.clone();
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
            let me_iri = character_iri(&me);
            let file = format!("urn:file:character/{me}.ttl");
            let _turn = turn.mine().await;
            for _ in 0..ATTEMPTS {
                // Her atom's version first, and everything after it judged from where that
                // version puts her.
                let id = match version(inv, &file).await {
                    Ok(Some(id)) => id,
                    Ok(None) => return Err(Error::Denied(NOT_PLAYING.into())),
                    Err(Error::Conflict(_)) => continue,
                    Err(e) => return Err(e),
                };
                // A read that met her atom (or a file the border reads) being replaced means
                // this attempt read something already gone: judge it all again. Where she
                // stands, never judged there: a traveler can always leave (D-19).
                let room = match standing(inv, &me).await {
                    Err(e) if read_again(&e) => continue,
                    read => read?,
                };
                let way = match border(inv, &me, &room, &bearing).await {
                    Err(e) if read_again(&e) => continue,
                    judged => judged?,
                };
                match relocate(
                    inv,
                    &me_iri,
                    &way.to,
                    &format!("{SPACE_VOCABULARY}contains"),
                    &file,
                    &id,
                )
                .await
                {
                    // Her atom changed since this attempt read it: judge it all again.
                    Err(Error::Conflict(_)) => continue,
                    Err(e) if read_again(&e) => continue,
                    Err(e) => return Err(e),
                    Ok(()) => {
                        let mut said = vec![format!("You go {bearing}, to the {}.", way.key)];
                        said.extend(way.behind);
                        return Ok(text(said.join(" ")));
                    }
                }
            }
            Err(kept_changing(&bearing))
        })
    })
    .with_description(description(
        "resmud-go",
        CAP_PLAY_FAMILY,
        "Walk through the exit on one bearing, out of the room you are in.",
        "the bearing to walk: north, south, east, west, up or down",
    ))
}

/// `urn:resmud:verb:name:take`: pick up a thing that is in your room (`content`: `lamp`).
pub fn take(turn: Turn) -> AsyncFnEndpoint {
    AsyncFnEndpoint::new("resmud-take", move |inv| {
        let turn = turn.clone();
        Box::pin(async move {
            let me = actor(inv)?;
            let thing = thing_arg(inv)?;
            let _turn = turn.mine().await;
            let room = placed(inv, &me).await?;
            let here = Holding::room(&room);
            let mine = Holding::carried(&me);
            let name = format!("urn:resmud:thing:id:{thing}");
            let carried = holds(inv, &mine, &name).await?;
            let not_here = || {
                Error::Conflict(format!(
                    "the {thing} is not here: look to see what is in the {room}"
                ))
            };
            if !holds(inv, &here, &name).await? {
                // A thing she carries that the realm she is in does not admit is not in her
                // hands here (D-07), so it is not here either: never "you already carry it".
                return Err(if carried && here_admits(inv, &room, &thing).await {
                    Error::Conflict(format!("you already carry the {thing}"))
                } else {
                    not_here()
                });
            }
            // A thing the room's realm does not admit is not here (D-07).
            if !here_admits(inv, &room, &thing).await {
                return Err(not_here());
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
        CAP_PLAY,
        "Pick up a thing that is in the room you are in.",
        "the key of the thing to take, such as lamp",
    ))
}

/// `urn:resmud:verb:name:drop`: put down a thing you carry (`content`: `lamp`).
pub fn drop(turn: Turn) -> AsyncFnEndpoint {
    AsyncFnEndpoint::new("resmud-drop", move |inv| {
        let turn = turn.clone();
        Box::pin(async move {
            let me = actor(inv)?;
            let thing = thing_arg(inv)?;
            let _turn = turn.mine().await;
            let room = placed(inv, &me).await?;
            let mine = Holding::carried(&me);
            let here = Holding::room(&room);
            let name = format!("urn:resmud:thing:id:{thing}");
            // A thing the realm she is in does not admit is not with her here (D-07), so it is
            // never dropped into a room past that realm's customs.
            if !holds(inv, &mine, &name).await? || !here_admits(inv, &room, &thing).await {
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
        CAP_PLAY,
        "Put down a thing you carry, in the room you are in.",
        "the key of the thing to drop, such as lamp",
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_read_that_met_a_file_being_replaced_is_read_again() {
        // The two answers ikigai-fs 0.4.2 gives such a read, word for word.
        assert!(read_again(&Error::Conflict(
            "`urn:file:character/alice.ttl` changed while read; read it again".into()
        )));
        assert!(read_again(&Error::Endpoint(
            "`urn:file:character/alice.ttl` changed on disk while the request was being served; \
             retry"
                .into()
        )));
        // A refusal of the border's own is the state saying no, never a read to repeat.
        assert!(!read_again(&cannot(
            "west",
            "the way to the garden is not open from both sides"
        )));
        assert!(!read_again(&Error::Conflict(
            "there is no exit north from the smithy: look to see the exits".into()
        )));
        assert!(!read_again(&Error::Endpoint("something else".into())));
    }

    #[test]
    fn a_crossing_that_cannot_judge_says_try_again_only_when_trying_again_can_help() {
        // D-15. A failure ikigai-core calls transient may succeed if repeated; the state of the
        // world saying no does not change by asking again.
        for (error, want) in [
            (
                Error::Timeout("the shapes did not answer in time".into()),
                "You cannot go west: the first realm could not judge the rod you carry just now, \
                 so you did not go: try again.",
            ),
            (
                Error::Unavailable("the realm's files are not mounted".into()),
                "You cannot go west: the first realm could not judge the rod you carry just now, \
                 so you did not go: try again.",
            ),
            (
                Error::NotFound("no realm here lists the rod".into()),
                "You cannot go west: the first realm cannot judge the rod you carry, so you did \
                 not go.",
            ),
            (
                Error::Conflict("the first realm cannot judge the rod: …".into()),
                "You cannot go west: the first realm cannot judge the rod you carry, so you did \
                 not go.",
            ),
            (
                Error::Endpoint("a parse failed".into()),
                "You cannot go west: the first realm cannot judge the rod you carry, so you did \
                 not go.",
            ),
        ] {
            let said = crate::refusal(&unjudged_crossing(
                "west",
                "the first realm",
                "the rod you carry",
                error.is_transient(),
            ));
            assert!(crate::is_plain(&said), "{said}");
            assert_eq!(said, want, "{error:?}");
        }
    }

    #[test]
    fn after_the_last_attempt_go_says_so_in_plain_words() {
        let said = crate::refusal(&kept_changing("north"));
        assert!(crate::is_plain(&said), "{said}");
        assert_eq!(
            said,
            "Everything about you kept changing while you went north, so you did not move: try again."
        );
    }
}
