# Scope after `0.30.0` — candidates, the philosophy test, and decision points

**Architect scope proposal.** Written against the tree at `ab88fec`, after `0.30.0` was cut,
published and reconciled. Authorization is the owner's; sequencing and cost are the architect's
recommendation (RFC 047 §5 item 1).

**The owner's instruction was "scope 0.31 carefully with my fundamental philosophy kept in mind."**
§5 reports that the philosophy, applied to the measured candidates, does **not** produce a `0.31.0`.
It produces the patch already on `main`. That disagreement is the main finding of this document and
it is a decision point, not a refusal: §8 decision 2 states what a `0.31.0` would have to contain
and what that costs.

## 0. The instruction, and the two ways I could answer it wrongly

**Wrong answer one: name a theme that fits the version.** The owner said `0.31`, which is a minor.
The version convention (`docs/src/development.md:371-377`) makes the version a *consequence* of the
slices: *adds functionality a caller can call* → a minor; *fixes a defect, or only measures or
documents* → the patch already on `main`. Choosing content because it produces a minor inverts
that, and would put new surface on a door whose surface was deliberately narrowed in `0.29.0`.

**Correction, 2026-12-11, after authorization — this page shipped with one item missing, and it
was the one the tree had asked this page for.** `rfcs/destination-sequence.md:110` ends a paragraph
with *"Recorded for a later scope"*, and this document is that later scope. It omitted the item.
§3.8 now states it. The search that would have caught it is one line —
`grep -rn 'later scope' rfcs/` returns exactly that hit — and I did not run it; I enumerated
candidates from the properties, the phases and the residual list, which is three complete sources
and not the fourth. The ranking in §4 does not change, and §8's authorized decisions stand: the
item is *do not schedule*. What changes is that RFC 067 now has to make a phase-state claim knowing
no mechanism can check it, which §3.8 records and the RFC must carry.

**Wrong answer two: carry the previous scope's list forward.** `0.30.0` closed the item that topped
the last three philosophy tests, so the ranking is genuinely different now, and the single largest
candidate on this page did not exist two releases ago — it is a consequence of what `0.30.0`
shipped. Every property in §2 and every candidate in §3 was re-measured against `ab88fec`.

## 1. What is closed, and what is queued — measured

- `rfcs/accepted/` holds **one** RFC: `047-the-state-worth-aiming-at.md`. `rfcs/done/` holds **66**.
- `rfcs/destination-sequence.md`: Phases **I, II, III, IV** are `shipped`. **Phase V** (*the
  channel*) is `deferred` with `**RFCs.** —`. **Phase VI** (*point the evidence outward*) is
  `deferred` with `**RFCs.** 066`, one piece landed.
- Property F held through the release without a mechanism being asked to hold it:
  `git diff --stat 0.29.1..0.30.0 -- crates/loeres crates/loeres-backend-static
  crates/loeres-device` is **empty**, and `git diff --name-only 0.29.1..0.30.0 -- crates/` names
  **`loeres-cli` only**.
- Next free RFC number: **067**.

## 2. The measured state of all seven properties

Re-measured at `ab88fec`. Table source: `rfcs/accepted/047-the-state-worth-aiming-at.md:167-173`.

| | property | measured | evidence |
| --- | --- | --- | --- |
| **A** | stranger solves their own problem, no Rust, no clone | **met**, for the stated subset, and now on the published bytes | `cargo install loeres-cli` into an isolated root at publication: ten of ten output lines byte-identical to `docs/src/cli.md` §3's fence, empty stderr |
| **B** | every claim a user can read is asserted by a gate | **5 of 6** | the five of `0.29.1` hold; `0.30.0` added a **sixth** readable claim — the twelve digests — whose *value* no gate asserts (§3.1) |
| **C** | published artifact is the reviewed deliverable; the anchor covers what users receive | **substantially met**, from *unmet* | RFC 066 S1 shipped; `0.30.0`'s twelve digests agreed across tag rebuild, registry `cksum` and downloaded bytes. The residue is §3.1 and §3.2 |
| **D** | scope in the user's vocabulary, refusal first-class | **met** | `xtask/src/checks/refusal_vocabulary.rs:8`; `door_exit_status_findings` (`xtask/src/checks/doc_currency.rs:862`) |
| **E** | graduating costs a translation, not a rewrite | **met** | `door_grammar_findings` (`xtask/src/checks/conformance/spec_keys.rs:241`); the chapter's §7 asserted both ways since `0.29.1` |
| **F** | the device path's guarantees survive the front door | **met** | `xtask/src/checks/zero_bleed.rs:1`, the `no-std` gate, and §1's two measured diffs |
| **G** | the destination's own claims are subject to B | **substantially met** | `xtask/src/checks/doc_currency.rs`; §3.3 and §3.6 are two claim classes it does not reach |

