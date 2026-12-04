//! What a character sees, and what looking at one name of it says.
//!
//! What a character can see is one resource, `urn:resmud:character:id:{c}:sees`: a stored query
//! over the atoms of where that character and its room are. `look` and a name reads that
//! resource and nothing else about the world, so a corridor that rebinds or extends it for one
//! character (a magic eye, a camera) changes what that character can look at, and the realm's
//! rule stays as it is.
//!
//! **Why this is code.** Two things no composition can say:
//!
//! - [`seen`] says *no*. The answer for a name the looker does not see is a refusal, the same
//!   for a thing in another room as for a name that exists nowhere, so `look` never reveals
//!   that a thing exists elsewhere. `urn:iki:fn:conditional` could choose between two names, but
//!   it cannot raise a typed refusal naming the word the player typed. A thing the realm the
//!   looker is in refuses, or cannot judge, is not there for her (D-07): the same refusal,
//!   judged by that realm's customs over the thing
//!   (`urn:resmud:realm:id:{realm}:customs:thing:id:{thing}`).
//! - [`characters`] picks the characters out of the world's lists, which are lists of names in
//!   text files. A character's place is said by its own atom alone, so who is here is a question
//!   over every character's atom, and nothing in a named request filters the lines of a text.
//!   The query reads those atoms and no other, never the world.

use ikigai_core::{ArgSpec, AsyncFnEndpoint, Description, Error, Verb};

use crate::query::text;
use crate::{edge, iri, is_key, LOCAL_VOCABULARY};

const XSD_STRING: &str = "http://www.w3.org/2001/XMLSchema#string";

/// The kinds of name `look` can be given, in the order a name shared by two is read: a thing
/// first, as `look` read it before it could name anything else.
pub(crate) const KINDS: [&str; 3] = ["thing", "character", "room"];

/// The refusal for a name the looker does not see, whether it exists elsewhere or nowhere.
pub(crate) fn not_seen(name: &str) -> Error {
    Error::NotFound(format!("you see no {name} here"))
}

/// Whether the customs answer `answer` (N-Triples, as `urn:resmud:realm:id:{realm}:customs:
/// thing:id:{thing}` says it) admits the thing `thing` into realm `realm`: it says
/// `rml:customs` for that realm, and no `rml:refusal`. Nothing else admits.
pub(crate) fn admits(answer: &[u8], realm: &str, thing: &str) -> bool {
    admits_named(answer, realm, &format!("urn:resmud:thing:id:{thing}"))
}

/// [`admits`] for whatever `subject` names, a thing or a traveler judged as one
/// (`urn:resmud:character:id:{c}`, from `…:customs:character:id:{c}`).
pub(crate) fn admits_named(answer: &[u8], realm: &str, subject: &str) -> bool {
    let answer = String::from_utf8_lossy(answer);
    let customs =
        format!("<{subject}> <{LOCAL_VOCABULARY}customs> <urn:resmud:realm:id:{realm}> .");
    answer.lines().any(|line| line.trim() == customs)
        && !answer.contains(&format!("<{LOCAL_VOCABULARY}refusal>"))
}

