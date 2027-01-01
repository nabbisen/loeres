# RFC 081: A Result You Can Check

**Status.** Accepted (design frozen 2026-12-26). Amendments 1, 2, 3, 4, 5, 6, 7, 8, 9, 10 and 11 are approved.

**Design approval.** The project owner accepted this RFC on 2026-12-26 (*"Yes. Accepted."*),
including the cluster solver refusing, by default, a matrix that is not exactly symmetric, which was
put to them with it. The owner approved Amendment 1 on 2026-12-28 (*"Yes. Approved."*), including
that a very large server problem is refused, or waits long, unless the caller trusts convexity. Asked
to verify it against their philosophy, the architect proposed Amendment 2, which the owner approved
the same day (*"Yes. Approved."*), and Amendments 3 and 4 on 2026-12-29. With Amendment 4 the owner
asked that it be verified against their philosophy and not taken in haste. That check found it
insufficient, and the architect proposed Amendment 5, which the owner approved the same day
(*"Yes. Approved."*). The owner approved Amendment 6 on 2026-12-30
(*"Yes. Approved. Verify carefully it matches my fundamental philosophy."*). That check found its
second part wrong, and the architect proposed Amendment 7, which the owner approved the same day
(*"Yes. Approved."*). The owner approved Amendment 8 on 2026-12-30 (*"Yes. Approved."*), and
Amendment 9 the same day (*"Yes. Approved."*), asking why the design had been revised so often and
that it be considered carefully. The owner approved Amendment 10 on 2027-01-01 (*"Accepted as
recommended. Verify carefully it matches my fundamental philosophy."*). That check is Amendment 11, which
the owner approved the same day (*"Yes. Approved."*).

**Author.** Architect, 2026-12-26.
**Governing scoping.** `rfcs/handoffs/0.34.0-scope/release-plan-proposal.md`, slices S4, S5, S6 and
S8, with the test for `converged` the owner approved in its §8.1.
**Depends on.** RFC 082, whose traits, configs, reports and workspaces this adds to.
**Supersedes.** The named parts only. The iterate-change criterion of RFC 006, RFC
016 and RFC 027, as what `converged` means. RFC 033: a capped projection no longer decides the
status. RFC 034: its heuristic field is removed. RFC 027 §11.5 where it says the kernels judge
nothing about `Q`.
**Measured in.** `rfcs/handoffs/0.34.0-scope/rfc081-verification.md`.

## 0.1 Amendment 1 — the convexity check, checked against the code (2026-12-28)

1. **Fixed point has no semidefiniteness check.** §7 says the cluster runs both checks on a
   quadratic. The semidefiniteness check is for `f32` and `f64` only, since RFC 078. On a `Q32`
   solve the cluster checks the diagonal and symmetry, `checked_scope` says `SYMMETRY` and not
   `POSITIVE_SEMIDEFINITE`, and that part of convexity stays the caller's promise, as on a device.
2. **A box solve now reads `Q` before its first step.** It never saw `Q` before, so an entry that was
   not finite was found by the loop and reported as `NumericalDomain`. Every kernel now names it,
   `NonFiniteInput` on the quadratic matrix, unless the policy trusts or has cached finite values.
   The expected error of one conformance path changes with it
   (`pfo-cache-hot-loop-numerical-domain-001`, server, every input validated). No computed number
   changes.
3. **A large problem can now be refused, or wait long.** The check takes `n²` values of memory and
   about `n³/6` operations, also where `Q` is sparse. At 4,096 variables, the most the tool takes,
   that is 128 MiB and about 1.1·10¹⁰ operations (computed, not measured). A sparse problem of many
   more variables solves today, and would now be refused as too large for the workspace, or spend
   hours before its first step; it cannot be cancelled there until RFC 083 is implemented. The way
   out is the one §7 leaves: a caller who knows `Q` passes another validation policy, such as trust
   in `SYMMETRY` and `POSITIVE_SEMIDEFINITE`, which keeps the finite scans and the diagonal check.

## 0.2 Amendment 2 — Amendment 1 checked against the code and the owner's philosophy (2026-12-28)

The owner asked for this check after approving Amendment 1. Four things do not hold up.

1. **Trusting one thing silently dropped another.** §7 runs the checks only under
   `ValidateAllInputs`. A caller who trusted only finiteness, or who used
   `RespectBackendValidationState`, got no symmetry or semidefiniteness check, and had said nothing
   about convexity. Now the cluster runs each of the two unless the caller vouched for that one: the
   trusted scope, or the cached evidence, holds `SYMMETRY` or `POSITIVE_SEMIDEFINITE`. Where
   finiteness is trusted and a check meets an entry that is not finite, it judges nothing, records
   neither scope, and the loop reports it as before. The cost: a cached solve whose evidence lacks
   the two scopes now runs the checks every time.
2. **A solve that works today could take the machine down.** Amendment 1 said a large problem would be
   refused or wait. With the default memory settings of Linux, a reservation smaller than memory and
   swap together succeeds, and filling it can swap the machine or get the process killed. A sparse
   problem of 50,000 variables would ask for 20 GB. Now, **above 4,096 variables the cluster starts
   neither check**. A caller who has not vouched for them is refused at once, `InvalidDimension` on
   the variables, *too large for the convexity check*. Who wants a large matrix checked runs the
   library's two checks themselves and then vouches. The semidefiniteness check measured 0.2 s at
   1,024 variables and 1.7 s at 2,048; at 4,096 no reliable figure was taken.
3. **The refusal did not say what was wrong.** `UnsupportedProblemStructure` gives an asymmetric or
   indefinite matrix as an example, and says neither which it is nor where; a negative diagonal is
   already `InvalidInput` on the matrix. All three are now `InvalidInput` on the quadratic matrix:
   *row 0, column 1: not symmetric*, and *not positive semidefinite*. The library's own
   `require_symmetric` and `require_positive_semidefinite` say the same of a matrix. The tool's lines
   and exit statuses do not change.
4. **A box solve names a broken `c` too.** Amendment 1 named a non-finite entry of `Q` in a box solve
   and left `c`, so the same `NaN` was bad input in a constrained solve and a numerical failure in a
   box solve. The check reads `c` as well, where finiteness is not trusted.

For S4b, without a change of design: §4's bound holds only for a convex objective, so where
convexity was not checked (a device, `Q32`, a custom objective, a caller who vouched) its
documentation says it rests on the caller's promise.

## 0.3 Amendment 3 — found while implementing (2026-12-29)

1. **Amendment 1's one changed conformance path does not change.** The box runs of
   `pfo-cache-hot-loop-numerical-domain-001` use a custom objective, which writes no
   `check_convexity`, so the solve never sees its `Q`. `record.txt` and the fixture stay. A quadratic
   behaves as Amendment 1 says.
2. **One rule for a negative diagonal entry.** §7 has every kernel refuse one, while
   `require_positive_semidefinite` and `require_positive_semidefinite_fixed` accept one within their
   tolerance. A matrix the library's check passes was then refused by the solve. Both helpers now
   refuse any diagonal entry below zero, as `NotPositiveSemidefinite`; the tolerance still governs the
   rest of the matrix. **A behaviour change:** the tool refuses a file with a diagonal entry such as
   `-1e-18`, which it solved before, with its existing "not positive semidefinite" words and exit
   status. The fix in the file is to write zero. Naming the entry in the tool's line is left to S8.

## 0.4 Amendment 4 — two rules of §3 that loosened with size (2026-12-29)

§3 was verified up to eight variables and three rows. Measured again before S4b, two of its rules
call a point `converged` that is far from right, and worse than today's rule does.

1. **The allowance grew with the number of variables.** At `n + m + 4` units, a dense `f32` problem
   of 4,000 variables at tolerance `1e-6` is `converged` 757 times the tolerance from its minimum
   (today's rule: 6 times). `Q32<16>`, 100,000 separable variables, is `converged` at its first
   iteration, 8,750 times away. **The allowance for the gradient's terms is now 8 units, whatever
   the size.** The 64 units for the prices stay. A custom objective has no known terms, so that part
   is zero for it: stricter, never looser. The bound of §4 keeps `n + m + 4`, where a larger margin
   is the safe side.
2. **A constraint far from a variable still priced it.** A row counted as at its limit when its slack
   was within `projection_tolerance + tolerance · Σⱼ |aᵢⱼ|`, what all variables moving together
   could close, where the claim is about one. With `1e6·x₀ + x₁ ≤ 1`, `x₀` held at `0` and a step
   10,000 times too small, `converged` came with `x₁ = 0.0001` where the minimum is `1`; with a row
   of 1,000 ones, `x` was 999 times the tolerance away. **Now row `i`'s price counts for variable `j`
   only when its slack is at most `projection_tolerance + tolerance · |aᵢⱼ|`.**

**What it costs.** Some right points are no longer confirmed, and say `not converged`: of 200 linear
programs with rows, 190 to 192 are confirmed where 200 were; of 30 larger strictly convex problems,
27 where 30 were. No family measured gained a wrong `converged`, and the other original families are
unchanged.

## 0.5 Amendment 5 — rounding may not excuse a variable that moves the slope (2026-12-29)

Asked to verify Amendment 4, the architect measured what it had not: coupled dense problems, where
the terms of a slope are large, and fixed point with small curvature or cost. It does not hold.

**The fault.** §3 adds a rounding allowance to what one `tolerance` changes. The allowance is taken
on the size of the terms, which grows with coupled variables, and in fixed point it is a fixed number
of steps, which can exceed all that a small curvature or cost amounts to. So `converged` came with
one variable 776 times `tolerance` from its best value (`f32`, 1,000 coupled variables, `1e-6`;
4,000 variables: 4,753 times); 522 times (`Q32<16>`, curvature `0.001`: `0.12` in a box of width 1);
and, for a `Q32<16>` linear variable with a cost of 2 to 8 steps, at the wrong end of its box.

**The rule.** It replaces the *Rounding* paragraph of §3 and item 1 of Amendment 4.

- **A variable with curvature (`Qⱼⱼ ≠ 0`) is excused nothing.** It passes when
  `|rⱼ| ≤ Qⱼⱼ · tolerance`, compared without rounding the product, or has no room to move more than
  `tolerance` against `rⱼ`.
- **A variable without curvature is excused only a balance with a price.** For a convex quadratic
  its row of `Q` is zero, so its slope is its cost and the prices. Where some price enters it, the
  allowance is 8 units of `|cⱼ|` and 64 of `Σᵢ |aᵢⱼ| λᵢ`. Where none does, the slope is the cost,
  and nothing is excused.
- **A custom objective** moves the variable by `tolerance` against `rⱼ`; the slope must no longer
  point the same way. Where the move leaves the computed slope as it was, the variable is judged as
  one without curvature: excused by the price part alone.

Amendment 4's rule for which prices count, the refinement, the stops and the bound of §4 stay. In §4,
`rⱼ` is the slope of §2, with every price.

**What `converged` then says.** No single variable is more than `tolerance` from its best value, the
others held, *as the solve's arithmetic computes the slope*. A tolerance finer than the arithmetic
resolves ends without converging.

**Measured.** On 26 coupled box problems and 8 whose variables are all equal, no `converged` had a
variable farther than 1.3 times `tolerance` from its best value. On the original families, in all
three number types and both step sizes, the confirmations are those of Amendment 4, and on the larger
problems with rows the worst distance falls from 1.8 to 1.0 times `tolerance`. The custom
objective's form, run over the original families, gives the same verdicts as Amendment 4.

**What it costs.** Right answers not confirmed, only where the arithmetic is coarse:

- small curvature with rows (100 problems per figure, the worst rows): `f32` 95 to 69;
  `Q32<16>` 91 to 35;
- large `f32` problems of coupled variables, where the computed slope is itself wrong by more than
  `tolerance`: a right point is then `not converged`.

On `f64` no family changed.

**Not verified.** No kernel is changed yet. Linear programs with many rows whose large prices cancel
were not tried. A test on the computed slope cannot see an error in that computation: none passed a
wrong point here, and large `f32` problems are where one would.

## 0.6 Amendment 6 — one price for a row, and defaults that pass the test (2026-12-30)

**Approved 2026-12-30.** Found reviewing S4b, which built §3 as amended. Amendment 7 withdraws
its second part, the tool's defaults.

**One price for a row.** It replaces the rule of Amendment 4, item 2: **row `i` has one price, used
for every variable, and it is non-zero only when the row's slack is at most
`projection_tolerance + tolerance · minⱼ |aᵢⱼ|`, over the coefficients that are not zero.**

Counting a price for some variables and not others lets the test pass on prices that disagree. With
`x₀ + 0.3x₁ ≤ 0.65005`, `0.1x₀ + x₁ ≤ 0.55`, `c = (-1, -0.2)`, a box of `[-1, 2]`, a start of
`(0.5, 0.5)`, a tolerance of `1e-4` and a step of `1e-6`, a solve is `converged` at `(0.50, 0.50)`,
where the minimum is `(0.95, -1)`. No single variable can move there, so §3's sentence holds, but no
non-negative prices balance both variables.

Measured: that case is refused; the corpus confirms 1,672 points where it confirmed 1,684, all 12
within their family's distance, all linear programs; the widest bound beside `converged` there falls
from `0.59` to `0.003`; strictly convex problems with rows, up to 60 variables and 20 rows, are
unchanged.

**The tool's defaults (adds to §9).** `tolerance = 1e-8` and `projection_tolerance = 1e-11`, both
`1e-10` before. Point 2 of §3 needs a row met far more closely than `tolerance`. At equal defaults,
40 constrained problems of each size converge 39, 31, 29 and 27 times (4, 10, 30 and 60 variables);
at the new pair 40, 40, 39 and 39. **The cost:** a default answer is good to about `1e-8` in each
variable, with or without constraints.

## 0.7 Amendment 7 — the projection meets the rows it holds (2026-12-30)

**Approved 2026-12-30.** Asked to verify Amendment 6, the architect measured constraints
it had not: small coefficients beside ordinary ones, large values, nearly parallel rows.

**The fault.** The projection stops when `x` and its multipliers move by no more than
`projection_tolerance` and no row is broken by more. A row it is holding may still be short of its
limit by many times that. Point 2 of §3 then does not price the row, and the solve cannot confirm a
right point. Amendment 6's defaults hid this only for coefficients of one size: with a quarter of the
coefficients at `1e-6`, at 60 variables and 20 rows, 13 of 20 problems converged.

**The rule.** It replaces the second part of Amendment 6. **The tool's defaults stay `1e-10` and
`1e-10`.** A projection has converged only when, besides what it meets today, **no row with a
non-zero multiplier is short of its limit, `bᵢ − aᵢᵀx`, by more than `projection_tolerance`, or by
more than rounding explains: 8 units of `|bᵢ| + Σⱼ |aᵢⱼ xⱼ|`.** Under `ConstantIteration` every row
is read, whatever its multiplier, and only the report of a capped projection can change.

**Measured** at the tool's defaults of `1e-10` (the last two columns with one price for a row):

| confirmed, of those tried | previous rule | one price alone | with this |
|---|---|---|---|
| 60 variables, 20 rows | 20 of 20 | 13 | 20 |
| the same, small coefficients (`1e-6`) | 20 of 20 | 13 | 20 |
| 30 variables, 5 pairs of rows 10% from parallel | 10 of 10 | 0 | 10 |
| 200 variables, 100 rows | 3 of 3 | 1 | 3 |
| the corpus | — | 1,672 | 1,708 |

(The corpus confirms 1,684 as S4b is built.) On the ordinary and small-coefficient problems the
confirmed points are within `2e-10` of the minimum, where the previous rule's are within `5e-10`; on
the nearly parallel rows within `5e-10`, against `1e-8`. Solves are as fast as the previous rule's:
at 200 variables 0.3 s, against 20 s with one price alone. Every `converged` of the corpus is within its family's distance, but
for the one nearly flat program of fixed point already named, now at both steps. Equalities written
as two opposite rows are unaffected.

**The cost.** A constrained solve no longer repeats `0.33.0`'s iterates bit for bit, which §12 asked:
where the projection now sweeps on, the point is another. 140 of the 2,622 recorded solves change,
all with rows; they use loose tolerances, and their points move by at most `0.0014`. One fixed-point
case is no longer confirmed and one floating case now is. Box solves do not change.

**What remains; this amendment changes neither.** At large values `1e-10` is finer than the
arithmetic resolves on a row. There S4b's test confirms less than the previous rule: at 30
variables, 8 of 10 against 10 with values near `1e4`, none against 2 near `1e5`. Coarser tolerances
that suit the values confirm all of them. Pairs of rows 1% from parallel, or closer, are mostly not
confirmed by any rule, the previous one included: the projection is too slow for them.

## 0.8 Amendment 8 — a sweep that changes nothing ends the projection (2026-12-30)

**Approved 2026-12-30.** Found reviewing what built Amendments 6 and 7.

**The fault.** Over fixed point a correction smaller than one step is lost. A held row short by a few
steps, with a larger squared norm, is then never met: every remaining sweep repeats the last, and the
projection runs to its cap. In a recorded case all 32 projections did, where all had finished.

**The rule.** Besides §0.7: **a sweep that leaves `x` and every multiplier exactly as it found them
ends the projection as converged, if its other conditions hold.** Under `ConstantIteration` this is
read at the final sweep.

**Measured.** That case has again the status, the iteration count and the lack of capped projections
it had before §0.7; its point differs by a few steps, and breaks a row by 5 steps, within the 8
allowed. No floating-point result changes, and the corpus still confirms 1,708.

**Floating point stalls too** (measured 2026-12-30, on what built this; "no floating-point result
changes" above is of the record and the corpus). A correction small beside a large multiplier is lost,
where a gradient step lands far beyond a row. Of 3,200 one-row solves built for it, a few in a hundred
of the capped ones now end early, with the same `converged` verdicts and, the sweeps changing nothing,
the same points.

**What remains, since `0.33.0`.** A row *broken* by a few steps stalls the same way, and such a
projection runs to its cap. Changing that changes fixed-point iterates, and is not part of this.

**A cost of §0.7 found in building it.** On a row of 1,000 coefficients with all but one variable on
a bound, a solve takes about 46 times the passes over the row, and 31 s against 0.7 s (the
implementer's figures); before, it
stopped `0.1` short of the answer and said so, and now it reaches it. The caps still bound the time.

## 0.9 Amendment 9 — `infeasible` must clear the tolerance (2026-12-30)

**Approved 2026-12-30.** Found testing §5 before its handoff.

**The fault.** §5 proves that no point in the box meets every row **exactly**. `converged` (§3) accepts
a point that breaks a row by up to `projection_tolerance`. So both can be true of one problem, and
which a solve says depends on how long its projection happened to run. With `x ≤ 0.5` and
`−x ≤ −0.5 − 1e-6`, and a `projection_tolerance` of `1e-4`, the model of the kernel converges at
sweep 2 and returns. In `ConstantIteration` it runs every sweep, and by the end has proved that no
point exists. The same problem, the same settings, two verdicts.

**The rule.** It adds one term to §5's test: **the kernel claims `infeasible` only when `φ` exceeds
`projection_tolerance · Σᵢ λᵢ` and, beyond that, what rounding can have put into `φ`.** A point in
the box that breaks no row by more than `projection_tolerance` makes `φ` at most that term. So
`infeasible` now means: **no point within your bounds meets every row within
`projection_tolerance`.** It and `converged` cannot both be true of one problem, beyond the rounding
of the row sums that §3 already states.

**The words.** §9's line becomes `status = 1 (infeasible): no point within your bounds meets the
constraints within [config].projection_tolerance`.

**Measured**, on the families of §5 at a tolerance of `1e-10`, in `f64`:

| family | proved, as approved | proved, with the term |
|---|---|---|
| random | 53 of 53 | 53 of 53 |
| contradiction by `1e-1` / `1e-4` | 100 / 100 of 100 | 100 / 100 of 100 |
| contradiction by `1e-8` | 17 of 60 | 17 of 60 |
| nearly opposite rows, by `1e-2` | 60 of 60 | 60 of 60 |
| feasible: any | 0 | 0 |

**Cost.** None found at the default tolerance. A user who raises `projection_tolerance` no longer
hears `infeasible` for a contradiction smaller than it: they have said that such a point will do.

## 0.10 Amendment 10 — a step per variable, tried on the kernel before its handoff (2027-01-01)

**Approved 2027-01-01.** Found testing §6 before S6's handoff, on a prototype in the cluster kernel
(`../handoffs/0.34.0-scope/rfc081-verification.md`).

**What holds.** Where every variable has curvature and the variables are in different units, §6
does what it says: over `f64`, with units 100 or 10,000 apart and two or eight rows, one step for
all solved 0 to 6 of 20 and a step per variable 20 of 20. In no study was a `converged` wrong.

**Four faults.**

1. A variable with no curvature takes the width of its box over `|cⱼ|`. In a constrained problem
   that step is so much larger than the others that the projection barely moves anything else: with a
   slack in a box of width `1e4`, 0 of 20, in every number type, where one step solves 20.
2. §6 changes the projection and not its stopping test, which still compares the change of a
   multiplier, a price, with a tolerance in the units of variables and rows.
3. A step that the number type cannot hold is not ruled on.
4. As the tool's default it would lose problems that are solved today. A slack given a little
   curvature (`1e-8` to `1e-2`) counts as curved and takes a very large step: 0 of 20 where one step
   solves 20. Two further rules each repaired some of these cases and not the rest.

**The rules.**

1. A variable with `Qⱼⱼ = 0` takes the smallest of: the width of its box over `|cⱼ|`, where
   `cⱼ ≠ 0`; and, for each row `i` it is in that also holds a variable with curvature,
   `Σₖ aᵢₖ² dₖ / aᵢⱼ²`, summed over the variables with curvature. Where there is none, or the
   smallest is not a positive finite number, it takes 1. "The width squared over the largest
   objective scale" is gone.
2. With a step per variable, the projection's test of its multipliers reads
   `|Δλᵢ| · Σⱼ aᵢⱼ² dⱼ`, how far the change moves the row, in place of `|Δλᵢ|`.
3. Every step and every weighted row norm is computed before the first iteration. A curved
   variable's step, or the weighted norm of a row that is not zero, which comes out zero or not
   finite in the number type, refuses the solve: `InvalidInput`, `step: not available for this
   problem` (`Fault::Unavailable`).
4. **The tool keeps one step for all.** Without `step_scale` it solves as before. Only where that
   solve ends not converged does it solve again with a step per variable, and it reports the second
   only where it converged or proved `infeasible`; the step line then reads `step = per variable
   (computed from the problem; one step for all did not converge)`. With `step_scale` given, and for
   a file with no curvature at all, nothing changes. So a problem that gets an answer today gets the
   same answer. This replaces "In the tool it is what runs when `step_scale` is not given" (§6) and
   §9's line for the step.

**Stated limits**, in the documentation of `Step::PerVariable`:

- It is for variables written in different units.
- With constraints, a variable with a little curvature, beside variables with much more, can keep it
  from converging: give it none, or use `Step::Uniform`.
- Over `Q32<16>` it helps where units differ and can do much worse than one step elsewhere: on
  problems that minimise a largest value, 0 of 20 against 19 or 20.
- It is not a method for linear programs.
- None of these weakens `converged`, which is the same test with either step.

**Acceptance**, beside §12: every problem in the tool's tests that is answered today without
`step_scale` gives the same output, and the first example of §1 is solved by the second solve.

## 0.11 Amendment 11 — Amendment 10 checked before its handoff (2027-01-01)

**Approved 2027-01-01.** Found verifying Amendment 10 against the code, before S6's handoff was
issued.

1. **The box solves ask that the number type can divide.** `solve_box`, on both sides, and `BoxJob`
   add `DivisibleScalar` to their bounds. Every number type in the crates has it, and a constrained
   solve already asks it. A caller's generic code over a box solve must add the bound, and a number
   type written outside the crates without division no longer solves box problems. Refusing
   `Step::PerVariable` in box solves instead would give a step that works in some solves and not in
   others.
2. **A step that the type cannot hold has its own fault.** `Fault::NotRepresentable`, naming the
   variable or the row, as in `step, element 3: cannot be represented in this number type`. It
   replaces rule 3's `step: not available for this problem`. `Fault::Unavailable` is left for an
   objective that gives no steps.
3. **Rule 1 leaves out a candidate that is not positive and finite**, such as the width of a variable
   with `lo = hi`.
4. **Rule 2's measure is rounded up**, and the stall test of §0.8 stays on `Δλᵢ` itself.
5. **Two limits more** in the documentation of `Step::PerVariable`. Over fixed point a row is met only
   to about `Σⱼ aᵢⱼ² dⱼ` steps of the type, so `projection_tolerance` should be at least that large:
   over `Q32<16>` a budget row over 8 variables, at 16 steps, was solved 5 times of 20, and at 128
   steps 20 of 20. And over fixed point, where many variables are weakly coupled, the step is smaller
   than §6's rule gives: safe, and slower.
6. **The tool's two solves each have their own limits.** A run can take as long as two solves at
   those limits, and far longer than the first one did where that gave up early.

## 1. Summary

Today `converged` means the last step was small. A small step is not a right answer: with
`quadratic_diag = [1e6, 1e-6]` and `center = [0.5, 50]` the tool prints `converged` at
`[0.5, 1e-10]`.

After this RFC:

- **`converged`** is a test of the returned point, not of the iteration (§3);
- every solve reports **how far above the minimum** the objective can be, at most (§4);
- **`infeasible`** is a new status, given only with a proof (§5);
- **a step per variable** solves the problem above, in one iteration (§6).

## 2. Terms

`f` is the objective and `∇f` its gradient. A **price** `λᵢ ≥ 0` belongs to constraint row `aᵢ`.
The **slope** of variable `j` is `rⱼ = ∂f/∂xⱼ + Σᵢ aᵢⱼ λᵢ`: how the objective changes as `xⱼ`
alone moves, with the constraints' prices counted.

## 3. What `converged` means

A solve reports `converged` when the point it returns passes all three:

1. It is inside its bounds, and no constraint is broken by more than `projection_tolerance`.
2. A price is non-zero only for a constraint **at its limit**: its slack is at most
   `projection_tolerance + tolerance · Σⱼ |aᵢⱼ|`, which is what moving the variables by
   `tolerance` could close.
3. **No variable could be moved by itself to a better value by more than `tolerance`.** For each
   `j` with room to move more than `tolerance` against its slope, the slope after such a move no
   longer points the same way. For a quadratic this is `|rⱼ| ≤ Qⱼⱼ · tolerance`, with no division.

**Rounding.** A slope that rounding can explain counts as zero. The allowance is `n + m + 4` units
of the magnitude of the terms in `∂f/∂xⱼ`, plus 64 units of `Σᵢ |aᵢⱼ| λᵢ`, because a price carries
the projection's error too. A unit is `epsilon` relative to the magnitude for `f32` and `f64`, and
one step for fixed point.

**The prices** start as the projection's multipliers. When the test fails and the point has stopped
moving (the step is within `tolerance`, or this is the last iteration), they are **refined**: 16
passes over the rows at their limits, each moving a price to cancel the slopes of the variables
strictly inside their bounds. Any non-negative prices give a valid test, so this cannot produce a
wrong `converged`. It repairs the inaccuracy of the projection's prices, which is worst at a small
step: with a step 100 times too small, 31 of 100 constrained linear programs were confirmed without
it and 86 with it.

For a quadratic the test is made after each step, on the gradient the next step needs anyway: a
failing test stops at the first failing variable, a passing one costs about one gradient, and a
refinement `O(16·nm)`. A custom objective has no `Qⱼⱼ`, so the slope after the move is evaluated:
one gradient for each variable tried. It is therefore tested only when the step is within
`tolerance` or on the last iteration, trying first the variable that failed last. The test reads the
point, not the history, so a projection that hit its sweep cap does not block a point that passes. In
`ConstantIteration` it is made once, at the end.

A solve **stops without converging** (`NotConverged`, `NoProgress`) when `x` is unchanged bit for
bit, or when the step is within `tolerance` and either a constraint is still broken or the
projection was capped. Otherwise it goes on to the iteration cap.

**What this does not say.** It is not the distance to the best point. Where variables nearly cancel,
each one alone is right and the point is not: `quadratic = [1, 0.999999999999, 0.999999999999, 1]`,
`linear = [-3e-12, 3e-12]` and a box of `±5` converge at about `[0, 0]`, with the minimum at
`[3, -3]`. Every description of `converged` says this. Even on well-conditioned problems the point
is several times `tolerance` from the minimum: up to seven times, on every number type measured.

**Effect.** Some solves that said `converged` now say `not converged`, and that is the purpose.
Iteration counts change. With one step `1/U`, the test confirmed as many right answers as today's
rule on every random family measured, at about 6% more iterations. One cost: with a step 100 times
too small, fewer quadratics converge (3, 5 and 5 of 30 in three families, against 6, 8 and 7),
because their points are within the old rule's reach and not yet within `tolerance`.

## 4. The bound on the objective

```text
gap = Σⱼ max(rⱼ (xⱼ − loⱼ), rⱼ (xⱼ − hiⱼ))  +  Σᵢ λᵢ (bᵢ − aᵢᵀx)
```

For a convex `f`, `f(x) − f* ≤ gap`, where `f*` is the minimum: `f(y) ≥ f(x) + ∇f(x)ᵀ(y − x)`, and
at a feasible `y` the priced terms are not positive. A rounding margin of `n + m + 4` units of the
magnitudes summed is added, and the result is not below zero. Checked in exact arithmetic on 1,306
points: without the margin the figure was below the true difference 39 times, with it never.

Both reports gain `objective_gap_bound() -> Option<S>`, converged or not. It is `None` when the
point breaks a constraint by more than `projection_tolerance`, when the status is `infeasible`, and
when the sum does not fit. Both configs gain `max_objective_gap: Option<S>`, `None` by default;
when set, `converged` also requires the bound to be within it.

It is in the objective's own units, it grows with the width of the box, and it says nothing about
the distance to the best point.

## 5. `infeasible`

`SolveStatus::Infeasible`, with `TerminationReason::InfeasibilityProved`.

**The proof.** For any weights `λ ≥ 0`, with `a = Aᵀλ`:

```text
φ = Σⱼ min(aⱼ loⱼ, aⱼ hiⱼ) − λᵀb
```

A point in the box satisfying every row would make `φ ≤ 0`. So `φ > 0` proves there is none. The
kernel claims it only when `φ` exceeds what rounding can have put into it:
`2 (m + n + 3)` units of the magnitudes summed for floats, with an absolute floor for underflow, and
the narrowing steps times the widest bound for fixed point.

**Where the weights come from.** Inside a projection, at sweeps 64, 128, 256 and so on, and at the
last: the multipliers, and their growth since the previous test. A proof ends the solve at once,
except in `ConstantIteration`, where nothing ends early.
Today an empty constraint set costs all 100,000 sweeps; the proofs measured came at a median of 64
to 128.

This is not RFC 034's rule returning. That was a judgement from how the multipliers grew, and no
such judgement can be certain, which is why its Amendment 2 refused it a status. This is an
inequality that a feasible system cannot satisfy. The heuristic field `infeasibility_evidence` is
removed.

**After `infeasible`,** `x` holds the last completed iterate, which is not a solution. The
constrained workspace gives the proof back, `infeasibility_weights() -> Option<&[S]>`, so a caller
can verify it; after `converged` it gives `constraint_prices()` the same way. Each returns `None`
for any other outcome.

**Limits.** The proof depends on the box: it says no point *within the bounds*. It finds what is
clearly empty and fails as the contradiction nears the tolerance. Over `f64`: all cases at a margin
of `1e-4` or more, 17 of 60 at `1e-8`, none at `1e-12`. It gives up sooner over `f32`, 8 of 60 at
`1e-4`, and over `Q32<16>`, none at `1e-4`, about six steps of that type. What is not proved reports
`not converged`.

## 6. A step per variable

`Step::PerVariable`, beside `Step::Uniform`. For a quadratic:

```text
dⱼ = 1 / (Qⱼⱼ · sⱼ),   sⱼ = Σₖ |Qⱼₖ| / √(Qⱼⱼ Qₖₖ)
```

`sⱼ` is bounded from above by Newton's iteration started at 1, so it needs division and no square
root, and works on a device. It is safe: with these steps `diag(1/dⱼ) − Q` is, after scaling,
diagonally dominant, so each step over an exact projection does not increase a convex objective. It
does not depend on the units a variable is written in. A variable with `Qⱼⱼ = 0` takes the width of
its box over `|cⱼ|`; with `cⱼ = 0` too, the width squared over the largest objective scale. Where
either is not a positive finite number, it takes 1.

**The projection is weighted by the same steps.** The two are one change: with a step per variable
and today's projection, 28 of 29 solves stopped at a wrong point.

Measured, `n = 4`, 30 problems each; solved, and median iterations:

| family | one step `1/U` | `1/(nnz · Qⱼⱼ)` | this rule |
|---|---|---|---|
| well conditioned | 30, 152 | 30, 171 | 30, 87 |
| units differ by 100 to 10,000 | **1** | 30, 208 | 30, 104 |
| the same, with two rows | **0** | 30, 190 | 30, 90 |
| coupling 0.99, units 1,000 apart | **0** | 30, 27 | 30, 27 |
| real differences in curvature | 7, 1111 | | 30, 99 |

It does not cure everything: with coupling, mixed scales and two rows together, 12 of 30 were
solved (one step: none), because the weighted projection itself converges slowly there.

**In the library** it is a choice: `Step` has no default. **In the tool** it is what runs when
`step_scale` is not given. `Step::Uniform` keeps today's arithmetic, so a step a caller gave moves
the point as before. The `2/L` refusal applies to `Uniform` only.

A custom objective may give its own steps; one that does not is refused with
`InvalidInput`, `step: not available for this objective` (a new `Fault::Unavailable`).

## 7. Convexity

Every claim above assumes a convex objective. Today `Q = −1` converges at the maximum.

- Every kernel refuses a negative diagonal entry of `Q`: `InvalidInput`,
  `quadratic matrix, row 0, column 0: must not be negative`.
- The cluster, under `ValidateAllInputs`, also runs the symmetry and semidefiniteness checks on a
  quadratic, records both in `checked_scope`, and refuses with `UnsupportedProblemStructure`. This
  costs `n²` memory and about `n³/6` operations once. **It is a behaviour change:** a matrix that is
  not exactly symmetric is now refused by default, as the tool already does.
- On a device, and for a custom objective, convexity stays the caller's promise, said on the trait.
  The device checks need scratch of `n²`, which a kernel cannot take.

The semidefiniteness check has a tolerance, so a very slightly indefinite matrix still passes.

## 8. What changes in the shapes of RFC 082

- `Objective` gains three **provided** methods, which the blanket implementation for quadratics
  overrides: the slope of one variable at a moved value, the per-variable steps, and the convexity
  check. A custom objective need write none. A wrapper that forwards `Objective` and not these
  loses the last two, and both losses are visible: a refusal, and `checked_scope`.
- `AccumulateScalar` gains what rounding can have put into a sum, per type. This breaks a scalar
  type written outside the crates.
- Workspaces gain buffers: the steps and a second gradient (`2n`), and for constraints the weights
  at the previous test (`m`).
- Reports gain `objective_gap_bound`; configs gain `max_objective_gap`; `Step` gains `PerVariable`.
- The device's size baseline will move. It is re-measured in the slice that moves it, and reported.

## 9. The tool

- A line `objective_gap_bound = <v> (the objective is at most this far above the minimum)`, left out
  when there is none.
- `status = 0 (converged): no single variable is more than the tolerance from its best value, the
  others held; this does not bound the distance to the best point`.
- `status = 1 (infeasible): no point within your bounds satisfies the constraints`, with a line
  `infeasibility_weights = [...]`, one per constraint. **No `x` is printed**: there is no solution to
  print. Exit status `1`, as approved.
- A `[config]` key `max_objective_gap`, greater than zero.
- Without `step_scale`, the step line reads `step = per variable (computed from the problem; set
  [config].step_scale to use one for all)`.

No exit status changes.

## 10. Rejected

- **A limit on the gap as the test.** It is in the objective's units: the same wrong point passes or
  fails with the units.
- **A test of distance to the best point.** It needs a lower bound on curvature, which is not there
  in general.
- **`1/(n·Qⱼⱼ)` or `1/(nnz·Qⱼⱼ)`** as the step. Safe and cheaper to compute, and about twice the
  iterations. **One over the row sum** depends on the units.
- **Reporting the bound and keeping today's test.** A reader of the status alone is still misled.
- **Proof only when the sweeps run out.** It is as sound earlier, and hundreds of times cheaper.
- **The convexity check on a device.** See §7.

## 11. Implementation order

S4: §3, §4, §7 and the report and config fields. S5: §5. S6: §6. S8: §9. Each on both sides
together.

## 12. Acceptance

- The examples of §1 and §3 are tests: the first is refused after S4 and solved after S6; the
  second converges, and its documentation says why that is not the minimum.
- A corpus with exact rational solutions, on device and cluster, over `f64`, `f32` and `Q32`: no
  `converged` farther than the family's stated distance, no `infeasible` on a feasible system, and
  no gap below the exact difference.
- The families of §6 are solved in the numbers stated there, or the difference is explained.
- With `Step::Uniform`, each iterate equals that of `0.33.0` bit for bit, for as long as both run;
  only where a solve stops may differ.
- A false proof is tried deliberately: the same test with the rounding allowance removed fails on
  the recorded family, and with it passes.
- `no-std`, `panic-audit`, `public-api`, `size-budget` and the workspace benchmarks pass.
