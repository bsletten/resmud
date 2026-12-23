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

/// Write `body` to the file `rel` under the base, and name `name` on the last line of realm
/// `realm`'s world list, so a host of several realms gives it that home.
fn add(base: &std::path::Path, realm: &str, rel: &str, body: &str, name: &str) {
    std::fs::write(base.join("realm").join(realm).join(rel), body).unwrap();
    let list = base.join("realm").join(realm).join("world.txt");
    let mut world = std::fs::read_to_string(&list).unwrap();
    world.push_str(name);
    world.push('\n');
    std::fs::write(list, world).unwrap();
}

/// A thing of the forge, `thing/{key}.ttl`, with `triples` after its subject, listed in the
/// forge's world list.
fn forge_thing(base: &std::path::Path, key: &str, triples: &str) {
    add(
        base,
        "forge",
        &format!("thing/{key}.ttl"),
        &format!(
            "@prefix rm: <https://iriref.org/resmud/core#> .\n\
             @prefix rdfs: <http://www.w3.org/2000/01/rdf-schema#> .\n\
             @prefix forge: <urn:resmud:realm:id:forge:term:name:> .\n\n\
             <urn:resmud:thing:id:{key}> {triples} .\n"
        ),
        &format!("urn:resmud:thing:id:{key}"),
    );
}

/// Add `turtle` to realm `realm`'s own vocabulary.
fn explain(base: &std::path::Path, realm: &str, turtle: &str) {
    let words = base.join("realm").join(realm).join("vocabulary.ttl");
    let mut vocabulary = std::fs::read_to_string(&words).unwrap();
    vocabulary.push_str(&format!("\n{PREFIXES}{turtle}\n"));
    std::fs::write(words, vocabulary).unwrap();
}

/// The forge and the grove, with `fill` writing the forge's extra things.
fn forge_and_grove(fill: impl FnOnce(&std::path::Path)) -> Host {
    Host::prepared(&["forge", "grove"], fill).unwrap()
}

/// The refusal lines of a customs answer, each read as a player reads it, and each plain.
fn refusals(customs: &str) -> Vec<String> {
    let lines: Vec<String> = customs
        .lines()
        .filter_map(|line| line.split_once("<urn:resmud:term:name:refusal> \""))
        .map(|(_, rest)| {
            rest.trim_end_matches(" .")
                .trim_end_matches('"')
                .replace("\\\"", "\"")
                .replace("\\\\", "\\")
        })
        .collect();
    for line in &lines {
        assert!(resmud::is_plain(line), "not plain: {line}");
    }
    lines
}

/// The customs of realm `realm` over thing `thing`, as `host` answers them.
fn customs(host: &Host, realm: &str, thing: &str) -> String {
    customs_by(|line| host.play(line), realm, thing)
}

/// The customs of realm `realm` over thing `thing`, as `play` answers them: a host's or a
/// world's REPL line.
fn customs_by(play: impl Fn(&str) -> Result<String>, realm: &str, thing: &str) -> String {
    let answer = play(&format!(
        "source urn:resmud:realm:id:{realm}:customs:thing:id:{thing}"
    ))
    .unwrap_or_else(|e| panic!("the {realm}'s customs over the {thing}: {e:?}"));
    assert!(
        answer.contains(&format!(
            "<urn:resmud:thing:id:{thing}> <urn:resmud:term:name:customs> \
             <urn:resmud:realm:id:{realm}> ."
        )),
        "{answer}"
    );
    answer
}

// ---- RDFS's four rules ------------------------------------------------------------------

#[test]
fn entailment_rdfs9_reaches_every_core_superclass_of_a_realm_class() {
    // An energy lance and nothing more: no damage, no range, no core class.
    let host = forge_and_grove(|base| {
        forge_thing(
            base,
            "lance",
            "a forge:EnergyLance ; rdfs:label \"lance\" ; rm:description \"A lance.\"",
        )
    });
    let closure = closure(&host, "grove", "lance");
    for class in ["RangedWeapon", "Weapon", "Item", "Thing"] {
        assert!(is_a(&closure, "lance", class), "{class}:\n{closure}");
    }
}

#[test]
fn entailment_rdfs2_makes_a_thing_with_damage_a_weapon() {
    let host = forge_and_grove(|base| {
        forge_thing(
            base,
            "club",
            "a rm:Item ; rdfs:label \"club\" ; rm:description \"A club.\" ; rm:damage 2",
        )
    });
    let closure = closure(&host, "forge", "club");
    assert!(is_a(&closure, "club", "Weapon"), "{closure}");
    assert!(says(&closure, "club", "damage", 2), "{closure}");
    // Only what its domain reaches: a weapon is not a ranged weapon.
    assert!(!is_a(&closure, "club", "RangedWeapon"), "{closure}");
}

#[test]
fn entailment_rdfs3_makes_what_a_character_wields_a_weapon_and_never_types_a_literal() {
    // The stick's own atom says alice wields it, and nothing else makes it a weapon.
    let host = forge_and_grove(|base| {
        forge_thing(
            base,
            "stick",
            "a rm:Item ; rdfs:label \"stick\" ; rm:description \"A stick.\" .\n\n\
             <urn:resmud:character:id:alice> rm:wields <urn:resmud:thing:id:stick>",
        )
    });
    let closure = closure(&host, "forge", "stick");
    assert!(is_a(&closure, "stick", "Weapon"), "{closure}");
    // The range of rm:damage, rm:range and rm:description is a datatype: a value is never
    // typed by it, so no entailed type has a literal for its subject or a datatype for its
    // class.
    let blaster = closure_entailed(&host, "blaster");
    for line in blaster.lines().filter(|line| line.contains(RDF_TYPE)) {
        assert!(line.starts_with('<'), "a literal typed: {line}");
        assert!(
            !line.contains("XMLSchema#"),
            "a datatype as a class: {line}"
        );
    }
}

