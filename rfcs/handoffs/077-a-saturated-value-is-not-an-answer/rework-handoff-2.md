# Second rework handoff — RFC 077 (`0.33.0` slice S2), after review 215

**Architect, 2026-12-24.** One fix, and it is for a defect in the architect's Amendment 1. Read the
amendment again: the residual must be finite.

## The defect

Device kernel over `f64`, `Q = 0`, `c = 0`, box `±1.6e308`, one row `x₀+x₁+x₂+x₃ ≤ 0`,
`x = (-1e308, -1e308, 1.5e308, 1.5e308)`, step `1`. The true row value is `+1e308`. The sum reaches
`-inf` at the second term and stays there. The arm gives the row a zero multiplier, the violation
check reads `-inf` as satisfied, and the solve returns **`Converged` with violation `0`**.

## The change, in both kernels

1. The arm requires a finite residual:
   `Err(SolverError::Overflow) if residual.is_finite() && residual < S::zero() => S::zero(),`
2. The device `max_constraint_violation` refuses a violation that is not finite with
   `NumericalDomain`, as the cluster one does.

## Tests

The case above, in each kernel: it returns an error. Show that the device one is `Converged` without
the change. Keep the three Amendment 1 tests passing.

## Evidence

The float baseline, identical to `float-before.txt`. `panic-audit`, and clippy over `xtask`, before
pushing. Re-pin the size baseline only if `size-budget` fails. Add the results to the same review
request under a new round heading.

No changelog entry: no release has had this defect.
