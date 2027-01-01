# Implementation handoff — `0.34.0` slice S6: a step per variable

**Architect, 2027-01-01.** RFC 081 §6, §8, §9, Amendment 10 (§0.10) and Amendment 11 (§0.11).
**Status. In force.** The owner approved RFC 081 Amendment 11 on 2027-01-01.

`Step::PerVariable` joins `Step::Uniform`, in box and constrained solves, on device and cluster. The
tool keeps one step and uses the new one only where that does not converge. **With `Step::Uniform`
every iterate stays as it is, bit for bit.**

## 1. The surface in `loeres`

- `Step::PerVariable`, carrying nothing.
- A provided method on `Objective`, bounded `Self::Scalar: FiniteScalar + MetricScalar +
  DivisibleScalar`:

  ```rust
  fn per_variable_steps_into(&self, steps: &mut [Self::Scalar]) -> Result<(), SolverError>
  ```

  It writes, for each variable with curvature, a step greater than zero and finite; for one without,
  zero, and the solve chooses (§3). The method provided refuses with `InvalidInput`,
  `step: not available for this objective`. The blanket implementation for quadratics writes §2's
  rule. The rustdoc says all of this, for someone writing their own.
- `Fault::Unavailable`, "not available for this objective".
- `Fault::NotRepresentable`, "cannot be represented in this number type", with the variable or the
  row: `step, element 3: …`, `step, row 2: …`.
- The box solves (`solve_box` on both sides, and `BoxJob`) gain `DivisibleScalar` in their bounds.
  `solve_box_cached` is `f64` and needs nothing.

## 2. The step of a variable with curvature (`Qⱼⱼ > 0`)

`dⱼ = 1 / (Qⱼⱼ·sⱼ)`, `sⱼ = 1 + Σ |Qⱼₖ| / √(Qⱼⱼ Qₖₖ)` over the other `k` with `Qⱼₖ ≠ 0` and
`Qₖₖ > 0`. `sⱼ` must not be less than the true value, beyond rounding, in any type.

```rust
/// An upper bound of `q / sqrt(a b)`, never more than one.
fn ratio<S>(q: S, a: S, b: S) -> S {
    let one = S::one();
    let (big, small) = if a >= b { (a, b) } else { (b, a) };
    // q / d, raised by one unit of rounding.
    let up = |d: S| -> Option<S> {
        let t = q.checked_div(d).ok()?;
        fits(S::narrow_up(S::wide_add(t.widen(), S::rounding_allowance(t, 1))))
    };
    let (Some(u), Some(w)) = (up(big), up(small)) else { return one };
    // v = q² / (a b), up.
    let Some(v) = fits(S::narrow_up(S::wide_add_product(S::zero().widen(), u, w))) else {
        return one;
    };
    if !(v < one) {
        return one;
    }
    // Newton for √v from 1: from above, so each iterate bounds it.
    let two = one.add(one);
    let mut x = one;
    for _ in 0..NEWTON_MOST {
        let next = v.checked_div(x).ok()
            .and_then(|r| fits(S::narrow_up(S::wide_add(x.widen(), r))))
            .and_then(|s| s.checked_div(two).ok());
        match next {
            Some(n) if n > S::zero() && n < x => x = n,
            _ => break,
        }
    }
    x
}
```

`NEWTON_MOST` is `64`. The divisions in this order keep `a·b` out of the computation, where it would
overflow or vanish. Sum with `wide_add`, narrow with `narrow_up`, then
`d = one.checked_div(s)?.checked_div(Qⱼⱼ)?`. A `d` that fails, or is zero or not finite, is
`InvalidInput`, `NotRepresentable` at element `j`. It is not `Overflow`.

## 3. The kernels

**When.** After every refusal a solve makes today, `validate` included, and before the first
iteration. So no existing refusal changes its place. Then, once:

1. Call `per_variable_steps_into`. Check each entry: not finite is `NonFiniteInput` at the element,
   negative is `InvalidInput`, `Negative` at the element.
2. **Variables written zero** (Amendment 10, rule 1). For each row, first:
   `wᵢ = Σ narrow(aᵢₖ·dₖ)·aᵢₖ` over the variables the method gave a step. Then `dⱼ` is the smallest
   of: `(hiⱼ − loⱼ) / |cⱼ|`, where `slope_facts(Rate)` answers `Quadratic` with `cⱼ ≠ 0`; and
   `wᵢ / |aᵢⱼ| / |aᵢⱼ|` for each row with `aᵢⱼ ≠ 0` and `wᵢ > 0`. **A candidate that is not positive
   and finite, or a division that fails, is left out.** With none, `dⱼ = 1`. A box solve has no rows.
   Compute every `wᵢ` before any `dⱼ` of this kind, so that none counts another. `row_norms_sq`
   can hold them until step 3.