#[test]
fn entailment_rdfs7_says_a_realms_own_damage_as_core_damage() {
    let host = forge_and_grove(|base| {
        forge_thing(
            base,
            "coil",
            "a rm:Item ; rdfs:label \"coil\" ; rm:description \"A coil.\" ; forge:charge 3",
        )
    });
    let closure = closure(&host, "grove", "coil");
    assert!(says(&closure, "coil", "damage", 3), "{closure}");
    assert!(is_a(&closure, "coil", "Weapon"), "{closure}");
}

/// The forge and the first realm, with `fill` writing the forge's extra things: the first
/// realm's customs refuse every weapon, so they say whether a closure reached `rm:Weapon`.
fn forge_and_first(fill: impl FnOnce(&std::path::Path)) -> Host {
    Host::prepared(&["forge", "first"], fill).unwrap()
}

#[test]
fn entailment_rdfs9_follows_a_type_said_through_a_subproperty_of_rdf_type() {
    // CR-01 of the phase 4 review: the rod says it is a ranged weapon only by a word the forge
    // makes a subproperty of rdf:type. By RDFS it is a ranged weapon (rdfs7), so a weapon and
    // an item (rdfs9), and the first realm refuses it as it refuses a thing that says
    // `a rm:RangedWeapon` outright.
    let host = forge_and_first(|base| {
        explain(
            base,
            "forge",
            "forge:kind a rdf:Property ; rdfs:subPropertyOf rdf:type .",
        );
        forge_thing(
            base,
            "rod",
            "a rm:Item ; rdfs:label \"rod\" ; rm:description \"A rod.\" ;\n    \
             forge:kind rm:RangedWeapon",
        )
    });
    let rod = closure(&host, "first", "rod");
    for class in ["RangedWeapon", "Weapon", "Item", "Thing"] {
        assert!(is_a(&rod, "rod", class), "{class}:\n{rod}");
    }
    assert_eq!(
        refusals(&customs(&host, "first", "rod")),
        ["the rod is a weapon, and the first realm admits none"]
    );
    // A word made a subproperty of rdf:type through another is followed the same way.
    let host = forge_and_first(|base| {
        explain(
            base,
            "forge",
            "forge:kind rdfs:subPropertyOf forge:sort .\n\
             forge:sort rdfs:subPropertyOf rdf:type .",
        );
        forge_thing(
            base,
            "pike",
            "a rm:Item ; rdfs:label \"pike\" ; rm:description \"A pike.\" ;\n    \
             forge:kind rm:MeleeWeapon",
        )
    });
    let pike = closure(&host, "first", "pike");
    assert!(is_a(&pike, "pike", "Weapon"), "{pike}");
    assert_eq!(
        refusals(&customs(&host, "first", "pike")),
        ["the pike is a weapon, and the first realm admits none"]
    );
    // When only the thing's own atom explains the word, as the review's rod did (it made
    // itself the property), no realm takes the atom's word for it: none can judge the thing.
    for (key, triples) in [
        (
            "rod",
            "a rm:Item ; rdfs:label \"rod\" ; rm:description \"A rod.\" ;\n    \
             rdfs:subPropertyOf <http://www.w3.org/1999/02/22-rdf-syntax-ns#type> ;\n    \
             <urn:resmud:thing:id:rod> rm:RangedWeapon",
        ),
        (
            "pike",
            "a rm:Item ; rdfs:label \"pike\" ; rm:description \"A pike.\" ;\n    \
             <urn:example:kind> rm:MeleeWeapon .\n\n\
             <urn:example:kind> rdfs:subPropertyOf <urn:example:sort> .\n\
             <urn:example:sort> rdfs:subPropertyOf <http://www.w3.org/1999/02/22-rdf-syntax-ns#type>",
        ),
    ] {
        let host = forge_and_first(|base| forge_thing(base, key, triples));
        let refused = host.play(&format!(
            "source urn:resmud:realm:id:first:customs:thing:id:{key}"
        ));
        assert_eq!(
            said(&refused),
            format!(
                "The first realm cannot judge the {key}: it is described in words the {key}'s \
                 own realm does not explain."
            )
        );
    }
}

#[test]
fn customs_closed_for_schema_the_four_rules_cannot_follow() {
    // RDFS would make each of these a weapon, through a schema triple the stored entailment
    // reads only as asserted: a property that is a subproperty of rdfs:subClassOf (so the
    // stick's class is a subclass of rm:Weapon), and a domain given to rdf:type itself (so the
    // spike, an item only by entailment, since alice carries it, is a weapon). Each is an
    // item the first realm admitted before; now it cannot judge either, and says so.
    for (key, triples) in [
        (
            "stick",
            "a rm:Item , <urn:example:Stick> ; rdfs:label \"stick\" ; rm:description \"A stick.\" .\n\n\
             <urn:example:kind> rdfs:subPropertyOf rdfs:subClassOf .\n\
             <urn:example:Stick> <urn:example:kind> rm:Weapon",
        ),
        (
            "spike",
            "rdfs:label \"spike\" ; rm:description \"A spike.\" .\n\n\
             <urn:resmud:character:id:alice> rm:carries <urn:resmud:thing:id:spike> .\n\
             <http://www.w3.org/1999/02/22-rdf-syntax-ns#type> rdfs:domain rm:Weapon",
        ),
    ] {
        let host = forge_and_first(|base| forge_thing(base, key, triples));
        let refused = host.play(&format!(
            "source urn:resmud:realm:id:first:customs:thing:id:{key}"
        ));
        assert!(
            matches!(refused, Err(resmud::ikigai_core::Error::Conflict(_))),
            "{key}: {refused:?}"
        );
        assert_eq!(
            said(&refused),
            format!(
                "The first realm cannot judge the {key}: it is described in words its way to \
                 reason cannot follow."
            )
        );
    }
}

