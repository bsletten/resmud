# Accessibility

What ResMUD emits that people read, the rules that output follows, how it is tested, and how to
report a barrier. ResMUD is a text-first game: every room, thing and action is meant to answer in
plain text before any other face, and the list of what you can do is always a list. It is not a
conformance claim. Adapted from the [ACCESSIBILITY.md template](https://github.com/mgifford/ACCESSIBILITY.md) (MIT).

| Field | Value |
|---|---|
| Target | WCAG 2.2 Level AA, for any page or terminal that presents this game |
| Status | Evaluation in progress. No conformance claim. |
| Owner | the maintainers of this repository |
| Report a barrier | [a GitHub issue](https://github.com/bsletten/resmud/issues/new?labels=accessibility) with the `accessibility` label; anything security-sensitive through [private vulnerability reporting](https://github.com/bsletten/resmud/security/advisories/new) |
| Last reviewed | 2026-11-21 |

## What it emits that people read

The first playable build ([docs/design/smallest-playable.md](docs/design/smallest-playable.md))
emits, as `text/plain; charset=utf-8`:

- **The text face of a room** (`urn:resmud:view:room:id:{room}`): three lines, its description,
  what can be taken there (`You see the lamp. A brass lamp, dull with age.`), and its exits
  (`Exits: east.`).
- **Look** (`urn:resmud:look`): the room text of where the player's character is, then a line for
  what it carries (`You carry nothing.`).
- **What you can do here** (`urn:resmud:affordance`): one action per line, in plain words, each
  saying what it takes (`take a thing: pick up a thing that is here`). No angle brackets: a screen
  reader may read them aloud as "less than" and "greater than".
- **The answer to a move or a verb**: one sentence (`You take the lamp.`, `You go east, to the
  garden.`, `You polish the lamp.`). A crossing into another realm that leaves something behind
  says so after it, one sentence per thing, by the word the player saw for it in the realm she
  leaves, its face there (`You go west, to the garden. The wand stays behind in the grove.`).
- **A thing from another realm, in the realm's own words** (a realm's default face,
  `urn:resmud:realm:id:{realm}:face`): what she carries, what a room holds and a look at a name
  show a thing whose home is another realm by the entry the realm's face has for what the thing
  is, with its own label and text description (the forge's blaster, in the grove: `You carry the
  wand. A wand of pale wood that throws searing light.`). A thing the face has no entry for, and
  every thing at home, is shown as it is, so a world of one realm reads exactly as before. A face
  entry with no label or no text description is never used: a face never shows a thing without
  words to read. A thing is said only by the face its realm computes for it, never by face words
  in its own atom, so a screen reader never hears one thing twice under two names
  (`tests/travel.rs`, `a_thing_that_names_its_own_face_shows_only_the_realms_face`).
- **The border's refusals**, when `go` would cross into another realm, each one sentence: a
  way not open from both sides (`You cannot go west: the way to the garden is not open from both
  sides.`); two ways between one pair of realms (`You cannot go west: more than one way joins the
  grove and the first realm, so neither is open.`); a way that leads nowhere this world holds
  (`You cannot go east: that way leads nowhere this world holds.`); a session without the grant
  to play, which names the grant and where the crossing leads, never the traveler (`You may not
  go west: crossing into the garden takes the grant to play, which this session does not
  hold.`), and the same Denied for a move within a realm (`You may not go east: going to the
  garden takes the grant to play, which this session does not hold.`); a traveler the
  destination's customs refuse for what it is, in the realm's own words and never naming its
  player (`You cannot go west: the war golem is a weapon, and the first realm admits none.`); a
  destination whose customs cannot judge the traveler herself, said of her (`You cannot go west:
  the first realm cannot judge what you are, so you did not go.`); a destination whose customs
  cannot judge something she carries, which names it and says to try
  again only when that can help (`You cannot go west: the first realm cannot judge the ghost you
  carry, so you did not go.`; when the failure may pass, `… could not judge the ghost you carry
  just now, so you did not go: try again.`); and a crossing
  whose own atom kept changing (`Everything about you kept changing while you went north, so you
  did not move: try again.`). A verb that would change a portal is refused as legislation, not
  play (`The verb annex would change a way between realms, and no verb may change one: that is
  legislation, not play.`).
- **A move that did not go as asked**: a take or a drop writes two files, so it can lose a race
  or stop halfway, and either is said in a sentence. A player who loses a race for a thing is
  told so (`Someone else took the lamp first: look to see what is in the kitchen.`) and holds
  nothing; so does one refused because the room kept changing (`Everything in the kitchen kept
  changing while you moved the lamp, so nothing moved: try again.`). A move that stopped between
  its two writes says where the thing is now and the word that puts it right (`The move did not
  finish: the lamp is in two places now, with you and in the kitchen; drop it to put it
  right.`), and only a write that truly failed says it.
- **Refusals**: one sentence in plain words saying what is wrong and, where it can, what to do
  instead (`There is no exit north from the kitchen: look to see the exits.`). A door shows a
  player `resmud::refusal(&error)`, never the error itself (see the rules below).
- **The door** (`resmud::door`, run by `cargo run --example door`): the `ikigai` REPL opened
  for one player. It shows a prompt (`> `), reads a line, and prints the answer or the refusal
  as lines of plain text. It takes the words the affordance list and the refusals teach:
  `look`; `look` and a name (`look lamp`, the description of a thing, a character or the room, if you can see it); `help` or `what` (what you
  can do here); `go east`, `take lamp`, `drop lamp`; a verb a player wrote and a thing
  (`polish lamp`); `quit`. The door's own words are read in any case (`Look`, `LOOK`). It also takes the REPL's own
  `source`, `sink` and `exists` lines (`source urn:resmud:look`), over the names a player's
  corridor exposes: a reading of a thing, a room or another character answers only if you can see
  it, and says `You see no lamp here.` otherwise, as `look` does. The example's one greeting
  line says which words to start with.
- **A realm's customs lines** (`urn:resmud:realm:id:{realm}:customs:thing:id:{thing}`): what a
  realm says of a thing that would enter it, one line per rule the thing breaks, each the shape's
  own words after the thing's label (`the blaster is a weapon, and the first realm admits none`).
  No line means the realm admits it. A door does not show these lines to a player: the crossing
  reads them, and a player reads what they decide (what stays behind, and what is not there).

The words come from the realms' own files (`realm/first/`, and `realm/forge/` and
`realm/grove/` in a world of several realms), its characters' (`character/` and
`carries/`, beside `realm/`), and from the stored queries that phrase
them (`assets/query/`), so changing what a room says is changing data, not code.

Not this repository's: the terminal, editor or page a player shows any of this in.

## The rules that output follows

What the build now holds, and how:

- **Text is canonical.** Every answer above is `text/plain`, with no terminal escape codes (so no
  color) and no markup. Tested for look, the room text, the affordance list, every move and a
  verb (`tests/play.rs`, `every_answer_of_the_text_face_is_plain_text`).
- **Nothing a verb writes can exist without a text description.** The realm's shapes require
  `rm:description` on every item, character and room, and the verb runner checks every atom a verb
  would write against them before writing anything (`tests/refusal.rs`,
  `a_thing_without_a_text_description_is_refused_by_the_shapes`). The refusal names the thing by
  its label (or its key) and states the rule in words (`The realm's rules refuse the verb conjure:
  the pebble has no description, and every thing needs a text description, so give it one.`).
- **What you can do here is always an enumerable list.** The affordance list is the realm's allowed
  actions that the caller's own capability offers, one per line, and an action the list does not
  offer is refused rather than hidden (`tests/play.rs`,
  `the_affordance_is_the_realms_actions_under_the_callers_capability`).
- **A refusal is a sentence in plain words, never an IRI.** ResMUD's own refusals (the moves', the
  verb runner's, the shapes') name things by the word a player sees: a thing, a room, a verb or an
  author by its key or label (`the lamp`, `the kitchen`, `polish`, `alice`), never by IRI, and say
  what to do instead where they can. Some refusals a player can reach are the kernel's own, raised
  before any ResMUD code runs: the capability floor, a name nothing answers, a verb a resource does
  not answer, a word left out. Those name resources by IRI, so they are mapped at the edge:
  `resmud::refusal` passes a message through only when it is plain (no `urn:` starting a word, no
  `://`, no angle brackets, no backticks: `resmud::is_plain`), and otherwise gives a plain sentence
  for that kind of refusal (`You may not do that here: ask what you can do here to see what you
  may.`). At the door, where such a sentence points at what you can do here, it names the door's
  word for that instead (`You may not do that here: type help to see what you may.`), through
  `resmud::refusal_with_help`. Every refusal ends as a sentence: a capital letter and a period. `tests/refusal.rs` pins
  the exact sentence of every refusal it reaches, and checks each is plain;
  `src/plain.rs` checks that every kind of kernel error maps to a plain sentence.
- **A word that names no verb is told so.** The door reads any first word it does not know as a
  verb a player wrote, and the verb runner checks that the verb was published before it reads
  anything else, so a typo is refused in plain words (`There is no verb called dance.`), not with
  a sentence about the verb's author or the thing it was given (`tests/door.rs`,
  `tests/refusal.rs`, `a_verb_nobody_published_is_not_found_before_its_author_or_thing_is_read`).
- **The door prints plain text and nothing else.** A refusal at the door is
  `resmud::refusal_with_help` of the kernel's typed error, with the door's word `help`, never the engine's message (which names
  resources by IRI): the door keeps each line's first error for exactly this. A line the engine
  cannot read at all gets a plain sentence too. An answer that is not plain (a resource that
  answers Turtle, such as `source urn:resmud:manifold`) or that carries a control character (so
  no terminal escape and no color) is withheld, with a sentence that says so, rather than
  printed. Tested in `tests/door.rs`: the six steps of the play, every refusal it reaches and a
  sweep of odd lines, each checked with `resmud::is_plain` and for control characters.
