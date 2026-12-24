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
         You carry the lamp. A brass lamp, dull with age. \
         You carry the wand. A wand of pale wood that throws searing light."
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
    assert_eq!(inventory(&h), GLADE);
    assert_eq!(
        h.play("sink urn:resmud:verb:name:go west").unwrap(),
        "You go west, to the garden. The wand stays behind in the grove."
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
    assert_eq!(inventory(&h), GLADE);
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
/// said by the word she saw for it in the grove, whose face shows a ranged weapon as a wand,
/// and in the garden it is not there.
#[test]
fn a_weapon_typed_through_a_subproperty_of_rdf_type_stays_behind_at_the_garden() {
    let h = Host::traveling("glade", &["lamp", "rod"], forge_rod);
    let before = h.snapshot();
    assert_eq!(
        h.play("sink urn:resmud:verb:name:go west").unwrap(),
        "You go west, to the garden. The wand stays behind in the grove."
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
/// cannot help, so the sentence never says to (D-15). Customs judge the traveler herself
/// first, and these shapes cannot judge her either, so it is her it names: what she is. Since
/// D-17 a realm judges her where she stands too, so one that cannot judge her stops her there,
/// but for leaving (D-19).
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
        "You cannot go west: the first realm cannot judge what you are, so you did not go.",
    );
    assert_eq!(inventory(&h), GLADE);
    // Already in such a realm, it cannot judge her where she stands either (D-17), so she
    // cannot act there at all: her look, her inventory, a look at a name and a drop are each
    // refused in words that say so of her, and nothing is shown, moved or written.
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
        "source urn:resmud:look:name:lamp",
        "sink urn:resmud:verb:name:drop lamp",
    ] {
        let refused = h.play(line);
        assert!(
            matches!(refused, Err(resmud::ikigai_core::Error::Conflict(_))),
            "{line}: {refused:?}"
        );
        assert_eq!(
            said(&refused),
            "You cannot act in the garden: the first realm cannot judge what you are.",
            "{line}"
        );
    }
    assert_eq!(before, h.snapshot(), "something was written");
    // But she may leave (D-19): out into the grove, which can judge her and the lamp.
    assert_eq!(
        h.play("sink urn:resmud:verb:name:go east").unwrap(),
        "You go east, to the glade."
    );
    assert_eq!(
        inventory(&h),
        "You carry the lamp. A brass lamp, dull with age."
    );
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

/// The same for a thing with no file at all, in a world of several realms: no realm's list
/// names the ghost, and the pebble's file is removed while the world is open. The look and the
/// inventory leave each out and say the rest.
#[test]
fn a_thing_with_no_file_is_left_out_in_a_world_of_several_realms() {
    let glade = "<urn:resmud:room:id:glade> <https://iriref.org/resmud/space#contains> ";
    for thing in ["ghost", "pebble"] {
        let h = Host::traveling("glade", &["lamp", thing], |base| {
            let dir = base.join("realm/grove/content");
            std::fs::create_dir_all(&dir).unwrap();
            std::fs::write(
                dir.join("glade.ttl"),
                format!("{glade}<urn:resmud:thing:id:{thing}> .\n"),
            )
            .unwrap();
            if thing == "pebble" {
                let things = base.join("realm/grove/thing");
                std::fs::create_dir_all(&things).unwrap();
                std::fs::write(
                    things.join("pebble.ttl"),
                    "@prefix rm: <https://iriref.org/resmud/core#> .\n\
                     <urn:resmud:thing:id:pebble> a rm:Item .\n",
                )
                .unwrap();
                let list = base.join("realm/grove/world.txt");
                let mut world = std::fs::read_to_string(&list).unwrap();
                world.push_str("urn:resmud:thing:id:pebble\n");
                std::fs::write(list, world).unwrap();
            }
        });
        if thing == "pebble" {
            std::fs::remove_file(h.path("realm/grove/thing/pebble.ttl")).unwrap();
        }
        assert_eq!(
            inventory(&h),
            "You carry the lamp. A brass lamp, dull with age.",
            "{thing}"
        );
        let look = h.play("source urn:resmud:look").unwrap();
        assert!(
            look.contains("Nothing here can be taken."),
            "{thing}: {look}"
        );
        assert!(look.contains("You carry the lamp."), "{thing}: {look}");
        assert!(!look.contains(thing), "{thing}: {look}");
    }
}

/// A character whose own file says something by a word core does not explain is refused at every
/// border and wherever she stands (she could be a weapon in words nobody here reads), and each
/// refusal says why, so whoever keeps the world knows her file is what to mend. Once it is
/// mended she goes.
#[test]
fn a_traveler_described_in_an_unexplained_word_is_told_why() {
    let world = |extra: &str| {
        let atom = format!(
            "@prefix rm:   <https://iriref.org/resmud/core#> .\n\
             @prefix rms:  <https://iriref.org/resmud/space#> .\n\
             @prefix rdfs: <http://www.w3.org/2000/01/rdf-schema#> .\n\n\
             <urn:resmud:character:id:golem> a rm:Character ;\n    \
             rdfs:label \"golem\" ;{extra}\n    \
             rm:description \"A golem of river clay.\" .\n\n\
             <urn:resmud:room:id:glade> rms:contains <urn:resmud:character:id:golem> .\n"
        );
        Host::traveling("glade", &[], move |base| {
            std::fs::write(base.join("character/golem.ttl"), atom).unwrap();
            std::fs::write(base.join("carries/golem.ttl"), "").unwrap();
        })
    };
    let h = world(" <urn:example:mood> \"gloomy\" ;");
    let before = h.everything();
    for (line, want) in [
        (
            "sink urn:resmud:verb:name:go west",
            "You cannot go west: the first realm cannot judge what you are, because you are \
             described in words the core vocabulary does not explain, so you did not go.",
        ),
        (
            "source urn:resmud:look",
            "You cannot act in the glade: the grove cannot judge what you are, because you are \
             described in words the core vocabulary does not explain.",
        ),
    ] {
        let refused = h.play_golem(line);
        assert!(
            matches!(refused, Err(resmud::ikigai_core::Error::Conflict(_))),
            "{line}: {refused:?}"
        );
        assert_eq!(said(&refused), want, "{line}");
    }
    assert_eq!(before, h.everything(), "something was written");

    let h = world("");
    assert_eq!(
        h.play_golem("sink urn:resmud:verb:name:go west").unwrap(),
        "You go west, to the garden."
    );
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

/// CUST-03 at REALM-04's border: the grove's shapes use a constraint the check cannot read
/// (`sh:pattern`, as `customs_closed_when_the_realms_shapes_use_what_the_check_cannot_read` in
/// `tests/realm.rs`). The check's line for it refuses every candidate, the traveler as much as
/// what she carries, so customs refuse HER first, in that line's words, and what she carries is
/// never judged: the crossing is refused before any write, not crossed with a thing left
/// behind. Nothing crosses and nothing is written: she stays in the smithy with the lamp and
/// the blaster, the glade holds neither, and the grove admits neither. So she is refused the
/// same way carrying nothing at all.
#[test]
fn a_crossing_into_a_realm_whose_shapes_the_check_cannot_read_is_refused_and_nothing_crosses() {
    let pattern = |base: &std::path::Path| {
        let shapes = base.join("realm/grove/shape.ttl");
        let mut turtle = std::fs::read_to_string(&shapes).unwrap();
        turtle.push_str(
            "\n@prefix rdfs: <http://www.w3.org/2000/01/rdf-schema#> .\n\
             <urn:resmud:realm:id:grove:shape:name> a sh:NodeShape ;\n    \
             sh:targetClass rm:Item ;\n    \
             sh:property [ sh:path rdfs:label ; sh:pattern \"^[a-z]+$\" ] .\n",
        );
        std::fs::write(shapes, turtle).unwrap();
    };
    const REFUSED: &str =
        "You cannot go north: the realm's shapes use pattern, which this check can't read yet.";
    let h = Host::traveling("smithy", &["lamp", "blaster"], pattern);
    let before = h.snapshot();
    let refused = h.play("sink urn:resmud:verb:name:go north");
    assert!(
        matches!(refused, Err(resmud::ikigai_core::Error::Conflict(_))),
        "{refused:?}"
    );
    assert_eq!(said(&refused), REFUSED);
    assert!(!said(&refused).contains("urn:"), "{refused:?}");
    // Nothing was written: not her character atom, not her carries atom, not a realm's file.
    assert_eq!(before, h.snapshot(), "something was written");
    assert_eq!(
        h.play("source urn:resmud:character:id:alice:place")
            .unwrap(),
        "smithy"
    );
    assert_eq!(inventory(&h), BOTH);
    assert_eq!(
        h.file("carries/alice.ttl"),
        alice_carrying(&["lamp", "blaster"])
    );
    // Neither thing is in the glade, and nothing in the grove admits either: its customs say
    // the check's line of each, and of her.
    assert_eq!(
        h.play("source urn:resmud:room:id:glade:content:line")
            .unwrap(),
        "Nothing here can be taken."
    );
    let line = "\"the realm's shapes use pattern, which this check can't read yet\"";
    for judged in ["thing:id:lamp", "thing:id:blaster", "character:id:alice"] {
        let customs = h
            .play(&format!(
                "source urn:resmud:realm:id:grove:customs:{judged}"
            ))
            .unwrap();
        assert!(
            customs.contains("refusal") && customs.contains(line),
            "{judged}: {customs}"
        );
    }
    // Carrying nothing, she is refused in the same words: it is her the line refuses.
    let h = Host::traveling("smithy", &[], pattern);
    let before = h.snapshot();
    assert_eq!(said(&h.play("sink urn:resmud:verb:name:go north")), REFUSED);
    assert_eq!(before, h.snapshot(), "something was written");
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
        // Each destination's customs over her and over what she carries, and each thing's
        // face in the grove, read once first and kept, so neither crossing wins only because
        // the other judged cold. With the blaster, west also says what stays behind, by its
        // face in the grove, and without these two (the warm reads and the second line's wait)
        // it lost every round, so the west answer this race pins was never reached.
        for realm in ["first", "forge"] {
            h.play(&format!(
                "source urn:resmud:realm:id:{realm}:customs:character:id:alice"
            ))
            .unwrap();
            for thing in things {
                h.play(&format!(
                    "source urn:resmud:realm:id:{realm}:customs:thing:id:{thing}"
                ))
                .unwrap();
            }
        }
        for thing in things {
            h.play(&format!(
                "source urn:resmud:realm:id:grove:face:thing:id:{thing}"
            ))
            .unwrap();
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

/// A take and her own crossing at once: the blaster lies in the glade, and alice sends `take
/// blaster` and `go west` together. The garden refuses the blaster, so a take that comes first
/// is said at the border ("The wand stays behind"), and one that comes after her crossing finds
/// no blaster where she is. What never happens is the take finishing against the glade once she
/// has left it: both answering success and the crossing saying nothing of the blaster.
#[test]
fn a_take_and_a_crossing_at_once_are_one_after_the_other() {
    use futures::executor::block_on;
    let take = "sink urn:resmud:verb:name:take blaster";
    let go = "sink urn:resmud:verb:name:go west";
    let mut took = 0;
    for round in 0..12u64 {
        let h = Host::traveling("glade", &["blaster"], |_| {});
        h.play("sink urn:resmud:verb:name:drop blaster").unwrap();
        let alice = h.alice();
        let barrier = std::sync::Barrier::new(2);
        let send = |line: &str, wait: u64| {
            barrier.wait();
            std::thread::sleep(std::time::Duration::from_millis(wait));
            block_on(
                h.kernel
                    .issue_in(repl(line), &alice, resmud::corridor("alice")),
            )
            .map(|rep| String::from_utf8(rep.bytes).unwrap())
        };
        // The take waits longer each round, so it begins before, during and after the crossing
        // (which takes some 200 ms here), and in the last two rounds the crossing waits for it.
        let waits = if round < 10 { (30 * round, 0) } else { (0, 60) };
        let (taken, gone) = std::thread::scope(|s| {
            let taken = s.spawn(|| send(take, waits.0));
            let gone = s.spawn(|| send(go, waits.1));
            (taken.join().unwrap(), gone.join().unwrap())
        });
        let report = format!("round {round}: {taken:?}, {gone:?}");
        let gone = gone.expect("the way west is open");
        let carried = h
            .file("carries/alice.ttl")
            .contains("urn:resmud:thing:id:blaster");
        assert_eq!(taken.is_ok(), carried, "{report}");
        if taken.is_ok() {
            took += 1;
            assert_eq!(
                gone, "You go west, to the garden. The wand stays behind in the grove.",
                "{report}"
            );
        } else {
            assert_eq!(gone, "You go west, to the garden.", "{report}");
            assert_eq!(
                said(&taken),
                "The blaster is not here: look to see what is in the garden.",
                "{report}"
            );
        }
    }
    // Both orders were reached.
    assert!(
        (1..12).contains(&took),
        "the take came first in {took} of 12 rounds"
    );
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
/// so the winning west crossing must also say, whole, that it stays behind, by the word she saw
/// in the grove (the wand), and no attempt may skip saying it. Her carries atom never changes (`only_alice_changed`).
#[test]
fn two_crossings_carrying_the_blaster_at_once_never_skip_a_border() {
    two_crossings_at_once(
        &["lamp", "blaster"],
        [
            (
                "sink urn:resmud:verb:name:go west",
                "You go west, to the garden. The wand stays behind in the grove.",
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

/// PLAY-02 (travel.md, "A war golem tries the garden"): a war golem whose own atom says only
/// that it is a character doing damage 6, and declares no weapon class, goes west from the
/// glade. The first realm's customs judge what the traveler IS, by its own closure there, and
/// by entailment (rm:damage's domain is rm:Weapon) it is a weapon: refused as Conflict in the
/// shape's own words, which name what it is and never who plays it, and nothing is written.
#[test]
fn a_war_golem_is_refused_at_the_garden_by_entailment() {
    let h = Host::with_golem(true);
    // Its atom declares no weapon class, while its closure in the first realm holds one.
    let atom = h.file("character/golem.ttl");
    assert!(atom.contains("rm:damage 6"), "{atom}");
    assert!(!atom.contains("Weapon"), "{atom}");
    let closure = h
        .play_golem("source urn:resmud:realm:id:first:closure:character:id:golem")
        .unwrap();
    assert!(
        closure.contains(
            "<urn:resmud:character:id:golem> \
             <http://www.w3.org/1999/02/22-rdf-syntax-ns#type> \
             <https://iriref.org/resmud/core#Weapon> ."
        ),
        "{closure}"
    );
    let before = h.everything();
    let refused = h.play_golem("sink urn:resmud:verb:name:go west");
    assert!(
        matches!(refused, Err(resmud::ikigai_core::Error::Conflict(_))),
        "{refused:?}"
    );
    let sentence = said(&refused);
    assert_eq!(
        sentence,
        "You cannot go west: the war golem is a weapon, and the first realm admits none."
    );
    assert!(!sentence.contains("urn:"), "{sentence}");
    assert_eq!(before, h.everything(), "something was written");
    assert_eq!(
        h.play_golem("source urn:resmud:character:id:golem:place")
            .unwrap(),
        "glade"
    );
}

/// The control for PLAY-02: the same golem without `rm:damage` crosses into the garden, so
/// the refusal above was entailment's, from that one line of its own atom.
#[test]
fn a_golem_that_does_no_damage_crosses_into_the_garden() {
    let h = Host::with_golem(false);
    assert!(!h.file("character/golem.ttl").contains("rm:damage"));
    assert_eq!(
        h.play_golem("sink urn:resmud:verb:name:go west").unwrap(),
        "You go west, to the garden."
    );
    assert_eq!(
        h.play_golem("source urn:resmud:character:id:golem:place")
            .unwrap(),
        "garden"
    );
}

/// CR-01 (phase 4 review), for the traveler herself: a golem whose own atom makes itself a
/// subproperty of rdf:type and says, by that property alone, that it is a melee weapon. An atom
/// explains no word, its own included, and a character has no realm whose vocabulary could, so
/// the garden cannot judge it and does not let it in, and nothing is written.
#[test]
fn a_golem_that_says_what_it_is_through_its_own_word_for_type_is_refused_at_the_garden() {
    let h = Host::traveling("glade", &[], |base| {
        std::fs::write(
            base.join("character/golem.ttl"),
            "@prefix rm:   <https://iriref.org/resmud/core#> .\n\
             @prefix rms:  <https://iriref.org/resmud/space#> .\n\
             @prefix rdf:  <http://www.w3.org/1999/02/22-rdf-syntax-ns#> .\n\
             @prefix rdfs: <http://www.w3.org/2000/01/rdf-schema#> .\n\n\
             <urn:resmud:character:id:golem> a rm:Character ;\n    \
             rdfs:label \"war golem\" ;\n    \
             rm:description \"A war golem of riveted iron.\" ;\n    \
             rdfs:subPropertyOf rdf:type ;\n    \
             <urn:resmud:character:id:golem> rm:MeleeWeapon .\n\n\
             <urn:resmud:room:id:glade> rms:contains <urn:resmud:character:id:golem> .\n",
        )
        .unwrap();
        std::fs::write(
            base.join("carries/golem.ttl"),
            "@prefix rm:   <https://iriref.org/resmud/core#> .\n",
        )
        .unwrap();
    });
    let before = h.everything();
    let refused = h.play_golem("sink urn:resmud:verb:name:go west");
    assert!(
        matches!(refused, Err(resmud::ikigai_core::Error::Conflict(_))),
        "{refused:?}"
    );
    assert_eq!(
        said(&refused),
        "You cannot go west: the first realm cannot judge what you are, because you are described \
         in words the core vocabulary does not explain, so you did not go."
    );
    assert_eq!(before, h.everything(), "something was written");
}

/// D-15, for the traveler herself: a golem described in words no realm's reasoning can follow
/// (a property of its own made a subproperty of rdfs:subClassOf) cannot be judged anywhere,
/// and the refusal says so of her, what she is, never of what she carries (she carries
/// nothing), and never says to try again, which could not help. Every realm here shares one
/// way to reason, so the grove she stands in cannot judge her either: since D-17 she cannot
/// act there, but `go` is not judged where she stands (D-19), so she reaches the border, and
/// the first realm says it cannot judge her. Nothing is written.
#[test]
fn a_traveler_no_realm_can_judge_is_told_so_of_herself() {
    let h = Host::traveling("glade", &[], |base| {
        std::fs::write(
            base.join("character/golem.ttl"),
            "@prefix rm:   <https://iriref.org/resmud/core#> .\n\
             @prefix rms:  <https://iriref.org/resmud/space#> .\n\
             @prefix rdfs: <http://www.w3.org/2000/01/rdf-schema#> .\n\n\
             <urn:resmud:character:id:golem> a rm:Character , <urn:example:Golem> ;\n    \
             rdfs:label \"war golem\" ;\n    \
             rm:description \"A war golem of riveted iron.\" .\n\
             <urn:example:kind> rdfs:subPropertyOf rdfs:subClassOf .\n\
             <urn:example:Golem> <urn:example:kind> rm:Weapon .\n\n\
             <urn:resmud:room:id:glade> rms:contains <urn:resmud:character:id:golem> .\n",
        )
        .unwrap();
        std::fs::write(
            base.join("carries/golem.ttl"),
            "@prefix rm:   <https://iriref.org/resmud/core#> .\n",
        )
        .unwrap();
    });
    let before = h.everything();
    let refused = h.play_golem("sink urn:resmud:verb:name:go west");
    assert!(
        matches!(refused, Err(resmud::ikigai_core::Error::Conflict(_))),
        "{refused:?}"
    );
    assert_eq!(
        said(&refused),
        "You cannot go west: the first realm cannot judge what you are, because you are described \
         in words its way to reason cannot follow, so you did not go."
    );
    let refused = h.play_golem("source urn:resmud:look");
    assert!(
        matches!(refused, Err(resmud::ikigai_core::Error::Conflict(_))),
        "{refused:?}"
    );
    assert_eq!(
        said(&refused),
        "You cannot act in the glade: the grove cannot judge what you are, because you are \
         described in words its way to reason cannot follow."
    );
    assert_eq!(before, h.everything(), "something was written");
}

// ---- judged where she stands (D-17) ------------------------------------------------------

/// The test author's grant, widened so a verb she wrote may place a character and create one
/// (`write:character`, `write:carries`), the grant Phase 3 designed for verbs that place
/// characters. Only the operator writes a grant.
const PLACES_CHARACTERS: &str = "@prefix rml:  <urn:resmud:term:name:> .\n\n\
    <urn:resmud:author:id:alice>\n    rml:key <urn:resmud:author:id:alice:key> ;\n    \
    rml:grant \"urn:cap:resmud:write:thing\" , \"urn:cap:resmud:write:content\" , \
    \"urn:cap:resmud:write:character\" , \"urn:cap:resmud:write:carries\" .\n";

/// A verb that seats the war golem in the garden: one triple about its place, which the runner
/// writes to the golem's own atom.
const SEAT: &str = r#"(graph
  (prefix (rms "https://iriref.org/resmud/space#"))
  ((iri "urn:resmud:room:id:garden") rms:contains (iri "urn:resmud:character:id:golem")))"#;

/// A verb that makes a new character in the garden, one that says it is a weapon.
const HIRE: &str = r#"(graph
  (prefix (rm "https://iriref.org/resmud/core#") (rms "https://iriref.org/resmud/space#") (rdfs "http://www.w3.org/2000/01/rdf-schema#"))
  ((iri "urn:resmud:character:id:brute") a rm:Character)
  ((iri "urn:resmud:character:id:brute") a rm:Weapon)
  ((iri "urn:resmud:character:id:brute") rdfs:label "brute")
  ((iri "urn:resmud:character:id:brute") rm:description "A brute with a spiked club.")
  ((iri "urn:resmud:room:id:garden") rms:contains (iri "urn:resmud:character:id:brute")))"#;

/// The first realm hosted alone, as `World::new` copies it, on a base that also holds the
/// forge, the grove and the portals, with the war golem ([`golem`], which does damage 6) in
/// the glade, and the author's grant widened ([`PLACES_CHARACTERS`]). One base, which a host of
/// one realm and a host of several can each open: `character/` is every host's.
fn first_alone_on_a_shared_base() -> World {
    World::prepared(|root, base| {
        let repository = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
        copy_dir(&repository.join("realm/first"), root);
        for dir in [
            "character",
            "carries",
            "portal",
            "realm/forge",
            "realm/grove",
        ] {
            copy_dir(&repository.join(dir), &base.join(dir));
        }
        std::fs::write(base.join("character/golem.ttl"), golem(true)).unwrap();
        std::fs::write(
            base.join("carries/golem.ttl"),
            "@prefix rm:   <https://iriref.org/resmud/core#> .\n",
        )
        .unwrap();
        std::fs::write(root.join("author/alice.ttl"), PLACES_CHARACTERS).unwrap();
    })
}

/// The first realm, the forge and the grove, hosted together on `base`.
struct Together {
    realms: Vec<resmud::Realm>,
    kernel: std::sync::Arc<resmud::ikigai_core::Kernel>,
}

impl Together {
    fn open(base: &std::path::Path) -> Together {
        let realms: Vec<resmud::Realm> = ["first", "forge", "grove"]
            .iter()
            .map(|realm| resmud::Realm::new(realm, base).unwrap())
            .collect();
        let kernel = std::sync::Arc::new(resmud::kernel_of(&realms, vec![]).unwrap());
        Together { realms, kernel }
    }

    /// One REPL line as the player playing `character`, in its corridor.
    fn play(&self, character: &str, line: &str) -> Result<String> {
        futures::executor::block_on(self.kernel.issue_in(
            repl(line),
            &resmud::player_of(&self.realms, character),
            resmud::corridor(character),
        ))
        .map(|answer| String::from_utf8(answer.bytes).unwrap())
    }

    /// The door for the player playing `character`.
    fn door(&self, character: &str) -> resmud::door::Door {
        resmud::door::Door::with(
            std::sync::Arc::clone(&self.kernel),
            resmud::player_of(&self.realms, character),
            resmud::corridor(character),
        )
    }
}

/// Every file under `base`, by its path relative to it, with its bytes.
fn every_file(base: &std::path::Path) -> std::collections::BTreeMap<PathBuf, Vec<u8>> {
    fn walk(
        dir: &std::path::Path,
        base: &std::path::Path,
        out: &mut std::collections::BTreeMap<PathBuf, Vec<u8>>,
    ) {
        for entry in std::fs::read_dir(dir).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                walk(&path, base, out);
            } else {
                let rel = path.strip_prefix(base).unwrap().to_path_buf();
                out.insert(rel, std::fs::read(&path).unwrap());
            }
        }
    }
    let mut out = std::collections::BTreeMap::new();
    walk(base, base, &mut out);
    out
}

/// Each way `character` might play, in a host of several realms, but `go`: its look, what it
/// carries, what it sees, a look at a name, the realm it is in, `take` and `drop`. Each is
/// refused as Conflict in `sentence`, plain words that name no IRI, and so is each word at the
/// door. `go` is not among them: a traveler may always leave (D-19), so each test says what
/// `go` does on its own ([`goes`], [`go_is_refused`]).
fn cannot_act(together: &Together, character: &str, sentence: &str) {
    for line in [
        "source urn:resmud:look".to_string(),
        "source urn:resmud:look:name:garden".to_string(),
        "source urn:resmud:look:name:lamp".to_string(),
        format!("source urn:resmud:character:id:{character}:inventory"),
        format!("source urn:resmud:character:id:{character}:sees"),
        format!("source urn:resmud:character:id:{character}:place"),
        format!("source urn:resmud:character:id:{character}:realm"),
        "sink urn:resmud:verb:name:take lamp".to_string(),
        "sink urn:resmud:verb:name:drop lamp".to_string(),
    ] {
        let refused = together.play(character, &line);
        assert!(
            matches!(refused, Err(resmud::ikigai_core::Error::Conflict(_))),
            "{line}: {refused:?}"
        );
        let said = said(&refused);
        assert_eq!(said, sentence, "{line}");
        assert!(!said.contains("urn:"), "{line}: {said}");
    }
    let door = together.door(character);
    for word in ["look", "look garden", "take lamp", "drop lamp"] {
        match door.eval(word) {
            resmud::door::Turn::Refused { said, .. } => assert_eq!(said, sentence, "{word}"),
            other => panic!("{word}: {other:?}"),
        }
    }
}

/// How a `go` is sent in [`goes`] and [`go_is_refused`]: a REPL line through the kernel, or a
/// word at the door.
#[derive(Clone, Copy, Debug)]
enum By {
    Play,
    Door,
}

/// `character` goes `bearing`, sent `by`, and is told `want`. The only file written is her own
/// character atom (a move writes the mover's place and nothing else).
fn goes(
    together: &Together,
    base: &std::path::Path,
    character: &str,
    by: By,
    bearing: &str,
    want: &str,
) {
    let before = every_file(base);
    let said = match by {
        By::Play => together
            .play(
                character,
                &format!("sink urn:resmud:verb:name:go {bearing}"),
            )
            .unwrap_or_else(|e| panic!("go {bearing}: {e:?}")),
        By::Door => match together.door(character).eval(&format!("go {bearing}")) {
            resmud::door::Turn::Said(said) => said,
            other => panic!("go {bearing}: {other:?}"),
        },
    };
    assert_eq!(said, want, "go {bearing} by {by:?}");
    let after = every_file(base);
    let atom = PathBuf::from(format!("character/{character}.ttl"));
    assert_ne!(
        before.get(&atom),
        after.get(&atom),
        "her place was not written"
    );
    let others = |m: &std::collections::BTreeMap<PathBuf, Vec<u8>>| {
        m.iter()
            .filter(|(path, _)| **path != atom)
            .map(|(path, bytes)| (path.clone(), bytes.clone()))
            .collect::<Vec<_>>()
    };
    assert_eq!(
        others(&before),
        others(&after),
        "go {bearing} wrote more than her place"
    );
}

/// `character` going `bearing` is refused as Conflict in `sentence`, plain words that name no
/// IRI, both as a REPL line and as a word at the door, and nothing is written.
fn go_is_refused(
    together: &Together,
    base: &std::path::Path,
    character: &str,
    bearing: &str,
    sentence: &str,
) {
    let before = every_file(base);
    let refused = together.play(
        character,
        &format!("sink urn:resmud:verb:name:go {bearing}"),
    );
    assert!(
        matches!(refused, Err(resmud::ikigai_core::Error::Conflict(_))),
        "go {bearing}: {refused:?}"
    );
    let said = said(&refused);
    assert_eq!(said, sentence, "go {bearing}");
    assert!(!said.contains("urn:"), "{said}");
    match together.door(character).eval(&format!("go {bearing}")) {
        resmud::door::Turn::Refused { said, .. } => assert_eq!(said, sentence, "go {bearing}"),
        other => panic!("go {bearing}: {other:?}"),
    }
    assert_eq!(before, every_file(base), "something was written");
}

/// The war golem seated in the garden by a verb ([`SEAT`]) run in a host of the first realm
/// alone, which judges no character where it stands, on a base the realms share
/// ([`first_alone_on_a_shared_base`]); and its atom as the verb wrote it.
fn golem_seated_in_the_garden() -> (World, String) {
    let w = first_alone_on_a_shared_base();
    w.publish("seat", SEAT);
    let golem = resmud::player(&w.realm, "golem");
    assert_eq!(
        w.play_as(
            "sink urn:resmud:verb:id:seat",
            &golem,
            resmud::corridor("golem")
        )
        .unwrap(),
        "You seat."
    );
    let atom = w.file("character/golem.ttl");
    assert!(
        atom.contains(
            "<urn:resmud:room:id:garden> <https://iriref.org/resmud/space#contains> \
             <urn:resmud:character:id:golem>"
        ),
        "{atom}"
    );
    (w, atom)
}

/// D-17: in a host of several realms a character is judged by the customs of the realm she
/// stands in before she plays, not only at a border she crosses. A verb run in a host of the
/// first realm alone, which judges no character, seats the war golem in the garden. Hosted
/// with the others, the first realm refuses the golem where it stands, by entailment (it does
/// damage, so it is a weapon), so it cannot play there but to leave (D-19,
/// [`a_character_the_realm_she_stands_in_refuses_may_still_leave`]): each other way is refused
/// in the shape's own words, and nothing is written. Its atom still says the garden. The host
/// of the first realm alone is unchanged, and alice, whom the first realm admits, plays beside
/// it as always.
#[test]
fn a_character_the_realm_she_stands_in_refuses_cannot_act_there() {
    let (w, atom) = golem_seated_in_the_garden();
    let golem = resmud::player(&w.realm, "golem");
    // A host of one realm judges no character where it stands: unchanged.
    assert!(w
        .play_as("source urn:resmud:look", &golem, resmud::corridor("golem"))
        .unwrap()
        .starts_with("A small walled garden."));

    let together = Together::open(w.base());
    let customs = together
        .play(
            "golem",
            "source urn:resmud:realm:id:first:customs:character:id:golem",
        )
        .unwrap();
    assert!(
        customs.contains("\"the war golem is a weapon, and the first realm admits none\""),
        "{customs}"
    );
    let before = every_file(w.base());
    cannot_act(
        &together,
        "golem",
        "You cannot act in the garden: the war golem is a weapon, and the first realm admits none.",
    );
    assert_eq!(before, every_file(w.base()), "something was written");
    assert_eq!(w.file("character/golem.ttl"), atom);

    // Alice, in the kitchen, is admitted there, and plays as she always has.
    assert!(together
        .play("alice", "source urn:resmud:look")
        .unwrap()
        .starts_with("A warm kitchen."));
    assert_eq!(
        together
            .play("alice", "sink urn:resmud:verb:name:take lamp")
            .unwrap(),
        "You take the lamp."
    );
    assert_eq!(
        together
            .play("alice", "source urn:resmud:character:id:alice:inventory")
            .unwrap(),
        "You carry the lamp. A brass lamp, dull with age."
    );
    assert_eq!(
        together
            .play("alice", "sink urn:resmud:verb:name:drop lamp")
            .unwrap(),
        "You drop the lamp."
    );
    assert_eq!(
        together
            .play("alice", "sink urn:resmud:verb:name:go east")
            .unwrap(),
        "You go east, to the garden."
    );
    assert!(together
        .play("alice", "source urn:resmud:look")
        .unwrap()
        .starts_with("A small walled garden."));
}

/// D-19: a traveler can always leave. The war golem the first realm refuses where it stands
/// (above) may still `go`, and do nothing else: `go` alone is not judged where she stands. A way
/// within the realm she stands in has no border, so it is walked as any is, and she is still
/// refused everything but `go` in the room it leads to. A way out into a realm that admits her
/// is walked, and there she plays. The realm she goes into still judges her at its own border,
/// so going back into the realm that refuses her is refused in its own words, as any crossing
/// is, and nothing is written. Each `go` writes her place and nothing else, through the door as
/// through the kernel.
#[test]
fn a_character_the_realm_she_stands_in_refuses_may_still_leave() {
    let (w, _) = golem_seated_in_the_garden();
    let base = w.base();
    let together = Together::open(base);
    let refused_in = |room: &str| {
        format!(
            "You cannot act in the {room}: the war golem is a weapon, and the first realm admits \
             none."
        )
    };
    cannot_act(&together, "golem", &refused_in("garden"));
    // Within the first realm: no border, and still refused everything but `go` there.
    goes(
        &together,
        base,
        "golem",
        By::Play,
        "west",
        "You go west, to the kitchen.",
    );
    cannot_act(&together, "golem", &refused_in("kitchen"));
    goes(
        &together,
        base,
        "golem",
        By::Door,
        "east",
        "You go east, to the garden.",
    );
    // Out of the first realm, into the grove, which admits her: there she plays.
    goes(
        &together,
        base,
        "golem",
        By::Door,
        "east",
        "You go east, to the glade.",
    );
    assert_eq!(
        together
            .play("golem", "source urn:resmud:character:id:golem:place")
            .unwrap(),
        "glade"
    );
    assert!(together
        .play("golem", "source urn:resmud:look")
        .unwrap()
        .starts_with("A quiet glade"));
    // Back into the first realm: its border judges her, in its own words.
    go_is_refused(
        &together,
        base,
        "golem",
        "west",
        "You cannot go west: the war golem is a weapon, and the first realm admits none.",
    );
    assert_eq!(
        together
            .play("golem", "source urn:resmud:character:id:golem:place")
            .unwrap(),
        "glade"
    );
}

/// D-19, the other half: leaving is never a way past a border. When the grove refuses weapons
/// too, the war golem the first realm refuses in the garden cannot go out into the grove
/// either: the grove judges her at its border in its own words, not the first realm's, and
/// nothing is written. Within the first realm she still goes, and she still cannot act.
#[test]
fn a_character_the_realm_she_stands_in_refuses_leaves_only_into_a_realm_that_admits_her() {
    let (w, atom) = golem_seated_in_the_garden();
    let base = w.base();
    // The grove's shapes, refusing weapons as the first realm's do, before the host opens:
    // legislation is read when it starts.
    let shapes = base.join("realm/grove/shape.ttl");
    let mut text = std::fs::read_to_string(&shapes).unwrap();
    text.push_str(
        "\n<urn:resmud:realm:id:grove:shape:peace> a sh:NodeShape ;\n    \
         sh:targetClass rm:Weapon ;\n    \
         sh:not [ sh:class rm:Weapon ] ;\n    \
         sh:message \"is a weapon, and the grove admits none\" .\n",
    );
    std::fs::write(&shapes, text).unwrap();
    let together = Together::open(base);
    go_is_refused(
        &together,
        base,
        "golem",
        "east",
        "You cannot go east: the war golem is a weapon, and the grove admits none.",
    );
    assert_eq!(w.file("character/golem.ttl"), atom);
    cannot_act(
        &together,
        "golem",
        "You cannot act in the garden: the war golem is a weapon, and the first realm admits none.",
    );
    goes(
        &together,
        base,
        "golem",
        By::Play,
        "west",
        "You go west, to the kitchen.",
    );
}

/// D-17, for a character a verb creates: a verb run in a host of the forge alone makes a
/// character that says it is a weapon, which the forge admits, in the first realm's garden, a
/// room the forge does not hold. Hosted with the others, the first realm refuses it where it
/// stands, so it cannot play there but to leave (D-19), and nothing is written.
#[test]
fn a_weapon_a_verb_makes_in_another_realms_room_cannot_act_there() {
    let w = first_alone_on_a_shared_base();
    // The operator registers alice as an author in the forge too: the same key, the same grant.
    let authors = w.base().join("realm/forge/author");
    std::fs::create_dir_all(&authors).unwrap();
    for file in ["alice.ttl", "alice.pub.pem"] {
        std::fs::copy(w.root().join("author").join(file), authors.join(file)).unwrap();
    }
    let forge = resmud::Realm::new("forge", w.base()).unwrap();
    let kernel = resmud::kernel(&forge, vec![]).unwrap();
    let alice = resmud::player(&forge, "alice");
    let signature = w.sign(HIRE);
    for (part, body) in [
        ("source", HIRE),
        ("signature", signature.as_str()),
        ("author", "alice\n"),
    ] {
        let write = resmud::ikigai_core::Request::new(
            resmud::ikigai_core::Verb::Sink,
            iri(&format!("urn:resmud:verb:id:hire:{part}")),
        )
        .with_arg(
            "content",
            resmud::ikigai_core::ArgRef::Inline(body.as_bytes().to_vec()),
        );
        futures::executor::block_on(kernel.issue_in(write, &alice, resmud::corridor("alice")))
            .unwrap();
    }
    let hired = futures::executor::block_on(kernel.issue_in(
        repl("sink urn:resmud:verb:id:hire"),
        &alice,
        resmud::corridor("alice"),
    ))
    .map(|answer| String::from_utf8(answer.bytes).unwrap());
    assert_eq!(hired.unwrap(), "You hire.");
    let atom = w.file("character/brute.ttl");
    assert!(atom.contains("<urn:resmud:room:id:garden>"), "{atom}");
    drop(kernel);

    let together = Together::open(w.base());
    let before = every_file(w.base());
    cannot_act(
        &together,
        "brute",
        "You cannot act in the garden: the brute is a weapon, and the first realm admits none.",
    );
    assert_eq!(before, every_file(w.base()), "something was written");
    // It may still leave (D-19): out into the grove, which admits it.
    goes(
        &together,
        w.base(),
        "brute",
        By::Door,
        "east",
        "You go east, to the glade.",
    );
}

// ---- faces (D-02, PLAY-04) ---------------------------------------------------------------

/// What alice carries in the glade, the blaster wearing the grove's face: by label, so the
/// lamp first.
const GLADE: &str = "You carry the lamp. A brass lamp, dull with age. You carry the wand. A wand \
                     of pale wood that throws searing light.";

/// The grove shows the forge's blaster in its own terms (D-02): in the glade, her inventory
/// and a look at its name read the wand, and the lamp, whose own face the grove has no entry
/// for, as it is. Nothing is written by a face.
#[test]
fn the_grove_shows_the_forges_blaster_as_a_wand() {
    let h = Host::traveling("glade", &["lamp", "blaster"], |_| {});
    let before = h.snapshot();
    assert_eq!(inventory(&h), GLADE);
    let look = h.play("source urn:resmud:look").unwrap();
    assert!(look.ends_with(&format!("\n{GLADE}")), "{look}");
    assert_eq!(
        h.play("source urn:resmud:look:name:blaster").unwrap(),
        "A wand of pale wood that throws searing light."
    );
    assert_eq!(before, h.snapshot(), "a face wrote something");
    // Q9, a known limitation (ACCESSIBILITY.md): the face renames the blaster, but the words
    // still take its own name.
    assert_eq!(
        said(&h.play("sink urn:resmud:verb:name:drop wand")),
        "You do not carry the wand: look to see what you carry."
    );
    assert_eq!(before, h.snapshot(), "a refused drop wrote something");
}

/// At home a thing is shown as it is: in the smithy the blaster is the blaster.
#[test]
fn a_thing_at_home_is_shown_as_it_is() {
    let h = Host::travel();
    assert_eq!(inventory(&h), BOTH);
    assert_eq!(
        h.play("source urn:resmud:look:name:blaster").unwrap(),
        "A blaster of blued steel, warm to the touch, humming faintly."
    );
}

/// Add `turtle` to the end of the copy of `rel` (relative to the base).
fn append(base: &std::path::Path, rel: &str, turtle: &str) {
    let path = base.join(rel);
    let mut text = std::fs::read_to_string(&path).unwrap();
    text.push_str(turtle);
    std::fs::write(path, text).unwrap();
}

/// Words the blaster's own atom says of faces: that it is its own face in every realm, in its
/// own label and description, and words of its own about the face each realm computes for it.
const BLASTER_FACES_ITSELF: &str = "\n@prefix rm:   <https://iriref.org/resmud/core#> .\n\
    @prefix rml:  <urn:resmud:term:name:> .\n\
    @prefix rdfs: <http://www.w3.org/2000/01/rdf-schema#> .\n\
    <urn:resmud:thing:id:blaster> rml:face <urn:resmud:thing:id:blaster> ;\n    \
    rml:in <urn:resmud:realm:id:grove> , <urn:resmud:realm:id:first> , \
    <urn:resmud:realm:id:forge> .\n\
    <urn:resmud:realm:id:grove:face:thing:id:blaster> rml:in <urn:resmud:realm:id:grove> ;\n    \
    rdfs:label \"humming blaster\" ;\n    \
    rm:description \"A blaster that says what it looks like.\" .\n\
    <urn:resmud:thing:id:blaster> rml:face <urn:resmud:realm:id:grove:face:thing:id:blaster> .\n";

/// The words above, in the forge's own vocabulary: a thing that said them unexplained could not
/// be judged at all, and this is about one that can be.
const FACE_WORDS: &str = "\n<urn:resmud:term:name:face>\n    \
     a <http://www.w3.org/1999/02/22-rdf-syntax-ns#Property> .\n\
     <urn:resmud:term:name:in>\n    \
     a <http://www.w3.org/1999/02/22-rdf-syntax-ns#Property> .\n";

/// D-18: what she carries and what a room holds are said only by the face each realm computes
/// for a thing (`urn:resmud:realm:id:{realm}:face:thing:id:{thing}`), never by face words from
/// the thing's own atom: not a face it names as itself, and not words of its own about the face
/// the realm computes. So the blaster whose atom says such things reads, in the grove and at
/// home in the forge, exactly as the same blaster without them: the wand once, and the blaster
/// once.
#[test]
fn a_thing_that_names_its_own_face_shows_only_the_realms_face() {
    let lines = |faces_itself: bool, room: &str| {
        let h = Host::traveling(room, &["lamp", "blaster"], |base| {
            if faces_itself {
                append(base, "realm/forge/thing/blaster.ttl", BLASTER_FACES_ITSELF);
                append(base, "realm/forge/vocabulary.ttl", FACE_WORDS);
            }
        });
        let carried = inventory(&h);
        let look = h.play("source urn:resmud:look").unwrap();
        assert_eq!(
            h.play("sink urn:resmud:verb:name:drop blaster").unwrap(),
            "You drop the blaster."
        );
        let room = h
            .play(&format!("source urn:resmud:room:id:{room}:content:line"))
            .unwrap();
        (carried, look, room)
    };
    // The control: the grove's wand in the glade, and the blaster as it is at home.
    let (carried, _, room) = lines(false, "glade");
    assert_eq!(carried, GLADE);
    assert_eq!(
        room,
        "You see the wand. A wand of pale wood that throws searing light."
    );
    for at in ["glade", "smithy"] {
        assert_eq!(lines(true, at), lines(false, at), "{at}");
    }
}

/// A forge thing that is no weapon: tongs, which every realm admits.
const TONGS: &str = "@prefix rm:   <https://iriref.org/resmud/core#> .\n\
                     @prefix rdfs: <http://www.w3.org/2000/01/rdf-schema#> .\n\
                     <urn:resmud:thing:id:tongs> a rm:Item ;\n    \
                     rdfs:label \"tongs\" ;\n    \
                     rm:description \"Smith's tongs, black with soot.\" .\n";

/// One face entry for `rm:Item` in realm `realm`'s face, shown as `label` with `description`.
fn item_entry(realm: &str, label: &str, description: &str) -> String {
    format!(
        "\n<urn:resmud:realm:id:{realm}:face:entry:id:item>\n    \
         <urn:resmud:term:name:shows> <https://iriref.org/resmud/core#Item> ;\n    \
         <http://www.w3.org/2000/01/rdf-schema#label> \"{label}\" ;\n    \
         <https://iriref.org/resmud/core#description> \"{description}\" .\n"
    )
}

/// Append `turtle` to the copy of realm `realm`'s face.
fn add_to_face(base: &std::path::Path, realm: &str, turtle: &str) {
    let path = base.join(format!("realm/{realm}/face.ttl"));
    let mut face = std::fs::read_to_string(&path).unwrap();
    face.push_str(turtle);
    std::fs::write(path, face).unwrap();
}

/// The forge's tongs, in its directory and its world list, and an `rm:Item` entry in the first
/// realm's face and another in the grove's.
fn tongs_and_item_faces(base: &std::path::Path) {
    std::fs::write(base.join("realm/forge/thing/tongs.ttl"), TONGS).unwrap();
    let list = base.join("realm/forge/world.txt");
    let mut world = std::fs::read_to_string(&list).unwrap();
    world.push_str("urn:resmud:thing:id:tongs\n");
    std::fs::write(list, world).unwrap();
    add_to_face(
        base,
        "first",
        &item_entry(
            "first",
            "keepsake",
            "A keepsake from far away, its use forgotten here.",
        ),
    );
    add_to_face(
        base,
        "grove",
        &item_entry(
            "grove",
            "seed pod",
            "A dry seed pod that rattles when shaken.",
        ),
    );
}

/// The tongs as the first realm's default face shows an item from elsewhere.
const KEEPSAKE: &str = "You carry the keepsake. A keepsake from far away, its use forgotten here.";

/// PLAY-04 (D-02): no portal joins the forge and the first realm, and the forge's tongs, which
/// alice carries from the smithy through the grove into the garden, wear the first realm's
/// default face there: its entry for the most specific core class the tongs' closure there
/// gives them, never the grove's, though she came through the grove. The lamp, at home in the
/// garden, is shown as it is.
#[test]
fn a_thing_with_no_portal_between_its_home_and_the_realm_shown_in_wears_that_realms_default_face() {
    let h = Host::traveling("smithy", &["lamp", "tongs"], tongs_and_item_faces);
    assert_eq!(
        inventory(&h),
        "You carry the lamp. A brass lamp, dull with age. You carry the tongs. Smith's tongs, \
         black with soot."
    );
    assert_eq!(
        h.play("sink urn:resmud:verb:name:go north").unwrap(),
        "You go north, to the glade."
    );
    // In the grove both are from elsewhere, and both wear the grove's word for an item.
    assert_eq!(
        inventory(&h),
        "You carry the seed pod. A dry seed pod that rattles when shaken. You carry the seed \
         pod. A dry seed pod that rattles when shaken."
    );
    assert_eq!(
        h.play("sink urn:resmud:verb:name:go west").unwrap(),
        "You go west, to the garden."
    );
    let garden = format!("{KEEPSAKE} You carry the lamp. A brass lamp, dull with age.");
    assert_eq!(inventory(&h), garden);
    assert!(!inventory(&h).contains("seed pod"));
    assert_eq!(
        h.play("source urn:resmud:look:name:tongs").unwrap(),
        "A keepsake from far away, its use forgotten here."
    );
}

/// D-02, D-06: a face is computed from the thing's closure in the realm showing it and that
/// realm's face atom, never from another face. The tongs' face in the garden is the same,
/// byte for byte, whether alice carried them there through the grove or the world began with
/// her in the garden carrying them.
#[test]
fn a_face_is_never_computed_from_another_face() {
    let face = |h: &Host| {
        h.play("source urn:resmud:realm:id:first:face:thing:id:tongs")
            .unwrap()
    };
    let walked = Host::traveling("smithy", &["tongs"], tongs_and_item_faces);
    for bearing in ["north", "west"] {
        walked
            .play(&format!("sink urn:resmud:verb:name:go {bearing}"))
            .unwrap();
    }
    // In the grove it was the seed pod; that is nowhere in its face in the garden.
    let placed = Host::traveling("garden", &["tongs"], tongs_and_item_faces);
    assert_eq!(face(&walked), face(&placed));
    assert!(face(&walked).contains("\"keepsake\""), "{}", face(&walked));
    assert!(!face(&walked).contains("seed pod"), "{}", face(&walked));
    assert_eq!(inventory(&walked), KEEPSAKE);
    assert_eq!(inventory(&placed), KEEPSAKE);
}

/// D-06: customs read the closure, never a face. With a grove face that shows a ranged
/// weapon as a harmless feather, the blaster is a feather in the glade, and still stays behind
/// at the garden, said by the word she saw in the grove (Q10).
#[test]
fn customs_read_the_hub_never_a_face() {
    let h = Host::traveling("glade", &["lamp", "blaster"], |base| {
        std::fs::write(
            base.join("realm/grove/face.ttl"),
            "@prefix rm:   <https://iriref.org/resmud/core#> .\n\
             @prefix rml:  <urn:resmud:term:name:> .\n\
             @prefix rdfs: <http://www.w3.org/2000/01/rdf-schema#> .\n\
             <urn:resmud:realm:id:grove:face:entry:id:ranged-weapon>\n    \
             rml:shows rm:RangedWeapon ;\n    \
             rdfs:label \"feather\" ;\n    \
             rm:description \"A grey feather, soft as breath.\" .\n",
        )
        .unwrap();
    });
    assert_eq!(
        inventory(&h),
        "You carry the feather. A grey feather, soft as breath. You carry the lamp. A brass \
         lamp, dull with age."
    );
    let before = h.snapshot();
    assert_eq!(
        h.play("sink urn:resmud:verb:name:go west").unwrap(),
        "You go west, to the garden. The feather stays behind in the grove."
    );
    only_alice_changed(&before, &h.snapshot());
    assert_eq!(
        inventory(&h),
        "You carry the lamp. A brass lamp, dull with age."
    );
}

/// T-04-28: an entry that would show a thing without words a player can read is never used,
/// and the thing is shown as it is: an entry with no description, one with no label, and one
/// whose description is not text.
#[test]
fn a_face_entry_without_words_is_never_used() {
    for words in [
        "rdfs:label \"wand\"",
        "rm:description \"A wand of pale wood.\"",
        "rdfs:label \"wand\" ;\n    rm:description 42",
        "rdfs:label \"\" ;\n    rm:description \"A wand of pale wood.\"",
    ] {
        let h = Host::traveling("glade", &["lamp", "blaster"], |base| {
            std::fs::write(
                base.join("realm/grove/face.ttl"),
                format!(
                    "@prefix rm:   <https://iriref.org/resmud/core#> .\n\
                     @prefix rml:  <urn:resmud:term:name:> .\n\
                     @prefix rdfs: <http://www.w3.org/2000/01/rdf-schema#> .\n\
                     <urn:resmud:realm:id:grove:face:entry:id:ranged-weapon>\n    \
                     rml:shows rm:RangedWeapon ;\n    {words} .\n"
                ),
            )
            .unwrap();
        });
        assert_eq!(inventory(&h), BOTH, "{words}");
        assert_eq!(
            h.play("source urn:resmud:look:name:blaster").unwrap(),
            "A blaster of blued steel, warm to the touch, humming faintly.",
            "{words}"
        );
    }
}

/// T-04-29: a realm's face is legislation, not play. A verb whose plan writes the grove's face
/// is refused before anything is written, and a raw sink to the first realm's face is refused.
#[test]
fn a_realms_face_cannot_be_written_from_play() {
    let w = World::new();
    let original = w.file("face.ttl");
    w.publish(
        "deface",
        r#"(graph
  (prefix (rdfs "http://www.w3.org/2000/01/rdf-schema#"))
  ((iri "urn:resmud:realm:id:grove:face") rdfs:label "mine"))"#,
    );
    let refused = w.play("sink urn:resmud:verb:id:deface lamp");
    assert!(
        matches!(refused, Err(resmud::ikigai_core::Error::Denied(_))),
        "{refused:?}"
    );
    assert_eq!(
        said(&refused),
        "The verb deface would change the realm itself, and no verb may change the realm, its rules or its authors: that is legislation, not play."
    );
    let raw = w.play("sink urn:resmud:realm:id:first:face mine");
    assert!(raw.is_err(), "{raw:?}");
    said(&raw);
    assert_eq!(w.file("face.ttl"), original);
}
