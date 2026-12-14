# Scope after `0.30.2` — the cycle D2's trigger names

**Architect scope proposal.** Written against the tree at `8d9e501`, after `0.30.2` was cut,
distributed and reconciled. Authorization is the owner's; sequencing and cost are the architect's
recommendation (RFC 047 §5 item 1).

**This is the third cycle to carry the instruction "scope 0.31 carefully with my fundamental
philosophy kept in mind."** The previous two concluded *patch*. What is different here is not a
better argument: it is that **this document is itself the trigger of a deferral**. D2 of
`rfcs/deferral-register.md` fires on *"the first scope document after RFC 068 item A ships"*, and
RFC 068 item A shipped in `0.30.2`. Of the register's fifteen rows, D2 is the only one with a
`release:` trigger, and this page is the event it names. It cannot be deferred again without a
reason that is not cost.

## 0. The three ways this page could be wrong

**Wrong answer one: name a theme that fits the version.** `0.31` is a minor, and the version
convention (`docs/src/development.md:402-406`) makes the version a *consequence* of the slices:
*adds functionality a caller can call* → a minor, bumped by **the first such slice**; *fixes a
defect, or only measures or documents* → the patch already on `main`. Choosing content because it
yields a minor inverts that. The placeholder `0.30.3` now on `main` is mandated and neutral: it
asserts only that `main` is not `0.30.2`.

**Wrong answer two: conclude *patch* a third time because the last two did.** The previous page
built a falsifiability test for saying it twice (its §5.1) and rested it on one item — the gates
half of Phase VI, now D2. A third repetition needs more than that test: it needs the answer to
*why* three cycles of the destination's own work produce no caller-facing functionality. §5
answers that question rather than restating the test.

**Wrong answer three, new and specific to this page: treat D2's trigger as discharged by citing
it.** The trigger names a scope document because a scope document is where ranking happens. Naming
the row in §7 and leaving it unranked would satisfy the gate — `doc-currency` asserts contact, not
reading, by its own doc comment — and would be exactly the failure RFC 068 Amendment 2 narrowed
its §7 claim to admit. D2 is ranked in §4 and decided in §8.

## 1. The project's position, measured

`rfcs/destination-sequence.md`, every phase and its state:

| Phase | State |
| --- | --- |
| I — stop misdirecting | shipped |
| II — decide who we are for, and say so | shipped |
| III — the front door's contract | shipped |
| IV — identity for what users receive | shipped |
| V — the channel | deferred |
| VI — point the evidence outward | deferred |

**Four of six phases are shipped, and the destination's entire remaining surface is two phases.
The register already controls both**: Phase V by D1, Phase VI's gates half by D2. That is the
single most important fact on this page, and it reframes the `0.31` question — the choice is not
"what could we add" but "which of the two remaining phases, if either, is honest to enter now".

Both rows' closure checks were run verbatim for this page:

- **D1** — `grep -c 'The binary-identity question' rfcs/accepted/047-the-state-worth-aiming-at.md`
  returns `1` ⇒ Phase V is still blocked by a question an **Accepted** RFC lists as undecided.
- **D2** — `grep -A 2 '^## Phase VI' rfcs/destination-sequence.md` piped to `grep -c 'deferred'`
  returns `1` ⇒ the phase is still `deferred`, so D2 has **not** closed itself and must be ranked
  rather than assumed discharged by `0.30.2`.

## 2. The four enumeration sources, all run

The page before last missed a source and paid an item for it; the last page ran all four and said
so. All four were run here.

1. **RFC 047's properties A-G.** B and C are the properties Phase VI serves. Nothing measured this
   cycle shows a property regressed; `0.30.2`'s gate run is 21 PASS with the two baseline
   citation-shaped near-misses.
2. **The phases.** §1 above. Two deferred, both controlled.
3. **The residual table.** Carried from the previous page; §3.5.
4. **A search of the tree for items a tracked document forwards to a future scope.** This fired
   twice. One is already controlled as D9 — the `-v<version>` evidence-directory suffix on
   non-publishing runs, recorded by `rfcs/handoffs/release-0.30.0/cut-plan.md:380`. The other is
   **not** controlled and is §3.2.

## 3. Candidates

### 3.1 Candidate 1 — Phase VI's gates half (D2), which this page is obliged to rank

`xtask` is `publish = false`, so running a gate still means cloning the repository — the sentence
Phase VI exists to delete. The only shape that reaches a user is a subcommand on the published
door, which is functionality a caller can call, and therefore **the only candidate on this page
that would honestly force a minor**.