- **A move that stops halfway never loses a thing silently.** A take or a drop writes where the
  thing goes before it takes it out of where it was, so a failure between the two leaves the thing
  listed twice, never nowhere, and the sentence says so and names the move that mends it
  (`tests/move.rs`, `a_failure_between_the_two_writes_leaves_the_thing_in_both_places_and_says_so`).
  Two players taking one thing at once end with exactly one holding it, and the other told why in
  plain words (`two_players_taking_one_thing_at_once_leave_exactly_one_holding_it`); so do four
  (`many_players_taking_one_thing_at_once_never_leave_a_loser_holding_it`). One player sending the
  same take, or the same drop, twice at once ends with the thing in one place, in every round the
  tests run, and a refusal says the move had nothing left to do (`You already carry the lamp.`;
  `one_player_moving_one_thing_twice_at_once_never_loses_it`). A take and a
  drop of a thing already in two places, sent at the same moment, run one after the other and
  leave it in one place (`a_take_and_a_drop_at_once_of_a_thing_in_two_places_leave_it_in_one`).
- **A verb does not place a thing someone holds.** A verb that would place a thing another room
  contains or another character carries is refused before anything is written, in a sentence
  that names the thing and the verb and never who holds it, since the player may not see the
  holder (`The lamp is already somewhere else, so the verb stash does not run.`;
  `tests/holding.rs`). So is a verb that would put one thing in two places itself (`The verb
  scatter would put the pebble in two places, so it does not run.`). Of two
  verbs placing one thing at the same moment, one places it and the other gets that first
  sentence (`tests/move.rs`, `two_verbs_placing_one_thing_at_once_place_it_once`).
