//! Every refusal in the design's table, and the ones its edges add, each on its own: the
//! error is part of the contract, and a refused request writes nothing. Each test pins the
//! exact sentence a player reads (`resmud::refusal` of the error, what a door shows), so a
//! refusal stays plain words: no IRI, no angle brackets, no backticks.

mod common;

use common::*;
use resmud::ikigai_core::{Capability, Error, Scope};

fn conflict(e: &Error) -> bool {
    matches!(e, Error::Conflict(_))
}
fn invalid(e: &Error) -> bool {
    matches!(e, Error::InvalidArgument { .. })
}
fn denied(e: &Error) -> bool {
    matches!(e, Error::Denied(_))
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

// ---- go, take, drop ---------------------------------------------------------------------

#[test]
fn go_where_there_is_no_exit_is_a_conflict() {
    let w = World::new();
    let alice = w.file("character/alice.ttl");
    let refused = w.play("sink urn:resmud:verb:name:go north");
    assert!(is(&refused, conflict), "{refused:?}");
    assert_eq!(
        said(&refused),
        "There is no exit north from the kitchen: look to see the exits."
    );
    assert_eq!(w.file("character/alice.ttl"), alice);
}

#[test]
fn go_a_bearing_that_is_not_a_direction_is_an_invalid_argument() {
    let w = World::new();
    for bearing in ["sideways", "North", "east!"] {
        let refused = w.play(&format!("sink urn:resmud:verb:name:go {bearing}"));
        assert!(is(&refused, invalid), "{bearing}: {refused:?}");
        assert_eq!(
            said(&refused),
            format!("\"{bearing}\" is not a direction: say north, south, east, west, up or down.")
        );
    }
}

#[test]
fn take_a_thing_that_is_not_here_is_a_conflict() {
    let w = World::new();
    // Not anywhere at all.
    let refused = w.play("sink urn:resmud:verb:name:take zebra");
    assert!(is(&refused, conflict), "{refused:?}");
    assert_eq!(
        said(&refused),
        "The zebra is not here: look to see what is in the kitchen."
    );
    // Already carried.
    w.play("sink urn:resmud:verb:name:take lamp").unwrap();
    let refused = w.play("sink urn:resmud:verb:name:take lamp");
    assert!(is(&refused, conflict), "{refused:?}");
    assert_eq!(said(&refused), "You already carry the lamp.");
    // In another room.
    w.play("sink urn:resmud:verb:name:drop lamp").unwrap();
    w.play("sink urn:resmud:verb:name:go east").unwrap();
    let (kitchen, carried) = (w.file("content/kitchen.ttl"), w.file("carries/alice.ttl"));
    let refused = w.play("sink urn:resmud:verb:name:take lamp");
    assert!(is(&refused, conflict), "{refused:?}");
    assert_eq!(
        said(&refused),
        "The lamp is not here: look to see what is in the garden."
    );
    assert_eq!(w.file("content/kitchen.ttl"), kitchen);
    assert_eq!(w.file("carries/alice.ttl"), carried);
}

#[test]
fn take_or_drop_a_thing_that_is_not_a_name_is_an_invalid_argument() {
    let w = World::new();
    for verb in ["take", "drop"] {
        for thing in ["Lamp", "lamp!", "-lamp"] {
            let refused = w.play(&format!("sink urn:resmud:verb:name:{verb} {thing}"));
            assert!(is(&refused, invalid), "{verb} {thing}: {refused:?}");
            assert_eq!(
                said(&refused),
                format!(
                    "\"{thing}\" is not the name of a thing: say it the way look shows it, \
                     such as lamp."
                )
            );
        }
    }
}

#[test]
fn drop_a_thing_you_do_not_carry_is_a_conflict() {
    let w = World::new();
    let refused = w.play("sink urn:resmud:verb:name:drop lamp");
    assert!(is(&refused, conflict), "{refused:?}");
    assert_eq!(
        said(&refused),
        "You do not carry the lamp: look to see what you carry."
    );
}

#[test]
fn a_caller_who_plays_no_character_is_denied() {
    let w = World::new();
    // Holds every grant a player holds, but names no character.
    let anonymous = Capability::scoped(
        w.alice()
            .scopes()
            .unwrap()
            .iter()
            .filter(|s| !s.starts_with("urn:cap:principal:"))
            .cloned(),
    );
    let refused = w.play_as(
        "sink urn:resmud:verb:name:take lamp",
        &anonymous,
        Scope::empty(),
    );
    assert!(is(&refused, denied), "{refused:?}");
    assert_eq!(said(&refused), NOT_PLAYING);
    // Names a principal that is not a character: the refusal does not echo it.
    let stranger = anonymous.with_principal("urn:example:person:bob").unwrap();
    let refused = w.play_as(
        "sink urn:resmud:verb:name:take lamp",
        &stranger,
        Scope::empty(),
    );
    assert!(is(&refused, denied), "{refused:?}");
    assert_eq!(said(&refused), NOT_PLAYING);
    // Names a character the realm has no atom for.
    let bob = resmud::player(&w.realm, "bob");
    let refused = w.play_as(
        "sink urn:resmud:verb:name:take lamp",
        &bob,
        resmud::corridor("bob"),
    );
    assert!(is(&refused, denied), "{refused:?}");
    assert_eq!(said(&refused), NOT_PLAYING);
}

const NOT_PLAYING: &str = "You are not playing a character in this realm, so you cannot act in it.";

#[test]
fn a_move_without_the_play_capability_is_denied_by_the_declared_floor() {
    let w = World::new();
    let reader = Capability::scoped([w.realm.fs_scope("read", "")])
        .with_principal(&resmud::character_iri("alice"))
        .unwrap();
    for line in [
        "sink urn:resmud:verb:name:go east",
        "sink urn:resmud:verb:name:take lamp",
        "sink urn:resmud:verb:name:drop lamp",
        "sink urn:resmud:verb:id:polish lamp",
    ] {
        let refused = w.play_as(line, &reader, resmud::corridor("alice"));
        assert!(is(&refused, denied), "{line}: {refused:?}");
        // The kernel's own denial names the capability by IRI; a player reads this.
        assert_eq!(
            said(&refused),
            "You may not do that here: ask what you can do here to see what you may.",
            "{line}"
        );
    }
}

#[test]
fn a_move_given_nothing_to_act_on_says_what_it_needs() {
    let w = World::new();
    for line in [
        "sink urn:resmud:verb:name:go",
        "sink urn:resmud:verb:name:take",
        "sink urn:resmud:verb:name:drop",
    ] {
        let refused = w.play(line);
        assert!(
            matches!(refused, Err(Error::MissingArgument(_))),
            "{line}: {refused:?}"
        );
        assert_eq!(
            said(&refused),
            "That needs one more word: a direction to go, or the thing to take, drop or run a \
             verb on, such as take lamp.",
            "{line}"
        );
    }
}

// ---- the realm's own names ----------------------------------------------------------------

#[test]
fn an_atom_cannot_be_written_by_its_public_name() {
    let w = World::new();
    let lamp = w.file("thing/lamp.ttl");
    let refused = w.play("sink urn:resmud:thing:id:lamp gone");
    assert!(
        matches!(refused, Err(Error::Unsupported { .. })),
        "a public atom name is a Source-only view: {refused:?}"
    );
    assert_eq!(
        said(&refused),
        "That cannot be done to it: ask what you can do here."
    );
    assert_eq!(w.file("thing/lamp.ttl"), lamp);
}

#[test]
fn the_realms_files_are_unreachable_from_outside_it() {
    let w = World::new();
    for line in [
        "source urn:file:thing/lamp.ttl",
        "sink urn:file:thing/lamp.ttl gone",
        "source urn:file:shape.ttl",
    ] {
        let refused = w.play(line);
        assert!(
            matches!(refused, Err(Error::Unresolved(_))),
            "{line}: {refused:?}"
        );
        assert_eq!(
            said(&refused),
            "There is nothing by that name in this realm.",
            "{line}"
        );
    }
    // A room the realm does not have: its file's absence names the file, which a player
    // does not read.
    let refused = w.play("source urn:resmud:view:room:id:attic");
    assert!(matches!(refused, Err(Error::NotFound(_))), "{refused:?}");
    assert_eq!(
        said(&refused),
        "There is nothing by that name in this realm."
    );
}

// ---- the verb runner ----------------------------------------------------------------------

#[test]
fn a_verb_whose_source_was_changed_after_signing_is_denied() {
    let w = World::new();
    w.publish_with("polish", &POLISH.replace("brass", "brasz"), &w.sign(POLISH));
    let lamp = w.file("thing/lamp.ttl");
    let refused = w.play("sink urn:resmud:verb:id:polish lamp");
    assert!(is(&refused, denied), "{refused:?}");
    assert_eq!(said(&refused), NOT_SIGNED);
    assert_eq!(w.file("thing/lamp.ttl"), lamp);
}

#[test]
fn a_verb_signed_by_someone_other_than_its_author_is_denied() {
    let w = World::new();
    w.publish_with("polish", POLISH, &w.sign_with(MALLORY_PRIVATE_KEY, POLISH));
    let refused = w.play("sink urn:resmud:verb:id:polish lamp");
    assert!(is(&refused, denied), "{refused:?}");
    // The signature's own verdict (the keys, the hashes) is not shown to a player.
    assert_eq!(said(&refused), NOT_SIGNED);
}

const NOT_SIGNED: &str = "The verb polish is not what alice signed, so it does not run: it was \
                          changed after it was signed, or someone else signed it.";

fn not_found(e: &Error) -> bool {
    matches!(e, Error::NotFound(_))
}

#[test]
fn a_verb_nobody_published_is_not_found_before_its_author_or_thing_is_read() {
    let w = World::new();
    for line in [
        "sink urn:resmud:verb:id:dance",
        "sink urn:resmud:verb:id:dance lamp",
        // The thing's name is not checked first: there is no verb to run on it.
        "sink urn:resmud:verb:id:dance Lamp",
    ] {
        let refused = w.play(line);
        assert!(is(&refused, not_found), "{line}: {refused:?}");
        assert_eq!(said(&refused), "There is no verb called dance.", "{line}");
    }
    // A verb whose source is published but whose author is not still reaches the author
    // check (the next test), so the existence check reads the source alone.
}

#[test]
fn a_verb_that_names_no_author_or_an_unknown_one_is_denied() {
    let w = World::new();
    w.publish_part("polish", "source", POLISH);
    w.publish_part("polish", "signature", &w.sign(POLISH));
    let refused = w.play("sink urn:resmud:verb:id:polish lamp");
    assert!(is(&refused, denied), "{refused:?}");
    assert_eq!(
        said(&refused),
        "The verb polish names no author, so its signature cannot be checked: its author can \
         publish it again with their name."
    );
    // An author the realm has not registered has no key to check against.
    w.publish_part("polish", "author", "mallory");
    let refused = w.play("sink urn:resmud:verb:id:polish lamp");
    assert!(is(&refused, denied), "{refused:?}");
    assert_eq!(
        said(&refused),
        "The verb polish names mallory as its author, and this realm has no author called \
         mallory, so its signature cannot be checked."
    );
    // Nor is an author's name allowed to be anything but a key.
    w.publish_part("polish", "author", "../alice");
    let refused = w.play("sink urn:resmud:verb:id:polish lamp");
    assert!(is(&refused, denied), "{refused:?}");
    assert_eq!(
        said(&refused),
        "The verb polish names \"../alice\" as its author, and no author has that name, so \
         its signature cannot be checked."
    );
}

#[test]
fn a_verb_runs_under_no_more_than_its_authors_grant() {
    let w = World::new();
    // Alice may write rooms as a player, but her grant as an AUTHOR covers things only, so
    // a verb she wrote that rewrites the kitchen is refused.
    w.publish(
        "redecorate",
        r#"(graph
  (prefix (rm "https://iriref.org/resmud/core#"))
  ((iri "urn:resmud:room:id:kitchen") rm:description "A cold kitchen."))"#,
    );
    let kitchen = w.file("room/kitchen.ttl");
    let refused = w.play("sink urn:resmud:verb:id:redecorate");
    assert!(is(&refused, denied), "{refused:?}");
    assert_eq!(
        said(&refused),
        "The verb redecorate writes the kitchen, and it runs under no more than both alice's \
         grant and yours, which together do not cover writing a room."
    );
    assert_eq!(w.file("room/kitchen.ttl"), kitchen);
    // And no more than its CALLER holds: a caller who may run verbs but write nothing
    // gets nothing written, whatever the author's grant says.
    w.publish("polish", POLISH);
    let runner_only = Capability::scoped([
        resmud::CAP_VERB_RUN.to_string(),
        w.realm.fs_scope("read", ""),
    ])
    .with_principal(&resmud::character_iri("alice"))
    .unwrap();
    let lamp = w.file("thing/lamp.ttl");
    let refused = w.play_as(
        "sink urn:resmud:verb:id:polish lamp",
        &runner_only,
        resmud::corridor("alice"),
    );
    assert!(is(&refused, denied), "{refused:?}");
    assert_eq!(
        said(&refused),
        "The verb polish writes the lamp, and it runs under no more than both alice's grant \
         and yours, which together do not cover writing a thing."
    );
    assert_eq!(w.file("thing/lamp.ttl"), lamp);
}

