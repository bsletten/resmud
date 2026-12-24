//! A thing's closure in a realm, and that realm's customs over it.
//!
//! - **The closure** (`urn:resmud:realm:id:{realm}:closure:thing:id:{thing}`) is what the
//!   realm's reasoning says the thing is, in core terms: the realm atom names its entailment
//!   (`rml:entailment`, a stored CONSTRUCT of RDFS's four rules), which runs over the thing's
//!   own atom, the core and space vocabularies and the thing's home realm's vocabulary, and
//!   the stored `closure` query keeps only the triples about the thing in core and space
//!   terms. So the forge's blaster, which says only that it is an energy lance with damage,
//!   is a ranged weapon, a weapon, an item and a thing in every realm that reads it.
//! - **The customs** (`urn:resmud:realm:id:{realm}:customs:thing:id:{thing}`) are the realm's
//!   shapes over that closure: never over the thing's own atom, and never over a face, so
//!   what a thing is decides what a realm admits, whatever it is called or shown as. Each
//!   answer is a small graph a composition can join: `<thing> rml:customs <realm>`, and one
//!   `rml:refusal` per line the shapes say, in plain words. No line is an admission.
//! - **The traveler as a thing** (`urn:resmud:realm:id:{realm}:closure:character:id:{c}` and
//!   `urn:resmud:realm:id:{realm}:customs:character:id:{c}`): the same two names keyed by a
//!   character, sharing the same code, which `go`'s border reads for the traveler herself
//!   (travel.md, "Customs judge what you carry, never who you are"). A character belongs to no
//!   realm (travel decision 1), so it has no home vocabulary: its closure reasons over its own
//!   atom and the core and space vocabularies only, and keeps the triples about it. So a war
//!   golem whose atom says only that it is a character doing damage 6 is a weapon by rdfs2, and
//!   a realm that admits no weapon refuses it. What customs read is what the traveler IS: never
//!   its player's capability, standing or author, and never a face.
//! - **The listing** (`urn:resmud:realm:id:{realm}:listing:thing:id:{thing}`) is what a room's
//!   text and an inventory read of each thing: the customs answer or, for a thing whose own
//!   description stops the realm from judging it, or that has no file of its own, nothing at
//!   all. So one such thing is left out and the rest is shown, as `take`, `drop` and a look at its name already have it. It never
//!   admits: no answer is no `rml:customs`. What stops the realm from judging anything (its
//!   shapes, its entailment or a vocabulary cannot be read) is still an error, so a broken
//!   realm never reads as an empty one. Code, because no composition catches a refusal.
//!
//! **Why this is code.** Both are stored queries joined, and the reasoning stays data (a
//! realm that reasons another way names another query). But the reasoning must run confined
//! to the graphs it names, so that nothing else a realm serves can be read into a thing's
//! closure (travel.md: the entailment runs in the confined corridor), and only an invocation
//! can confine its sub-requests ([`Invocation::confine`]), as the verb runner's shapes check
//! does. Every read is made first, through the kernel; the queries then run in a corridor that
//! holds only those graphs and the query module.
//!
//! **Fail closed.** If the thing's atom, its home realm, the realm's entailment, a vocabulary
//! or the realm's shapes cannot be read, the answer is an error, never an admission. A shape
//! the check cannot read refuses every thing, as it refuses every verb. So does a graph whose
//! schema the reasoning says it does not follow (the entailment's `rml:unfollowed`, such as a
//! property made a subproperty of `rdfs:subClassOf`): what it entailed could stop short of
//! what the thing is, so the realm cannot judge the thing, and says so. And so does a word that
//! neither core, space nor the thing's home realm's vocabulary explains (the stored
//! `unexplained` query): the projection would drop it unread, so a grove thing that says
//! `forge:charge 9`, a damage in the forge's words and nothing in the grove's, would pass as
//! harmless. The atom's own schema explains no word, because an atom is not sealed.

use std::sync::Arc;

use ikigai_core::{
    ArgRef, ArgSpec, AsyncFnEndpoint, Description, EndpointSpace, Error, Exact, Fallback,
    FnEndpoint, Invocation, ReprType, Representation, Request, Result, Verb,
};
use serde_json::{json, Value};