- **A character is changed only by its own player, and told so.** A verb that would rewrite,
  move or hand a thing to a character that exists is refused, unless it runs for that
  character's own player, in a sentence that names the verb and the character and says who may
  change it (`The verb rename would rewrite bob's character, and only bob's own player may change
  it once it exists.`; `tests/refusal.rs`). That holds for a character whose carries file was
  never written too: a verb hands a thing to another character only in the plan that creates
  that character (`The verb gift would change what bob carries, and only bob's own player may
  change it, or the verb that creates bob.`).
- **A room and an inventory list their things in one order, every time.** The contents line and
  the inventory line each list their things by label, and two things with the same label by their
  names, so a screen-reader user hears the same room the same way on every look, whatever order
  the things were put there in (`tests/play.rs`,
  `a_room_and_an_inventory_list_their_things_by_label_then_by_name`). The exits line lists a
  room's exits by bearing, and two exits with the same bearing by their names (`Exits: east,
  north, west.`), whatever order the room's file says them in
  (`a_room_lists_its_exits_by_bearing_then_by_name`).
- **A raw line sees no further than `look`.** At the door, `source urn:resmud:thing:id:lamp:description`
  of a lamp out of sight is refused with the sentence and the typed error `look lamp` gets, the
  same for a thing elsewhere as for a name that exists nowhere (`tests/sight.rs`,
  `a_raw_read_of_a_thing_elsewhere_answers_as_look_does`), and so is a raw reading of a thing
  the realm she is in refuses, whether she carries it or it lies in her room (`tests/travel.rs`,
  `a_raw_read_at_the_door_of_a_thing_the_realm_refuses_answers_as_look_does`).
- **Customs judge what a thing is, never who carries it.** A realm's customs read the thing's
  closure in that realm: what the realm's entailment (RDFS over the thing's own atom and the
  vocabularies) says the thing is, in core words. Never its raw atom, never another realm's word
  for it, and never who holds it. So the first realm, which admits no weapon, refuses the forge's
  blaster, which never says it is a weapon, and a club that only says it does damage, each in one
  plain line (`tests/realm.rs`, `first_refuses_the_forges_blaster_and_the_forge_admits_it`,
  `first_refuses_a_thing_that_only_says_it_does_damage`). A customs line is held to the same rule
  as a refusal: plain words, checked with `resmud::is_plain`. A realm that cannot judge a thing
  says so in words and never admits it (`The forge cannot judge the blaster: its way to reason
  cannot be read.`). That includes a thing described in words its reasoning cannot follow, such
  as a property of its own made a kind of subclass, which could hide that it is a weapon
  (`The first realm cannot judge the stick: it is described in words its way to reason cannot
  follow.`; `customs_closed_for_schema_the_four_rules_cannot_follow`); a thing that says what it
  is through its realm's own word for "is a" is followed, and refused as a weapon when it is one
  (`entailment_rdfs9_follows_a_type_said_through_a_subproperty_of_rdf_type`). It also includes a
  thing described in a word that neither the core vocabularies nor its own realm's vocabulary
  explains, such as a grove thing that uses the forge's word for damage, which used to be dropped
  unread and the thing admitted (`The first realm cannot judge the relic: it is described in words
  the relic's own realm does not explain.`;
  `customs_closed_for_a_word_the_things_own_realm_does_not_explain`,
  `customs_closed_for_a_realms_word_that_leads_to_one_nothing_explains`). The sentence does not
  name the word.
