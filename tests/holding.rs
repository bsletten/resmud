//! Where things are, when a realm keeps no atom for it (resmud#57).
//!
//! A room's contents (`content/{room}.ttl`) and what a character carries (`carries/{c}.ttl`)
//! are atoms of their own. A realm written by hand, or one from before those atoms existed,
//! can lack one. Two rules cover it, each where the other cannot:
//!
//! - a missing holding atom READS as empty, on that atom's own NotFound only, so the answer
//!   hangs from the atom's thread and the first write to it recomputes whatever read it;
//! - creating a room or a character CREATES its holding atom, and so does the first take or
//!   drop into one that has none, so a realm the game itself writes never depends on the
//!   fallback.

mod common;

use common::*;
use resmud::ikigai_core::{Error, Request, Verb};

/// The `first` realm with one of its files removed.
fn without(rel: &str) -> World {
    let w = World::new();
    std::fs::remove_file(w.path(rel)).unwrap();
    w
}

#[test]
fn a_room_with_no_contents_atom_reads_as_empty_and_the_first_drop_creates_it() {
    let w = without("content/garden.ttl");
    w.play("sink urn:resmud:verb:name:take lamp").unwrap();
    w.play("sink urn:resmud:verb:name:go east").unwrap();
    assert_eq!(
        w.play("source urn:resmud:look").unwrap(),
        "A small walled garden. Mint grows between the stones.\n\
         Nothing here can be taken.\n\
         Exits: east, west.\n\
         You carry the lamp. A brass lamp, dull with age."
    );
    let garden = || Request::new(Verb::Source, iri("urn:resmud:view:room:id:garden"));
    assert!(
        w.kernel
            .is_cached_in(&garden(), &w.alice(), &resmud::corridor("alice")),
        "the empty garden is cached, hanging from its contents atom's thread"
    );

    // Dropping the lamp here creates the garden's contents atom, and the write cuts the
    // thread the empty answer hung from: the garden recomputes and lists the lamp.
    assert_eq!(
        w.play("sink urn:resmud:verb:name:drop lamp").unwrap(),
        "You drop the lamp."
    );
    assert!(w.file("content/garden.ttl").contains("thing:id:lamp"));
    assert_eq!(
        w.play("source urn:resmud:look").unwrap(),
        "A small walled garden. Mint grows between the stones.\n\
         You see the lamp. A brass lamp, dull with age.\n\
         Exits: east, west.\n\
         You carry nothing."
    );
    assert_eq!(
        w.play("sink urn:resmud:verb:name:take lamp").unwrap(),
        "You take the lamp."
    );
    assert!(!w.file("content/garden.ttl").contains("thing:id:lamp"));
}

#[test]
fn taking_from_a_room_with_no_contents_atom_says_the_thing_is_not_here() {
    let w = without("content/garden.ttl");
    w.play("sink urn:resmud:verb:name:go east").unwrap();
    let refused = w.play("sink urn:resmud:verb:name:take lamp");
    match &refused {
        Err(Error::Conflict(said)) => assert_eq!(
            said,
            "the lamp is not here: look to see what is in the garden"
        ),
        other => panic!("expected a Conflict, got {other:?}"),
    }
    assert!(
        !w.root().join("content/garden.ttl").exists(),
        "a refused take writes nothing"
    );
}

#[test]
fn a_character_with_no_carries_atom_carries_nothing_and_the_first_take_creates_it() {
    let w = without("carries/alice.ttl");
    assert_eq!(
        w.play("source urn:resmud:look").unwrap(),
        "A warm kitchen. Bread is cooling on the sill.\n\
         You see the lamp. A brass lamp, dull with age.\n\
         Exits: east.\n\
         You carry nothing."
    );
    let refused = w.play("sink urn:resmud:verb:name:drop lamp");
    match &refused {
        Err(Error::Conflict(said)) => assert_eq!(
            said,
            "you do not carry the lamp: look to see what you carry"
        ),
        other => panic!("expected a Conflict, got {other:?}"),
    }
    assert_eq!(
        w.play("sink urn:resmud:verb:name:take lamp").unwrap(),
        "You take the lamp."
    );
    assert!(w.file("carries/alice.ttl").contains("thing:id:lamp"));
    assert!(!w.file("content/kitchen.ttl").contains("thing:id:lamp"));
    assert_eq!(
        w.play("source urn:resmud:look").unwrap(),
        "A warm kitchen. Bread is cooling on the sill.\n\
         Nothing here can be taken.\n\
         Exits: east.\n\
         You carry the lamp. A brass lamp, dull with age."
    );
}

