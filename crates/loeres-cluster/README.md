# loeres-cluster

Server-side solving: dynamic models, batch with per-item failure isolation,
orchestration, observability, safe gateway categories, and a pure Rust mock
gateway. The default-off `ffi-gateway` feature is an inert activation gate
reserved for a future separately reviewed native/legacy adapter. **Server-only.**

- **Environment:** `std`
- **Depends on:** `loeres`, `loeres-backend-std`
- **Status:** RFC 008 (v0.13.0) populates the orchestration foundation in `batch`,
  `runtime`, and `solve`; RFC 016 (v0.14.0) adds the first std-side numerical kernel in
  `model` and `solve`; RFC 009 (v0.15.0) adds metadata observability and the safe
  gateway boundary in `observe` and `gateway`; RFC 015 (v0.19.0) adds the
  process-local validation evidence cache; RFC 027 (`0.21.1` release)
  adds the constrained quadratic-program kernel in `solve`.

## What's implemented

RFC 008 (v0.13.0) delivered the orchestration foundation; RFC 016 (v0.14.0) added the
first production std-side numerical kernel plugged into the `ClusterJob` seam, so the
cluster now does real solving (not only orchestration of deterministic test jobs). RFC 009
(v0.15.0) adds redacted observability and a safe gateway boundary without changing that seam.

- `batch` — the per-item outcome contract: `BatchItemOutcome` (`Solved` / `Failed` /
  `Cancelled` / `Panicked`, preserving the RFC 014 status/error split — a non-converged
  but terminal solve is `Solved`, never `Failed`), `ClusterSolution`, `BatchSolveReport`,
  and an explicit-count `BatchSummary`.
- `runtime` — `ClusterSolveConfig`, `BatchExecutionPolicy`, a reserved-but-inert
  `DispatchPolicy`, `ClusterValidationPolicy` (consuming the RFC 012 validation
  vocabulary; `resolve` performs no scans — it resolves policy against recorded
  evidence), the cluster-owned `ClusterCancellationToken`, and a small `ClusterError`.
- `solve` — the `ClusterJob` hybrid-dispatch seam, `ClusterExecutionContext`,
  `solve_batch`, and (behind `async-tokio`) `solve_batch_async`.
- `observe` — metadata-only `SolveTelemetryEvent` categories, bounded static labels,
  the total `SolverError` / `BatchItemOutcome` classifiers, `SolveObserver` /
  `NoopObserver`, `observe_batch_report`, and `solve_batch_observed`.
- `gateway` — safe gateway boundary categories (`GatewayBackendKind`,
  `GatewayThreadSafety`, `GatewayFailureKind`) plus a pure Rust `MockGatewayJob`
  exercising status/error mapping and adapter-side rejection of unwrapped
  `SingleThreadOnly` backends. No concrete native solver adapter ships here.
- `validation_cache` — model identity/mutation epochs,
  `ValidationEvidenceCache`, `CacheableProjectedFirstOrderProblem`, and the
  cached `f64` PFO solve path. Evidence is process-local and model-carrier
  scoped; wrong identity/stale epoch fails closed.

### RFC 016 (v0.14.0) — std-side projected first-order kernel

- `model` — the typed problem surface: `ClusterProjectedFirstOrderProblem` (first-order
  oracle over box bounds), the reusable single-scratch `ClusterProjectedFirstOrderWorkspace`,
  `ProjectedFirstOrderConfig`, and `ProjectedFirstOrderSolveRecord` (the terminal report
  plus honest validation evidence: a `checked_scope` and a `ProjectedFirstOrderFiniteEvidence`
  naming whether finiteness was `Scanned`, `Cached`, `Trusted(..)`, or `DomainInapplicable`).
- `solve` — `solve_projected_first_order_dyn` (typed in/out-iterate entrypoint) and the
  `&self`-safe `ClusterProjectedFirstOrderJob` adapter onto `ClusterJob`. Dynamic
  box/bound-constrained projected first-order over `DenseVector`, step-norm convergence
  aligned with RFC 006; non-convergence at the cap is a *solved* `NotConverged`, never a
  failure; in-loop non-finite maps to `NumericalDomain` even under trust.

### RFC 027 (`0.21.1`) — constrained projected first-order kernel

- `solve` — `solve_constrained_projected_first_order_dyn` (the typed entrypoint) for
  any `loeres::QuadraticProgram` over dynamic storage: `min ½xᵀQx + cᵀx` over a
  box and linear inequalities `Ax <= b`, with `A` dense, CSR, or any
  `MatrixAccess` (the kernel needs no contiguous fast path). Configuration is
  `ConstrainedProjectedConfig`, scratch is `ClusterConstrainedWorkspace`
  (allocated once, sized `(n, m)`), and the result is `ConstrainedSolveRecord`:
  the terminal report, honest validation evidence, `projection_cap_hits`, and
  `max_constraint_violation`. `ClusterConstrainedJob` plugs it into `ClusterJob`.
  `m = 0` is accepted and performs the single exact box projection with no
  Dykstra sweep — the RFC 016 step, operation for operation. Results match
  RFC 016 up to the sign of zero **when the two oracles coincide** (`Q = I`,
  `c = −t`); for a general `Q` the oracles differ in floating point and the
  agreement is within tolerance, not exact (RFC 027 §0.2.5). It additionally
  rejects a `step_scale` at or above `2/L` (RFC 032), which RFC 016 would run.