- **A thing a realm refuses is not there in it, and is there again where it is admitted.**
  Crossing into a realm whose customs refuse a thing she carries is not refused: the thing stays
  behind, she is told so in a sentence, and nothing but her own character atom is written. In
  that realm her inventory, her look and a look at its name do not show it (`You see no blaster
  here.`), a drop of it is refused exactly as a drop of a thing she does not carry (`You do
  not carry the blaster: look to see what you carry.`), and a take of it exactly as a take of a
  thing that is not here (`The blaster is not here: look to see what is in the garden.`), never
  as a thing she already carries; walking back into a realm that admits it,
  it is there again (`tests/travel.rs`,
  `a_traveler_walks_from_the_forge_to_the_garden_and_back_keeping_what_she_carries`). A thing a
  realm refuses that lies in one of its rooms is not in the room's text and is refused to a take
  exactly as a thing that is not here (`The sword is not here: look to see what is in the
  garden.`; `a_thing_the_realm_refuses_is_not_in_its_rooms_and_cannot_be_taken`). A thing the
  realm cannot judge refuses a crossing in words that name it rather than being let in or left
  behind, and says to try again only when that can help
  (`a_carried_thing_no_realm_can_judge_is_named_and_never_tried_again`); a host of several realms
  does not open while a realm holds a thing no world list names, which no realm could judge; in a
  realm that admits her already, a thing whose own description stops the realm from judging it is
  not there: the look and the inventory leave it out and say everything else, and a look at its
  name, a take and a drop refuse it as a thing that is not there
  (`a_thing_the_realm_cannot_judge_is_left_out_and_the_rest_is_shown`), and so is a thing a list
  names that has no file of its own (`tests/holding.rs`,
  `a_listed_thing_with_no_file_is_left_out_and_the_rest_is_shown`; `tests/travel.rs`,
  `a_thing_with_no_file_is_left_out_in_a_world_of_several_realms`). When it is the realm's own
  rules or reasoning that cannot be read, so that nothing in it could be judged, the look and the
  inventory are refused whole (`Something went wrong in the realm: try again, and if it keeps
  happening, tell the realm's operator.`) rather than shown as empty
  (`a_crossing_whose_customs_cannot_be_judged_is_refused`). A realm that cannot judge HER stops
  her where she stands, in words that say so (`You cannot act in the garden: the first realm
  cannot judge what you are.`; `a_crossing_whose_customs_cannot_be_judged_is_refused`), except
  that she may still leave (`You go east, to the glade.`). In a world of one realm every look,
  inventory, take and drop of a thing its realm can judge reads as before.
