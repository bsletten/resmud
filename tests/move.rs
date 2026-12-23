//! A take or a drop writes two atoms, the one the thing leaves and the one it joins, and files
//! have no transaction. These tests pin what that costs: a failure between the two writes
//! leaves the thing in BOTH places (never in neither) and says so, and two players taking one
//! thing at once end with exactly one of them holding it.

mod common;

use std::sync::{Arc, Barrier};

use common::*;
use futures::executor::block_on;
use resmud::ikigai_core::{Capability, Error};

/// Whether the realm file `rel` lists the lamp.
fn lists_lamp(w: &World, rel: &str) -> bool {
    w.file(rel).contains("urn:resmud:thing:id:lamp")
}

#[test]
fn a_failure_between_the_two_writes_leaves_the_thing_in_both_places_and_says_so() {
    let w = World::new();
    // Alice's capability, less writing the rooms' contents: the first write of a take (what
    // she carries) succeeds, and the second (taking the lamp out of the kitchen) fails.
    let contents = w.realm.fs_scope("write", "content");
    let half = Capability::scoped(
        w.alice()
            .scopes()
            .unwrap()
            .iter()
            .filter(|s| **s != contents)
            .cloned(),
    );
    let refused = w.play_as(
        "sink urn:resmud:verb:name:take lamp",
        &half,
        resmud::corridor("alice"),
    );
    match &refused {
        Err(Error::Conflict(said)) => {
            assert!(resmud::is_plain(said), "{said}");
            assert_eq!(
                resmud::refusal(refused.as_ref().unwrap_err()),
                "The move did not finish: the lamp is in two places now, with you and in the \
                 kitchen; drop it to put it right."
            );
        }
        other => panic!("expected the unfinished move to be told, got {other:?}"),
    }
    // Listed twice, never nowhere: the destination was written first.
    assert!(lists_lamp(&w, "carries/alice.ttl"), "alice carries it");
    assert!(
        lists_lamp(&w, "content/kitchen.ttl"),
        "the kitchen still lists it"
    );
    assert_eq!(
        w.play("source urn:resmud:look").unwrap(),
        "A warm kitchen. Bread is cooling on the sill.\n\
         You see the lamp. A brass lamp, dull with age.\n\
         Exits: east.\n\
         You carry the lamp. A brass lamp, dull with age."
    );
    // And the word the refusal names puts it right.
    assert_eq!(
        w.play("sink urn:resmud:verb:name:drop lamp").unwrap(),
        "You drop the lamp."
    );
    assert!(!lists_lamp(&w, "carries/alice.ttl"));
    assert!(lists_lamp(&w, "content/kitchen.ttl"));
}

#[test]
fn a_destination_that_cannot_be_written_moves_nothing() {
    let w = World::new();
    // Less writing what characters carry: the FIRST write fails, so nothing was written.
    let carried = w.realm.base_scope("write", "carries");
    let cap = Capability::scoped(
        w.alice()
            .scopes()
            .unwrap()
            .iter()
            .filter(|s| **s != carried)
            .cloned(),
    );
    let (kitchen, mine) = (w.file("content/kitchen.ttl"), w.file("carries/alice.ttl"));
    let refused = w.play_as(
        "sink urn:resmud:verb:name:take lamp",
        &cap,
        resmud::corridor("alice"),
    );
    assert!(refused.is_err(), "{refused:?}");
    assert_eq!(w.file("content/kitchen.ttl"), kitchen);
    assert_eq!(w.file("carries/alice.ttl"), mine);
}

