//! The game's own code-as-data: the stored SPARQL queries (`assets/query/*.rq`), the text
//! templates (`assets/template/*.txt`) and the vocabularies every realm reasons to
//! (`assets/vocabulary/*.ttl`), each served at a name so a composition can name it and a golden
//! thread can hang from it. They ship with the crate, so they are cacheable for good, and no
//! name serves a write: they are sealed.

use ikigai_core::{ArgSpec, Description, Error, FnEndpoint, ReprType, Representation, Verb};

const XSD_STRING: &str = "http://www.w3.org/2001/XMLSchema#string";

/// Every stored query, by the key it is named under: `urn:resmud:query:id:{query}`.
pub const QUERIES: &[(&str, &str)] = &[
    ("accepts", include_str!("../assets/query/accepts.rq")),
    ("affordance", include_str!("../assets/query/affordance.rq")),
    ("closure", include_str!("../assets/query/closure.rq")),
    (
        "carries-graph",
        include_str!("../assets/query/carries-graph.rq"),
    ),
    ("content", include_str!("../assets/query/content.rq")),
    (
        "content-graph",
        include_str!("../assets/query/content-graph.rq"),
    ),
    (
        "description",
        include_str!("../assets/query/description.rq"),
    ),
    ("entailment", include_str!("../assets/query/entailment.rq")),
    ("face", include_str!("../assets/query/face.rq")),
    ("exit", include_str!("../assets/query/exit.rq")),
    ("exit-on", include_str!("../assets/query/exit-on.rq")),
    ("exit-to", include_str!("../assets/query/exit-to.rq")),
    ("grant", include_str!("../assets/query/grant.rq")),
    ("held", include_str!("../assets/query/held.rq")),
    ("holds", include_str!("../assets/query/holds.rq")),
    ("inventory", include_str!("../assets/query/inventory.rq")),
    ("joins", include_str!("../assets/query/joins.rq")),
    ("patch", include_str!("../assets/query/patch.rq")),
    (
        "patch-holding",
        include_str!("../assets/query/patch-holding.rq"),
    ),
    ("place", include_str!("../assets/query/place.rq")),
    ("put", include_str!("../assets/query/put.rq")),
    ("relocate", include_str!("../assets/query/relocate.rq")),
    ("remove", include_str!("../assets/query/remove.rq")),
    ("sees", include_str!("../assets/query/sees.rq")),
    ("subject", include_str!("../assets/query/subject.rq")),
    (
        "unexplained",
        include_str!("../assets/query/unexplained.rq"),
    ),
    (
        "unsupported",
        include_str!("../assets/query/unsupported.rq"),
    ),
    ("validate", include_str!("../assets/query/validate.rq")),
];

/// Every text template, by the key it is named under: `urn:resmud:template:id:{template}`.
pub const TEMPLATES: &[(&str, &str)] = &[
    ("look", include_str!("../assets/template/look.txt")),
    ("room", include_str!("../assets/template/room.txt")),
    (
        "sees-graph",
        include_str!("../assets/template/sees-graph.txt"),
    ),
];

/// The vocabularies, by the key each is named under: `urn:resmud:vocabulary:id:{vocabulary}`.
/// Core (`rm:`) and space (`rms:`), vendored byte for byte from `bsletten/resmud-vocab` at the
/// commit each file's header names (CC0): what every realm's entailment reasons to, so a
/// border only ever reads terms core defines. A realm's own classes are its own vocabulary,
/// `urn:resmud:realm:id:{realm}:vocabulary`, a file in its directory.
pub const VOCABULARIES: &[(&str, &str)] = &[
    ("core", include_str!("../assets/vocabulary/core.ttl")),
    ("space", include_str!("../assets/vocabulary/space.ttl")),
];

fn served(
    name: &'static str,
    key: &'static str,
    table: &'static [(&'static str, &'static str)],
    media: &'static str,
    summary: &'static str,
) -> FnEndpoint {
    FnEndpoint::new(name, move |inv| {
        // Sealed: what ships with the crate is only read. A write is refused, never answered
        // as a read, so it is not reported as done.
        if !matches!(inv.request.verb, Verb::Source | Verb::Exists | Verb::Meta) {
            return Err(Error::Unsupported {
                verb: Some(inv.request.verb),
                detail: format!("a stored {key} is only read here: it ships with the game"),
            });
        }
        let wanted = inv.bindings.get(key).unwrap_or_default();
        let (_, body) = table
            .iter()
            .find(|(k, _)| *k == wanted)
            .ok_or_else(|| Error::NotFound(format!("there is no stored {key} called {wanted}")))?;
        Ok(Representation::new(
            ReprType::new(media).with_param("charset", "utf-8"),
            body.as_bytes().to_vec(),
        )
        .cacheable())
    })
    .with_description(
        Description::new(name)
            .title(summary)
            .summary(summary)
            .verb(Verb::Source)
            .verb(Verb::Meta)
            .input(
                ArgSpec::new(key)
                    .summary(format!("the {key}'s key"))
                    .class(XSD_STRING)
                    .one_of(table.iter().map(|(k, _)| *k))
                    .binding(),
            )
            .output(format!("{media};charset=utf-8")),
    )
}

/// `urn:resmud:query:id:{query}`: a stored SPARQL query's text.
pub fn queries() -> FnEndpoint {
    served(
        "resmud-query-text",
        "query",
        QUERIES,
        "application/sparql-query",
        "A stored ResMUD query",
    )
}

/// `urn:resmud:template:id:{template}`: a text template, filled by `urn:iki:fn:compose`.
pub fn templates() -> FnEndpoint {
    served(
        "resmud-template",
        "template",
        TEMPLATES,
        "text/plain",
        "A ResMUD text template",
    )
}

/// `urn:resmud:vocabulary:id:{vocabulary}`: a vendored vocabulary, as Turtle.
pub fn vocabularies() -> FnEndpoint {
    served(
        "resmud-vocabulary",
        "vocabulary",
        VOCABULARIES,
        "text/turtle",
        "A vocabulary every ResMUD realm reasons to",
    )
}