#[test]
fn a_verb_that_writes_a_sealed_name_is_denied() {
    let w = World::new();
    for (name, subject, what) in [
        ("annex", "urn:resmud:realm:id:first", "the realm itself"),
        (
            "repeal",
            "urn:resmud:realm:id:first:shape:item",
            "the realm's rules",
        ),
        (
            "usurp",
            "urn:resmud:author:id:alice",
            "who the realm's authors are",
        ),
    ] {
        let before = (
            w.file("realm.ttl"),
            w.file("shape.ttl"),
            w.file("author/alice.ttl"),
        );
        w.publish(
            name,
            &format!(
                r#"(graph
  (prefix (rml "urn:resmud:term:name:"))
  ((iri "{subject}") rml:grant "urn:cap:resmud:write:room"))"#
            ),
        );
        let refused = w.play(&format!("sink urn:resmud:verb:id:{name}"));
        assert!(is(&refused, denied), "{name}: {refused:?}");
        assert_eq!(
            said(&refused),
            format!(
                "The verb {name} would change {what}, and no verb may change the realm, its \
                 rules or its authors: that is legislation, not play."
            )
        );
        let after = (
            w.file("realm.ttl"),
            w.file("shape.ttl"),
            w.file("author/alice.ttl"),
        );
        assert_eq!(before, after, "{name} changed a sealed atom");
    }
}

