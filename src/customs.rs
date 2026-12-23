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
    let corridor_id = Representation::new(turtle(), data.clone()).content_id();
    let corridor = EndpointSpace::new()
        // Uncacheable on purpose: the candidate is this call's, so nothing read from it may
        // be kept for the next one.
        .bind(
            Exact::new("urn:resmud:candidate:data"),
            FnEndpoint::new("resmud-candidate", move |_| {
                Ok(Representation::new(turtle(), data.clone()))
            }),
        )
        .bind(
            Exact::new("urn:resmud:candidate:shape"),
            FnEndpoint::new("resmud-candidate-shape", move |_| {
                Ok(Representation::new(turtle(), shapes.clone()))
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
/// answer N-Triples. The corridor's graphs are this call's, so nothing is cached from them.
async fn construct_confined(
    inv: &Invocation<'_>,
    query: String,
    graphs: Vec<(String, Vec<u8>)>,
    bindings: Value,
) -> Result<String> {
    let mut identity = Vec::new();
    let mut corridor = EndpointSpace::new();
    let mut names = Vec::new();
    for (name, bytes) in graphs {
        identity.extend_from_slice(name.as_bytes());
        identity.push(0);
        identity.extend_from_slice(&bytes);
        identity.push(0);
        names.push(name.clone());
        corridor = corridor.bind(
            Exact::new(name.as_str()),
            FnEndpoint::new("resmud-closure-graph", move |_| {
                Ok(Representation::new(turtle(), bytes.clone()))
            }),
        );
    }
    let corridor_id = Representation::new(turtle(), identity).content_id();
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

/// The refusal for a realm (`who`, as [`said`] says it) that cannot judge a thing, and why: an
/// error, never an admission.
fn unjudged(who: &str, thing: &str, why: &str) -> Error {
    Error::Conflict(format!("{who} cannot judge the {thing}: {why}"))
}

/// What realm `realm` is called in a sentence: its atom's label, its first letter lowered
/// ("the first realm", "the forge"), or "the {realm}" when it has none that is plain words.
async fn said(inv: &Invocation<'_>, realm: &str) -> String {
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

/// The realm and thing keys a closure or customs name was bound with, each checked: the realm
/// must be one this host serves.
fn keys(inv: &Invocation<'_>, realms: &[String]) -> Result<(String, String)> {
    let realm = inv.bindings.get("realm").unwrap_or_default().to_string();
    let thing = inv.bindings.get("thing").unwrap_or_default().to_string();
    if !is_key(&realm) || !realms.contains(&realm) {
        return Err(Error::NotFound(format!(
            "there is no realm called {realm} here"
        )));
    }
    if !is_key(&thing) {
        return Err(Error::InvalidArgument {
            name: "thing".into(),
            detail: format!("\"{thing}\" is not the name of a thing"),
        });
    }
    Ok((realm, thing))
}

/// Only a read is answered: a closure and customs are computed, never written.
fn read_only(inv: &Invocation<'_>, what: &str) -> Result<()> {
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
    Unjudged(String),
}

/// The closure of thing `thing` in realm `realm`, read by its own atom and home realm.
async fn closure_of(inv: &Invocation<'_>, realm: &str, thing: &str) -> Result<Closure> {
    // The thing's home realm, from the realms' world lists; one no list holds has no home,
    // and no vocabulary to read it by, so it is not judged.
    let home = read_text(inv, &format!("urn:resmud:thing:id:{thing}:realm")).await?;
    closure_from(inv, realm, thing, &home, None).await
}

/// The closure in realm `realm` of thing `thing`, whose home realm is `home`, as `candidate`
/// describes it (a verb's rewrite, not written yet) or, with none, as its atom does.
pub(crate) async fn closure_from(
    inv: &Invocation<'_>,
    realm: &str,
    thing: &str,
    home: &str,
    candidate: Option<&str>,
) -> Result<Closure> {
    let name = format!("urn:resmud:thing:id:{thing}");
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
                return Err(Error::NotFound(format!(
                    "there is no {thing} here for {who} to judge"
                )))
            }
            Err(e) => return Err(e),
        },
    };
    let home = format!("urn:resmud:realm:id:{home}:vocabulary");
    let mut graphs = vec![(name.clone(), atom)];
    for vocabulary in [
        "urn:resmud:vocabulary:id:core".to_string(),
        "urn:resmud:vocabulary:id:space".to_string(),
        home.clone(),
    ] {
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
        return Ok(Closure::Unjudged(
            "it is described in words its way to reason cannot follow".into(),
        ));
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
            } else if graph == home {
                "urn:resmud:judged:vocabulary".to_string()
            } else {
                graph
            };
            (graph, bytes)
        })
        .collect();
    let unexplained = construct_confined(inv, unexplained, judged, json!({})).await?;
    if !unexplained.trim().is_empty() {
        return Ok(Closure::Unjudged(format!(
            "it is described in words the {thing}'s own realm does not explain"
        )));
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
        return Ok(Closure::Unjudged("nothing is said about what it is".into()));
    }
    Ok(Closure::Known(lines.join("\n") + "\n"))
}

