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

// ---- sh:not over a class ----------------------------------------------------------------

/// A shape on things that admits no weapon, with `message` as its words when there is one,
/// and `more` after it: more of the realm's shapes.
fn no_weapons(message: Option<&str>, more: &str) -> String {
    let message = message
        .map(|m| format!(" ;\n    sh:message \"{m}\""))
        .unwrap_or_default();
    format!(
        "<urn:resmud:realm:id:first:shape:peaceful> a sh:NodeShape ;\n    \
         sh:targetClass rm:Item ;\n    \
         sh:not [ sh:class rm:Weapon ]{message} .\n{more}"
    )
}

/// `forge`: make a sword typed as each class in `classes`.
fn sword(classes: &[&str]) -> String {
    let classes: String = classes
        .iter()
        .map(|c| format!("\n  ((iri \"urn:resmud:thing:id:sword\") a rm:{c})"))
        .collect();
    format!(
        r#"(graph
  (prefix (rm "https://iriref.org/resmud/core#") (rdfs "http://www.w3.org/2000/01/rdf-schema#")){classes}
  ((iri "urn:resmud:thing:id:sword") rdfs:label "sword")
  ((iri "urn:resmud:thing:id:sword") rm:description "A sword, notched along its edge."))"#
    )
}

#[test]
fn a_thing_of_a_class_a_shape_forbids_is_refused_in_the_shapes_own_words() {
    let w = World::with_shapes(&no_weapons(
        Some("is a weapon, and the first realm admits none"),
        "",
    ));
    w.publish("forge", &sword(&["Item", "Weapon"]));
    let refused = w.play("sink urn:resmud:verb:id:forge");
    assert!(is(&refused, invalid), "{refused:?}");
    assert_eq!(
        said(&refused),
        "The realm's rules refuse the verb forge: \
         the sword is a weapon, and the first realm admits none."
    );
    assert!(!w.root().join("thing/sword.ttl").exists());
}

#[test]
fn a_forbidden_class_with_no_message_says_the_thing_cant_be_one() {
    let w = World::with_shapes(&no_weapons(None, ""));
    w.publish("forge", &sword(&["Item", "Weapon"]));
    let refused = w.play("sink urn:resmud:verb:id:forge");
    assert!(is(&refused, invalid), "{refused:?}");
    assert_eq!(
        said(&refused),
        "The realm's rules refuse the verb forge: \
         the sword can't be a weapon."
    );
    assert!(!w.root().join("thing/sword.ttl").exists());
}

#[test]
fn a_subclass_of_a_forbidden_class_is_refused_through_the_shapes_graph() {
    // A verb's plan writes only triples about its own atoms, so the subclass chain lives
    // where the candidate's graphs can see it: the realm's shapes.
    let w = World::with_shapes(&no_weapons(
        None,
        "@prefix rdfs: <http://www.w3.org/2000/01/rdf-schema#> .\n\
         rm:LaserBlaster rdfs:subClassOf rm:RangedWeapon .\n\
         rm:RangedWeapon rdfs:subClassOf rm:Weapon .\n",
    ));
    w.publish("forge", &sword(&["Item", "LaserBlaster"]));
    let refused = w.play("sink urn:resmud:verb:id:forge");
    assert!(is(&refused, invalid), "{refused:?}");
    assert_eq!(
        said(&refused),
        "The realm's rules refuse the verb forge: \
         the sword can't be a weapon."
    );
    assert!(!w.root().join("thing/sword.ttl").exists());
}

#[test]
fn a_thing_not_of_a_forbidden_class_is_written() {
    let w = World::with_shapes(&no_weapons(None, ""));
    w.publish("forge", &sword(&["Item"]));
    assert_eq!(
        w.play("sink urn:resmud:verb:id:forge").unwrap(),
        "You forge."
    );
    assert!(w.root().join("thing/sword.ttl").exists());
}

// ---- what the check cannot read ---------------------------------------------------------

#[test]
fn the_sample_realms_shapes_use_only_what_the_check_reads() {
    let w = World::new();
    w.publish("polish", POLISH);
    assert_eq!(
        w.play("sink urn:resmud:verb:id:polish lamp").unwrap(),
        "You polish the lamp."
    );
    assert!(w
        .file("thing/lamp.ttl")
        .contains("polished until it shines"));
}