/// Turtle's prefixes for a thing's atom in these tests.
const PREFIXES: &str = "@prefix rm: <https://iriref.org/resmud/core#> .\n\
     @prefix rdf: <http://www.w3.org/1999/02/22-rdf-syntax-ns#> .\n\
     @prefix rdfs: <http://www.w3.org/2000/01/rdf-schema#> .\n\
     @prefix forge: <urn:resmud:realm:id:forge:term:name:> .\n\
     @prefix grove: <urn:resmud:realm:id:grove:term:name:> .\n\n";

/// All three realms, with a grove thing, the relic, whose atom also says `body`, and
/// `vocabulary` added to the grove's own.
fn grove_relic(body: &str, vocabulary: &str) -> Host {
    Host::prepared(&["forge", "grove", "first"], |base| {
        std::fs::create_dir_all(base.join("realm/grove/thing")).unwrap();
        add(
            base,
            "grove",
            "thing/relic.ttl",
            &format!(
                "{PREFIXES}<urn:resmud:thing:id:relic> a rm:Item ; rdfs:label \"relic\" ;\n    \
                 rm:description \"A relic.\" .\n{body}\n"
            ),
            "urn:resmud:thing:id:relic",
        );
        explain(base, "grove", vocabulary);
    })
    .unwrap()
}

/// Every realm answers that it cannot judge the relic, in the words a player reads.
fn nobody_can_judge(host: &Host, case: &str) {
    for (realm, who) in [("first", "The first realm"), ("grove", "The grove")] {
        let refused = host.play(&format!(
            "source urn:resmud:realm:id:{realm}:customs:thing:id:relic"
        ));
        assert!(
            matches!(refused, Err(resmud::ikigai_core::Error::Conflict(_))),
            "{case}: {refused:?}"
        );
        assert_eq!(
            said(&refused),
            format!(
                "{who} cannot judge the relic: it is described in words the relic's own realm \
                 does not explain."
            ),
            "{case}"
        );
    }
}

#[test]
fn customs_closed_for_a_word_the_things_own_realm_does_not_explain() {
    // Each says the relic is a weapon, or hides that it may be, in a word that neither core,
    // space nor the grove defines. The forge does define forge:charge (a damage) and
    // forge:EnergyLance (a ranged weapon), but a grove thing is read by the grove's words, so
    // the first realm used to drop them unread and admit it.
    for body in [
        "<urn:resmud:thing:id:relic> forge:charge 9 .",
        "<urn:resmud:thing:id:relic> a forge:EnergyLance .",
        // A misspelled core word, and a class with no name.
        "<urn:resmud:thing:id:relic> rm:damgae 9 .",
        "<urn:resmud:thing:id:relic> a [ rdfs:label \"weapon\" ] .",
        // Said of the relic by another subject in its atom.
        "<urn:resmud:character:id:alice> forge:brandishes <urn:resmud:thing:id:relic> .",
        // The atom explains the word itself, harmlessly: an atom is not a vocabulary.
        "<urn:resmud:thing:id:relic> forge:charge 9 .\n\
         forge:charge a rdf:Property ; rdfs:subPropertyOf rdfs:comment .",
        // The atom hangs a word of the forge's above a core class it uses.
        "rm:Item rdfs:subClassOf forge:EnergyLance .",
    ] {
        nobody_can_judge(&grove_relic(body, ""), body);
    }
}

#[test]
fn customs_closed_for_a_realms_word_that_leads_to_one_nothing_explains() {
    // The grove defines the word the relic uses, but by a word of the forge's it does not
    // define, so the reasoning stops short of core.
    for (body, vocabulary) in [
        (
            "<urn:resmud:thing:id:relic> a grove:Lance .",
            "grove:Lance a rdfs:Class ; rdfs:subClassOf forge:EnergyLance .",
        ),
        (
            "<urn:resmud:thing:id:relic> grove:glow 9 .",
            "grove:glow a rdf:Property ; rdfs:subPropertyOf forge:charge .",
        ),
        (
            "<urn:resmud:thing:id:relic> grove:glow 9 .",
            "grove:glow a rdf:Property ; rdfs:domain forge:EnergyLance .",
        ),
        (
            "<urn:resmud:character:id:alice> grove:lifts <urn:resmud:thing:id:relic> .",
            "grove:lifts a rdf:Property ; rdfs:range forge:EnergyLance .",
        ),
        (
            "<urn:resmud:thing:id:relic> grove:kind forge:EnergyLance .",
            "grove:kind a rdf:Property ; rdfs:subPropertyOf rdf:type .",
        ),
    ] {
        nobody_can_judge(&grove_relic(body, vocabulary), vocabulary);
    }
}

#[test]
fn customs_judge_a_thing_whose_every_word_its_realm_explains() {
    // Harmless words the grove defines are read and admitted, though they reach no core term.
    let host = grove_relic(
        "<urn:resmud:thing:id:relic> a grove:Keepsake ; grove:age 9 ; rdfs:comment \"old\" .",
        "grove:Keepsake a rdfs:Class ; rdfs:subClassOf rm:Item .\n\
         grove:age a rdf:Property .",
    );
    assert!(refusals(&customs(&host, "first", "relic")).is_empty());
    // And a word that leads to core is judged by where it leads.
    let host = grove_relic(
        "<urn:resmud:thing:id:relic> grove:glow 9 .",
        "grove:glow a rdf:Property ; rdfs:subPropertyOf rm:damage .",
    );
    assert_eq!(
        refusals(&customs(&host, "first", "relic")),
        ["the relic is a weapon, and the first realm admits none"]
    );
}

