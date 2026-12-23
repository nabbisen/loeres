# Philosophy test — holding, and not mechanizing the register's closure checks

**Architect, 2026-12-23, at `26b2529`.** The owner accepted both open items *"as recommended"* and
asked that each be verified against the fundamental philosophy and against what the architect knows
about the mathematics and the engineering. **The instrument is §1 of the companion
`philosophy-test.md` and is not restated.** One of the two positions survives intact and is now
grounded in the kernel's own contract rather than in scheduling reasoning. **The other survives only
as a conclusion: the reason the architect gave for it is false, measured below, and the corrected
trade-off is handed back.**

## 1. What *"as recommended"* can attach to, stated before it is relied on

**Neither item carried a recommendation**, so the phrase is read against the nearest thing to one in
each case, and the reading is written down rather than assumed:

- **Direction** — *"holding is what the tree already does"*, and the companion test's finding that
  *"hold is a legitimate answer and is not negligence."* Read as: **hold.**
- **The register's closure checks** — *"mechanizing the checks was weighed and is not proposed
  here."* Read as: **do not mechanize.**

If either reading is wrong, nothing has been spent: holding requires no work, and the second item is
a documentation correction either way.

## 2. Holding, tested against the mathematics

### 2.1 What the five adversarial failures actually are — measured, not recalled

The architect went looking for the defect that nested iterative methods classically carry: **the
inner solver stagnates, and the outer criterion reads the resulting lack of movement as
convergence.** If that were present here it would be the highest-reach P5 defect in the project — a
user types a command and is told a solve converged when it did not.

**Measured on all five failing fixtures:**

- `max_constraint_violation` is **exactly `0e0`** in every one. **The returned points are feasible.**
  These are not infeasible answers.
- `outer iterations 2 of 5000` — the outer loop stops far short of its cap.
- `projection_cap_hits 2` — the inner projection hit its sweep cap on both outer iterations.
- Deviation from the exact optimum: `4.54e-7` at `eps = 0.01`, then `4.10e-4`, `8.08e-4`, `1.34e-3`
  and `9.05e-4` as `eps` falls to `0.001`.

So the `feasibility_within_tolerance` category fails **not because a constraint is violated** but
because the projection was capped on a fixture labelled feasible. The harness's own failure line
says so: *"device hit the projection cap 2 time(s) on a feasible fixture."*

### 2.2 The defect was already prevented, and RFC 033 is where

`solve`'s own contract states it, and the kernel implements it:

> `Converged` requires three things together: the iterate is feasible …, the outer step is
> stationary, and **the final outer iteration's projection returned without hitting
> `projection_max_sweeps`** (RFC 033). A stationary outer step that fails the first or the third
> reports `NotConverged` with `NoProgress`.

**The third condition is exactly the safeguard the architect was hunting for.** A stationary outer
step is not sufficient; the inner solve must have finished on its own terms. And the fixtures assert
it rather than accommodate it — `qp-adv-parallel-angle-e0p002-001` carries
`status = "not-converged"`, `termination = "no-progress"`, with its own header recording that *"that
failure is a finding, not something the expected status was changed to hide."*

**So `status_match` passing on all 31 adversarial fixtures means the solver tells the truth about
these five.** A user is told the solve did not converge. P5 holds at its highest reach, and it holds
by mechanism rather than by disclosure.

### 2.3 The mathematics of the limit, and where the architect's own arithmetic stopped

The method is **Dykstra's algorithm**, and the kernel says what the literature says: it converges
linearly at a rate set by the angles between constraint normals, so as those normals approach
parallel the rate approaches `1`. The fixtures place `a1 = (1, 0)` against `a2 = (1, eps)`, an angle
of `atan(eps)`, which is the Friedrichs angle between the two constraint boundaries. **A rate of
`1 - O(angle²)` per cycle means the sweeps needed to reach a fixed projection tolerance grow without
bound as `eps → 0`, so no admissible cap rescues the small-angle cases.** That is why the project's
own text says an infeasible polyhedron shows *"a positive violation that does not shrink as
`projection_max_sweeps` is raised"* — the same reasoning, applied to a different symptom.

**What the architect could not confirm, and will not publish as if confirmed.** A
two-hyperplane `cos²(angle)` rate model was worked through to predict the observed deviations and
**does not reproduce them** — it mispredicts by orders of magnitude at `eps = 0.01`, which is
unsurprising once Dykstra's correction vectors and the box constraints are both in play, but it
means the quantitative half of this analysis is not established. **The qualitative conclusion rests
on the literature and on the kernel's own stated analysis, not on arithmetic performed here.**