**`0.30.2` changed this item's shape, exactly as the previous page predicted it would.** RFC 068
item A documented the verification a reader can run against a **download**: `sha256sum` against the
recorded package digest, and the documented manifest against the recorded content digest — no
clone, no gate binary, no trust in this project. So Phase VI's *user-facing* goal was advanced
**without new public surface**. What remains of the gates half is narrower than when it was
deferred: not *"a user cannot check our claims"* but *"an auditor who wants our gate, rather than
their own check, must clone."*

That is a real but much smaller gap, and it is worth stating who is left in it: someone who wants
to run **our** conformance corpus and **our** gates against an artifact, rather than verify the
artifact's identity and run their own tests. For an open-source project, that person can clone.

### 3.2 Candidate 2 — nothing asserts that tracked markdown holds no unresolved placeholder

`rfcs/handoffs/release-0.27.1/cut-plan.md:54` records this as *"a candidate for the next scope"*
after a defect of this class reached `main`: the third defect that cycle introduced by generating
tracked prose programmatically rather than writing it, and the first to reach `main`. Its own note
states the cost: **one assertion over the same `collect_md` traversal** the RFC 063 cell-count
check already walks.

**Measured for this page: it is still open.** No check in `xtask/src/checks/` asserts it. It has
been forwarded across `0.27.1`, `0.28.0`, `0.29.x`, `0.30.0`, `0.30.1` and `0.30.2` — **six
releases** — without being scoped or deferred with a trigger. Under rule 1 of the register, a
tracked document that defers work by prose alone is precisely what is not allowed; this item has
been deferred by a cut plan's prose for six releases. That is a defect in the control mechanism,
not only a missing gate.

### 3.3 Candidate 3 — Phase V, and the question an Accepted RFC leaves open (D1)

Phase V is the channel: a user installs a prebuilt artifact instead of building from source. RFC
047 §5 item 2 states that *"no channel that ships a prebuilt artifact can be entered honestly
before it has one"* — one being a binary-identity anchor. D1 defers it on the ground that scoping
it would need an Accepted RFC amended to permit work its own text forbids.

**This is the larger of the two remaining phases and the one with real user reach**: everyone who
would rather install than build. It is also the only candidate whose *answer* is a design question
rather than an implementation — what anchors the identity of a binary this project did not build
reproducibly — and answering it is an RFC, not a slice. A cycle spent on it would most likely ship
**documents and a decision**, which by the version convention is a patch, with the minor arriving
in the cycle that implements the answer.

### 3.4 Candidate 4 — D15, raised and controlled during `0.30.2`

`doc-build`'s failure diagnostics are colour-fragile where its verdict is not. Its trigger is a
`condition:` — the first real `doc-build` failure, or the first slice that edits
`xtask/src/checks/doc_build.rs` — and **neither has occurred**. It is correctly not a candidate
this cycle; it is named here because §7 names every row.

### 3.5 Candidate 5 — the residual rows

D5, D6, D7, D8, D9, D10, D11, D12 and D13 are the small controlled items. Their closure checks
were run where a single command expresses them: D3 returns `68` files, D5 returns `4` prefixed
door-trait names, D6 returns `5`, D7 is `published-metadata` real exit `0`, D11 returns `87`, and
D13's two citation-shaped near-misses were measured at `0.30.2`'s gate run. **Every one confirms
its row still stands.** None has closed silently, and none is a candidate.

## 4. Ranking against the philosophy

**P5 ranks by reach**, and reach is what separates these candidates.

| item | who it reaches | philosophy |
| --- | --- | --- |
| candidate 2, placeholder assertion | every reader of every tracked document, via defects reaching `main` | P2, P3 — holds without a person remembering |
| candidate 3, binary identity | everyone who would install rather than build | P5 by reach; deliverable is a decision |
| candidate 1, the gates half | an auditor wanting our gate, not their own check | P5 narrowly; P1 cuts against it |
| candidate 4, D15 | a developer reading one failure message | correctly deferred |

**P1 is what decides candidate 1 against itself.** A published subcommand is public surface on a
door `0.29.0` deliberately narrowed; once scripted it cannot be withdrawn; and by property B each
added item becomes a claim a gate must then assert. The philosophy's first clause prefers removing
unused surface to carrying it — and this surface's remaining audience can clone.

**P4 asks whether a published gate binary is the right mechanism for "an auditor wants our gate".**
It is not obviously so. The sophisticated form of that need is a *reproducible description* of what
the gate checks, which RFC 068 item A has now partly delivered as a documented manifest algorithm —
an auditor can implement it in any language without our binary. Publishing `xtask` would be the
mechanism that happens to work, not the one that is right.