/// The endpoint at `urn:resmud:seen`: the description of `name`, if `sees` (the list of names
/// a character sees) holds a thing, character or room of that name, or the same refusal for
/// every other name. A thing is seen only if `realm` (the key of the realm the looker is in)
/// admits it by its customs; one it refuses, or cannot judge, is refused the same way.
pub fn seen() -> AsyncFnEndpoint {
    AsyncFnEndpoint::new("resmud-seen", |inv| {
        Box::pin(async move {
            let name = inv.inline_str("name")?.trim().to_string();
            if !is_key(&name) {
                return Err(edge::not_a_thing(&name));
            }
            let sees = inv.inline_str("sees")?;
            let found = KINDS
                .iter()
                .map(|kind| format!("urn:resmud:{kind}:id:{name}"))
                .find(|candidate| sees.lines().any(|line| line.trim() == candidate));
            let Some(found) = found else {
                return Err(not_seen(&name));
            };
            // A thing is there for her only as the realm she is in admits it (D-07). Any
            // answer but an admission, an error included, is not seeing it (fail closed).
            if found.starts_with("urn:resmud:thing:id:") {
                let realm = inv.inline_str("realm")?.trim().to_string();
                if !is_key(&realm) {
                    return Err(not_seen(&name));
                }
                let customs = inv
                    .source(&iri(&format!(
                        "urn:resmud:realm:id:{realm}:customs:thing:id:{name}"
                    )))
                    .await;
                match customs {
                    Ok(answer) if admits(&answer.bytes, &realm, &name) => {}
                    _ => return Err(not_seen(&name)),
                }
            }
            // A contents atom can name a thing with no atom of its own; the room's text does
            // not show one, so it is not something to see either.
            match inv.source(&iri(&format!("{found}:description"))).await {
                Err(Error::NotFound(_)) => Err(not_seen(&name)),
                answer => answer,
            }
        })
    })
    .with_description(
        Description::new("resmud-seen")
            .title("The description of something a character sees")
            .summary(
                "Answers the description of the thing, character or room called `name` if it is \
                 in `sees`, and refuses any other name the same way, whether it exists elsewhere \
                 or nowhere.",
            )
            .verb(Verb::Source)
            .verb(Verb::Meta)
            .input(
                ArgSpec::new("name")
                    .summary("the key of what to look at, such as lamp")
                    .class(XSD_STRING),
            )
            .input(
                ArgSpec::new("sees")
                    .summary("the names the looker sees, one per line")
                    .class(XSD_STRING),
            )
            .input(
                ArgSpec::new("realm")
                    .summary("the key of the realm the looker is in, whose customs judge a thing")
                    .class(XSD_STRING),
            )
            .output("text/plain;charset=utf-8"),
    )
}

/// The endpoint at `urn:resmud:world:character`, for a host of `realms` (their keys, in host
/// order): the name of each character the world lists, one per line, in the world's order. In
/// a host of one realm, the realm's list (`urn:resmud:world`), as always. In a host of several,
/// every hosted realm's list (`urn:resmud:realm:id:{realm}:world`) in host order, each name
/// once: a character belongs to no realm, so it is seen wherever its own atom places it, by
/// whichever list names it.
pub fn characters(realms: Vec<String>) -> AsyncFnEndpoint {
    AsyncFnEndpoint::new("resmud-world-character", move |inv| {
        let realms = realms.clone();
        Box::pin(async move {
            let lists: Vec<String> = if realms.len() == 1 {
                vec!["urn:resmud:world".into()]
            } else {
                realms
                    .iter()
                    .map(|realm| format!("urn:resmud:realm:id:{realm}:world"))
                    .collect()
            };
            let mut names: Vec<String> = Vec::new();
            for list in lists {
                let world = inv.source(&iri(&list)).await?;
                for line in String::from_utf8_lossy(&world.bytes).lines().map(str::trim) {
                    if line
                        .strip_prefix("urn:resmud:character:id:")
                        .is_some_and(is_key)
                        && !names.iter().any(|name| name == line)
                    {
                        names.push(line.to_string());
                    }
                }
            }
            Ok(text(names.join("\n")).cacheable())
        })
    })
    .with_description(
        Description::new("resmud-world-character")
            .title("The realm's characters")
            .summary("The name of each character the realm's world lists, one per line.")
            .verb(Verb::Source)
            .verb(Verb::Meta)
            .output("text/plain;charset=utf-8"),
    )
}

#[cfg(test)]
mod tests {
    use super::admits;

    const ADMITTED: &str =
        "<urn:resmud:thing:id:lamp> <urn:resmud:term:name:customs> <urn:resmud:realm:id:first> .\n";

    #[test]
    fn only_customs_for_that_realm_with_no_refusal_admit() {
        assert!(admits(ADMITTED.as_bytes(), "first", "lamp"));
        // Another realm's customs, or another thing's, admit nothing here.
        assert!(!admits(ADMITTED.as_bytes(), "grove", "lamp"));
        assert!(!admits(ADMITTED.as_bytes(), "first", "blaster"));
        // One refusal refuses.
        let refused = format!(
            "{ADMITTED}<urn:resmud:thing:id:lamp> <urn:resmud:term:name:refusal> \"is a weapon\" .\n"
        );
        assert!(!admits(refused.as_bytes(), "first", "lamp"));
        // An answer that says nothing admits nothing.
        assert!(!admits(b"", "first", "lamp"));
    }
}
