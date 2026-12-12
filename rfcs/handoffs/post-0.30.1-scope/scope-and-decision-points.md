# Scope after `0.30.1` — candidates, the philosophy test, and decision points

**Architect scope proposal.** Written against the tree at `3d31c31`, after `0.30.1` was cut,
published and reconciled. Authorization is the owner's; sequencing and cost are the architect's
recommendation (RFC 047 §5 item 1).

**The owner's instruction was "scope 0.31 carefully with my fundamental philosophy kept in mind."**
It is the second cycle to carry that instruction. §5 reports, as last cycle's §5 did, that the
philosophy applied to the measured candidates does **not** produce a `0.31.0` — it produces the
patch already on `main`. Saying so twice is either the right answer twice or a scoping habit, and
§5.1 states the test that tells those apart, because the owner should not have to take the same
conclusion on trust a second time.

**The lead candidate is a defect `0.30.1` shipped and I did not catch.** §3.1. Both verification
commands this project documents fail from **every commit in the repository**, measured
exhaustively. It is the same defect class `0.30.1` was written to fix, eight lines away in the
same chapter.

## 0. The two ways I could answer this wrongly, and the one I did last time

**Wrong answer one: name a theme that fits the version.** `0.31` is a minor. The version
convention (`docs/src/development.md:371-377`) makes the version a *consequence* of the slices:
*adds functionality a caller can call* → a minor; *fixes a defect, or only measures or documents*
→ the patch already on `main`. Choosing content because it yields a minor inverts that.

**Wrong answer two: carry the previous scope's list forward.** Re-measured: candidate 1 of
`rfcs/handoffs/post-0.30.0-scope/scope-and-decision-points.md` is closed, its candidate 3 is
closed, and the page's largest item this time **did not exist last cycle** — it is a consequence
of what `0.30.0` and `0.30.1` shipped, and of a review sweep of mine that stopped eight lines
short.

**What last cycle's page got wrong, and the correction applied here.** Its §0 records that it
enumerated candidates from three complete sources — the properties, the phases, the residual list
— and missed the fourth, a one-line search of the tree, which cost it an item the tree had
explicitly asked that page for. **All four sources were run this time**, and §3.7 exists only
because the fourth one fired: `rfcs/handoffs/release-0.28.0/cut-plan.md:538` defers an item that
was closed three releases ago, and it misled this scope for one search before the code refuted it.

## 1. What is closed, and what is queued — measured

- `rfcs/accepted/` holds **one** RFC: `047-the-state-worth-aiming-at.md`. `rfcs/done/` holds
  **67**. `rfcs/proposed/` and `rfcs/archived/` hold **none**. Next free RFC number: **068**.
- `rfcs/destination-sequence.md`: Phases **I, II, III, IV** are `shipped`. **Phase V** (*the
  channel*) is `deferred`, `**RFCs.** —`. **Phase VI** (*point the evidence outward*) is
  `deferred`, `**RFCs.** 066, 067` — two pieces landed, the phase not entered.
- **Phase VI is now the only phase with landed work still `deferred`**, and the half that remains
  is the larger one: `xtask` is `publish = false`, so running a gate still means cloning.
- Property F, measured over `0.30.0..0.30.1`: `crates/loeres` and `crates/loeres-backend-static`
  are **unchanged**. `crates/loeres-device` gained **22 files, 2071 insertions, 0 deletions**, and
  **none under `crates/loeres-device/src/`** — `crates/loeres-device/Cargo.toml` plus twenty
  fixtures and `crates/loeres-device/tests/conformance_smoke.rs`. Test surface and one
  dev-dependency, which is RFC 067 S4 by design; no runtime surface reached the device path.
- `0.30.1` is published: six crates, each index `cksum` equal to the recorded package digest,
  `yanked=false`, verified by `published-identity --against-registry` at real exit **0**.

## 2. The measured state of all seven properties

Re-measured at `3d31c31`. Table source: `rfcs/accepted/047-the-state-worth-aiming-at.md:167-173`.