**C moved and B did not, and that is the shape of this scope.** `0.30.0` took C from *unmet* to
*substantially met* by recording what users receive. In doing so it published a new claim a user can
read — twelve digests — and B asks that every such claim be asserted by a gate. It is not. The next
release's natural subject is therefore not a new property; it is finishing the one just moved.

## 3. What is open — eight candidates, each measured

### 3.1 Candidate 1 — the identity chain has three links and nothing closes the middle one

A consumer's trust in `0.30.0`'s digests rests on a chain:

1. **recorded digest == the tag's rebuild.** Asserted by `cargo xtask published-identity --check`,
   real exit `0`, offline.
2. **registry `cksum` == the bytes a consumer downloads.** Asserted by the consumer's own `cargo`,
   on every install, without this project's involvement — `docs/src/verification.md:113` says so.
3. **recorded digest == registry `cksum`.** **Nothing asserts this.**

Link 3 is what makes links 1 and 2 compose. Measured: `grep -rn 'index.crates.io\|static.crates.io\|
reqwest\|ureq' xtask/src/` returns **no fetch** — the only `curl` occurrences are
`xtask/src/checks/supply_chain.rs:34` and `:206`, which compare a workflow's pin table against its
own `case` arm and reach no network. `doc-currency` checks the block's *shape* only, by RFC 066
§2.4's own list: one block, the exact `PUBLISHED_CRATES` set both ways, 64 lowercase hex, a cargo
version named. It does not verify a value.

**RFC 066 §2.6 assigns link 3 to the reader, deliberately:** *"a reader compares our recorded value
against the `cksum` the index serves."* That is a legitimate design decision and this candidate does
not reopen it. The defect is narrower and it is ours: **no document tells the reader how.**
Measured: `index.crates.io` and `cksum` appear in **no** tracked user-facing document except the
single prose sentence at `docs/src/verification.md:113`, which names the comparison and not the
method — no URL, no command. The project assigns a verification step to a stranger and withholds
the step.

**At `0.30.0`'s publication link 3 was closed by hand**, by the architect, with `curl` against
`index.crates.io` for each of six crates. That is recorded in
`rfcs/handoffs/release-0.30.0/cut-plan.md` §9 as prose. It held because a person did it.

### 3.2 Candidate 2 — "publish from the tag, never from `main`" is an instruction, not a mechanism

`rfcs/handoffs/release-0.30.0/cut-plan.md` §5 item 1 says publication must run from a detached
worktree at the tag, *"because `Cargo.lock` is packaged, so a `main` that has moved past the tag
ships different bytes under the version the tag names."* It is correct and it is prose.

**The failure mode it guards is silent.** Publish from a moved `main`: the registry holds bytes the
tag does not produce, the identity block is still computed from the tag, `published-identity
--check` still gives real exit `0`, `doc-currency` still passes, and the only party positioned to
notice is a reader performing the comparison §3.1 does not tell them how to perform. This is
property C's first half — *"the published artifact is the reviewed deliverable"* — and it is held
today by the architect reading a plan.

This is candidate 1's other direction and the two share one mechanism, so §6 schedules them as one
item. Separating them would decide how a reader checks provenance before deciding whether provenance
is asserted at all.

### 3.3 Candidate 3 — `docs/src/verification.md:118` states something this project contradicts

The sentence that carries *why* the recorded digests deserve belief reads:

> Both are recorded in the release's own `CHANGELOG.md` entry, **the only file this project never
> rewrites**, and `--check` re-derives and compares them from a checkout of that release's tag.

**We rewrite it every release, in the entry that sentence is about.** Measured: commit `7768fa4`
changed `CHANGELOG.md` by 108 insertions and 1 deletion, all inside the `0.30.0` entry — the status
line flipped from `unreleased`, the identity block was added, and one paragraph's tense was
corrected because publication had falsified it (§3.6).

**This is a G-class defect and it is the worst-placed one on this page**: a false sentence, in a
user-facing verification chapter, asserting the immutability that is the reason to trust the
numbers next to it. It is also the cheapest item here. The honest rule is narrower and is worth
stating rather than deleting — the entry's heading, date and body claims are fixed at the cut; its
status line and identity block are *completed once*, afterwards, because neither fact can exist
before the release. Whether a correction like §3.6's is admissible under that rule is a design
question, not a wording one, which is why this is an RFC item and not a `sed`.

