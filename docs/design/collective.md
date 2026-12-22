# The Collective: a use case for the primitives

**A use-case proposal, not decided.** Written by Matt Stine for Brian's review. It maps the
Collective's founding principles to ResMUD names, existing or proposed, one row each, so each row can
be accepted, declined or renamed without the others; where a row leans on another, the row says so.
It builds on `travel.md`'s decisions 1-3, and its links into `travel.md` resolve once #18 lands; #27
carries #18's `travel.md`, so they resolve on the code stack too. Decision 9, which the exit-as-fork
row cites, is in #27's `travel.md` alone. What the code pull requests build is said where a row uses
it, as "built in #23, so built once that merges", so the doc stays true whichever merges first.

The Collective is a network of independent practitioners who choose to practice together, in circles
of at least three. This is my paraphrase of its founding document, which is private; nothing here
links it. Its law lives in a written covenant, never in a founder or any one person.
Entry costs attention, never money, and money never buys standing. Exit is a fork: a member can always
leave, and a healthy fork takes a new name and credits its source. There is no root: authority rests
with a rotating quorum, and anyone can fork around a rogue node. A circle's right to carry the name
comes from other circles recognizing it, not from a certifier.

ResMUD is the Collective's test bed: a sandbox where these ideas get tried in a running world. It is
not the Collective's governance runtime and not its judge, and it is not a prerequisite for the
Collective while ResMUD is pre-alpha with a bus factor of one. Using it for anything real is a
conversation with Brian, not an assumption. What follows is a feature driver: each row names a
primitive a world could hold, so Brian can take it or leave it on its own.

## Resource map

Names follow `smallest-playable.md`: singular, the type first, partitioned by a named key. Existing
means the name is already in a ResMUD design doc, built or decided; proposed means this doc proposes
it.