| | property | measured | evidence |
| --- | --- | --- | --- |
| **A** | stranger solves their own problem, no Rust, no clone | **met** for the stated subset | `cargo install loeres-cli --version 0.30.1` into an isolated root at publication; `loeres --version` exactly `loeres 0.30.1`; the chapter's own problem file reproduced **ten of ten** lines, `diff` real exit 0 |
| **B** | every claim a user can read is asserted by a gate | **5 of 6, and the sixth is worse than unasserted** | the digests' *value* is still asserted by no gate — `published-identity` is in **none** of `check`'s 21 gates — and the command documented for checking it **cannot run from any commit** (§3.1) |
| **C** | published artifact is the reviewed deliverable; the anchor covers what users receive | **substantially met**, unmoved | `--check` real exit 0 and `--against-registry` real exit 0 at publication, six of six; the residue is §3.1 and §3.2 |
| **D** | scope in the user's vocabulary, refusal first-class | **met** | `xtask/src/checks/refusal_vocabulary.rs:8`; `door_exit_status_findings` (`xtask/src/checks/doc_currency.rs:1234`); `docs/src/cli.md:125`'s infeasibility statement re-read and **true** |
| **E** | graduating costs a translation, not a rewrite | **met** | `door_grammar_findings` (`xtask/src/checks/conformance/spec_keys.rs:241`) |
| **F** | the device path's guarantees survive the front door | **met**, with what changed stated rather than claimed untouched | §1, fourth bullet |
| **G** | the destination's own claims are subject to B | **substantially met** | `xtask/src/checks/doc_currency.rs`; §3.1, §3.6 and §3.4 are three claim classes it does not reach |

**B did not move, and that is the shape of this scope.** `0.30.0` published a sixth readable claim
and `0.30.1` set out to assert it. It added two commands that do assert it — and documented them in
a form no reader can execute, so the claim a user reads about the claim is itself false. B is not
5 of 6 with one gap; it is 5 of 6 with one *mis-stated* gap, which under P5 is the worse condition.

## 3. What is open — ten candidates, each measured

### 3.1 Candidate 1 — both documented verification commands fail from every commit

**Measured, exhaustively.** The shipped `0.30.1` entry says *"`cargo xtask published-identity
--check` reproduces both from this same tag"*, and `docs/src/verification.md:126-127` says
`--check` *"re-derives and compares the two digests from a checkout of that release's tag."*

- At a fresh checkout of tag `0.30.1`: `--check` real exit **1** — *"`## [0.30.1]`'s entry carries
  no `**Published artifact identity.**` block to compare against"*. `--against-registry` real exit
  **1**, the same message. The block is written in the **post-release** commit, so the tag cannot
  carry it: tag `0.30.1` holds **0** identity blocks for its own version, and so does tag `0.30.0`.
- On `main`: the block exists, but `--check` keys on the workspace version, which the same commit
  bumped to `0.30.2`, so it looks for a `0.30.2` block and finds none.
- In the pre-bump `main` tree — the window `docs/src/development.md:289` instructs — **all twelve**
  digests mismatch, because every package embeds `.cargo_vcs_info.json` recording the workspace
  **HEAD sha1**: `5eae73285b…` there against `680ec0dd…` at the tag, read out of both `.crate`
  files.
- **Of every commit in history, exactly one carries the `0.30.1` block** — `0f52763c`, workspace
  version `0.30.2`. There is no commit where the block and the matching version coexist.

**It passed at publication only because I spliced a tree no commit equals** — the tag's checkout
with `main`'s `CHANGELOG.md` copied in. That is how `0.30.1`'s §10 record reads honestly and also
how the defect stayed invisible: the architect's procedure succeeded, so nothing asked whether a
reader's would.

**The fix is not to move the block into the cut commit, and the reason is structural.** Both
digests cover `.cargo_vcs_info.json`, which is inside the package (measured: `tar -tzf | grep -c`
is `1`). Writing the block into the tagged commit changes that commit's hash, which changes the
sha1 the packages embed, which changes the digests the block states. **It is a fixed point.** No
arrangement of the current algorithm lets a tagged tree carry its own correct digests.

