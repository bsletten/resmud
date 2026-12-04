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

/// Two crossings by one traveler at once (D-08): from the glade, carrying the lamp, `go
/// west` (into the garden) and `go south` (into the smithy), released together, each round in
/// a fresh world. Each attempt judges the whole border from one read of her atom and writes
/// with `if-match`, so a crossing that lost the race is judged again from where the other put
/// her. Neither the garden nor the smithy has a way on that the other bearing names, so at
/// most one may answer success, she ends where it took her (or in the glade if neither did),
/// the other is refused in plain words, and no file but her atom changes.
#[test]
fn two_crossings_by_one_traveler_at_once_never_skip_a_border() {
    use futures::executor::block_on;
    use std::sync::{Arc, Barrier};
    let lines = [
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
    ];
    for round in 0..8 {
        let h = Host::traveling("glade", &["lamp"], |_| {});
        let alice = h.alice();
        let before = h.snapshot();
        let barrier = Arc::new(Barrier::new(lines.len()));
        let answers: Vec<_> = std::thread::scope(|s| {
            let handles: Vec<_> = lines
                .iter()
                .map(|(line, _, _)| {
                    let (barrier, kernel, cap) =
                        (Arc::clone(&barrier), Arc::clone(&h.kernel), &alice);
                    s.spawn(move || {
                        barrier.wait();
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