#[test]
fn only_the_holding_atoms_own_absence_reads_as_empty() {
    let w = World::new();
    // A room the realm has no atom for is still not there: its text reads the room's own
    // atom, whose NotFound is not a holding atom's, and fails.
    let refused = w.play("source urn:resmud:view:room:id:cellar");
    assert!(
        is(&refused, |e| matches!(e, Error::NotFound(_))),
        "{refused:?}"
    );
    // A thing the realm has no atom for is not there either.
    let refused = w.play("source urn:resmud:thing:id:pebble:description");
    assert!(
        is(&refused, |e| matches!(e, Error::NotFound(_))),
        "{refused:?}"
    );
    // A reader who may read the rooms but not what they contain is refused, never told the
    // kitchen is empty: only the file's absence reads as empty.
    let rooms_only = resmud::ikigai_core::Capability::scoped([w.realm.fs_scope("read", "room")]);
    let refused = w.play_as(
        "source urn:resmud:room:id:kitchen:content",
        &rooms_only,
        resmud::ikigai_core::Scope::empty(),
    );
    assert!(
        is(&refused, |e| matches!(e, Error::Denied(_))),
        "{refused:?}"
    );
}

/// Give alice, as an author, the grant `tokens` (the game's write tokens, by kind).
fn grant(w: &World, kinds: &[&str]) {
    let tokens = kinds
        .iter()
        .map(|kind| format!("\"urn:cap:resmud:write:{kind}\""))
        .collect::<Vec<_>>()
        .join(" , ");
    std::fs::write(
        w.root().join("author/alice.ttl"),
        format!(
            "@prefix rml: <urn:resmud:term:name:> .\n\
             <urn:resmud:author:id:alice> rml:key <urn:resmud:author:id:alice:key> ;\n    \
             rml:grant {tokens} .\n"
        ),
    )
    .unwrap();
}

/// A verb that digs a new room, the cellar.
const DIG: &str = r#"(graph
  (prefix (rm "https://iriref.org/resmud/core#") (rms "https://iriref.org/resmud/space#")
          (rdfs "http://www.w3.org/2000/01/rdf-schema#"))
  ((iri "urn:resmud:room:id:cellar") a rms:Room)
  ((iri "urn:resmud:room:id:cellar") rdfs:label "cellar")
  ((iri "urn:resmud:room:id:cellar") rm:description "A cold cellar. Jars line the shelves."))"#;

#[test]
fn a_verb_that_creates_a_room_creates_its_contents_atom() {
    let w = World::new();
    grant(&w, &["thing", "room", "content"]);
    w.publish("dig", DIG);
    assert_eq!(w.play("sink urn:resmud:verb:id:dig").unwrap(), "You dig.");
    assert!(w.root().join("room/cellar.ttl").exists());
    assert!(
        w.root().join("content/cellar.ttl").exists(),
        "the new room has a contents atom of its own"
    );
    let world = w.file("world.txt");
    assert!(world.lines().any(|l| l == "urn:resmud:room:id:cellar"));
    assert!(world
        .lines()
        .any(|l| l == "urn:resmud:room:id:cellar:content"));
    assert_eq!(
        w.play("source urn:resmud:view:room:id:cellar").unwrap(),
        "A cold cellar. Jars line the shelves.\n\
         Nothing here can be taken.\n\
         There is no way out."
    );
}