/// A realm whose shapes add `turtle` refuses `polish lamp` with `sentence`, and the lamp is
/// left as it was: a shape the check cannot read refuses every write, never passes it.
fn refuses_every_write(sentence: &str, turtle: &str) {
    let w = World::with_shapes(turtle);
    w.publish("polish", POLISH);
    let lamp = w.file("thing/lamp.ttl");
    let refused = w.play("sink urn:resmud:verb:id:polish lamp");
    assert!(is(&refused, invalid), "{refused:?}");
    assert_eq!(
        said(&refused),
        format!("The realm's rules refuse the verb polish: {sentence}")
    );
    assert_eq!(w.file("thing/lamp.ttl"), lamp, "the lamp is unchanged");
}

/// One test per construct the check skips: each shape uses that construct and nothing else
/// the check cannot read, so its sentence names one. Where a construct's value is a shape or
/// a list of shapes, it is an IRI that names nothing, so no nested constraint adds a line.
macro_rules! unreadable {
    ($($test:ident: $sentence:literal, $turtle:literal;)*) => {
        $(
            #[test]
            fn $test() {
                refuses_every_write($sentence, $turtle);
            }
        )*
    };
}

unreadable! {
    a_shape_using_class_refuses_every_write:
        "the realm's shapes use class, which this check can't read yet.",
        "<urn:resmud:realm:id:first:shape:t> sh:targetClass rm:Item ; sh:property [ sh:path rm:description ; sh:class rm:Text ] .";
    a_shape_using_datatype_refuses_every_write:
        "the realm's shapes use datatype, which this check can't read yet.",
        "<urn:resmud:realm:id:first:shape:t> sh:targetClass rm:Item ; sh:property [ sh:path rm:description ; sh:datatype <http://www.w3.org/2001/XMLSchema#string> ] .";
    a_shape_using_node_kind_refuses_every_write:
        "the realm's shapes use nodeKind, which this check can't read yet.",
        "<urn:resmud:realm:id:first:shape:t> sh:targetClass rm:Item ; sh:property [ sh:path rm:description ; sh:nodeKind sh:Literal ] .";
    a_shape_using_min_exclusive_refuses_every_write:
        "the realm's shapes use minExclusive, which this check can't read yet.",
        "<urn:resmud:realm:id:first:shape:t> sh:targetClass rm:Item ; sh:property [ sh:path rm:weight ; sh:minExclusive 0 ] .";
    a_shape_using_min_inclusive_refuses_every_write:
        "the realm's shapes use minInclusive, which this check can't read yet.",
        "<urn:resmud:realm:id:first:shape:t> sh:targetClass rm:Item ; sh:property [ sh:path rm:weight ; sh:minInclusive 1 ] .";
    a_shape_using_max_exclusive_refuses_every_write:
        "the realm's shapes use maxExclusive, which this check can't read yet.",
        "<urn:resmud:realm:id:first:shape:t> sh:targetClass rm:Item ; sh:property [ sh:path rm:weight ; sh:maxExclusive 100 ] .";
    a_shape_using_max_inclusive_refuses_every_write:
        "the realm's shapes use maxInclusive, which this check can't read yet.",
        "<urn:resmud:realm:id:first:shape:t> sh:targetClass rm:Item ; sh:property [ sh:path rm:weight ; sh:maxInclusive 99 ] .";
    a_shape_using_min_length_refuses_every_write:
        "the realm's shapes use minLength, which this check can't read yet.",
        "<urn:resmud:realm:id:first:shape:t> sh:targetClass rm:Item ; sh:property [ sh:path rm:description ; sh:minLength 1 ] .";
    a_shape_using_max_length_refuses_every_write:
        "the realm's shapes use maxLength, which this check can't read yet.",
        "<urn:resmud:realm:id:first:shape:t> sh:targetClass rm:Item ; sh:property [ sh:path rm:description ; sh:maxLength 500 ] .";
    a_shape_using_pattern_refuses_every_write:
        "the realm's shapes use pattern, which this check can't read yet.",
        "<urn:resmud:realm:id:first:shape:t> sh:targetClass rm:Item ; sh:property [ sh:path rm:description ; sh:pattern \"^A\" ] .";
    a_shape_using_language_in_refuses_every_write:
        "the realm's shapes use languageIn, which this check can't read yet.",
        "<urn:resmud:realm:id:first:shape:t> sh:targetClass rm:Item ; sh:property [ sh:path rm:description ; sh:languageIn ( \"en\" ) ] .";
    a_shape_using_unique_lang_refuses_every_write:
        "the realm's shapes use uniqueLang, which this check can't read yet.",
        "<urn:resmud:realm:id:first:shape:t> sh:targetClass rm:Item ; sh:property [ sh:path rm:description ; sh:uniqueLang true ] .";
    a_shape_using_equals_refuses_every_write:
        "the realm's shapes use equals, which this check can't read yet.",
        "<urn:resmud:realm:id:first:shape:t> sh:targetClass rm:Item ; sh:property [ sh:path rm:description ; sh:equals rm:summary ] .";
    a_shape_using_disjoint_refuses_every_write:
        "the realm's shapes use disjoint, which this check can't read yet.",
        "<urn:resmud:realm:id:first:shape:t> sh:targetClass rm:Item ; sh:property [ sh:path rm:description ; sh:disjoint rm:summary ] .";
    a_shape_using_less_than_refuses_every_write:
        "the realm's shapes use lessThan, which this check can't read yet.",
        "<urn:resmud:realm:id:first:shape:t> sh:targetClass rm:Item ; sh:property [ sh:path rm:weight ; sh:lessThan rm:capacity ] .";
    a_shape_using_less_than_or_equals_refuses_every_write:
        "the realm's shapes use lessThanOrEquals, which this check can't read yet.",
        "<urn:resmud:realm:id:first:shape:t> sh:targetClass rm:Item ; sh:property [ sh:path rm:weight ; sh:lessThanOrEquals rm:capacity ] .";
    a_shape_using_and_refuses_every_write:
        "the realm's shapes use and, which this check can't read yet.",
        "<urn:resmud:realm:id:first:shape:t> sh:targetClass rm:Item ; sh:and <urn:resmud:realm:id:first:shape:nothing> .";
    a_shape_using_or_refuses_every_write:
        "the realm's shapes use or, which this check can't read yet.",
        "<urn:resmud:realm:id:first:shape:t> sh:targetClass rm:Item ; sh:or <urn:resmud:realm:id:first:shape:nothing> .";
    a_shape_using_xone_refuses_every_write:
        "the realm's shapes use xone, which this check can't read yet.",
        "<urn:resmud:realm:id:first:shape:t> sh:targetClass rm:Item ; sh:xone <urn:resmud:realm:id:first:shape:nothing> .";
    a_shape_using_node_refuses_every_write:
        "the realm's shapes use node, which this check can't read yet.",
        "<urn:resmud:realm:id:first:shape:t> sh:targetClass rm:Item ; sh:node <urn:resmud:realm:id:first:shape:nothing> .";
    a_shape_using_qualified_value_shape_refuses_every_write:
        "the realm's shapes use qualifiedValueShape, which this check can't read yet.",
        "<urn:resmud:realm:id:first:shape:t> sh:targetClass rm:Item ; sh:property [ sh:path rm:part ; sh:qualifiedValueShape <urn:resmud:realm:id:first:shape:nothing> ] .";
    a_shape_using_closed_refuses_every_write:
        "the realm's shapes use closed, which this check can't read yet.",
        "<urn:resmud:realm:id:first:shape:t> sh:targetClass rm:Item ; sh:closed true .";
    a_shape_using_has_value_refuses_every_write:
        "the realm's shapes use hasValue, which this check can't read yet.",
        "<urn:resmud:realm:id:first:shape:t> sh:targetClass rm:Item ; sh:property [ sh:path rm:color ; sh:hasValue \"brass\" ] .";
    a_shape_using_in_refuses_every_write:
        "the realm's shapes use in, which this check can't read yet.",
        "<urn:resmud:realm:id:first:shape:t> sh:targetClass rm:Item ; sh:property [ sh:path rm:color ; sh:in ( \"brass\" \"iron\" ) ] .";
    a_shape_using_target_node_refuses_every_write:
        "the realm's shapes use targetNode, which this check can't read yet.",
        "<urn:resmud:realm:id:first:shape:t> sh:targetNode <urn:resmud:thing:id:lamp> .";
    a_shape_using_target_subjects_of_refuses_every_write:
        "the realm's shapes use targetSubjectsOf, which this check can't read yet.",
        "<urn:resmud:realm:id:first:shape:t> sh:targetSubjectsOf rm:description .";
    a_shape_using_target_objects_of_refuses_every_write:
        "the realm's shapes use targetObjectsOf, which this check can't read yet.",
        "<urn:resmud:realm:id:first:shape:t> sh:targetObjectsOf rm:carries .";
    a_shape_using_sparql_refuses_every_write:
        "the realm's shapes use sparql, which this check can't read yet.",
        "<urn:resmud:realm:id:first:shape:t> sh:targetClass rm:Item ; sh:sparql <urn:resmud:realm:id:first:shape:nothing> .";
    a_shape_using_deactivated_refuses_every_write:
        "the realm's shapes use deactivated, which this check can't read yet.",
        "<urn:resmud:realm:id:first:shape:t> sh:targetClass rm:Item ; sh:deactivated true .";
    a_shape_using_severity_refuses_every_write:
        "the realm's shapes use severity, which this check can't read yet.",
        "<urn:resmud:realm:id:first:shape:t> sh:targetClass rm:Item ; sh:severity sh:Warning .";
    a_shape_using_a_path_that_is_not_one_property_refuses_every_write:
        "the realm's shapes use a path that is not one property, which this check can't read yet.",
        "<urn:resmud:realm:id:first:shape:t> sh:targetClass rm:Item ; sh:property [ sh:path ( rm:description rm:summary ) ; sh:minCount 1 ] .";
    a_shape_using_not_over_anything_but_a_class_refuses_every_write:
        "the realm's shapes use not over anything but a class, which this check can't read yet.",
        "<urn:resmud:realm:id:first:shape:t> sh:targetClass rm:Item ; sh:not <urn:resmud:realm:id:first:shape:nothing> .";
    a_shape_using_not_on_a_propertys_values_refuses_every_write:
        "the realm's shapes use not on a property's values, which this check can't read yet.",
        "<urn:resmud:realm:id:first:shape:t> sh:targetClass rm:Item ; sh:property [ sh:path rm:part ; sh:not [ sh:class rm:Weapon ] ] .";
}

