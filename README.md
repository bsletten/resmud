# ResMUD

Shared, programmable worlds on [ikigai](https://github.com/ikigai-rs). A world you can program
from inside itself: make an object, write a verb on it, and everyone else's world changes live.
Building the world is the play.

ResMUD is built on a resource-oriented kernel, and most of the game is naming:

- **An object is a resource**, named by a URN (`urn:resmud:room:id:kitchen`). The world is a
  graph you can query.
- **Permissions are capabilities**, and they only ever narrow down a chain of calls. A verb a
  player writes runs under no more authority than its author holds.
- **What you can do here is the list of actions your capability allows.** That list is the
  parser: there is no hidden thing to click and no command to guess.
- **The world is live.** A room's description is derived from what is in it, so taking a thing
  changes what everyone sees, with no code that rewrites a description.
- **Text is the canonical face.** Every room answers in plain text first; any richer view is
  derived from the same graph.

The core vocabulary (`rm:` and `rms:`) is [resmud-vocab](https://github.com/bsletten/resmud-vocab),
CC0.

## Status

The first playable build, designed in
[docs/design/smallest-playable.md](docs/design/smallest-playable.md): one realm, its text face, and
one signed verb a player wrote. Its first door is the `ikigai` REPL (`ikigai-engine` 0.3), opened
for one player as `resmud::door`. Play the sample realm at a prompt with:

```text
cargo run --example door
```

and type `look`, `help`, `go east`, `take lamp` or `quit`. The door also takes the REPL's own lines
(`source urn:resmud:look`, `sink urn:resmud:verb:name:take lamp`), over the names a player's corridor
exposes, and prints only plain text.

- **The realm is files.** `realm/first/` holds the sample realm: the realm atom, its shapes, two
  rooms, a lamp and an author, as Turtle. A character belongs to no realm, so alice's atom and
  what she carries live beside `realm/`, in `character/` and `carries/`; a verb may create a new
  character there, and only a character's own player may change it once it exists. The tests
  copy all three into a scratch directory.
- **Three realms.** The repository holds three realms, `realm/forge/`, `realm/grove/` and
  `realm/first/`, beside `character/` and `carries/`, each with its own shapes, world list,
  vocabulary and named entailment. `resmud::kernel_of` hosts several in one kernel, and each
  realm's customs judge a thing by what its entailment says the thing is: the first realm
  admits no weapon.
- **Portals.** `portal/`, beside `realm/`, holds the ways between realms, which only the
  operator writes: one from the forge's smithy to the grove's glade, and one from the glade to
  the first realm's garden. A portal opens only when both realms' atoms accept it. `go` across
  one runs the border ([travel.md](https://github.com/bsletten/resmud/pull/18)) and writes only
  the traveler's own atom: a thing the destination's customs refuse stays behind, unseen and
  unmoved there, and is there again on the way back. The border also judges the traveler
  herself, for what she is and never who: a war golem that only says it does damage is a weapon
  by entailment, and the garden refuses it.
- **Faces.** Each realm has a default face (`realm/{realm}/face.ttl`, sealed) that shows a thing
  from elsewhere in its own words: in the grove, the forge's blaster reads as a wand. A face is
  computed from the thing's closure and that one realm's face, never from another face, and
  customs never read it ([travel.md](https://github.com/bsletten/resmud/pull/18), "Why faces
  never stack").
- **Almost everything is a name.** Most of the realm's names are rules over other names (stored
  queries, text templates, `urn:kernel:actions`, the plan's transreption). Code is where a
  composition cannot say no or cannot be confined: `go` (its border included), `take` and `drop`,
  the verb runner, one query adapter, the endpoints that serve the stored queries, templates and
  vocabularies, a thing's closure and customs in a realm, the home realm and the realm a
  character is in, what a look at a name sees, and where things are. Each says why in its docs.
  The door is code too: a host's face, which maps a player's words to REPL lines.
- **Tested:** the design's six-step "Done means" as one test, played both against the kernel and
  through the door, every refusal in its table, and that a move recomputes the room text by cutting
  a golden thread. See `tests/`.
- **Not built yet:** a telnet door, a portal's own face for a thing (its correspondence), writing a
  portal from play, a Turtle face for the world as one graph, placing a thing a verb creates,
  and any way to pause the live text.
## Accessibility

How this repository approaches accessibility, what it emits that people read, and how to report a
barrier: [ACCESSIBILITY.md](ACCESSIBILITY.md).

## License

Code is licensed under either of [Apache License, Version 2.0](LICENSE-APACHE) or
[MIT license](LICENSE-MIT), at your option.