**What a user can actually do, measured.** Download the `.crate` and hash it — the published bytes
carry the published `.cargo_vcs_info.json`, so both digests verify against a **download**, which
is what `0.30.1`'s own §10 did before extracting. The package half of that is already documented
as a one-`curl` convenience at `docs/src/verification.md:138-152`. **The content half has its
algorithm documented and no procedure**, and `--check` — which a reader is pointed at instead — is
the architect's pre-publication reproduction tool and not a reader's instrument at all.

**No gate reaches any of this.** `against-registry` appears **0** times in
`xtask/src/checks/doc_currency.rs`, and nothing asserts that a documented command can be run.

### 3.2 Candidate 2 — nothing makes the identity commands run without a person remembering

`published-identity` is in none of the **21** gates `cargo xtask check` runs
(`xtask/src/checks/release_gate.rs:189-226`) and in no workflow under `.github/workflows/`. Both
identity commands run because `rfcs/handoffs/release-0.30.1/cut-plan.md` §5 items 7-8 say to.

**This cycle produced the evidence that plan-remembered steps fail.** That same plan's §1 item 7
was wrong — it counted one phase numeral where the field had two — and `doc-currency` caught it at
the cut. A step a plan remembers is a step that is right until the plan is copied.

**Its design constraints are real and already measured**, which is why this is not simply "add a
gate": RFC 066 §7.1 measured that at an unpublished workspace version five of six crates cannot be
packaged at all (real exit `101`), and `--against-registry` needs the network, which no gate may.
**Candidate 1 must be answered first**: a mechanism that reliably runs an unexecutable command is
worse than no mechanism, because it converts a false sentence into a red gate nobody can clear.

### 3.3 Candidate 3 — R3, a coordinated two-file edit defeats the corpus-command gates

Architect review 169 §3, recorded at `rfcs/handoffs/release-0.30.1/cut-plan.md:290-299`. Editing
**both** `docs/src/verification.md:167` and the guard message in
`crates/loeres-device/tests/conformance_smoke.rs:97` to another working `loeres-device` command
leaves `doc-currency` **and** `conformance` at real exit **0** — measured with
`cargo test -p loeres-device --lib`, which runs 10 tests and **none** of the twenty fixtures. Seven
of the eight drift modes are held; this one needs a deliberate two-file edit. Closure is one line
and carries no count: assert that each corpus run's output names the corpus's own test path.

### 3.4 Candidate 4 — R4, a phase numeral in prose reads as a governing claim

Recorded at `rfcs/handoffs/release-0.30.1/cut-plan.md:301-310` and
`rfcs/done/067-an-identity-a-stranger-can-finish-checking.md` §0.3.
`governing_scoping_findings` treats **any** phase numeral in a `Governing scoping` field that also
cites `rfcs/destination-sequence.md` as a claim that the phase governs the RFC's work. RFC 067's
field mentioned a phase **negatively** — *"Phase V is not entered"* — and the gate read it as a
governing claim, real exit **1** at the cut. First such field in the tree, measured with
`grep -o 'Phase [IVX]*'`. The instance is closed by naming the phase without its numeral; the
class is open. Narrowing it by detecting negation in prose is a phrase blocklist, which property
**G** exists to condemn.

### 3.5 Candidate 5 — the phase-state mechanism, and why it is one design with candidate 4

`rfcs/destination-sequence.md:105-111` ends *"one worth a mechanism rather than this paragraph.
Recorded for a later scope"* — and this page is that later scope, as last cycle's was. The state
word records that a design landed, not that the current release's artifacts are identified, and no
gate can check the choice: `phase_rfc_findings` leaves `deferred` unconstrained and would accept
`scheduled` equally.

**What is new is that it now has a sibling.** Candidate 4 and this item are the same defect in two
places: **phase claims live in sentences**, so a gate must either read prose or accept whatever the
sentence says. A field that declares its phases and their relation in a **list** rather than in
prose would close both, and neither closes well alone. Last cycle this item was ranked *do not
schedule* with one instance; it now has two, which changes the evidence and is the reason it is
back on the page rather than silently carried.

### 3.6 Candidate 6 — `ROADMAP.md` misleads the reader the README sends there