#[test]
fn two_players_taking_one_thing_at_once_leave_exactly_one_holding_it() {
    let w = World::new();
    // A second player, bob, in the kitchen with alice.
    std::fs::write(
        w.path("character/bob.ttl"),
        "@prefix rm: <https://iriref.org/resmud/core#> .\n\
         @prefix rms: <https://iriref.org/resmud/space#> .\n\
         @prefix rdfs: <http://www.w3.org/2000/01/rdf-schema#> .\n\
         <urn:resmud:character:id:bob> a rm:Character ; rdfs:label \"Bob\" ;\n    \
         rm:description \"A cook.\" .\n\
         <urn:resmud:room:id:kitchen> rms:contains <urn:resmud:character:id:bob> .\n",
    )
    .unwrap();
    std::fs::write(
        w.path("carries/bob.ttl"),
        "@prefix rm: <https://iriref.org/resmud/core#> .\n",
    )
    .unwrap();
    let players = [
        ("alice", w.alice()),
        ("bob", resmud::player(&w.realm, "bob")),
    ];
    for round in 0..12 {
        let barrier = Arc::new(Barrier::new(players.len()));
        let answers: Vec<_> = std::thread::scope(|s| {
            let handles: Vec<_> = players
                .iter()
                .map(|(who, cap)| {
                    let (barrier, kernel) = (Arc::clone(&barrier), Arc::clone(&w.kernel));
                    s.spawn(move || {
                        barrier.wait();
                        let answer = block_on(kernel.issue_in(
                            repl("sink urn:resmud:verb:name:take lamp"),
                            cap,
                            resmud::corridor(who),
                        ));
                        (*who, answer)
                    })
                })
                .collect();
            handles.into_iter().map(|h| h.join().unwrap()).collect()
        });
        let winners: Vec<_> = answers
            .iter()
            .filter(|(_, answer)| answer.is_ok())
            .map(|(who, _)| *who)
            .collect();
        assert_eq!(winners.len(), 1, "round {round}: {answers:?}");
        for (who, answer) in &answers {
            if let Err(e) = answer {
                // The loser is refused in plain words, and holds nothing.
                assert!(
                    matches!(e, Error::Conflict(_)),
                    "round {round}: {who}: {e:?}"
                );
                assert!(resmud::is_plain(&resmud::refusal(e)), "{e:?}");
                assert!(
                    !lists_lamp(&w, &format!("carries/{who}.ttl")),
                    "round {round}"
                );
            }
        }
        let winner = winners[0];
        assert!(
            lists_lamp(&w, &format!("carries/{winner}.ttl")),
            "round {round}"
        );
        assert!(!lists_lamp(&w, "content/kitchen.ttl"), "round {round}");
        // The winner puts it back for the next round.
        let cap = &players.iter().find(|(who, _)| *who == winner).unwrap().1;
        w.play_as(
            "sink urn:resmud:verb:name:drop lamp",
            cap,
            resmud::corridor(winner),
        )
        .unwrap();
        assert!(lists_lamp(&w, "content/kitchen.ttl"), "round {round}");
    }
}

/// Write a character `who` into the kitchen with nothing carried, as the race above writes bob.
fn cook(w: &World, who: &str) {
    std::fs::write(
        w.path(&format!("character/{who}.ttl")),
        format!(
            "@prefix rm: <https://iriref.org/resmud/core#> .\n\
             @prefix rms: <https://iriref.org/resmud/space#> .\n\
             @prefix rdfs: <http://www.w3.org/2000/01/rdf-schema#> .\n\
             <urn:resmud:character:id:{who}> a rm:Character ; rdfs:label \"{who}\" ;\n    \
             rm:description \"A cook.\" .\n\
             <urn:resmud:room:id:kitchen> rms:contains <urn:resmud:character:id:{who}> .\n"
        ),
    )
    .unwrap();
    std::fs::write(
        w.path(&format!("carries/{who}.ttl")),
        "@prefix rm: <https://iriref.org/resmud/core#> .\n",
    )
    .unwrap();
}

/// The race above, heavier: four players reach for the lamp at once, many rounds over. A round
/// that goes wrong says everything it saw: every player's answer, refusals in the words a
/// player reads, and which carries atoms list the lamp (bsletten/resmud#19).
#[test]
fn many_players_taking_one_thing_at_once_never_leave_a_loser_holding_it() {
    let w = World::new();
    for who in ["bob", "carol", "dave"] {
        cook(&w, who);
    }
    let players = [
        ("alice", w.alice()),
        ("bob", resmud::player(&w.realm, "bob")),
        ("carol", resmud::player(&w.realm, "carol")),
        ("dave", resmud::player(&w.realm, "dave")),
    ];
    for round in 0..32 {
        let barrier = Arc::new(Barrier::new(players.len()));
        let answers: Vec<_> = std::thread::scope(|s| {
            let handles: Vec<_> = players
                .iter()
                .map(|(who, cap)| {
                    let (barrier, kernel) = (Arc::clone(&barrier), Arc::clone(&w.kernel));
                    s.spawn(move || {
                        barrier.wait();
                        let answer = block_on(kernel.issue_in(
                            repl("sink urn:resmud:verb:name:take lamp"),
                            cap,
                            resmud::corridor(who),
                        ));
                        (*who, answer)
                    })
                })
                .collect();
            handles.into_iter().map(|h| h.join().unwrap()).collect()
        });
        let winners: Vec<_> = answers
            .iter()
            .filter(|(_, answer)| answer.is_ok())
            .map(|(who, _)| *who)
            .collect();
        let holding: Vec<_> = players
            .iter()
            .map(|(who, _)| *who)
            .filter(|who| lists_lamp(&w, &format!("carries/{who}.ttl")))
            .collect();
        let in_kitchen = lists_lamp(&w, "content/kitchen.ttl");
        let report = || {
            let said: Vec<_> = answers
                .iter()
                .map(|(who, answer)| match answer {
                    Ok(_) => format!("{who}: took it"),
                    Err(e) => format!("{who}: {e:?}, read as \"{}\"", resmud::refusal(e)),
                })
                .collect();
            format!(
                "round {round}\n  {}\n  carries listing the lamp: {holding:?}\n  \
                 the kitchen lists it: {in_kitchen}",
                said.join("\n  ")
            )
        };
        assert_eq!(winners.len(), 1, "{}", report());
        for (who, answer) in &answers {
            if let Err(e) = answer {
                assert!(matches!(e, Error::Conflict(_)), "{}", report());
                assert!(resmud::is_plain(&resmud::refusal(e)), "{}", report());
                assert!(!holding.contains(who), "{}", report());
            }
        }
        let winner = winners[0];
        assert_eq!(holding, [winner], "{}", report());
        assert!(!in_kitchen, "{}", report());
        let cap = &players.iter().find(|(who, _)| *who == winner).unwrap().1;
        w.play_as(
            "sink urn:resmud:verb:name:drop lamp",
            cap,
            resmud::corridor(winner),
        )
        .unwrap();
        assert!(lists_lamp(&w, "content/kitchen.ttl"), "round {round}");
    }
}

