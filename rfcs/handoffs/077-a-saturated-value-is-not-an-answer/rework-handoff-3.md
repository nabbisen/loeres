# Third rework handoff — RFC 077 (`0.33.0` slice S2), after review 216

**Architect, 2026-12-24.** Your round 3 is correct. Your T4 is a real defect: fix it. This is RFC 077
§4.2's table as written, *box target and increment: `Overflow`*, not a new design.

## The change, in both constrained kernels

In the box correction, an increment that is not finite is `SolverError::Overflow`, before anything
is stored for that coordinate. An infinite target gives an infinite increment, so one check serves
both. Do not try to compute the increment another way.

## Tests, in each kernel

1. Minimize `½‖x − x₀‖²`: `Q = I`, `c = -x₀`, step `1`, box `(-1.5,-1.5)..(0.8,1.5)`, rows `(0,-1)` and
   `(1,-1)`, `b = (-1.4,-1.3)`, `x₀ = (0.8,0.5)`; bounds, `b` and `x₀` times `1e308`, tolerances `1e302`,
   8 outer iterations, 200 sweeps. Today it is `Converged` at `(0.2, 1.5)·1e308`; it must be
   `Err(Overflow)` with `x` as given. The same problem times `1e8` still converges to `(0.1, 1.4)·1e8`.
2. A target that is finite and a difference that is not: a coordinate no row touches, `x₀ = 1.5e308`,
   `hi = -1.0e308`. `Err(Overflow)`. Read, not run.

## Changelog

Two bullets under *Behaviour that also changes over `f32` and `f64`*:

- A constrained solve no longer reports a constraint violation computed from a sum that is not
  finite; it is `NumericalDomain`. At values near the type's limit, `0.32.1` could report a violation
  of `0.0` for a row violated by `1e308`.
- A constrained solve whose box correction does not fit the type is `Overflow`. `0.32.1` kept an
  infinite value and could report `Converged` at a point that was not the projection. Only values
  near the type's limit are affected.

## Evidence

The float baseline, identical to `float-before.txt`. `panic-audit`, and clippy over `xtask`, before
pushing. Re-pin the size baseline only if `size-budget` fails. Add the results to the same review
request under a new round heading.
