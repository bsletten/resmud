//! A realm's shapes are its customs: what may exist here, and what may not. The stored shapes
//! check refuses a verb whose atom breaks one, before anything is written, in the shape's own
//! words (its `sh:message`) or a plain default, after the thing's label or, when it has none,
//! its key. Never an IRI: each test reads the refusal the way a door shows it, and that
//! sentence must be plain.

mod common;

use common::*;
use resmud::ikigai_core::Error;

fn invalid(e: &Error) -> bool {
    matches!(e, Error::InvalidArgument { .. })
}

/// The sentence a player reads for a refusal: `resmud::refusal` of the error, which is what
/// a door shows. Every one is plain words.
fn said(answer: &resmud::ikigai_core::Result<String>) -> String {
    match answer {
        Err(e) => {
            let said = resmud::refusal(e);
            assert!(resmud::is_plain(&said), "not plain: {said}");
            said
        }
        Ok(text) => panic!("expected a refusal, got {text:?}"),
    }
}

// ---- sh:maxCount ------------------------------------------------------------------------

/// A shape on things that admits no damage, with `message` as its words when there is one.
fn no_damage(message: Option<&str>) -> String {
    let message = message
        .map(|m| format!(" ;\n    sh:message \"{m}\""))
        .unwrap_or_default();
    format!(
        "<urn:resmud:realm:id:first:shape:unarmed> a sh:NodeShape ;\n    \
         sh:targetClass rm:Item ;\n    \
         sh:property <urn:resmud:realm:id:first:shape:unarmed:damage> .\n\n\
         <urn:resmud:realm:id:first:shape:unarmed:damage>\n    \
         sh:path rm:damage ;\n    \
         sh:maxCount 0{message} .\n"
    )
}

/// `forge`: make a blaster, a thing that does damage.
const FORGE: &str = r#"(graph
  (prefix (rm "https://iriref.org/resmud/core#") (rdfs "http://www.w3.org/2000/01/rdf-schema#"))
  ((iri "urn:resmud:thing:id:blaster") a rm:Item)
  ((iri "urn:resmud:thing:id:blaster") rdfs:label "blaster")
  ((iri "urn:resmud:thing:id:blaster") rm:description "A blaster, humming.")
  ((iri "urn:resmud:thing:id:blaster") rm:damage 4))"#;

#[test]
fn a_thing_over_a_shapes_max_count_is_refused_in_the_shapes_own_words() {
    let w = World::with_shapes(&no_damage(Some(
        "is a weapon, and the first realm admits none",
    )));
    w.publish("forge", FORGE);
    let refused = w.play("sink urn:resmud:verb:id:forge");
    assert!(is(&refused, invalid), "{refused:?}");
    assert_eq!(
        said(&refused),
        "The realm's rules refuse the verb forge: \
         the blaster is a weapon, and the first realm admits none."
    );
    assert!(!w.root().join("thing/blaster.ttl").exists());
}

#[test]
fn a_max_count_of_zero_with_no_message_says_the_thing_must_have_none() {
    let w = World::with_shapes(&no_damage(None));
    w.publish("forge", FORGE);
    let refused = w.play("sink urn:resmud:verb:id:forge");
    assert!(is(&refused, invalid), "{refused:?}");
    assert_eq!(
        said(&refused),
        "The realm's rules refuse the verb forge: the blaster must have no damage."
    );
    assert!(!w.root().join("thing/blaster.ttl").exists());
}

/// A shape on things that admits one label at most, with no words of its own.
const ONE_LABEL: &str = "@prefix rdfs: <http://www.w3.org/2000/01/rdf-schema#> .\n\n\
     <urn:resmud:realm:id:first:shape:named> a sh:NodeShape ;\n    \
     sh:targetClass rm:Item ;\n    \
     sh:property <urn:resmud:realm:id:first:shape:named:label> .\n\n\
     <urn:resmud:realm:id:first:shape:named:label>\n    \
     sh:path rdfs:label ;\n    \
     sh:maxCount 1 .\n";

/// `conjure`: make a pebble with each label in `labels`.
fn conjure(labels: &[&str]) -> String {
    let labels: String = labels
        .iter()
        .map(|l| format!("\n  ((iri \"urn:resmud:thing:id:pebble\") rdfs:label \"{l}\")"))
        .collect();
    format!(
        r#"(graph
  (prefix (rm "https://iriref.org/resmud/core#") (rdfs "http://www.w3.org/2000/01/rdf-schema#"))
  ((iri "urn:resmud:thing:id:pebble") a rm:Item){labels}
  ((iri "urn:resmud:thing:id:pebble") rm:description "A smooth grey pebble."))"#
    )
}

#[test]
fn a_max_count_with_no_message_says_how_many_the_thing_can_carry() {
    let w = World::with_shapes(ONE_LABEL);
    w.publish("conjure", &conjure(&["pebble", "stone"]));
    let refused = w.play("sink urn:resmud:verb:id:conjure");
    assert!(is(&refused, invalid), "{refused:?}");
    assert_eq!(
        said(&refused),
        "The realm's rules refuse the verb conjure: the pebble can carry at most 1 label."
    );
    assert!(!w.root().join("thing/pebble.ttl").exists());
}

#[test]
fn a_thing_within_a_shapes_max_count_is_written() {
    let w = World::with_shapes(ONE_LABEL);
    w.publish("conjure", &conjure(&["pebble"]));
    assert_eq!(
        w.play("sink urn:resmud:verb:id:conjure").unwrap(),
        "You conjure."
    );
    assert!(w.root().join("thing/pebble.ttl").exists());
}