`README.md:114` points a reader at `ROADMAP.md` as *"Roadmap and status"*. That file has three
sections: `## Next (approved 2026-09-12)`, `## Phases`, `## Current status`. **The section headed
`Next` contains only finished work** — it plans toward `0.21.0` and then narrates *"That sequence
is complete"*. Measured: the newest release the file's narrative names is **`0.22.2`**, against a
`0.30.2` workspace; the only `0.30.x` tokens in it are the RFC 024 currency block's, which this
cycle updated.

**`doc-currency` does not reach it, by design and correctly.** `## Current status` deliberately
restates neither the implemented scope nor the release list — *"a hand-maintained copy of either is
what RFC 048 deleted from seven documents"* — so the gate that would catch a stale copy has nothing
to compare. The defect is not a contradicted figure; it is a forward-looking heading with no
forward content, which is why property **G**'s mechanism cannot see it. **The capability claims in
`## Current status` were checked, not assumed**: *"Infeasibility is not detected as a status"*
agrees with `docs/src/cli.md:125`, and is true.

### 3.7 Candidate 7 — a deferral note that outlived its item and misled this page

`rfcs/handoffs/release-0.28.0/cut-plan.md:534-539` records **F23** — clause 5's version check being
a substring test over a paragraph naming many versions — and defers it: *"Not scheduled here …
Recorded for a future slice."* **F23 was closed in `0.29.0`.**
`paragraph_states_newest_published` (`xtask/src/checks/doc_currency.rs:2419-2425`) finds the lead
and requires the remainder to **start with** ``{newest_published}`,``, with a dedicated negative
test, `paragraph_states_newest_published_is_not_satisfied_by_a_mention_elsewhere`, naming the
`0.29.0` item that closed it.

This is the documentation analogue of dead code, and its reach is exactly one reader: the architect
scoping a cycle. It reached that reader today, and cost one search to refute from the code. Cheap
to fix and it is a **deletion**, which is where P1 points.

### 3.8 Candidate 8 — Phase V must not be scoped, by RFC 047's own words

`rfcs/accepted/047-the-state-worth-aiming-at.md` §5 item 2: the binary-identity question is
undecided, and *"no channel that ships a prebuilt artifact can be entered honestly before it has
one."* Unchanged by this release, and `0.30.1` deliberately stated so without naming the phase's
numeral (§3.4). Scoping it would require amending an Accepted RFC to permit work its own text
forbids, which is the inverse of P4. **Added 2026-12-12 (RFC 068 S6):** this deferral is now
controlled as **D1** in `rfcs/deferral-register.md`.

### 3.9 Candidate 9 — Phase VI's two remaining halves

**The corpus remainder.** `conformance/smoke`'s 28 fixtures are carried; the adversarial and
extended corpus is not. The 28-file subset was the owner's decision last cycle, taken on the stated
cost that every consumer of a carrying crate downloads whatever is carried. Nothing measured this
cycle changes that trade. **Added 2026-12-12 (RFC 068 S6):** this deferral is now controlled as
**D3** in `rfcs/deferral-register.md`.

**The gates half, which is the larger one.** `xtask` is `publish = false`, so running a gate still
means cloning — the sentence Phase VI exists to delete. The only shape that reaches a user is a
subcommand on the published door, which is functionality a caller can call, and therefore the one
candidate on this page that would honestly force a minor. Its costs are unchanged from last
cycle's §5 and are restated in §8 decision 2. **Added 2026-12-12 (RFC 068 S6):** this deferral is
now controlled as **D2** in `rfcs/deferral-register.md`.

**§3.1 changes this item's shape, though.** The user-facing half of Phase VI may not need `xtask`
published at all: what a reader needs is to verify the artifact they downloaded, and that is
`sha256sum` plus `tar` plus a documented manifest algorithm — no clone, no gate binary. If §3.1 is
answered that way, Phase VI's user-facing goal advances **without** new public surface, and the
gates half shrinks to "an auditor wants our gate, not their own check."

### 3.10 Candidate 10 — the residual table

Re-measured where measurement was cheap. `.git-exclude/release-evidence/680ec0dd…-v0.30.1/
EVIDENCE.md:13` still reads *"**Publication:** not performed or authorized"* for a release that
**was** published, so that line is now false rather than merely stale — but the directory is under
`.git-exclude/`, so its reach is the architect alone. `device-size-reference` has no `tests/`
directory and **0** `#[test]` items, so it still has no runnable test target. The two baseline
near-misses, `docs/src/development.md:166`'s 87 characters, the hand-maintained
`DOOR_EXIT_TRAITS`, the escape clause's absolute-literal and `parent()` blind
spots, and probe-B are carried unchanged from
`rfcs/handoffs/post-0.30.0-scope/scope-and-decision-points.md` §7 and
`rfcs/handoffs/release-0.30.1/cut-plan.md` §7.3. Reach remains zero to one reader.