#[test]
fn a_verb_that_creates_a_room_and_places_a_thing_there_writes_the_thing_into_its_contents() {
    let w = World::new();
    grant(&w, &["thing", "room", "content"]);
    // DIG without the `)` that closes its graph, and three more triples.
    let dig_and_stock = DIG.strip_suffix(')').unwrap().to_string()
        + r#"
  ((iri "urn:resmud:thing:id:jar") a rm:Item)
  ((iri "urn:resmud:thing:id:jar") rdfs:label "jar")
  ((iri "urn:resmud:thing:id:jar") rm:description "A jar of plum jam.")
  ((iri "urn:resmud:room:id:cellar") rms:contains (iri "urn:resmud:thing:id:jar")))"#;
    w.publish("dig-and-stock", &dig_and_stock);
    w.play("sink urn:resmud:verb:id:dig-and-stock").unwrap();
    assert!(w.file("content/cellar.ttl").contains("thing:id:jar"));
    assert_eq!(
        w.play("source urn:resmud:view:room:id:cellar").unwrap(),
        "A cold cellar. Jars line the shelves.\n\
         You see the jar. A jar of plum jam.\n\
         There is no way out."
    );
}

#[test]
fn a_verb_that_creates_a_character_creates_its_carries_atom() {
    let w = World::new();
    grant(&w, &["character", "carries"]);
    w.publish(
        "hire",
        r#"(graph
  (prefix (rm "https://iriref.org/resmud/core#") (rdfs "http://www.w3.org/2000/01/rdf-schema#"))
  ((iri "urn:resmud:character:id:bob") a rm:Character)
  ((iri "urn:resmud:character:id:bob") rdfs:label "Bob")
  ((iri "urn:resmud:character:id:bob") rm:description "A cook."))"#,
    );
    assert_eq!(w.play("sink urn:resmud:verb:id:hire").unwrap(), "You hire.");
    assert!(w.path("character/bob.ttl").exists());
    assert!(
        w.path("carries/bob.ttl").exists(),
        "the new character has a carries atom of its own"
    );
    assert!(w
        .file("world.txt")
        .lines()
        .any(|l| l == "urn:resmud:character:id:bob:carries"));
    assert_eq!(
        w.play("source urn:resmud:character:id:bob:inventory")
            .unwrap(),
        "You carry nothing."
    );
}

#[test]
fn a_verb_that_creates_a_character_can_place_it() {
    let w = World::new();
    // Characters and what they carry, but not rooms: a character's place is said by its own
    // atom, so hiring bob into the kitchen writes bob's atom and leaves the kitchen alone.
    grant(&w, &["character", "carries"]);
    let kitchen = w.file("room/kitchen.ttl");
    w.publish(
        "hire",
        r#"(graph
  (prefix (rm "https://iriref.org/resmud/core#") (rms "https://iriref.org/resmud/space#")
          (rdfs "http://www.w3.org/2000/01/rdf-schema#"))
  ((iri "urn:resmud:character:id:bob") a rm:Character)
  ((iri "urn:resmud:character:id:bob") rdfs:label "Bob")
  ((iri "urn:resmud:character:id:bob") rm:description "A cook.")
  ((iri "urn:resmud:room:id:kitchen") rms:contains (iri "urn:resmud:character:id:bob")))"#,
    );
    assert_eq!(w.play("sink urn:resmud:verb:id:hire").unwrap(), "You hire.");
    assert!(w
        .file("character/bob.ttl")
        .contains("urn:resmud:room:id:kitchen"));
    assert_eq!(
        w.file("room/kitchen.ttl"),
        kitchen,
        "the room itself is unchanged"
    );
    assert!(!w.file("content/kitchen.ttl").contains("bob"));
    assert_eq!(
        w.play("source urn:resmud:character:id:bob:place").unwrap(),
        "kitchen"
    );
    assert!(w
        .play("source urn:resmud:character:id:alice:sees")
        .unwrap()
        .lines()
        .any(|l| l == "urn:resmud:character:id:bob"));
}

