# Implementation handoff — `0.34.0` slice S4b: what `converged` means, and the bound

**Architect, 2026-12-29.** RFC 081 §3, §4, §8 and Amendments 4 and 5.
**In force.** The owner approved Amendment 5 on 2026-12-29.

**This is the slice that changes answers.** Some solves that said `converged` now say
`not converged`, and iteration counts change. The arithmetic of a step does not: with
`Step::Uniform`, every iterate equals today's, bit for bit, for as long as both run.

The measurements and a working model of the test are in
`.git-exclude/prototypes/rfc081/amendment4/` and `amendment5/`.

## 1. Carried from S4a, first

One commit each.

1. The changelog says a non-finite `c` or `Q` is `NonFiniteInput` in a box solve. Where finite values
   are trusted or cached it is still `NumericalDomain`. Say so, wherever it is claimed.
2. `check_convexity`: say that answering `Ok` for a check that could not be made means it is not
   run; a method that needs more scratch answers `WorkspaceTooSmall`.
3. Cluster documentation: each batch job checks its own `Q`, also when jobs share one. To check
   once, run the two checks yourself and vouch for the batch.
4. The device size reference builds `Q` from constants, so the compiler removes the diagonal test.
   Make its diagonal depend on `seed`, and report the size at `4b48e51` both ways.

## 2. The test

`x` is the point, `g = ∇f(x)`, `λᵢ ≥ 0` a price for row `aᵢ`. A solve is `converged` when the point
it returns passes all of:

1. It is inside its bounds, and no row is broken by more than `projection_tolerance`.
2. Every variable `j` passes, with `rⱼ = gⱼ + Σ aᵢⱼ λᵢ`, **the sum over the rows whose slack
   `bᵢ − aᵢᵀx` is at most `projection_tolerance + tolerance · |aᵢⱼ|`** (Amendment 4: per variable,
   not per row). A variable passes when it has no more than `tolerance` of room, inside its bounds,
   against `rⱼ`, or else by what it is (Amendment 5):

| the variable | passes when |
|---|---|
| quadratic, `Qⱼⱼ ≠ 0` | `\|rⱼ\| ≤ Qⱼⱼ · tolerance`. **Nothing is excused.** |
| quadratic, `Qⱼⱼ = 0`, no price term in `rⱼ` | `rⱼ` is zero |
| quadratic, `Qⱼⱼ = 0`, priced | `\|rⱼ\| ≤` 8 units of `\|cⱼ\|` plus 64 units of `Σ \|aᵢⱼ\| λᵢ` |
| custom, the slope changes when `xⱼ` moves `tolerance` against `rⱼ` | the slope after the move no longer points the same way. Nothing is excused. |
| custom, the slope is unchanged by the move | `\|rⱼ\| ≤` 64 units of `Σ \|aᵢⱼ\| λᵢ` (zero when there is none) |

Compare `|rⱼ|` with `Qⱼⱼ · tolerance` **without rounding the product**: in `Q32` a rounded product is
a different rule. `narrow_up` of the wide `|rⱼ| − Qⱼⱼ · tolerance`, tested for `≤ 0`, does it. A unit
is `epsilon` relative to the magnitude for `f32` and `f64`, and one step for `Q32`. The price part is
over the rows that count for `j`.

**Prices** start as the projection's multipliers, in the objective's units. Derive the scale from the
kernel's own update and test it: at a solved linear program with rows, `rⱼ` is zero for every
variable inside its bounds. A price that does not fit is zero.

**Refinement.** When the test fails and the step is within `tolerance`, or this is the last
iteration, make 16 passes over the rows that count for some variable strictly inside its bounds
(farther than `tolerance` from both). For each row in order, over those variables for which it
counts: `λᵢ ← max(0, λᵢ − Σ aᵢⱼ rⱼ / Σ aᵢⱼ²)`, updating `rⱼ`. Then test again.

**When.** For a quadratic, after each step, on the gradient the next step needs anyway, stopping at
the first variable that fails. For a custom objective, the slope after the move is one gradient per
variable tried: test only when the step is within `tolerance` or on the last iteration, and try
first the variable that failed last. Under `ConstantIteration`, once, at the end.

**Stops.** `NotConverged`, `NoProgress`, when `x` is unchanged bit for bit, or when the step is
within `tolerance` and either a row is still broken or the projection was capped. Otherwise go on to
the cap.

## 3. The bound

```text
gap = Σⱼ max(rⱼ (xⱼ − loⱼ), rⱼ (xⱼ − hiⱼ))  +  Σᵢ λᵢ (bᵢ − aᵢᵀx)
```

**Here `rⱼ` is the slope of RFC 081 §2: `gⱼ + Σ aᵢⱼ λᵢ` over every row, for every variable.** It is
not the narrower sum the test of §2 above uses. Both sums use the same prices, those of the last
test; a row that counts for no variable has price zero. With a filtered slope the figure can fall
below the true difference: `f = −x₀`, the row `1000·x₀ + x₁ ≤ 1000`, `x = (0.999, 0.5)`,
`λ = 0.001`, tolerance `0.001` gives `0.0005` where the difference is `0.001`.

Add a margin of `n + m + 4` units of **the terms that make the sum, not of its result**:

```text
Σᵢ λᵢ (|bᵢ| + Σⱼ |aᵢⱼ xⱼ|)  +  Σⱼ (|cⱼ| + Σₖ |Qⱼₖ xₖ| + Σᵢ |aᵢⱼ| λᵢ) · (hiⱼ − loⱼ)
```