**One residual was restated rather than carried, because its figure had moved.** The list named
*"`CHANGELOG.md:26` at 103 characters"*. Re-measured: line 26 is **96** characters; the 103-char
line is now at **`CHANGELOG.md:178`**, and the file holds **19** non-table lines over 100, the
longest **129** at `CHANGELOG.md:632`. A line number into `CHANGELOG.md` goes stale at every
release, because the file grows at the top — so that residual should be stated by content or by
count, never by line, and the same caution applies to any future citation into it.

## 4. The philosophy test

The five limbs as `rfcs/handoffs/post-0.28.0-carry-forward/philosophy-test.md` §1 states them, with
its two consequences: **P5 ranks by reach**, and **P1 and P5 collide on disclaimers**.

| | candidate | limbs engaged | reach | verdict |
|---|---|---|---|---|
| **1** | both documented verification commands fail from every commit | **P5**, **P2**, P1, P3, P4 | every reader of the identity block, and every future release's auditor | **schedule — first, and the theme** |
| **3** | R3, a coordinated edit defeats the corpus-command gates | **P2**, P3 | anyone trusting the two documented corpus commands | **schedule — one line, no count** |
| **6** | `ROADMAP.md`'s `Next` section has no next | **P5**, P1 | every reader who follows `README.md:114` | **schedule — cheap, and a deletion** |
| **2** | the identity commands run only because a plan says so | **P3**, P2 | every future release's users | **schedule, strictly after 1** |
| **7** | a deferral note outlived its item | **P1** | the architect scoping a cycle | **schedule — it is a deletion** |
| **4+5** | phase claims live in prose, in two places | P3, P4, (P1) | the architect and the owner | **design first; schedule only if it falls out cheaply** |
| **9** | Phase VI's halves | P5, P4, P1 | auditors, packagers | **corpus remainder: do not schedule. Gates half: owner's decision** |
| **8** | Phase V, the channel | P2, P4 | would-be packagers | **do not schedule — RFC 047 §5 item 2** |
| **10** | the residual table | P1, P3 | nobody, or one reader | **do not schedule** |

**Per-limb notes where a verdict turns on one.**

- **Candidate 1 is a false statement about how to check a claim, which is worse than the
  unasserted claim it replaced.** Last cycle ranked a false sentence in an apex document above
  absent mechanisms under P5, and the owner authorized that ranking. This sentence is worse placed
  than that one was: it is the instruction a reader is given *at the moment they try to verify*,
  and following it produces a red failure that looks like the project's own digests are wrong. Under
  P1 it is the disclaimer shape twice over — prose that documents an unexecutable command. Under P4
  the fixed point is the finding: the mechanism cannot be patched into place, so the design question
  is which thing a reader should be told to do instead.
- **Candidate 3 ranks above candidate 2 on cost, not reach.** One line, no count, and it closes the
  eighth of eight drift modes on a mechanism already shipped.
- **Candidate 6 is on the list because reach was re-measured, not because it is new.** It sat in
  the residual table at "reach zero to one reader". That was wrong: `README.md:114` sends every
  reader there under the words *"Roadmap and status"*. A residual's rank is a measurement, and this
  one had not been taken.
- **Candidates 4 and 5 are one design or neither.** Two instances in two releases is the evidence
  that moved this from *do not schedule*; it is not yet the evidence that a good mechanism exists.
  The wrong mechanism is known (reading prose, which property G condemns) and the right one — a
  declared list — is sketched and unbuilt. If it does not fall out cheaply it should be deferred
  **with this paragraph as the record**, not forced.