// ---- after the phase 3 review -----------------------------------------------------------

/// `make`: a verb whose plan is `triples`, with the prefixes rm, rms and rdfs.
fn make(triples: &str) -> String {
    format!(
        r#"(graph
  (prefix (rm "https://iriref.org/resmud/core#") (rms "https://iriref.org/resmud/space#")
          (rdfs "http://www.w3.org/2000/01/rdf-schema#")){triples})"#
    )
}

#[test]
fn a_subclass_of_a_shapes_target_is_held_to_its_rules() {
    // CR-05: a class target reaches every subclass, as the sh:not branch does, so a realm
    // that declares a kind of item cannot slip one past the description floor.
    let w = World::with_shapes(
        "@prefix rdfs: <http://www.w3.org/2000/01/rdf-schema#> .\n\
         <urn:example:Weapon> rdfs:subClassOf rm:Item .\n",
    );
    w.publish(
        "forge",
        &make(
            r#"
  ((iri "urn:resmud:thing:id:blaster") a (iri "urn:example:Weapon"))
  ((iri "urn:resmud:thing:id:blaster") rdfs:label "blaster")"#,
        ),
    );
    let refused = w.play("sink urn:resmud:verb:id:forge");
    assert!(is(&refused, invalid), "{refused:?}");
    assert_eq!(
        said(&refused),
        "The realm's rules refuse the verb forge: the blaster has no description, and every \
         thing needs a text description, so give it one."
    );
    assert!(!w.root().join("thing/blaster.ttl").exists());
}