#[test]
fn a_thing_without_a_text_description_is_refused_by_the_shapes() {
    let w = World::new();
    w.publish(
        "conjure",
        r#"(graph
  (prefix (rm "https://iriref.org/resmud/core#"))
  ((iri "urn:resmud:thing:id:pebble") a rm:Item))"#,
    );
    let refused = w.play("sink urn:resmud:verb:id:conjure");
    assert!(is(&refused, invalid), "{refused:?}");
    assert_eq!(
        said(&refused),
        "The realm's rules refuse the verb conjure: the pebble has no description, and every \
         thing needs a text description, so give it one."
    );
    assert!(!w.root().join("thing/pebble.ttl").exists());
}

#[test]
fn a_verb_on_a_thing_that_is_not_a_name_is_an_invalid_argument() {
    let w = World::new();
    w.publish("polish", POLISH);
    let refused = w.play("sink urn:resmud:verb:id:polish Lamp!");
    assert!(is(&refused, invalid), "{refused:?}");
    assert_eq!(
        said(&refused),
        "\"Lamp!\" is not the name of a thing: say it the way look shows it, such as lamp."
    );
    // Nor is a verb's own name anything but a key.
    let refused = w.play("sink urn:resmud:verb:id:Polish lamp");
    assert!(is(&refused, invalid), "{refused:?}");
    assert_eq!(
        said(&refused),
        "\"Polish\" is not the name of a verb: say it the way its author published it, such as \
         polish."
    );
}