use crate::query::{select, uri};
use crate::{iri, is_key, LOCAL_VOCABULARY};

const XSD_STRING: &str = "http://www.w3.org/2001/XMLSchema#string";

/// N-Triples, the form a closure and a customs answer take: one triple per line, every name
/// whole, so the lines can be sorted into one canonical answer.
const N_TRIPLES: &str = "application/n-triples";

fn turtle() -> ReprType {
    ReprType::new("text/turtle").with_param("charset", "utf-8")
}

/// A sub-request's answer as trimmed text.
async fn read_text(inv: &Invocation<'_>, name: &str) -> Result<String> {
    let answer = inv.source(&iri(name)).await?;
    Ok(String::from_utf8_lossy(&answer.bytes).trim().to_string())
}

/// The bytes a corridor is named by (its content id): every graph it serves, in order, each
/// after its length, so no two lists of parts make the same bytes, whatever bytes a graph
/// holds (IN-03 of the phase 4 review: parts joined by NUL could, when a graph held a NUL).
fn identity<'a>(parts: impl IntoIterator<Item = &'a [u8]>) -> Vec<u8> {
    let mut identity = Vec::new();
    for part in parts {
        identity.extend_from_slice(&(part.len() as u64).to_be_bytes());
        identity.extend_from_slice(part);
    }
    identity
}

/// The realm's shapes against one candidate graph, in a corridor that holds only the
/// candidate, the shapes and the query module. Each violation is one line, after one line
/// for each construct the shapes use that the check cannot read (the stored `unsupported`
/// query, over the shapes alone). The verb runner checks a patched atom with it (its step
/// 5), and customs a thing's closure.
pub(crate) async fn violations(
    inv: &Invocation<'_>,
    shapes: Vec<u8>,
    candidate: String,
) -> Result<Vec<String>> {
    let turtle = || ReprType::new("text/turtle").with_param("charset", "utf-8");
    let data = candidate.into_bytes();
    // The corridor is named by everything it serves, the candidate AND the shapes, and the
    // kernel keys a confined answer on that name: so an answer kept from one call is served
    // again only to a call over the very same two graphs, and each graph may be kept. (Kept,
    // a customs answer is too, so an inventory or a room's text that reads one stays cached
    // until an atom it read changes, D-07.)
    let corridor_id =
        Representation::new(turtle(), identity([data.as_slice(), shapes.as_slice()])).content_id();
    let corridor = EndpointSpace::new()
        .bind(
            Exact::new("urn:resmud:candidate:data"),
            FnEndpoint::new("resmud-candidate", move |_| {
                Ok(Representation::new(turtle(), data.clone()).cacheable())
            }),
        )
        .bind(
            Exact::new("urn:resmud:candidate:shape"),
            FnEndpoint::new("resmud-candidate-shape", move |_| {
                Ok(Representation::new(turtle(), shapes.clone()).cacheable())
            }),
        );
    let unsupported = read_text(inv, "urn:resmud:query:id:unsupported").await?;
    let query = read_text(inv, "urn:resmud:query:id:validate").await?;
    let confined = inv.confine(
        iri(&format!("urn:resmud:corridor:candidate:{corridor_id}")),
        Arc::new(Fallback::new(vec![
            Arc::new(corridor),
            Arc::new(ikigai_sparql::space()),
        ])),
    );
    // A shape the check cannot read refuses every write, so its lines come first. Two
    // stored queries, joined here, because one stored query cannot run another.
    let mut lines = select(
        &confined,
        ArgRef::Inline(unsupported.into_bytes()),
        "urn:resmud:candidate:shape",
        json!({}),
    )
    .await?;
    lines.extend(
        select(
            &confined,
            ArgRef::Inline(query.into_bytes()),
            "urn:resmud:candidate:data urn:resmud:candidate:shape",
            json!({}),
        )
        .await?,
    );
    Ok(lines)
}