#[test]
fn the_closure_holds_only_core_triples_about_the_thing() {
    // The forge defines forge:heat, which reaches no core term, so the closure drops it.
    let host = forge_and_grove(|base| {
        explain(base, "forge", "forge:heat a rdf:Property .");
        forge_thing(
            base,
            "kettle",
            "a forge:EnergyLance ; rdfs:label \"kettle\" ; rm:description \"A kettle.\" ; \
             forge:heat 9 ; rdfs:comment \"hot\" .\n\n\
             <urn:resmud:thing:id:blaster> rm:damage 99 .\n\
             <urn:resmud:character:id:alice> rm:wields <urn:resmud:thing:id:kettle>",
        )
    });
    let closure = closure(&host, "forge", "kettle");
    assert!(is_a(&closure, "kettle", "Weapon"), "{closure}");
    for line in closure.lines() {
        assert!(
            line.starts_with("<urn:resmud:thing:id:kettle> "),
            "about another subject: {line}"
        );
        let predicate = line.split(' ').nth(1).unwrap();
        let core = |iri: &str| {
            iri.starts_with(&format!("<{RM}"))
                || iri.starts_with("<https://iriref.org/resmud/space#")
        };
        if predicate == format!("<{RDF_TYPE}>") {
            assert!(core(line.split(' ').nth(2).unwrap()), "{line}");
        } else {
            assert!(
                core(predicate) || predicate == format!("<{RDFS_LABEL}>"),
                "{line}"
            );
        }
    }
}

/// The whole of what the forge's entailment says over the thing `thing`'s atom and the core
/// vocabulary, before the closure projects it.
fn closure_entailed(host: &Host, thing: &str) -> String {
    use resmud::ikigai_core::{ArgRef, Request, Verb};
    let request = Request::new(Verb::Source, iri("urn:sparql:construct"))
        .with_arg(
            "query",
            ArgRef::Reference(iri("urn:resmud:realm:id:forge:entailment")),
        )
        .with_arg(
            "graph",
            ArgRef::Inline(
                format!("urn:resmud:thing:id:{thing} urn:resmud:vocabulary:id:core").into_bytes(),
            ),
        )
        .with_arg("as", ArgRef::Inline(b"application/n-triples".to_vec()));
    let answer = host
        .issue(request, &host.alice(), resmud::corridor("alice"))
        .unwrap();
    String::from_utf8(answer.bytes).unwrap()
}

// ---- the home realm ---------------------------------------------------------------------

#[test]
fn home_realm_is_the_realm_whose_world_list_names_it() {
    let host = Host::new(&["forge", "grove", "first"]);
    for (name, home) in [
        ("thing:id:blaster", "forge"),
        ("room:id:smithy", "forge"),
        ("room:id:glade", "grove"),
        ("thing:id:lamp", "first"),
        ("room:id:kitchen", "first"),
    ] {
        assert_eq!(
            host.play(&format!("source urn:resmud:{name}:realm"))
                .unwrap(),
            home,
            "{name}"
        );
    }
}

#[test]
fn home_realm_of_a_name_no_list_holds_is_not_found() {
    let host = Host::new(&["forge", "grove"]);
    let refused = host.play("source urn:resmud:thing:id:anvil:realm");
    assert!(
        matches!(refused, Err(resmud::ikigai_core::Error::NotFound(_))),
        "{refused:?}"
    );
    assert_eq!(said(&refused), "No realm here lists the anvil.");
    // A thing no list names has no home, so no realm can judge it. (A realm whose directory
    // holds such a thing does not open: `a_thing_no_world_list_names_does_not_open`.)
    let refused = host.play("source urn:resmud:realm:id:grove:customs:thing:id:pebble");
    assert_eq!(said(&refused), "No realm here lists the pebble.");
}

#[test]
fn home_realm_in_a_host_of_one_realm_is_that_realm_without_reading_its_list() {
    let w = World::new();
    // The list is gone before the first request, and a thing no list ever named is asked.
    std::fs::remove_file(w.path("world.txt")).unwrap();
    for name in ["thing:id:lamp", "thing:id:pebble", "room:id:kitchen"] {
        assert_eq!(
            w.play(&format!("source urn:resmud:{name}:realm")).unwrap(),
            "first",
            "{name}"
        );
    }
}

// ---- customs, per realm -----------------------------------------------------------------

#[test]
fn the_forges_customs_refuse_a_thing_with_no_description_and_admit_the_blaster() {
    let host =
        forge_and_grove(|base| forge_thing(base, "ingot", "a rm:Item ; rdfs:label \"ingot\""));
    assert_eq!(
        refusals(&customs(&host, "forge", "ingot")),
        ["the ingot has no description, and every thing needs a text description, so give it one"]
    );
    assert!(refusals(&customs(&host, "forge", "blaster")).is_empty());
}

#[test]
fn the_groves_customs_admit_the_forges_blaster() {
    let host = Host::new(&["forge", "grove"]);
    assert!(refusals(&customs(&host, "grove", "blaster")).is_empty());
}

// ---- fail closed ------------------------------------------------------------------------

#[test]
fn customs_closed_when_the_realms_shapes_use_what_the_check_cannot_read() {
    let host = forge_and_grove(|base| {
        let shapes = base.join("realm/grove/shape.ttl");
        let mut turtle = std::fs::read_to_string(&shapes).unwrap();
        turtle.push_str(
            "\n@prefix rdfs: <http://www.w3.org/2000/01/rdf-schema#> .\n\
             <urn:resmud:realm:id:grove:shape:name> a sh:NodeShape ;\n    \
             sh:targetClass rm:Item ;\n    \
             sh:property [ sh:path rdfs:label ; sh:pattern \"^[a-z]+$\" ] .\n",
        );
        std::fs::write(shapes, turtle).unwrap();
        forge_thing(
            base,
            "feather",
            "a rm:Item ; rdfs:label \"feather\" ; rm:description \"A feather.\"",
        );
    });
    for thing in ["blaster", "feather"] {
        let lines = refusals(&customs(&host, "grove", thing));
        assert!(
            lines.contains(
                &"the realm's shapes use pattern, which this check can't read yet".to_string()
            ),
            "{thing}: {lines:?}"
        );
    }
}

#[test]
fn customs_closed_for_a_thing_with_no_atom() {
    let w = World::new();
    let refused = w.play("source urn:resmud:realm:id:first:customs:thing:id:ghost");
    assert!(
        matches!(refused, Err(resmud::ikigai_core::Error::NotFound(_))),
        "{refused:?}"
    );
    assert_eq!(
        said(&refused),
        "There is no ghost here for the first realm to judge."
    );
}