#[test]
fn a_verb_that_needs_a_thing_and_is_given_none_is_refused() {
    let w = World::new();
    w.publish("polish", POLISH);
    let refused = w.play("sink urn:resmud:verb:id:polish");
    assert!(
        matches!(refused, Err(Error::MissingArgument(ref name)) if name == "content"),
        "{refused:?}"
    );
    assert_eq!(
        said(&refused),
        "That needs one more word: a direction to go, or the thing to take, drop or run a verb \
         on, such as take lamp."
    );
}

#[test]
fn a_verb_whose_source_is_not_a_graph_is_an_invalid_argument() {
    let w = World::new();
    w.publish("broken", "(select (?x) (where (?x ?y ?z)))");
    let refused = w.play("sink urn:resmud:verb:id:broken");
    assert!(is(&refused, invalid), "{refused:?}");
    // The transreptor's own words name itself by IRI; the runner says it plainly.
    assert_eq!(
        said(&refused),
        "The verb broken cannot run, because its source is not a graph of changes: its author \
         can fix it and publish it again."
    );
}

#[test]
fn a_verb_that_writes_outside_the_realm_or_nothing_is_an_invalid_argument() {
    let w = World::new();
    w.publish(
        "elsewhere",
        r#"(graph
  (prefix (rm "https://iriref.org/resmud/core#"))
  ((iri "urn:example:lamp") rm:description "A lamp somewhere else."))"#,
    );
    let refused = w.play("sink urn:resmud:verb:id:elsewhere");
    assert!(is(&refused, invalid), "{refused:?}");
    assert_eq!(
        said(&refused),
        "The verb elsewhere writes something that is not a thing, character or room of this \
         realm, so it does not run."
    );
    w.publish("idle", "(graph)");
    let refused = w.play("sink urn:resmud:verb:id:idle");
    assert!(is(&refused, invalid), "{refused:?}");
    assert_eq!(said(&refused), "The verb idle changes nothing.");
}

