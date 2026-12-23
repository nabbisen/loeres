# RFC 076 — The Failures This Project Already Knows About

**Status.** Proposed.

**Author.** Architect, 2026-12-23.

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

**Recommended: it should not.** The second cost is the decisive one: making expected failures part
of the green path trades a visible gap for an invisible false impression, and P5 ranks a misleading
signal above a missing one.
