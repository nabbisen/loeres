# loeres-cluster

Server-side solving: dynamic models, batch with per-item failure isolation,
orchestration, observability, safe gateway categories, and a pure Rust mock
gateway. The default-off `ffi-gateway` feature is an inert activation gate
reserved for a future separately reviewed native/legacy adapter. **Server-only.**

- **Environment:** `std`
- **Depends on:** `loeres`, `loeres-backend-std`

## Public surface

- The crate root exports everything it takes to write a problem, call a solve,
  and read what it returns or refuses, `DenseVector` and `DenseMatrix` included.
  Sparse matrices come from `loeres-backend-std`.
- `batch` — the per-item outcome contract: `BatchItemOutcome` (`Finished` / `Failed` /
  `Cancelled` / `NotStarted` / `Panicked`, preserving the RFC 014 status/error split — a non-converged
  solve that ran to its end is `Finished`, never `Failed`), `ItemReport` (the report a
  direct call returns, `Box` or `Constrained`), `ClusterSolution`, `BatchSolveReport`,
  and `BatchSummary`, which counts `converged`, `not_converged`, `infeasible`,
  `failed`, `cancelled`, `not_started` and `panicked`. A batch item gives the report, not the
  weights that prove an `Infeasible`.
- `runtime` — `ClusterSolveConfig` (`default()`, which is sequential, or
  `parallel()` with `parallel-rayon`), `BatchExecutionPolicy`,
  `ClusterValidationPolicy` (consuming the RFC 012 validation
  vocabulary; `resolve` performs no scans — it resolves policy against recorded
  evidence), the cluster-owned `ClusterCancellationToken`, and a small `ClusterError`.
- `solve` — the `ClusterJob` hybrid-dispatch seam, `ClusterExecutionContext`,
  `solve_batch`, and (behind `async-tokio`) `solve_batch_async`.
- `observe` — metadata-only `SolveTelemetryEvent` categories, bounded static labels,
  the total `SolverError` / `BatchItemOutcome` classifiers, `SolveObserver` /
  `NoopObserver`, `observe_batch_report`, and `solve_batch_observed`. A panic in
  an observer is caught, under `panic = "unwind"`.
- `gateway` — safe gateway boundary categories (`GatewayBackendKind`,
  `GatewayThreadSafety`, `GatewayFailureKind`) plus a pure Rust `MockGatewayJob`
  exercising status/error mapping and adapter-side rejection of unwrapped
  `SingleThreadOnly` backends. No concrete native solver adapter ships here.
- `validation_cache` — model identity/mutation epochs,
  `ValidationEvidenceCache`, `CacheableBoxProblem`, and the
  cached `f64` PFO solve path. Evidence is process-local and model-carrier
  scoped; wrong identity/stale epoch fails closed.

## A deadline and a work limit

A batch's `timeout` stops a running solve as well as the items not yet started, and
`ClusterExecutionContext::with_deadline` and `with_work_limit` bound a solve you call yourself. One
that reaches a limit returns `Ok`, `NotConverged`, with `TimeLimit` or `WorkLimit`: it is the solve
without the limit, stopped. With no iteration completed, `x` is your start, which need not be inside
the box, and there is no bound. Work is counted in units of about one entry of `Q` or `A` read.

## Box-constrained kernel

- `solve` — `solve_box` (typed in/out-iterate entrypoint) and the
  `&self`-safe `BoxJob` adapter onto `ClusterJob`. Dynamic
  box/bound-constrained projected first-order over `DenseVector`, step-norm convergence
  aligned with RFC 006; non-convergence at the cap is a *solved* `NotConverged`, never a
  failure; in-loop non-finite maps to `NumericalDomain` even under trust.

## Kernel with linear inequalities

- `solve` — `solve_constrained` (the typed entrypoint) for
  any `loeres::QuadraticProgram` over dynamic storage: `min ½xᵀQx + cᵀx` over a
  box and linear inequalities `Ax <= b`, with `A` dense, CSR, or any
  `MatrixAccess` (the kernel needs no contiguous fast path). Configuration is
  `loeres::ConstrainedConfig`, scratch is `ConstrainedWorkspace`
  (allocated once, sized `(n, m)`), and the result is a `ClusterRecord`: the
  `ConstrainedReport`, with `projection_cap_hits` and
  `max_constraint_violation`, and honest validation evidence. `ConstrainedJob` plugs it into `ClusterJob`.
  `m = 0` is accepted and performs the single exact box projection with no
  Dykstra sweep — the RFC 016 step, operation for operation. Results match
  RFC 016 up to the sign of zero **when the two oracles coincide** (`Q = I`,
  `c = −t`); for a general `Q` the oracles differ in floating point and the
  agreement is within tolerance, not exact (RFC 027 §0.2.5). It additionally
  rejects a step at or above `2/L` (RFC 032), which RFC 016 would run.