#[test]
fn a_blank_word_is_a_word_left_out() {
    // The `ikigai` REPL sends a `sink` with nothing after its target as EMPTY content, never
    // as none, so a blank `content` must read as the word left out, not as a word that is
    // not a direction or a thing.
    let w = World::new();
    w.publish("polish", POLISH);
    for target in [
        "urn:resmud:verb:name:go",
        "urn:resmud:verb:name:take",
        "urn:resmud:verb:name:drop",
        "urn:resmud:verb:id:polish",
    ] {
        for blank in ["", "  "] {
            let request =
                resmud::ikigai_core::Request::new(resmud::ikigai_core::Verb::Sink, iri(target))
                    .with_arg(
                        "content",
                        resmud::ikigai_core::ArgRef::Inline(blank.as_bytes().to_vec()),
                    );
            let refused = w
                .issue(request, &w.alice(), resmud::corridor("alice"))
                .map(|_| String::new());
            assert!(
                matches!(refused, Err(Error::MissingArgument(ref name)) if name == "content"),
                "{target} {blank:?}: {refused:?}"
            );
        }
    }
}

// ---- a character's atoms: create yes, overwrite no ---------------------------------------
//
// A character's atom and what it carries belong to no realm, beside `realm/` (travel decision
// 1). A player may write both directories, so a verb can create a new character; once one
// exists, only that character's own player may change it (D-06 as revised). Bob is created
// first by alice's verb, through the kernel, never written behind the realm's back.

/// Alice's grant as an author: the kinds a test's verbs write. Written before the first
/// request reads it, since the realm reads its files through the kernel's cache.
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

/// Alice's verb `hire`, which creates bob in the kitchen: a new character, so it is written
/// create-only, beside `realm/`.
const HIRE: &str = r#"(graph
  (prefix (rm "https://iriref.org/resmud/core#") (rms "https://iriref.org/resmud/space#")
          (rdfs "http://www.w3.org/2000/01/rdf-schema#"))
  ((iri "urn:resmud:character:id:bob") a rm:Character)
  ((iri "urn:resmud:character:id:bob") rdfs:label "Bob")
  ((iri "urn:resmud:character:id:bob") rm:description "A cook.")
  ((iri "urn:resmud:room:id:kitchen") rms:contains (iri "urn:resmud:character:id:bob")))"#;

/// A verb that sets bob's description: a rewrite of bob's character atom.
const RENAME: &str = r#"(graph
  (prefix (rm "https://iriref.org/resmud/core#"))
  ((iri "urn:resmud:character:id:bob") rm:description "A cook who has seen better days."))"#;

/// The `first` realm with bob created by alice's `hire`, under a grant for things,
/// characters and what characters carry.
fn with_bob() -> World {
    let w = World::new();
    grant(&w, &["thing", "character", "carries"]);
    w.publish("hire", HIRE);
    assert_eq!(w.play("sink urn:resmud:verb:id:hire").unwrap(), "You hire.");
    w
}

/// Bob's two atoms, as text.
fn bobs(w: &World) -> (String, String) {
    (w.file("character/bob.ttl"), w.file("carries/bob.ttl"))
}

#[test]
fn a_verb_cannot_rewrite_another_characters_atom() {
    let w = with_bob();
    w.publish("rename", RENAME);
    let before = bobs(&w);
    let refused = w.play("sink urn:resmud:verb:id:rename");
    assert!(is(&refused, denied), "{refused:?}");
    assert_eq!(
        said(&refused),
        "The verb rename would rewrite bob's character, and only bob's own player may change it once it exists."
    );
    assert_eq!(bobs(&w), before, "nothing was written");
}