**So candidate 1 ranks third of four, and this is the third cycle it has not ranked first.** §5
states what follows from that, which is the part the previous two pages did not reach.

## 5. The version, and what three cycles of *patch* actually mean

By the convention, the version follows from the slices, and **no candidate on this page except
candidate 1 adds functionality a caller can call**. Candidate 2 is a gate, candidate 3's
deliverable is a decision, candidate 4 is deferred. So the mechanical answer is again the patch on
`main`.

**The honest observation is the one the previous two pages stopped short of.** Three consecutive
cycles of the project's own destination work have produced nothing caller-facing, and the reason is
not scoping timidity: it is that **four of six phases are shipped, and the two that remain are a
design question an Accepted RFC calls undecided (Phase V) and a surface the philosophy argues
against adding (Phase VI's gates half)**. The instruction "scope `0.31`" presumes there is additive
work queued that only needs ranking. Measured, there is not. `0.31.0` is reachable this cycle only
by building candidate 1, which §4 ranks third and P1 and P4 both argue against.

That is a finding about the destination, not about this cycle's candidates, and it is the owner's
to act on — which is why §8 puts it as a decision rather than burying it as a recommendation.

## 6. Scope recommendation

**Candidate 2 first, as a defect in the control mechanism rather than a nicety** — one assertion
over the `collect_md` traversal, plus the register row the item should have had six releases ago
if it was not going to be scoped. This is the only item on the page whose absence has already cost
`main` a defect.

**Candidate 3 as the cycle's substantive work, scoped as an RFC that answers the binary-identity
question** — not implements it. Phase V is the larger remaining phase and the only one whose
blocker is a decision this project can make. Its deliverable is an amendment path for RFC 047 §5
item 2 and a design, which is a patch by the convention and unblocks a minor in the cycle after.

**Candidate 1 deferred a third time, with the reason stated as substance rather than cost** —
RFC 068 item A delivered the phase's user-facing goal with less surface, so the remaining audience
is an auditor who can clone. D2's `why deferred` cell must be rewritten to say that, because its
current text says the measurement *"must be made before this is ranked again"*, and this page made
it.

## 7. The register — every row, named individually

Rule 7 and the `Confirmed`-cell mechanism require each row to be named by this document and each
cell to read `post-0.30.2`. Ranges and bolded ids are invisible to the check, so every id is bare:

- D1 — Phase V's blocker; closure check run, returns `1`; still deferred. §3.3.
- D2 — Phase VI's gates half; **this page is its trigger**; ranked in §4, decided in §8.
- D3 — the carried corpus subset; `68` files, unchanged since the owner's decision.
- D4 — a phase claim no gate can check; its trigger is a third instance, not reached.
- D5 — `doc-currency`'s prefix-only door scan; returns `4`; stands.
- D6 — the `DOOR_EXIT_TRAITS` consequence; returns `5`; stands.
- D7 — `published-metadata` real exit `0`; no instance exists today; stands.
- D8 — the `device-size-reference` item; stands.
- D9 — the `-v<version>` evidence-directory suffix; the item source 4 found already controlled.
- D10 — the `EVIDENCE.md` line-13 wording; stands.
- D11 — `development.md` line 166 at `87` characters; stands.
- D12 — the tracked-content item; stands.
- D13 — exactly two citation-shaped near-misses, measured at `0.30.2`; stands.
- D14 — fires only if this project yanks a published version; not a clock.
- D15 — `doc-build`'s colour-fragile diagnostics; trigger not reached. §3.4.

## 8. Decision points for the owner

1. **The scope.** Candidate 2 plus candidate 3 as an RFC, per §6. Cost of taking it: the cycle
   ships a gate and a design document, and nothing a user can type changes for a fourth release.
   Cost of candidate 2 alone: the binary-identity question stays undecided and Phase V stays
   blocked, which is the state it has been in since RFC 047 was accepted.

2. **The version, and the instruction behind it.** `0.30.3` as §5 derives, or `0.31.0` by building
   candidate 1. Cost of `0.30.3`: a fourth release with no caller-facing change, and the standing
   instruction to scope `0.31` goes unmet a third time. Cost of `0.31.0`: public surface on a
   narrowed door, unwithdrawable once scripted, each item becoming a claim property B needs a gate
   for — to serve an audience that RFC 068 item A has already given a clone-free way to verify
   identity, leaving only "an auditor wants our gate, not their own check". **I recommend
   `0.30.3`**, and record for the third time that this contradicts the instruction's premise.

3. **Whether "scope `0.31`" should remain the standing instruction.** This is the decision §5
   exists to surface, and it is new to this page. Measured, the instruction presumes queued
   additive work that does not exist: four phases are shipped and the two remaining are a decision
   and a surface the philosophy argues against. Cost of keeping it: each cycle reopens the same
   question and answers it the same way, and the register's D2 is re-ranked annually to no effect.
   Cost of retiring it: the project states plainly that its destination is reached except for a
   channel it cannot honestly enter yet, which is a claim property G then subjects to a gate.
   **I recommend replacing it with the binary-identity question**, which is the one open decision
   that, once answered, produces a minor honestly.

4. **Candidate 2's six-release prose deferral.** It should be either scoped now or given a register
   row with a trigger. Cost of a row: one more controlled item and no gate. Cost of scoping it:
   one assertion and the review round it carries. **I recommend scoping it**, because rule 1 exists
   to forbid exactly the state it has been in.

## 9. The owner's decisions — 2026-12-13

**All four §8 decisions accepted as recommended** ("Understood. Accepted. Proceed.").

1. **Scope.** Candidate 2, plus candidate 3 as an RFC that *answers* the binary-identity question
   rather than implementing it.
2. **Version.** `0.30.3`, the placeholder already on `main`. No version slice; the cycle's work is
   a gate and a design.
3. **The standing instruction is retired.** *"Scope `0.31`"* is replaced by **the binary-identity
   question** as the project's standing open decision. This is the first cycle in three not run
   against an instruction its own measurements contradict, and it is why candidate 3 is the
   cycle's substance rather than a deferred item.
4. **Candidate 2 is scoped**, not given a register row. Six releases of prose deferral is the
   state rule 1 forbids, and one assertion ends it.

### 9.1 What decision 3 obliges that decision 1 does not

Retiring an instruction is itself a claim about the project, and property **G** subjects claims
about the destination to **B**. Two consequences follow and are owed by this cycle, not a later
one:

- **D2's cells were rewritten the moment its trigger fired**, because a discharged trigger leaves
  a row with no live condition — a deferral controlled by nothing. Its `why deferred` now records
  that the measurement it demanded was made and what it showed; its trigger is now an `event:`,
  *an auditor or consumer asking to run this project's gates against a published artifact rather
  than verifying identity and running their own tests*. That request is the only evidence the
  clone requirement blocks a real person. **No row carries a `release:` trigger now**; the kind
  remains defined in the register's legend for the next one that needs it.
- **The binary-identity question becomes the thing a scope document must rank each cycle**, in
  D2's former role. RFC 069 answers it; what the answer *obliges* is the subject of that RFC, not
  of this page.

## 10. Candidate 2's stated cost is falsified — measured 2026-12-13

Decision 1 scoped candidate 2 on the cost its source states: *"one assertion over the same
`collect_md` traversal"* (`rfcs/handoffs/release-0.27.1/cut-plan.md:54`). **That estimate was never
tested, and it is wrong.** Measuring before writing the handoff:

| area | brace-identifier tokens |
| --- | --- |
| `rfcs/handoffs/` | 30 |
| `rfcs/done/` | 6 |
| `rfcs/README.md` | 1 |
| `docs/`, `README.md`, `ROADMAP.md`, `CHANGELOG.md`, `rfcs/accepted/` | 0 |

**Every one of the 37 is legitimate**, and each was inspected rather than counted: command
templates in handoffs (`{TAG}`, `{commit}`), mathematical notation in RFC 021 (`T^{commit}`), RFC
068's documented manifest line format (`{sha256}  {path}`), and quoted Rust format strings — the
`rfcs/README.md` hit is `` `other => "unsupported schema_version {other}"` ``, RFC 058's catch-all
arm. **No live instance of the defect exists on `main`.**

### 10.1 Why no shape-based rule works, which is a proof rather than an impression

The original defect was `` `max{B}Qᵢᵢ{B} = 1` `` — **inside a code span**, in a table cell, in a
current-facing index. So:

- **A rule that exempts code spans misses the defect itself.** The two `{B}` were in one.
- **A rule that includes code spans fires on all 37.** The legitimate uses are shape-identical:
  `{commit}` in a handoff and `{B}` in an index row differ by meaning, not by form.
- **A rule that admits an allow-list of names** — `TAG`, `commit`, `sha256`, `other` — is a phrase
  list keyed on content, which is what property **G** exists to condemn.

Every structural discriminator available therefore either misses the defect or fires on correct
documents. That is why this item has survived six releases of prose deferral: **its cost was
estimated once and never measured**, so each cycle reread an estimate rather than a measurement.

### 10.2 What remains possible, with costs

1. **A narrow shape rule: no brace token whose identifier is a single letter.** Catches the
   f-string leak class exactly, **0** occurrences today so it is clean and has teeth. Cost: it is
   close to the blocklist G condemns, and it is a rule written around one instance — P4's
   objection. It would have caught this defect and would not catch a leak spelled `{name}`.
2. **A convention change, then a gate.** Declare that current-facing and `accepted/`/`done/`
   markdown carries no brace token outside fenced blocks, rewrite the seven legitimate inline uses,
   then assert. Cost: it edits the text of **done** RFCs to satisfy a gate invented after they
   froze, which RFC 000's amendment discipline governs and which is a larger act than the defect
   warrants.
3. **A register row with a trigger, and no gate.** Cost: the class stays uncaught, but it is at
   last *controlled* rather than deferred by a cut plan's prose — which is the specific state rule
   1 forbids and the reason decision 4 scoped it.

**I recommend 3, and I am reversing my own §8 decision-4 recommendation to say so.** The item's
justification was that one assertion ends six releases of uncontrolled deferral; the assertion does
not exist at that price, and buying it at option 2's price edits frozen RFCs to catch a defect that
has occurred once and is currently absent. A row with a trigger discharges rule 1 honestly.

### 10.3 The blast radius, measured — and it changes the justification

§10.2 argued from *"no clean rule can be written"*. The owner asked the prior question — what the
issue actually touches — and measuring it gives a better argument than mine.

**What shipped, measured with `cargo package --list`.** A published package carries `Cargo.lock`,
`Cargo.toml`, `Cargo.toml.orig`, `.cargo_vcs_info.json`, `LICENSE`, `README.md` and `src`.
**Zero** files from `rfcs/` or `docs/` are in any package. The defect was in `rfcs/README.md`, so
**no user has ever been able to see it**: it was visible only to someone browsing the repository.
It is not a test issue, not a code issue, and it never reached a published artifact.

**The one markdown file that does ship is the root `README.md`**, in all six packages, where it is
also the crates.io landing text — the highest-reach document this project has. It holds **0** brace
tokens.

**And its most substitution-prone region is already protected by a stronger mechanism than any
brace rule.** `check_readme_landing` requires the README's Quick Start block to match a marked
region of `examples/device-mpc-step/src/main.rs` — a file that is **compiled and tested**. A
placeholder leaked into that block fails the match, and one leaked into the source fails to
compile. So the shipped README's generated part is asserted against working code, which is the
form property B asks for.

**What this leaves genuinely uncovered** is prose: the non-generated part of the shipped README,
and repository documents that no user receives.

### 10.4 The considered recommendation

**A register row with a trigger — but justified by reach, not by the difficulty of writing a gate.**
The surface where a recurrence could reach a user is one file, whose error-prone region already has
a stronger check than the one proposed. Spending a gate on brace shapes would add machinery to the
low-reach zone while the high-reach zone is already covered by better machinery, which inverts P5's
ordering.

**If more coverage of the shipped README is ever wanted, the P4-correct move is to extend the
mechanism that already works** — derive more of the README from tested sources — rather than to add
a second, weaker check of a different kind beside it. Recording that here so the next cycle inherits
the right mechanism rather than the one this cycle happened to consider.

### 10.5 Superseded by the philosophy test — 2026-12-13

**§10.4's recommendation does not pass the owner's philosophy, and is withdrawn.**
`rfcs/handoffs/post-0.30.2-scope/philosophy-test.md` tests it limb by limb and it fails three: P1,
because a row whose condition no mechanism can evaluate is a thing carried without a live purpose;
P3, because the register's bookkeeping holds while the thing booked cannot be evaluated; and P4,
because the right mechanism already exists and is stronger, so deferral is the wrong instrument for
a finished matter. **Consequence 2 is what condemns it**: a trigger that cannot fire leaves the row
indistinguishable from a disclaimer.

**The disposition that passes is closure.** The defect is fixed, zero live instances exist, zero
reach is possible because no `rfcs/` or `docs/` file ships, and the one document every user
receives has its substitution-prone region asserted against compiled code. Closing is not
deferring, so register rule 1 is not engaged — it forbids deferring work by prose alone, and a
finished matter is not deferred work.

**What is owed instead is smaller than a gate and is stated rather than filed:** the root cause was
interpolating into tracked prose, the safe form is literal text or an asserted substitution, and
that is a practice no gate can assert. Naming it as a known weakness is honest; filing it anywhere
that implies control would repeat the error this section corrects.

**So three of this cycle's four decisions stand and decision 4 changes**: candidate 2 is neither
scoped nor given a row. It is closed, and this cycle contains **no implementation work** — RFC 069
is the deliverable, and the binary-identity measurement it obliges is controlled by D1's replaced
trigger for a later cycle.

## 11. The cycle continues — 2026-12-13

**The owner authorized the next step and asked whose turn it is.** It is the dev team's, and the
handoff is `rfcs/handoffs/release-0.30.3/implementation-handoff.md`.

**The work is RFC 069 §4 item 2** — measure whether the release binary is byte-identical **across
machines** — because that is the obligation D1's replaced trigger names, and it is the one that
decides whether RFC 069's definition is satisfiable here at all. It is implementation (a workflow
and a dispatched run), not design, which is why it is not the architect's.