/// Run the CONSTRUCT `query` (its text) in a corridor holding only `graphs` (each a name and
/// the Turtle it stands for) and the query module, over all of them, with `bindings`, and
/// answer N-Triples. The corridor is named by every graph it serves, name and bytes, and the
/// kernel keys a confined answer on that name, so what is kept from it is served again only
/// to a call over the very same graphs. A thing's closure runs here, and so does its face
/// (`sight::face`), which may read nothing but the graphs it is given.
pub(crate) async fn construct_confined(
    inv: &Invocation<'_>,
    query: String,
    graphs: Vec<(String, Vec<u8>)>,
    bindings: Value,
) -> Result<String> {
    let corridor_id = Representation::new(
        turtle(),
        identity(
            graphs
                .iter()
                .flat_map(|(name, bytes)| [name.as_bytes(), bytes.as_slice()]),
        ),
    )
    .content_id();
    let mut corridor = EndpointSpace::new();
    let mut names = Vec::new();
    for (name, bytes) in graphs {
        names.push(name.clone());
        corridor = corridor.bind(
            Exact::new(name.as_str()),
            FnEndpoint::new("resmud-closure-graph", move |_| {
                Ok(Representation::new(turtle(), bytes.clone()).cacheable())
            }),
        );
    }
    let confined = inv.confine(
        iri(&format!("urn:resmud:corridor:closure:{corridor_id}")),
        Arc::new(Fallback::new(vec![
            Arc::new(corridor),
            Arc::new(ikigai_sparql::space()),
        ])),
    );
    let request = Request::new(Verb::Source, iri("urn:sparql:construct"))
        .with_arg("query", ArgRef::Inline(query.into_bytes()))
        .with_arg("graph", ArgRef::Inline(names.join(" ").into_bytes()))
        .with_arg(
            "bindings",
            ArgRef::Inline(bindings.to_string().into_bytes()),
        )
        .with_arg("as", ArgRef::Inline(N_TRIPLES.as_bytes().to_vec()));
    let answer = confined.issue(request).await?;
    String::from_utf8(answer.bytes)
        .map_err(|_| Error::Endpoint("a CONSTRUCT answered something other than UTF-8".into()))
}

/// The refusal for a realm (`who`, as [`said`] says it) that cannot judge a thing or a
/// traveler (`thing`, its key), and why: an error, never an admission.
fn unjudged(who: &str, thing: &str, why: &str) -> Error {
    Error::Conflict(format!("{who} cannot judge the {thing}: {why}"))
}

/// The kinds of subject a realm's closure and customs are keyed by: a thing, and a character
/// judged as a thing (the traveler herself, at a border).
pub(crate) const JUDGED: [&str; 2] = ["thing", "character"];

/// What realm `realm` is called in a sentence: its atom's label, its first letter lowered
/// ("the first realm", "the forge"), or "the {realm}" when it has none that is plain words.
pub(crate) async fn said(inv: &Invocation<'_>, realm: &str) -> String {
    let atom = format!("urn:resmud:realm:id:{realm}");
    let label = select(
        inv,
        ArgRef::Inline(
            "SELECT ?realm ?line WHERE { ?realm <http://www.w3.org/2000/01/rdf-schema#label> \
             ?label BIND(STR(?label) AS ?line) } ORDER BY ?line LIMIT 1"
                .as_bytes()
                .to_vec(),
        ),
        &atom,
        json!({ "realm": uri(&atom) }),
    )
    .await
    .ok()
    .and_then(|lines| lines.into_iter().next())
    .filter(|label| crate::is_plain(label) && !label.trim().is_empty());
    match label {
        Some(label) => {
            let mut chars = label.trim().chars();
            let first = chars.next().map(|c| c.to_lowercase().collect::<String>());
            first.unwrap_or_default() + chars.as_str()
        }
        None => format!("the {realm}"),
    }
}

/// The realm key and the `kind` key (`thing` or `character`) a closure or customs name was
/// bound with, each checked: the realm must be one this host serves.
pub(crate) fn keys(
    inv: &Invocation<'_>,
    realms: &[String],
    kind: &str,
) -> Result<(String, String)> {
    let realm = inv.bindings.get("realm").unwrap_or_default().to_string();
    let thing = inv.bindings.get(kind).unwrap_or_default().to_string();
    if !is_key(&realm) || !realms.contains(&realm) {
        return Err(Error::NotFound(format!(
            "there is no realm called {realm} here"
        )));
    }
    if !is_key(&thing) {
        return Err(Error::InvalidArgument {
            name: kind.into(),
            detail: format!("\"{thing}\" is not the name of a {kind}"),
        });
    }
    Ok((realm, thing))
}