#[test]
fn a_verb_cannot_move_another_character() {
    let w = with_bob();
    w.publish(
        "fetch",
        r#"(graph
  (prefix (rms "https://iriref.org/resmud/space#"))
  ((iri "urn:resmud:room:id:garden") rms:contains (iri "urn:resmud:character:id:bob")))"#,
    );
    let before = bobs(&w);
    let refused = w.play("sink urn:resmud:verb:id:fetch");
    assert!(is(&refused, denied), "{refused:?}");
    assert_eq!(
        said(&refused),
        "The verb fetch would rewrite bob's character, and only bob's own player may change it once it exists."
    );
    assert_eq!(bobs(&w), before, "nothing was written");
    assert_eq!(
        w.play("source urn:resmud:character:id:bob:place").unwrap(),
        "kitchen"
    );
}

#[test]
fn a_verb_cannot_put_a_thing_in_what_another_character_carries() {
    let w = with_bob();
    w.publish(
        "give",
        r#"(graph
  (prefix (rm "https://iriref.org/resmud/core#") (rdfs "http://www.w3.org/2000/01/rdf-schema#"))
  ((iri "urn:resmud:thing:id:pebble") a rm:Item)
  ((iri "urn:resmud:thing:id:pebble") rdfs:label "pebble")
  ((iri "urn:resmud:thing:id:pebble") rm:description "A smooth gray pebble.")
  ((iri "urn:resmud:character:id:bob") rm:carries (iri "urn:resmud:thing:id:pebble")))"#,
    );
    let (before, world) = (bobs(&w), w.file("world.txt"));
    let refused = w.play("sink urn:resmud:verb:id:give");
    assert!(is(&refused, denied), "{refused:?}");
    assert_eq!(
        said(&refused),
        "The verb give would change what bob carries, and only bob's own player may change it once it exists."
    );
    assert_eq!(bobs(&w), before, "bob carries what he did");
    assert!(
        !w.path("thing/pebble.ttl").exists(),
        "the pebble was not written either: the refusal comes before any write"
    );
    assert_eq!(w.file("world.txt"), world);
}

#[test]
fn a_characters_own_player_can_rewrite_its_atom() {
    let w = with_bob();
    w.publish("rename", RENAME);
    let bob = resmud::player(&w.realm, "bob");
    assert_eq!(
        w.play_as(
            "sink urn:resmud:verb:id:rename",
            &bob,
            resmud::corridor("bob")
        )
        .unwrap(),
        "You rename."
    );
    let atom = w.file("character/bob.ttl");
    assert!(atom.contains("A cook who has seen better days."), "{atom}");
    assert!(!atom.contains("\"A cook.\""), "{atom}");
}

#[test]
fn a_characters_atoms_are_unreachable_from_outside_the_realm() {
    let w = World::new();
    for line in [
        "source urn:file:character/alice.ttl",
        "source urn:file:carries/alice.ttl",
    ] {
        let refused = w.play(line);
        assert!(
            matches!(refused, Err(Error::Unresolved(_))),
            "{line}: {refused:?}"
        );
        assert_eq!(
            said(&refused),
            "There is nothing by that name in this realm.",
            "{line}"
        );
    }
}

#[test]
fn a_raw_request_cannot_write_another_characters_atoms() {
    // A player's capability writes both directories, so the runner's rule must not be gone
    // around: a raw request issued on the kernel under alice's capability, by bob's public
    // names or by his files' names, writes nothing. Each answer is pinned as observed.
    let w = with_bob();
    let before = bobs(&w);
    // Bob's public name is a Source-only view onto his atom.
    let refused = w.play("sink urn:resmud:character:id:bob gone");
    assert!(
        matches!(refused, Err(Error::Unsupported { .. })),
        "{refused:?}"
    );
    assert_eq!(
        said(&refused),
        "That cannot be done to it: ask what you can do here."
    );
    assert_eq!(bobs(&w), before);
    // What bob carries is answered by the holding endpoint, which only ever READS its file,
    // so a sink there is refused as one it does not answer (review WR-09: it used to answer
    // the sink with what bob carries, a write reported as done), and writes nothing.
    let refused = w.play("sink urn:resmud:character:id:bob:carries gone");
    assert!(
        matches!(refused, Err(Error::Unsupported { .. })),
        "{refused:?}"
    );
    assert_eq!(
        said(&refused),
        "That cannot be done to it: ask what you can do here."
    );
    assert_eq!(bobs(&w), before, "the holding endpoint wrote nothing");
    // The files' own names are inside the realm's level, out of every caller's reach.
    for line in [
        "sink urn:file:character/bob.ttl gone",
        "sink urn:file:carries/bob.ttl gone",
    ] {
        let refused = w.play(line);
        assert!(
            matches!(refused, Err(Error::Unresolved(_))),
            "{line}: {refused:?}"
        );
        assert_eq!(
            said(&refused),
            "There is nothing by that name in this realm.",
            "{line}"
        );
        assert_eq!(bobs(&w), before, "{line} wrote nothing");
    }
}