- `Converged` is a test of the returned point (RFC 081): no constraint is broken,
  **as computed**, by more than `projection_tolerance`, and no single variable is
  more than `tolerance` from its best value, the others held. A constraint counts
  as at its limit when it is within `projection_tolerance + tolerance ×` its
  smallest non-zero coefficient of it, and is priced into that judgement. A
  projection that was cut off does not refuse a point that passes. **It is no
  proof of a minimum:** each variable is judged alone. `projection_tolerance`
  also bounds how far short of its limit a constraint the projection holds may
  stop; it is absolute, in the units of the row. A correction too small to change
  a value is lost: over fixed point one smaller than a step, over floating point
  one small beside a large multiplier. A row the projection holds can then be left
  further short of its limit than `projection_tolerance`. Over `f32` and `f64` the
  violation is computed in rounded arithmetic, which can hide one that is small
  beside a row's terms; over `Q32` it is rounded up. `NotConverged` with
  `NoProgress` means that no further step could help: the point stays and does
  not pass, a constraint stays broken, or the projection is cut off. A projection
  that was cut off can still show a violation of `0`.
- **A batch item says what a direct call says** (RFC 082). `ConstrainedJob`
  returns `BatchItemOutcome::Finished`, whose `ItemReport::Constrained` holds the
  same `ConstrainedReport`, for a problem over no rows too, with
  `projection_cap_hits`; whether it reads `Converged` is decided by the test of
  the returned point.
- See `examples/cluster-qp-constrained/`.

Limits (RFC 027 §11.6): LP is expressible (`Q = 0`), without a convergence
guarantee. A converged result need not be optimal: each variable is judged
alone, and along a nearly flat edge a passing point can be far from the
solution. The projection's sweep cap can bind, or, for a wide box and a small
step scale, the outer iteration cap can, with **zero** projection cap hits in
that case; scale the step to the problem's extent to clear it (RFC 039);
`Infeasible` is answered only with a proof (weights showing that no point within the bounds meets
every row within `projection_tolerance`, RFC 081 §5): an empty set that is not proved empty reads
`NotConverged` / `NoProgress`, one empty by less than the tolerance can read `Converged`, and one can
end in an error when a value leaves the scalar's range first; the projection is
inexact by design, converging linearly at a rate set by constraint-normal
angles, so nearly parallel constraints can make the inner cap bind routinely (rows
within about 1% of parallel mostly end without converging) and
`projection_max_sweeps`, 100,000 unless changed, must suit `projection_tolerance`; the step is bounded, not chosen for you: for symmetric positive
semidefinite `Q`, `curvature_bounds()` gives `U ≥ λ_max` and `L ≤ λ_max` (up to rounding over `f32` and
`f64`), a step `≥ 2/L` can diverge and is rejected as `InvalidInput`, also where a bound would have held
it, a step `< 2/U` converges when the projection is exact, which over linear inequalities it is not, so no
convergence claim is made, the band between is accepted, `suggested_step_scale()` returns `1/U` (not
tuned to the problem, never applied for you), and no numeric convergence rate is claimed (RFC 032);
`Step::PerVariable` computes a step for each variable instead, for variables written in different units,
and is not better in general (its rustdoc states the limits) (RFC 081); `Q` symmetric
positive semidefinite is required, and checked before the first step as **Convexity** below says; and
device and cluster agree within tolerance, not bitwise (RFC 013).

Convexity (RFC 081): a solve refuses a `Q` with a negative diagonal entry, one that is not exactly
symmetric and, over `f32` and `f64`, one that is not positive semidefinite. The last check has a
tolerance, which does not cover the diagonal: a negative entry there is refused however small and
whatever you vouch for, and where it is rounding noise the fix is to write zero.
The last two take `n²` values and `O(n³)` operations before the first step. A caller vouches for either,
with `SYMMETRY` or `POSITIVE_SEMIDEFINITE` in the scope of `TrustedByCaller`, or in that of accepted
cached evidence. Each job of a batch checks its own `Q`, also when jobs share one; to check once, run
`require_symmetric` and `require_positive_semidefinite` yourself and vouch for both for the batch.
**Above 4,096 variables neither check is started**, and a caller who has not vouched is
refused, `too large for the convexity check`. Over `Q32` semidefiniteness is the caller's promise, as is
the convexity of a custom objective that does not write `check_convexity`.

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
