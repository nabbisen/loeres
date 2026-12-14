# The Destination Sequence

This file is the single definition of the phases toward
[`rfcs/accepted/047-the-state-worth-aiming-at.md`](accepted/047-the-state-worth-aiming-at.md)'s
destination — the order in which that destination is approached.

The order and the cost of each phase are advisory: which phase comes next, what it costs, and
what may be cut are architect recommendations and owner authorizations, not fixed here. This
file is revised as each is measured. It is deliberately not an RFC, so that revising it needs no
amendment (RFC 047 §5 item 1).

The arabic `Phase 0-3` in `ROADMAP.md` and `docs/specs/loeres-roadmap-milestones-v1.md` are the
crate-layering milestones, a different axis from the roman phases below.

A mention of a phase this file does not define must be written inside single backticks:
`doc-currency` resolves every `Phase <roman-numeral>` reference in a tracked document — in
prose and in fenced code blocks alike — against this file's own definitions below.

This sequence was first written in architect strategy 106 §5, which is cited in
`rfcs/review-evidence-index.md` and is not a tracked file; this file is now the definition
rather than a copy with an authority elsewhere.

## Phase I — stop misdirecting

**State.** shipped
**Properties.** B
**RFCs.** 049, 050, 051

A user's "Quick Start"; per-crate READMEs that open with purpose and usage; a real minor pin.
Not because it is cheap, but because every artefact a newcomer meets currently points at the
wrong thing, and no later work can be judged while that is true.

## Phase II — decide who we are for, and say it

**State.** shipped
**Properties.** D
**RFCs.** 054

The audience question, and a published scope statement. Prior to all interface work, because
property D is impossible without it.

**How it closed.** The audience question was settled from the trait set by RFC 047 §2.2 — native
format first, because with no equality trait a standard-format reader would accept a large class of
files whose only honest answer is refusal — and architect review 125 §5 withdrew the one claim that
anything was blocked on it. RFC 054 shipped the *"and say it"* half in `0.25.0`: the audience stated
once, in properties a gate asserts, with no application domain named. See RFC 054 §2.4.

## Phase III — the front door's contract

**State.** shipped
**Properties.** A, D, E
**RFCs.** 058, 064

Input format, the refusal vocabulary, the exit statuses; its relationship to the conformance
corpus asserted by a gate rather than resembled.

**Landed by RFC 058 (`0.26.0`)**, in that RFC's own summary at its lines 606-609: the format
states the class; symmetry of `Q` became a validation dimension; the refusal vocabulary is
enumerated and asserted against `SolverError` in both directions; and the specified grammar is
bound to the corpus grammar by one gate — which is this phase's own "asserted by a gate rather
than resembled". That is three of the four elements listed above.

**Landed by RFC 064 (`0.28.0`)**: the fourth element, the **six exit statuses** — and the door
itself, which is not one of the four but is what property **A** needs. The crate `loeres-cli`
installs a binary named `loeres`, reads a stated subset of RFC 058's grammar, and refuses by name
what it does not accept. RFC 058 line 611 — "It does not ship a front door. No `[[bin]]`, no new
published crate." — no longer describes this repository. All four elements are now in the tree.

**How this phase reached `shipped`.** The owner authorized the remainder as the next step on
2026-12-07, answering the question this file previously parked, and authorized publishing the
release that carries it. Both answers belonged to this phase rather than only to the release,
because a front door in an unpublished release reaches no user: property **A** moved on the
publication decision and not on the code. `0.28.0`'s six crates were published to crates.io on
2026-12-09 and verified present in the registry index, which is what took this phase to
`shipped`.
Scoped in `rfcs/handoffs/release-0.28.0/scope-and-decision-points.md`; the design is RFC 064, now
in `rfcs/done/`.

## Phase IV — identity for what users receive

**State.** shipped
**Properties.** C
**RFCs.** 066

Extend RFC 028 to the artifacts users install, as one identity story rather than two. This gates
every real channel, so it precedes the channel.

**Authorized as the next step on 2026-12-10**, on
`rfcs/handoffs/post-0.29.1-scope/scope-and-decision-points.md`, which measured the cost of this
phase **below** the estimate at the end of this file: the six `.crate` files users install are
reproducible from the tag, six of six, and no gate needs the network to say so. RFC 066 is the
design.

**How this phase reached `shipped`, and why the word lands at the cut rather than at publication.**
RFC 066 is implemented in `0.30.0`: the six `.crate` files have two recorded SHA-256 digests each,
`cargo xtask published-identity --check` recomputes all twelve offline, and `doc-currency` requires
a released-and-published entry to carry exactly one identity block — so the anchor now covers what
users receive and not only what this project archives, which is this phase's own sentence. The
mechanism is demonstrated on a release that is already published: `0.29.1`'s block was recorded
retroactively and all twelve of its digests were reproduced independently.