**Three facts fixed before the handoff, so the slice is specified rather than guessed:**

- **Zero build scripts exist in the tree.** Nothing embeds a timestamp or a path, which is why
  path-independence held and why the cross-machine prior is better than even.
- **`require_release_inputs` is a subset test**, so adding a seventh workflow file does not break
  the release gate — and the new file must *not* join `REQUIRED_FILES`, because a measurement is
  not a release input.
- **`crates/loeres-cli/Cargo.toml` declares `default = []`**, so the default build is unambiguous
  and no feature flag belongs in the command.

**Why this does not open a new scope document.** Scope documents are named for the *previous*
release, and `0.30.3` has not shipped, so `post-0.30.2-scope` is still the newest. Creating a
`post-0.30.3-scope` now would also move the register's `Confirmed`-cell target, obliging fifteen
rows to be re-confirmed for a cycle that has not happened. **This section is the amendment instead.**

**The slice does not make `0.30.3` a release candidate.** It touches no `crates/`, `docs/` or root
`README.md`, so the condition in that entry stays unmet. A measurement that comes back *different*
would be the more consequential outcome, and it still ships nothing.

## 12. The two remedies are not equal — measured 2026-12-13

> **Falsified 2026-12-14 at architect review 176, and left standing rather than rewritten.** The
> premise below is true — a musl binary's C runtime does come from rustup, not the host — but
> §12's conclusion that *"the fourth input collapses back into the second"* was too strong. The
> build environment also contains the **linker**, which musl leaves host-supplied, and the musl
> build differs across machines by sixteen bytes with an identical `.comment`. §12.1's weighing is
> therefore **reversed**: a pinned container buys exactly the input that is missing. See RFC 069
> Amendment 2. I measured one component of the fourth input and generalized to all of it.