and clamp at zero from below. For `Q32` a unit is a step, so the margin is `n + m + 4` steps times
`Σⱼ (hiⱼ − loⱼ) + Σᵢ λᵢ`, rounded up throughout. This was measured over `f64` only; the corpus of
§6 is what holds it over `f32` and `Q32`. For a custom objective the magnitude is `|gⱼ|` and the
price terms, so the bound is as accurate as its gradient: say so.

`None` when a row is broken by more than `projection_tolerance`, or a value does not fit or is not
finite.

## 4. Shapes

- `objective_gap_bound() -> Option<S>` on both reports, converged or not. `BoxReport` loses `Eq`;
  note it in the changelog.
- `max_objective_gap: Option<S>` on both configs, `None` by default; finite and not below zero, as
  the tolerances are. When set, `converged` also needs a bound, within it.
- What the test needs of an objective for one variable is **one provided method**, so that a wrapper
  cannot forward half of it. A custom objective writes nothing. A wrapper that forwards only the
  gradient falls back to the custom rows of §2. That loses `Qⱼⱼ`: where the curvature is too small
  to show in the computed slope, a priced variable is excused where the quadratic rule would not
  excuse it. Say so on the trait. The method's shape is yours; say what you chose.
- What rounding can have put into a sum, per type, on `AccumulateScalar` (RFC 081 §8).
- Workspaces gain what the test needs. **The test never writes the caller's `x`:** move a variable
  in a copy.

## 5. Rules for both sides

- A value in the test or the bound that does not fit or is not finite fails the test or gives no
  bound. **It is never an error.** An error from `gradient_into` is returned as anywhere, with `x`
  the last completed iterate.
- The cluster polls cancellation inside the test: between variables and between passes.
- **Under `ConstantIteration` the test and the bound do all their work every time:** every variable,
  every refinement pass, no early return. The mode promises that every solve takes as long as the
  longest one could, and a test that stops early would break that.

## 6. Acceptance

- RFC 081 §1's first example is refused; its nearly-cancelling one converges, and the documentation
  says why that is not the minimum.
- A corpus with exact solutions, device and cluster, `f64`, `f32`, `Q32`, box and rows, both
  kinds of objective: no `converged` farther than the family's distance (`1e-6`; `2e-3` at
  tolerance `1e-4`; `5e-3` at 16 steps), and no bound below the exact difference.
- Amendment 5's cases, each failing under Amendment 4's rule: `Q32<16>`, `f = -k·x` on `[0, 1]` for
  `k` of 2 to 8 steps is not `converged` at `x = 0`; `Q32<16>`, curvature `0.001`, minimum `0.5` in
  `[0, 1]`, tolerance 16 steps, step `10`, is not `converged` farther than `0.01` from it; `f32`,
  1,000 coupled variables (`Q = ½I + ½·11ᵀ`, the minimum in `[0.5, 1]`, box `±10`, step `1/U`) at
  `1e-6` has no `converged` with a variable farther than a few tolerances from its best value
  (`amendment5/coupled.rs` builds it).
- Amendment 4's cases, each failing with the old rule and passing with the new: the row
  `1e6·x₀ + x₁ ≤ 1` at a step 10,000 times too small is not `converged`; nor is a row of 1,000
  ones at a step 100 times too small (`amendment4/drive.py` builds it); a
  dense `f32` problem of 4,000 variables and a `Q32` separable one of 100,000 converge only within a
  few tolerances. Keep the large ones cheap enough for CI, or say why not.
- Larger strictly convex problems with rows (300 variables) still converge; report how many of the
  set do not.
- **`record.txt`.** Before writing it again, run every recorded case with the recorded iteration
  count as its cap, and compare `x` bit for bit wherever the new solve runs that far. Then list
  every changed line by kind (more iterations, fewer, `converged` to not, not to `converged`), with
  counts. Check every new `converged` against its distance. Stop and report anything else.
- `no-std`, `panic-audit`, `public-api`, MSRV, the benchmarks and `size-budget` pass. Report the
  device size before and after and the workspace footprints, and reset the pin.

## 7. The tool

Its lines must be true in this slice. Today `not accepted` prints `but` with nothing after it when
no row is broken and no projection was cut off, and `not converged` says the point was still moving
when it may have stopped.

| status | words |
|---|---|
| `converged` | `no single variable is more than the tolerance from its best value, the others held; this does not bound the distance to the best point` |
| `not converged` | `[config].max_iterations` = N was reached before the point passed that test, then the failed checks |
| `not accepted` | the point stopped moving, then the failed checks; when there is none, that a single variable can still be improved by more than `[config].tolerance`; that the tolerance may be finer than the arithmetic resolves; and, where the file set `step_scale`, that it may be too small |

Exit statuses do not change. The bound's line, the `max_objective_gap` key and the rest of RFC 081
§9 are S8.

## 8. What the documentation says

Every description of `converged`: what is tested; that it is not the distance to the best point;
that it judges the slope as the arithmetic computes it, and a tolerance finer than that resolves ends
without converging; that rounding excuses only a linear variable's balance with a price;
that a constraint within `projection_tolerance` of its limit counts as at it; what a custom
objective costs (a passing test is up to `n` gradients; write the method to avoid it), and that where
moving by `tolerance` does not change its computed slope, its curvature cannot be seen. Every description of the bound: that it rests on convexity, so where that was
not checked it rests on the caller's promise, and that it grows with the box's width.

## Order and running it

§1; the shapes; the test, one kernel at a time with its corpus; the bound; the tool; the documents.
Each commit green. The local rule holds, as in S4a.

## Not in this slice

`infeasible` (S5); a step per variable (S6); the tool's report (S8).

## Review request

`.git-exclude/review-requests/0.34.0-S4b/REVIEW_REQUEST.md`. If something here cannot be done as
written, stop and report it.