/// Only a read is answered: a closure, customs and a face are computed, never written.
pub(crate) fn read_only(inv: &Invocation<'_>, what: &str) -> Result<()> {
    if matches!(inv.request.verb, Verb::Source | Verb::Meta) {
        Ok(())
    } else {
        Err(Error::Unsupported {
            verb: Some(inv.request.verb),
            detail: format!("{what} is only read here: it is reasoned, never written"),
        })
    }
}

/// What a realm's reasoning made of a thing.
pub(crate) enum Closure {
    /// What the thing is, in core terms, as sorted N-Triples.
    Known(String),
    /// The thing's own description is what stops the realm from judging it, and why. What fails
    /// for every thing alike (an entailment or a vocabulary that cannot be read) is an error
    /// instead.
    Unjudged(Why),
    /// It has no atom at all: a list names it, and no file describes it. The error is what a
    /// read that needs it answers.
    Missing(Error),
}

/// Why a subject's own description stops a realm from judging it.
#[derive(Clone, Copy)]
pub(crate) enum Why {
    /// Schema the realm's reasoning does not follow.
    Unfollowed,
    /// A word no vocabulary it is read by explains.
    Unexplained,
    /// Nothing it says is about what it is.
    Nothing,
}

impl Why {
    /// The reason as a sentence says it of thing or character `key`, a `kind`.
    pub(crate) fn of(self, kind: &str, key: &str) -> String {
        match self {
            Why::Unfollowed => "it is described in words its way to reason cannot follow".into(),
            Why::Unexplained if kind == "thing" => {
                format!("it is described in words the {key}'s own realm does not explain")
            }
            Why::Unexplained => {
                "it is described in words the core vocabulary does not explain".into()
            }
            Why::Nothing => "nothing is said about what it is".into(),
        }
    }

    /// The reason as it is said to the character it is about.
    fn of_you(self) -> &'static str {
        match self {
            Why::Unfollowed => "you are described in words its way to reason cannot follow",
            Why::Unexplained => "you are described in words the core vocabulary does not explain",
            Why::Nothing => "nothing is said about what you are",
        }
    }
}

/// The closure of `kind` (`thing` or `character`) `thing` in realm `realm`, read by its own
/// atom. A thing is read with its home realm's vocabulary too; a character belongs to no realm,
/// so it has none, and is read by core's and space's alone.
async fn closure_of(inv: &Invocation<'_>, realm: &str, kind: &str, thing: &str) -> Result<Closure> {
    // A thing's home realm, from the realms' world lists; one no list holds has no home, and
    // no vocabulary to read it by, so it is not judged. A character has no home realm at all.
    let home = if kind == "thing" {
        match read_text(inv, &format!("urn:resmud:thing:id:{thing}:realm")).await {
            Ok(home) => Some(home),
            // No list names it. With no atom either there is no such thing; with one, it is a
            // thing with no home, which is the error.
            Err(e @ Error::NotFound(_)) => {
                return match inv
                    .source(&iri(&format!("urn:resmud:thing:id:{thing}")))
                    .await
                {
                    Err(Error::NotFound(_)) => Ok(Closure::Missing(e)),
                    _ => Err(e),
                }
            }
            Err(e) => return Err(e),
        }
    } else {
        None
    };
    closure_from(inv, realm, (kind, thing), home.as_deref(), None).await
}