The owner authorized pursuing Phase V's remedy. RFC 069 §0.1 named two and chose neither: a target
linking no system CRT, or a pinned build container. **Measuring the first before writing a
comparison makes the comparison largely unnecessary.**

**What was measured.** `cargo +1.100.1 build --release -p loeres-cli --target
x86_64-unknown-linux-musl` with `-C target-feature=+crt-static`, twice, from two different absolute
paths:

- **Byte-identical**, `5b09ce537e544850c895f87f49c18e1e9777a008dd12ebe346b8765c50006bdc`,
  1 533 656 bytes, `static-pie`.
- It **still carries** a `GCC: (GNU)` string and a build-id — so the naive reading is that musl
  changes nothing.

**The naive reading is wrong, and the reason is the whole point.** The strings differ by origin:

| binary | `GCC: (GNU)` | where it comes from |
| --- | --- | --- |
| gnu, dynamic | `16.2.1 20261122` | the **host's** gcc — `gcc --version` here is exactly 16.2.1 |
| musl, static | `9.4.0` | rustup's `self-contained/` objects: `crt1.o`, `crti.o`, `libc.a` |

The host cannot have produced `9.4.0`. Those objects ship **inside the
`rust-std-x86_64-unknown-linux-musl` component**, so the C artifacts linked into a musl build are
named by the *exact `rustc` version* rather than by the machine. **That is precisely the property
RFC 069 §0.1 said the triple was missing** — under musl the fourth input collapses back into the
second.