**What is not yet true at the cut commit is `0.30.0`'s own block**, which cannot exist before the
crates are published. Phase III's paragraph above says publication is what took *it* to `shipped`,
and that is no longer how the state is determined: RFC 053's **Amendment 2** (`0.29.0` item C) and
**Amendment 3** (`0.30.0`) made a `scheduled` phase fail once every RFC it names resolves under
`rfcs/done/`, so the state is now read off the design's folder, which moves at the cut. Phase III
sat `scheduled` with RFC 064 already in `rfcs/done/` on 2026-12-08 on a green tree, because the
clause did not exist yet. **The word therefore records that the design landed, not that the current
release's artifacts are identified** — a narrower claim than this file made before those amendments,
and one worth a mechanism rather than this paragraph. `0.30.0`'s cut plan §7.2 is the disclosure.

**This was controlled as D4 until 2026-12-14, and that row is now retired rather than carried a
third time.** The item is real and is recorded here as a **known weakness** instead: a phase claim
lives in a sentence, so no gate can check it, in two instances — `governing_scoping_findings` reads
*any* phase numeral in a `Governing scoping` field citing this file as a governing claim, so RFC
067's *"Phase V is not entered"* failed the gate; and a phase's `**State.**` word is checked only
for folder consistency, never against the paragraph beneath it. The retirement is not a judgement
that the item is small. It is that the row's trigger — *a third instance, in any form* — can be met
by nobody but a person noticing, which is the disposition
`rfcs/handoffs/post-0.30.2-scope/philosophy-test.md` reached for a trigger of the same shape, and
that the escalation rule meant to force the question does not fire: it derives the cycle from the
newest `rfcs/handoffs/post-*-scope/` directory, so it advances only when a release ships.
Authorized at `rfcs/handoffs/release-0.31.0/scope-and-decision-points.md` §8 decision 5.

## Phase V — the channel

**State.** deferred
**Properties.** —
**RFCs.** 069

Through the user's own package manager and their own trust root.

**RFC 069 is named here on 2026-12-14 and the phase still stays `deferred`.** It answers the
binary-identity question RFC 047 §5 item 2 left open: a binary inherits RFC 028's source anchor
through a build whose every input is named, bound to a recorded digest a stranger can reproduce.
Naming an `accepted/` RFC is permitted because `phase_rfc_findings` constrains only `shipped` and
`scheduled`; its doc comment states that `deferred` *"stays entirely unconstrained, deliberately"*,
which is the same allowance Phase VI's paragraphs below rely on.

**What changed is that the blocker is now a solved problem rather than an open question**, and it
took three measured recipes to get there. A host gnu build does **not** reproduce across machines,
because the host's C toolchain version is written into the binary. A musl static build does
**not** either: its `.comment` section is identical everywhere, so the cause is the host linker's
layout rather than anything written in. A build inside the official Rust image **pinned by digest**
does reproduce — byte-identical from a CI runner under `docker` and a development host under
`podman` — because the image names the compiler *and* the linker, and passes only named variables
into the build. RFC 069's Amendments 1, 2 and 3 carry those three results in order.

**`deferred` is the accurate state, and for a different reason than before.** The phase is no longer
waiting on evidence; it is waiting on work and on a decision. **§4 item 1 is answered**: the
toolchain pinned is *only the release build's*, by the image digest rather than by
`rust-toolchain.toml`, so the repository's `channel = "stable"` keeps floating and no contributor's
build changes — the trade-off item 1 states is dissolved rather than decided, and the toolchain was
measured to come from the image, resolving with no network at all. **Items 3 and 4 are unbuilt**: a
gate asserting that the identity binds to the recorded digest, and a reader-findable place for that
digest. A channel does not exist because a recipe reproduces.

**The channel question was answered on 2026-12-14: this project distributes no prebuilt binaries
until someone asks for one.** Authorized at
`rfcs/handoffs/release-0.31.0/scope-and-decision-points.md` §8 decision 2, on four measured
grounds. **First, this phase serves no property of RFC 047 §3** — the `Properties.` field above is
the only one in this file that names none, and the destination's properties are what arriving
consists of. Property **A** does not require it, read literally: *"without writing Rust"* is not
*"without installing Rust"*, and `cargo install loeres-cli` requires no clone. **Second, one
ecosystem is already done well** — six crates on crates.io with two recorded SHA-256 digests each,
all twelve recomputable offline — which is what RFC 047 §6 says to keep if breadth of distribution
must be cut. **Third, this phase's own sentence points away from us shipping binaries**: *"their
own trust root"* is the distributor's, and a packager building from source needs a stable source
tarball with a stated digest, which RFC 028 and RFC 056's release page already provide; our own
prebuilt binaries would make this project the trust root instead. **Fourth, demand is zero**,
measured the only way it can be — nobody has asked.