/// The closure in realm `realm` of `kind` `thing`, whose home realm is `home` (a character has
/// none), as `candidate` describes it (a verb's rewrite, not written yet) or, with none, as its
/// atom does.
pub(crate) async fn closure_from(
    inv: &Invocation<'_>,
    realm: &str,
    (kind, thing): (&str, &str),
    home: Option<&str>,
    candidate: Option<&str>,
) -> Result<Closure> {
    let name = format!("urn:resmud:{kind}:id:{thing}");
    let who = said(inv, realm).await;
    // The realm's reasoning: the query its atom names, read as the realm serves it.
    let named = select(
        inv,
        ArgRef::Inline(
            format!(
                "SELECT ?realm ?line WHERE {{ ?realm <{LOCAL_VOCABULARY}entailment> ?named . \
                 FILTER(isIRI(?named)) BIND(STR(?named) AS ?line) }}"
            )
            .into_bytes(),
        ),
        &format!("urn:resmud:realm:id:{realm}"),
        json!({ "realm": uri(&format!("urn:resmud:realm:id:{realm}")) }),
    )
    .await
    .map_err(|_| unjudged(&who, thing, "the realm cannot be read"))?;
    let [entailment] = named.as_slice() else {
        return Err(unjudged(&who, thing, "it does not name one way to reason"));
    };
    let entailment = read_text(inv, entailment)
        .await
        .map_err(|_| unjudged(&who, thing, "its way to reason cannot be read"))?;
    let atom = match candidate {
        Some(candidate) => candidate.as_bytes().to_vec(),
        None => match inv.source(&iri(&name)).await {
            Ok(atom) => atom.bytes,
            Err(Error::NotFound(_)) => {
                return Ok(Closure::Missing(Error::NotFound(format!(
                    "there is no {thing} here for {who} to judge"
                ))))
            }
            Err(e) => return Err(e),
        },
    };
    let home = home.map(|home| format!("urn:resmud:realm:id:{home}:vocabulary"));
    let mut graphs = vec![(name.clone(), atom)];
    let mut vocabularies = vec![
        "urn:resmud:vocabulary:id:core".to_string(),
        "urn:resmud:vocabulary:id:space".to_string(),
    ];
    vocabularies.extend(home.clone());
    for vocabulary in vocabularies {
        let bytes = inv
            .source(&iri(&vocabulary))
            .await
            .map_err(|_| unjudged(&who, thing, "the words it would be read by cannot be read"))?
            .bytes;
        graphs.push((vocabulary, bytes));
    }
    let entailed = construct_confined(inv, entailment, graphs.clone(), json!({}))
        .await
        .map_err(|_| unjudged(&who, thing, "its way to reason did not run"))?;
    // Schema the reasoning says it does not follow (`rml:unfollowed`, see entailment.rq): what
    // it entailed may stop short of what the thing is, so the thing is not judged at all
    // (CR-01 of the phase 4 review: a weapon typed through such schema was admitted).
    let unfollowed = format!("<{LOCAL_VOCABULARY}unfollowed>");
    if entailed
        .lines()
        .any(|line| line.split_whitespace().nth(1) == Some(unfollowed.as_str()))
    {
        return Ok(Closure::Unjudged(Why::Unfollowed));
    }
    // A word no vocabulary it is read by explains: the projection below would drop it unread,
    // so the closure would stop short of what the thing is and say nothing about it.
    let unexplained = read_text(inv, "urn:resmud:query:id:unexplained").await?;
    // The query tells the atom from the vocabularies, so it reads those two by fixed names.
    let judged = graphs
        .into_iter()
        .map(|(graph, bytes)| {
            let graph = if graph == name {
                "urn:resmud:judged:atom".to_string()
            } else if Some(&graph) == home.as_ref() {
                "urn:resmud:judged:vocabulary".to_string()
            } else {
                graph
            };
            (graph, bytes)
        })
        .collect();
    let unexplained = construct_confined(inv, unexplained, judged, json!({})).await?;
    if !unexplained.trim().is_empty() {
        return Ok(Closure::Unjudged(Why::Unexplained));
    }
    let projection = read_text(inv, "urn:resmud:query:id:closure").await?;
    let closure = construct_confined(
        inv,
        projection,
        vec![(
            "urn:resmud:closure:entailed".to_string(),
            entailed.into_bytes(),
        )],
        json!({ "subject": uri(&name) }),
    )
    .await?;
    let mut lines: Vec<&str> = closure.lines().filter(|l| !l.trim().is_empty()).collect();
    lines.sort_unstable();
    lines.dedup();
    if lines.is_empty() {
        return Ok(Closure::Unjudged(Why::Nothing));
    }
    Ok(Closure::Known(lines.join("\n") + "\n"))
}

