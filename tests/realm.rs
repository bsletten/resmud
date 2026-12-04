//! Realms side by side: the forge, the grove and the first realm in one host, each with its
//! own shapes, world list, vocabulary and named entailment. A thing's closure in a realm is
//! what that realm's entailment says it is, in core terms, and a realm's customs judge that
//! closure. Every refusal and every customs line is read the way a door shows it, and must be
//! plain words.

mod common;

use common::*;
use resmud::ikigai_core::Result;

/// The core vocabulary's namespace, as a closure's N-Triples spell it.
const RM: &str = "https://iriref.org/resmud/core#";

const RDF_TYPE: &str = "http://www.w3.org/1999/02/22-rdf-syntax-ns#type";
const RDFS_LABEL: &str = "http://www.w3.org/2000/01/rdf-schema#label";
const XSD_INTEGER: &str = "http://www.w3.org/2001/XMLSchema#integer";

/// The sentence a player reads for a refusal: `resmud::refusal` of the error, which is what a
/// door shows. Every one is plain words.
fn said<T: std::fmt::Debug>(answer: &Result<T>) -> String {
    match answer {
        Err(e) => {
            let said = resmud::refusal(e);
            assert!(resmud::is_plain(&said), "not plain: {said}");
            said
        }
        Ok(answer) => panic!("expected a refusal, got {answer:?}"),
    }
}

/// The closure of thing `thing` in realm `realm`, as `host` answers it.
fn closure(host: &Host, realm: &str, thing: &str) -> String {
    host.play(&format!(
        "source urn:resmud:realm:id:{realm}:closure:thing:id:{thing}"
    ))
    .unwrap_or_else(|e| panic!("the closure of the {thing} in the {realm}: {e:?}"))
}

/// Whether `closure` says the thing `thing` is a `class` (a core class's local name).
fn is_a(closure: &str, thing: &str, class: &str) -> bool {
    closure.contains(&format!(
        "<urn:resmud:thing:id:{thing}> <{RDF_TYPE}> <{RM}{class}> ."
    ))
}

/// Whether `closure` says `thing` has the core property `property` with the whole number
/// `value`.
fn says(closure: &str, thing: &str, property: &str, value: i64) -> bool {
    closure.contains(&format!(
        "<urn:resmud:thing:id:{thing}> <{RM}{property}> \"{value}\"^^<{XSD_INTEGER}> ."
    ))
}

#[test]
fn the_forges_blaster_is_a_weapon_by_its_closure_in_core_terms() {
    let host = Host::new(&["forge", "first"]);
    let closure = closure(&host, "forge", "blaster");
    for class in ["RangedWeapon", "Weapon", "Item", "Thing"] {
        assert!(is_a(&closure, "blaster", class), "{class}:\n{closure}");
    }
    assert!(says(&closure, "blaster", "damage", 4), "{closure}");
    assert!(says(&closure, "blaster", "range", 30), "{closure}");
    assert!(
        closure.contains(&format!(
            "<urn:resmud:thing:id:blaster> <{RDFS_LABEL}> \"blaster\" ."
        )),
        "{closure}"
    );
    // Only core terms: the forge's own class, which another realm cannot read, is not in it.
    assert!(!closure.contains("term:name:"), "{closure}");
    assert!(!closure.contains("EnergyLance"), "{closure}");
    // The blaster's own atom declares none of that.
    let atom = host.file("realm/forge/thing/blaster.ttl");
    assert!(
        !atom.contains("rm:Weapon") && !atom.contains("rm:Item"),
        "{atom}"
    );
    // The forge's customs read that closure and admit it: no refusal.
    let customs = host
        .play("source urn:resmud:realm:id:forge:customs:thing:id:blaster")
        .unwrap();
    assert_eq!(
        customs,
        "<urn:resmud:thing:id:blaster> <urn:resmud:term:name:customs> \
         <urn:resmud:realm:id:forge> .\n"
    );
    // A realm this host does not serve reasons about nothing.
    let refused = host.play("source urn:resmud:realm:id:grove:closure:thing:id:blaster");
    assert_eq!(said(&refused), "There is no realm called grove here.");
}

#[test]
fn every_realm_that_names_the_one_entailment_reads_the_same_closure() {
    let host = Host::new(&["forge", "first"]);
    for realm in ["forge", "first"] {
        let atom = host.file(&format!("realm/{realm}/realm.ttl"));
        assert!(
            atom.contains(&format!(
                "rml:entailment <urn:resmud:realm:id:{realm}:entailment>"
            )),
            "the {realm}'s atom names its own entailment:\n{atom}"
        );
    }
    assert_eq!(
        closure(&host, "first", "blaster"),
        closure(&host, "forge", "blaster")
    );
}