#[test]
fn a_verb_placing_a_thing_while_a_player_takes_one_loses_neither_write() {
    let w = World::new();
    let alice = w.alice();
    for round in 0..12 {
        // A verb that places a pebble in the kitchen rewrites the kitchen's contents, the
        // atom a take of the lamp rewrites too (resmud#62). A pebble of its own each round,
        // so each round's placement is a new one.
        let pebble = format!("urn:resmud:thing:id:pebble-{round}");
        w.publish(
            &format!("conjure-{round}"),
            &format!(
                r#"(graph
  (prefix (rm "https://iriref.org/resmud/core#") (rms "https://iriref.org/resmud/space#")
          (rdfs "http://www.w3.org/2000/01/rdf-schema#"))
  ((iri "{pebble}") a rm:Item)
  ((iri "{pebble}") rdfs:label "pebble")
  ((iri "{pebble}") rm:description "A smooth grey pebble.")
  ((iri "urn:resmud:room:id:kitchen") rms:contains (iri "{pebble}")))"#
            ),
        );
        let lines = [
            format!("sink urn:resmud:verb:id:conjure-{round}"),
            "sink urn:resmud:verb:name:take lamp".to_string(),
        ];
        let barrier = Arc::new(Barrier::new(lines.len()));
        let answers: Vec<_> = std::thread::scope(|s| {
            let handles: Vec<_> = lines
                .iter()
                .map(|line| {
                    let (barrier, kernel, cap) =
                        (Arc::clone(&barrier), Arc::clone(&w.kernel), &alice);
                    s.spawn(move || {
                        barrier.wait();
                        block_on(kernel.issue_in(repl(line), cap, resmud::corridor("alice")))
                    })
                })
                .collect();
            handles.into_iter().map(|h| h.join().unwrap()).collect()
        });
        // Each one succeeds, or is refused with a Conflict in plain words.
        for answer in &answers {
            if let Err(e) = answer {
                assert!(
                    matches!(e, Error::Conflict(_)),
                    "round {round}: {answers:?}"
                );
                assert!(resmud::is_plain(&resmud::refusal(e)), "{e:?}");
            }
        }
        // And neither write is lost.
        let kitchen = w.file("content/kitchen.ttl");
        if answers[0].is_ok() {
            assert!(
                kitchen.contains(&format!("<{pebble}>")),
                "round {round}: the verb's placement was lost: {kitchen}"
            );
        }
        if answers[1].is_ok() {
            assert!(lists_lamp(&w, "carries/alice.ttl"), "round {round}");
            assert!(
                !lists_lamp(&w, "content/kitchen.ttl"),
                "round {round}: the take's removal was lost, the lamp is in two places: \
                 {kitchen}"
            );
            w.play("sink urn:resmud:verb:name:drop lamp").unwrap();
        }
        // The next round starts with the lamp in the kitchen.
        assert!(lists_lamp(&w, "content/kitchen.ttl"), "round {round}");
        assert!(!lists_lamp(&w, "carries/alice.ttl"), "round {round}");
    }
}