/// The endpoint at `urn:resmud:realm:id:{realm}:closure:{kind}:id:{key}`, for a host of
/// `realms`: the closure of that thing (`kind` `thing`) or traveler (`kind` `character`) in
/// that realm (see the module), as sorted N-Triples.
pub(crate) fn closure(realms: Vec<String>, kind: &'static str) -> AsyncFnEndpoint {
    let id = format!("resmud-closure-{kind}");
    AsyncFnEndpoint::new(id.clone(), move |inv| {
        let realms = realms.clone();
        Box::pin(async move {
            read_only(inv, "a closure")?;
            let (realm, thing) = keys(inv, &realms, kind)?;
            let closure = match closure_of(inv, &realm, kind, &thing).await? {
                Closure::Known(closure) => closure,
                Closure::Unjudged(why) => {
                    let why = why.of(kind, &thing);
                    return Err(unjudged(&said(inv, &realm).await, &thing, &why));
                }
                Closure::Missing(e) => return Err(e),
            };
            Ok(Representation::new(ReprType::new(N_TRIPLES), closure.into_bytes()).cacheable())
        })
    })
    .with_description(
        Description::new(id)
            .title(format!("A {kind}'s closure in a realm"))
            .summary(
                "What a realm's entailment says a thing or a traveler is, in core terms: its \
                 own atom, the core and space vocabularies and, for a thing, its home realm's \
                 vocabulary (a character belongs to no realm, so it has none), reasoned by the \
                 query the realm atom names, in a confined corridor, and projected to triples \
                 about it.",
            )
            .verb(Verb::Source)
            .verb(Verb::Meta)
            .input(
                ArgSpec::new("realm")
                    .summary("the key of the realm doing the reasoning")
                    .class(XSD_STRING)
                    .binding(),
            )
            .input(
                ArgSpec::new(kind)
                    .summary(format!("the {kind}'s key"))
                    .class(XSD_STRING)
                    .binding(),
            )
            .output(N_TRIPLES),
    )
}

