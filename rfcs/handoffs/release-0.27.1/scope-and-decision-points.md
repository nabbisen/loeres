# Release `0.27.1` — scope and decision points

**Status.** Drafted 2026-12-05 at `1813e56`, immediately after `0.27.0` was distributed.
**Not authorized.** Scoping and scheduling are the architect's; authorizing is the owner's.

## 0. The philosophy, applied as four tests rather than quoted

Every candidate below is judged by these, and two are **declined** by them:

1. **Clean** — does it remove something, or does it add machinery to hold a claim we could simply
   stop making? Prefer deletion. An unused thing is debt, not insurance.
2. **Safe and secure** — can it make a release say something false, or let a caller reach a state
   the type system should have refused?
3. **Robust and sophisticated** — is the mechanism earned by a measurement, or chosen because it
   sounds thorough?
4. **A user is not confused or misled** — would a careful reader of our APIs, docs or release pages
   form a belief that is wrong? This test is why S1 leads.

## 1. Proposed scope

### 1.1 S1 — the release page states a count it cannot keep true *(the release's reason)*

**A live defect, on `0.27.0`'s own public page, created by this afternoon's cut.**

`0.27.0`'s page says *"5 releases of this project were distributed and never published."* The
CHANGELOG now records **6**, and **`0.27.0` is the sixth**. Measured:

| Source | Value |
|---|---|
| `0.27.0`'s live release page | `5` |
| `CHANGELOG.md`, counted | `6` — `0.21.0`, `0.21.1`, `0.21.2`, `0.21.3`, `0.22.0`, `0.27.0` |

**The count is computed, not hardcoded** — `unpublished_released_count`
(`xtask/src/checks/doc_currency.rs:1631`) counts versions whose status is `released` *and* not
published, and its own test `unpublished_released_count_rises_to_six_with_a_sixth_unpublished_line`
asserts it reaches 6. **The function is correct. The sequencing is the defect**: `release-gate`
renders the page while this release is still `unreleased`, so the release is skipped by its own
count, and the post-release commit then makes the rendered number stale by exactly one — itself.

**This is the failure `release-0.25.2/cut-plan.md` §8 predicted**, in the form it survived into.
That plan found a *hardcoded* `5` and wrote: *"An optional action that cannot be declined without
making your own output false is not optional."* Making the count dynamic moved the defect from
*hardcoded* to *rendered too early*; it did not remove it. `package.rs:646-649`'s comment still
states the original intent, which the sequencing silently defeats. **`0.27.0` is the first
unpublished release since the count became dynamic, so this is the first time it could fire.**

**Why it leads, by test 4 and test 2:** RFC 021 §7 makes publication separately authorized and
**optional**. A mechanism that turns declining it into a false public statement converts an
owner's choice into a cost. And a reader who counts the CHANGELOG catches us out.

**Two fix shapes, and I recommend the first.**

| Option | Verdict |
|---|---|
| **Drop the count sentence** | **The only non-circular fix.** The page keeps *"Whether this version is on crates.io is stated in `CHANGELOG.md`"* — true, checkable, already there. **Removes a claim rather than building machinery to hold it** (test 1), and loses a figure no reader asked for that the CHANGELOG states better. |
| Render the page after the post-release commit | **Impossible, measured — not merely costly.** `release.yml` triggers on **tags only** (`.github/workflows/release.yml:7`), and `release-page.yml` runs on its completion. The post-release commit records `distributed`, which RFC 021 §7 *defines* as that tagged run concluding — so the page cannot be rendered from a tree recording a status that depends on the page's own run having succeeded. **Circular.** |
| Count this release as unpublished at render time | **Declined.** Correct only when publication does not happen: the same defect mirrored. |
| A follow-up workflow that rewrites the page | **Declined by test 1.** New machinery, and a second writer to the same artifact, to preserve a figure the CHANGELOG already carries. |

**So S1's shape is settled by measurement rather than preference, and I am withdrawing it as a
decision point.** §5 item 2 also measured that **nothing asserts the sentence**: it appears nine
times, but only `package.rs:665` speaks in the present tense. The other eight are historical
records in `rfcs/done/` and prior cut plans, which `release-0.25.2/cut-plan.md` §8 already ruled
**may honourably age**. No test reads it. Dropping it breaks nothing.

### 1.2 S2 — one assertion still runs only under `cargo test`

`every_fixture_in_the_corpus_has_the_symmetry_coverage_its_objective_form_implies`
(`xtask/src/checks/conformance.rs:1562`) is `#[cfg(test)]`-only, so `[conformance] PASS` does not
cover it. RFC 062 S3 moved the *spec-keys* assertion into `run()` (`:43-50`) and left this one.

**Already measured in `release-0.27.0/scope-and-decision-points.md` §6.1: no measurable gate cost**
— the move re-reads a corpus of tens of kilobytes. Closes `release-0.26.0/cut-plan.md` §9 item 5.
**Cheap, measured, and the last of that item's two halves.**

### 1.3 S3 — the RFC index is still not asserted to render

`release-0.27.0/scope-and-decision-points.md` §6.4 and its addendum. An unescaped `|` in a cell
silently drops the rest of the row, which cost **2829 characters, 63% of RFC 061's summary**, and
`check-rfcs` passed throughout. The assertion is ~10 lines and the addendum already measured the
two properties it needs: **per-table scoping with header detection** (without it, a first detector
produced two false positives out of three findings) and **counting unescaped bars only**.

**By test 4:** the index is how a reader finds the RFCs, and it is the one document whose
readability nothing checks.