- **Candidate 9's gates half is the only honest route to a minor**, and §3.9's last paragraph is
  the reason I no longer think it is the right one: §3.1's answer may deliver Phase VI's
  user-facing goal with **less** surface rather than more.

**Candidates 1, 2 and 3 are one theme in that order:** *the verification we published, and whether
anyone but us can run it.* 1 makes the instruction true, 2 makes it fire without a person
remembering, 3 closes the last drift mode on the corpus half. Doing 2 before 1 would automate a
command that cannot succeed.

## 5. The version follows from §4, and it is **not** `0.31.0`

By `docs/src/development.md:371-377`: *adds functionality a caller can call* → a minor; *fixes a
defect, or only measures or documents* → **the patch already on `main`**.

| item | what it is | version force |
| --- | --- | --- |
| candidate 1 | corrects a false instruction; documents a procedure a reader can run | documents — **patch** |
| candidate 2 | a gate or workflow step; `xtask` is `publish = false` | gates — **patch** |
| candidate 3 | one assertion added to an existing gate | gates — **patch** |
| candidate 6 | rewrites a section heading and its content | documents — **patch** |
| candidate 7 | deletes a stale paragraph | documents — **patch** |
| candidates 4+5 | a field format and the gate that reads it | gates — **patch** |

**So the honest next release is `0.30.2`, which `main` already carries.** No bump, no version
slice, and `release-gate --intended-tag 0.30.2` is runnable from the first slice.

### 5.1 The test that tells a right answer from a habit

This is the second cycle to conclude *patch* against an instruction naming a minor, and that
pattern deserves a check rather than a repetition. The check is **what it would take to be wrong**:
a minor requires one item that adds something a caller can call. §3 contains exactly one such item
— candidate 9's gates half — and its cost is unchanged and stated. If that item were ranked first
by the philosophy, the answer would be `0.31.0`; it is not, and §4's note says why in one line.
**The conclusion is therefore falsifiable and was tested, not inherited.** What has changed since
last cycle is that §3.1 gives a reason to believe the minor is not merely unranked but
*unnecessary*: the user-facing half of the phase it would serve looks reachable with no new
surface at all.

## 6. Scope recommendation — one RFC, six items, in order

**RFC 068**, *the verification a reader can actually run*. Items in dependency order; A is the
theme and C is independent of it.

- **A. Make the identity instruction true.** Replace the claim that `--check` reproduces the
  digests *from the tag* — it cannot, from any commit — with the procedure a reader can execute on
  a **download**: `sha256sum` against the recorded package digest, and the documented manifest
  against the recorded content digest. State `--check`'s real role, the architect's pre-publication
  reproduction from a tree that is the tag plus the released entry, in
  `docs/src/development.md` where procedures live, and **not** in the chapter a reader checks
  artifacts from. Three shipped entries carry the false sentence — `0.30.1`, `0.30.0` and `0.29.1`,
  the last written retroactively — and per
  `docs/src/verification.md`'s own third clause, an in-place dated correction is admitted, and this
  cycle must perform one rather than leave two released entries misinstructing readers.
- **B. Make it fire without a person remembering** (candidate 2), only after A fixes what would
  fire. The offline-gate rule and RFC 066 §7.1's packaging measurement both constrain the shape; a
  tag-triggered workflow step is the candidate, and the RFC must state why a `check` gate is not.
- **C. Close R3** (candidate 3): assert that each corpus run's output names the corpus's own test
  path. One line, no count.
- **D. Give `ROADMAP.md` a `Next` section with a next in it** (candidate 6), or rename the section
  to what it contains and point forward from `## Current status`. Which of those two is the right
  shape is a documentation-design question and belongs in the RFC, not here.
- **E. Delete the stale deferral paragraph** (candidate 7), naming in its place the commit and the
  test that closed F23, so the record stays a record.

