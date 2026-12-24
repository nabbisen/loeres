# RFC 076 — The Failures This Project Already Knows About

**Status.** Implemented (v0.33.0). Design frozen 2026-12-23. Amendments 1 and 2 were made while Accepted,
under RFC 000's in-place-amendment rule.

**Design approval.** The project owner accepted this RFC on 2026-12-23 (*"Accepted."*) and directed
that it be verified against their fundamental philosophy. **That verification failed one part of this
RFC and Amendment 1 corrects it** — the philosophy test is
`rfcs/handoffs/076-the-failures-this-project-already-knows-about/philosophy-test.md`.

**Author.** Architect, 2026-12-23.

## 0.2 Amendment 2 — §4 and Amendment 1 disagreed about where the pin applies (2026-12-23)

**Defect, and it is the architect's.** §4 says *"the suite asserts that the set of failing fixture
ids is exactly the known five"*. Amendment 1 says *"`cargo xtask check` runs the adversarial suite"*.
**These are not the same scope**, and the implementation reasonably followed the narrower one: run
directly, `cargo xtask conformance --suite adversarial` still prints a bare `FAIL` and says nothing
about five of those failures being pinned and expected.

**Found in review 205 (N2).** The person most likely to run the suite directly is the architect — the
corpus README instructs exactly that — and so is the person who currently gets the least context,
while `cargo xtask check` reports `PASS` for the same tree. **Two commands disagree and neither
explains the other.**

**Change — the verdict and the information are separated.**

### 4.M The suite's own command keeps its raw verdict and names the pinned pairs

`cargo xtask conformance --suite adversarial` **continues to exit non-zero and print `FAIL`.** Its
verdict is not softened, because the corpus README forbids softening a failure in terms and the raw
suite's charter is to report what the kernels actually did.

**What it gains is identification, not absolution:** its output names which of the failing pairs are
pinned expected failures and which are not. A reader then sees the same two facts the gate line
carries, without the verdict changing.

**The pin's verdict effect stays scoped to `cargo xtask check`**, as Amendment 1 set it. §4's "the
suite asserts" is corrected to mean: the *comparison* runs in both places; only `check` lets a pinned
pair pass.

**Reason.** A raw instrument that hides context and a gate that hides the gap are the same defect
facing opposite directions. Amendment 1 fixed the second; this fixes the first. **Neither required
changing a verdict** — both were satisfied by printing what is true, which is the cheapest correct
answer and the one this project keeps arriving at.

## 0.1 Amendment 1 — §9's recommendation was wrong, and §4 was scoped too narrowly (2026-12-23)

**Defect.** §9 recommended that `cargo xtask check` **not** run the adversarial suite, resting on one
claimed cost: that making expected failures part of the green path *"invites reading a green `check`
as 'the adversarial geometry works'"*. **That cost is not inherent — it assumed a bare `PASS`.**

**This project already has an idiom for a pass with a stated qualification**, and uses it today:
`review-evidence` reports `PASS (2 near-miss)`. A gate line reading `PASS (5 pinned expected
failures)` tells the reader exactly what a green run does and does not cover. **The reader is
informed, not misled, so the P5 objection collapses.**

**Worse, §9 as written had the P5 problem it was trying to avoid.** Under it, a maintainer who runs
`cargo xtask check` learns **nothing whatever** about the adversarial boundary. A stated
qualification is more informative than silence, and absence of information was the larger P5 cost all
along.

**Change — §9's recommendation is reversed and §4 is widened.**

### 4.N The suite runs inside `cargo xtask check`, and the gate line states the pin

`cargo xtask check` runs the adversarial suite. The pinned expected failures do not fail the gate,
and the gate line names them in the existing qualified-pass form rather than reporting a bare
`PASS`. A new failure, or an unexpected pass, fails the gate as §4 already requires.

