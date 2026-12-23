# Travel: portals between realms

**A proposal whose decisions 1-3 Brian decided on 2026-11-05, and this build built; decisions 4-8
are still open, and decision 9 Matt decided on 2026-12-05 and proposed to Brian.** See
[Decided](#decided-2026-11-05) and [Open](#open-decisions-for-brian). Proposed by Matt Stine, on
Brian's travel notes as hub summarized them in `talk-matt` (2026-11-04). What is still open is open
to being wrong.

The second build of ResMUD: **three realms, two portals, and one traveler who crosses with what
she carries.** It proves five things and nothing else:

1. **Mechanics are the hub, theme is a face.** A thing that crosses keeps its mechanics
   byte-for-byte; only how it is presented changes.
2. **A realm's shapes are its customs.** The border is a reasoning step, a shapes check and a face,
   with four outcomes: admitted as is, admitted with a new face, left behind, or traveler refused.
3. **Inventory is a resolution, not a container.** Nothing moves when you cross. What you carry is
   asked again in the realm you are in, and a thing that does not resolve there is simply not
   there. Walk back and it is.
4. **A portal is a named resource with an author.** It names the realms it joins and can carry
   its own correspondence: how a thing from one side should look on the other. It can rename;
   it can never reclassify.
5. **Translation never stacks.** A face is always computed from the hub. A thing that crosses
   two borders is not a translation of a translation.

Out of scope for this build: instances, as-of resolution, promotion, verbs that cross (a signed
verb from one realm run in another), attestations and reputation, the OWL slice beyond what is
named below, and any way to legislate (open a border, change a realm's shapes) from inside the
game. Each is its own thread.

## The play, in one walk

Three realms, each a directory under `realm/`:

| realm | what it is | its customs |
|---|---|---|
| `forge` | a machine shop on a station | admits anything with a description |
| `grove` | an old wood where light is a craft | admits weapons, presents its own face for them |
| `first` | the existing kitchen and garden, made violence-free | refuses `rm:Weapon`; its action list has no attack |

Alice starts in the forge, carrying the lamp and a `forge:EnergyLance` (a laser blaster:
`rm:damage 4`, `rm:range 30`). The forge has a portal to the grove, and the grove has a portal
to the garden.

- **forge → grove.** The blaster crosses **with a new face**: in the grove it is a wand of
  searing light, `rm:damage 4`, `rm:range 30`. The lamp crosses **as is**.
- **grove → garden.** The garden refuses `rm:Weapon`. The blaster is **left behind**: `go` says
  so, in plain words, and succeeds. Alice carries the lamp; `look` and her inventory say
  nothing of a blaster or a wand.
- **garden → grove.** The blaster resolves again, as the wand. No escrow, no write.
- **A war golem tries the garden.** Its own atom says `rm:damage 6`. `rm:damage` has domain
  `rm:Weapon`, so the golem *is* a weapon by the garden's entailment, whether its author said so
  or not.
  **Traveler refused.**

## Resource map

Names follow `smallest-playable.md`: singular, the type first, partitioned by a named key.

| set | name | kind | how |
|---|---|---|---|
| realm | `urn:resmud:realm:id:{realm}` | **atom** (`realm/{realm}/realm.ttl`), sealed | as today, plus `rml:accepts` naming each portal the realm accepts, and `rml:entailment` naming the realm's entailment (below). Opening a border is legislation, on both sides |
| realm shapes | `urn:resmud:realm:id:{realm}:shape` | **atom**, sealed | as today, plus the realm's customs: shapes over **core** classes only (`sh:targetClass rm:Weapon`, `sh:maxCount 0` or a `sh:not`), so a border never needs a realm's dialect |
| entailment | `urn:resmud:realm:id:{realm}:entailment` | **stored CONSTRUCT**, sealed, named by the realm's atom (`rml:entailment`) | the realm's own reasoning, run in the confined corridor. The first realm's is RDFS's four rules (rdfs2 domain, rdfs3 range, rdfs7 subproperty, rdfs9 subclass), using property paths such as `rdfs:subClassOf*` and `rdfs:subPropertyOf*` for chains. A later realm may point at the OWL 2 RL closure of the `ikigai-reason` crate instead (decision 3). Changing it is legislation, as the shapes are |
| realm face | `urn:resmud:realm:id:{realm}:face` | **atom** (`realm/{realm}/face.ttl`), sealed | the realm's default presentation, per core class: `rm:RangedWeapon` shows here as `grove:Wand`, with a label and a description template. Brian's "the destination presents your things in its own terms" |
| portal | `urn:resmud:portal:id:{portal}` | **atom** (`portal/{portal}.ttl`) | `rml:joins` two exits, one in each realm (each an ordinary `rms:Exit` whose `rms:leadsTo` names a room in the other realm), `rml:author`, and its correspondence (below) |
| correspondence | inside the portal's atom | data | entries `source class → destination class, label, description`, e.g. `forge:EnergyLance → grove:WandOfSearingLight`. Each destination class must already exist in the destination's vocabulary: a portal names the destination's canon, it never adds to it |
| home realm | `urn:resmud:thing:id:{thing}:realm` | composition | the realm whose directory holds the thing's atom. Answered from `world.txt`, which becomes one list per realm |
| closure | `urn:resmud:realm:id:{realm}:closure:thing:id:{thing}` | composition | the realm's entailment run over the thing's atom, core and the thing's home vocabulary, **projected to core terms**. This is the hub. In this build all three realms point at RDFS's four rules, so a thing's closure is the same in each, and customs always reads the closure in the realm doing customs, so a realm with weaker reasoning cannot carry a thing past a stronger realm's customs. The realm key in this name is Matt's proposal, built here, following decision 3 (per-realm entailment makes a thing's closure depend on the realm asking), not part of what Brian decided |
| customs | `urn:resmud:realm:id:{realm}:customs:thing:id:{thing}` | composition | the realm's shapes run over the thing's closure in that realm, alone (the confined corridor the verb runner already uses). Answers admitted or refused, with the shape's message |
| listing | `urn:resmud:realm:id:{realm}:listing:thing:id:{thing}` | endpoint (code: no composition catches a refusal) | what a room's text and an inventory read of each thing: the customs answer, or nothing when the thing's own description stops the realm from judging it, so that thing is left out and the rest is shown. A realm whose rules or reasoning cannot be read is still an error, never an empty room |
| face | `urn:resmud:realm:id:{realm}:face:thing:id:{thing}` | **transreption** | the thing's closure presented in the realm: the joining portal's correspondence if it names the thing's class, else the realm's default face for its core class, else the thing as it is. Golden-threaded from the thing's atom, the portal and the realm face |
| character | `urn:resmud:character:id:{character}` | **atom** (`character/{character}.ttl`, beside `realm/`) | the character's own atom, in no realm's directory (decision 1). `go` writes it and nothing else, and a character a verb creates (resmud#61) is written here too |
| carries | `urn:resmud:character:id:{character}:carries` | **atom** (`carries/{character}.ttl`, beside `realm/`) | what the character holds, one triple per thing (resmud#52), outside every realm with the character (decision 1). The things it names keep their home realm. The directory is Matt's proposal, built here, not part of Brian's decision: decision 1 puts this atom outside every realm, and this row says where. It keeps its own kind's directory, `carries/`, not a path under `character/`, because `WRITABLE_KINDS` (`src/lib.rs`) names each writable kind after the directory its files live in |
| place | `urn:resmud:character:id:{character}:place` | composition; in a host of several realms, **code** | the room the character's own atom places her in. In a host of several realms it is answered only where that room's realm admits her, by its customs over her own closure, as at a border (D-17), and is a refusal otherwise. Every way she plays but `go` reads it first, so a realm judges her where she stands, not only where she crosses. `go` reads where she stands from her own atom, by the stored `place` query, and is judged at the border of the realm she goes into (D-19, decision 9). Code because it says no |
| inventory | `urn:resmud:character:id:{character}:inventory` | composition | changes: what the character carries, each through **its own realm's** customs and then its face. A refused thing does not appear. Nothing is written |
| room text | `urn:resmud:view:room:id:{room}` | composition | changes the same way: every thing in the room is shown by its face in the room's realm |
| go | `urn:resmud:verb:name:go` | **Sink edge** (code) | gains the border: when an exit's `rms:leadsTo` is a room in another realm, it checks the joining portal is accepted by both realms, runs the traveler's own customs, and then writes **one** atom, the character's, as today. Its answer names what stayed behind |

The map lists seventeen names. Two sealed atoms gain data: the realm's (`rml:accepts`,
`rml:entailment`) and its shapes (its customs). Three are new data (entailment, realm face,
portal), and a fourth, the portal's correspondence, lives inside the portal's atom and is v2 (see
[Done means](#done-means)). Eight are new or changed rules over other names (home realm, closure,
customs, listing, face, place, inventory and room text); the closure's name now carries the realm, and the
home realm is answered from one world list per realm. Two atoms, the character's and what it
carries, move out of every realm with their names unchanged: neither name names a realm today, so
only the files move. One edge changes (`go`). No new edge; which of the rest are code, and why, is
under [Code](#code).

### Rename, never reclassify

The one rule that keeps a portal honest, checked when its atom is written (a stored ASK, the way
`validate.rq` checks the shapes today):

> A correspondence entry is refused unless the destination class and the source class have **the
> same closure in core terms**.

So a portal may present a `forge:EnergyLance` (closure: `rm:RangedWeapon`, `rm:Weapon`,
`rm:Item`, `rm:Thing`) as `grove:WandOfSearingLight` with the same closure, and may not present
it as `grove:Toy` (`rm:Item`, `rm:Thing`). A portal's author can make a thing beautiful on the
other side; they cannot make it harmless, and they cannot make it dangerous.

Customs does not depend on this rule to be safe: it always reads the hub (the thing's own closure),
never the face. The rule exists so a portal cannot *lie*: no player ever reads a face that
misstates what a thing does.

### Customs judge what you carry, never who you are

A realm's customs read the closure of each thing a traveler carries, and of the traveler as a
thing: the war golem is refused for what it is, because `rm:damage 6` makes it a weapon by
entailment. They never read who the traveler is: not their standing, history, author or name. A
question about who is asking is a question of capability, answered **Denied**, naming the missing
grant (decision 2). The Collective's rule that AI never adjudicates
belonging is this rule's source.

The shapes check (`assets/query/validate.rq`) reads `sh:targetClass`, `sh:property`, an IRI
`sh:path`, `sh:minCount`, `sh:maxCount`, `sh:not` over one `sh:class`, and `sh:message`, so a
customs shape using `sh:maxCount 0` or `sh:not` is checked. A shape that uses anything else refuses
every write (the stored `unsupported` query), rather than passing unchecked.

### Why faces never stack

A face is a function of `(thing's closure, realm, joining portal)`. It never takes another face as
input. Alice's wand in the grove is the forge's blaster presented in the
grove; if she walked on into a fourth realm it would be the forge's blaster presented there, not
the grove's wand presented there. Every border reasons to core and only to core, which is what
makes core the interlingua. The telephone game is structurally impossible.

When no portal joins a thing's home realm to the realm it is being shown in (it crossed two
borders), the realm's default face applies. A portal's correspondence only speaks for the pair
of realms it joins.

### Who writes what

| act | who | why |
|---|---|---|
| a realm accepting a portal (`rml:accepts`) | the realm's legislators (today, the operator) | opening a border changes what may exist in a realm |
| a realm's customs, entailment and default face | the realm's legislators | canon |
| a portal's atom, including its correspondence | its author, holding `urn:cap:resmud:write:portal` | play: an author may write a portal nobody accepts yet, and it does nothing until both realms accept it |
| a thing's atom | as today | crossing never writes it |

A portal is therefore an offer: anyone with the grant can propose a passage and how things
should look through it, and the realms on each side decide whether to accept it. This answers
hub's open question ("a portal as a named resource with its own author is not in the notes")
without taking presentation away from the destination: the destination's default face is
always there, and a portal can only be more specific within the destination's own vocabulary.

### Code

- **`go`** gains the border. It decides, and can refuse, so it is an edge, as today. Everything
  it reads is a name: the portal, both realms' acceptance, the traveler's customs and the customs
  of what she carries. It still writes one atom. `take` and `drop` read the customs of the realm
  she is in, so a thing the realm refuses is not there for either (`src/edge.rs`).
- **The names the border reads are code; the reasoning and the rules stay data.** Each module
  says why, and in short:
  - **closure** and **customs** (`src/customs.rs`): the entailment and the shapes are stored
    queries, but they must run confined to the graphs they name, so that nothing else a realm
    serves is read into a thing's closure, and only an invocation can confine its sub-requests.
    Customs also joins two stored queries (`unsupported`, then `validate`), which one stored
    query cannot run.
  - **listing** (`src/customs.rs`): it catches a refusal, the customs' own, for a thing whose
    description is what stops the realm, and no composition catches one.
  - **face** (`src/sight.rs`): whether the realm's face atom is read at all depends on an answer,
    the thing's home realm; its query takes the thing only as bindings, which no named request
    can build; and only an invocation can confine it to the three graphs it may read.
  - **place**, in a host of several realms (`src/home.rs`, D-17): it says no, which no
    composition can, and the realm to judge her by is an answer, which a named request cannot
    splice into the customs name it reads. A host of one realm keeps the composition.
  - **home realm** (`src/home.rs`): a realm's world list is a text, one name per line, and
    nothing in a named request filters the lines of a text.
  - **the realm she is in** (`urn:resmud:character:id:{character}:realm`, `src/home.rs`), which
    her inventory and a look at a name read: her place is an answer, and a named request cannot
    splice an answer into the name it forwards to.
  - **the realms' files** (`src/home.rs`): one kernel serves every realm's atoms under the same
    names, and which realm's directory holds a file is answered by that file's own NotFound,
    which no composition can choose by. The host checks the world lists against the directories
    when it opens, and refuses a world where they disagree.
- **Nothing else is code.** The entailment is a stored CONSTRUCT (in each realm, RDFS's four
  rules, one property path each), the shapes and the realm's face are the realm's own data, and
  inventory and room text are compositions over the customs answers (D-07).

## Economics

- **Cacheable:** closure, customs, and face, each keyed by the atoms it read. A thing's closure
  recomputes only when its own atom or its vocabulary changes, or when its realm's entailment
  changes. Its face in a realm recomputes when
  the thing, the portal or the realm face changes.
- **What a crossing recomputes:** the traveler's place, and so their look and inventory, which now
  resolve in another realm. **Nothing about the things they carry recomputes**: their closures,
  customs answers and faces in every realm were already cached or are computed lazily on first
  look. A crossing is as cheap as any `go`.
- **What a portal edit recomputes:** the faces of things from its source realm, in its destination
  realm, and nothing else.
- The caching cost of a move in `smallest-playable.md` is decided there (option 1, resmud#52):
  a room's contents and a character's carried things are atoms of their own, so a crossing that
  carries things writes only the traveler's atom, as `go` does.

## Refusals

| case | error |
|---|---|
| `go` through an exit whose portal either realm does not accept | **Conflict**: the state says no |
| a traveler whose own closure the destination's customs refuse (decision 2) | **Conflict**, with the shape's message: "you cannot go west: the war golem is a weapon, and the first realm admits none" |
| `go` without `urn:cap:resmud:play` (decision 2) | **Denied**, by `go` itself, naming the grant and where she was going, never the traveler: "You may not go west: crossing into the garden takes the grant to play, which this session does not hold." `go` declares the family `urn:cap:resmud:play*` as its floor, which any scope beginning with that text passes, so it checks the exact grant on every move (D-13): at a border before any portal or customs is read, and within a realm, once it knows where the way leads, saying "going to the garden" |
| a character the realm she stands in refuses, or cannot judge (a host of several realms) | **Conflict**, before she does anything but `go`, with the shape's message: "you cannot act in the garden: the war golem is a weapon, and the first realm admits none" (D-17). `go` is not refused there: a traveler can always leave, and the realm she goes into judges her at its border (D-19) |
| a carried thing the destination refuses | **not a refusal.** `go` succeeds, and says "the blaster stays behind in the grove" |
| a portal written with a correspondence that reclassifies | **InvalidArgument**, naming the entry |
| a correspondence naming a class the destination does not define | **InvalidArgument** |
| a portal written without `urn:cap:resmud:write:portal` | **Denied** |
| writing `rml:accepts`, a realm's customs, its entailment or its default face from play | **Denied**: sealed names, as today |
| an attack-class action in a realm whose action list omits it | not a refusal: there is no such action in the affordance list, so there is nothing to refuse. The selection funnel already does this |

A refusal by the capability floor reaches a player as "You may not do that here", which names no
grant (ACCESSIBILITY.md, Known limitations), so `go` names the grant itself, and `tests/travel.rs`
pins both sentences.

## Done means

One test walks it through on the text face:

1. In the forge, Alice's inventory lists the lamp and the laser blaster.
2. `go` into the grove. Her inventory lists the lamp and the wand of searing light. The blaster's
   atom is byte-for-byte unchanged, and the wand's closure in core terms equals the blaster's.
3. `go` into the garden. The answer says the blaster stays behind. Her inventory lists the lamp
   only. The affordance list has no attack.
4. `go` back into the grove. The wand is in her inventory again. Nothing was written but Alice's
   atom, three times.
5. A war golem with `rm:damage 6` and no declared class is refused at the garden, by entailment.
6. A portal whose correspondence presents the blaster as a toy is refused when it is written.
   **v2, not this build** (D-03): with no correspondence there is nothing to reclassify.
7. A thing with no portal between its home and the realm it is shown in gets that realm's default
   face, computed from the hub, never from another face. **Built for the default face** (D-02);
   **the portal's own correspondence face is v2**, since it waits on open decision 5. So in this
   build every face is a realm's default face, the wand of 2 and 4 included, and a portal names
   its author and the two exits it joins, and carries no correspondence (`tests/travel.rs`,
   `a_thing_with_no_portal_between_its_home_and_the_realm_shown_in_wears_that_realms_default_face`
   and `a_face_is_never_computed_from_another_face`).

## Decided (2026-11-05)

Decided by Brian on 2026-11-05, and built in this build.

1. **Where a traveler's atom lives.** A character's atom lives outside every realm, in
   `character/` beside `realm/`. The atom of what it carries lives outside every realm too, because
   exit needs both. Things keep their home realm. Both are built beside `realm/`, at
   `character/alice.ttl` and `carries/alice.ttl`; before this build they were inside the first
   realm, at `realm/first/character/alice.ttl` and `realm/first/carries/alice.ttl` (the second
   since resmud#52). Where the carries atom's directory goes is Matt's proposal, in the resource
   map's `carries` row, not part of this decision. The reason is the exit rule: a traveler is the one
   thing whose home is the crossing, and exit ("fork the realm and leave with your layer and
   characters") is always available. If a character belonged to a realm, leaving would need the
   realm to let it go; if it belongs to none, exit is only a change of place, and no realm can hold
   a character hostage.

   A consequence built, not a new decision: atoms outside every realm need a write scope outside
   the realm. A player's file-system write grant for a realm's own kinds is scoped under the
   realm's directory (`Realm::fs_scope`), so `player()` and `player_of()` also grant a write scope
   on the character's two kinds beside `realm/` (`Realm::base_scope`).
2. **Traveler refused: Conflict or Denied.** A traveler refused for what they are or carry is
   **Conflict**: the destination's shapes say no, not the caller's capability. A refusal because of
   who is asking, a missing credential or standing, is **Denied**, naming the missing grant and
   never the traveler. See the two rows in [Refusals](#refusals). Denied would read as "you lack a
   grant", which is wrong for a golem that simply is a weapon.
3. **The reasoner.** Entailment is a named per-realm resource each realm points at
   (`urn:resmud:realm:id:{realm}:entailment`), not one global reasoner. The first realm ships
   RDFS's four rules as a stored CONSTRUCT, with property paths such as `rdfs:subClassOf*` for
   chains, run in the confined corridor (`assets/query/entailment.rq`; each realm's atom names
   it with `rml:entailment`). `ikigai-reason` (OWL 2 RL; `urn:reason:closure` and
   `urn:reason:inferred`, as Brian named it) is an alternative a later realm can choose. The thin
   OWL slice from the notes stays its own thread: which OWL constructs, and whether that becomes a
   crate, is not decided here.

## Decided (2026-11-05)

Decided by Brian on 2026-11-05; not built yet.

1. **Where a traveler's atom lives.** A character's atom lives outside every realm, in
   `character/` beside `realm/`. The atom of what it carries lives outside every realm too, because
   exit needs both. Things keep their home realm. Until this is built, both are inside the first realm, at
   `realm/first/character/alice.ttl` and `realm/first/carries/alice.ttl` (the second since
   resmud#52). Where the carries atom's directory goes is Matt's proposal, in the resource map's
   `carries` row, not part of this decision. The reason is the exit rule: a traveler is the one
   thing whose home is the crossing, and exit ("fork the realm and leave with your layer and
   characters") is always available. If a character belonged to a realm, leaving would need the
   realm to let it go; if it belongs to none, exit is only a change of place, and no realm can hold
   a character hostage.

   A consequence to build, not a new decision: atoms outside every realm need a write scope outside
   the realm. Today a player's file-system write grant is scoped under the realm's directory
   (`Realm::fs_scope`, granted in `player()`), so building decision 1 must also give the player a
   write scope on the character's atoms beside `realm/`.
2. **Traveler refused: Conflict or Denied.** A traveler refused for what they are or carry is
   **Conflict**: the destination's shapes say no, not the caller's capability. A refusal because of
   who is asking, a missing credential or standing, is **Denied**, naming the missing grant and
   never the traveler. See the two rows in [Refusals](#refusals). Denied would read as "you lack a
   grant", which is wrong for a golem that simply is a weapon.
3. **The reasoner.** Entailment is a named per-realm resource each realm points at
   (`urn:resmud:realm:id:{realm}:entailment`), not one global reasoner. The first realm ships
   RDFS's four rules as a stored CONSTRUCT, with property paths such as `rdfs:subClassOf*` for
   chains, run in the confined corridor. `ikigai-reason` (OWL 2 RL; `urn:reason:closure` and
   `urn:reason:inferred`, as Brian named it) is an alternative a later realm can choose. The thin
   OWL slice from the notes stays its own thread: which OWL constructs, and whether that becomes a
   crate, is not decided here.

## Open: decisions for Brian

Decisions 1-3 are decided above. Decisions 4-8 are open: 4-7 wait for play, and 8 came out of
building it. Decision 9 Matt decided on 2026-12-05 and this build built; it is here because it is
yours to overrule.

4. **More than one portal between two realms.** Two portals joining the same pair, with different
   correspondences, would give a thing two faces. Proposed for this build: a realm accepts at most
   one portal per neighbor. Later, the face could follow the portal you came through, which makes
   the face depend on the traveler's history and is worth its own design.
5. **Portals as play.** Proposed: writing a portal is play (a grant), accepting it is legislation.
   If you would rather portals be legislation from the start, the correspondence moves into the
   realm face and the portal becomes only an accepted pair of exits. With your economics notes,
   the split maps onto the two tracks: writing a portal is building, so it costs spendable IP;
   accepting one changes what may exist in a realm, so it takes promotion authority, which only
   standing mints. A realm's politics then decides who accepts: one issuer in a monarchy, a vote
   in a democracy.
6. **The realm that can never open a border.** An anarchist collective has no promotion capability
   at all, so under (5) nobody there can accept a portal, and no border into it ever opens unless
   the realm was founded with one. Is that a feature (a sealed commons, chosen at founding), or does
   founding need a way to name the realm's first portals?
7. **Who accepts a realm's first portal.** Before anyone has standing in a new realm, someone has
   to accept its first border. That is one concrete instance of genesis, your open problem of who
   mints the first grant without a root account.
8. **Legislation is read when the host starts.** A realm's atom (what it accepts), its shapes,
   its vocabulary, its face and the portals are written only by the operator, outside the
   kernel, and the kernel keeps what it read of them until a write through the kernel cuts it,
   which none ever makes. So a change to legislation takes effect only when the host restarts:
   un-accepting a portal while the host runs leaves it open (WR-05 of the phase 4 review,
   observed in a probe), and so does an edited face. This build documents that and builds
   nothing for it: changing legislation outside the kernel means restarting the host. The
   choices: read legislation uncacheable (customs answers then stop being cached, the cost 04-04
   avoided); give the operator a way through the kernel, such as a reload that cuts those files'
   threads; or keep restart as the rule. Which one fits how a realm's politics will change its
   laws?
9. **A character refused where she stands.** **Decided by Matt on 2026-12-05 (D-19), proposed to
   you in resmud#27, and built: she may `go`, and do nothing else.** A realm judges a character
   where she stands before she plays, not only at a border (D-17, after the phase 4 security
   audit), so one that stands in a realm whose customs refuse her, however she came to be there
   (a realm that never admitted her, or one whose laws have since changed to refuse her), cannot
   look, see, read her inventory, take or drop there. As first built she could not go either,
   and stayed until the operator moved her, which broke decision 1: no realm can hold a
   character hostage. So `go` alone is not judged where she stands. A way that stays in that
   realm has no border and is walked as any is, since she may have to cross the realm to reach a
   way out of it; a way out is judged at the border of the realm it leads into, as every
   crossing is, so leaving never carries her into a realm that refuses her. If you would rather
   she go only across a border, or stay until the operator moves her, say so.