#[test]
fn customs_closed_when_the_realms_entailment_cannot_be_read() {
    // A realm atom naming a reasoning nothing serves.
    let host = forge_and_grove(|base| {
        let atom = base.join("realm/forge/realm.ttl");
        let turtle = std::fs::read_to_string(&atom).unwrap().replace(
            "<urn:resmud:realm:id:forge:entailment>",
            "<urn:resmud:realm:id:forge:reasoning>",
        );
        std::fs::write(atom, turtle).unwrap();
    });
    let refused = host.play("source urn:resmud:realm:id:forge:customs:thing:id:blaster");
    assert!(
        matches!(refused, Err(resmud::ikigai_core::Error::Conflict(_))),
        "{refused:?}"
    );
    assert_eq!(
        said(&refused),
        "The forge cannot judge the blaster: its way to reason cannot be read."
    );
    // A realm atom naming none.
    let host = forge_and_grove(|base| {
        let atom = base.join("realm/grove/realm.ttl");
        let turtle = std::fs::read_to_string(&atom).unwrap().replace(
            "    rml:entailment <urn:resmud:realm:id:grove:entailment> ;\n",
            "",
        );
        std::fs::write(atom, turtle).unwrap();
    });
    let refused = host.play("source urn:resmud:realm:id:grove:customs:thing:id:blaster");
    assert_eq!(
        said(&refused),
        "The grove cannot judge the blaster: it does not name one way to reason."
    );
}

// ---- sealed -----------------------------------------------------------------------------

#[test]
fn sealed_a_verb_cannot_write_a_realms_vocabulary_or_entailment() {
    let w = World::new();
    for (name, subject) in [
        ("rename", "urn:resmud:realm:id:first:vocabulary"),
        ("reason", "urn:resmud:realm:id:first:entailment"),
    ] {
        let before = (w.file("vocabulary.ttl"), w.file("realm.ttl"));
        w.publish(
            name,
            &format!(
                r#"(graph
  (prefix (rdfs "http://www.w3.org/2000/01/rdf-schema#"))
  ((iri "{subject}") rdfs:label "changed"))"#
            ),
        );
        let refused = w.play(&format!("sink urn:resmud:verb:id:{name}"));
        assert!(
            matches!(refused, Err(resmud::ikigai_core::Error::Denied(_))),
            "{name}: {refused:?}"
        );
        assert_eq!(
            said(&refused),
            format!(
                "The verb {name} would change the realm itself, and no verb may change the realm, its rules or its authors: that is legislation, not play."
            )
        );
        assert_eq!(before, (w.file("vocabulary.ttl"), w.file("realm.ttl")));
    }
}

#[test]
fn sealed_a_raw_sink_to_a_realms_vocabulary_or_entailment_is_refused() {
    let w = World::new();
    let host = Host::new(&["forge", "grove"]);
    for name in ["vocabulary", "entailment"] {
        let vocabulary = w.file("vocabulary.ttl");
        let refused = w.play(&format!("sink urn:resmud:realm:id:first:{name} changed"));
        assert!(refused.is_err(), "{name}: {refused:?}");
        said(&refused);
        assert_eq!(w.file("vocabulary.ttl"), vocabulary);
        let forge = host.file("realm/forge/vocabulary.ttl");
        let refused = host.play(&format!("sink urn:resmud:realm:id:forge:{name} changed"));
        assert!(refused.is_err(), "{name}: {refused:?}");
        said(&refused);
        assert_eq!(host.file("realm/forge/vocabulary.ttl"), forge);
    }
    // The stored reasoning and the vocabularies are the crate's, served for reading only.
    for name in [
        "urn:resmud:query:id:entailment",
        "urn:resmud:query:id:closure",
        "urn:resmud:vocabulary:id:core",
        "urn:resmud:vocabulary:id:space",
    ] {
        let refused = host.play(&format!("sink {name} changed"));
        assert!(
            matches!(refused, Err(resmud::ikigai_core::Error::Unsupported { .. })),
            "{name}: {refused:?}"
        );
        said(&refused);
    }
}

#[test]
fn sealed_player_of_writes_no_world_list() {
    let host = Host::new(&["forge", "grove", "first"]);
    let alice = host.alice();
    let scopes = alice.scopes().expect("a player's capability is scoped");
    let writes: Vec<&str> = scopes
        .iter()
        .filter_map(|scope| scope.strip_prefix("urn:cap:fs:write:"))
        .collect();
    assert!(!writes.is_empty());
    for realm in &host.realms {
        for sealed in ["world.txt", "vocabulary.ttl", "shape.ttl", "realm.ttl"] {
            let file = realm.root().join(sealed);
            let file = file.to_str().unwrap();
            for write in &writes {
                assert!(
                    file != *write && !file.starts_with(&format!("{write}/")),
                    "{write} covers {file}"
                );
            }
        }
        // What a move rewrites is still the player's.
        for kind in ["thing", "room", "content"] {
            assert!(scopes.contains(&realm.fs_scope("write", kind)), "{kind}");
        }
    }
}

// ---- a host that will not open ----------------------------------------------------------

/// The plain sentence a host's refusal to open says.
fn not_opened(host: Result<Host>) -> String {
    let refused = host.map(|_| "the host opened");
    assert!(
        matches!(
            refused,
            Err(resmud::ikigai_core::Error::InvalidArgument { .. })
        ),
        "{refused:?}"
    );
    said(&refused)
}

#[test]
fn two_realms_that_hold_one_key_do_not_open() {
    let said = not_opened(Host::prepared(&["forge", "grove"], |base| {
        std::fs::create_dir_all(base.join("realm/grove/thing")).unwrap();
        std::fs::copy(
            base.join("realm/forge/thing/blaster.ttl"),
            base.join("realm/grove/thing/blaster.ttl"),
        )
        .unwrap();
    }));
    assert_eq!(
        said,
        "The forge and the grove both hold the blaster, so they cannot be hosted together."
    );
}

