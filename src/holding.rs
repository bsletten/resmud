//! The atoms of where things are, by their public names: what a room contains
//! (`urn:resmud:room:id:{room}:content`, the file `content/{room}.ttl` in the realm's
//! directory) and what a character carries (`urn:resmud:character:id:{character}:carries`,
//! `carries/{character}.ttl`, beside `realm/`, since a character belongs to no realm).
//!
//! **Why this is code.** Every other atom is a Source-only view onto its file. These two are
//! the same view, with one difference: a file that is not there reads as an EMPTY graph, so
//! a room the realm keeps no contents atom for holds nothing, and a character with no carries
//! atom carries nothing (resmud#57). The fallback is taken on the FILE's own NotFound and
//! nothing else, so the empty answer hangs from that file's thread, and the first write that
//! creates the file cuts it: whatever read the empty answer recomputes. Any other failure (a
//! denial, a file too large to read) still fails. No composition on ikigai-core 0.3 can say
//! that: `urn:iki:fn:compose`'s `||` falls back on ANY failure of its marker, a denial
//! included, so a caller who may not read the file would be told the room is empty.

use ikigai_core::{
    ArgSpec, AsyncFnEndpoint, Description, Error, Invocation, ReprType, Representation, Result,
    Verb,
};

use crate::{iri, is_key};

const XSD_STRING: &str = "http://www.w3.org/2001/XMLSchema#string";

/// Every atom of where things are that the realm keeps a file for, by its public name: one
/// per `.ttl` file in the realm's `content/` (`urn:resmud:room:id:{room}:content`) and in
/// `carries/` beside `realm/` (`urn:resmud:character:id:{c}:carries`), which the realm
/// serves as `urn:file:carries`. Whether a thing is held anywhere is a question
/// over all of them, so they are listed from the directories themselves, never from the
/// world's list: a character or a room written by hand, or a verb that stopped before it
/// registered what it created, has atoms the list does not name. A directory listing is never
/// cached (`ikigai-fs`), so it is read afresh each time. A directory that is not there holds
/// nothing, and a file whose name is not a key names no atom.
pub(crate) async fn atoms(inv: &Invocation<'_>) -> Result<Vec<String>> {
    let mut names = Vec::new();
    for (kind, holder) in [
        ("content", "urn:resmud:room:id:"),
        ("carries", "urn:resmud:character:id:"),
    ] {
        let listing = match inv.source(&iri(&format!("urn:file:{kind}"))).await {
            Ok(listing) => listing,
            Err(Error::NotFound(_)) => continue,
            Err(e) => return Err(e),
        };
        names.extend(
            String::from_utf8_lossy(&listing.bytes)
                .lines()
                .filter_map(|file| file.trim().strip_suffix(".ttl"))
                .filter(|key| is_key(key))
                .map(|key| format!("{holder}{key}:{kind}")),
        );
    }
    Ok(names)
}

/// The atom of where things are for one kind of holder: `content` for a room, bound at
/// `urn:resmud:room:id:{room}:content`, or `carries` for a character, bound at
/// `urn:resmud:character:id:{character}:carries`. `key` is the template variable naming the
/// holder.
pub fn holding(kind: &'static str, key: &'static str) -> AsyncFnEndpoint {
    let id = format!("resmud-holding-{kind}");
    AsyncFnEndpoint::new(id.clone(), move |inv| {
        Box::pin(async move {
            // Only ever read: a move or a verb writes these atoms, through their files. Any
            // verb but a read (and Meta, which describes it) is refused, never answered as a
            // read, so a write here is not reported as done (review WR-09).
            if !matches!(inv.request.verb, Verb::Source | Verb::Meta) {
                return Err(Error::Unsupported {
                    verb: Some(inv.request.verb),
                    detail: format!(
                        "what a {} holds is only read here: take, drop or a verb changes it",
                        if kind == "content" {
                            "room"
                        } else {
                            "character"
                        }
                    ),
                });
            }
            let holder = inv.bindings.get(key).unwrap_or_default().to_string();
            if !is_key(&holder) {
                return Err(Error::InvalidArgument {
                    name: key.into(),
                    detail: format!("\"{holder}\" is not the name of a {key}"),
                });
            }
            match inv
                .source(&iri(&format!("urn:file:{kind}/{holder}.ttl")))
                .await
            {
                Ok(atom) => Ok(atom),
                // The file's own absence, and nothing else: it holds nothing yet.
                Err(Error::NotFound(_)) => Ok(Representation::new(
                    ReprType::new("text/turtle").with_param("charset", "utf-8"),
                    Vec::new(),
                )
                .cacheable()),
                Err(e) => Err(e),
            }
        })
    })
    .with_description(
        Description::new(id)
            .title("An atom of where things are")
            .summary(
                "The Turtle atom saying what a room contains or what a character carries, read \
                 from its file; a file that is not there reads as an empty graph.",
            )
            .verb(Verb::Source)
            .verb(Verb::Meta)
            .input(
                ArgSpec::new(key)
                    .summary("the key of the room or character that holds the things")
                    .class(XSD_STRING)
                    .binding(),
            )
            .output("text/turtle"),
    )
}