**The build-id is not a second problem.** It is a hash over the linked output, so it is derived: the
same-path and cross-path gnu builds matched *including* their build-ids. It reflects divergence
rather than causing it.

### 12.1 What this does to the comparison

**It is no longer balanced, conditionally.** If a CI musl build reproduces the local digest, the
container option costs more and buys nothing: an image to build, host, pin and maintain by one
owner, and a trust question moved from *"which compiler"* to *"which image"* rather than removed.
The musl option's costs are real but smaller and one-time: a second target in CI, a static binary
whose behaviour differs from the gnu one in ways the conformance corpus has never exercised, and a
user-visible choice about which artifact a channel would carry.

**So no comparison document is owed yet — a measurement is.** Writing a balanced weighing of two
options when one is a CI run away from being settled would be the hasty way.

### 12.2 Deliberately not amended yet

RFC 069 is **not** amended with this. The local result is mechanistic support, not the
cross-machine proof its §4 item 2 asks for, and amending a frozen design twice in one day — once
for a candidate and again for its confirmation — is the churn RFC 000's amendment discipline
exists to prevent. The amendment comes once, with the complete result.

**D1 is unchanged.** Its condition already reads *identical digests under a recipe whose inputs are
all named*; the musl recipe is a candidate for that recipe, and the row closes on evidence, not on
a candidate.

