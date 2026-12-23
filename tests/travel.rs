//! Travel between realms: a portal joins two realms, both accept it, and `go` across it runs
//! the border (docs/design/travel.md). A traveler leaves with her own character and what she
//! carries, and the only atom a crossing writes is hers.

mod common;

use std::path::PathBuf;

use common::*;
use resmud::ikigai_core::Result;

/// What a player reads when `answer` refuses: one plain sentence.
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

/// Every file of `before` and `after` but alice's character atom is byte for byte the same.
fn only_alice_changed(
    before: &std::collections::BTreeMap<PathBuf, Vec<u8>>,
    after: &std::collections::BTreeMap<PathBuf, Vec<u8>>,
) {
    let alice = PathBuf::from("character/alice.ttl");
    let keys = |m: &std::collections::BTreeMap<PathBuf, Vec<u8>>| -> Vec<PathBuf> {
        m.keys().cloned().collect()
    };
    assert_eq!(keys(before), keys(after), "a file was added or removed");
    for (path, bytes) in before {
        if *path != alice {
            assert_eq!(Some(bytes), after.get(path), "{} changed", path.display());
        }
    }
}

#[test]
fn a_traveler_crosses_from_the_forge_to_the_grove_with_her_own_character_and_what_she_carries() {
    let h = Host::travel();
    let before = h.snapshot();
    assert_eq!(
        h.play("sink urn:resmud:verb:name:go north").unwrap(),
        "You go north, to the glade."
    );
    assert_eq!(
        h.play("source urn:resmud:character:id:alice:place")
            .unwrap(),
        "glade"
    );
    // Her own character: her label and description as they were, her place the glade.
    let atom = h.file("character/alice.ttl");
    assert!(atom.contains("\"Alice\""), "{atom}");
    assert!(
        atom.contains("\"A traveler with ink on her fingers.\""),
        "{atom}"
    );
    assert!(
        atom.contains("<urn:resmud:room:id:glade>") && !atom.contains("room:id:smithy"),
        "{atom}"
    );
    assert_eq!(
        h.play("source urn:resmud:look").unwrap(),
        "A quiet glade ringed by birches. The light is green and moves with the leaves.\n\
         Nothing here can be taken.\n\
         Exits: south, west.\n\
         You carry the blaster. A blaster of blued steel, warm to the touch, humming faintly. \
         You carry the lamp. A brass lamp, dull with age."
    );
    let after = h.snapshot();
    only_alice_changed(&before, &after);
    assert_ne!(
        before[&PathBuf::from("character/alice.ttl")],
        after[&PathBuf::from("character/alice.ttl")],
        "her atom was not written"
    );
    // And back the way she came.
    assert_eq!(
        h.play("sink urn:resmud:verb:name:go south").unwrap(),
        "You go south, to the smithy."
    );
    assert_eq!(
        h.play("source urn:resmud:character:id:alice:place")
            .unwrap(),
        "smithy"
    );
    only_alice_changed(&before, &h.snapshot());
    // A refusal is plain, here as anywhere (said() asserts it).
    assert_eq!(
        said(&h.play("sink urn:resmud:verb:name:go east")),
        "There is no exit east from the smithy: look to see the exits."
    );
}

/// What alice carries, as her inventory says it.
fn inventory(h: &Host) -> String {
    h.play("source urn:resmud:character:id:alice:inventory")
        .unwrap()
}

/// Both things, as an inventory says them where both are admitted.
const BOTH: &str = "You carry the blaster. A blaster of blued steel, warm to the touch, humming \
                    faintly. You carry the lamp. A brass lamp, dull with age.";

/// The walk (travel.md, Done means 1-4; D-01): from the forge's smithy north into the grove's
/// glade, and west into the first realm's garden, whose customs refuse the blaster. The
/// crossing is not refused: the blaster stays behind in the grove, and in the garden it is
/// simply not there, in her inventory, her look, a look at its name and a drop of it. Walking
/// back, it is there again. What she carries is a resolution, asked again in the realm she is
/// in: nothing but her own character atom is ever written, and her carries atom never changes.
#[test]
fn a_traveler_walks_from_the_forge_to_the_garden_and_back_keeping_what_she_carries() {
    let h = Host::travel();
    let before = h.snapshot();
    assert_eq!(inventory(&h), BOTH);
    assert_eq!(
        h.play("sink urn:resmud:verb:name:go north").unwrap(),
        "You go north, to the glade."
    );
    assert_eq!(inventory(&h), BOTH);
    assert_eq!(
        h.play("sink urn:resmud:verb:name:go west").unwrap(),
        "You go west, to the garden. The blaster stays behind in the grove."
    );
    assert_eq!(
        h.play("source urn:resmud:character:id:alice:place")
            .unwrap(),
        "garden"
    );
    only_alice_changed(&before, &h.snapshot());
    // In the garden the blaster is not there: not in her inventory, her look, a look at its
    // name or a drop of it.
    assert_eq!(
        inventory(&h),
        "You carry the lamp. A brass lamp, dull with age."
    );
    let look = h.play("source urn:resmud:look").unwrap();
    assert!(
        look.ends_with("\nYou carry the lamp. A brass lamp, dull with age."),
        "{look}"
    );
    assert!(!look.contains("blaster"), "{look}");
    let looked = h.play("source urn:resmud:look:name:blaster");
    assert!(
        matches!(looked, Err(resmud::ikigai_core::Error::NotFound(_))),
        "{looked:?}"
    );
    assert_eq!(said(&looked), "You see no blaster here.");
    // The lamp, admitted here, is still seen by name.
    assert_eq!(
        h.play("source urn:resmud:look:name:lamp").unwrap(),
        "A brass lamp, dull with age."
    );
    let held = h.snapshot();
    let dropped = h.play("sink urn:resmud:verb:name:drop blaster");
    assert!(
        matches!(dropped, Err(resmud::ikigai_core::Error::Conflict(_))),
        "{dropped:?}"
    );
    assert_eq!(
        said(&dropped),
        "You do not carry the blaster: look to see what you carry."
    );
    assert_eq!(held, h.snapshot(), "the refused drop wrote something");
    // Nor is it in her hands for a take (WR-02 of the phase 4 review): refused exactly as a
    // thing that is not here, never "You already carry the blaster."
    let taken = h.play("sink urn:resmud:verb:name:take blaster");
    assert!(
        matches!(taken, Err(resmud::ikigai_core::Error::Conflict(_))),
        "{taken:?}"
    );
    assert_eq!(
        said(&taken),
        "The blaster is not here: look to see what is in the garden."
    );
    assert_eq!(held, h.snapshot(), "the refused take wrote something");
    // Walking back, it is there again.
    assert_eq!(
        h.play("sink urn:resmud:verb:name:go east").unwrap(),
        "You go east, to the glade."
    );
    assert_eq!(inventory(&h), BOTH);
    let after = h.snapshot();
    only_alice_changed(&before, &after);
    assert_eq!(
        String::from_utf8_lossy(&after[&PathBuf::from("carries/alice.ttl")]),
        alice_carrying(&["lamp", "blaster"]),
        "her carries atom changed"
    );
}

