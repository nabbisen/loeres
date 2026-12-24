# Rework handoff — RFC 077 (`0.33.0` slice S2), after review 213

**Architect, 2026-12-24.** The slice stands. Make these changes, then ask for review again.

**Read first:** RFC 077 Amendment 1.

## 1. A satisfied row takes a zero multiplier

Device and cluster `dykstra_project`, the same change in both:

```rust
let new_lambda = match residual.checked_div(norm_sq) {
    Ok(step) => /* narrow and max(0, ·), as now */,
    // The quotient is below the range, so `λ + step` is negative.
    Err(SolverError::Overflow) if residual < S::zero() => S::zero(),
    Err(error) => return Err(error),
};
```

Tests, in each kernel, over `Q32<16>`:

- `min ½‖x − (½,½)‖²` on `[-1,1]²` with `0.01·x₀ + 0.01·x₁ ≤ 100` is `Converged` at `(½,½)`. It
  fails without the change.
- The same quotient with a **violated** row is still `Overflow`.
- A case that reaches the new arm with `λ > 0`, if you can construct one. If you cannot, say why.

## 2. Guard the narrowing methods

`let () = Self::VALID_FRAC_BITS;` in `narrow` and `narrow_up` of `Q32`. Show that `Q32<0>` and
`Q32<31>` no longer compile; a `compile_fail` example is enough. Update the module sentence that
lists what forces the assertion.

## 3. Changelog

- Item 3: a floating scalar of your own adds `impl FloatScalar`.
- Item 4's remedy: *fewer fraction bits, or rows scaled to coefficients of order one*.
- Say that a row satisfied by a wide margin no longer refuses the solve.

## 4. Size pin

Set `REFERENCE_BASELINE_BYTES` to the figure CI reports after items 1 and 2, with the reason beside
it, as `size_budget.rs`'s module documentation asks.

## 5. Evidence

- The float baseline again: identical to `float-before.txt`.
- The harness again. If any count moves, replace the table and the changelog figures.
- `panic-audit`, and clippy over `xtask`, before pushing.

Add the results to the same review request, under a heading for this round.

## Stop and ask

A float result changes by a bit; a `Q32` `Converged` point breaks a constraint; item 1 needs more
than the arm shown.