- **F. Tie every deferral to the schedule** — added to this RFC's scope on the owner's
  instruction after authorization: *"All what were deferred or will be deferred should be
  controlled with relation to the schedule. When, what trigger or what condition."*
  `rfcs/deferral-register.md` is written and carries all fourteen deferrals this project holds,
  each with a trigger of one of those three kinds and the command that says whether it is still
  open. What the RFC adds is the **mechanism**: `doc-currency` asserts that the newest scope
  document under `rfcs/handoffs/post-*-scope/` names every register row, and that each row's
  `Confirmed` cycle matches that document — so a deferral cannot be carried past a cycle without
  a person having re-read it, which is the control the instruction asks for.
  **One of the register's six rules cannot be mechanized and the RFC must say so**: rule 1, that no
  tracked document defers work by prose alone, would need a gate that recognises deferral language,
  and that is a phrase blocklist — property **G** exists to condemn one. Rule 1 stays a convention
  enforced at review, stated as such in the register's §1 rather than implied to be checked.

**Candidates 4+5 are deliberately not items.** They need a design pass before they can be scoped,
and §8 decision 3 records the owner's disposition.

## 7. Deliberately out of scope, with the cost of that

- **Phase V, the channel.** Blocked (§3.8). Cost: Loeres stays reachable only through `cargo`, so
  a user without Rust tooling still cannot install it. Property A's stated subset, honest about
  itself.
- **Phase VI's gates half.** Cost: an auditor still clones to run a gate. If item A lands, the
  sentence this costs us narrows from *"a user cannot check what they received"* to *"an auditor
  cannot run our gate on it"* — a smaller and more honest debt.
- **The corpus remainder.** Cost: the parity claim a reader can reproduce stays narrower than the
  one asserted internally, and the difference is stated in the chapter — a disclaimer, which is
  where P1 and P5 collide, carried deliberately for the second cycle.
- **Candidates 4+5, deferred by decision 3** and controlled as **D4** in
  `rfcs/deferral-register.md`, which records that this is the **second** deferral and that rule 5
  therefore forces it to be scheduled or retired next cycle, cost no longer being a sufficient
  reason. Cost of the deferral: `rfcs/destination-sequence.md` is the file the owner steers by, and
  two of its claim classes stay prose-checked. Every RFC that names a phase
  keeps inheriting §3.4's hazard and must disclose it at the point of use, as RFC 067 did.
- **The residual table** (§3.10), reach zero to one reader — except that `EVIDENCE.md:13` is now
  false rather than stale, for the architect's eyes only. All of it is now rows **D5**, **D6**,
  **D7**, **D8**, **D9**, **D10**, **D11**, **D12** and **D13** of `rfcs/deferral-register.md` —
  named one by one rather than as a range, for the reason RFC 068 Amendment 2 records — each with
  a trigger and a closure check that was **run**, not assumed: D5's was wrong on first writing,
  counting lines where it had to count occurrences, and would have opened the row falsely every
  cycle.

## 7.1 Added 2026-12-12 — a deferral created after this document froze

**Added 2026-12-12 (RFC 068 Amendment 2, architect review 170).** This document was final before
RFC 068's own Amendment 1 existed, and that amendment created one further deferral: **D14** of
`rfcs/deferral-register.md` — *no procedure exists for yanking a published version*, with an
`event:` trigger.

It is recorded here because the register's mechanism requires every row to be named in the newest
scope document, and D14 was born mid-cycle, after this one froze. Naming it here is not a
retrospective claim that it was weighed in this cycle's scoping — it was not, and could not have
been. What is true, and what this paragraph records, is that the deferral arose in this cycle,
which authority created it, and where its control now lives. Rule 7 of the register now states this
as the general case, so no later row born mid-cycle needs a decision of its own.

**Why it was deferred rather than scoped.** RFC 066 §2.6 is an explicit non-claim — *"Whether
crates.io still serves those bytes is the registry's to answer"* — so this project asserts nothing
about a published version's yank state, and a yank has never been performed. Writing a procedure
for an act that has not occurred, to support a claim deliberately not made, would be surface
built for a disclaimer. Its trigger is therefore the event itself.