#[test]
fn listed_thing_without_its_file_does_not_open() {
    let said = not_opened(Host::prepared(&["forge", "grove"], |base| {
        let list = base.join("realm/forge/world.txt");
        let mut world = std::fs::read_to_string(&list).unwrap();
        world.push_str("urn:resmud:thing:id:anvil\n");
        std::fs::write(list, world).unwrap();
    }));
    assert_eq!(
        said,
        "The forge's world list names the anvil, but the forge holds no anvil."
    );
}

#[test]
fn listed_under_another_realm_does_not_open() {
    let said = not_opened(Host::prepared(&["forge", "grove"], |base| {
        let list = base.join("realm/grove/world.txt");
        let mut world = std::fs::read_to_string(&list).unwrap();
        world.push_str("urn:resmud:thing:id:blaster\n");
        std::fs::write(list, world).unwrap();
    }));
    assert_eq!(
        said,
        "The grove's world list names the blaster, which the forge holds."
    );
}

#[test]
fn contents_kept_by_a_realm_that_does_not_hold_the_room_do_not_open() {
    // IN-05 of the phase 4 review: a stray contents atom for the glade (the grove's room) in
    // the first realm is what the union would read, and write, for the glade, since the first
    // realm comes first in host order.
    let said = not_opened(Host::prepared(&["first", "grove"], |base| {
        std::fs::write(
            base.join("realm/first/content/glade.ttl"),
            "@prefix rms:  <https://iriref.org/resmud/space#> .\n",
        )
        .unwrap();
    }));
    assert_eq!(
        said,
        "The first keeps what the glade contains, but the first holds no glade."
    );
}

#[test]
fn a_thing_no_world_list_names_does_not_open() {
    // D-15: a thing in a realm's directory that no list names would have no home realm, so
    // no realm could ever judge it, and carried across a border it would refuse every
    // crossing. The host refuses to open instead, and names it.
    let said = not_opened(Host::prepared(&["forge", "grove"], |base| {
        std::fs::create_dir_all(base.join("realm/grove/thing")).unwrap();
        std::fs::write(
            base.join("realm/grove/thing/pebble.ttl"),
            "<urn:resmud:thing:id:pebble> <http://www.w3.org/2000/01/rdf-schema#label> \"pebble\" .\n",
        )
        .unwrap();
    }));
    assert_eq!(
        said,
        "The grove holds the pebble, but no world list names it, so it would have no home realm."
    );
    // Listed in its own realm's list, the same pebble opens.
    Host::prepared(&["forge", "grove"], |base| {
        std::fs::create_dir_all(base.join("realm/grove/thing")).unwrap();
        std::fs::write(
            base.join("realm/grove/thing/pebble.ttl"),
            "<urn:resmud:thing:id:pebble> <http://www.w3.org/2000/01/rdf-schema#label> \"pebble\" .\n",
        )
        .unwrap();
        let list = base.join("realm/grove/world.txt");
        let mut world = std::fs::read_to_string(&list).unwrap();
        world.push_str("urn:resmud:thing:id:pebble\n");
        std::fs::write(list, world).unwrap();
    })
    .unwrap_or_else(|e| panic!("the host did not open: {e:?}"));
}

#[test]
fn listed_a_realm_with_no_world_list_does_not_open() {
    let said = not_opened(Host::prepared(&["forge", "grove"], |base| {
        std::fs::remove_file(base.join("realm/grove/world.txt")).unwrap();
    }));
    assert_eq!(
        said,
        "The grove has no world list it can read, so it cannot be hosted with another realm."
    );
}

#[test]
fn a_host_needs_one_base_and_each_realm_once() {
    let said_of = |realms: &[resmud::Realm]| {
        let refused = resmud::kernel_of(realms, vec![]).map(|_| "the host opened");
        said(&refused)
    };
    assert_eq!(said_of(&[]), "A world needs at least one realm to host.");
    let one = tempfile::tempdir().unwrap();
    let other = tempfile::tempdir().unwrap();
    let forge = resmud::Realm::new("forge", one.path()).unwrap();
    let grove = resmud::Realm::new("grove", other.path()).unwrap();
    assert_eq!(
        said_of(&[forge.clone(), grove]),
        "The grove is not in the same world as the forge, so they cannot be hosted together."
    );
    assert_eq!(
        said_of(&[forge.clone(), forge]),
        "The forge is named twice, and a world hosts each realm once."
    );
}

// ---- nothing new is made in a host of several realms ------------------------------------

/// The one sentence a verb a player wrote, `polish`, is refused with in a host of several
/// realms, as a door shows it.
const POLISH_DOES_NOT_RUN: &str =
    "Verbs a player wrote do not run in a world of more than one realm yet, so the verb polish does not run.";

#[test]
fn nothing_new_is_made_in_a_host_of_several_realms() {
    // Publishing a verb is writing its source, its signature and its author: each is refused
    // before anything is written, as running one is.
    let host = Host::new(&["forge", "grove", "first"]);
    for part in ["source", "signature", "author"] {
        let refused = host.play(&format!("sink urn:resmud:verb:id:polish:{part} (graph)"));
        assert!(
            matches!(refused, Err(resmud::ikigai_core::Error::Conflict(_))),
            "{part}: {refused:?}"
        );
        assert_eq!(said(&refused), POLISH_DOES_NOT_RUN, "{part}");
    }
    for realm in ["forge", "grove", "first"] {
        assert!(
            !host.path(&format!("realm/{realm}/verb")).exists(),
            "{realm}"
        );
    }
}

// ---- verbs a player wrote, in a host of several realms ----------------------------------