#[test]
fn a_verb_that_places_a_character_replaces_where_it_was() {
    let w = World::new();
    grant(&w, &["character"]);
    let (kitchen, garden) = (w.file("room/kitchen.ttl"), w.file("room/garden.ttl"));
    w.publish(
        "summon",
        r#"(graph
  (prefix (rms "https://iriref.org/resmud/space#"))
  ((iri "urn:resmud:room:id:garden") rms:contains (iri "urn:resmud:character:id:alice")))"#,
    );
    assert_eq!(
        w.play("sink urn:resmud:verb:id:summon").unwrap(),
        "You summon."
    );
    let alice = w.file("character/alice.ttl");
    assert!(alice.contains("urn:resmud:room:id:garden"));
    assert!(
        !alice.contains("urn:resmud:room:id:kitchen"),
        "a character is in one room"
    );
    assert!(alice.contains("A traveler with ink on her fingers."));
    assert_eq!(w.file("room/kitchen.ttl"), kitchen);
    assert_eq!(w.file("room/garden.ttl"), garden);
    assert_eq!(
        w.play("source urn:resmud:character:id:alice:place")
            .unwrap(),
        "garden"
    );
}

#[test]
fn creating_a_room_needs_a_grant_for_its_contents_too() {
    let w = World::new();
    // Rooms, but not what a room contains: the new room's contents atom is a write the grant
    // does not cover, so the verb is refused before anything is written.
    grant(&w, &["thing", "room"]);
    w.publish("dig", DIG);
    let refused = w.play("sink urn:resmud:verb:id:dig");
    match &refused {
        Err(Error::Denied(said)) => {
            assert_eq!(
                said.message(),
                "the verb dig writes the cellar's contents, and it runs under no more than both \
                 alice's grant and yours, which together do not cover writing what a room \
                 contains"
            );
            // The runner's own refusal, not the kernel's capability floor: since ikigai-core
            // 0.4.0 a `Denial` carries the scopes a floor refusal lacked, and this one names
            // none, so a door logs no `needs=` for it.
            assert!(said.scopes().is_empty(), "{said:?}");
        }
        other => panic!("expected a Denied, got {other:?}"),
    }
    assert!(!w.root().join("room/cellar.ttl").exists());
    assert!(!w.root().join("content/cellar.ttl").exists());
    assert!(!w.file("world.txt").contains("cellar"));
}

/// A verb that puts the lamp in the garden: a placement, which a verb may make only of a thing
/// no one else holds.
const STASH: &str = r#"(graph
  (prefix (rms "https://iriref.org/resmud/space#"))
  ((iri "urn:resmud:room:id:garden") rms:contains (iri "urn:resmud:thing:id:lamp")))"#;

/// The refusal for a verb that would place a thing someone holds: it names the thing and the
/// verb, never who holds it, whom the player may not see.
const STASH_REFUSED: &str = "The lamp is already somewhere else, so the verb stash does not run.";

/// The atoms of where things are, as they are now.
fn holdings(w: &World) -> [String; 3] {
    [
        w.file("content/kitchen.ttl"),
        w.file("content/garden.ttl"),
        w.file("carries/alice.ttl"),
    ]
}

#[test]
fn a_verb_cannot_place_a_thing_that_is_already_in_a_room() {
    let w = World::new();
    w.publish("stash", STASH);
    let before = holdings(&w);
    let refused = w.play("sink urn:resmud:verb:id:stash");
    assert!(
        is(&refused, |e| matches!(e, Error::Conflict(_))),
        "{refused:?}"
    );
    let said = resmud::refusal(refused.as_ref().unwrap_err());
    assert!(resmud::is_plain(&said), "{said}");
    assert_eq!(said, STASH_REFUSED);
    assert_eq!(holdings(&w), before, "a refused verb writes nothing");
}

#[test]
fn a_verb_cannot_place_a_thing_someone_carries() {
    let w = World::new();
    w.publish("stash", STASH);
    assert_eq!(
        w.play("sink urn:resmud:verb:name:take lamp").unwrap(),
        "You take the lamp."
    );
    let before = holdings(&w);
    let refused = w.play("sink urn:resmud:verb:id:stash");
    assert!(
        is(&refused, |e| matches!(e, Error::Conflict(_))),
        "{refused:?}"
    );
    let said = resmud::refusal(refused.as_ref().unwrap_err());
    assert!(resmud::is_plain(&said), "{said}");
    assert_eq!(said, STASH_REFUSED);
    // Who holds it, and where, is not the player's to learn from a refusal.
    assert!(!said.contains("alice"), "{said}");
    assert!(!said.contains("kitchen"), "{said}");
    assert_eq!(holdings(&w), before, "a refused verb writes nothing");
}