- **In a world of more than one realm, a character the realm she stands in refuses cannot act
  there, but she can always leave** (D-17, D-19). A border judges a traveler when she crosses,
  and the realm she stands in judges her before anything she does but `go`, however she came to
  be there: her look, her inventory, what she sees, a look at a name, `take` and `drop` are
  each refused in one sentence, the realm's own words for what she is and never who plays her
  (`You cannot act in the garden: the war golem is a weapon, and the first realm admits
  none.`), and nothing is written (`tests/travel.rs`,
  `a_character_the_realm_she_stands_in_refuses_cannot_act_there`,
  `a_weapon_a_verb_makes_in_another_realms_room_cannot_act_there`). `go` is never refused
  where she stands: she walks out as anyone does (`You go east, to the glade.`), and the realm
  she goes into judges her at its border in its own words, so going into a realm that refuses
  her is refused there (`You cannot go west: the war golem is a weapon, and the first realm
  admits none.`), and nothing is written
  (`a_character_the_realm_she_stands_in_refuses_may_still_leave`,
  `a_character_the_realm_she_stands_in_refuses_leaves_only_into_a_realm_that_admits_her`). A
  realm that cannot judge her says so, and says to try again only when that can help (`You
  cannot act in the glade: the grove cannot judge what you are.`). When it is what her own file
  says that stops it, the refusal says that too, there and at every border, and does not name the
  word (`You cannot act in the glade: the grove cannot judge what you are, because you are
  described in words the core vocabulary does not explain.`;
  `a_traveler_described_in_an_unexplained_word_is_told_why`). A character the realm admits
  plays as before, and so does every character in a world of one realm.
- **The first realm's own verbs cannot make a declared weapon.** Its customs are among its
  shapes, so the verb runner refuses a verb that makes a thing that says it is a weapon, in the
  same words (`The realm's rules refuse the verb forge: the sword is a weapon, and the first realm
  admits none.`; `a_verb_cannot_make_a_declared_weapon_in_the_first_realm`). What this does not
  cover is said under Known limitations.
- **A verb cannot make a thing its realm could not judge.** A verb that would leave a thing
  described in a word nothing in its realm explains is refused before anything is written, in a
  sentence that names the thing and not the word (`The verb shine does not run, because the realm
  could not judge the gem it would leave: it is described in words the gem's own realm does not
  explain.`; `tests/refusal.rs`,
  `a_verb_that_describes_a_thing_in_a_word_its_realm_does_not_explain_is_refused`). So is a verb
  that would leave a character no realm could judge, who could act in no world of several realms
  (`The verb hire does not run, because the realm could not judge the character bob it would
  leave: it is described in words the core vocabulary does not explain.`;
  `a_verb_that_describes_a_character_in_a_word_core_does_not_explain_is_refused`).
- **In a world of more than one realm, a verb a player wrote is refused in one sentence.** Running
  it, publishing it and reading its source are each refused before anything is read or written:
  `Verbs a player wrote do not run in a world of more than one realm yet, so the verb polish does
  not run.` (`tests/realm.rs`, `a_verb_does_not_run_in_a_host_of_several_realms`), so no verb can
  write into a realm it was not written for.
- **No angle brackets in what a player reads.** The affordance list says what each action takes in
  words (`go a direction`, `a verb a player wrote, then a thing`), and the plain-text test checks
  every answer of the text face, the affordance list included, with `resmud::is_plain`.

## How it is tested

- `cargo test` plays the design's six steps through as one test on the text face, and pins the
  exact text of look, the affordance list and every refusal a test reaches, as the player reads it
  (`resmud::refusal`). It plays them twice: once as requests to the kernel (`tests/play.rs`) and
  once as the words a player types at the door (`tests/door.rs`), with the same expected text.
