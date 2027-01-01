# loeres-device

Deterministic, bounded-iteration, panic-averse edge solver entrypoints with caller-owned typed workspaces.

- **Environment:** `#![no_std]`, no `alloc`
- **Depends on:** `loeres`, `loeres-backend-static`

## Public surface

- The crate root exports everything it takes to write a problem, call a solve,
  and read what it returns or refuses. With `owned-arrays` that includes the
  solves, their workspaces, `FixedVector`, `FixedMatrix` and
  `WorkspaceFootprint`.
- `solve`: `solve_box`, for a `loeres::BoxBounds` problem with no inequalities,
  and the caller-owned `BoxWorkspace`, both behind `owned-arrays`.
- `solve` (constrained, RFC 027): `solve_constrained`, for
  a `loeres::QuadraticProgram` with `M >= 1` linear inequalities `Ax <= b` over a
  box, with `loeres::ConstrainedConfig`, `loeres::ConstrainedReport`, and the
  caller-owned `ConstrainedWorkspace<S, N, M>` (footprint
  `(5N + 3M)·size_of::<S>()` and one word), all behind `owned-arrays`.
  A device problem with **no** inequalities uses `solve_box`
  instead; `M >= 1` is a compile-time assertion.
- `config`: `TimingMode`; the step, caps and tolerances are in
  `loeres::BoxConfig` and `loeres::ConstrainedConfig`. Optional
  constant-iteration behavior is not a cryptographic constant-time claim.
  Under `ConstantIteration` neither the iteration count nor, in the constrained
  kernel, the sweep count of a projection depends on the data, and every sweep
  visits every row and coordinate. Every solve therefore runs
  `max_iterations × projection_max_sweeps` sweeps: size both for the time you
  have. An error still returns at once, except that nothing met after a proof
  of infeasibility is one.
- `workspace`: `DeviceWorkspace` (overwritten on entry and reused). Both
  workspaces are built by `filled(value)`, a `const fn`, so one can live in a
  `static`, and both report their size through `WorkspaceFootprint`.

The shipped scope is one projected-first-order family — over a box, and over a
box with linear inequalities — not broad LP/SOCP parity. Determinism and
panic-averse evidence are target-profile-scoped and are not formal WCET or
panic-freedom proofs.

### After an error

After any error, `x` holds the last completed iterate, or the initial guess.
The box kernel checks the bounds itself, before it calls the problem's
`validate`: an inverted or non-finite bound is an error.

### Reading a constrained solve

`Converged` is a test of the returned point (RFC 081): no constraint is broken,
**as computed**, by more than `projection_tolerance`, and no single variable is
more than `tolerance` from its best value, the others held. A constraint counts
as at its limit when it is within `projection_tolerance + tolerance ×` its
smallest non-zero coefficient of it, and is priced into that judgement. A
projection that was cut off does not refuse a point that passes. **It is no proof
of a minimum:** each variable is judged alone, so variables that nearly cancel
can pass beside a point far from it. `projection_tolerance` also bounds how far
short of its limit a constraint the projection holds may stop; it is absolute, in
the units of the row. A correction too small to change a value is lost: over
fixed point one smaller than a step, over floating point one small beside a large
multiplier. A row the projection holds can then be left further short of its
limit than `projection_tolerance`. Over `f32` and `f64` the violation is
computed in rounded arithmetic, which can hide one that is small beside a row's
terms; over `Q32` it is rounded up. `NotConverged` with
`TerminationReason::NoProgress` on a constrained solve means that no further step
could help: the point stays and does not pass, a constraint stays broken, or the
projection is cut off. The report also carries
`projection_cap_hits` (every capped projection, early ones included) and
`max_constraint_violation`: read them, because an inner cap hit is not an error
and the returned point may be only feasible-approximate. A projection that was
cut off can still show a violation of `0`.

### Limits of the constrained kernel (RFC 027 §11.6)

- LP is expressible (`Q = 0`), without a convergence guarantee. A converged
  result need not be optimal: each variable is judged alone, and along a nearly
  flat edge a passing point can be far from the solution. The projection's sweep
  cap can bind, or, for a wide box and a small step scale,
  the outer iteration cap can, with **zero** projection cap hits in that case;
  scale the step to the problem's extent to clear it (RFC 039).
- `Infeasible` is answered only with a proof: weights showing that no point
  within the bounds meets every row within `projection_tolerance` (RFC 081 §5),
  given back by `ConstrainedWorkspace::infeasibility_weights()`. An empty set
  that is not proved empty reads `NotConverged` / `NoProgress`, so that status
  does not say a point exists; one empty by less than the tolerance can read
  `Converged`; and one can end in an error when a value leaves the scalar's
  range first. Bounds far wider than the values hide small contradictions.
- The projection is inexact by design: it converges linearly at a rate set by
  the angles between constraint normals, and nearly parallel constraints can make
  the inner cap bind routinely: a problem with rows within about 1% of parallel
  mostly ends without converging. `projection_max_sweeps`, 100,000 unless changed,
  must suit `projection_tolerance`.
- The step is bounded, not chosen for you (RFC 032): for symmetric positive
  semidefinite `Q`, `curvature_bounds()` gives `U ≥ λ_max` and `L ≤ λ_max` (up to
  rounding over `f32` and `f64`). A step `≥ 2/L` can diverge and is rejected as
  `InvalidInput`, also where a bound would have held it. A step `< 2/U` converges
  when the projection is exact, which over linear inequalities it is not, so no
  convergence claim is made. The band between is accepted.
  `suggested_step_scale()` returns `1/U`: not tuned to the problem, never applied for you.
  No numeric convergence rate is claimed.
- `Step::PerVariable` computes a step for each variable instead, for variables written in different
  units (RFC 081). It is not better in general: its rustdoc in `loeres` states the limits, and over
  fixed point asks for a `projection_tolerance` that fits the step.
- **`Q` symmetric positive semidefinite is your promise on a device.** A
  negative diagonal entry, however small, is refused and nothing more is checked: a `Q` that is
  not can be solved to a result that is no minimum. The cluster solves check it.
- Device and cluster agree within tolerance, not bitwise (RFC 013).

## Features

Off unless marked *on*. A feature marked *reserved; no effect yet* is declared but
gates no code today: enabling it changes nothing.

| Feature | Default | What it does |
|---|---|---|
| `owned-arrays` | off | the concrete projected first-order kernels (`solve`) over fixed-size workspaces; forwards `loeres-backend-static/owned-arrays` |
| `constant-iteration` | off | a timing-stabilized mode, `TimingMode::ConstantIteration`, that runs fixed iteration and sweep counts; not constant-time in the cryptographic sense |
| `panic-gate` | off | reserved; no effect yet (panic paths are checked by `cargo xtask panic-audit`) |

See the workspace [README](https://github.com/nabbisen/loeres), the [architecture](https://github.com/nabbisen/loeres/blob/main/docs/src/architecture.md)
chapter, and the [RFC index](https://github.com/nabbisen/loeres/blob/main/rfcs/README.md).

Licensed under Apache-2.0.