/// The rod of CR-01 (phase 4 review): a forge thing that says it is a ranged weapon only by a
/// word the forge makes a subproperty of rdf:type ([`FORGE_KIND`]), in the forge's directory and
/// world list.
const ROD: &str = "@prefix rm:   <https://iriref.org/resmud/core#> .\n\
                              @prefix rdfs: <http://www.w3.org/2000/01/rdf-schema#> .\n\
                              @prefix forge: <urn:resmud:realm:id:forge:term:name:> .\n\
                              <urn:resmud:thing:id:rod> a rm:Item ;\n    \
                              rdfs:label \"rod\" ;\n    \
                              rm:description \"A rod of dark iron.\" ;\n    \
                              forge:kind rm:RangedWeapon .\n";

/// The forge's word for "is a", in its own vocabulary: only a vocabulary explains a word, so a
/// rod that explained it in its own atom could not be judged at all.
const FORGE_KIND: &str = "\n<urn:resmud:realm:id:forge:term:name:kind>\n    \
     <http://www.w3.org/2000/01/rdf-schema#subPropertyOf>\n    \
     <http://www.w3.org/1999/02/22-rdf-syntax-ns#type> .\n";

/// Put the rod in the forge: its file and its line in the forge's world list.
fn forge_rod(base: &std::path::Path) {
    std::fs::write(base.join("realm/forge/thing/rod.ttl"), ROD).unwrap();
    let words = base.join("realm/forge/vocabulary.ttl");
    let mut vocabulary = std::fs::read_to_string(&words).unwrap();
    vocabulary.push_str(FORGE_KIND);
    std::fs::write(words, vocabulary).unwrap();
    let list = base.join("realm/forge/world.txt");
    let mut world = std::fs::read_to_string(&list).unwrap();
    world.push_str("urn:resmud:thing:id:rod\n");
    std::fs::write(list, world).unwrap();
}

/// CR-01 (phase 4 review), at the border: the rod is a weapon by its closure, though it says so
/// only through its realm's word for rdf:type, so it stays behind at the garden like the blaster,
/// and in the garden it is not there.
#[test]
fn a_weapon_typed_through_a_subproperty_of_rdf_type_stays_behind_at_the_garden() {
    let h = Host::traveling("glade", &["lamp", "rod"], forge_rod);
    let before = h.snapshot();
    assert_eq!(
        h.play("sink urn:resmud:verb:name:go west").unwrap(),
        "You go west, to the garden. The rod stays behind in the grove."
    );
    only_alice_changed(&before, &h.snapshot());
    assert_eq!(
        inventory(&h),
        "You carry the lamp. A brass lamp, dull with age."
    );
}

/// A sword the first realm's customs refuse: an item that says it is a weapon, with a label
/// and a description, so only customs keep it out of a room's text.
const SWORD: &str = "@prefix rm:   <https://iriref.org/resmud/core#> .\n\
                     @prefix rdfs: <http://www.w3.org/2000/01/rdf-schema#> .\n\
                     <urn:resmud:thing:id:sword> a rm:Item , rm:Weapon ;\n    \
                     rdfs:label \"sword\" ;\n    \
                     rm:description \"A short sword, notched along one edge.\" .\n";