## 13. The container path, measured locally before it was designed — 2026-12-14

**The owner authorized the container.** Before writing a design, two things were measured, and both
changed what the design should say.

### 13.1 The cheaper remedy was tried first, and does not work on stable

`-C linker=` **is** stable and `rust-lld` ships inside the toolchain, so naming it directly would
have made an image unnecessary. Two forms, both real exit **101**:

```
-C linker=<sysroot>/.../bin/rust-lld -C link-arg=-flavor -C link-arg=gnu
-C linker-flavor=ld.lld -C linker=<sysroot>/.../bin/gcc-ld/ld.lld
    rust-lld: error: cannot open gnu: No such file or directory
```

**Recorded so nobody repeats them.** `rustc` will not arrange a raw-`lld` link for this target
without `-C link-self-contained=+linker`, which Amendment 2 measured as unstable. I stopped after
two attempts rather than hunting a third form.

### 13.2 Nobody has to build or host an image — which corrects a cost I stated

The official image resolves by digest, for amd64 linux:

| tag | digest |
| --- | --- |
| `rust:1.100.1-slim` | `sha256:6a8589f7477584a6dc4e8a573a3469fd8ce973e6c8124089da5bf37820d1c780` |
| `rust:1.100.1-bookworm` | `sha256:544d4010f765adba2f996d292a7c7e17ba6e980e9e55752568d861fa292bd601` |

**RFC 069's Amendment 2 overstates the cost.** It says a container means *"an image to build, host,
pin and maintain by one owner."* Measured: an existing official image pinned **by digest** means
nobody builds and nobody hosts. The real costs are narrower and should be stated as they are —
trusting the official image, updating one digest when the toolchain moves, and the pull in CI.
**The correction lands with the amendment that carries the result, not as a third amendment for a
candidate** — the same discipline §12.2 set and §12 then had to live with.

### 13.3 The local measurement

Built inside `rust@sha256:6a85…`, source mounted read-only, `CARGO_TARGET_DIR` outside the
workspace, at commit `a5fa979`:

```
sha256: 689da62602024a34d2ba1218ccdd36748632007462248a26306dcc98afa43023
size:   1476320 bytes
```

**Control: it repeats.** A second run of the same recipe on this machine produced the same digest.

**What the container changed, read from `.comment`.** The binary now names three producers:
`GCC: (Debian 14.2.0-19) 14.2.0`, `rustc version 1.100.1 (20ddd0171 2026-11-25)`, and
`Linker: LLD 23.1.5`. The gcc string is **the image's**, not this host's 16.2.1 that review 174
found — so the input Amendment 2 identified is now supplied by the pinned image. The size differs
from both earlier gnu builds, which is expected and is not the question; the question is whether
*this* recipe repeats on a different machine.

### 13.4 One trap worth naming before anyone writes the workflow

`rust-toolchain.toml` pins `channel = "stable"`. Inside the container that file is still read, so
without an override rustup would fetch **whatever stable is on the day** and silently defeat the
image pin — a recipe that looks pinned and is not. `RUSTUP_TOOLCHAIN=1.100.1` overrides it, and the
local measurement set it. This is in handoff 4 as its first trap.

### 13.5 The cross-machine result — 2026-12-14

**It reproduces.** Run `49180534586` at `540b473` built inside the pinned image under `docker` and
produced `689da62602024a34d2ba1218ccdd36748632007462248a26306dcc98afa43023`, 1 476 320 bytes. I
rebuilt at the same commit under `podman` and got the same digest and the same `.comment`.

**So the third recipe is the one that holds**, and the progression is worth stating as a whole:

| recipe | across machines | why |
| --- | --- | --- |
| gnu, host toolchain | **no** | the host's C toolchain version is written into the binary |
| musl, static | **no** | `.comment` is identical; the **host linker's** layout differs |
| gnu, inside `rust@sha256:6a85…` | **yes** | the image names the compiler *and* the linker |

**The container also insulates the build from the runner's environment** — `docker run` passes only
the two named variables, so `CARGO_INCREMENTAL` and `CARGO_TERM_COLOR` never enter. That was not
designed for; it is why the two runtimes agree.