**Measured cost: 12 seconds**, against the smoke suite's 1 second for a comparable fixture count —
the hard geometry drives the solvers to their iteration caps. That is the real cost of this
amendment, paid by every contributor on every run, and it is accepted because a regression in the
nearly-parallel regime is otherwise caught only when a person remembers to run the suite.

**This supersedes RFC 031's "reported, not enforced" for the adversarial suite only.** The extended
suite stays reported; it has no pinned failures to hold, so running it in `check` would buy nothing.

**Reason.** §9 invoked P5 to defeat a P3 concern, at a reach where P5 does not rank: both options are
maintainer-facing, so the owner's reach consequence is silent between them and cannot be used as a
tiebreak. With the false cost removed, robustness decides, and robustness says a boundary worth
pinning is worth holding on every run.

## 0. The question

**`cargo xtask check` passes while a suite in this repository exits 1.** The adversarial conformance
suite fails five fixtures. The failures are real, reproducible, mathematically expected, and
**disclosed to users**. Nothing is hidden.

**What is missing is control of the figure.** The disclosure is qualitative — the guide says these
fixtures *"fail at the suggested step"* — while the fact is quantitative: **five of nine**, at a sharp
threshold. **If a change made it nine, no gate would fail and no live document would be
contradicted.**

**Measured user consequence.** None today: the limitation is documented in the device user guide and
the kernels report `NotConverged` rather than claiming an exact projection they did not compute. The
consequence is *latent* — a regression in the nearly-parallel regime is invisible to every gate this
project runs.

## 1. What is already decided, and is not reopened here

- **RFC 013 §3.6** specifies `objective_within_tolerance` and `residual_within_tolerance` as
  `not-applicable`, because shipped reports carry no objective value and the projected-first-order
  contract has no residual output. **Both premises were re-verified at `0.33.0` and both still
  hold.** These categories are honest placeholders, correctly implemented. **Not a defect, and this
  RFC does not propose changing them.**
- **RFC 031** populated the extended and adversarial suites and made them **reported, not enforced**.
- **D3** carries the packaging question — which fixtures ship inside the published crates. Its closure
  check returns `68`, unchanged. **D3 is about download size, not enforcement, and does not cover
  this.**
- **The corpus is trustworthy.** Every expected value comes from an exact rational active-set
  reference, never from a kernel.

## 2. What was measured, 2026-12-23

| Suite | Fixtures | Real exit | Result |
|---|---|---|---|
| smoke | 28 | 0 | the suite `cargo xtask check` enforces |
| extended | 6 | 0 | reported only; `feasibility_within_tolerance` 6 passed |
| adversarial | 31 | **1** | reported only; **`feasibility_within_tolerance` 26 passed / 5 failed**, `solution_within_tolerance` 24 passed / 4 failed, `status_match` 31 passed / 0 failed |

**The five failures are the five smallest angles, and nothing else.** The nearly-parallel family
spans `eps` in `0.5, 0.1, 0.05, 0.02, 0.01, 0.005, 0.004, 0.002, 0.001`. The four largest pass; the
five at `eps ≤ 0.01` fail. **A monotone threshold, not scattered failures** — consistent with the
active-set system's smallest singular value scaling with the angle, so conditioning degrades as
`1/eps` and the projection's achievable accuracy degrades with it. **This is a conditioning limit of
the geometry, not a coding error**, which is why §4 proposes to pin it rather than to fix it.

**Where the figure lives today:** in two frozen handoff records, from the RFC 031 and RFC 033 cycles.
**No live document and no gate holds it.**

## 3. The gap, stated exactly

**Three true statements that do not add up to control.**

1. The user guide discloses that these fixtures fail — **without a count**.
2. The corpus README says *"a fixture the kernels fail here is a finding for the architect, never
   something to soften"* — **a standing instruction with no mechanism behind it**.
3. RFC 031 deferred enforcement: *"If the extended and adversarial suites later earn enforcement,
   that is a separate decision on evidence."* — **no condition, no trigger, no register row, and no
   statement of what evidence would suffice.**