- The door's line loop is tested with its input and output in memory: the prompt, the answers,
  and that `quit` or the end of the input ends it.
- **No automated accessibility checker, screen reader, braille display or other assistive
  technology has been used**, and no person has played it in a terminal yet.

## Known limitations

- **No person has played at the door yet.** It has been run in a terminal by a script only, so
  how it reads at a screen reader or a braille display is untested, and so is how the `> ` prompt
  is announced.
- **Only `resmud::door` is known to call `resmud::refusal`.** The error itself still carries the
  kernel's words (with IRIs) for a programmer, so a host that builds its own door on the engine
  or the kernel, instead of using this one, must call `resmud::refusal` itself, or
  `resmud::refusal_with_help` with its own word for what you can do here. Given no word,
  a refusal says "ask what you can do here", which names no word the host may lack.
- **A kernel refusal mapped at the edge loses its specifics.** `You may not do that here` does not
  say which capability is missing, and `There is nothing by that name in this realm` does not say
  which name: the kernel's message names them only by IRI. Better words need the door to know what
  the player asked for. One refusal now names its grant: `go` checks the grant to play itself on
  every move, and its own Denied names it and where the move leads (`You may not go west: crossing
  into the garden takes the grant to play, which this session does not hold.`; within a realm,
  `You may not go east: going to the garden takes the grant to play, which this session does not
  hold.`; `tests/travel.rs`, `a_move_within_a_realm_takes_the_grant_to_play_itself`). A session
  with no grant to play at all is still refused by the capability floor, which names none.
- **A visitor offered nothing gets an empty answer to `help`**, which the door prints as an empty
  line rather than a sentence.
- **Only the door's own words are read in any case.** A verb a player wrote, a thing and a
  direction are the realm's names, which are lowercase, so `Polish lamp`, `look Lamp` and
  `go East` are refused, each with a sentence saying how to spell it.
- **The REPL's grammar at the door can narrow a session.** `sink urn:host:login …` (the engine's
  own login) lowers the session to what it names, and never above the player's capability; a
  player who does it is refused until `sink urn:host:logout`.
- **What a player typed is echoed in quotation marks** (`"Lamp!" is not the name of a thing`); how a
  screen reader reads the quotation marks is untested.
- **Most sentences name a thing by its key, not its label.** Only the shapes' refusal, what a
  realm's face shows and what a crossing leaves behind read a thing's words; the rest use its key
  (`the lamp`), which is the same word in this realm but need not be in another.