#[test]
fn a_subclass_of_a_shapes_target_within_its_rules_is_written() {
    let w = World::with_shapes(
        "@prefix rdfs: <http://www.w3.org/2000/01/rdf-schema#> .\n\
         <urn:example:Weapon> rdfs:subClassOf rm:Item .\n",
    );
    // The realm's vocabulary explains the class too: a thing described in a word only the shapes
    // know is one its customs could not judge, so the verb would be refused for that. Written
    // before the first request, so the kernel has read no other.
    std::fs::write(
        w.root().join("vocabulary.ttl"),
        "@prefix rdfs: <http://www.w3.org/2000/01/rdf-schema#> .\n\
         <urn:example:Weapon> rdfs:subClassOf <https://iriref.org/resmud/core#Item> .\n",
    )
    .unwrap();
    w.publish(
        "forge",
        &make(
            r#"
  ((iri "urn:resmud:thing:id:blaster") a (iri "urn:example:Weapon"))
  ((iri "urn:resmud:thing:id:blaster") rdfs:label "blaster")
  ((iri "urn:resmud:thing:id:blaster") rm:description "A blaster, humming.")"#,
        ),
    );
    assert_eq!(
        w.play("sink urn:resmud:verb:id:forge").unwrap(),
        "You forge."
    );
}

