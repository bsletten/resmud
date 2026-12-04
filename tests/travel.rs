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
         Exits: south.\n\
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