// ---- a character's atoms: only with the character (D-06 again, review WR-02) -----------
//
// Whether a character exists is not whether one of its two files does: holding reads a
// missing carries file as an empty graph, so a character whose carries file was never
// written is still a character. A verb may create what another character carries only in
// the plan that creates that character, and may create a character's atom only while
// nothing of that character exists yet.

/// Bob's character atom, written by hand into the kitchen, with no carries file.
const BOB: &str = "@prefix rm: <https://iriref.org/resmud/core#> .\n\
     @prefix rms: <https://iriref.org/resmud/space#> .\n\
     @prefix rdfs: <http://www.w3.org/2000/01/rdf-schema#> .\n\
     <urn:resmud:character:id:bob> a rm:Character ; rdfs:label \"Bob\" ;\n    \
     rm:description \"A cook.\" .\n\
     <urn:resmud:room:id:kitchen> rms:contains <urn:resmud:character:id:bob> .\n";

/// A verb that makes a pebble and hands it to bob.
const GIFT: &str = r#"(graph
  (prefix (rm "https://iriref.org/resmud/core#") (rdfs "http://www.w3.org/2000/01/rdf-schema#"))
  ((iri "urn:resmud:thing:id:pebble") a rm:Item)
  ((iri "urn:resmud:thing:id:pebble") rdfs:label "pebble")
  ((iri "urn:resmud:thing:id:pebble") rm:description "A smooth gray pebble.")
  ((iri "urn:resmud:character:id:bob") rm:carries (iri "urn:resmud:thing:id:pebble")))"#;

#[test]
fn a_verb_cannot_hand_a_thing_to_a_character_with_no_carries_file() {
    let w = World::new();
    grant(&w, &["thing", "carries"]);
    std::fs::write(w.path("character/bob.ttl"), BOB).unwrap();
    w.publish("gift", GIFT);
    let refused = w.play("sink urn:resmud:verb:id:gift");
    assert!(is(&refused, denied), "{refused:?}");
    assert_eq!(
        said(&refused),
        "The verb gift would change what bob carries, and only bob's own player may change it, or the verb that creates bob."
    );
    assert!(
        !w.path("carries/bob.ttl").exists(),
        "bob's carries file was not created"
    );
    assert!(!w.path("thing/pebble.ttl").exists(), "nothing was written");
}

#[test]
fn a_verb_cannot_write_the_character_of_one_whose_carries_file_exists() {
    let w = World::new();
    grant(&w, &["character", "carries"]);
    std::fs::write(
        w.path("carries/bob.ttl"),
        "@prefix rm: <https://iriref.org/resmud/core#> .\n",
    )
    .unwrap();
    w.publish(
        "claim",
        r#"(graph
  (prefix (rm "https://iriref.org/resmud/core#") (rdfs "http://www.w3.org/2000/01/rdf-schema#"))
  ((iri "urn:resmud:character:id:bob") a rm:Character)
  ((iri "urn:resmud:character:id:bob") rdfs:label "Bob")
  ((iri "urn:resmud:character:id:bob") rm:description "A stranger's idea of bob."))"#,
    );
    let refused = w.play("sink urn:resmud:verb:id:claim");
    assert!(is(&refused, denied), "{refused:?}");
    assert_eq!(
        said(&refused),
        "The verb claim would write bob's character, and only bob's own player may change it once bob exists."
    );
    assert!(!w.path("character/bob.ttl").exists());
}