#[test]
fn a_verb_does_not_run_in_a_host_of_several_realms() {
    // The same verb, published and signed in a world of the first realm alone, runs there.
    let w = World::new();
    w.publish("polish", POLISH);
    assert_eq!(
        w.play("sink urn:resmud:verb:id:polish lamp").unwrap(),
        "You polish the lamp."
    );
    // Its files, and its author's key, in the first realm of a host of three.
    let verbs = w.path("verb");
    let key = w.file("author/alice.pub.pem");
    let host = Host::prepared(&["forge", "grove", "first"], |base| {
        let first = base.join("realm/first");
        std::fs::create_dir_all(first.join("verb")).unwrap();
        for entry in std::fs::read_dir(&verbs).unwrap() {
            let entry = entry.unwrap();
            std::fs::copy(entry.path(), first.join("verb").join(entry.file_name())).unwrap();
        }
        std::fs::write(first.join("author/alice.pub.pem"), &key).unwrap();
    })
    .unwrap();
    let lamp = host.file("realm/first/thing/lamp.ttl");
    let files = |host: &Host| {
        let mut files: Vec<(String, String)> = std::fs::read_dir(host.path("realm/first/verb"))
            .unwrap()
            .map(|entry| {
                let entry = entry.unwrap();
                (
                    entry.file_name().to_string_lossy().into_owned(),
                    std::fs::read_to_string(entry.path()).unwrap(),
                )
            })
            .collect();
        files.sort();
        files
    };
    let published = files(&host);
    assert_eq!(published.len(), 3, "{published:?}");

    // Through a door, the verb is refused before anything is read: not "there is no verb
    // called polish" (its source is there), and not a word about its signature.
    let door = resmud::door::Door::with(
        std::sync::Arc::clone(&host.kernel),
        host.alice(),
        resmud::corridor("alice"),
    );
    let sentence = POLISH_DOES_NOT_RUN;
    match door.eval("sink urn:resmud:verb:id:polish lamp") {
        resmud::door::Turn::Refused { said, error } => {
            assert_eq!(said, sentence);
            assert!(
                matches!(error, Some(resmud::ikigai_core::Error::Conflict(_))),
                "{error:?}"
            );
        }
        other => panic!("expected a refusal, got {other:?}"),
    }
    // The same sentence for a run with no thing, and for a verb nobody published.
    for (line, sentence) in [
        ("sink urn:resmud:verb:id:polish", POLISH_DOES_NOT_RUN),
        (
            "sink urn:resmud:verb:id:dance lamp",
            "Verbs a player wrote do not run in a world of more than one realm yet, so the verb dance does not run.",
        ),
    ] {
        let refused = host.play(line);
        assert!(
            matches!(refused, Err(resmud::ikigai_core::Error::Conflict(_))),
            "{line}: {refused:?}"
        );
        assert_eq!(said(&refused), sentence, "{line}");
    }
    // Nothing about a verb a player wrote is served: its source is not read either.
    for part in ["source", "signature", "author", "plan"] {
        let refused = host.play(&format!("source urn:resmud:verb:id:polish:{part}"));
        assert_eq!(said(&refused), sentence, "{part}");
    }
    // Nothing was written.
    assert_eq!(host.file("realm/first/thing/lamp.ttl"), lamp);
    assert_eq!(files(&host), published);
    // A name that is not a verb's is told so, as the runner tells it.
    let refused = host.play("sink urn:resmud:verb:id:Polish lamp");
    assert!(
        matches!(
            refused,
            Err(resmud::ikigai_core::Error::InvalidArgument { .. })
        ),
        "{refused:?}"
    );
}

// ---- the first realm admits no weapons --------------------------------------------------

/// `forge`: make a sword typed as each class in `classes` (tests/customs.rs's `sword`).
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
fn first_refuses_a_thing_that_only_says_it_does_damage() {
    // The club never says it is a weapon. It says it does damage, and core says damage is
    // said only of a weapon (rdfs2), so the first realm's customs refuse it by its closure.
    let w = World::new();
    std::fs::write(
        w.path("thing/club.ttl"),
        "@prefix rm: <https://iriref.org/resmud/core#> .\n\
         @prefix rdfs: <http://www.w3.org/2000/01/rdf-schema#> .\n\n\
         <urn:resmud:thing:id:club> a rm:Item ; rdfs:label \"club\" ; \
         rm:description \"A knotted club.\" ; rm:damage 2 .\n",
    )
    .unwrap();
    assert_eq!(
        refusals(&customs_by(|line| w.play(line), "first", "club")),
        ["the club is a weapon, and the first realm admits none"]
    );
    // Every thing of the sample is admitted.
    for entry in std::fs::read_dir(
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("realm/first/thing"),
    )
    .unwrap()
    {
        let name = entry.unwrap().file_name().to_string_lossy().into_owned();
        let thing = name.strip_suffix(".ttl").unwrap();
        assert!(
            refusals(&customs_by(|line| w.play(line), "first", thing)).is_empty(),
            "{thing}"
        );
    }
}

#[test]
fn first_refuses_the_forges_blaster_and_the_forge_admits_it() {
    let host = Host::new(&["forge", "first"]);
    assert_eq!(
        refusals(&customs(&host, "first", "blaster")),
        ["the blaster is a weapon, and the first realm admits none"]
    );
    assert!(refusals(&customs(&host, "forge", "blaster")).is_empty());
    assert!(refusals(&customs(&host, "first", "lamp")).is_empty());
}

#[test]
fn the_sample_realms_shapes_use_only_what_the_check_reads_in_every_realm() {
    // The lamp breaks no realm's rules, so a line here could only be one the check cannot
    // read: there is none, in the forge's, the grove's or the first realm's shapes.
    let host = Host::new(&["forge", "grove", "first"]);
    for realm in ["forge", "grove", "first"] {
        assert!(
            refusals(&customs(&host, realm, "lamp")).is_empty(),
            "{realm}"
        );
    }
}