#[test]
fn a_forbidden_class_that_starts_with_a_vowel_takes_an() {
    // IN-01: "can't be an artifact", never "a artifact".
    let w = World::with_shapes(
        "<urn:resmud:realm:id:first:shape:plain> a sh:NodeShape ;\n    \
         sh:targetClass rm:Item ;\n    \
         sh:not [ sh:class rm:Artifact ] .\n",
    );
    w.publish(
        "conjure",
        &make(
            r#"
  ((iri "urn:resmud:thing:id:orb") a rm:Item)
  ((iri "urn:resmud:thing:id:orb") a rm:Artifact)
  ((iri "urn:resmud:thing:id:orb") rdfs:label "orb")
  ((iri "urn:resmud:thing:id:orb") rm:description "A glass orb, faintly warm.")"#,
        ),
    );
    let refused = w.play("sink urn:resmud:verb:id:conjure");
    assert_eq!(
        said(&refused),
        "The realm's rules refuse the verb conjure: the orb can't be an artifact."
    );
}

#[test]
fn a_thing_that_is_not_typed_as_one_is_refused() {
    // WR-05: no shape targets an untyped thing, so it would pass every rule; it is refused.
    let w = World::new();
    w.publish(
        "haunt",
        &make(
            r#"
  ((iri "urn:resmud:thing:id:ghost") rdfs:label "ghost")"#,
        ),
    );
    let refused = w.play("sink urn:resmud:verb:id:haunt");
    assert!(is(&refused, invalid), "{refused:?}");
    assert_eq!(
        said(&refused),
        "The realm's rules refuse the verb haunt: the ghost is not said to be an item, so the \
         realm's rules cannot check it."
    );
    assert!(!w.root().join("thing/ghost.ttl").exists());
}

unreadable! {
    a_property_shape_with_its_own_target_refuses_every_write:
        "the realm's shapes use a count that is not on a targeted shape's property, which this check can't read yet.",
        "<urn:resmud:realm:id:first:shape:t> a sh:PropertyShape ; sh:targetClass rm:Item ; sh:path rm:damage ; sh:maxCount 0 .";
    a_count_on_a_shape_with_no_path_refuses_every_write:
        "the realm's shapes use a count that is not on a targeted shape's property, which this check can't read yet.",
        "<urn:resmud:realm:id:first:shape:t> sh:targetClass rm:Item ; sh:minCount 1 .";
    a_reached_property_shape_with_a_target_of_its_own_refuses_every_write:
        "the realm's shapes use a property shape with a target of its own, which this check can't read yet.",
        "<urn:resmud:realm:id:first:shape:t> sh:targetClass rm:Item ; sh:property <urn:resmud:realm:id:first:shape:t:damage> . <urn:resmud:realm:id:first:shape:t:damage> sh:targetClass rm:Weapon ; sh:path rm:damage ; sh:maxCount 0 .";
    a_not_on_a_shape_with_no_target_refuses_every_write:
        "the realm's shapes use not on a shape with no target, which this check can't read yet.",
        "<urn:resmud:realm:id:first:shape:t> sh:not [ sh:class rm:Weapon ] .";
    a_shape_on_what_a_character_carries_refuses_every_write:
        "the realm's shapes use what a character carries, which this check can't read yet.",
        "<urn:resmud:realm:id:first:shape:t> sh:targetClass rm:Character ; sh:property [ sh:path rm:carries ; sh:maxCount 0 ] .";
    a_shape_on_what_a_room_contains_refuses_every_write:
        "the realm's shapes use what a room contains, which this check can't read yet.",
        "<urn:resmud:realm:id:first:shape:t> sh:targetClass rms:Room ; sh:property [ sh:path rms:contains ; sh:maxCount 3 ] .";
    a_count_that_is_not_a_whole_number_refuses_every_write:
        "the realm's shapes use a count that is not a whole number, which this check can't read yet.",
        "<urn:resmud:realm:id:first:shape:t> sh:targetClass rm:Item ; sh:property [ sh:path rm:damage ; sh:minCount \"1\" ] .";
    a_count_below_zero_refuses_every_write:
        "the realm's shapes use a count below zero, which this check can't read yet.",
        "<urn:resmud:realm:id:first:shape:t> sh:targetClass rm:Item ; sh:property [ sh:path rm:damage ; sh:maxCount -1 ] .";
}