### 3.4 Candidate 4 — Phase VI: the corpus cannot run from a published artifact

Phase VI's own sentence: *"The conformance corpus and the gates become something a user or their
auditor can run against the artifact they received."* Measured state of both halves:

- **The corpus.** `conformance/` holds **78** tracked files — `conformance/smoke` 28,
  `conformance/adversarial` 32, `conformance/extended` 7. And `grep -rn 'conformance'
  crates/*/Cargo.toml` returns **nothing**: no published crate references it, so it is unreachable
  from any artifact a user receives.
- **The gates.** `xtask/Cargo.toml:10` is `publish = false`. Running a gate means cloning.

**The mechanism for the corpus half already exists and was proven last release.** RFC 066 S2 made
`loeres-cli`'s door test run from the package by shipping the fixtures it needs
(`crates/loeres-cli/tests/door/problem.toml`, `crates/loeres-cli/tests/door/expected-stdout.txt`),
and §5 item 8's publication proof measured it: `cargo test` inside the extracted published `.crate`,
real exit `0`, five targets, 40 passed. Extending that to the corpus is an application of a measured
mechanism, not a new one — P4's own test.

**The gates half is a different size and should not be assumed into this.** The runner lives in
`xtask/src/checks/conformance/` (four files) inside a `publish = false` crate; making it runnable by
a stranger means publishing a runner, which is new published surface and a standing obligation.

### 3.5 Candidate 5 — Phase V must not be scoped, by RFC 047's own words

`rfcs/accepted/047-the-state-worth-aiming-at.md` §5 item 2 names the binary-identity question as
undecided and then states the consequence: *"Property C depends on its answer; and no channel that
ships a prebuilt artifact can be entered honestly before it has one."*
`rfcs/destination-sequence.md` calls Phase V *"the half with standing obligations."*

**So Phase V is blocked, and recording that is the finding.** The sequence file lists Phase V before
Phase VI; the order is advisory, and here the earlier phase is the one that cannot be entered. A
scope that took Phase V next would be choosing a channel before the identity of the thing shipped
through it has a definition — and `0.30.0` is the release that showed how much work one artifact's
identity actually is.

### 3.6 Candidate 6 — a released entry's prose can state publication state, and nothing looks

Found while executing this cut, recorded as the post-release commit's eighth row. The `0.30.0`
entry's last paragraph read *"`0.30.0` is not published, so `cargo package` still exits `101`"* —
true when written at the cut, false the moment publication succeeded, inside the release's own
entry, which is a user-facing document. I corrected it to past tense in `7768fa4`.

**The class recurs at every release** whose entry describes work that publication changes, and
`§6.0`'s derivation method cannot find it: that method enumerates what *reads* publication state,
and this is prose that *states* it.

**A phrase blocklist is the wrong mechanism, by this project's own account.** RFC 047's property G
exists because `docs/src/threat-model.md` once opened with a stale version while twenty gates
passed, *"because the only currency check over that file is a blocklist of phrases each added after
an earlier incident."* Adding `is not published` to a list of forbidden strings would reproduce
exactly that. A structural rule is possible — bounding where in an entry publication state may be
stated — and designing it is the work, which is why this is a candidate and not a fix.

### 3.7 Candidate 7 — residuals, measured and ranked at zero

Carried unchanged from `rfcs/handoffs/release-0.30.0/cut-plan.md` §7.4 and §7.5, plus three found
this cycle. None is scheduled; each is recorded so the next scope decides rather than rediscovers.