/// A thing a realm refuses that lies in one of its rooms (put there by hand, as no move of the
/// game's could) is not in that room's text, is not seen by its name, and cannot be taken
/// there: it is refused exactly as a thing that is not here, and nothing is written.
#[test]
fn a_thing_the_realm_refuses_is_not_in_its_rooms_and_cannot_be_taken() {
    let h = Host::traveling("garden", &[], |base| {
        std::fs::write(base.join("realm/first/thing/sword.ttl"), SWORD).unwrap();
        let list = base.join("realm/first/world.txt");
        let mut world = std::fs::read_to_string(&list).unwrap();
        world.push_str("urn:resmud:thing:id:sword\n");
        std::fs::write(list, world).unwrap();
        std::fs::write(
            base.join("realm/first/content/garden.ttl"),
            "@prefix rms:  <https://iriref.org/resmud/space#> .\n\
             <urn:resmud:room:id:garden> rms:contains <urn:resmud:thing:id:lamp> , \
             <urn:resmud:thing:id:sword> , <urn:resmud:thing:id:blaster> .\n",
        )
        .unwrap();
    });
    // The realm's customs do refuse both, so what follows is customs at work, not a thing
    // the room's text would not show anyway.
    for thing in ["sword", "blaster"] {
        let customs = h
            .play(&format!(
                "source urn:resmud:realm:id:first:customs:thing:id:{thing}"
            ))
            .unwrap();
        assert!(customs.contains("refusal"), "{thing}: {customs}");
    }
    assert_eq!(
        h.play("source urn:resmud:room:id:garden:content:line")
            .unwrap(),
        "You see the lamp. A brass lamp, dull with age."
    );
    let look = h.play("source urn:resmud:look").unwrap();
    assert!(
        !look.contains("sword") && !look.contains("blaster"),
        "{look}"
    );
    let before = h.snapshot();
    for thing in ["sword", "blaster"] {
        let looked = h.play(&format!("source urn:resmud:look:name:{thing}"));
        assert_eq!(said(&looked), format!("You see no {thing} here."));
        let taken = h.play(&format!("sink urn:resmud:verb:name:take {thing}"));
        assert!(
            matches!(taken, Err(resmud::ikigai_core::Error::Conflict(_))),
            "{taken:?}"
        );
        assert_eq!(
            said(&taken),
            format!("The {thing} is not here: look to see what is in the garden.")
        );
        assert_eq!(before, h.snapshot(), "the refused take wrote something");
    }
    // The lamp, which the realm admits, is taken as ever.
    assert_eq!(
        h.play("sink urn:resmud:verb:name:take lamp").unwrap(),
        "You take the lamp."
    );
}

/// WR-03 of the phase 4 review: a raw line at the door sees no further than `look`. A thing
/// the realm she is in refuses, whether she carries it (the blaster, left behind in the
/// garden) or it lies in her room (the sword), is not there: every raw reading of its name is
/// refused with the sentence and the typed error `look` gets, while the lamp, which the realm
/// admits, still answers.
#[test]
fn a_raw_read_at_the_door_of_a_thing_the_realm_refuses_answers_as_look_does() {
    use resmud::door::Turn;
    let h = Host::traveling("garden", &["lamp", "blaster"], |base| {
        std::fs::write(base.join("realm/first/thing/sword.ttl"), SWORD).unwrap();
        let list = base.join("realm/first/world.txt");
        let mut world = std::fs::read_to_string(&list).unwrap();
        world.push_str("urn:resmud:thing:id:sword\n");
        std::fs::write(list, world).unwrap();
        std::fs::write(
            base.join("realm/first/content/garden.ttl"),
            "@prefix rms:  <https://iriref.org/resmud/space#> .\n\
             <urn:resmud:room:id:garden> rms:contains <urn:resmud:thing:id:sword> .\n",
        )
        .unwrap();
    });
    let door = resmud::door::Door::with(
        std::sync::Arc::clone(&h.kernel),
        h.alice(),
        resmud::corridor("alice"),
    );
    let refused = |line: &str| match door.eval(line) {
        Turn::Refused { said, error } => (said, format!("{error:?}")),
        other => panic!("{line}: expected a refusal, got {other:?}"),
    };
    let before = h.snapshot();
    for thing in ["blaster", "sword"] {
        let look = refused(&format!("look {thing}"));
        assert_eq!(look.0, format!("You see no {thing} here."));
        for line in [
            format!("source urn:resmud:thing:id:{thing}:description"),
            format!("source urn:resmud:thing:id:{thing}:realm"),
            format!("source urn:resmud:thing:id:{thing}"),
            format!("exists urn:resmud:thing:id:{thing}"),
        ] {
            assert_eq!(refused(&line), look, "{line}");
        }
    }
    assert_eq!(before, h.snapshot(), "something was written");
    match door.eval("source urn:resmud:thing:id:lamp:description") {
        Turn::Said(text) => assert_eq!(text, "A brass lamp, dull with age."),
        other => panic!("the lamp: {other:?}"),
    }
}

/// When the destination's customs cannot judge what she carries (here, the first realm's
/// shapes are not something the check can read at all), the crossing is refused before any
/// write: an error is never an admission, and never a thing left behind either. Trying again
/// cannot help, so the sentence never says to (D-15): it names the thing it could not judge.
#[test]
fn a_crossing_whose_customs_cannot_be_judged_is_refused() {
    let h = Host::traveling("glade", &["lamp", "blaster"], |base| {
        std::fs::write(
            base.join("realm/first/shape.ttl"),
            "this is not Turtle, so no check can read these shapes <\n",
        )
        .unwrap();
    });
    west_is_refused(
        &h,
        "You cannot go west: the first realm cannot judge the blaster you carry, so you did not go.",
    );
    assert_eq!(inventory(&h), BOTH);
    // Already in such a realm, nothing it cannot judge is shown or moved: a look at its name
    // and a drop treat it as not there, and the inventory and the look, which list what the
    // realm says of each thing, are refused whole rather than shown without its word.
    let h = Host::traveling("garden", &["lamp"], |base| {
        std::fs::write(
            base.join("realm/first/shape.ttl"),
            "this is not Turtle, so no check can read these shapes <\n",
        )
        .unwrap();
    });
    let before = h.snapshot();
    for line in [
        "source urn:resmud:look",
        "source urn:resmud:character:id:alice:inventory",
    ] {
        assert_eq!(
            said(&h.play(line)),
            "Something went wrong in the realm: try again, and if it keeps happening, tell the realm's operator."
        );
    }
    assert_eq!(
        said(&h.play("source urn:resmud:look:name:lamp")),
        "You see no lamp here."
    );
    assert_eq!(
        said(&h.play("sink urn:resmud:verb:name:drop lamp")),
        "You do not carry the lamp: look to see what you carry."
    );
    assert_eq!(before, h.snapshot(), "something was written");
}