### 1.4 S4 — review 149's three nits

Non-blocking, recorded, and all in files S2 does not touch:

1. `tests.rs`'s proof 7d computes `crossover = tolerance.sqrt()` = `√(n·ε·max)`, while A3.2, the
   doc comment and the test's own comment all document `√(n·ε)·max`. **Equal only because that
   construction pins `max = 1`**; its failure message names the undocumented form.
2. The negative-pivot fixture's header prints `d₁·d₂` beside a numerically identical tolerance band
   — they coincide because `d₂` is exactly `−2ε`, so `d₁·d₂ = −tolerance` by construction — which
   invites the reader to think the fixture sits on the acceptance boundary when it has ~120× margin.
3. One header sentence conflates the three *computed* determinants with the unique *exact* one.

## 2. Deliberately excluded, with reasons

### 2.1 The public-API gap — **still the heaviest open item, and still not ready**

Measured at `1813e56`: **341** `pub` items across the five published crates
(`loeres` 114, `loeres-cluster` 138, `loeres-device` 35, `loeres-backend-static` 31,
`loeres-backend-std` 23). `public_api.rs` asserts **forbidden tokens** and **empty public modules**
— not the surface. RFC 058 A5.4 recorded this release widening `loeres` by two symbols with every
gate green.

**Why it is excluded again, and this is a real constraint rather than reluctance:** every tool that
records a true API surface — rustdoc JSON, `cargo public-api`, `cargo semver-checks` — needs
**nightly**, and `rust-toolchain.toml` pins `channel = "stable"`. **So this item and the
long-parked "moving `channel = "stable"` pin" are one decision, not two.** Closing the API gap
means either admitting a second toolchain or accepting a line-scan inventory that records *names*
without *signatures*.

**It needs a design before it needs a release**, and a design is a decision point (§3 item 3), not
a slice to sweep into a minor whose other three items are small and measured.

### 2.2 `watch-runs`' dependency on one eventually-consistent index

`release-0.27.0/scope-and-decision-points.md` §6.3. **One observation** — a six-minute lag against
a 120s window. The gate fails **safe**. Choosing between cross-checking the per-workflow index and
retrying past the window needs the lag's **distribution**, which one sample does not give.
**Excluded until that is measured**, and the single sample must not become a constant.

### 2.3 The remainder of the long-parked set

Four of its members have closed since they were parked, which is worth recording so the list stops
being quoted at its original length: `tool_gate` now compares `cargo deny`'s reported version
(`supply_chain.rs`), `REQUIRED_FILES` carries `.github/workflows/no-std.yml`
(`release_gate/package.rs:31`), RFC 062 S2 made `workflow_files_are_required_inputs` reachable from
`check` (`release_gate.rs:171-178`), and RFC 062 S3 closed the spec-keys half of §9 item 5.

Still open and still excluded: RFC 047 Phases IV–VI, branches and pull requests with a required
check, the deictic self-reference class, `T4`–`T7`'s definitional home, `Carries RFCs` unverified,
the reproducibility question, the silent `pre-push` hook, `CAPTURED_EXAMPLES`'s and
`PUBLISHED_CRATES`'s completeness, and `destination-sequence.md`'s phase-`State` assertion.

## 3. Decisions, each the owner's

1. **Is `0.27.0` to be published to crates.io?** Not a settled question and not a "never" — see §4.
   **It interacts with S1**: publishing it makes its page's `5` correct again; leaving it
   unpublished leaves that page false by one until S1 lands.
2. ~~**S1's fix shape**~~ — **withdrawn as a decision; the tree answered it.** Re-sequencing is
   circular and the alternatives fail test 1, so S1 drops the sentence. Recorded here rather than
   deleted because I had parked it for the owner before measuring, which is the habit
   `check-the-tree-before-parking-a-question` exists to stop.
3. **Does the public-API design start now?** A design slice produces an RFC and no code, and would
   force the `channel = "stable"` decision with it. Declining keeps this release small and measured;
   accepting starts the heaviest open item while its coupling is understood.
4. **`0.27.0`'s live page** — whether I correct its count by hand via `gh release edit`, as was
   done for `0.26.0`'s title line, or leave it for S1 to make correct going forward. **Editing a
   public page is outward-facing and I will not do it unasked.**

## 4. What this release does *not* change

- No kernel, no solver behaviour, no new `SolverError` variant, no public API addition. **S1-S4 fix,
  measure and document, so this release is the patch already on `main`: `0.27.1`.**
  `docs/src/development.md:370-382` decides the version by what the slices do, and none of these
  adds a callable. **Corrected 2026-12-05, before any of it was executed:** this file and its
  directory were first written as `release-0.28.0` while this same paragraph said the scope was a
  patch — two incompatible claims in one document, and exactly the reader-confusion defect §0
  test 4 exists to catch. If §3 item 3 is taken and it adds a callable, the placeholder moves then
  and the directory is renamed with it, not before.
- **Nothing publishes.** Publication stays separately authorized and irreversible.

## 5. What I will measure before drafting any RFC

1. ~~Whether the page render can see the post-release state~~ — **measured 2026-12-05, before this
   file was first committed: it cannot, and the attempt is circular.** §1.1's table.
2. ~~Whether anything asserts the count sentence~~ — **measured: nothing does.** Nine occurrences,
   one live (`package.rs:665`), eight historical. §1.1.
3. **S2's real cost in the gate's wall clock**, re-measured rather than carried from §6.1.
4. **S3's detector against every tracked markdown table**, not only `rfcs/`, with the detector
   proved to fire on a deliberate bad row first.