#[test]
fn a_verb_can_place_a_thing_where_it_already_is() {
    let w = World::new();
    w.publish(
        "settle",
        r#"(graph
  (prefix (rms "https://iriref.org/resmud/space#"))
  ((iri "urn:resmud:room:id:kitchen") rms:contains (iri "urn:resmud:thing:id:lamp")))"#,
    );
    let garden = w.file("content/garden.ttl");
    assert_eq!(
        w.play("sink urn:resmud:verb:id:settle").unwrap(),
        "You settle."
    );
    // Not a second holding: the kitchen already lists the lamp, and lists it once.
    assert_eq!(
        w.file("content/kitchen.ttl")
            .matches("urn:resmud:thing:id:lamp")
            .count(),
        1
    );
    assert_eq!(w.file("content/garden.ttl"), garden);
    assert!(!w
        .file("carries/alice.ttl")
        .contains("urn:resmud:thing:id:lamp"));
}

#[test]
fn a_character_a_verb_creates_is_written_outside_every_realm() {
    // A character belongs to no realm (travel decision 1), so the atoms a verb creates for
    // one are written beside `realm/`, never under the realm's own directory.
    let w = World::new();
    grant(&w, &["character", "carries"]);
    w.publish(
        "hire",
        r#"(graph
  (prefix (rm "https://iriref.org/resmud/core#") (rdfs "http://www.w3.org/2000/01/rdf-schema#"))
  ((iri "urn:resmud:character:id:bob") a rm:Character)
  ((iri "urn:resmud:character:id:bob") rdfs:label "Bob")
  ((iri "urn:resmud:character:id:bob") rm:description "A cook."))"#,
    );
    assert_eq!(w.play("sink urn:resmud:verb:id:hire").unwrap(), "You hire.");
    assert!(w.base().join("character/bob.ttl").exists());
    assert!(w.base().join("carries/bob.ttl").exists());
    assert!(!w.root().join("character/bob.ttl").exists());
    assert!(!w.root().join("carries/bob.ttl").exists());
}

/// A verb that puts one thing it is run on in two rooms at once.
const SCATTER: &str = r#"(graph
  (prefix (rms "https://iriref.org/resmud/space#"))
  ((iri "urn:resmud:room:id:kitchen") rms:contains (iri "urn:resmud:argument:name:target"))
  ((iri "urn:resmud:room:id:garden") rms:contains (iri "urn:resmud:argument:name:target")))"#;

#[test]
fn a_verb_cannot_place_one_thing_in_two_places() {
    let w = World::new();
    // A pebble no one holds yet, so nothing but the plan itself places it.
    std::fs::write(
        w.root().join("thing/pebble.ttl"),
        "@prefix rm: <https://iriref.org/resmud/core#> .\n\
         @prefix rdfs: <http://www.w3.org/2000/01/rdf-schema#> .\n\
         <urn:resmud:thing:id:pebble> a rm:Item ; rdfs:label \"pebble\" ;\n    \
         rm:description \"A smooth grey pebble.\" .\n",
    )
    .unwrap();
    w.publish("scatter", SCATTER);
    let before = holdings(&w);
    let refused = w.play("sink urn:resmud:verb:id:scatter pebble");
    assert!(
        is(&refused, |e| matches!(e, Error::Conflict(_))),
        "{refused:?}"
    );
    let said = resmud::refusal(refused.as_ref().unwrap_err());
    assert!(resmud::is_plain(&said), "{said}");
    assert_eq!(
        said,
        "The verb scatter would put the pebble in two places, so it does not run."
    );
    assert_eq!(holdings(&w), before, "a refused verb writes nothing");
}