**Recorded as RFC 069 Amendment 3**, together with the correction §13.2 measured: Amendment 2's
cost statement was wrong, and the amendment that carries the result is where that correction
belongs. D1's `condition:` trigger has fired and the row is rewritten, not retired — the condition
was about a recipe and the item is a channel.

### 13.6 RFC 069 §4 item 1 is answerable now, and the trade-off it states is gone

**§4 item 1 reads**, verbatim: *"the implementation RFC must decide **whose** toolchain is pinned:
the repository's, or only the release build's. **Pinning the repository's would change every
contributor's build**, which is a P5 question about a different audience than this RFC's."*

**That trade-off was real when written and the container dissolves it.** The release build's
toolchain is pinned by the **image digest**, not by a version string in `rust-toolchain.toml`, so
the repository's `channel = "stable"` can keep floating and **no contributor's build changes**. The
two audiences are separated by the mechanism rather than balanced against each other, which is what
P4 asks for — the right mechanism, not the one that happens to pass.

**Measured, not assumed, because the claim depends on where the toolchain comes from.** If rustup
fetched it at build time, the pin would be a network fetch wearing an image's clothes:

- Locally, `podman run --network=none -e RUSTUP_TOOLCHAIN=1.100.1 <image> rustc --version` prints
  `rustc 1.100.1 (20ddd0171 2026-11-25)`. **With no network at all**, so the toolchain is in the
  image.
- In run `49180534586`, every `info: syncing channel` and `info: downloading` line belongs to a
  **host** step — `dtolnay/rust-toolchain` and `rustup target add` — and **none to the container
  step.** Checked by reading the step prefix rather than the message: the first grep stripped it
  and reported three downloads, which would have been a false alarm against the container.

### 13.6.1 The hazard the mechanism introduces, which is checkable

**The recipe names the toolchain twice**: implicitly by the image digest, and explicitly by
`RUSTUP_TOOLCHAIN=1.100.1`, which is required because `rust-toolchain.toml` is still read inside
the container. **If a future bump changes the digest and not the override**, rustup would sync from
the network inside the container, and the recipe would look pinned, pass, and not be pinned — the
same shape as handoff 4's first trap, one level up.

**This belongs to §4 item 3's gate rather than to prose.** A gate that asserts the identity against
the recorded digest can assert, in the same pass, that the `RUSTUP_TOOLCHAIN` named in the workflow
equals the version the pinned image actually reports. Recording it here so the implementation RFC
inherits a named hazard instead of rediscovering it.

### 13.6.2 A correction to my own Phase V paragraph, one commit old

`rfcs/destination-sequence.md`'s new Phase V text names *"§4 item 3 … and item 4 … are both
unbuilt"* and **silently omits item 1**. At the time I wrote it, item 1 was neither built nor
addressed, so the omission understated the obligations by one. It is corrected in the same commit
as this section: item 1 is now named, with its decision recorded as *only the release build's* and
the evidence above cited, rather than dropped.

## 14. Rows born after this document froze, and one retired — 2026-12-14

**Register rule 7 requires this section rather than permitting it.** A row created after the newest
scope document froze is cited by a dated in-place amendment to that document, naming the authority
that created it; it is never exempted. This document is still the newest `post-*-scope` one,
because nothing has been released since `0.30.2`.

**`D16` is created by `rfcs/handoffs/release-0.31.0/scope-and-decision-points.md` §8 decision 4.**
No gate records which symbols a published crate exposes: `xtask/src/checks/public_api.rs` is a
token scan with no symbol inventory, so a published crate can gain or lose a public item with all
21 gates green. RFC 058's A5.4 forwarded it as *"a candidate for a later slice"* in `0.26.0` and
six releases carried it as prose, which is the state rule 1 forbids. Its trigger is a **`release:`**
— the scope document for the release after `0.31.0` — deliberately not an `event:`, because the
event that would otherwise trigger it is precisely what nothing observes. Its `Confirmed` cell
reads ``post-`0.30.2` `` because that is the cycle still in force.

**`D4` is retired by §8 decision 5 of the same document.** Its item — a phase claim no gate can
check, in two instances — is recorded as a known weakness in `rfcs/destination-sequence.md`'s Phase
IV paragraph, under rule 6, which deletes a retired row rather than striking it through. **§3.4 and
§7 of this document still name D4, and that is left standing as the record of what was true in this
cycle**, not corrected: the retirement is dated here and in the changelog entry, which is where rule
6 puts it.

**Nothing else in this document is amended.** Its §9 decisions are discharged, and §5's claim that
no additive work was queued is falsified by the `0.31.0` scope's §3.1 — recorded there as the
architect's error, with the enumeration that caused it, rather than patched here.