**Added 2026-12-12 (architect review 173), under register rule 7.** A second deferral was born
after this document froze: **D15** of `rfcs/deferral-register.md` — `doc-build`'s failure
diagnostics are colour-fragile, though its verdict, which is the command's exit status, is not. It
was found while enumerating whether N7's colour defect had siblings elsewhere in `xtask`: it does
not, and the enumeration is in the row. As with D14, naming it here records when it arose and
where its control lives, not that this cycle weighed it.

## 8. Decisions, the owner's

1. **Authorize RFC 068's scope** — items A-E of §6. The alternative is **item A alone**, which is a
   defect fix and needs no RFC. Cost of A alone: the instruction becomes true while nothing makes
   it stay true, and R3's eighth drift mode and two stale documents remain, each cheap and each
   already measured. Cost of A-E: five items in one patch, which is the shape of the last two
   releases and the reason both took five review rounds.
2. **The version.** `0.30.2`, as §5 derives — or `0.31.0`, which requires candidate 9's gates half:
   user-facing verification surface on the door. Cost of `0.30.2`: nothing a user can *type*
   changes, for the third release running; the door stays as narrow as `0.29.0` made it. Cost of
   `0.31.0`: new public surface on a door deliberately narrowed, a standing obligation that cannot
   be withdrawn once scripted, each added item becoming a claim property B then needs a gate for,
   and — new this cycle — it would be built **before** §3.1 establishes what a reader should be
   told to run, so the surface would be designed against an instruction we know to be wrong.
   **I recommend `0.30.2`**, and record for the second time that this contradicts the instruction's
   premise.
3. **Candidates 4+5: design this cycle, or defer again.** Cost of designing now: a field-format
   change touches `rfcs/destination-sequence.md`, every `Governing scoping` field in 67 done RFCs,
   and the two gates that read them — large for an audience of two readers, and it competes with
   item A for the same review attention. Cost of deferring: a third instance arrives in some future
   cut, and the pattern — a gate that reads prose and a word no gate can check — is one the project
   has twice declined to fix while twice paying for it. **I recommend deferring**, and recording
   that this is the second deferral, so a third needs a reason beyond cost.

   **Decided 2026-12-12: deferred, and the deferral is controlled.** The owner authorized this
   recommendation and added the standing instruction that every deferral be controlled against the
   schedule — *"When, what trigger or what condition."* This item is **D4** of
   `rfcs/deferral-register.md`; its trigger is a third instance, and rule 5 escalates it next cycle
   whether or not one appears. The instruction applies to the other twelve deferrals too, which is
   why §6 gained item **F**.

## 9. Risks

- **This page's lead candidate is mine, found late.** §3.1 is a defect in the release I reviewed
  five times. Reviews 165-169 swept `docs/src/verification.md:154-167` claim by claim and never
  swept `:107-152`, where the identity instruction lives — the sweep stopped eight lines short of
  it. The risk is that the same boundary exists elsewhere: a paragraph adjacent to one I enumerated
  is exactly the place my method does not look.
- **Item A's correct answer is not certain.** Telling a reader to verify a *download* is right for
  property C, but it abandons the stronger claim — that the bytes reproduce from reviewed source —
  for the claim a user can check alone. If the owner reads the identity block's purpose as *source
  provenance* rather than *byte integrity*, item A's shape changes: it would instead document the
  splice honestly, which is uglier and keeps the stronger claim.
- **Item A must not simply delete the sentence.** That removes a false instruction and also removes
  the reader's account of how to check anything, leaving twelve digits with no procedure — the
  failure mode RFC 067 S1 was written to avoid when it narrowed the previous false claim in the
  same chapter.
- **Items B's shape may not exist.** If no mechanism can run the identity comparison without
  network access in a gate or credentials in a workflow, B should be dropped to a documented manual
  step with §3.2's P3 failure accepted and recorded — the same disposition last cycle's risk list
  gave its item C, which did then land.
- **`0.30.1`'s cut plan was wrong about a phase numeral and its §6.3 asserted a rule without its
  cause.** Both are recorded. The next cut plan must be derived again rather than copied, and
  §6.3's cause — `.cargo_vcs_info.json` — is now written down where the next derivation will read
  it.