#[test]
fn a_verb_that_creates_a_thing_cannot_place_it_twice() {
    let w = World::new();
    w.publish(
        "forge-twice",
        r#"(graph
  (prefix (rm "https://iriref.org/resmud/core#") (rms "https://iriref.org/resmud/space#")
          (rdfs "http://www.w3.org/2000/01/rdf-schema#"))
  ((iri "urn:resmud:thing:id:coin") a rm:Item)
  ((iri "urn:resmud:thing:id:coin") rdfs:label "coin")
  ((iri "urn:resmud:thing:id:coin") rm:description "A bent copper coin.")
  ((iri "urn:resmud:room:id:kitchen") rms:contains (iri "urn:resmud:thing:id:coin"))
  ((iri "urn:resmud:room:id:garden") rms:contains (iri "urn:resmud:thing:id:coin")))"#,
    );
    let before = holdings(&w);
    let refused = w.play("sink urn:resmud:verb:id:forge-twice");
    let said = resmud::refusal(refused.as_ref().unwrap_err());
    assert_eq!(
        said,
        "The verb forge-twice would put the coin in two places, so it does not run."
    );
    assert_eq!(holdings(&w), before, "a refused verb writes nothing");
    assert!(!w.root().join("thing/coin.ttl").exists());
}

#[test]
fn a_verb_cannot_place_a_thing_a_character_the_world_does_not_list_carries() {
    let w = World::new();
    // Bob, written by hand: his atoms are there, but the world's list does not name them.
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
    assert!(!w.file("world.txt").contains("bob"));
    let bob = resmud::player(&w.realm, "bob");
    assert_eq!(
        w.play_as(
            "sink urn:resmud:verb:name:take lamp",
            &bob,
            resmud::corridor("bob")
        )
        .unwrap(),
        "You take the lamp."
    );
    w.publish("stash", STASH);
    let garden = w.file("content/garden.ttl");
    let refused = w.play("sink urn:resmud:verb:id:stash");
    let said = resmud::refusal(refused.as_ref().unwrap_err());
    assert_eq!(said, STASH_REFUSED);
    assert_eq!(w.file("content/garden.ttl"), garden);
    assert!(w
        .file("carries/bob.ttl")
        .contains("urn:resmud:thing:id:lamp"));
}

/// What a room says is there is what `take` picks up from it, whatever class the thing's own
/// atom says it is. The forge's blaster says only that it is an energy lance, in the forge's
/// words, and a dropped one used to vanish from the room's text while `take` still found it.
#[test]
fn a_dropped_thing_is_in_the_rooms_text_whatever_its_atom_calls_it() {
    let host = Host::prepared(&["forge", "grove"], |base| {
        let place = |rel: &str, from: &str, to: &str| {
            let said = std::fs::read_to_string(base.join(rel)).unwrap();
            assert!(said.contains(from), "{rel}: {said}");
            std::fs::write(base.join(rel), said.replace(from, to)).unwrap();
        };
        place("character/alice.ttl", "room:id:kitchen", "room:id:smithy");
        let carries = base.join("carries/alice.ttl");
        let mut said = std::fs::read_to_string(&carries).unwrap();
        said.push_str(
            "<urn:resmud:character:id:alice> rm:carries <urn:resmud:thing:id:blaster> .\n",
        );
        std::fs::write(carries, said).unwrap();
    })
    .unwrap();
    assert!(!host
        .file("realm/forge/thing/blaster.ttl")
        .contains("rm:Item"));
    let line = "source urn:resmud:room:id:smithy:content:line";
    let blaster = "the blaster. A blaster of blued steel, warm to the touch, humming faintly.";
    assert_eq!(host.play(line).unwrap(), "Nothing here can be taken.");

    host.play("sink urn:resmud:verb:name:drop blaster").unwrap();
    assert_eq!(host.play(line).unwrap(), format!("You see {blaster}"));
    let look = host.play("source urn:resmud:look").unwrap();
    assert!(look.contains(&format!("You see {blaster}")), "{look}");
    assert!(!look.contains("Nothing here can be taken"), "{look}");

    host.play("sink urn:resmud:verb:name:take blaster").unwrap();
    assert_eq!(host.play(line).unwrap(), "Nothing here can be taken.");
    let look = host.play("source urn:resmud:look").unwrap();
    assert!(look.contains(&format!("You carry {blaster}")), "{look}");
}