| principle | what it asks of a world | ResMUD name | existing or proposed | where it lands |
|---|---|---|---|---|
| exit as fork | A member can always leave with what is theirs, and leaving is a change of place, not a negotiation; a healthy fork takes a new name and credits its source. | `urn:resmud:character:id:{character}`, whose atom lives at `character/{character}.ttl` beside `realm/` (decided), and `urn:resmud:character:id:{character}:carries`, outside every realm (decided), whose directory, `carries/`, is Matt's proposal, as the resource map in `travel.md` marks it. | existing (decided; built in #23, so built once that merges); the carries atom's directory is Matt's proposal, built in #23 too | [decision 1](travel.md#decided-2026-11-05): a character's atom lives outside every realm, so no realm can hold it hostage. Pointed at here, not restated. One nuance, [decision 9](travel.md#open-decisions-for-brian) (D-19, decided by Matt on 2026-12-05, proposed to Brian in #27): a character the realm she stands in refuses may `go`, and do nothing else there, and the realm she goes into judges her at its border. So she can always leave, and leaving never carries her into a realm that refuses her. |
| no root | No account or realm rules the others; each realm keeps its own law and its own reasoning; redundancy beats root, and anyone can fork around a rogue node; shared law changes only by quorum-signed change. | `urn:resmud:realm:id:{realm}:entailment`, one per realm, no global reasoner. | existing (decided; built in #25, so built once that merges); quorum-signed change is this row's later half and gets no name here | [decision 3](travel.md#decided-2026-11-05): entailment is a named resource per realm. Quorum-signed change is a thread for later. |
| founder grants that expire | The founders hold real authority, openly, and its end is written in before anyone holds it, into the covenant they take: the contract is sovereign, never the founder. The founding circle writes its own rotation out, and founding authority ends when three circles recognize each other and never comes back. A grant used after its end is Denied, naming the grant, never the holder. | `urn:resmud:grant:id:{grant}`, its end read through `urn:resmud:grant:id:{grant}:expires` and, when a trigger fires, recorded once in `urn:resmud:grant:id:{grant}:ended`, written into `urn:resmud:covenant:id:{covenant}`. Who writes `…:ended` is under grant fired in Proposed names below. | proposed | Travel's open decisions [6 and 7](travel.md#open-decisions-for-brian) (the realm that can never open a border, and who accepts a realm's first portal, are both genesis), then a thread of its own. This row and politics as a query lean on each other: this row's trigger example counts the circles and recognition that politics as a query names, and politics as a query writes recognition as this row's grant, so declining either weakens the other. An end by date stands alone. |
| sanctions as portable attestations | A sanction answers harm done, never a refusal and never who someone is. It is a signed statement by an issuer about something done, with an end date, that travels with its subject from realm to realm and counts by independent issuers, so no one issuer is a root. | `urn:resmud:attestation:id:{attestation}`, signed with `ikigai-sign` by the issuer's registered key, the way a verb is signed by its author's. | proposed (the signing it reuses exists) | A thread after founder grants that expire; signing starts from the author's key in [the resource map](smallest-playable.md#resource-map) of `smallest-playable.md`. This row stands alone. |
| standing money can't buy | Standing is earned, never transferred and never sold: counted from unexpired attestations by the realm asking, never held as a token anyone could hand over or sell. ResMUD has no currency, and customs never read standing. | Existing: travel's customs rule and its Denied row, which names the missing grant and never the traveler. Proposed: `urn:resmud:realm:id:{realm}:standing:character:id:{character}`, a composition, so there is no atom to hand over. | existing and proposed | The half travel keeps: [the customs rule](travel.md#customs-judge-what-you-carry-never-who-you-are) and travel's [Refusals](travel.md#refusals). Standing itself comes after attestations. Depends on sanctions as portable attestations: decline that row and standing has nothing to count, though the half travel keeps still stands. |
| politics as a query | Anyone can ask who holds which grants, and who recognizes whom, as of a date. Legitimacy is a query, not a certificate, because certification needs a certifier and a certifier is a root. Worked example, recognition: a circle's right to the name comes from other circles recognizing it; recognition is a grant from one circle to another; legitimacy is a stored query over those grants and their lineage, computed by whoever asks, and a withdrawal shows in it. | `urn:resmud:realm:id:{realm}:politics` and `urn:resmud:circle:id:{circle}:legitimacy`, with recognition as a `urn:resmud:grant:id:{grant}`. | proposed | A thread after standing; reading as of a date needs as-of resolution, which `travel.md` keeps as its own thread. Depends on founder grants that expire: recognition is a grant, so decline that row and recognition needs a name of its own. These two rows lean on each other, because founder grants that expire counts this row's recognition as its trigger example. |
| name the footprint | Compute, energy and water are real costs and get named as such; every design says what a change recomputes, what runs where, and which enclosure it runs in. | Each design's Economics section; no new name. | existing | [smallest-playable.md](smallest-playable.md#economics), [travel.md](travel.md#economics) and [this doc's own](#economics). This row stands alone. |

Three rows are travel's, decided and linked rather than restated: exit as fork, no root, and the half
of standing that customs keep. The covenant and quorum-signed change get no rows of their own: no root
names quorum-signed change as its later half, and founder grants are written into the covenant.
Recognition is the worked example inside politics as a query, not a row of its own.

### Proposed names

A resource map in house form for what the rows propose. Every name here is proposed; none exists
today.

| set | name | kind | how |
|---|---|---|---|
| grant | `urn:resmud:grant:id:{grant}` | **atom** (`grant/{grant}.ttl`), signed by its issuer, proposed | The issuer, the holder, the `urn:cap:resmud:*` tokens it grants, and its end: a date, or a trigger held as a stored ASK. Today's `rml:grant` is a term inside an author's atom naming the tokens that author's verbs run under; this makes a grant a thing of its own, with an issuer, a holder and an end. |
| grant end | `urn:resmud:grant:id:{grant}:expires` | **composition**, proposed | Is this grant still in force, as of the asking date: its date has not passed and no `…:ended` atom exists for it. It reads; it never writes. |
| grant fired | `urn:resmud:grant:id:{grant}:ended` | **atom** (`ended/{grant}.ttl`), written once, proposed | The record that the grant's trigger fired, and when. Its writer is the write that makes the trigger hold: for three circles recognizing each other, the recognition grant write that completes the set checks the trigger's stored ASK in the same write and, if it now holds, also writes this atom, with if-match on an absent atom, so it is created once even when two such writes race. Never rewritten or removed, so attrition cannot un-fire it: founding authority never comes back. A grant that ends by date alone never has one. |
| covenant | `urn:resmud:covenant:id:{covenant}` | **atom**, signed by those who take it, proposed | The written law a circle takes. Founder grants and their end are written into it. Versioned, so any earlier version stays readable. |
| attestation | `urn:resmud:attestation:id:{attestation}` | **atom** (`attestation/{attestation}.ttl`, its signature beside it as a verb's is), proposed | Issuer, subject, what was done, an end date; signed with `ikigai-sign` by the issuer's registered key (`urn:resmud:author:id:{author}`). It names no realm, so it travels with its subject the way a character's atom does. |
| standing | `urn:resmud:realm:id:{realm}:standing:character:id:{character}` | **composition**, proposed | Counted by the realm asking, from unexpired attestations about the character, counting independent issuers: portable evidence, local judgment, the way customs read a thing's closure in the realm doing customs. |
| circle | `urn:resmud:circle:id:{circle}` | **atom**, proposed | Its members, the covenant it took, and its lineage (the circle it came from, or that sponsored it), recorded and conferring nothing. |
| legitimacy | `urn:resmud:circle:id:{circle}:legitimacy` | **composition**, proposed | A stored query over the recognition grants naming the circle: who recognizes it, through what lineage, and whether a recognition was withdrawn and why. |
| politics | `urn:resmud:realm:id:{realm}:politics` | **composition**, proposed | Who holds which grants in the realm, and since when, as of a date. |

None of the new atoms is a writable kind today (`WRITABLE_KINDS` in `src/lib.rs`), so who may write a
grant, an ended record, an attestation, a covenant or a circle is part of accepting its row. The two
realm-keyed compositions sit under the realm names, which are sealed, and nobody writes a composition
anyway.

## What ResMUD should not try to hold

Some of the Collective's commitments are about people, and no world holds them. Being is never on
trial, only doing: a sanction answers something done, never who someone is. Refusal is never punished:
a member's no can change what a circle does together, and never changes what members are to each
other. Consent is standing: joining is an act and so is staying, nobody has to justify still being
there or explain leaving, and leaving costs no standing. These are human commitments, kept by people.
ResMUD should not try to hold them, judge them or enforce them.

What a world can do is make retaliation visible: a withdrawal, a sanction and who issued it, its end
date, who recognizes whom, all readable by anyone who asks. It can't judge it. Visible is the most a
world can honestly offer, and that is the line.

Standing means two things here. The standing a member has in the Collective rests on being and on
consent, and no world holds it; the standing in the row above is earned, counted from attestations,
and never for sale. ResMUD has no currency.

## Economics

Said as expectations, since nothing here is built.

- **No model is called.** Every name proposed here is an atom or a stored query, so its cost is the
  kernel's ordinary cost, which is the footprint row in practice.
- **An end date is a time input.** A cached answer cannot see a clock pass when no atom changed, so
  `…:expires`, standing and politics are asked as of a date, and that waits on as-of resolution.
- **A trigger that fires costs one write**, the `…:ended` atom, made inside the write that completes
  the trigger, and never another. `…:expires` itself only reads.
- **Legitimacy is a traversal** whose cost grows with the recognition graph. It is cached by the
  grants it read, so a withdrawal cuts it.

## Done means

1. Every row has Brian's answer: accepted, declined or renamed.
2. One row is named as what comes after travel.
3. Nothing is built by this doc. The rows travel delivers are proved by travel's own tests, listed in
   its [Done means](travel.md#done-means).

## Open: decisions for Brian

Seven rows and one question about order. Each row can be answered alone, and where one leans on
another, its item says so.

1. **Exit as fork.** Accept, decline or rename? Accepting commits this row to decision 1 as you
   decided it, and adds nothing but the carries atom's directory, which `travel.md` marks as Matt's
   proposal and #23 builds. Its no-hostage nuance is decision 9 in #27's `travel.md`: answering that
   there answers it here.
2. **No root.** Accept, decline or rename? Accepting commits it to decision 3, one entailment per
   realm (built in #25), and to quorum-signed change as a later thread with no name today.
3. **Founder grants that expire.** Accept, decline or rename? Accepting commits to a grant as a thing
   of its own, an end read as a composition, and one written-once atom for a trigger that fired.
   Declining politics as a query weakens this row, and declining this row weakens it back: these two
   rows lean on each other, because the trigger example counts recognition and recognition is a grant.
   An end by date stands alone. A second, marked question: is the writer right (the write that
   completes the trigger also writes the `…:ended` atom, in the same write, guarded by if-match), or
   should ending a grant be its own signed act? My lean is the writer, because it cannot be missed
   and needs no one to remember it; a signed act is more honest about who ended the authority.
4. **Sanctions as portable attestations.** Accept, decline or rename? Accepting commits to a signed,
   expiring statement by an issuer that names no realm, using the signing a verb already has.
5. **Standing money can't buy.** Accept, decline or rename? Depends on sanctions as portable
   attestations: decline item 4 and standing has nothing to count, though the half travel keeps still
   stands. Accepting commits to standing as a composition counted by the realm asking, never an atom
   or a token, and to ResMUD having no currency.
6. **Politics as a query.** Accept, decline or rename? Depends on founder grants that expire, because
   recognition is a grant; decline item 3 and recognition needs a name of its own. These two rows
   lean on each other, since item 3's trigger example counts this row's recognition. Accepting commits
   to legitimacy as a stored query over grants, never a certificate. Also: is a circle a name of its
   own, or a realm's legislators?
7. **Name the footprint.** Accept, decline or rename? Accepting commits every design to an Economics
   section that says what it recomputes, what runs where, and which enclosure it runs in.
8. **What comes after travel?** My lean is the order of the rows' dependencies: founder grants that
   expire, then attestations, then standing, then politics as a query. Attestations come before
   standing because standing is counted from them, so the order is a dependency, not a ranking.
   Founder grants come first because travel's decisions 6 and 7 already ask the genesis question.
   Which one do you want next?