/// The endpoint at `urn:resmud:realm:id:{realm}:closure:thing:id:{thing}`, for a host of
/// `realms`: the thing's closure in that realm (see the module), as sorted N-Triples.
pub(crate) fn closure(realms: Vec<String>) -> AsyncFnEndpoint {
    AsyncFnEndpoint::new("resmud-closure", move |inv| {
        let realms = realms.clone();
        Box::pin(async move {
            read_only(inv, "a thing's closure")?;
            let (realm, thing) = keys(inv, &realms)?;
            let closure = match closure_of(inv, &realm, &thing).await? {
                Closure::Known(closure) => closure,
                Closure::Unjudged(why) => {
                    return Err(unjudged(&said(inv, &realm).await, &thing, &why))
                }
            };
            Ok(Representation::new(
                ReprType::new(N_TRIPLES),
                closure.into_bytes(),
            ))
        })
    })
    .with_description(
        Description::new("resmud-closure")
            .title("A thing's closure in a realm")
            .summary(
                "What a realm's entailment says a thing is, in core terms: the thing's atom, \
                 the core and space vocabularies and its home realm's vocabulary, reasoned by \
                 the query the realm atom names, in a confined corridor, and projected to \
                 triples about the thing.",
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
                ArgSpec::new("thing")
                    .summary("the thing's key")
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

/// The endpoint at `urn:resmud:realm:id:{realm}:customs:thing:id:{thing}`, for a host of
/// `realms`: the realm's shapes over the thing's closure in that realm, as sorted N-Triples:
/// `<thing> rml:customs <realm>`, and one `rml:refusal` per line the shapes say. A thing is
/// admitted only by an answer with no refusal; an error is never an admission.
pub(crate) fn customs(realms: Vec<String>) -> AsyncFnEndpoint {
    AsyncFnEndpoint::new("resmud-customs", move |inv| {
        let realms = realms.clone();
        Box::pin(async move {
            read_only(inv, "a realm's customs")?;
            let (realm, thing) = keys(inv, &realms)?;
            let who = said(inv, &realm).await;
            let closure = inv
                .source(&iri(&format!(
                    "urn:resmud:realm:id:{realm}:closure:thing:id:{thing}"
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
            let subject = format!("<urn:resmud:thing:id:{thing}>");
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
            ))
        })
    })
    .with_description(
        Description::new("resmud-customs")
            .title("A realm's customs over a thing")
            .summary(
                "The realm's shapes over the thing's closure in that realm, in a confined \
                 corridor: the thing, the realm, and one plain line per refusal.",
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
                ArgSpec::new("thing")
                    .summary("the thing's key")
                    .class(XSD_STRING)
                    .binding(),
            )
            .output(N_TRIPLES),
    )
}
