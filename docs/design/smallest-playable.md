# The smallest playable thing

The first build of ResMUD: **one realm, the text face, and one signed verb a player wrote.** It was
chosen by build-readiness, not by excitement: every piece already exists in a published ikigai
crate, and the build is mostly naming. It proves four things and nothing else:

1. **The selection funnel is the parser.** What you can do here is `urn:kernel:actions` under your
   capability; there is no parser.
2. **The world is live.** A room's text is derived from its contents, so taking a thing changes
   what everyone sees, with no code that updates a description.
3. **A player can program the world.** A verb a player wrote, signed by its author, runs under no
   more authority than its author holds.
4. **The text face is complete.** Everything the game can say, it says in `text/plain`.

Out of scope for this build: instances, a second realm, travel, the LLM game master, the economy,
any graphics. Each is its own design thread, for later.

This document describes the build **as built**
([PR 2](https://github.com/bsletten/resmud/pull/2)). The first version of the design was wrong in
a few places, and building it showed where; [What the build changed](#what-the-build-changed) says
what changed and why.

## Resource map

Names are singular, the type first, and every partition is by a named key. The realm's
directory is `realm/first/`. A character's two atoms are not in it: a character belongs to no
realm (travel decision 1), so its atom and what it carries live beside `realm/`, outside every
realm, in `character/` and `carries/`. A realm is opened at the directory that holds all three
(`Realm::new(id, base)`), and both of the character directories must exist there, since the realm
serves them as file mounts and a mount whose directory is missing serves nothing.

| set | name | kind | how |
|---|---|---|---|
| realm | `urn:resmud:realm:id:{realm}` | **atom** (`realm.ttl`) | the realm's label, the IRI of its shapes, and the actions its manifold allows (`rml:allows`, each with the door pattern it matches and the line the affordance list shows) |
| realm shapes | `urn:resmud:realm:id:{realm}:shape` | **atom** (`shape.ttl`) | SHACL: what may exist here. The first rule is the accessibility floor: every item, character and room has an `rm:description` |
| room | `urn:resmud:room:id:{room}` | **atom** (`room/{room}.ttl`) | `rms:Room`, its label, `rm:description`, its exits (`rms:exit` → `rms:bearing`, `rms:leadsTo`). It does **not** say what it contains |
| room contents | `urn:resmud:room:id:{room}:content` | **atom** (`content/{room}.ttl`), read by code | what lies in the room: one `<room> rms:contains <thing>` triple per thing. Things only: a character's place stays in its own atom. A file that is not there reads as an empty graph (see [Missing holding atoms](#missing-holding-atoms)) |
| thing | `urn:resmud:thing:id:{thing}` | **atom** (`thing/{thing}.ttl`) | `rm:Item`, its label, `rm:description`. It says **nothing** about where it is, so a move never rewrites it |
| character | `urn:resmud:character:id:{character}` | **atom** (`character/{character}.ttl`, beside `realm/`, outside every realm) | `rm:Character`, its label, `rm:description`, and where it is (`<room> rms:contains <character>`). It does **not** list what it carries. A verb may create one; once it exists, only that character's own player may change it |
| carried things | `urn:resmud:character:id:{character}:carries` | **atom** (`carries/{character}.ttl`, beside `realm/`, outside every realm), read by code | what the character carries: one `<character> rm:carries <thing>` triple per thing. A file that is not there reads as an empty graph. Like the character's atom, only its own player may change it once it exists |
| author | `urn:resmud:author:id:{author}`, `…:key` | **atom** (`author/{author}.ttl`, `author/{author}.pub.pem`) | the author's registered key (`rml:key`) and the grant their verbs run under (`rml:grant`, game tokens such as `urn:cap:resmud:write:thing`) |
| world | `urn:resmud:world` | **atom** (`world.txt`, a list of names) | the realm's atoms, the contents and carries atoms included. The union is `urn:sparql:*`'s own: each listed graph is loaded and the default graph is their union. No question the game asks reads it any more; a verb that creates an atom adds it here. A realm's world list is now one of several (`urn:resmud:realm:id:{realm}:world`, `realm/{realm}/world.txt`); travel's design is [travel.md](https://github.com/bsletten/resmud/pull/18) |
| place | `urn:resmud:character:id:{character}:place` | composition | the stored `place` query over the character's atom alone; answers the room's key |
| carried graphs | `urn:resmud:character:id:{character}:carries:graph` | composition | the stored `carries-graph` query over the carries atom alone: that atom's name and the name of each thing it lists, one per line |
| inventory | `urn:resmud:character:id:{character}:inventory` | composition | the stored `inventory` query over the carried graphs: the carries atom and the things in it, never the world; one sentence per thing, by label and then by name |
| contents graphs | `urn:resmud:room:id:{room}:content:graph` | composition | the stored `content-graph` query over the contents atom alone: that atom's name and the name of each thing it lists |
| room parts | `urn:resmud:room:id:{room}:description`, `…:exit`, `…:content:line` | composition | stored queries: description and exits over the room's atom alone, the exits one row per exit by bearing and then by name, joined into one sentence; the contents line over the contents graphs (the contents atom and the things in it, never the world), one sentence per thing, by label and then by name |
| thing description | `urn:resmud:thing:id:{thing}:description` | composition | the stored `description` query over the thing's atom alone |
| character description | `urn:resmud:character:id:{character}:description` | composition | the stored `description` query over the character's atom alone |
| what a character sees | `urn:resmud:character:id:{character}:sees` | composition | the stored `sees` query over `…:sees:graph`: the room it is in, what that room contains, the characters there (itself included) and what it carries, one name per line. The ONE resource `look` and a name reads; see [What a character sees](#what-a-character-sees) |
| sight graphs | `urn:resmud:character:id:{character}:sees:graph` | composition | the `sees-graph` template: the character's atom and carries atom, its place's contents atom, and every character the world lists |
| characters | `urn:resmud:world:character` | code | the character names `urn:resmud:world` lists, one per line |
| look at a name | `urn:resmud:character:id:{character}:look:name:{name}` | named request | `urn:resmud:seen`, given the name and what the character sees |
| seen | `urn:resmud:seen` | **refusing view** (code) | the description of the thing, character or room of that name in `sees`, or `You see no lamp here.` for every other name |
| room text | `urn:resmud:view:room:id:{room}` | composition | `urn:iki:fn:compose` fills the `room` template with the three room parts; `text/plain` |
| look | `urn:resmud:look` | **alias rule** in the personal corridor | → `urn:resmud:character:id:{character}:look`, which fills the `look` template with the room text and the inventory. The room is a reference to the character's place, which the kernel settles to the place's answer, so no code reads it |
| manifold | `urn:resmud:manifold` | named request | `urn:kernel:actions` as Turtle, under the caller's capability |
| affordance | `urn:resmud:affordance` | composition | the stored `affordance` query over the manifold and the realm atom: the realm's allowed actions that the caller's own manifold offers, one line each |
| go | `urn:resmud:verb:name:go` | **Sink edge** (code) | decides, writes **one** atom (the character's) with the stored `relocate` CONSTRUCT and `if-match` the version it read first, or refuses. Each attempt reads that version, then her place, and judges the whole way from that fresh read: the exit, the room it leads to (one this world holds, in a realm it hosts: a dangling exit is refused, never walked into) and, into another realm, the border (the grant to play, the one portal both realms accept, the destination's customs over the traveler herself and then over what she carries, what it refuses staying behind); a lost write throws the attempt away and judges again from where she is now. The border is [travel.md](https://github.com/bsletten/resmud/pull/18)'s |
| take, drop | `urn:resmud:verb:name:{take\|drop}` | **Sink edge** (code) | each decides and writes **two** atoms, where the thing goes (the stored `put` CONSTRUCT) and then where it was (`remove`), each with `if-match`; see [The two-write move](#the-two-write-move) |
| verb source | `urn:resmud:verb:id:{verb}:source` | **atom** (`verb/{verb}.sexpr`) | the verb as an s-expression; writable, which is how a player publishes it |
| verb signature | `urn:resmud:verb:id:{verb}:signature` | **atom** (`verb/{verb}.sig.ttl`) | the author's `ikigai-sign` signature graph over the source |
| verb author | `urn:resmud:verb:id:{verb}:author` | **atom** (`verb/{verb}.author.txt`) | the key of the author who claims the verb |
| verb plan | `urn:resmud:verb:id:{verb}:plan` | **transreption** | the source compiled to a graph by `urn:rdf:from-sexpr` (`ikigai-sexpr`); golden-threaded from the source |
| verb | `urn:resmud:verb:id:{verb}` | **Sink edge** (code) | verify, clamp, check sealed names, check the shapes, write |
| query adapter | `urn:resmud:query` | code | a stored query with one name bound, answered as text lines (see below) |
| stored text | `urn:resmud:query:id:{query}`, `urn:resmud:template:id:{template}` | code serving data | the stored queries (`assets/query/*.rq`) and templates (`assets/template/*.txt`), each at a name |

The local terms (`rml:` = `urn:resmud:term:name:`) are `rml:grant`, `rml:key`, `rml:shapes`,
`rml:allows` and `rml:pattern`, kept under ResMUD's own URN until a `resmud-vocab` change gives
them a published home. The plan's placeholder `urn:resmud:argument:name:target` names the thing a
verb is run on.

Of the realm's 39 names, 28 are rules over other names and 11 are code. The two atoms of where
things are moved from views to code with resmud#57, so that a missing one reads as empty. `urn:resmud:look` and
`urn:resmud:look:name:{name}` are not counted, because they live in the personal corridor.

### Spaces

- **Personal corridor.** `resmud::corridor(character)` is a named scope whose alias maps
  `urn:resmud:look` to that character's look, so `look` takes no argument: it means *here, for
  me*, and `urn:resmud:look:name:{name}` to that character's look at one name. A door injects it on every request (`Kernel::issue_in`). A player's principal is their
  character's own name, so the edges read the actor from the capability.
- **Realm corridor: not built as a corridor.** The one realm is the kernel's root space, mounted at
  `urn:resmud:`. A second realm would be a second scope over the same names.
  A second and third realm are now hosted beside the first, in one kernel over the same names
  (`resmud::kernel_of`), each realm's own resources under its own name; the travel design is
  [travel.md](https://github.com/bsletten/resmud/pull/18). Each realm also shows a thing from
  elsewhere by its own default face (`urn:resmud:realm:id:{realm}:face`), computed from the
  thing's closure there and never from another face; inventory, a room's things and a look at a
  name read it, and at home a thing is shown as it is.
- **Sealed names.** The verb runner refuses (Denied) any plan that writes a name under
  `urn:resmud:realm:` (the realm atom and its shapes) or `urn:resmud:author:`, before anything is
  written, and no player's capability holds a file write on `realm.ttl`, `shape.ttl` or `author/`.
  Changing what may exist, or who may write, is legislation, not play. A player may write
  `character/` and `carries/`, beside `realm/`, but a verb may only create another character's
  atoms there, never rewrite them: once a character exists, only its own player may change it.
- **The realm's internals** run in a `Level`. Each atom's public name is a Source-only view, so a
  caller cannot write an atom by its name (`sink urn:resmud:thing:id:lamp` is Unsupported), and the
  files (`urn:file:*`) are unreachable from outside the realm (Unresolved).
- **Later:** the instance corridor (an ephemeral resolution of the realm under a party) and the
  as-of corridor (the realm before a contested change).

### Views

`text/plain` is the canonical face and the accessible one: every room answers in text, and the
manifold is always a list, so nothing is ever a hidden clickable. A Turtle face (`as=text/turtle`)
for agents is not built yet.

**The first door is the `ikigai` REPL** (`resmud::door`, ledger resmud#34): `ikigai-engine`
0.3.0's `Engine` over the realm's kernel, opened for one player under their capability, sealed
there, and with every request in their personal corridor. `cargo run --example door` plays the
sample realm at a prompt. The door takes the words the affordance list and the refusals teach,
and maps each, as text, to the REPL line that names an existing resource:

| a player types | the door issues |
|---|---|
| `look` | `source urn:resmud:look` |
| `look lamp` | `source urn:resmud:look:name:lamp` |
| `help` or `what` | `source urn:resmud:affordance` |
| `go east`, `take lamp`, `drop lamp` | `sink urn:resmud:verb:name:{go,take,drop} …` |
| `polish lamp` (any other first word) | `sink urn:resmud:verb:id:polish lamp` |
| `source …`, `sink …`, `exists …` | the line itself, over the names a player's corridor exposes (see [What a raw line can reach](#what-a-raw-line-can-reach)) |
| `quit` | leaves |

The door's own words are read in any case (`Look`, `GO east`). A verb a player wrote, a thing and
the REPL's grammar keep their case, because the realm's names are lowercase keys: `look Lamp` is
refused as `take Lamp` is, by the door itself, so a volume that folds case cannot answer it
differently from one that does not.

It prints plain text only: a refusal is `resmud::refusal_with_help` of the kernel's typed error
with the door's word `help` (the door's resolver keeps each line's first error, because the engine
hands a frontend only its own message, which names resources by IRI), and an answer that is not
plain, such as the Turtle of `urn:resmud:manifold`, is withheld with a sentence saying so. The
refusals name `help` because the word is the door's: `resmud::refusal` alone says "ask what you can
do here", so a host with its own door is never handed a word it lacks. `tests/door.rs` replays the six steps
of [Done means](#done-means) through the door with the same expected text; `tests/play.rs` still
plays them against the kernel.

### Why each piece of code is code

- **go, take, drop** (`src/edge.rs`): each changes state and can refuse, and a refusal is part of
  its contract. A generic composer cannot say *no*. Everything else each one needs is a name: the
  actor's place, where an exit leads and whether an atom holds a thing (stored queries), and each
  rewritten atom (the stored `relocate`, `put` and `remove` CONSTRUCTs). The edge decides, orders
  the writes, and writes the answers to the files: one for `go`, two for `take` and `drop`.
- **The verb runner** (`src/runner.rs`): it checks a signature, intersects two capabilities and
  writes a patch, and every step can refuse before anything is written. Each step exists already
  (`urn:sign:verify`, the kernel's attenuation, a Sink); the runner joins them. One piece of it is
  a mapping: an author's grant is written in game tokens (`urn:cap:resmud:write:thing`), because a
  realm file cannot name host paths, so the runner maps each token to the file-system scope it
  stands for under the realm's directory, then attenuates the caller's capability to that set. The
  verb runs under no more than both hold, and the file write runs under the clamp, so `ikigai-fs`'s
  path ACL refuses a second time.
- **The atoms of where things are** (`src/holding.rs`): a room's contents and what a character
  carries are views onto their files like every other atom, except that a file that is not there
  reads as an empty graph. The fallback is taken on the file's own NotFound and nothing else, so
  the empty answer hangs from that file's thread and the write that creates the file recomputes
  whatever read it; a denial still fails. `urn:iki:fn:compose`'s `||` is the nearest composition,
  and it falls back on any failure of its marker, a denial included, so a reader who may not read
  the file would be told the room is empty. These two are bound before the resource map, whose
  room and character views would otherwise take `kitchen:content` as a room's key.
- **What a character looks at** (`src/sight.rs`): `urn:resmud:seen` says *no*, the same way for a
  thing in another room as for a name that exists nowhere, which no composition can; and
  `urn:resmud:world:character` keeps the character lines of `urn:resmud:world`, a text list,
  because nothing in a named request filters lines.
- **The query adapter** (`urn:resmud:query`, `src/query.rs`): every question the game asks (where am
  I, what is here, where the east exit goes) is a stored query with one name in it, bound at a name
  like `urn:resmud:room:id:{room}:exit`. A named request can fix an argument as a value, a
  reference, a reference template, or the whole text a variable captured. But `urn:sparql:select`
  takes a query's variables only as a JSON object (`bindings=`), and nothing in between builds that
  object. Splicing the name into the query text would be the injection `bindings=` exists to
  prevent. So the adapter takes `subject` as a name (`xsd:anyURI`), binds it as `?subject`, and
  answers the `?line` column as plain text, one value per line, in the query's own order (or
  joined by `separator`: the contents and inventory lines join their sentences with a space). It answers text itself because
  there is no `text/plain` SPARQL results format, and `ikigai-fn`'s `each` HTML-escapes every value
  it splices, which would put `&#39;` into a text face. It reads nothing itself, so it is exactly as
  cacheable as what it read. A named request that could bind a capture as a SPARQL term, plus a
  plain-text results face, would retire it.
- **The endpoints serving stored queries and templates** (`src/text.rs`): they serve `assets/` at
  names, so a composition can name a query or a template and a golden thread can hang from it. They
  are data, not logic. They are code only because a file that ships inside the crate has no other
  way to become a name. They are cacheable for good.
- **The stored-query shapes check** (`assets/query/validate.rq`, run by the runner): the realm's
  shapes are enforced by a stored SPARQL query, not a SHACL engine, because `ikigai-shacl` is not on
  ikigai-core 0.3 yet. The query reads a SHACL Core fragment, and says which: `sh:targetClass`, a
  predicate `sh:path`, `sh:minCount`, `sh:maxCount` (including `sh:maxCount 0`), `sh:not` over one
  `sh:class` on a node shape, and an `sh:message` that is a string. One UNION branch per
  constraint, one plain line per violation: the thing's label or key, then the shape's
  `sh:message` or a default, "needs at least 1 description", "can carry at most 1 label", "must have no damage" (for `sh:maxCount 0`), "can't
  be a weapon". A thing is of the class an `sh:not` forbids when it is typed as that class or as a
  class that reaches it through `rdfs:subClassOf*` in the candidate's graphs (the atom and the
  shapes), and a shape applies to a thing typed as its `sh:targetClass` the same way, so a
  subclass the shapes declare is held to the class's rules, the description floor included; the
  full closure is travel's per-realm entailment, later. A thing, character or room whose own
  triples do not type it as `rm:Item`, `rm:Character` or `rms:Room` (directly or through a
  subclass) is refused, since no shape would target it ("the ghost is not said to be an item, so
  the realm's rules cannot check it"). The check fails closed: a shape that uses anything else
  refuses every write, naming it ("the realm's shapes use pattern, which this check can't read
  yet"), from a second stored query, `assets/query/unsupported.rq`. So does a construct made of
  predicates the check reads but placed where it does not reach them: a count on a property shape
  with its own target, or on a shape with no path; an `sh:not` on a shape with no target; a
  path of `rms:contains` or `rm:carries`, which no candidate atom can answer, since a holder's
  type and what it holds are in different atoms; a count that is not a whole number of zero
  or more; and an `sh:message` that is not a string, plain or with a language tag, which the check
  cannot put in a sentence ("the realm's shapes use a message that is not words, which this check
  can't read yet"). Every violation has a line all the same: one whose message the check cannot
  say reads "the sword breaks one of the realm's rules", because a violation with no line would
  be dropped and its write would pass. The runner runs both
  over each candidate atom in a confined corridor that holds only the candidate and the shapes, so
  the check can read nothing else, and joins their lines, because one stored query cannot run
  another. When `ikigai-shacl` moves to core 0.3, the runner calls it instead and the queries go.

- **The door** (`src/door.rs`): a host's face, which no name can be, because nothing in the
  kernel reads a terminal. It is the engine plus two pieces. A word table maps a player's words
  to REPL lines, as text, and adds no game logic. A resolver puts every request in the player's
  corridor and keeps each line's first typed error, because the engine hands a frontend its own
  message, never the error.

Everything else is a name over a file, a query, a template or an alias.

## What the build changed

Building it showed the first design was wrong, or silent, in these places:

- **Where things are has atoms of its own** (since resmud#52; the first build put a thing's
  location in the thing's own atom). The design said both that each move writes one atom and that
  a room elsewhere stays cached when a thing moves. Both cannot hold, and the first build chose the
  one write: every room's contents then depended on every thing's atom, so taking the lamp made
  every room recompute. As built now, `<kitchen> rms:contains <lamp>` lives in the kitchen's
  contents atom (`content/kitchen.ttl`) and `<alice> rm:carries <lamp>` in alice's carries atom
  (`carries/alice.ttl`), so `take` and `drop` write those two atoms and `go` writes only the
  character's. A take recomputes only what read one of the two: the kitchen's contents line and
  room text, and alice's inventory. A room elsewhere, its text included, and the lamp's own
  description stay cached. A test pins exactly this split (`tests/play.rs`,
  `a_take_recomputes_only_what_read_the_two_atoms_it_wrote`). See
  [Decided: option 1](#decided-option-1-a-contents-atom-per-room).
- **A character's place stays in its own atom.** Characters are not listed in a room's contents
  atom, so `go` stays one write and a character's place reads one atom. The cost is that "who is
  here" is not a question over one atom, and `…:sees` (resmud#56) pays it by reading every
  character's atom; see [What a character sees](#what-a-character-sees).
- **A verb can place a thing it creates.** The runner names the atom a plan triple writes by its
  subject, except a triple that places a thing: `<room> rms:contains <thing>` writes the room's
  contents atom and `<character> rm:carries <thing>` the character's carries atom. So a grant can
  cover where things are (`urn:cap:resmud:write:content`) without covering the rooms themselves,
  and the sample author's grant does. A plan only ADDS to a contents or carries atom; taking a
  thing out of a room stays the moves' job. And it adds only a thing no one else holds: before
  any write, the stored `held` query (`urn:resmud:query:id:held`, built on `holds`) reads the
  plan and every other atom of where things are, listed from the realm's `content/` and
  `carries/` directories rather than the world's list (which a character written by hand is
  missing from), and a plan that places a thing another room contains or another character
  carries is refused as Conflict ("The lamp is already somewhere else, so the verb stash does not
  run."), naming the thing and the verb, never the holder, whom the player may not see. A plan
  that places one thing with two holders is refused the same way ("The verb scatter would put the
  pebble in two places, so it does not run."), even a thing the plan creates. Placing a thing
  where it already is runs, and a thing the same plan creates and places once is held nowhere yet
  (`tests/holding.rs`). The check reads before the runner writes, so it does not stop two verbs
  run at the same moment: see [Open decision: one claim per
  thing](#open-decision-one-claim-per-thing). The runner writes a created thing
  before the atom that places it, so a failure between them leaves a thing nowhere, never a room
  listing a thing that does not exist (`tests/play.rs`,
  `a_verb_can_create_a_thing_and_place_it_here`).
- **A verb can place a character it creates** (resmud#61). A character's place is the triple
  `<room> rms:contains <character>` in the character's OWN atom, so the runner names that
  triple's atom by its object, the character, not its subject, the room: hiring bob into the
  kitchen writes `character/bob.ttl` (and bob's new carries atom), both create-only and beside
  `realm/`, never the kitchen's atom or its contents atom, and needs
  `urn:cap:resmud:write:character`, not `…:write:room`. The place is written in the same atom as
  the character, so there is no moment when one exists without the other. A character is in one
  room, so for a character that exists the plan's place REPLACES the one its atom said: a verb
  that may write characters can move its caller's own character without an exit, as it can
  rewrite anything else about it (`tests/holding.rs`,
  `a_verb_that_creates_a_character_can_place_it` and
  `a_verb_that_places_a_character_replaces_where_it_was`). Moving another character that exists
  is that character's own player's to do (next bullet but one).
- **A verb writes with `if-match` too** (resmud#62). The runner reads each atom's version before it
  patches it, and writes every atom that exists with `if-match` that version, as the moves do. A
  take, a drop or another verb that wrote the atom meanwhile fails the write as Conflict, and the
  runner reads the atom again, patches it and checks it against the shapes again (up to four
  times), so a verb that places a thing in a room never writes back a lamp someone just took.
  An atom it could not write after four tries refuses the verb as Conflict, and the atoms written
  before that one stay written: a thing the verb created may be nowhere, as after any failure
  between its writes. `tests/move.rs` races a verb placing a pebble against a take of the lamp
  from the same room and checks that neither write is lost.
- **A character's atoms belong to no realm, and only its own player changes them once they
  exist** (travel decision 1; EXIT-01, EXIT-02). Alice's atom and what she carries moved from
  `realm/first/` to `character/alice.ttl` and `carries/alice.ttl`, beside `realm/`, so leaving a
  realm is only a change of place: no realm has to let a character go. The realm reaches them by
  two file mounts beside `realm/`, under the names it always used (`urn:file:character/{c}.ttl`,
  `urn:file:carries/{c}.ttl`), inside its `Level`, so the moves, `holding` and the runner did not
  change their names and no caller outside the realm reaches them. A character a verb creates is
  written there too (`tests/holding.rs`,
  `a_character_a_verb_creates_is_written_outside_every_realm`). A player may write both
  directories, which is what lets a verb create a new character (a verb writes no more than its
  caller holds). So the rule is **create yes, overwrite no, and only with the character**: the
  runner writes a character's atom, or what it carries, create-only (`if-none-match=*`,
  `ikigai-fs` 0.4.2) when it does not exist yet, and rewrites one that exists only when the
  caller acts as that character (`Capability::acts_as`). For another character, a verb creates
  its atom only while nothing of it exists (no carries file either), and creates what it carries
  only in the plan that creates the character: a character whose carries file was never written
  is still a character, since holding reads that file as empty (review WR-02). Anything else is
  refused as Denied before any write ("The verb rename would rewrite bob's character, and only
  bob's own player may change it once it exists."; "The verb gift would change what bob carries,
  and only bob's own player may change it, or the verb that creates bob."), so no verb rewrites,
  moves or hands a thing to a character that exists unless it runs for that character's own
  player (`tests/refusal.rs`). It is Denied because it is about who is asking,
  not the state of the world (travel decision 2). The rule lives in one function in the runner's
  patch step, judged before the held guard and the shapes, and again on every retry; a create
  that loses to another writer is read again and judged as the atom that now exists. The moves
  need no such check: they only ever write the mover's own atoms, named from the caller's own
  principal. It is code because no stored query sees who is asking, only a request carries a
  write condition, and only an endpoint can refuse. Only the moves and the runner write a
  character's atoms: no raw request does. A raw `sink` to another character's public name, to
  what it carries, or to either file's name writes nothing, at the door and on the kernel under a
  player's capability; what a character carries, and what a room contains, answer only a read,
  and refuse a `sink` as Unsupported rather than answer it as one (`tests/door.rs`,
  `a_raw_sink_at_the_door_cannot_write_another_characters_atoms`; `tests/refusal.rs`,
  `a_raw_request_cannot_write_another_characters_atoms`).
- **A missing holding atom reads as empty, and the game never leaves one missing** (resmud#57).
  After resmud#52, a room with no `content/{room}.ttl` or a character with no `carries/{c}.ttl`
  made `look` fail with NotFound, and a verb that created a room did not create its contents. Both
  halves are built, because each covers what the other cannot. See
  [Missing holding atoms](#missing-holding-atoms).
- **Two rooms, not one,** because an exit has to lead somewhere: a kitchen, and a garden east of
  it.
- **The author has an atom.** The design did not say where a verb's author is recorded. As built, a
  verb has a third atom (`…:author`) naming its author's key, and the realm registers each author
  (`urn:resmud:author:id:{author}`, with `…:key`). The runner checks the signature against the
  registered key of the author the verb names, so a false claim fails as Denied. The author's atom
  also holds the grant the author's verbs run under.
- **Files, without a watcher.** The atoms are files on `ikigai-fs`'s cacheable mount, so every
  write through the kernel cuts exactly that file's thread. But `ikigai-fs` 0.4.0 has no watcher,
  so an edit made outside the kernel (an operator changing a room's file by hand) is not seen until
  something cuts its thread. The decision below assumed a watcher.

## Missing holding atoms

A realm written by hand, or one from before resmud#52, can lack a room's contents atom or a
character's carries atom. Two rules cover it (`tests/holding.rs`):

- **It reads as empty.** The atom's public name answers an empty graph when its file is not
  there, on that file's own NotFound only: a room nobody wrote holds nothing and a character
  carries nothing, while a room or a thing with no atom of its own is still not there, and a
  reader who may not read the file is still refused. The empty answer is cached, hanging from the
  file's thread, and the first write that creates the file cuts it.
- **The game creates it.** A verb that creates a room writes the room's contents atom after the
  room, and one that creates a character writes its carries atom after the character: empty, or
  holding what the plan places there. Each is a write like any other, so the author's grant and
  the caller's capability must cover both: creating a room needs `urn:cap:resmud:write:room` and
  `urn:cap:resmud:write:content`, or the verb is refused before anything is written. The first
  take or drop into a room or character with no holding atom creates it.

A verb that creates a character can say where it is: the placing triple
`<room> rms:contains <character>` is written to the character's own atom (see
[What the build changed](#what-the-build-changed)).

## Economics

- **Cacheable:** the room text and its parts, the place, the inventory, the affordances, the plan,
  and the stored queries and templates. Affordances are keyed by the capability fingerprint, so one
  player's list never leaks into another's.
- **What a move recomputes.** A move cuts the threads of the atoms it wrote, and everything that
  read one of them recomputes on its next read; nothing else does:
  - after a `take` or a `drop`: the room's contents line and room text, and the mover's inventory
    (the room's contents atom and the mover's carries atom);
  - after a `go`: the mover's place, and so their look; and what EVERY character sees, because
    who is here reads every character's atom (see
    [What a character sees](#what-a-character-sees)).

  Every other room, its text included, every other inventory, and the moved thing's own description
  stay cached. A verb that rewrites a thing also recomputes the contents line of the room it is in
  (or the inventory of whoever carries it), because those read the thing's atom for its label and
  description. Recomputing is lazy: a room nobody looks at costs nothing until someone does.
- **Cache entries.** More, smaller resources means more entries: a scan of every room in a
  300-room realm holds about 6,000 entries (it held about 4,500 before), above ikigai-core's
  default bound of 4,096. With the default bound such a scan evicts, and a look whose answer was
  evicted recomputes (about 17 ms, below). A host serving a realm that large sets the bound
  (`Kernel::with_cache_policy`).
- **A verb that places a thing** reads every atom of where things are in the realm (each room's
  contents and each character's carries, listed from the `content/` and `carries/` directories,
  never from the world's list), through the stored `held` query, before it writes: whether a
  thing is held anywhere is a question over all of them. The answer is cached by those atoms, so
  it recomputes only after a move or a verb wrote one. A verb that places nothing reads none of
  them.
- **Never joined into a cached resource:** anything uncacheable. There is no LLM in this build.

## Refusals

| case | error |
|---|---|
| `go north` where there is no north exit | **Conflict**: the state says no |
| `go east` along an exit to a room this world does not hold, or that no hosted realm's list names (a dangling exit) | **Conflict**: "You cannot go east: that way leads nowhere this world holds." |
| `go` across a border: no portal both realms accept, two of them, a session without the grant to play, customs that refuse the traveler herself, customs that cannot judge what she carries | **Conflict**, or **Denied** naming the grant (the border is [travel.md](https://github.com/bsletten/resmud/pull/18)'s; `tests/travel.rs`) |
| `take lamp` when the lamp is not here, is carried already, or does not exist | **Conflict** |
| `drop lamp` when you do not carry it | **Conflict** |
| a take or a drop that loses a race for the thing (someone else moved it first), or whose atoms kept changing | **Conflict**: "Someone else took the lamp first: …" |
| a take or a drop that stopped between its two writes | **Conflict**, saying the thing is in two places and which move puts it right |
| a verb that would place a thing another room contains or another character carries | **Conflict**: "The lamp is already somewhere else, so the verb stash does not run.", never naming the holder |
| a direction, thing or verb that is not a name | **InvalidArgument** |
| a caller who plays no character, or a principal that is not a character | **Denied** |
| a move or a verb without `urn:cap:resmud:play` or `urn:cap:resmud:verb:run` | **Denied**, by the declared capability floor |
| `look` and a name the looker does not see, whether it exists elsewhere or nowhere | **NotFound**: "You see no lamp here." |
| a raw line at the door naming a thing, room or character the player does not see | **NotFound**: "You see no lamp here.", the same as `look` |
| a raw line at the door naming what a player's corridor does not expose | **Unresolved**: "There is nothing by that name in this realm." |
| a verb nobody published (`dance`), checked before its author or its thing | **NotFound**: "There is no verb called dance." |
| a verb whose signature fails, or that names no author or an unknown one | **Denied** |
| a verb that writes what its author's grant and its caller's capability together do not cover | **Denied** |
| a verb that would rewrite, move or hand a thing to a character that exists, run by anyone but that character's own player | **Denied**: "The verb rename would rewrite bob's character, and only bob's own player may change it once it exists." (or "…would change what bob carries, …") |
| a verb that would write a sealed name | **Denied** |
| a thing created without a text description | **InvalidArgument** from the shapes (the accessibility floor) |
| a verb whose atom carries more than a shape's `sh:maxCount` allows, or is of a class a shape's `sh:not` forbids | **InvalidArgument**, in the shape's `sh:message` or a plain default: "the blaster must have no damage", "the sword can't be a weapon" |
| a verb that would leave a thing or a character its realm cannot judge, such as one described in a word the realm's vocabulary does not explain | **InvalidArgument**, naming the thing: "the verb shine does not run, because the realm could not judge the gem it would leave: it is described in words the gem's own realm does not explain" |
| a verb run while the realm's shapes use a constraint the check cannot read | **InvalidArgument**, naming it: "the realm's shapes use pattern, which this check can't read yet" |
| a verb whose source is not a `(graph …)`, or that writes nothing | **InvalidArgument** |
| a verb that needs a thing and is given none, or a blank one | **MissingArgument** |
| `go`, `take` or `drop` given no word, or a blank one | **MissingArgument** |
| writing an atom by its public name | **Unsupported** |
| reading or writing the realm's files from outside it | **Unresolved** |

Every row is tested in `tests/refusal.rs`, `tests/play.rs`, `tests/move.rs`, `tests/holding.rs` or
`tests/customs.rs`,
including the verb runner's two quieter paths, a verb name that is not a name and a plan that
writes nothing (PR 4). A refused request writes nothing. A blank word counts as a word left out because the `ikigai` REPL sends a
`sink` with nothing after its target as empty content, never as none.

## Done means

One test plays this through, on the text face (`tests/play.rs`,
`the_smallest_playable_thing_plays_through_on_the_text_face`), and it passes. A second plays the
same steps as the words a player types at the door, with the same expected text (`tests/door.rs`,
`the_smallest_playable_thing_plays_through_the_door`):

1. `look` lists the room's description, its exits, and the lamp.
2. `take lamp`; `look` again: the lamp is gone from the room's text, and the character carries it.
   The room text was recomputed because its thread was cut, not because anything rewrote it: the
   room's own atom is byte-for-byte unchanged.
3. A player publishes `polish`, signed. `polish lamp` changes the lamp's description.
4. A copy of `polish` with one byte changed is refused (Denied).
5. A verb that tries to write the realm's shapes is refused (Denied).
6. Creating a thing with no description is refused by the shapes.

## Built on

All published on ikigai-core 0.3: `ikigai-core` 0.3.0, `ikigai-fs` 0.4.0 (the atoms are files),
`ikigai-sexpr` 0.4.0 (the verb language), `ikigai-sign` 0.5.0 (signatures), `ikigai-fn` 0.10.0 (the
templates), `ikigai-sparql` 0.5.0 and `ikigai-rdf` 0.5.0 (the queries and the union),
`ikigai-vocab` 0.3.0, and `ikigai-engine` 0.3.0 with `ikigai-resolve` 0.3.0 (the door). The vocabulary is `resmud-vocab` (`rm:` and `rms:`).

## Decided (2026-11-03)

- **The verb language: s-expressions**, compiled to a graph patch through `ikigai-sexpr`, which is on
  core 0.3 today. Steel (`ikigai-lisp`, where the builtins are the kernel verbs) can follow once it
  moves to core 0.3; TypeScript and WebAssembly verbs after that.
- **The first door: the `ikigai` REPL.** Built (above). A line-protocol telnet door comes after
  this build.
- **Where the atoms live: files under a realm directory**, through `ikigai-fs` and golden-threaded by
  its watcher; `ikigai-store` once it is on core 0.3, if a realm outgrows files.

## The two-write move

A take or a drop writes two atoms, where the thing goes and where it was, and files have no
transaction. So:

- **The destination first.** The edge writes the atom the thing joins, then takes it out of the
  atom it leaves. A failure between the two leaves the thing listed in both places, never in
  neither. The player is told so in plain words, with the move that puts it right ("The move did
  not finish: the lamp is in two places now, with you and in the kitchen; drop it to put it
  right."), and that move does: dropping a thing the room already lists only takes it out of the
  carries atom. `tests/move.rs` simulates the failure (a capability that may write what a
  character carries but not what a room contains) and pins both files and the sentence.
- **A compare-and-swap on both writes.** `ikigai-fs` 0.4.1 honors `if-match` on a Sink: the file is
  replaced only while it is still the version the content id names, checked under a lock on its
  directory, and otherwise the Sink is refused as Conflict. The edge reads each atom's version,
  then judges and rewrites that version. A destination that changed is read again and the move
  retried (up to four times; nothing has been written yet). A source that changed is read again
  too: if the thing is still there it is taken out of the new version; if not, someone else moved
  it first, so the edge takes it back out of the destination and refuses the move ("Someone else
  took the lamp first: look to see what is in the kitchen."). `tests/move.rs` runs two players
  taking one lamp at once, on two threads, for a dozen rounds, and checks that exactly one holds it
  each time. In practice both players' first writes land and one loses the second, so the test
  goes through the lost-race path every round.
- **A lost race ends holding nothing.** A move that does not take the thing out of its source
  gives back what it added: whether someone else moved it first or the source kept changing, the
  edge takes the thing back out of the destination by an `if-match` write alone, never skipped on
  a read saying it is not there (removing a thing an atom does not list rewrites the atom as it
  was), and refuses the move. It gives back only what its own write added (`put` says whether
  the version it wrote over already listed the thing). When one player sends the same take
  twice at once, both write the lamp into one carries atom; before this rule, the second, whose
  write added nothing, took back the lamp the first had put there, and the lamp was nowhere. A
  move also reads, before it writes, whether the destination lists the thing already: one that
  did is mending a move that stopped halfway, and takes the thing out of its source; one that
  did not, but whose `put` finds the thing there, met another move putting it there since it
  looked, leaves the source to that move, and is refused as one with nothing left to do ("You
  already carry the lamp."; `tests/move.rs`,
  `one_player_moving_one_thing_twice_at_once_never_loses_it`). Only a write that truly failed
  leaves the thing in two places and says so.
  The race this closes (issue #19): reading the source's version ended in `Conflict` when the
  winner had just replaced the file and the kernel had not yet cut `ikigai-fs`'s cached read of
  it, and the loser was told "two places" and kept the lamp the winner had. A version read that
  ends in `Conflict` is now read again, and a move it still stops is refused as one that kept
  changing. `tests/move.rs` runs four players at once for 32 rounds as well.
- **What is left.** While a move is in flight the thing is briefly listed in both places, so a look
  in that moment sees it twice. A version read from a cache that another process's write made
  stale (two kernels on one realm directory, which the design does not do) fails every `if-match`
  and refuses the move after four attempts, rather than writing over that process's change.
  Two verbs placing the same unheld thing at the same moment can both land, one in each place,
  because the runner's `held` check and its write are not one step; a verb racing a move has the
  same window. Two opposite moves of a thing already listed in two places have one too: a take
  and a drop sent at once can each mend, and together leave the thing in no atom
  (bsletten/resmud#24). Both are the same [open decision](#open-decision-one-claim-per-thing). Each judgment
  also trusts that an atom's composition, read after its version, is no older than that version;
  one older would pass the `if-match` with content built from before it. That is read from
  `ikigai-fs`'s docs and not reproduced.
  A store with transactions (`ikigai-store`, once it is on core 0.3) would make the move one write.
- **Creating an atom is create-only.** Every write that creates a file, by a move or by the
  verb runner, carries `if-none-match=*`, which `ikigai-fs` 0.4.2 honors: the file is written
  only if none is there, and another writer's file created first is answered as Conflict, with
  nothing written. The move or the runner then reads the file that is there and writes over that
  version with `if-match`, as after any lost race, so a thing another writer placed in a room's
  new contents atom is never replaced. Before review WR-08, a move's first write into a room or
  character with no holding atom, and a verb's new thing, room or contents atom, went
  unconditioned, and a file created between the read and the write was replaced.

## Open decision: one claim per thing

**Open, for Brian (phase 3 review, CR-02).** A thing is in one place only as far as the writes
that place it can be ordered, and today they cannot all be. The moves are ordered by `if-match`
on the two atoms they write, and a lost race gives back what it put. A verb is checked by the
`held` query and then written, and the check and the write are not one step: two verbs run at
the same moment each read the other's atom before the other writes it, both pass, and both
write, one placing the pebble in the kitchen and one in the garden. A review probe did this in
30 rounds of 30. A verb racing a move has the same window, read from the code and not
reproduced. EXIT-03 ("a thing can never be held twice") is partial until this is decided.

**More evidence: a take and a drop at once (bsletten/resmud#24).** The moves have a window of
their own once a thing is listed in two places, and it loses the thing rather than doubling it.
After a take stops halfway, alice carries the lamp and the kitchen still lists it. If she then
sends `take lamp` and `drop lamp` at the same moment, each move reads the lamp already where it
is going, so each takes the path that mends a move that stopped halfway: it takes the lamp out
of where it was, and where it was is where the other move means to leave it. Both answer
success, and no atom lists the lamp. The phase 3 verification probe did this in 24 rounds of
24 with the mend rule above and in 23 of 24 on main before it, so it is older than that rule;
run one after the other, the two moves leave the lamp in the kitchen. Each write is current against its own file,
so `if-match` cannot see it, for the same reason it cannot see two verbs. Under the claim
proposed below, the two moves would rewrite one file, the lamp's claim, and one of them would
lose that write before it took the lamp out of anything. It is logged as an issue rather than
fixed on its own, since what closes it is this decision.

**More evidence: a take during her own crossing.** A `take` reads where she is, then moves the
thing; if her own `go` lands between the two, the take can finish against a room she has left,
and the thing ends up in what she carries in the realm she walked into. Nothing gets past customs
that way, since what she carries is judged again where she is, but it is the same family: a move
that cannot see another move's write to a different atom (her character atom). Under the claim,
the take would still win or lose on the thing's one file; seeing her place change would take the
character atom's version in the same judgment. Recorded, not built around (ACCESSIBILITY.md,
Known limitations).

**Why `if-match` on one file cannot close it.** `ikigai-fs` compares a Sink's `if-match` with the
one file it writes, under a lock on that file's directory. The two placements write two
different files (`content/kitchen.ttl`, `content/garden.ttl`), so each compare passes against a
file the other never touched. No write here names both files, and there is no transaction over
two. Writing, then checking again and giving back (the moves' pattern) narrows the window
without closing it: between a verb's write and its give-back the thing is listed twice, a move in
that moment can carry the second copy off where the give-back no longer finds it, and two verbs
that each see the other both give back, so neither runs.

**Proposed (not built): a claim atom per thing**, `urn:resmud:thing:id:{thing}:holder`, the file
`holder/{thing}.ttl`, saying which atom of where things are holds the thing. Every placement,
by a move or a verb, first wins the claim: it reads the claim's version and rewrites it with
`if-match` (or creates it with `if-none-match=*` for a thing no one has claimed), and only then
writes the holding atom. Two placements of one thing then write ONE file, so exactly one wins
and the other is refused as Conflict before it places anything. A move would rewrite the claim
from its source to its destination the same way. The costs: every move and every placing verb
writes one more atom; the claim and the holding atom can disagree after a failure between their
writes, so one of them has to be named the truth and the other repaired from it; and a realm
written by hand needs its claims made once. The decision is whether to build it, or to accept the
window until a store with transactions (`ikigai-store` on core 0.3) makes a placement one write.

## Decided: option 1, a contents atom per room

**Decided by Brian on 2026-11-07 (resmud#52), and built.** In the first build a thing's location
lived in its own atom, so any move made every room recompute its contents, and each recompute ran
the `content` query over the whole world. The three options were a contents atom per room (and a
carries atom per character), an inverted location index, or accepting the cost. Option 1 was
chosen because it is the only one that also lets a verb place what it creates, and it keeps every
dependency honest, with no thread a writer must remember to cut. Its cost is the two-write move,
settled above.

**Measured** before and after, on a generated realm of 300 rooms in a line and 300 things
(`tests/scale.rs`, ignored by default; `cargo test --release --test scale -- --ignored
--nocapture`), on an Apple M5 Max (18 cores, 128 GB), release build, medians of 9 rounds. Each
round reads every room's text, then alice's look, takes a thing, looks, reads a room far away,
drops the thing and looks again. The before numbers ran the same harness against main with the
first build's realm shape:

| read | before, default cache | after, default cache | before, unbounded | after, unbounded |
|---|---|---|---|---|
| a look, nothing moved | 26 µs | 17.5 ms | 23 µs | 8 µs |
| a look right after a take | 46.9 ms | 7.4 ms | 44.7 ms | 7.3 ms |
| a look right after a drop | 47.0 ms | 7.2 ms | 44.4 ms | 7.4 ms |
| a room elsewhere, right after a take | 23.5 ms | 18 µs | 22.4 ms | 19 µs |

- A look right after a move is about six times faster, and a room elsewhere no longer recomputes
  at all: it is a cache hit, about a thousand times faster. Before, every room recomputed after
  every move, so a scan of all 300 rooms after one move cost about 7 s; now it recomputes one.
- The "after, default cache" look with nothing moved is eviction, not invalidation: the scan of
  every room needs about 6,000 cache entries, above the default bound of 4,096 (see
  [Economics](#economics)). With a bound that evicts nothing it is 8 µs.

**For resmud#56** (should `look X` see only what is here): option 1 made it cheap, and it is built;
see [What a character sees](#what-a-character-sees).

## What a character sees

**Decided by Brian on 2026-11-08 (resmud#56), and built.** Without magical or assistive technology,
a character can look only at what is with it. `urn:resmud:character:id:{c}:sees` names exactly
that: the room the character is in, what that room contains (its contents atom, and the characters
whose own atoms place them there, the looker included), and what the character carries. It is one
cacheable resource, and `look` and a name goes through it: `look lamp` at the door is
`urn:resmud:look:name:lamp` in the player's corridor, then
`urn:resmud:character:id:{c}:look:name:lamp`, then `urn:resmud:seen` with the character's `sees`,
which answers the description of what is listed by that name. A name it does not list gets the one
refusal, `You see no lamp here.`, so `look` cannot tell a thing elsewhere from a thing nowhere.
`tests/sight.rs` pins this, two worlds compared byte for byte.

- **The thing, the character, then the room,** where a name is shared: a thing, because that is
  what `look` read before it could name anything else.
- **Bare `look` is unchanged.** It reads the character's place and that room's text directly: it
  says where you are, and binoculars do not move you.
- **What a move recomputes.** `sees` reads the character's atom and carries atom, the contents atom
  of its own room, and every character's atom. A `take` or a `drop` recomputes the `sees` of the
  mover and of whoever else shares the room, and no one else's. A `go` recomputes every character's
  `sees`, everywhere, lazily on their next `look` and a name, because a character's place is said
  only by its own atom, so "who is here" has no room-sized atom to hang from
  (`tests/sight.rs`, `a_take_or_a_drop_recomputes_only_what_read_the_atoms_it_wrote`). A presence atom
  per room would confine a `go` to the two rooms it touches, and would make `go` a three-atom write
  like `take`; it is not built, because this build chose one write for `go`.
- **Remote viewing is a separate item, and this is its seam.** Because what a character sees is one
  resource and `urn:resmud:seen` reads nothing else about where things are, a space that a magic
  eye, a camera or binoculars switches on for one character can rebind or extend `…:sees` for that
  character, layered over the realm's rule rather than changing it. `tests/sight.rs` pins this with
  a corridor that rebinds it.

### What a raw line can reach

**Built for resmud#63.** The door takes the REPL's own `source`, `sink` and
`exists` lines, and those named resources directly, so a player could read a thing's description
from anywhere, past the rule above. The door now judges every name a raw line gives it, its target
and each name it passes by reference (`k=<urn:…>`), which the kernel reads before the endpoint
runs:

| a name | at the door |
|---|---|
| `urn:resmud:look`, `…:look:name:{name}`, `urn:resmud:affordance`, `urn:resmud:manifold`, `urn:resmud:verb:*` | issued |
| anything of the player's own character | issued |
| a reading of a thing, room or other character: `urn:resmud:{thing,room,character}:id:{key}`, its `…:description`, `urn:resmud:view:room:id:{room}`, … | issued if the player's `…:sees` lists it, otherwise **NotFound**, the sentence `look` gives |
| what a character carries, sees or looks at, for a character that is not the player's | not issued, even for one the player sees: **Unresolved**. Sight shows a character's description |
| anything else: `urn:resmud:seen`, `urn:resmud:query`, `urn:resmud:world`, `urn:sparql:*`, `urn:kernel:*`, … | not issued: **Unresolved** |

- **`…:sees` stays the one list.** The door reads it in the player's corridor, so a corridor that
  widens it (remote viewing, resmud#59) widens raw reads with it, and a character it does not list
  is refused the way `look` refuses it.
- **Why this is the door's and not a corridor's.** A corridor is consulted for every sub-request
  too, so a rule standing in for `urn:resmud:thing:id:{t}` in the player's corridor would also stand
  in for the realm's own reads of that atom, and the room's contents line would stop answering.
  Only the door's resolver sees a player's own requests and nothing else. The allow-list is short
  and closed, because `urn:resmud:seen` takes the list it judges by as an argument, and the
  published modules (`urn:sparql:*`, `urn:iki:fn:*`) read any name they are given.
- **The operator's access is separate.** A host that runs the realm issues on the kernel with its
  own capability (`Kernel::issue_in`), and no gate stands there: the rule is the door's, for a
  player. `resmud::corridor` is unchanged.