/// A thing whose own description stops its realm from judging it is not there, and hides nothing
/// else: the look and the inventory leave it out and say the rest, and a take, a drop and a look
/// at its name refuse it. The relic says a word nothing explains, and the stick is typed through
/// schema the reasoning cannot follow. (The realm's own rules being
/// unreadable is another matter: `a_crossing_whose_customs_cannot_be_judged_is_refused`.)
#[test]
fn a_thing_the_realm_cannot_judge_is_left_out_and_the_rest_is_shown() {
    const HEAD: &str = "@prefix rm: <https://iriref.org/resmud/core#> .\n\
                        @prefix rdfs: <http://www.w3.org/2000/01/rdf-schema#> .\n";
    let relic = "<urn:resmud:thing:id:relic> a rm:Item ; <urn:example:shine> 9 ;\n    \
                 rdfs:label \"relic\" ; rm:description \"A relic.\" .\n";
    let stick = "<urn:resmud:thing:id:stick> a rm:Item , <urn:example:Stick> ;\n    \
                 rdfs:label \"stick\" ; rm:description \"A stick.\" .\n\
                 <urn:example:kind> rdfs:subPropertyOf rdfs:subClassOf .\n\
                 <urn:example:Stick> <urn:example:kind> rm:Weapon .\n";
    for (thing, atom) in [("relic", relic), ("stick", stick)] {
        let fill = |base: &std::path::Path| {
            let dir = base.join("realm/grove/thing");
            std::fs::create_dir_all(&dir).unwrap();
            std::fs::write(dir.join(format!("{thing}.ttl")), format!("{HEAD}{atom}")).unwrap();
            let list = base.join("realm/grove/world.txt");
            let mut world = std::fs::read_to_string(&list).unwrap();
            world.push_str(&format!("urn:resmud:thing:id:{thing}\n"));
            std::fs::write(list, world).unwrap();
        };
        // Carried beside the lamp.
        let h = Host::traveling("glade", &["lamp", thing], fill);
        assert_eq!(
            inventory(&h),
            "You carry the lamp. A brass lamp, dull with age.",
            "{thing}"
        );
        let look = h.play("source urn:resmud:look").unwrap();
        assert!(look.contains("You carry the lamp."), "{thing}: {look}");
        assert!(!look.contains(thing), "{thing}: {look}");
        assert_eq!(
            said(&h.play(&format!("source urn:resmud:look:name:{thing}"))),
            format!("You see no {thing} here.")
        );
        assert_eq!(
            said(&h.play(&format!("sink urn:resmud:verb:name:drop {thing}"))),
            format!("You do not carry the {thing}: look to see what you carry.")
        );

        // Lying in her room, beside the lamp she drops there.
        let h = Host::traveling("glade", &["lamp"], |base| {
            fill(base);
            let dir = base.join("realm/grove/content");
            std::fs::create_dir_all(&dir).unwrap();
            std::fs::write(
                dir.join("glade.ttl"),
                format!(
                    "<urn:resmud:room:id:glade> <https://iriref.org/resmud/space#contains> \
                     <urn:resmud:thing:id:{thing}> .\n"
                ),
            )
            .unwrap();
        });
        let look = h.play("source urn:resmud:look").unwrap();
        assert!(
            look.contains("Nothing here can be taken."),
            "{thing}: {look}"
        );
        h.play("sink urn:resmud:verb:name:drop lamp").unwrap();
        let look = h.play("source urn:resmud:look").unwrap();
        assert!(look.contains("You see the lamp."), "{thing}: {look}");
        assert!(!look.contains(thing), "{thing}: {look}");
        let taken = h.play(&format!("sink urn:resmud:verb:name:take {thing}"));
        assert!(said(&taken).contains("is not here"), "{thing}: {taken:?}");
    }
}

/// D-15: a carried thing no realm can ever judge refuses the crossing in plain words that name
/// it, and never says "try again", which could not help: one with no atom at all (the ghost),
/// and one described in words the first realm's reasoning cannot follow (the stick of CR-01).
#[test]
fn a_carried_thing_no_realm_can_judge_is_named_and_never_tried_again() {
    for (thing, fill) in [
        ("ghost", None),
        (
            "stick",
            Some(
                "@prefix rm:   <https://iriref.org/resmud/core#> .\n\
                 @prefix rdfs: <http://www.w3.org/2000/01/rdf-schema#> .\n\
                 <urn:resmud:thing:id:stick> a rm:Item , <urn:example:Stick> ;\n    \
                 rdfs:label \"stick\" ;\n    \
                 rm:description \"A stick.\" .\n\
                 <urn:example:kind> rdfs:subPropertyOf rdfs:subClassOf .\n\
                 <urn:example:Stick> <urn:example:kind> rm:Weapon .\n",
            ),
        ),
    ] {
        let h = Host::traveling("glade", &["lamp", thing], |base| {
            if let Some(atom) = fill {
                std::fs::write(base.join(format!("realm/forge/thing/{thing}.ttl")), atom).unwrap();
                let list = base.join("realm/forge/world.txt");
                let mut world = std::fs::read_to_string(&list).unwrap();
                world.push_str(&format!("urn:resmud:thing:id:{thing}\n"));
                std::fs::write(list, world).unwrap();
            }
        });
        west_is_refused(
            &h,
            &format!(
                "You cannot go west: the first realm cannot judge the {thing} you carry, so you \
                 did not go."
            ),
        );
    }
}