#[test]
fn a_verb_that_creates_a_character_can_hand_it_a_thing() {
    // Hiring bob still works, and the plan that creates him may also give him something:
    // his carries atom is created with him.
    let w = World::new();
    grant(&w, &["thing", "character", "carries"]);
    let hire_and_gift = HIRE.strip_suffix(')').unwrap().to_string()
        + r#"
  ((iri "urn:resmud:thing:id:pebble") a rm:Item)
  ((iri "urn:resmud:thing:id:pebble") rdfs:label "pebble")
  ((iri "urn:resmud:thing:id:pebble") rm:description "A smooth gray pebble.")
  ((iri "urn:resmud:character:id:bob") rm:carries (iri "urn:resmud:thing:id:pebble")))"#;
    w.publish("hire", &hire_and_gift);
    assert_eq!(w.play("sink urn:resmud:verb:id:hire").unwrap(), "You hire.");
    assert!(w.file("character/bob.ttl").contains("A cook."));
    assert!(w
        .file("carries/bob.ttl")
        .contains("urn:resmud:thing:id:pebble"));
    assert_eq!(
        w.play("source urn:resmud:character:id:bob:inventory")
            .unwrap(),
        "You carry the pebble. A smooth gray pebble."
    );
}

/// A verb that makes a gem, saying `more` of it, and puts it in the kitchen.
fn gem(more: &str) -> String {
    format!(
        r#"(graph
  (prefix (rm "https://iriref.org/resmud/core#")
          (rms "https://iriref.org/resmud/space#")
          (rdfs "http://www.w3.org/2000/01/rdf-schema#"))
  ((iri "urn:resmud:thing:id:gem") a rm:Item)
  ((iri "urn:resmud:thing:id:gem") rdfs:label "gem")
  ((iri "urn:resmud:thing:id:gem") rm:description "A gem.")
  {more}
  ((iri "urn:resmud:room:id:kitchen") rms:contains (iri "urn:resmud:thing:id:gem")))"#
    )
}

/// A thing described in a word its realm does not explain is one no customs can judge, so a verb
/// that would make one is refused before anything is written; without the word, it runs.
#[test]
fn a_verb_that_describes_a_thing_in_a_word_its_realm_does_not_explain_is_refused() {
    for word in [
        r#"((iri "urn:resmud:thing:id:gem") (iri "urn:example:shine") "bright")"#,
        r#"((iri "urn:resmud:thing:id:gem") a (iri "urn:example:Jewel"))"#,
    ] {
        let w = World::new();
        w.publish("shine", &gem(word));
        let (world, kitchen) = (w.file("world.txt"), w.file("content/kitchen.ttl"));
        let answer = w.play("sink urn:resmud:verb:id:shine");
        assert!(is(&answer, invalid), "{answer:?}");
        assert_eq!(
            said(&answer),
            "The verb shine does not run, because the realm could not judge the gem it would \
             leave: it is described in words the gem's own realm does not explain."
        );
        assert!(!w.path("thing/gem.ttl").exists());
        assert_eq!(w.file("world.txt"), world);
        assert_eq!(w.file("content/kitchen.ttl"), kitchen);
    }
    let w = World::new();
    w.publish("shine", &gem(""));
    w.play("sink urn:resmud:verb:id:shine").unwrap();
    assert!(w.path("thing/gem.ttl").exists());
}

/// A character is judged as a thing in a world of several realms (D-17), by the core vocabulary
/// alone, so a verb that would leave one no realm could judge is refused too.
#[test]
fn a_verb_that_describes_a_character_in_a_word_core_does_not_explain_is_refused() {
    let w = World::new();
    grant(&w, &["thing", "character", "carries"]);
    let bob = r#"((iri "urn:resmud:character:id:bob") a rm:Character)"#;
    let odd = r#"((iri "urn:resmud:character:id:bob") (iri "urn:example:shine") "bright")"#;
    assert!(HIRE.contains(bob), "{HIRE}");
    w.publish("hire", &HIRE.replace(bob, &format!("{bob}\n  {odd}")));
    let world = w.file("world.txt");
    let answer = w.play("sink urn:resmud:verb:id:hire");
    assert!(is(&answer, invalid), "{answer:?}");
    assert_eq!(
        said(&answer),
        "The verb hire does not run, because the realm could not judge the character bob it \
         would leave: it is described in words the core vocabulary does not explain."
    );
    assert!(!w.path("character/bob.ttl").exists());
    assert!(!w.path("carries/bob.ttl").exists());
    assert_eq!(w.file("world.txt"), world);
}