**And one earlier claim of the architect's is corrected by the measurements above.** The five were
previously described as *"a monotone threshold consistent with conditioning degrading as `1/eps`"*.
**The pass/fail boundary is monotone; the error magnitudes are not** — `8.08e-4` at `eps = 0.004`
exceeds `4.10e-4` at `eps = 0.005`, and `9.05e-4` at `eps = 0.001` is below `1.34e-3` at
`eps = 0.002`. The threshold claim stands; the degradation claim was stated more precisely than the
data supports.

### 2.4 Verdict on holding

**Holding passes, and now for a reason stronger than "no defect was found."** The one real
mathematical limitation in the constrained path is Dykstra's rate under near-parallel normals. It is
disclosed where users read, quantified where it can be, reported honestly in the status by a
three-part convergence condition rather than a disclaimer, and pinned in the gate as a known-failing
set. **Replacing Dykstra with an active-set or operator-splitting projection would be a capability
decision, not a defect repair** — and on the device target it would trade bounded, allocation-free,
factorization-free inner work for none of those things, which is a cost P3 and P4 both charge
against it. Nothing in the mathematics obliges this project to move.

## 3. Not mechanizing the register's closure checks

### 3.1 The Consequence 2 objection, which is the right one to put first

§1.1 of `rfcs/deferral-register.md` states that no gate re-runs the fourteen closure checks and that
`Confirmed` records a person's word. **That is prose standing where a mechanism would otherwise be**,
and Consequence 2 refuses exactly that: *"a doc comment is the documentation analogue of
`#[allow(dead_code)]`."* The question is therefore not whether the note is honest — it is — but
whether the cost that justifies leaving the gap is real.

### 3.2 The cost the architect stated is false, and the measurement is one command

§1.1 says a gate would have to *"execute shell, a capability no check in this repository takes on."*

**Ten check modules call `Command::new` today** — `published_identity`, `throughput`, `doc_build`,
`supply_chain`, `published_metadata`, `release_gate` and its `package` module, `util`,
`review_evidence` and `conformance`. Process execution is not a capability this project declines; it
is routine here.

**And the capability is not even needed for thirteen of the fourteen.** D1, D2, D3, D5, D6, D8, D9,
D10, D12, D14, D15 and D16 are counts over file contents or a directory walk — precisely what
`doc_currency` already does in Rust for dozens of other claims — and D13's figure is already printed
by `review-evidence`. The fourteenth, D7, **is** `cargo xtask published-metadata` at exit `0`, which
is already an enforced gate inside `cargo xtask check`, so its closure check is discharged by the
suite that would be doing the checking.

**So the sentence leads with a barrier that does not exist, in a note whose whole purpose is to make
a gap visible rather than implied.** An overstated cost makes a gap look necessary, which is worse
than not writing the note at all.

### 3.3 What the real cost is

**Drift.** A row prints a command; a gate would run a Rust re-expression of it. Nothing would hold
the two together, and rule 3 of this register — *"the command whose result decides"* — exists because
a check whose stated form and enforced form diverge is the defect, not the fix. This project has paid
for that class repeatedly: `D9` and `D10` were each corrected twice for checks that counted
references in an importer rather than reading the generator, and `D11` was retired when a pinned line
number made its check read as **closed**.

That cost is real, it is the only one, and **it is smaller than the one the architect claimed**,
because thirteen of the checks are string counts whose Rust form would be a near-transcription rather
than a reinterpretation.

### 3.4 Verdict

**The conclusion may well stand, but it no longer follows from the reason given, so it goes back.**
The owner accepted *"not proposed"* on a stated basis that measurement falsifies. Under the owner's
own standard — a decision is theirs and the architect's job is to state each option's cost — an
authorization obtained against a false cost is not an authorization to rely on. **§1.1 is corrected
in the same commit as this test**, and the corrected trade-off is: thirteen checks are near-
transcriptions a gate could run with no new capability; the price is a second expression of each
check that can drift from the printed one; the failure it would catch is a `Confirmed` cell ticked
without the command being run, which has not been observed but which nothing could detect if it
happened. **Reach is the architect and the owner, so Consequence 1 ranks it low — which is an
argument about priority, not about whether the stated reason was true.**

## 4. What this test does not decide

Holding stands and needs nothing further. **The register question is reopened, by the architect,
against the architect's own note** — not because the owner's decision was wrong, but because the
basis offered for it was. No register row is proposed for it: a row here would park a question the
owner can answer in a sentence, which is the pattern the companion test already refused twice.