/// Rewrite the copy of `rel` (relative to the base) by replacing `from` with `to`, which must
/// be there.
fn edit(base: &std::path::Path, rel: &str, from: &str, to: &str) {
    let path = base.join(rel);
    let text = std::fs::read_to_string(&path).unwrap();
    assert!(text.contains(from), "{rel} has no {from:?}");
    std::fs::write(path, text.replacen(from, to, 1)).unwrap();
}

/// A realm atom's copy with its acceptance of the grove-to-garden portal taken out.
fn unaccept(base: &std::path::Path, realm: &str) {
    edit(
        base,
        &format!("realm/{realm}/realm.ttl"),
        "<urn:resmud:portal:id:grove-garden>",
        "<urn:resmud:portal:id:nowhere>",
    );
}

/// `go west` from the glade is refused with `want`, as Conflict, and nothing is written.
fn west_is_refused(h: &Host, want: &str) {
    let before = h.snapshot();
    let refused = h.play("sink urn:resmud:verb:name:go west");
    assert!(
        matches!(refused, Err(resmud::ikigai_core::Error::Conflict(_))),
        "{refused:?}"
    );
    assert_eq!(said(&refused), want);
    assert_eq!(before, h.snapshot(), "something was written");
    assert_eq!(
        h.play("source urn:resmud:character:id:alice:place")
            .unwrap(),
        "glade"
    );
}

#[test]
fn a_way_the_first_realm_has_not_accepted_is_not_open() {
    let h = Host::traveling("glade", &["lamp"], |base| unaccept(base, "first"));
    west_is_refused(
        &h,
        "You cannot go west: the way to the garden is not open from both sides.",
    );
}

#[test]
fn a_way_the_grove_has_not_accepted_is_not_open() {
    let h = Host::traveling("glade", &["lamp"], |base| unaccept(base, "grove"));
    west_is_refused(
        &h,
        "You cannot go west: the way to the garden is not open from both sides.",
    );
}

#[test]
fn an_exit_into_another_realm_that_no_portal_joins_is_not_open() {
    // The portal both realms accept joins two other exits, so no portal joins the glade's
    // way west.
    let h = Host::traveling("glade", &["lamp"], |base| {
        edit(
            base,
            "portal/grove-garden.ttl",
            "<urn:resmud:room:id:glade:exit:bearing:west>",
            "<urn:resmud:room:id:glade:exit:bearing:up>",
        );
    });
    west_is_refused(
        &h,
        "You cannot go west: the way to the garden is not open from both sides.",
    );
    // A portal that joins the glade's way west, but whose other side is not the garden's:
    // it joins the kitchen's way east, which leads into the garden, not out of it.
    let h = Host::traveling("glade", &["lamp"], |base| {
        edit(
            base,
            "portal/grove-garden.ttl",
            "<urn:resmud:room:id:garden:exit:bearing:east>",
            "<urn:resmud:room:id:kitchen:exit:bearing:east>",
        );
    });
    west_is_refused(
        &h,
        "You cannot go west: the way to the garden is not open from both sides.",
    );
}

#[test]
fn two_accepted_ways_between_one_pair_of_realms_open_neither() {
    let h = Host::traveling("glade", &["lamp"], |base| {
        let portal = std::fs::read_to_string(base.join("portal/grove-garden.ttl")).unwrap();
        std::fs::write(
            base.join("portal/grove-garden-2.ttl"),
            portal.replace(
                "<urn:resmud:portal:id:grove-garden>",
                "<urn:resmud:portal:id:grove-garden-2>",
            ),
        )
        .unwrap();
        for realm in ["first", "grove"] {
            edit(
                base,
                &format!("realm/{realm}/realm.ttl"),
                "<urn:resmud:portal:id:grove-garden> ;",
                "<urn:resmud:portal:id:grove-garden> , <urn:resmud:portal:id:grove-garden-2> ;",
            );
        }
    });
    west_is_refused(
        &h,
        "You cannot go west: more than one way joins the grove and the first realm, so neither is open.",
    );
    // D-04 is about one pair of realms, not one exit: a second accepted way between the grove
    // and the first realm, through two other exits, shuts this one too.
    let h = Host::traveling("glade", &["lamp"], |base| {
        std::fs::write(
            base.join("portal/glade-kitchen.ttl"),
            "@prefix rml: <urn:resmud:term:name:> .\n\
             <urn:resmud:portal:id:glade-kitchen> a rml:Portal ;\n    \
             rml:joins <urn:resmud:room:id:glade:exit:bearing:up> ,\n              \
             <urn:resmud:room:id:kitchen:exit:bearing:down> .\n",
        )
        .unwrap();
        for realm in ["first", "grove"] {
            edit(
                base,
                &format!("realm/{realm}/realm.ttl"),
                "<urn:resmud:portal:id:grove-garden> ;",
                "<urn:resmud:portal:id:grove-garden> , <urn:resmud:portal:id:glade-kitchen> ;",
            );
        }
    });
    west_is_refused(
        &h,
        "You cannot go west: more than one way joins the grove and the first realm, so neither is open.",
    );
}