**(3) is the one the owner's standing instruction reaches directly**: everything deferred must be
controlled with relation to the schedule, with the trigger or condition clarified. This deferral has
had none since RFC 031.

## 4. What this RFC proposes — pin the known-failing set

**`cargo xtask check` gains nothing, and the adversarial suite's own command gains an assertion.**
The suite asserts that the set of failing fixture ids is **exactly** the known five, and refuses any
difference in either direction:

- **A new failure** is a regression and fails the command.
- **An unexpected pass** also fails the command, and is the happier case: it means a kernel improved
  and the pinned set must be narrowed deliberately, under review, rather than drifting.

**Why the set and not the count.** A count of five is satisfied by five *different* fixtures failing.
The ids are the fact; the count is a summary of it.

**Precedent, not invention.** This project already pins a numerical figure this way: the bench gate
reports paths deviating from the exact optimum beyond a stated tolerance, as a figure that must hold.

**What does not change:** the kernels, the fixtures, the tolerances, the user guide's disclosure, and
RFC 013's two honest placeholders. **No predicate is weakened and no fixture is softened** — which the
corpus README forbids in terms.

## 5. What this cannot catch

- **It does not make the nearly-parallel regime work.** The limit is in the geometry's conditioning.
  Pinning records the boundary; it does not move it.
- **It does not enforce the suite inside `cargo xtask check`.** A maintainer who runs only `check`
  still sees nothing. §9 is exactly that question.
- **It cannot tell a conditioning limit from a bug** that happens to appear at the same angles. A new
  failure at `eps = 0.5` and one at `eps = 0.001` are reported identically, and only a person reading
  the geometry can tell which is which.

## 6. Cost

**Small.** One assertion over a set of ids, in a command that already computes the result. No new
fixture, no new reference, no kernel change, no runtime added to `cargo xtask check` unless §9 is
answered that way.

## 7. Recommendation

**Adopt §4.** It converts a standing instruction to a human — *"a finding for the architect"* — into
a mechanism, which is the same move RFC 075 made for the version event, for the same reason: this
project has now found five cases in two days where a claim held by prose alone was false or inert.

## 8. Decisions this RFC makes, because they are the architect's

**8.1 — RFC 013's placeholders stay.** Both premises were re-verified and hold. Reporting
`not-applicable` honestly is better than deleting a category a future contract will need, and this is
not the `#[allow(dead_code)]` shape: nothing is suppressed, and the report says plainly that the
category is not applicable rather than implying coverage.

**8.2 — the five are pinned as expected failures, not filed as a defect to fix.** The threshold
matches the conditioning of the geometry. Filing it as a bug would schedule work against mathematics.

**8.3 — this does not ship in a release that `release-gate` would refuse.** Per RFC 075 §4.1 and the
cut trigger `T3`, this work accumulates and is cut with the first change under `crates/`.

## 9. The question that is the owner's

**Should `cargo xtask check` run the adversarial suite, accepting the pinned failures as passes?**

- **It should not (recommended).** `check` stays the gate for what must always hold, and the
  adversarial suite stays a reported instrument the architect runs. **Cost:** a maintainer running
  only `check` sees no adversarial signal, and the pin is enforced only when someone runs the suite —
  so a regression is caught at review time, not at commit time.
- **It should.** Every commit then holds the nearly-parallel boundary. **Cost:** `check` grows the
  suite's runtime for every contributor on every run, and a fixture set that is *expected to fail*
  becomes part of the always-green path — which invites reading a green `check` as "the adversarial
  geometry works", the precise misreading this RFC exists to prevent.

**Recommended: it should — reversed by Amendment 1.** The second cost above was measured and found
not to be inherent: it assumed a bare `PASS`, and this project's own qualified-pass idiom states the
gap in the gate line. **The original recommendation, that it should not, was wrong** — it invoked P5
at a reach where P5 does not rank, and it left a maintainer running `check` with no adversarial
signal at all, which is the larger P5 cost. The real price is **12 seconds** per run.