/// Only things: a character or a room a contents atom names is not something to take, so the
/// room's text does not offer it, even when that atom also says its label and description.
#[test]
fn a_rooms_text_offers_only_things_to_take() {
    let w = World::new();
    std::fs::write(
        w.path("content/kitchen.ttl"),
        "@prefix rm: <https://iriref.org/resmud/core#> .\n\
         @prefix rms: <https://iriref.org/resmud/space#> .\n\
         @prefix rdfs: <http://www.w3.org/2000/01/rdf-schema#> .\n\
         <urn:resmud:room:id:kitchen> rms:contains <urn:resmud:character:id:alice> .\n\
         <urn:resmud:character:id:alice> a rm:Character ; rdfs:label \"Alice\" ;\n    \
         rm:description \"A traveler.\" .\n",
    )
    .unwrap();
    assert_eq!(
        w.play("source urn:resmud:room:id:kitchen:content:line")
            .unwrap(),
        "Nothing here can be taken."
    );
}

/// The `first` realm, where the kitchen's contents and what alice carries each also list
/// `thing`.
fn also_listing(thing: &str) -> World {
    let w = World::new();
    for (rel, held) in [
        (
            "content/kitchen.ttl",
            "<urn:resmud:room:id:kitchen> <https://iriref.org/resmud/space#contains>",
        ),
        (
            "carries/alice.ttl",
            "<urn:resmud:character:id:alice> <https://iriref.org/resmud/core#carries>",
        ),
    ] {
        let atom = w.file(rel) + &format!("\n{held} <urn:resmud:thing:id:{thing}> .\n");
        std::fs::write(w.path(rel), atom).unwrap();
    }
    w
}

/// A list can name a thing that has no file: written by hand, or its file since removed. That
/// thing is not there, and hides nothing else: the look and the inventory leave it out and say
/// the rest, and a take, a drop and a look at its name refuse it.
#[test]
fn a_listed_thing_with_no_file_is_left_out_and_the_rest_is_shown() {
    let plain = World::new().play("source urn:resmud:look").unwrap();
    assert!(plain.contains("You see the lamp."), "{plain}");
    let w = also_listing("ghost");
    // Twice: worked out, and then as it was kept.
    for _ in 0..2 {
        assert_eq!(w.play("source urn:resmud:look").unwrap(), plain);
        assert_eq!(
            w.play("source urn:resmud:character:id:alice:inventory")
                .unwrap(),
            "You carry nothing."
        );
    }
    for line in [
        "source urn:resmud:look:name:ghost",
        "sink urn:resmud:verb:name:take ghost",
        "sink urn:resmud:verb:name:drop ghost",
    ] {
        let refused = w.play(line).expect_err(line);
        println!("{line}: {}", resmud::refusal(&refused));
        assert!(resmud::is_plain(&resmud::refusal(&refused)), "{refused:?}");
    }
    // What is there still moves.
    w.play("sink urn:resmud:verb:name:take lamp").unwrap();
    assert_eq!(
        w.play("source urn:resmud:character:id:alice:inventory")
            .unwrap(),
        "You carry the lamp. A brass lamp, dull with age."
    );
}

/// A thing left out for want of a file is there as soon as a verb makes it: the look and the
/// inventory were kept, and the write that creates the file makes both be worked out again.
#[test]
fn a_listed_thing_is_shown_once_its_file_is_made() {
    let w = also_listing("ghost");
    let before = w.play("source urn:resmud:look").unwrap();
    assert!(!before.contains("ghost"), "{before}");
    w.publish(
        "haunt",
        r#"(graph
  (prefix (rm "https://iriref.org/resmud/core#") (rdfs "http://www.w3.org/2000/01/rdf-schema#"))
  ((iri "urn:resmud:thing:id:ghost") a rm:Item)
  ((iri "urn:resmud:thing:id:ghost") rdfs:label "ghost")
  ((iri "urn:resmud:thing:id:ghost") rm:description "A pale ghost."))"#,
    );
    w.play("sink urn:resmud:verb:id:haunt lamp").unwrap();
    assert!(w.file("thing/ghost.ttl").contains("ghost"));
    let look = w.play("source urn:resmud:look").unwrap();
    assert!(look.contains("You see the ghost. A pale ghost."), "{look}");
    assert!(
        look.contains("You carry the ghost. A pale ghost."),
        "{look}"
    );
}