/// WR-04 of the phase 4 review: D-04 counts only the accepted ways that join THIS pair of
/// realms. A portal both realms accept that joins another pair (the forge also accepting the
/// grove-to-garden portal), or that nothing serves (both accepting a portal with no file), is
/// no second way between the forge and the grove, and the way north stays open.
#[test]
fn an_accepted_way_between_another_pair_of_realms_does_not_shut_this_one() {
    for (forge, grove) in [
        (
            "<urn:resmud:portal:id:forge-grove> , <urn:resmud:portal:id:grove-garden> ;",
            None,
        ),
        (
            "<urn:resmud:portal:id:forge-grove> , <urn:resmud:portal:id:nowhere> ;",
            Some(
                "<urn:resmud:portal:id:forge-grove> , <urn:resmud:portal:id:grove-garden> , \
                 <urn:resmud:portal:id:nowhere> ;",
            ),
        ),
    ] {
        let h = Host::traveling("smithy", &["lamp"], |base| {
            edit(
                base,
                "realm/forge/realm.ttl",
                "<urn:resmud:portal:id:forge-grove> ;",
                forge,
            );
            if let Some(grove) = grove {
                edit(
                    base,
                    "realm/grove/realm.ttl",
                    "<urn:resmud:portal:id:forge-grove> , <urn:resmud:portal:id:grove-garden> ;",
                    grove,
                );
            }
        });
        let before = h.snapshot();
        assert_eq!(
            h.play("sink urn:resmud:verb:name:go north").unwrap(),
            "You go north, to the glade.",
            "{forge}"
        );
        only_alice_changed(&before, &h.snapshot());
    }
}

#[test]
fn a_way_that_leads_nowhere_this_world_holds_is_refused() {
    // In a host of several realms: an exit to a room no hosted realm holds, and one to a room
    // whose file is there but which no world list names, so it has no home realm.
    let h = Host::traveling("glade", &["lamp"], |base| {
        edit(
            base,
            "realm/grove/room/glade.ttl",
            "rms:exit <urn:resmud:room:id:glade:exit:bearing:south>",
            "rms:exit <urn:resmud:room:id:glade:exit:bearing:south> , \
             <urn:resmud:room:id:glade:exit:bearing:east> , \
             <urn:resmud:room:id:glade:exit:bearing:up>",
        );
        let room = base.join("realm/grove/room/glade.ttl");
        let mut text = std::fs::read_to_string(&room).unwrap();
        text.push_str(
            "\n<urn:resmud:room:id:glade:exit:bearing:east> a rms:Exit ;\n    \
             rms:bearing rms:east ;\n    rms:leadsTo <urn:resmud:room:id:attic> .\n\
             \n<urn:resmud:room:id:glade:exit:bearing:up> a rms:Exit ;\n    \
             rms:bearing rms:up ;\n    rms:leadsTo <urn:resmud:room:id:canopy> .\n",
        );
        std::fs::write(room, text).unwrap();
        std::fs::write(
            base.join("realm/grove/room/canopy.ttl"),
            "@prefix rm: <https://iriref.org/resmud/core#> .\n\
             @prefix rms: <https://iriref.org/resmud/space#> .\n\
             @prefix rdfs: <http://www.w3.org/2000/01/rdf-schema#> .\n\
             <urn:resmud:room:id:canopy> a rms:Room ; rdfs:label \"canopy\" ;\n    \
             rm:description \"Leaves, and light through them.\" .\n",
        )
        .unwrap();
    });
    for bearing in ["east", "up"] {
        let before = h.snapshot();
        let refused = h.play(&format!("sink urn:resmud:verb:name:go {bearing}"));
        assert!(
            matches!(refused, Err(resmud::ikigai_core::Error::Conflict(_))),
            "{refused:?}"
        );
        assert_eq!(
            said(&refused),
            match bearing {
                "east" => "You cannot go east: that way leads nowhere this world holds.",
                _ => "You cannot go up: that way leads nowhere this world holds.",
            }
        );
        assert_eq!(before, h.snapshot(), "something was written");
    }
    // In a host of the first realm alone, the garden's way east leads into the grove, which
    // that host does not hold.
    let w = World::new();
    assert_eq!(
        w.play("sink urn:resmud:verb:name:go east").unwrap(),
        "You go east, to the garden."
    );
    let atom = w.file("character/alice.ttl");
    let refused = w.play("sink urn:resmud:verb:name:go east");
    assert!(
        matches!(refused, Err(resmud::ikigai_core::Error::Conflict(_))),
        "{refused:?}"
    );
    assert_eq!(
        said(&refused),
        "You cannot go east: that way leads nowhere this world holds."
    );
    assert_eq!(w.file("character/alice.ttl"), atom);
}

/// A session that may play only in the grove: its own realm-local grant to play, reading
/// what alice's capability reads, and alice's principal. It holds no `urn:cap:resmud:play`.
fn grove_only(h: &Host) -> resmud::ikigai_core::Capability {
    let mut scopes: Vec<String> = h
        .alice()
        .scopes()
        .unwrap()
        .iter()
        .filter(|scope| scope.starts_with("urn:cap:fs:read:"))
        .cloned()
        .collect();
    scopes.push("urn:cap:resmud:play:realm:id:grove".into());
    resmud::ikigai_core::Capability::scoped(scopes)
        .with_principal(&resmud::character_iri("alice"))
        .unwrap()
}