| residual | reach | note |
| --- | --- | --- |
| the probe-B residual (`doc-currency`'s §7 scan reads `loeres::`-prefixed names only) | a doc editor | §3.6 of the previous scope's reasons still hold |
| `DOOR_EXIT_TRAITS` hand-maintained against the `where` bound | maintainers | one comment line is the link (review 161 N4) |
| the `published-metadata` escape clause sees neither an absolute literal nor a `parent()` climb | latent | **zero instances**: `grep 'join("/\|parent()' crates/*/tests/*.rs` exits 1 across all six publishable crates. Disclosed in the shipped `0.30.0` entry — a disclaimer, which P1 and P5 collide on, and the reason it stays on this page |
| `device-size-reference` has no runnable test target | maintainers | `publish = false` |
| `.git-exclude/release-evidence/<sha>-v0.30.0` names every candidate run as a release's | architect | §7.5 of the cut plan |
| `EVIDENCE.md:13` reads `**Publication:** not performed or authorized` for `523dd05`, which was published | architect | accurate about the *run*, stale about the *release*; untracked, one reader |
| `docs/src/development.md:166` at 87 chars; `CHANGELOG.md:26` at 103 | nobody | no gate enforces either width |
| the two baseline near-miss citations | nobody | their value is in not moving |
| `ROADMAP.md:42`'s `## Next (approved 2026-09-12)` heading, nine releases old | a visitor | every sentence under it is true and it says so; `ROADMAP.md:11` points forward to the sequence file |

### 3.8 Candidate 8 — a phase's state word is checked by folder location, not by its own sentence

**Added by the correction in §0, from `rfcs/destination-sequence.md:110`.** RFC 053's Amendment 2
(`0.29.0` item C) and Amendment 3 (`0.30.0`) made `phase_rfc_findings`
(`xtask/src/checks/doc_currency.rs:2604`) derive a phase's state from where the RFCs it names
resolve: `scheduled` requires at least one named RFC not yet in `rfcs/done/`, and once every named
RFC is in `done/` the phase must read `shipped`. The sequence file states the consequence itself:
*"The word therefore records that the design landed, not that the current release's artifacts are
identified — a narrower claim than this file made before those amendments, and one worth a
mechanism rather than this paragraph."*

**Measured:** `deferred` is left entirely unconstrained by that check, so a phase carrying named
RFCs may read `deferred` or `scheduled` and **both spellings pass**. Phase VI is the live instance:
it names RFC 066 (in `done/`) and will name RFC 067, and no gate can say which word is true.

**It is not scheduled, and the reason is that the alternative is worse.** A mechanism that checked a
phase's state against its own sentence would have to read that sentence — the thing a gate cannot
do, and the thing RFC 047's property G exists to stop us faking with a phrase list (§3.6). The
honest intermediate is the one this project already uses: the phase's paragraph states which piece
landed and what remains, in prose, and the state word is chosen by the architect and recorded with
its reasoning. **RFC 067 must therefore make a claim about Phase VI that no gate verifies**, and say
so where it makes it. That is a disclosure, which is the shape P1 and P5 collide on, and it is
carried deliberately rather than closed with machinery that could not work.

## 4. The philosophy test

The five limbs as `rfcs/handoffs/post-0.28.0-carry-forward/philosophy-test.md` §1 states them, with
its two consequences: **P5 ranks by reach**, and **P1 and P5 collide on disclaimers**.

| | candidate | limbs engaged | reach | verdict |
|---|---|---|---|---|
| **3** | `verification.md:118`'s false immutability claim | **P5**, P2, P1, P4 | **every reader of the identity block** | **schedule — first, and cheapest** |
| **1** | nothing closes the middle link, and the reader is not told how | **P2**, P3, P5, P4 | an integrator or auditor, and the stranger RFC 066 was written for | **schedule — the theme** |
| **2** | publish-from-the-tag has no mechanism | **P3**, P2, P4 | every future release's users | **schedule, with 1 — one mechanism** |
| **4** | the corpus cannot run from a published artifact | P5, P4, P1 | auditors and packagers | **schedule — the corpus half only** |
| **6** | a released entry's prose can state publication state | P5, P3, P4 | readers of the newest entry | **schedule if cheap; it is an RFC question** |
| **5** | Phase V, the channel | P2, P4 | would-be packagers | **do not schedule — blocked by RFC 047 §5 item 2** |
| **7** | the residual table | P1, P3 | nobody, or one reader | **do not schedule** |
| **8** | a phase's state word is unverifiable against its own sentence | P3, P4, (P1) | the architect and the owner | **do not schedule — the mechanism would have to read prose** |

**Per-limb notes where a verdict turns on one.**

- **Candidate 3 is the only *false statement* on the page, and that decides its rank.** Every other
  candidate is a missing mechanism or an unreachable capability. The previous scope ranked a false
  sentence in an apex document above absent features under P5 — *"for users not to be confused or
  misunderstand"* — and this one is worse placed than that one was: it is the stated reason to
  believe the digests, next to the digests. It is also the cheapest item here.
- **Candidate 1 is the only candidate engaging P2 at the artifact**, and it is the completion of
  what `0.30.0` shipped rather than a new direction. Under P1 its two halves *remove* things: an
  undocumented obligation on the reader, and a prose instruction at publication. Added machinery is
  one documented command and one exit status.
- **Candidate 2 ranks on P3 alone and that is enough.** *"Holds without a person remembering"* is
  the limb; today the thing remembering is the architect reading §5 item 1 of a plan. The cost of
  being wrong is users receiving bytes nobody reviewed, which no other candidate can cause.
- **Candidate 4 is split, deliberately.** The corpus half applies a mechanism this project has
  already measured; the gates half publishes a runner and takes on a standing obligation. P1 says
  added machinery is a cost, so the halves are not one item and must not be scoped as one.
- **Candidate 5 is not scheduled and the reason is not cost.** It is excluded by the words of the
  RFC that defines the destination. Scoping it would need RFC 047 amended first, and amending an
  Accepted RFC to permit work its own text forbids is the inverse of P4.
- **Candidate 6 is on the list without a mechanism**, which is unusual and deliberate. The wrong
  mechanism is identified (a phrase blocklist, which property G exists to condemn) and the right one
  is not yet designed. If the design does not fall out cheaply it should be deferred with this
  paragraph as the record, not forced.

**Candidates 3, 1 and 2 are one theme in that order.** All three are *"the identity we published,
and what a stranger can do with it"*. 3 fixes what we say about it, 1 tells a reader how to check
it, 2 makes the thing we claim about it true by mechanism. Doing 1 before 3 would document a
verification method while the chapter containing it states a false reason to trust the numbers.

## 5. The version follows from §4, and it is **not** `0.31.0`

By `docs/src/development.md:371-377`: *adds functionality a caller can call* → a minor; *fixes a
defect, or only measures or documents* → **the patch already on `main`**, with nobody bumping
because the placeholder was right.

Applied to §6's recommended content, item by item:

| item | what it is | version force |
| --- | --- | --- |
| candidate 3 | corrects a false sentence in a book chapter | documents — **patch** |
| candidate 1 | a documented reader-facing command; a recorded comparison | documents — **patch** |
| candidate 2 | a publication step that exits non-zero instead of a sentence | `xtask` is `publish = false`; no caller gains anything — **patch** |
| candidate 4, corpus half | fixtures move into a package; tests run from it | adds no public item — **patch** |
| candidate 6 | a `doc-currency` clause | gates — **patch** |

**So the honest next release is `0.30.1`, which `main` already carries.** No bump, no version slice,
and `release-gate --intended-tag 0.30.1` is runnable from the first slice.

**`0.31.0` is available and it is a decision, not a derivation.** The only candidate on this page
that could honestly force a minor is Phase VI's *gates* half, in the one shape that reaches a user:
a subcommand on the published door — `loeres verify`, or a conformance runner a user can type —
which is functionality a caller can call. Its costs, stated rather than ranked away:

- **New public surface on the door**, whose surface `0.29.0` deliberately narrowed to `run()` plus
  `contract`'s eleven constants (now twelve). Every item added becomes a user-readable claim, and
  property B then requires a gate for each.
- **A standing obligation.** A verification subcommand must keep working against every future
  release's artifacts, and it is the kind of surface that cannot be removed once a user scripts it.
- **It is the second half of a phase whose first half is not done.** The corpus is still unreachable
  from a package; publishing a runner before the thing it runs is reachable inverts the order.

My recommendation is `0.30.1`. A minor would be the right call only if the owner wants the door
itself to carry verification, which is a product decision about what Loeres *is*, not a scheduling
one — and under P1 it is the only item here that adds rather than removes.

## 6. Scope recommendation — one RFC, four items, in order

**RFC 067, working title: *the identity a stranger can finish checking*.** One design, because
candidates 3, 1 and 2 are three statements about one chain and splitting them produced the
*"decide the carrier before the cargo"* error the `0.28.0` test caught.

1. **Item A — `docs/src/verification.md:118` says what is true** (candidate 3). The replacement
   states the real invariant and what completes afterwards, and the RFC decides whether a
   falsified-prose correction like §3.6's is admissible under it. Cheapest item; highest reach.
2. **Item B — a reader is told how to close link 3** (candidate 1). The index URL, the command, and
   which of the two digests it compares, in the chapter and referenced from the identity block's own
   paragraph. RFC 066 §2.6 already assigns the job to the reader; this makes the assignment usable.
3. **Item C — publication asserts it published the tag's bytes** (candidate 2). The comparison the
   architect performed by hand at `0.30.0` becomes a step with an exit status: fetch each crate's
   index entry, compare `cksum` to the recorded package digest, fail on any mismatch. **Not a gate**
   — it needs the network, and `cargo xtask check` has none; the precedent for shelling out to a
   network tool is `watch-runs` with `gh` and `supply-chain` with `cargo deny`.
4. **Item D — the conformance corpus runs from a published package** (candidate 4, corpus half),
   applying RFC 066 S2's measured mechanism. The RFC must decide which crate carries which cases and
   what that costs in package size; `conformance/adversarial`'s 32 files are the question, not
   `conformance/smoke`'s 28.

**Item E, conditional — candidate 6**, if and only if a structural rule falls out of item A's work
without a phrase list. The record in §3.6 is the alternative and is sufficient.

**Sequencing.** A before B before C; D is independent of all three and can go first or last. Item A
is a defect fix and could ship alone, which makes it the natural first slice regardless.

## 7. Deliberately out of scope, with the cost of that

- **Phase V, the channel.** Blocked (§3.5). Cost of leaving it: Loeres remains reachable only
  through `cargo`, so a user without Rust tooling still cannot install it. That is property A's
  stated subset and the subset is honest about itself.
- **Phase VI's gates half.** Cost: an auditor still clones to run a gate, which is the sentence
  Phase VI exists to delete, and the phase stays `deferred` for at least one more release.
- **The escape clause's absolute-literal and `parent()` blind spots.** Latent, zero instances
  measured. Cost of leaving it: a future test file could escape its package root through a shape the
  clause cannot see, and the shipped `0.30.0` entry *discloses* this — which is the disclaimer shape
  P1 and P5 collide on. It stays listed rather than closed because closing it well means deciding
  whether the clause should parse paths at all, and that is a larger design than its reach justifies
  today.
- **A mechanism for phase-state truth** (§3.8). Cost of leaving it: `rfcs/destination-sequence.md`
  is the file the owner steers by, and one field in it carries a word chosen by judgment and checked
  only for folder consistency. RFC 067 inherits that and must disclose it at the point of use.
- **The seven other residuals.** Reach zero to one reader (§3.7).

## 8. Decisions, the owner's

1. **Authorize RFC 067's scope** — items A-D of §6, with E conditional. The alternative is a
   narrower authorization of item A alone, which is a defect fix and needs no RFC; its cost is
   that the false sentence is corrected while the obligation it misdescribes stays undocumented,
   so a reader is told the right reason to trust numbers they still cannot check.
2. **The version.** `0.30.1`, as §5 derives — or `0.31.0`, which requires adding user-facing
   verification surface to the door. Cost of `0.30.1`: nothing a user can *type* changes this
   release; the release is infrastructure and documentation, and the door stays as narrow as
   `0.29.0` made it. Cost of `0.31.0`: new public surface, a standing obligation, each added item
   becoming a claim property B then requires a gate for, and the second half of a phase shipping
   before its first. **I recommend `0.30.1`** and record that this contradicts the instruction's
   premise.
3. **Item D's corpus subset.** All 78 files, or `conformance/smoke`'s 28 only. Cost of all 78: every
   consumer of the carrying crate downloads the adversarial corpus whether or not they run it. Cost
   of 28 only: the parity claim a user can reproduce is narrower than the one this project asserts
   internally, and the difference must then be stated where a user reads it — which is a disclaimer,
   and §3.7's last column is where disclaimers end up.

## 9. Risks

- **This page's own ranking could be wrong about reach.** Candidate 3 is ranked first because a
  false sentence outranks a missing mechanism under P5. If the owner reads the identity block's
  audience as narrower than I do — auditors only, not integrators — then candidate 4's corpus half
  outranks it, and the order becomes D, A, B, C. The measurement that would settle it is who reads
  `docs/src/verification.md`, and I do not have it.
- **Item C adds a network step to a project that has none.** `xtask` has zero network dependencies
  and that is a design property, not an accident. Item C keeps it by shelling out rather than
  linking a client, and it must stay out of `cargo xtask check` or the gate set stops being
  runnable offline. If the RFC cannot hold that line, item C should be dropped to a documented
  manual step and §3.2's P3 failure accepted and recorded.
- **Item A could be answered too narrowly.** The tempting fix is to delete the clause *"the only
  file this project never rewrites"*. That removes a false statement and also removes the reason the
  digests are believable, leaving a reader with no account of why the record is trustworthy. The
  item is to state the true invariant, not to delete the claim.
- **`0.30.0`'s own post-release commit found a row its derivation could not produce** (§3.6). The
  next cut's §6 must be derived again, and the method's scope — consumers, not prose — is now a
  known limit rather than an assumption.