/// One player sending the same move twice at once (CR-01 of the phase 3 review): both reach
/// for the lamp, so the second `put` finds it already listed and adds nothing. Whatever each
/// is told, the lamp ends in exactly one place, never nowhere, and a refusal is a plain
/// Conflict. Then both drop it at once, and the same holds the other way.
#[test]
fn one_player_moving_one_thing_twice_at_once_never_loses_it() {
    let w = World::new();
    let alice = w.alice();
    let both = |line: &'static str| -> Vec<_> {
        let barrier = Arc::new(Barrier::new(2));
        std::thread::scope(|s| {
            let handles: Vec<_> = (0..2)
                .map(|_| {
                    let (barrier, kernel, cap) =
                        (Arc::clone(&barrier), Arc::clone(&w.kernel), &alice);
                    s.spawn(move || {
                        barrier.wait();
                        block_on(kernel.issue_in(repl(line), cap, resmud::corridor("alice")))
                    })
                })
                .collect();
            handles.into_iter().map(|h| h.join().unwrap()).collect()
        })
    };
    for round in 0..32 {
        for (line, mine, kitchen) in [
            ("sink urn:resmud:verb:name:take lamp", true, false),
            ("sink urn:resmud:verb:name:drop lamp", false, true),
        ] {
            let answers = both(line);
            let said: Vec<_> = answers
                .iter()
                .map(|answer| match answer {
                    Ok(rep) => String::from_utf8_lossy(&rep.bytes).into_owned(),
                    Err(e) => format!("{e:?}"),
                })
                .collect();
            let report = format!(
                "round {round}, {line}: {said:?}\n  alice carries it: {}\n  the kitchen \
                 lists it: {}",
                lists_lamp(&w, "carries/alice.ttl"),
                lists_lamp(&w, "content/kitchen.ttl")
            );
            assert!(answers.iter().any(Result::is_ok), "{report}");
            for answer in &answers {
                if let Err(e) = answer {
                    assert!(matches!(e, Error::Conflict(_)), "{report}");
                    assert!(resmud::is_plain(&resmud::refusal(e)), "{report}");
                }
            }
            assert_eq!(lists_lamp(&w, "carries/alice.ttl"), mine, "{report}");
            assert_eq!(lists_lamp(&w, "content/kitchen.ttl"), kitchen, "{report}");
        }
    }
}

/// `go` and the character's own player's verb rewriting her description, released together,
/// round after round (D-08). Both rewrite her one atom, `character/alice.ttl`: `go` her
/// place, the verb her description. Each writes with `if-match` the version it read, so
/// whenever both answer success her atom holds both the new place and the new description;
/// a refusal is plain. One realm: verbs do not run in a host of several.
#[test]
fn a_go_and_a_verb_on_one_character_at_once_lose_neither() {
    let w = World::new();
    // Her author's grant covers rewriting a character, as the runner's own tests grant it.
    std::fs::write(
        w.root().join("author/alice.ttl"),
        "@prefix rml: <urn:resmud:term:name:> .\n\
         <urn:resmud:author:id:alice> rml:key <urn:resmud:author:id:alice:key> ;\n    \
         rml:grant \"urn:cap:resmud:write:thing\" , \"urn:cap:resmud:write:character\" .\n",
    )
    .unwrap();
    let alice = w.alice();
    for round in 0..12 {
        let description = format!("A traveler with ink on her fingers, round {round}.");
        w.publish(
            &format!("describe-{round}"),
            &format!(
                r#"(graph
  (prefix (rm "https://iriref.org/resmud/core#"))
  ((iri "urn:resmud:character:id:alice") rm:description "{description}"))"#
            ),
        );
        let here = w
            .play("source urn:resmud:character:id:alice:place")
            .unwrap();
        let (bearing, there) = match here.as_str() {
            "kitchen" => ("east", "garden"),
            _ => ("west", "kitchen"),
        };
        let lines = [
            format!("sink urn:resmud:verb:name:go {bearing}"),
            format!("sink urn:resmud:verb:id:describe-{round}"),
        ];
        let barrier = Arc::new(Barrier::new(lines.len()));
        let answers: Vec<_> = std::thread::scope(|s| {
            let handles: Vec<_> = lines
                .iter()
                .map(|line| {
                    let (barrier, kernel, cap) =
                        (Arc::clone(&barrier), Arc::clone(&w.kernel), &alice);
                    s.spawn(move || {
                        barrier.wait();
                        block_on(kernel.issue_in(repl(line), cap, resmud::corridor("alice")))
                    })
                })
                .collect();
            handles.into_iter().map(|h| h.join().unwrap()).collect()
        });
        let atom = w.file("character/alice.ttl");
        let report = format!("round {round}: {answers:?}\n  her atom: {atom}");
        for answer in &answers {
            if let Err(e) = answer {
                assert!(matches!(e, Error::Conflict(_)), "{report}");
                assert!(resmud::is_plain(&resmud::refusal(e)), "{report}");
            }
        }
        let place = w
            .play("source urn:resmud:character:id:alice:place")
            .unwrap();
        if answers[0].is_ok() {
            assert_eq!(place, there, "the go was lost: {report}");
        }
        if answers[1].is_ok() {
            assert!(
                atom.contains(&description),
                "the verb's description was lost: {report}"
            );
        }
    }
}