#[test]
fn a_traveler_without_the_grant_to_play_is_denied_at_the_border() {
    for unaccepted in [false, true] {
        // Where the portal is not accepted, the grant is still what is refused: it is judged
        // before any portal or customs is read.
        let h = Host::traveling("glade", &["lamp"], |base| {
            if unaccepted {
                unaccept(base, "first");
            }
        });
        let session = grove_only(&h);
        let before = h.snapshot();
        let refused = h.play_as(
            "sink urn:resmud:verb:name:go west",
            &session,
            resmud::corridor("alice"),
        );
        assert!(
            matches!(refused, Err(resmud::ikigai_core::Error::Denied(_))),
            "{refused:?}"
        );
        let sentence = said(&refused);
        assert_eq!(
            sentence,
            "You may not go west: crossing into the garden takes the grant to play, which this session does not hold."
        );
        // It names the grant, never the traveler.
        assert!(!sentence.to_lowercase().contains("alice"), "{sentence}");
        assert_eq!(before, h.snapshot(), "something was written");
        // A session with no grant to play at all is still refused by the declared floor.
        let reader = resmud::ikigai_core::Capability::scoped(
            session
                .scopes()
                .unwrap()
                .iter()
                .filter(|scope| scope.starts_with("urn:cap:fs:read:"))
                .cloned(),
        )
        .with_principal(&resmud::character_iri("alice"))
        .unwrap();
        let floor = h.play_as(
            "sink urn:resmud:verb:name:go west",
            &reader,
            resmud::corridor("alice"),
        );
        assert_eq!(
            said(&floor),
            "You may not do that here: ask what you can do here to see what you may."
        );
        assert_eq!(before, h.snapshot(), "something was written");
    }
}

/// A session holding every file grant alice's capability holds, alice's principal, and the one
/// play scope `play`, in place of `urn:cap:resmud:play`.
fn alice_with_play_scope(h: &Host, play: &str) -> resmud::ikigai_core::Capability {
    let mut scopes: Vec<String> = h
        .alice()
        .scopes()
        .unwrap()
        .iter()
        .filter(|scope| scope.starts_with("urn:cap:fs:"))
        .cloned()
        .collect();
    scopes.push(play.into());
    resmud::ikigai_core::Capability::scoped(scopes)
        .with_principal(&resmud::character_iri("alice"))
        .unwrap()
}

/// WR-01 of the phase 4 review, D-13: `go` checks the exact grant to play on every move, not
/// only at a border. A session holding only a scope whose text begins with the grant's (a
/// realm-local grant for another realm, or another word that merely starts the same) passes
/// the declared family floor, and may still not walk from the kitchen to the garden, inside
/// the first realm: Denied, naming the grant and where she was going, and nothing is written.
#[test]
fn a_move_within_a_realm_takes_the_grant_to_play_itself() {
    for play in [
        "urn:cap:resmud:play:realm:id:grove",
        "urn:cap:resmud:play:realm:id:first",
        "urn:cap:resmud:playback-observer",
    ] {
        let h = Host::traveling("kitchen", &["lamp"], |_| {});
        let session = alice_with_play_scope(&h, play);
        let before = h.snapshot();
        let refused = h.play_as(
            "sink urn:resmud:verb:name:go east",
            &session,
            resmud::corridor("alice"),
        );
        assert!(
            matches!(refused, Err(resmud::ikigai_core::Error::Denied(_))),
            "{play}: {refused:?}"
        );
        assert_eq!(
            said(&refused),
            "You may not go east: going to the garden takes the grant to play, which this session does not hold.",
            "{play}"
        );
        assert_eq!(before, h.snapshot(), "{play}: something was written");
    }
    // The grant to play itself walks.
    let h = Host::traveling("kitchen", &["lamp"], |_| {});
    let session = alice_with_play_scope(&h, "urn:cap:resmud:play");
    assert_eq!(
        h.play_as(
            "sink urn:resmud:verb:name:go east",
            &session,
            resmud::corridor("alice")
        )
        .unwrap(),
        "You go east, to the garden."
    );
}

#[test]
fn the_grove_to_garden_portal_is_accepted_by_both_realms() {
    let repository = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let portal = std::fs::read_to_string(repository.join("portal/grove-garden.ttl")).unwrap();
    assert!(portal.contains("rml:joins"), "{portal}");
    for realm in ["first", "grove"] {
        let atom =
            std::fs::read_to_string(repository.join(format!("realm/{realm}/realm.ttl"))).unwrap();
        assert!(
            atom.contains("rml:accepts") && atom.contains("<urn:resmud:portal:id:grove-garden>"),
            "{realm}: {atom}"
        );
    }
    // And it opens: alice walks from the glade into the garden, and back.
    let h = Host::traveling("glade", &["lamp"], |_| {});
    let before = h.snapshot();
    assert_eq!(
        h.play("sink urn:resmud:verb:name:go west").unwrap(),
        "You go west, to the garden."
    );
    assert_eq!(
        h.play("source urn:resmud:character:id:alice:place")
            .unwrap(),
        "garden"
    );
    only_alice_changed(&before, &h.snapshot());
    assert_eq!(
        h.play("sink urn:resmud:verb:name:go east").unwrap(),
        "You go east, to the glade."
    );
}

#[test]
fn a_portal_cannot_be_written_from_play() {
    let repository = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let original = std::fs::read(repository.join("portal/forge-grove.ttl")).unwrap();
    // A host of one realm, with the portals beside it.
    let w = World::new();
    let portals = w.base().join("portal");
    std::fs::create_dir_all(&portals).unwrap();
    std::fs::write(portals.join("forge-grove.ttl"), &original).unwrap();
    w.publish(
        "annex",
        r#"(graph
  (prefix (rdfs "http://www.w3.org/2000/01/rdf-schema#"))
  ((iri "urn:resmud:portal:id:forge-grove") rdfs:label "mine"))"#,
    );
    let refused = w.play("sink urn:resmud:verb:id:annex lamp");
    assert!(
        matches!(refused, Err(resmud::ikigai_core::Error::Denied(_))),
        "{refused:?}"
    );
    assert_eq!(
        said(&refused),
        "The verb annex would change a way between realms, and no verb may change one: that is legislation, not play."
    );
    // A raw sink to the portal's public name is refused: it is a Source-only view.
    let raw = w.play("sink urn:resmud:portal:id:forge-grove mine");
    assert!(raw.is_err(), "{raw:?}");
    said(&raw);
    assert_eq!(
        std::fs::read(portals.join("forge-grove.ttl")).unwrap(),
        original
    );
    // And in a host of several realms.
    let h = Host::travel();
    let raw = h.play("sink urn:resmud:portal:id:forge-grove mine");
    assert!(raw.is_err(), "{raw:?}");
    said(&raw);
    assert_eq!(
        h.file("portal/forge-grove.ttl").as_bytes(),
        original.as_slice()
    );
}