3. **Row norms** `nᵢ = Σⱼ narrow(aᵢⱼ·dⱼ)·aᵢⱼ`, over the existing `row_norms_sq`. Zero, not finite or
   not fitting is `InvalidInput`, `NotRepresentable` at row `i`.

**Where the step is used:**

| place | with `PerVariable` |
|---|---|
| the gradient step, `m = 0` and `m ≥ 1`, box solves | `xⱼ − dⱼ·gⱼ` |
| the projection onto a row | `Δλ` from the residual over `nᵢ`; `xⱼ −= Δλ · narrow(aᵢⱼ·dⱼ)` |
| the projection's test of its multipliers (rule 2) | `narrow_up(\|Δλᵢ\| · nᵢ)` in place of `\|Δλᵢ\|` |
| the stall test (§0.8) | **unchanged**: whether any multiplier changed at all, on `\|Δλᵢ\|` itself |
| `price_rows` | divide by one: the multipliers are the prices |
| the `2/L` refusal | `Uniform` only |

The box correction, the proof of `infeasible`, the held rows, the test of `converged`, `NoProgress`
and the gap do not change.

On a device, what is computed in a sweep stays under `unless_proved` where it is today. The steps are
computed once, before the loop, in both timing modes.

**Memory.** `n` more values in each workspace, on both sides. Re-measure the device footprints and
`.text + .rodata`, and report them.

## 4. The tool

Without `[config].step_scale`, and where `quadratic` is not all zero:

1. Solve as today.
2. **Only where that ends `SolveStatus::NotConverged`**, either termination, solve again with
   `Step::PerVariable`, from the file's starting point, with the same limits and tolerances.
3. Report the second only where it `converged` or proved `infeasible`. Its step line reads
   `step = per variable (computed from the problem; one step for all did not converge)`, and every
   other line is the second solve's.
4. Otherwise report the first, as today. **An error from the first stands; an error from the second
   is not shown.**

Exit statuses follow the report. With `step_scale`, and for a file with no curvature, nothing
changes.

`--help` or `cli.md` must say: a second solve can follow; each has its own `max_iterations` and
`max_projection_sweeps`, so a run can take as long as two solves at those limits; and it can take far
longer than the first one did, where the first gave up early.

## 5. Tests

- **RFC 081 §1's example** (`Q = diag(1e6, 1e-6)`): `not converged` with `Uniform`, solved with
  `PerVariable`, box and constrained, both sides; and by the tool's second solve.
- **The steps.** Against exact arithmetic, with variables `1e-3` to `1e3` apart: over `Q32` never
  above the true value; over `f32` and `f64` within rounding of it. Include weak coupling
  (`Qⱼₖ` of `1e-6` of the diagonal, `n = 1000`): over `f32` and `f64` the step is still within
  rounding of the true one. Twelve iterations in place of §2's stopping rule give 0.80 of it. Over
  `Q32<16>` a weak coupling counts for about `1/256`, so the step can be several times smaller; that
  is expected.
- **The corpus** of §12, with `PerVariable`, on both sides over `f64`, `f32` and `Q32`: no
  `converged` farther than the family's distance, no `infeasible` on a feasible system, no gap below
  the exact difference.
- **RFC 081 §6's table**, one step and a step per variable. Explain a difference.
- **Variables without curvature:** a slack in a box of width `1e4` is solved; a linear variable in a
  box solve reaches its bound; variables with `lo == hi`, curved and linear.
- **Each rule is needed:** remove rule 2, and report what the corpus loses.
- **Refusals:** a custom objective without the method; a negative and a `NaN` step from one with it; a
  step and a row norm that `Q32` cannot hold. `x` is untouched by each.
- **`Uniform` is unchanged:** bit for bit, as in S4. Say how you showed it.
- **The tool:** every problem in its tests that is answered today without `step_scale` gives the same
  output. Say how you showed it.

## 6. Documents

On `Step::PerVariable`, the limits of §0.10, and of §0.11: over fixed point a row is met only to about
`Σⱼ aᵢⱼ² dⱼ` steps of the type, so give a `projection_tolerance` at least that large. The CHANGELOG
(breaking: the box solves' bound; the workspaces' sizes), the two guides where they speak of the
step, the crate READMEs and `cli.md`.

One correction from S5 goes with this slice, in its own commit: the rustdoc of the device
`solve_constrained` says that `ConstantIteration` can end in an error where the early exit converged.

## Report

A review request in `.git-exclude/review-requests/0.34.0-S6/`. If anything here cannot be met as
written, ask first, in the same folder.