#[test]
fn a_verb_cannot_make_a_declared_weapon_in_the_first_realm() {
    // I7: the runner checks a verb's atom against the realm's shapes as written, and the
    // first realm's customs are among them, so a sword that says it is a weapon is refused.
    let w = World::new();
    w.publish("forge", &sword(&["Item", "Weapon"]));
    let world = w.file("world.txt");
    match w.door().eval("sink urn:resmud:verb:id:forge") {
        resmud::door::Turn::Refused { said, error } => {
            assert_eq!(
                said,
                "The realm's rules refuse the verb forge: the sword is a weapon, and the first realm admits none."
            );
            assert!(
                matches!(
                    error,
                    Some(resmud::ikigai_core::Error::InvalidArgument { .. })
                ),
                "{error:?}"
            );
        }
        other => panic!("expected a refusal, got {other:?}"),
    }
    assert!(!w.path("thing/sword.ttl").exists());
    assert_eq!(w.file("world.txt"), world);
}

#[test]
fn the_runner_does_not_reason_so_a_verb_still_makes_a_thing_that_only_says_damage() {
    // The gap Q3 leaves for Brian, pinned so it is seen: the runner reads a verb's atom as
    // written, with no entailment, so a club that only says it does damage passes it in the
    // first realm. Its customs, which read the club's closure, refuse the same club.
    let w = World::new();
    w.publish(
        "forge",
        r#"(graph
  (prefix (rm "https://iriref.org/resmud/core#") (rdfs "http://www.w3.org/2000/01/rdf-schema#"))
  ((iri "urn:resmud:thing:id:club") a rm:Item)
  ((iri "urn:resmud:thing:id:club") rdfs:label "club")
  ((iri "urn:resmud:thing:id:club") rm:description "A knotted club.")
  ((iri "urn:resmud:thing:id:club") rm:damage 2))"#,
    );
    assert_eq!(
        w.play("sink urn:resmud:verb:id:forge").unwrap(),
        "You forge."
    );
    assert!(w.path("thing/club.ttl").exists());
    assert_eq!(
        refusals(&customs_by(|line| w.play(line), "first", "club")),
        ["the club is a weapon, and the first realm admits none"]
    );
}

#[test]
fn a_test_of_its_own_shapes_leaves_the_first_realms_customs_out() {
    // Q2: `World::with_shapes` keeps the realm's floor and a test's own shapes, so the Phase 3
    // customs tests test their own shapes alone; `World::new` keeps the whole sample.
    let own = World::with_shapes("");
    let shapes = own.file("shape.ttl");
    assert!(
        shapes.contains("<urn:resmud:realm:id:first:shape:item>"),
        "{shapes}"
    );
    assert!(!shapes.contains("shape:peace"), "{shapes}");
    assert!(World::new()
        .file("shape.ttl")
        .contains("<urn:resmud:realm:id:first:shape:peace>"));
}

#[test]
fn customs_closed_when_what_they_read_is_missing() {
    /// The refusal, as a player reads it, of the forge's customs over the thing `thing`
    /// after `fill` changes the forge.
    fn refused(thing: &str, fill: impl FnOnce(&std::path::Path)) -> String {
        let host = forge_and_grove(fill);
        let refused = host.play(&format!(
            "source urn:resmud:realm:id:forge:customs:thing:id:{thing}"
        ));
        assert!(
            matches!(refused, Err(resmud::ikigai_core::Error::Conflict(_))),
            "{refused:?}"
        );
        said(&refused)
    }
    let gone = |rel: &'static str| {
        move |base: &std::path::Path| {
            std::fs::remove_file(base.join("realm/forge").join(rel)).unwrap()
        }
    };
    assert_eq!(
        refused("blaster", gone("realm.ttl")),
        "The forge cannot judge the blaster: the realm cannot be read."
    );
    assert_eq!(
        refused("blaster", gone("vocabulary.ttl")),
        "The forge cannot judge the blaster: the words it would be read by cannot be read."
    );
    assert_eq!(
        refused("blaster", gone("shape.ttl")),
        "The forge cannot judge the blaster: its rules cannot be read."
    );
    // A reasoning that is not a CONSTRUCT does not run.
    assert_eq!(
        refused("blaster", |base| {
            let atom = base.join("realm/forge/realm.ttl");
            let turtle = std::fs::read_to_string(&atom).unwrap().replace(
                "<urn:resmud:realm:id:forge:entailment>",
                "<urn:resmud:query:id:validate>",
            );
            std::fs::write(atom, turtle).unwrap();
        }),
        "The forge cannot judge the blaster: its way to reason did not run."
    );
    // An atom that says nothing about the thing.
    assert_eq!(
        refused("husk", |base| forge_thing_raw(base, "husk", "")),
        "The forge cannot judge the husk: nothing is said about what it is."
    );
}

#[test]
fn customs_closed_for_a_name_that_is_not_a_realm_or_a_thing() {
    let host = Host::new(&["forge", "grove"]);
    for (line, sentence) in [
        (
            "source urn:resmud:realm:id:first:customs:thing:id:blaster",
            "There is no realm called first here.",
        ),
        (
            "source urn:resmud:realm:id:forge:customs:thing:id:Blaster",
            "\"Blaster\" is not the name of a thing.",
        ),
        (
            "source urn:resmud:thing:id:Blaster:realm",
            "\"Blaster\" is not the name of a thing.",
        ),
    ] {
        assert_eq!(said(&host.play(line)), sentence, "{line}");
    }
    // Customs are reasoned, never written.
    let refused = host.play("sink urn:resmud:realm:id:forge:customs:thing:id:blaster admitted");
    assert!(
        matches!(refused, Err(resmud::ikigai_core::Error::Unsupported { .. })),
        "{refused:?}"
    );
}

/// A file `thing/{key}.ttl` in the forge holding `body` and nothing else, listed in the forge's
/// world list.
fn forge_thing_raw(base: &std::path::Path, key: &str, body: &str) {
    add(
        base,
        "forge",
        &format!("thing/{key}.ttl"),
        body,
        &format!("urn:resmud:thing:id:{key}"),
    );
}