- `Converged` requires three things together: the constraint violation, **as
  computed**, is within `projection_tolerance` (Amendment 5); the outer step is
  within `tolerance` at the final iteration (RFC 029); and the final outer
  iteration's projection returned without hitting `projection_max_sweeps`
  (RFC 033). **It is no proof of a minimum:** a projection stops on how little one
  sweep moved, so it can meet its test far from the true projection. Over `f32`
  and `f64` the violation is computed in rounded arithmetic, which can hide one
  that is small beside a row's terms; over `Q32` it is rounded up.
  `NotConverged` with `NoProgress` indicates an infeasible polyhedron or a
  projection that hit its cap; a projection that was cut off can still show a
  violation of `0`.
- **The batch seam carries the same detail the typed entrypoint does**
  (RFC 042). `ClusterConstrainedJob` erases to `BatchItemOutcome`, whose
  `constrained_detail()` gives `projection_cap_hits`, `max_constraint_violation`
  and `infeasibility_evidence` for an item whose problem had linear
  inequalities, and `None` for one that had none at all. The status carries the
  cap too: a solve whose final projection hit it, feasible or not, reads
  `NotConverged` (RFC 033 §6; before RFC 033 such a solve could read
  `Converged` with a wrong answer).
- See `examples/cluster-qp-constrained/`.

Limits (RFC 027 §11.6): LP is expressible (`Q = 0`), without a convergence
guarantee. A converged result need not be optimal: it says the last step moved
no coordinate by more than `tolerance`, which a small step meets far from the
optimum. The projection's sweep cap can bind, or, for a wide box and a small
step scale, the outer iteration cap can, with **zero** projection cap hits in
that case; scale the step to the problem's extent to clear it (RFC 039);
infeasibility is not detected as a status (a set with no point that meets every row within
`projection_tolerance` is reported as `NotConverged` / `NoProgress` with a positive violation that
does not shrink as the sweep cap is raised, one empty by less can read `Converged`, and one can end
in an error when its multipliers leave the scalar's range, as they can over `Q32`) and `infeasibility_evidence`
on the record is only a heuristic hint, wrong in both directions (RFC 034: set on about
3 in 100,000 feasible near-parallel problems and 2 in 10,000 thin slivers, and missing
most weakly infeasible systems); the projection is
inexact by design, converging linearly at a rate set by constraint-normal
angles, so nearly parallel constraints can make the inner cap bind routinely and
`projection_max_sweeps` has no default; the step is bounded, not chosen for you: for symmetric positive
semidefinite `Q`, `curvature_bounds()` gives `U ≥ λ_max` and `L ≤ λ_max` (up to rounding over `f32` and
`f64`), a step `≥ 2/L` can diverge and is rejected as `InvalidInput`, also where a bound would have held
it, a step `< 2/U` converges when the projection is exact, which over linear inequalities it is not, so no
convergence claim is made, the band between is accepted, `suggested_step_scale()` returns `1/U` (not
tuned to the problem, never applied for you), and no numeric convergence rate is claimed (RFC 032); `Q` symmetric
positive semidefinite is a caller precondition and is not verified; and device and cluster agree within
tolerance, not bitwise (RFC 013).

Validation note: `ValidateAllInputs` scans eligible model-owned data, whatever
evidence is supplied. `RespectBackendValidationState` may consume
provided/current RFC 015 evidence on the carrier-only cached path, and a solve
that skipped the model scan on it records `Cached`, not `Scanned`. The evidence
is what the caller recorded: Loeres does not verify it. Missing or insufficient
evidence falls back to validation, while wrong identity or stale epoch fails
closed under every policy. `TrustedByCaller` with the finite scope skips the
pre-loop finite scans, **the current iterate's among them**; the cache paths do
not skip that one. No policy skips the step-scale, cancellation,
workspace/config, or hot-loop finiteness checks. After
any error, cancellation included, `x` is the last completed iterate or the
initial guess.

The cache is neither persistent nor distributed. Metadata redaction is not
proof of tenant isolation, and no broad throughput, large-N, memory-pressure,
or multi-tenant stress claim is made.

## Features

Off unless marked *on*. A feature marked *reserved; no effect yet* is declared but
gates no code today: enabling it changes nothing.

| Feature | Default | What it does |
|---|---|---|
| `parallel-rayon` | off | parallel batch execution on a Rayon pool; no Rayon type in the public surface |
| `async-tokio` | off | `solve_batch_async`, a Tokio blocking-pool offload; no Tokio type in the public surface |
| `observability-tracing` | off | reserved; no effect yet |
| `observability-metrics` | off | reserved; no effect yet |
| `serde` | off | reserved; no effect yet |
| `ffi-gateway` | off | reserved; no effect yet (the safe mock gateway ships; no native adapter) |

The baseline synchronous batch path is unconditional and runtime-agnostic: no Tokio or
Rayon type appears in the baseline public surface.

See the workspace [README](https://github.com/nabbisen/loeres), the [architecture](https://github.com/nabbisen/loeres/blob/main/docs/src/architecture.md)
chapter, and the [RFC index](https://github.com/nabbisen/loeres/blob/main/rfcs/README.md).

Licensed under Apache-2.0.
