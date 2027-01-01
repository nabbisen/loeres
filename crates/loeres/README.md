# loeres

Shared mathematical contracts for the Loeres family: stratified scalars,
storage-agnostic vector/matrix access, solver outcome/status and validation
vocabulary, dimensions, and allocation-free errors. Defines **no**
storage, runtime, or OS assumptions. The `problem` namespace defines a
storage-agnostic quadratic-program contract (RFC 027); LP is expressible as
`Q = 0`, without a convergence guarantee; a `Converged` result need not be
optimal (see `loeres-cluster`/`loeres-device`), and no SOCP
contract exists.

- **Environment:** `#![no_std]`, no `alloc`
- **Depends on:** nothing (defines contracts only)

## Public surface

- `scalar`: six capability tiers for number types, and overflow-reporting
  accumulation.
- `access` / `dimension`: storage-agnostic vector and matrix contracts, borrowed
  views, and dimension descriptors.
- `error`: allocation-free errors.
- `solver`: the outcome and status types.
- `validation`: a record of which input checks have been performed.
- `problem`: the quadratic-program contract.

The contract names *what* a quadratic program is, never how it is stored or
solved. `Q` must be symmetric positive semidefinite: every solve refuses a
negative diagonal entry, however small, the cluster solves check the rest (semidefiniteness
over `f32` and `f64`), and on a device it is the caller's promise
(`Objective::check_convexity`, RFC 081). `curvature_bounds()` and `suggested_step_scale()` (RFC 032) bound
`λ_max(Q)` from above (Gershgorin) and below (the largest diagonal entry), up to
rounding over `f32` and `f64`; a step below `2/U` converges when the projection is
exact, which over linear inequalities it is not. Both bounds are meaningless
without that precondition. A solve takes its step from the config: one number, or
`Step::PerVariable`, which computes a step for each variable, for variables written in different
units (RFC 081 §6). The kernels that consume it (`loeres-device`,
`loeres-cluster`) report `Converged` when the returned point passes a test: the
violation as computed is within `projection_tolerance`, and no single variable is
more than `tolerance` from its best value, the others held; **that is no proof of
a minimum**. A constrained solve answers `Infeasible` only when it holds a proof that no
point within the bounds meets every row within `projection_tolerance` (RFC 081
§5); what it cannot prove reads `NotConverged`, or ends in an error if a value
leaves the scalar's range; the projection is inexact by design and no numeric
convergence rate is claimed (RFC 027 §11.6, RFC 032).

## Features

Off unless marked *on*. A feature marked *reserved; no effect yet* is declared but
gates no code today: enabling it changes nothing.

| Feature | Default | What it does |
|---|---|---|
| (none) | on | the `no_std` baseline contract surface |
| `libm` | off | reserved; no effect yet |
| `fixed-point-hooks` | off | a `Q`-format fixed-point scalar (`Q32`, RFC 041). Its single operations saturate; the kernels accumulate exactly and return `Overflow` when a value does not fit (RFC 077). Adds `require_positive_semidefinite_fixed` |

See the workspace [README](https://github.com/nabbisen/loeres), the [architecture](https://github.com/nabbisen/loeres/blob/main/docs/src/architecture.md)
chapter, and the [RFC index](https://github.com/nabbisen/loeres/blob/main/rfcs/README.md).

Licensed under Apache-2.0.