/// Two crossings by one traveler at once (D-08): from the glade, carrying `things`, `go west`
/// (into the garden) and `go south` (into the smithy), released together, each round in a
/// fresh world. Each attempt judges the whole border from one read of her atom and writes with
/// `if-match`, so a crossing that lost the race is judged again from where the other put her.
/// Neither the garden nor the smithy has a way on that the other bearing names, so at most one
/// may answer success, with its whole answer (`lines`: the line, the answer, where it takes
/// her), she ends where it took her (or in the glade if neither did), the other is refused in
/// plain words, and no file but her atom changes.
fn two_crossings_at_once(things: &[&str], lines: [(&str, &str, &str); 2]) {
    use futures::executor::block_on;
    use std::sync::{Arc, Barrier};
    for round in 0..8u64 {
        let h = Host::traveling("glade", things, |_| {});
        let alice = h.alice();
        // Each destination's customs over what she carries, read once first and kept, so
        // neither crossing wins only because the other judged its things cold. With the
        // blaster, west also says what stays behind, and without these two (the warm read
        // and the second line's wait) it lost every round, so the west answer this race pins
        // was never reached.
        for realm in ["first", "forge"] {
            for thing in things {
                h.play(&format!(
                    "source urn:resmud:realm:id:{realm}:customs:thing:id:{thing}"
                ))
                .unwrap();
            }
        }
        let before = h.snapshot();
        let barrier = Arc::new(Barrier::new(lines.len()));
        let answers: Vec<_> = std::thread::scope(|s| {
            let handles: Vec<_> = lines
                .iter()
                .enumerate()
                .map(|(n, (line, _, _))| {
                    let (barrier, kernel, cap) =
                        (Arc::clone(&barrier), Arc::clone(&h.kernel), &alice);
                    // One line waits a little after the release: each line in turn, longer
                    // every other round (0, 30, 60, 90 ms), so both orders of winning are
                    // reached while the two crossings still run at once (a crossing takes
                    // some 200 ms here).
                    let waits = (round % 2) as usize == n;
                    let wait = std::time::Duration::from_millis(if waits {
                        30 * ((round / 2) % 4)
                    } else {
                        0
                    });
                    s.spawn(move || {
                        barrier.wait();
                        std::thread::sleep(wait);
                        block_on(kernel.issue_in(repl(line), cap, resmud::corridor("alice")))
                            .map(|rep| String::from_utf8(rep.bytes).unwrap())
                    })
                })
                .collect();
            handles.into_iter().map(|h| h.join().unwrap()).collect()
        });
        let place = h
            .play("source urn:resmud:character:id:alice:place")
            .unwrap();
        let report = || {
            let said: Vec<_> = answers
                .iter()
                .zip(&lines)
                .map(|(answer, (line, _, _))| match answer {
                    Ok(text) => format!("{line}: {text}"),
                    Err(e) => format!("{line}: {e:?}, read as \"{}\"", resmud::refusal(e)),
                })
                .collect();
            format!(
                "round {round}\n  {}\n  her place: {place}\n  her atom: {}",
                said.join("\n  "),
                h.file("character/alice.ttl")
            )
        };
        let won: Vec<usize> = (0..answers.len()).filter(|i| answers[*i].is_ok()).collect();
        assert!(won.len() <= 1, "both crossed: {}", report());
        match won.as_slice() {
            [i] => {
                assert_eq!(answers[*i].as_ref().unwrap(), lines[*i].1, "{}", report());
                assert_eq!(place, lines[*i].2, "{}", report());
            }
            _ => assert_eq!(place, "glade", "{}", report()),
        }
        for answer in &answers {
            if let Err(e) = answer {
                assert!(
                    matches!(e, resmud::ikigai_core::Error::Conflict(_)),
                    "{}",
                    report()
                );
                assert!(resmud::is_plain(&resmud::refusal(e)), "{}", report());
            }
        }
        only_alice_changed(&before, &h.snapshot());
    }
}

/// Two crossings by one traveler at once, carrying the lamp: [`two_crossings_at_once`].
#[test]
fn two_crossings_by_one_traveler_at_once_never_skip_a_border() {
    two_crossings_at_once(
        &["lamp"],
        [
            (
                "sink urn:resmud:verb:name:go west",
                "You go west, to the garden.",
                "garden",
            ),
            (
                "sink urn:resmud:verb:name:go south",
                "You go south, to the smithy.",
                "smithy",
            ),
        ],
    );
}

/// The same race carrying the lamp and the blaster: the garden's customs refuse the blaster,
/// so the winning west crossing must also say, whole, that it stays behind, and no attempt may
/// skip saying it. Her carries atom never changes (`only_alice_changed`).
#[test]
fn two_crossings_carrying_the_blaster_at_once_never_skip_a_border() {
    two_crossings_at_once(
        &["lamp", "blaster"],
        [
            (
                "sink urn:resmud:verb:name:go west",
                "You go west, to the garden. The blaster stays behind in the grove.",
                "garden",
            ),
            (
                "sink urn:resmud:verb:name:go south",
                "You go south, to the smithy.",
                "smithy",
            ),
        ],
    );
}