// ---- a message the check can say ----------------------------------------------------------

unreadable! {
    a_shape_using_a_message_that_is_an_iri_refuses_every_write:
        "the realm's shapes use a message that is not words, which this check can't read yet.",
        "<urn:resmud:realm:id:first:shape:t> sh:targetClass rm:Item ; sh:property [ sh:path rm:damage ; sh:maxCount 0 ; sh:message <urn:example:message> ] .";
    a_shape_using_a_message_that_is_a_number_refuses_every_write:
        "the realm's shapes use a message that is not words, which this check can't read yet.",
        "<urn:resmud:realm:id:first:shape:t> sh:targetClass rm:Item ; sh:property [ sh:path rm:damage ; sh:maxCount 0 ; sh:message 42 ] .";
    a_shape_using_a_message_of_another_datatype_refuses_every_write:
        "the realm's shapes use a message that is not words, which this check can't read yet.",
        "<urn:resmud:realm:id:first:shape:t> sh:targetClass rm:Item ; sh:property [ sh:path rm:damage ; sh:maxCount 0 ; sh:message \"is a weapon\"^^<http://www.w3.org/2001/XMLSchema#anyURI> ] .";
}

/// A realm whose shapes add `turtle`, where `forge` makes `thing` from `plan` and breaks a
/// rule whose message is not words: both lines are said, the one naming the message and the
/// thing's own, "breaks one of the realm's rules". A violation never loses its line, so it
/// never passes, and nothing is written.
fn breaks_a_rule_it_cannot_say(turtle: &str, plan: &str, thing: &str) {
    let w = World::with_shapes(turtle);
    w.publish("forge", plan);
    let refused = w.play("sink urn:resmud:verb:id:forge");
    assert!(is(&refused, invalid), "{refused:?}");
    assert_eq!(
        said(&refused),
        format!(
            "The realm's rules refuse the verb forge: the realm's shapes use a message that is \
             not words, which this check can't read yet; the {thing} breaks one of the realm's \
             rules."
        )
    );
    assert!(!w.root().join(format!("thing/{thing}.ttl")).exists());
}

#[test]
fn a_thing_over_a_max_count_whose_message_is_not_words_still_has_its_line() {
    breaks_a_rule_it_cannot_say(
        "<urn:resmud:realm:id:first:shape:t> sh:targetClass rm:Item ; \
         sh:property [ sh:path rm:damage ; sh:maxCount 0 ; sh:message <urn:example:message> ] .",
        FORGE,
        "blaster",
    );
}

#[test]
fn a_thing_under_a_min_count_whose_message_is_not_words_still_has_its_line() {
    breaks_a_rule_it_cannot_say(
        "<urn:resmud:realm:id:first:shape:t> sh:targetClass rm:Item ; \
         sh:property [ sh:path rm:damage ; sh:minCount 1 ; sh:message 42 ] .",
        &sword(&["Item"]),
        "sword",
    );
}

#[test]
fn a_thing_of_a_forbidden_class_whose_message_is_not_words_still_has_its_line() {
    breaks_a_rule_it_cannot_say(
        "<urn:resmud:realm:id:first:shape:t> sh:targetClass rm:Item ; \
         sh:not [ sh:class rm:Weapon ] ; \
         sh:message \"is a weapon\"^^<http://www.w3.org/2001/XMLSchema#anyURI> .",
        &sword(&["Item", "Weapon"]),
        "sword",
    );
}

#[test]
fn a_message_with_a_language_tag_is_words_and_refuses_in_them() {
    let w = World::with_shapes(
        "<urn:resmud:realm:id:first:shape:unarmed> sh:targetClass rm:Item ; \
         sh:property [ sh:path rm:damage ; sh:maxCount 0 ; \
         sh:message \"is a weapon, and the first realm admits none\"@en ] .",
    );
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