/// `s` as an N-Triples string literal.
fn literal(s: &str) -> String {
    let mut out = String::from("\"");
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

/// The endpoint at `urn:resmud:realm:id:{realm}:customs:{kind}:id:{key}`, for a host of
/// `realms`: the realm's shapes over the closure of that thing (`kind` `thing`) or traveler
/// (`kind` `character`) in that realm, as sorted N-Triples: `<it> rml:customs <realm>`, and one
/// `rml:refusal` per line the shapes say. It is admitted only by an answer with no refusal; an
/// error is never an admission.
pub(crate) fn customs(realms: Vec<String>, kind: &'static str) -> AsyncFnEndpoint {
    let id = format!("resmud-customs-{kind}");
    AsyncFnEndpoint::new(id.clone(), move |inv| {
        let realms = realms.clone();
        Box::pin(async move {
            read_only(inv, "a realm's customs")?;
            let (realm, thing) = keys(inv, &realms, kind)?;
            let who = said(inv, &realm).await;
            let closure = inv
                .source(&iri(&format!(
                    "urn:resmud:realm:id:{realm}:closure:{kind}:id:{thing}"
                )))
                .await?;
            let closure = String::from_utf8(closure.bytes)
                .map_err(|_| unjudged(&who, &thing, "what it is cannot be read"))?;
            let shapes = inv
                .source(&iri(&format!("urn:resmud:realm:id:{realm}:shape")))
                .await
                .map_err(|_| unjudged(&who, &thing, "its rules cannot be read"))?
                .bytes;
            let lines = violations(inv, shapes, closure).await?;
            let subject = format!("<urn:resmud:{kind}:id:{thing}>");
            let mut triples = vec![format!(
                "{subject} <{LOCAL_VOCABULARY}customs> <urn:resmud:realm:id:{realm}> ."
            )];
            triples.extend(
                lines.iter().map(|line| {
                    format!("{subject} <{LOCAL_VOCABULARY}refusal> {} .", literal(line))
                }),
            );
            triples.sort();
            Ok(Representation::new(
                ReprType::new(N_TRIPLES),
                (triples.join("\n") + "\n").into_bytes(),
            )
            .cacheable())
        })
    })
    .with_description(
        Description::new(id)
            .title(format!("A realm's customs over a {kind}"))
            .summary(
                "The realm's shapes over the closure of the thing or traveler in that realm, in \
                 a confined corridor: what is judged, the realm, and one plain line per refusal.",
            )
            .verb(Verb::Source)
            .verb(Verb::Meta)
            .input(
                ArgSpec::new("realm")
                    .summary("the key of the realm whose customs judge the thing")
                    .class(XSD_STRING)
                    .binding(),
            )
            .input(
                ArgSpec::new(kind)
                    .summary(format!("the {kind}'s key"))
                    .class(XSD_STRING)
                    .binding(),
            )
            .output(N_TRIPLES),
    )
}

/// Why character `character`'s own description stops realm `realm` from judging her, said to
/// her as the end of a sentence (", because you are described in words the core vocabulary does
/// not explain"), or nothing when it is not her description that does. She can neither see nor
/// mend her own atom, so without it she and whoever keeps the world are told only that she is
/// stopped.
pub(crate) async fn because(inv: &Invocation<'_>, realm: &str, character: &str) -> String {
    match closure_of(inv, realm, "character", character).await {
        Ok(Closure::Unjudged(why)) => format!(", because {}", why.of_you()),
        _ => String::new(),
    }
}

/// Whether it is thing `thing` itself that stops realm `realm` from judging it: its own
/// description, or having none, no file of its own. Anything else is not the thing's doing.
pub(crate) async fn unjudged_itself(inv: &Invocation<'_>, realm: &str, thing: &str) -> bool {
    matches!(
        closure_of(inv, realm, "thing", thing).await,
        Ok(Closure::Unjudged(_) | Closure::Missing(_))
    )
}

/// The endpoint at `urn:resmud:realm:id:{realm}:listing:thing:id:{thing}`, for a host of
/// `realms`: the customs answer, or an empty graph for a thing that cannot be judged because of
/// what it is itself, or because it has no atom (see the module). An empty answer for a thing
/// its description stops the realm from judging is worked out again on every read: it stands on
/// a refusal, which the kernel does not keep.
pub(crate) fn listing(realms: Vec<String>) -> AsyncFnEndpoint {
    AsyncFnEndpoint::new("resmud-listing", move |inv| {
        let realms = realms.clone();
        Box::pin(async move {
            read_only(inv, "what a realm lists of a thing")?;
            let (realm, thing) = keys(inv, &realms, "thing")?;
            let customs = inv
                .source(&iri(&format!(
                    "urn:resmud:realm:id:{realm}:customs:thing:id:{thing}"
                )))
                .await;
            let listed = match customs {
                Ok(answer) => answer.bytes,
                Err(_) if unjudged_itself(inv, &realm, &thing).await => Vec::new(),
                Err(e) => return Err(e),
            };
            Ok(Representation::new(ReprType::new(N_TRIPLES), listed).cacheable())
        })
    })
    .with_description(
        Description::new("resmud-listing")
            .title("What a realm lists of a thing")
            .summary(
                "The realm's customs over the thing, or nothing when the thing's own \
                 description stops the realm from judging it or it has no file, so a list \
                 leaves out that thing and shows the rest.",
            )
            .verb(Verb::Source)
            .verb(Verb::Meta)
            .input(
                ArgSpec::new("realm")
                    .summary("the key of the realm whose rooms and inventories list the thing")
                    .class(XSD_STRING)
                    .binding(),
            )
            .input(
                ArgSpec::new("thing")
                    .summary("the thing's key")
                    .class(XSD_STRING)
                    .binding(),
            )
            .output(N_TRIPLES),
    )
}

#[cfg(test)]
mod tests {
    use super::identity;

    #[test]
    fn a_corridors_identity_never_names_two_lists_of_graphs_alike() {
        // IN-03 of the phase 4 review: the cache keys a confined answer on the corridor's name,
        // so two different lists of graphs must never give the same identity, even when a
        // graph's bytes hold a NUL.
        type Parts = &'static [&'static [u8]];
        let pairs: [(Parts, Parts); 3] = [
            (&[b"a\0b", b"c"], &[b"a", b"b\0c"]),
            (&[b"data\0", b"shapes"], &[b"data", b"\0shapes"]),
            (&[b"x", b""], &[b"x\0"]),
        ];
        for (one, other) in pairs {
            assert_ne!(
                identity(one.iter().copied()),
                identity(other.iter().copied()),
                "{one:?} and {other:?}"
            );
        }
    }
}
