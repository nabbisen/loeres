# loeres-device

Deterministic, bounded-iteration, panic-averse edge solver entrypoints with caller-owned typed workspaces.

- **Environment:** `#![no_std]`, no `alloc`
- **Depends on:** `loeres`, `loeres-backend-static`
- **Status:** Active. RFC 005 supplies configuration/workspace lifecycle
  contracts; RFC 006 implements the bounded device PFO kernel; RFC 027 (in the
  `0.21.1` release) adds a constrained quadratic-program kernel.

## Public surface

- `problem` behind `owned-arrays`: fixed-size `ProjectedFirstOrderProblem` over
  box bounds.
- `solve`: `solve_projected_first_order`, `DeviceSolveReport`, and the
  caller-owned `ProjectedFirstOrderWorkspace`, all behind `owned-arrays`.
- `solve` (constrained, RFC 027): `solve_constrained_projected_first_order`, for
  a `loeres::QuadraticProgram` with `M >= 1` linear inequalities `Ax <= b` over a
  box, with `ConstrainedSolveConfig`, `ConstrainedSolveReport`, and the
  caller-owned `ConstrainedProjectedWorkspace<S, N, M>` (footprint
  `(3N + 2M)·size_of::<S>()` plus a 16-byte header), all behind `owned-arrays`.
  A device problem with **no** inequalities uses `solve_projected_first_order`
  instead; `M >= 1` is a compile-time assertion.
- `config`: validated `DeviceSolveConfig` and `TimingMode`; optional
  constant-iteration behavior is not a cryptographic constant-time claim.
  Under `ConstantIteration` neither the iteration count nor, in the constrained
  kernel, the sweep count of a projection depends on the data, and every sweep
  visits every row and coordinate. Every solve therefore runs
  `max_iterations × projection_max_sweeps` sweeps: size both for the time you
  have. An error still returns at once.
- `workspace`: overwrite-on-entry reusable workspace lifecycle,
  `DeviceWorkspaceDiagnostic`, and compact core `DiagnosticSnapshot` access.
- `diagnostic`: reserved empty namespace for richer future device diagnostics;
  it currently exports no public items.

The shipped scope is one projected-first-order family — over a box, and over a
box with linear inequalities — not broad LP/SOCP parity. Determinism and
panic-averse evidence are target-profile-scoped and are not formal WCET or
panic-freedom proofs.

### After an error

After any error, `x` holds the last completed iterate, or the initial guess.
The box kernel also checks its own bounds, whatever `validate_boundary` does:
an inverted or non-finite bound is an error.

### Reading a constrained solve

`Converged` requires three things together: the constraint violation, **as
computed**, is within `projection_tolerance` (RFC 027 Amendment 5); the outer
step is within `tolerance` at the *final* iteration (RFC 029, which matters under
`ConstantIteration`); and the final outer iteration's projection returned without
hitting `projection_max_sweeps` (RFC 033). **It is no proof of a minimum:** a
projection stops on how little one sweep moved, so it can meet its test far from
the true projection. Over `f32` and `f64` the violation is computed in rounded
arithmetic, which can hide one that is small beside a row's terms; over `Q32` it
is rounded up. `NotConverged` with
`TerminationReason::NoProgress` on a constrained solve indicates an infeasible
polyhedron or a projection that hit its cap. The report also carries
`projection_cap_hits` (every capped projection, early ones included) and
`max_constraint_violation`: read them, because an inner cap hit is not an error
and the returned point may be only feasible-approximate. A projection that was
cut off can still show a violation of `0`.

### Limits of the constrained kernel (RFC 027 §11.6)

- LP is expressible (`Q = 0`), without a convergence guarantee. A converged
  result need not be optimal: it says the last step moved no coordinate by more
  than `tolerance`, which a small step meets far from the optimum. The
  projection's sweep cap can bind, or, for a wide box and a small step scale,
  the outer iteration cap can, with **zero** projection cap hits in that case;
  scale the step to the problem's extent to clear it (RFC 039).
- Infeasibility is not detected as a status. A set with no point that meets
  every row within `projection_tolerance` is reported as `NotConverged` /
  `NoProgress` with a positive violation that does not shrink as the sweep cap is
  raised; one that is empty by less can read `Converged`, and one can end in an
  error when its multipliers leave the scalar's range, as they can over `Q32`.
  `infeasibility_evidence()` on the report is only a heuristic hint, wrong in
  both directions (RFC 034): set on about 3 in 100,000 feasible near-parallel problems
  and 2 in 10,000 thin slivers (wedges whose projection needs far more sweeps than the
  cap), and missing most weakly infeasible systems.
- The projection is inexact by design: it converges linearly at a rate set by
  the angles between constraint normals, and nearly parallel constraints can make
  the inner cap bind routinely. `projection_max_sweeps` has no default and must
  suit `projection_tolerance`.
- The step is bounded, not chosen for you (RFC 032): for symmetric positive
  semidefinite `Q`, `curvature_bounds()` gives `U ≥ λ_max` and `L ≤ λ_max` (up to
  rounding over `f32` and `f64`). A step `≥ 2/L` can diverge and is rejected as
  `InvalidInput`, also where a bound would have held it. A step `< 2/U` converges
  when the projection is exact, which over linear inequalities it is not, so no
  convergence claim is made. The band between is accepted.
  `suggested_step_scale()` returns `1/U`: not tuned to the problem, never applied for you.
  No numeric convergence rate is claimed.
- `Q` symmetric positive semidefinite is a caller precondition and is not
  verified.
- Device and cluster agree within tolerance, not bitwise (RFC 013).

## Features

Off unless marked *on*. A feature marked *reserved; no effect yet* is declared but
gates no code today: enabling it changes nothing.

| Feature | Default | What it does |
|---|---|---|
| `owned-arrays` | off | the concrete projected first-order kernel (`problem`, `solve`) over fixed-size workspaces; forwards `loeres-backend-static/owned-arrays` |
| `constant-iteration` | off | a timing-stabilized mode, `TimingMode::ConstantIteration`, that runs fixed iteration and sweep counts; not constant-time in the cryptographic sense |
| `diagnostic-snapshot` | off | reserved; no effect yet |
| `panic-gate` | off | reserved; no effect yet (panic paths are checked by `cargo xtask panic-audit`) |

See the workspace [README](https://github.com/nabbisen/loeres), the [architecture](https://github.com/nabbisen/loeres/blob/main/docs/src/architecture.md)
chapter, and the [RFC index](https://github.com/nabbisen/loeres/blob/main/rfcs/README.md).

Licensed under Apache-2.0.