So **RFC 070 S2 and S3 stay unauthorized**, as that RFC's §3 already requires: a shape check for a
block no release carries examines nothing. **S1 stays** regardless of the channel, because the
workflow it guards is dispatched to re-measure reproducibility whenever the image or the toolchain
moves, which is a purpose independent of any channel.

Controlled as **D1** in `rfcs/deferral-register.md`. Its `condition:` trigger fired on the third
measurement; its `release:` replacement fired at the `0.31.0` scope; and its trigger is now an
**`event:`** — a packager or a consumer asking for a prebuilt artifact, or this project choosing to
package for a named ecosystem. A `release:` trigger would re-ask a question whose answer is now on
the record, which is the re-ranking-to-no-effect rule 5 exists to stop.

**This paragraph's `State.` line is load-bearing outside this file.** D1's closure check greps this
phase's heading and the two lines under it for the word `deferred`; removing or rewording it would
report the row closed without anyone deciding that. The check is anchored `'^## Phase V —'`, because
`'^## Phase V'` alone also matches Phase VI below.

## Phase VI — point the evidence outward

**State.** deferred
**Properties.** B, C
**RFCs.** 066, 067, 068

The conformance corpus and the gates become something a user or their auditor can run against
the artifact they received. Properties B and C completed: a solver whose claims the user can
check without trusting us.

**RFC 066 lands one piece of this and the phase stays `deferred`.** The piece: the six `.crate`
files users install carry two recorded SHA-256 digests each, in the released `CHANGELOG.md` entry,
which a stranger checks with `sha256sum` and `tar` alone — no trust in this project and no clone of
it. What remains is the phase: the **conformance corpus** and the **gates** are not outward.
`cargo xtask published-identity --check` is the convenient way to verify the digests and `xtask` is
`publish = false`, so running the gate still means cloning; the corpus is not reachable from a
published artifact at all. **`deferred` is the accurate state** — `phase_rfc_findings` leaves it
unconstrained precisely so a phase can name what landed without claiming to be scheduled — and
this field names RFC 066 because `governing_scoping_findings` asks the reverse question and the
answer is yes: part of this phase landed. RFC 066's own `Governing scoping` field says §2 of it is
*one instance* of this phase and not the phase, which is the same claim from the other side.

**RFC 067 is named here on 2026-12-11 and the phase still stays `deferred`.** Its S4 carries
conformance fixtures inside the packages that assert them, so part of the corpus becomes runnable
from an artifact a user received; its S1-S3 finish the identity chain RFC 066 started, which is
property **C** rather than this phase. **The gates half is untouched** — `xtask` remains
`publish = false`, so running a gate still means cloning — and that half is the larger one. The
state word is therefore chosen rather than derived, and **no gate can check the choice**:
`phase_rfc_findings` leaves `deferred` unconstrained and would equally accept `scheduled` here, so
both spellings pass. `rfcs/handoffs/post-0.30.0-scope/scope-and-decision-points.md` §3.8 records
why a mechanism that did better would have to read this paragraph, and RFC 067 §11 discloses the
claim at the point where it makes it.

**RFC 068 is named here on 2026-12-12 and the phase still stays `deferred`.** Its S1 and S2 make
the identity half of this phase's goal reachable by a reader for the first time: before them, both
commands this project documented for checking the recorded digests failed from **every commit in
the repository**, so *"something a user or their auditor can run against the artifact they
received"* was true of no command a reader could type. After them a reader verifies the artifact
they downloaded with `sha256sum` and `tar`, and `published-identity --against-registry` runs from
`main`. **The gates half is still untouched** — `xtask` remains `publish = false`, so running a gate
still means cloning — and that half is the larger one, controlled as **D2** in
`rfcs/deferral-register.md`. **That row's trigger is no longer the one this sentence named until
2026-12-14.** The first scope document after RFC 068 item A shipped was
`rfcs/handoffs/post-0.30.2-scope/scope-and-decision-points.md`, so the trigger fired and was
discharged there; §4 of it ranked the gates half third of four against the owner's philosophy, and
D2's live trigger is now an **`event:`** — an auditor or consumer actually asking to run *this
project's* gates against a published artifact, rather than verifying its identity and running their
own tests. Until that request arrives the gap is one this project asserts on their behalf. The
state word is again chosen rather than derived, for the reason the paragraph above records.

Phases I and II are not prerequisites for each other and Phase I needs nothing. **Phase V** is the
half with standing obligations. Phase IV was called expensive here until 2026-12-10, when it was
measured instead: the artifacts users install reproduce from the tag and no gate needs the network,
so the estimate was wrong and this sentence no longer makes it.