- **A face renames a thing, but `take`, `drop` and `look` still take its own name.** In the
  grove the forge's blaster reads as a wand, yet `drop wand` is refused (`You do not carry the
  wand: look to see what you carry.`) where `drop blaster` works, and `look wand` sees nothing
  where `look blaster` describes the wand. A player who reads only the face has no way to learn
  the word that acts. Whether a face should also name the key, or the words should take the
  face's name, is a decision for the travel design, with a portal's own correspondence (its open
  decision 5); nothing is built for it here. A raw line at the door reads a thing's own atom,
  never its face: in the grove, `source urn:resmud:thing:id:blaster:description` answers the
  blaster's own description where `look blaster` describes the wand (found by the phase 4
  review, beside its WR-03). A raw line still reaches only a thing the realm she is in admits.
- **A signature's verdict is not shown to a player.** A tampered verb and one signed by someone
  else get the same sentence; which key or hash failed is in the verdict, not the refusal.
- **While a take or a drop is in flight, the thing is briefly listed in both places.** A look
  between the two writes sees it in the room and with the taker. The sentence a player reads after
  a lost race or a failed move is tested; what someone else sees during that moment is not.
- **The shapes cover only what a verb writes.** A realm's own files, written by its operator, are
  not checked. The check reads `sh:targetClass`, a predicate `sh:path`, `sh:minCount`,
  `sh:maxCount`, `sh:not` over a class and `sh:message`, and a shape that uses anything else
  refuses every write in plain words that name it (`The realm's rules refuse the verb polish: the
  realm's shapes use pattern, which this check can't read yet.`), rather than letting a write pass
  unchecked. So does a shape built from what the check reads but where it cannot apply it (`the
  realm's shapes use what a character carries, which this check can't read yet.`). A shape on a
  class reaches its subclasses, so a kind of item a realm declares still needs its description,
  and a thing not typed as a thing at all is refused rather than passed (`the ghost is not said to
  be an item, so the realm's rules cannot check it`). A forbidden class reads `can't be an
  artifact`, with the article its first letter takes.
- **The verb runner does not reason.** It checks a verb's atom as written, with no entailment, so
  in the first realm a verb can still make a club that only says it does damage
  (`the_runner_does_not_reason_so_a_verb_still_makes_a_thing_that_only_says_damage`). The first
  realm's customs, which read the club's closure, refuse that same club.
- **A world of several realms is not yet played at a door.** It serves no affordance list
  (`urn:resmud:affordance` means one realm's list), and no verb a player wrote runs there.
- Live updates (a room's text changing as its contents change) will need a way to pause them (WCAG
  2.2.2). This build pushes nothing: text changes only when the player asks again.

## Contributing

Read this file before changing any output listed above. Keep a refusal a sentence that says what is
wrong, where, and what to do. Say in the pull request what was tested, with what, and what was not.

## Reporting a barrier

[Open an issue](https://github.com/bsletten/resmud/issues/new?labels=accessibility) with the
`accessibility` label (the link sets it when GitHub lets you add labels; otherwise a maintainer adds
it): what you were doing, what happened, and your terminal, editor or browser and any assistive
technology, if you are comfortable sharing them. Anything security-sensitive goes through
[private vulnerability reporting](https://github.com/bsletten/resmud/security/advisories/new).
**We acknowledge a report within 7 days**, and promise nothing further.

## Change history

| Date | Change |
|---|---|
| 2026-11-03 | First version, with the repository. |
| 2026-11-03 | The first playable build: what its text face emits, the rules it now holds and how they are tested. |
| 2026-11-03 | Refusals in plain words, mapped at the edge by `resmud::refusal`; no angle brackets in the affordance list. |
| 2026-11-04 | The first door, the `ikigai` REPL (`resmud::door`): its words, `help` and `what` for what you can do here, a refusal shown as `resmud::refusal` and never the error, and only plain text printed. |
| 2026-11-07 | A word that names no verb is refused as such (`There is no verb called dance.`), before the verb's author is read (resmud#53). |
| 2026-11-07 | Refusals at the door name its word for what you can do here (`type help to see what you can do here`), through `resmud::refusal_with_help` (resmud#54). |
| 2026-11-07 | `look` and a thing describes it, and the door's own words are read in any case (resmud#55). |
| 2026-11-07 | Where things are moved into atoms of their own (resmud#52): a lost race and a move that stopped halfway each say so in a sentence, and a thing is never lost silently. |
| 2026-11-08 | `look` and a name describes only what the looker can see, a thing, a character or the room, and says `You see no lamp here.` for anything else, whether it exists elsewhere or nowhere (resmud#56). |
| 2026-11-08 | A room's things and an inventory are listed by label, then by name, the same way every time; the limitation that they were in no promised order is gone (resmud#58). |
| 2026-11-08 | A raw `source`, `sink` or `exists` line at the door reaches only what a player's corridor exposes, and refuses a name out of sight as `look` does; the limitation that the REPL's grammar read past `look` is gone (resmud#63). |
| 2026-11-21 | A room's exits are listed by bearing, then by name, the same way every time (resmud#60). |
| 2026-12-03 | A player who loses a race for a thing never keeps it, and is never told the thing is in two places when it is not (bsletten/resmud#19). |
| 2026-12-03 | A verb that would place a thing someone already holds is refused, naming the thing and never the holder: `The lamp is already somewhere else, so the verb stash does not run.` |
| 2026-12-03 | The shapes refuse what `sh:maxCount` and `sh:not` forbid, in the shape's own words or a plain default (`the blaster must have no damage`, `the sword can't be a weapon`), and refuse every write while they use a constraint the check cannot read, naming it. |
| 2026-12-04 | The shapes reach a subclass of their target, refuse a thing that is not typed as one, say `an` before a vowel, and refuse every write while a shape uses what they read in a place they cannot apply it, naming it. |
| 2026-12-03 | A character's atoms live beside `realm/`, outside every realm, and a verb that would change a character that exists is refused unless it runs for that character's own player: `The verb rename would rewrite bob's character, and only bob's own player may change it once it exists.` |
| 2026-12-04 | A verb cannot hand a thing to a character whose carries file was never written, unless the same verb creates that character: `The verb gift would change what bob carries, and only bob's own player may change it, or the verb that creates bob.` |
| 2026-12-04 | One player sending the same move twice at once no longer loses the thing (`You already carry the lamp.`); a verb that would put one thing in two places is refused (`The verb scatter would put the pebble in two places, so it does not run.`); a holder the world's list does not name is still seen by that check; and a read that kept changing is refused in words, never with a file's name. Two verbs at once can still place one thing twice: an open decision, said above. |
| 2026-12-04 | The promise that a move never loses a thing now says exactly what holds: a move that stops halfway leaves the thing in two places, never none. A take and a drop of a thing already in two places, sent at once, can still lose it, said above (bsletten/resmud#24). |
| 2026-12-04 | Realms side by side: each realm's customs say what it refuses of a thing in plain lines, judged by the thing's closure (its entailment), never who carries it; the first realm admits no weapon, by entailment at customs and by declaration in its own verbs; in a world of several realms a verb a player wrote is refused in one sentence (`Verbs a player wrote do not run in a world of more than one realm yet, so the verb polish does not run.`). |
| 2026-12-04 | Travel between realms: a portal joins two realms, and `go` across it runs the border, each refusal one plain sentence, the grant to play named in its Denied. A thing the destination's customs refuse stays behind (`You go west, to the garden. The blaster stays behind in the grove.`): not shown, taken or dropped in that realm, and there again where it is admitted; a thing customs cannot judge refuses the crossing in words. A take that finishes against a place she has left is said above. |
| 2026-12-04 | A traveler is judged at a border for what it is, never who: a war golem that only says it does damage is refused at the garden in the realm's own words (`You cannot go west: the war golem is a weapon, and the first realm admits none.`). Each realm shows a thing from elsewhere by its own default face, with a label and a text description, or as it is; what stays behind is said by the word the player saw in the realm she leaves (`The wand stays behind in the grove.`), and the limitation that it was said by the thing's own label is gone. A face renames a thing while the words still take its own name: said above. |
| 2026-12-05 | In a world of more than one realm, a character the realm she stands in refuses can always leave: `go` is never refused where she stands, only at the border of the realm she goes into, in that realm's own words. Everything else she might do there is refused in one sentence (`You cannot act in the garden: the war golem is a weapon, and the first realm admits none.`). |
| 2026-12-22 | A verb that would leave a thing its realm could not judge is refused before anything is written: `The verb shine does not run, because the realm could not judge the gem it would leave: it is described in words the gem's own realm does not explain.` |
| 2026-12-22 | A realm's customs no longer admit a thing described in a word its own realm does not explain: they say they cannot judge it (`The first realm cannot judge the relic: it is described in words the relic's own realm does not explain.`). |
| 2026-12-22 | A room's text lists every thing `take` can pick up there, whatever its file says it is: a dropped blaster, which calls itself only an energy lance, was missing from the room (`Nothing here can be taken.`) while `take blaster` still worked (`tests/holding.rs`, `a_dropped_thing_is_in_the_rooms_text_whatever_its_atom_calls_it`). |
| 2026-12-22 | A thing its realm cannot judge, because of a word in its own description, is left out of the look and the inventory, which say everything else; before, travel's customs would have refused the whole look over it (`tests/travel.rs`, `a_thing_the_realm_cannot_judge_is_left_out_and_the_rest_is_shown`). |
| 2026-12-23 | A verb that would leave a character no realm could judge is refused before anything is written, as one that would leave such a thing is; and a thing its realm cannot judge has no face there, so it is still left out of the look and the inventory without hiding the rest. |
| 2026-12-23 | Moves and verbs in one world run one at a time, so two sent at the same moment read as one after the other. A take and a drop of a thing in two places no longer lose it (bsletten/resmud#24), two verbs no longer place one thing twice, a verb that creates a thing is no longer refused in a file's own words because another did so at the same moment, and a take can no longer finish against a place she has left: the limitation that said so is gone. |
| 2026-12-23 | A thing a room or a character's list names that has no file is left out of the look and the inventory, which say everything else; before, the whole look was refused over it. A character whose own file is what stops a realm from judging her is told so (`You cannot go west: the first realm cannot judge what you are, because you are described in words the core vocabulary does not explain, so you did not go.`); she is still refused. |
