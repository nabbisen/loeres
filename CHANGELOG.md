# Changelog

All notable changes to Loeres are recorded here. The format is loosely based on
Keep a Changelog, and the project follows semantic versioning. Versions below
`1.0.0` are pre-stability; a `1.0.0` release requires explicit project-owner
sign-off (see RFC 000 and the requirements specification).

**Two words, two facts.** A release is **distributed** when its tag is accepted by the
authoritative remote and the tagged CI `release-gate` job succeeds (RFC 021 §7). It is
**published** when its version is in the crates.io index for every publishable crate. The
two are independent: a release can be distributed and not published. Release-status lines
from `0.20.2` onward say which of the two hold. One earlier entry, `0.10.2`, also carries
one: it names a version that was never tagged or published, and the line says so.

## [0.34.0] — unreleased

**Release status:** unreleased

The cycle's record is `rfcs/handoffs/0.34.0-scope/scope-and-decision-points.md`.

### Everything a solve needs is at each crate's root

`loeres-device` and `loeres-cluster` export at their roots whatever it takes to write a problem,
call a solve, and read all it returns or refuses; `loeres-cluster` exports the dense vector and
matrix too, and what `ClusterValidationPolicy::resolve` takes and returns. The module paths stay.
Sparse matrices still come from `loeres-backend-std`.

### A matrix with no rows

`DenseMatrix`, by both constructors, and `SparseMatrix` accept `rows == 0` with `cols >= 1` and no
data, as `MatrixView` does, so a constrained program with no rows can hold an owned matrix. No
columns is refused as before, `0 × 0` included, the element limits are unchanged, and `DenseVector`
still refuses to be empty. This amends RFC 007, which refused zero dimensions.

### A type nothing returned

**Breaking.** `loeres::StepOutcome` is removed (RFC 082 §3.7). No function returned it.

### Batch configuration

**Breaking.** `ClusterSolveConfig` is `#[non_exhaustive]`, as the other configs are.

- `DispatchPolicy` and the `dispatch_policy` field are removed. They changed nothing.
- Build the struct with `default()`, or with `parallel()`, and change its fields. A struct literal,
  `..ClusterSolveConfig::default()` included, no longer compiles outside the crate.
- `ClusterSolveConfig::parallel()`, with `parallel-rayon`, is the default run on a thread pool,
  with `max_parallelism` at `usize::MAX`; the pool is held to the number of jobs and to what the
  machine reports. Jobs must not wait on one another. The default stays sequential.

### A batch item says what a direct call says

**Breaking.** A finished item carries the report a direct call returns, and no longer a part of it
(RFC 082 §3.6).

| `0.33.0` | `0.34.0` |
|---|---|
| `BatchItemOutcome::Solved { solution, report, .. }` | `Finished { solution, report }` |
| its `report: SolveReport` | `report: ItemReport<S>`, `Box` or `Constrained` |
| `constrained_detail()`, `ConstrainedBatchDetail` | the `ConstrainedReport` in `ItemReport::Constrained` |
| `MockGatewayResponse::Solved` | `Finished`, with an `ItemReport<S>` |
| `summary.solved_converged`, `solved_not_converged` | `converged`, `not_converged` |
| `OutcomeKind::SolvedConverged`, `SolvedNotConverged` | `Converged`, `NotConverged` |
| the telemetry label `solved_converged` | `converged` |
| the telemetry label `solved_not_converged` | `not_converged` |

- A dashboard or alert that keys on the two old labels must be changed: nothing emits them.
- A constrained job over a problem with no rows now returns `Constrained`, with a violation of
  zero, as a direct call does. It returned no detail before.
- `ItemReport` answers `status()`, `iterations_executed()`, `termination()` and `core()` for either
  kind. A `ClusterJob` of your own returns `BatchItemOutcome::finished(solution, report)`, and
  `report()` reads it.
- `projection_cap_hits` does not say why a report is `NotConverged`; `termination()` does. The
  removed type's documentation said the count told the two caps apart, and it does not: the outer
  cap can run out after projections were cut off.

### One problem description, one shape on both sides

**Breaking.** A problem is described once, in `loeres`, and both sides solve it (RFC 082). Vectors
are slices. No computed number changes: a solve that succeeded returns the same iterate, iteration
count, status and violation, bit for bit. The old names are removed, with no deprecated aliases.

| `0.33.0` | `0.34.0` |
|---|---|
| `ProjectedFirstOrderProblem`, `ClusterProjectedFirstOrderProblem` | `Objective` or `QuadraticObjective`, with `BoxBounds` |
| `loeres_device::problem` | `loeres::problem`, re-exported at both crate roots |
| `QuadraticObjective<S>`, `BoxBounds<S>`, `LinearInequalities<S>`, `QuadraticProgram<S>` | no type parameter; `type Inequalities` on `BoxBounds` |
| `validate_boundary` | `BoxBounds::validate` |
| `bounds`, `lower_bound`, `upper_bound` | `lower_bounds`, `upper_bounds` |
| `gradient_at` | `gradient_into` |
| `QuadraticObjective::gradient_into`, an override too | `quadratic_gradient_into` |
| `curvature_bounds`, `suggested_step_scale` on `QuadraticProgram` | on `QuadraticObjective` |
| the associated types `Linear`, `Bound` and `Rhs` | removed; slices of the problem's `Scalar` |
| `dimension()`, on a problem and on the cluster's box workspace | `variables()` |
| `objective_at` | removed |
| `step_scale` on the problem | `Step::Uniform(..)`, an argument of the config's `new` |
| `solve_projected_first_order`, `_dyn` | `solve_box` |
| `solve_projected_first_order_dyn_cached` | `solve_box_cached` |
| `solve_constrained_projected_first_order`, `_dyn` | `solve_constrained` |
| `ProjectedFirstOrderWorkspace`, `ClusterProjectedFirstOrderWorkspace` | `BoxWorkspace` |
| `ConstrainedProjectedWorkspace`, `ClusterConstrainedWorkspace` | `ConstrainedWorkspace` |
| the device workspaces' `new` from buffers | `filled(value)`, a `const fn` |
| `ClusterProjectedFirstOrderJob`, `ClusterConstrainedJob` | `BoxJob`, `ConstrainedJob` |
| `DeviceSolveConfig`, `ProjectedFirstOrderConfig` | `BoxConfig` |
| `ConstrainedSolveConfig`, `ConstrainedProjectedConfig` | `ConstrainedConfig` |
| the `timing_mode` field of a config | the `TimingMode` argument of a device solve |
| `DeviceSolveReport`, `ConstrainedSolveReport` | `BoxReport`, `ConstrainedReport` |
| `from_core` on either | `new` |
| `ProjectedFirstOrderSolveRecord`, `ConstrainedSolveRecord` | `ClusterRecord<R>` |
| a record's public fields | `report()`, `checked_scope()`, `finite()` |
| `ProjectedFirstOrderFiniteEvidence` | `FiniteEvidence` |
| `ProjectedFirstOrderSolveOptions` | `BoxCacheOptions` |
| `CacheableProjectedFirstOrderProblem` | `CacheableBoxProblem` |
| `projected_first_order_key`, `projected_first_order_lookup` | `evidence_key`, `evidence_lookup` |
| `WorkspaceFor`, `DeviceWorkspaceDiagnostic`, `DiagnosticSnapshot`, `DiagnosticCode` | removed |
| the `diagnostic-snapshot` features | removed; a manifest that names one no longer resolves |

- A solve takes the problem, `x`, the workspace and the config, then the `TimingMode` on a device
  or the context in the cluster.
- A problem with linear inequalities no longer compiles with `solve_box`, which would ignore them.
- A config's `new` sets `max_iterations` to 5,000, and `projection_max_sweeps` to 100,000. Under
  `ConstantIteration` a device solve runs every one of them, so set the caps you can afford.
- A `Q` of the wrong size is `DimensionMismatch` on the matrix, with `x` untouched. A box solve
  finds it before its first step (see below).
- `DenseVector` gains `as_slice` and `as_mut_slice`.

Three changes of behaviour:

- **A tolerance of zero is accepted on both sides**; a server refused it. Below zero both now say
  `must not be negative`. The command line still refuses zero and below, as before.
- **Both sides check in one order**: cancellation (cluster), the config with the step, the sizes,
  finite values, the diagonal of `Q`, the step size, the bounds' order, the rows of `A`, the
  cluster's checks of `Q`, then the problem's own check. Where two things are wrong, the one named
  can differ from `0.33.0`. A batch job checks cancellation and the config before it sizes its
  workspace.
- **`validate` is called last**, and may assume everything checked before it. A cluster context that
  trusts or has cached finite values still skips that one check.

### Errors name the input

**Breaking.** Four variants of `SolverError` now carry what was wrong (RFC 082). `Input`, `Fault`,
`Extent`, `Position` and `InputFault` are new, exported by `loeres` and `#[non_exhaustive]`.

| `0.33.0` | `0.34.0` |
|---|---|
| `DimensionMismatch { lhs, rhs }` | `DimensionMismatch { input, extent, expected, actual }` |
| `InvalidDimension` | `InvalidDimension(InputFault)` |
| `InvalidInput` | `InvalidInput(InputFault)` |
| `NonFiniteInput` | `NonFiniteInput(InputFault)` |

- `SolverError`, `InputFault`, `ClusterError` and `MissingCoverage` print one line each, and the
  three errors implement `core::error::Error`: `upper bound, element 3: not a finite number`. A
  build that formats no error carries none of it.
- `expected` is what the program's size requires and `actual` what was given. `0.33.0`'s two kernel
  families filled `lhs` and `rhs` in opposite orders.
- A match on a unit variant needs `(_)`. `error_code_to_str` and `refusal_class` answer for each
  variant as before, so where a case below raises another variant, its code follows. The tool's
  exit statuses and messages are what they were.
- A sparse matrix whose storage cannot be reserved is `InvalidDimension` (too large); it was
  `Overflow`, so its refusal class is now `Scope`, not `Precision`.
- A value that is not finite and is **produced by** a solve is `NumericalDomain`, on a device as
  on a server: a device kernel said `NonFiniteInput` for a gradient it had computed. One the caller
  wrote is `NonFiniteInput`: the device constrained solve now checks the linear term, `Q` and the
  right-hand side before it starts, and names the input and place; a `+inf` on the diagonal of
  `Q` is no longer reported as a step too large. A custom objective shows a box solve only its
  gradient, so a value behind it that is not finite is `NumericalDomain`, on both sides. A
  quadratic's `c` and `Q` are read before the first step (see below). The tool uses the server
  kernels and prints what it did.
- An index out of range — `get`, `set`, a sparse matrix's triplets and `try_get_stored` — is
  `InvalidInput` with `Fault::IndexOutOfRange`, carrying the coordinates asked for. It was
  `DimensionMismatch`.

### A solve can be stopped (RFC 083)

A batch's `timeout` was looked at between items only: one long solve held its batch. Now it stops a
running solve, and a solve can be given a deadline or a work limit of its own. With no limit set,
every result is as before.

- `loeres`: `TerminationReason::TimeLimit` and `WorkLimit`, and
  `SolveReport::not_converged_time_limit` and `not_converged_work_limit`.
- `loeres-cluster`: `ClusterExecutionContext::with_deadline`, `with_work_limit`, `deadline` and
  `work_limit`. A solve that reaches a limit is `NotConverged`, with `x` that of as many completed
  iterations; with none, `x` is your start, which need not be inside the box. Work is counted in
  units of about one entry of `Q` or `A` read, and what a unit counts may change between releases.
- `loeres-cluster`: **`ClusterSolveConfig::timeout` is the deadline of every job's context.** An
  item not started by then is `BatchItemOutcome::NotStarted`, no longer `Cancelled`, counted in
  `BatchSummary::not_started` and labelled `not_started`. A match on `BatchItemOutcome` needs the
  new arm.
- `loeres`: **`Objective::check_convexity` takes `go_on`**, and so does the function
  `MetricScalar::semidefinite_check` returns. A check of your own is to answer `Cancelled` when
  `go_on` answers `false`.
- The tool: `loeres --max-work <N> FILE`, by default `100000000000`, for each solve. It is printed
  among the settings, as `max_work`.

The device solves take neither limit; their rustdoc now says what an iteration can cost.

The reports and both guides said that a returned `x` is always inside the box. With no completed
iteration it is your start, which need not be; that was already so of an `Infeasible` with none.

### A problem that is visibly not convex is refused

**Breaking.** A solve refuses, before its first step, an objective that it can see is not convex
(RFC 081 §7). No computed number changes: a solve that still succeeds returns what it returned.

| check of a quadratic | device | cluster |
|---|---|---|
| no diagonal entry of `Q` is negative | checked | checked |
| `Q` is exactly symmetric | your promise | checked |
| `Q` is positive semidefinite, over `f32` and `f64` | your promise | checked |
| `Q` is positive semidefinite, over `Q32` | your promise | your promise |

- A `Q` with a negative diagonal entry is `InvalidInput` at that entry, on every solve, however
  small the entry and whatever you vouch for. The cluster refuses the other two as `InvalidInput`
  too, `not symmetric` at the entry, or `not positive semidefinite`. It returned a result for them
  before.
- A box solve now reads `c` and `Q` before its first step. A value of either that is not finite is
  `NonFiniteInput` at its place, where it was `NumericalDomain` from the loop, and a `Q` of the
  wrong size is refused before the first step. A cluster solve that trusts finite values, or
  holds cached evidence for them, does not scan: there it is still `NumericalDomain`.
- New: `Objective::check_convexity`, a provided method. A custom objective need not write it, and
  is then not checked. **A wrapper of your own that forwards `Objective` and not this method loses
  the check of what it wraps, and nothing says so.**
- New: `MetricScalar::semidefinite_check`, and the faults `NotSymmetric`, `NotPositiveSemidefinite`
  and `TooLargeToCheck`. `require_symmetric` now returns the first, and
  `require_positive_semidefinite` and `require_positive_semidefinite_fixed` the second, as
  `InvalidInput`, where they returned `UnsupportedProblemStructure`. The command line's messages
  are unchanged.
- **The tolerance of the semidefiniteness check no longer covers the diagonal.**
  `require_positive_semidefinite` and `require_positive_semidefinite_fixed` refuse any diagonal
  entry below zero, as `NotPositiveSemidefinite` at that entry, where they accepted one within
  their tolerance. So the command line refuses a file with an entry such as `-1e-18`, with its
  `not positive semidefinite` words and exit status `3`. It solved such a file before. Where the
  entry is rounding noise, the fix is to write zero.
- The line of `UnsupportedProblemStructure` is `this problem's structure is not supported`; it no
  longer gives a matrix as the example.
- A cluster record's `checked_scope` holds `SYMMETRY` and `POSITIVE_SEMIDEFINITE` where they were
  checked, or stood for by cached evidence.

**A large problem.** The two cluster checks take `n²` values and `O(n³)` operations before the first
step. The workspace allocates the memory at the first solve that needs it and keeps it, each batch
job its own, and the check does not poll for cancellation. **Above 4,096 variables neither check is
started**: the solve is refused, `InvalidDimension` on the variables, `too large for the convexity
check`. If you know your `Q` is symmetric and positive semidefinite, vouch for it, and it is solved
with neither check:

```rust
let vouched = ValidationScope::SYMMETRY.union(ValidationScope::POSITIVE_SEMIDEFINITE);
let trust = TrustedByCaller::caller_assertion(vouched, TrustToken::new(1), Some("built as AᵀA"));
let policy = ClusterValidationPolicy::TrustedByCaller(trust);
```

Each of the two scopes is its own claim. Vouching for them does not stop the finite-value scans:
that is `FINITE`, which you add only if you claim it. Under `RespectBackendValidationState`, the
scope of the cached evidence a solve accepts vouches the same way.

### `converged` says something about the point

**Breaking.** A projected first-order solve is `Converged` when the point it returns passes a test,
and no longer when the last step was small (RFC 081 §3). It passes where it is inside its bounds,
breaks no row by more than `projection_tolerance`, and no single variable is more than `tolerance`
from its best value, the others held. A row at its limit is priced into that judgement: it has
one price, for every variable in it, and only while its slack is within
`projection_tolerance + tolerance ×` its smallest non-zero coefficient.

**A projection now meets the rows it holds.** It has converged only when, besides what it met
before, no row with a multiplier is short of its limit by more than `projection_tolerance`, or
than rounding explains; a sweep that changes neither the point nor a multiplier is not asked
this, since every later one would repeat it. **A constrained solve can therefore differ from
`0.33.0`:** where the projection now sweeps on, the point is another. Box solves compute every
iterate as before, bit for bit, for as long as both versions run.

What changes in where a solve stops and what it says there:

- A small step is not enough. With `Q = diag(1e6, 1e-6)` a solve no longer reads `Converged` while
  one variable has hardly moved.
- A point that already passes stops at once, where `0.33.0` went on until the step was small.
- A solve that read `Converged` can now read `NotConverged`, and the reverse. A projection that was
  cut off no longer refuses a point that passes.
- `NoProgress` also means that the point stopped moving without passing.
- Rounding excuses only a linear variable's balance with a row's price, in every number type.

It is still **no bound on the distance to the minimizer**: two nearly cancelling variables pass
beside a point far from the minimum, and along a nearly flat edge of a linear program a passing
point can be far from the solution. `tolerance` is now in the units of the variables alone.
`projection_tolerance` is absolute, in the units of the rows: for values near `1e4` or more, raise
both. Rows close to parallel, within about 1%, mostly end without converging. A long row with most
of its variables on their bounds is also slow to project, and the more so the longer it is.

**A limit of the arithmetic, not new in `0.34.0`.** A correction too small to change a value is
lost: over fixed point one smaller than a step, over floating point one small beside a large
multiplier. A row the projection holds can then be left further short of its limit than
`projection_tolerance`. A broken row can likewise stay broken by more than a fine
`projection_tolerance`, and the projection run to its sweep cap; over fixed point, on a row with
many or large coefficients.

**Cost.** A quadratic is tested at every step from its diagonal and gradient. A custom objective is
tested once the step is within `tolerance`, or at the last iteration, and each variable tried costs
one gradient: up to `n` of them, unless its `slope_facts` answers `SlopeQuery::Value` itself.
Where moving a variable by `tolerance` does not change the computed slope, its curvature cannot
be seen. With rows, a test that fails at a point that has
stopped moves the prices 16 times over, about 50 reads of `A`.

### `infeasible`, with a proof

**Breaking.** A constrained solve now answers `SolveStatus::Infeasible`, with
`TerminationReason::InfeasibilityProved`: no point within your bounds meets every row within
`projection_tolerance` (RFC 081 §5). It answers so only when it holds weights that prove it, and
what it cannot prove still reads `NotConverged`. Box solves are never infeasible.

- **What to change.** A problem with no point read `NotConverged` and now reads `Infeasible`. Code
  that takes every status but `Converged` for a solve that ran out of iterations must be read
  again. A `match` outside the crate already needs a `_` arm, so the compiler does not point at it.
- **Breaking:** the heuristic `infeasibility_evidence` of RFC 034 is removed, with no deprecated
  alias: `ConstrainedReport::infeasibility_evidence` and `with_infeasibility_evidence`.
- **Breaking:** `BatchSummary` gains `infeasible`, so a struct literal of it no longer compiles. An
  infeasible item is counted there and not in `not_converged`. The telemetry gains
  `OutcomeKind::Infeasible`, label `infeasible`.
- A solve ends where the proof is found: `x` is the last completed iterate, which is not a
  solution, `iterations_executed()` counts the iterations completed, and
  `objective_gap_bound()` is `None`. Under `ConstantIteration` nothing ends early: every sweep and
  iteration runs. A solve that the early exit proves gets the same status, weights and `x`, and
  nothing met after the proof is an error. Where the early exit gives up with no proof, that mode
  runs on and may still find one.
- New on both constrained workspaces: `infeasibility_weights()`, the proof after `Infeasible`, one
  weight a row; and `constraint_prices()` after `Converged`, the objective's fall per unit a row's
  limit is raised. Each is `None` after any other outcome. A batch item gives its report, not its
  weights: solve the problem directly to read them.
- **Breaking:** a scalar type of your own implements `AccumulateScalar::underflow_allowance`: what
  `units` products can have lost below full precision. **Zero says that products and sums are exact
  in `Wide`**; a type whose sums round must not return zero.

**The command line.** Exit status stays `1`. The line is `status = 1 (infeasible): no point within
your bounds meets the constraints within [config].projection_tolerance`, followed by
`infeasibility_weights = [...]`. No `x` and no `max_constraint_violation` are printed, and the line
of evidence is gone.

**What is not proved**, measured on generated sets (the user guides have the table):

- Three rows contradicting each other by `1e-4`, within `±1`: all proved over `f64`, 11 in 100
  over `f32`, none over `Q32<16>`. By `1e-1`, all proved over each.
- Bounds far wider than the values hide small contradictions: at `±1e9`, by `1e-4`, 2 of 30 in
  four variables and none of 10 in twenty.
- **Over `Q32<16>`, a set empty by a very wide margin can return an overflow error** instead: the
  multipliers, and the box's correction that grows with them, can leave the type's range before the
  first test, at sweep 64. By `10` and by `100` all 100 generated sets were proved; by `1,000`, 87,
  and `projection_max_sweeps = 16` proved the other 13.

### A bound on the objective

Both reports gain `objective_gap_bound()`, a bound on `f(x) − f*`, converged or not (RFC 081 §4).
Both configurations gain `max_objective_gap`, `None` by default: where it is set, `Converged` also
needs a bound within it. The bound rests on convexity, so where that was not checked it rests on
your promise; it grows with the width of the box; and for a custom objective it is as accurate as
its gradient.

- **Breaking:** `BoxReport` is no longer `Eq`. It holds a number of your type.
- A quadratic is asked once a solve how large the terms of its gradient are, and the default reads
  all of `Q`. **If you override `quadratic_gradient_into` for a sparse or structured `Q`, override
  `quadratic_term_sizes_into` too**, or each solve pays `n²` reads.

### A step per variable

`Step::PerVariable` joins `Step::Uniform`, in box and constrained solves on both sides (RFC 081
§6). It is for variables written in different units, where one step for all has to suit the
stiffest: with `Q = diag(1e6, 1e-6)`, `Uniform` does not converge. **With `Uniform` every iterate
is what it was, bit for bit.** It is not better in general; the rustdoc of `Step::PerVariable`
states its limits, and over fixed point asks for a `projection_tolerance` that fits the step.

- **Breaking:** `solve_box`, on both sides, and `BoxJob` need `S: DivisibleScalar`. Every number
  type of the crates has it. Generic code over a box solve adds the bound, and a number type of
  your own without division no longer solves box problems.
- New: `Objective::per_variable_steps_into`, a provided method, which every quadratic has. A custom
  objective writes it to use the step. **A wrapper of your own must forward it too**, or a solve
  with `PerVariable` is refused.
- New: `Fault::Unavailable`, and `Fault::NotRepresentable` for a step the number type cannot hold.

**The command line.** Without `step_scale`, where the solve ends not converged, the tool solves the
file again with a step per variable, and reports that solve only where it converged or proved
`infeasible`. A file that was answered gets the same answer. Each of the two solves has its own
`max_iterations` and `projection_max_sweeps`, so a run can take as long as two at those limits.

### What a problem and a number type must say

- **Breaking:** a scalar type of your own implements `AccumulateScalar::rounding_allowance`.
- New: `Objective::slope_facts`, a provided method, with `SlopeQuery` and `SlopeFact`. A custom
  objective writes nothing. **A wrapper that forwards only the gradient makes the inner problem's
  test that of a custom objective:** forward this method too.
- New: `QuadraticObjective::quadratic_term_sizes_into`, a provided method.
- Device workspaces are larger: a `BoxWorkspace` holds `4N` values, where it held `N`, and a
  `ConstrainedWorkspace` `5N + 3M` and one word, where it held `3N + 2M`. A cluster workspace
  holds `n` values more too.
- Device code is larger. With the test of `converged`, the bound, the checks of the rows and the
  proof of `infeasible`, `.text + .rodata` of the size reference, a constrained solve over `f64`
  with 8 variables and 4 rows on `thumbv7em-none-eabihf`, went from 10,280 to 35,838 bytes. That
  solve takes one step for all. The same with `Step::PerVariable` is 41,064 bytes, and one that
  chooses between the two as it runs is 42,872.

**The command line.** Exit status `0` is the kernel's `Converged`, and its words say what was
tested. A projection cut off on the way no longer refuses a solve.

### Safety fixes

- The command line no longer prints a key, a parser excerpt, a path or an argument as it was given:
  control characters are escaped and long text is cut, so none can pass for the tool's own output.
- A number that cannot be held is refused (exit `3`) instead of changed: `1e-400` was read as `0`,
  and `9007199254740993` as `9007199254740992`.
- `--help` and `--version` exit `5`, no longer `0`, when their text cannot be written.
- **Breaking:** the telemetry bucket `IterationsBucket::Maxed`, label `maxed`, is now
  `IterationsBucket::OverThousand`, label `over_1000`. It never meant that the cap was reached.
- A parallel batch no longer starts `max_parallelism` threads: at most one for each job, and at
  most what the machine offers. The setting is an upper limit; jobs must not wait on one another.
- A panic in a `SolveObserver` no longer discards the finished batch report.
- A job that panics when it is dropped no longer loses the batch report, or, where a second one
  did too, aborts the process. Every job `solve_batch` is given is dropped under the containment its
  run has, the ones never run included, and an outcome already produced is kept. Under
  `panic = "abort"` nothing is caught.
- A cluster workspace too large to allocate is `InvalidDimension`, not a panic.
- `solve_batch_async` polled outside a Tokio runtime returns `ClusterError::ExecutorInit` instead of
  panicking.

### Documentation

- Crate documentation and READMEs describe what the crates do now, not what each release added. A
  `diagnostic` module of `loeres-device`, placeholder modules and third-party adapters of
  `loeres-backend-std` were described and do not exist. Its crates.io description no longer
  promises adapters.

## [0.33.0] — 2026-12-25 — Converged, checked and solved mean what they say

**Release status:** released (tagged 2026-12-25, distributed 2026-12-25); published to crates.io

**Published artifact identity.** RFC 066 S1. Two SHA-256 digests per published crate, measured
on 2026-12-26 from a detached worktree at this tag, packaged with cargo 1.101.0: the package
digest (the `.crate` file a `cargo install` or registry download receives) and the content digest
(the manifest of `sha256  path` lines over every extracted file, sorted bytewise by path, with
the `<name>-<version>/` root prefix stripped). Each package digest below was also compared,
before this block was written, against the sparse index's own `cksum` for the version it names —
six comparisons, six matches, `yanked=false` on all six. A reader verifies these against a
downloaded `.crate` with no clone and no tag, as `docs/src/verification.md` documents.

| crate | package SHA-256 | content SHA-256 |
| --- | --- | --- |
| `loeres` | `831aa78e3f7731de1f1ddeb0a7618242b7e060ef35c4018c95e2ee07ae08e5cd` | `bac842efb3387cfc89dbd9b08fafcfd5ac4e1c4db12e37db2b194c73e0a56b27` |
| `loeres-backend-static` | `566311b26731ed581d11d066ab5d4c45d72044cf692f60fafc325433a834baac` | `49e6f43cd8d6a5b15b2ba15b013b02fcec012e1502a0fc528a434e6f0ceadbc4` |
| `loeres-backend-std` | `a3ca829986c84e579e8466274a731db5b7eaba7656bca877ffdda952ac6066ef` | `7453704599f9988b1318a6d645c72a272baf53dc7063fb8f10bf6e4faff43809` |
| `loeres-device` | `0d422b95e302a6e801c60779c77306709a4be2fb20b270decaf07421ba9fc67b` | `d75e8ad04ac10fc5d3795e76c90d70a64c1bd503f40bd9f2caa8b13566d47fa9` |
| `loeres-cluster` | `8394f353f00b47b0894d39d0ac21f9074317b87e66285ac916e6c1aaf07338a1` | `6a9448090700efd093587acd9766b3182d9795e6129be07640b19eca4d774f60` |
| `loeres-cli` | `953840a69e85c5d1740163383086eb7c4f4f7061d491b1f8a9640a48ea553a0f` | `145126509163400f85c14ae7f2cf113ad1088c898dbbad32426a89321429f592` |

**Read this first if you use `ConstantIteration`: a constrained solve in that mode now does much
more work.** It runs `max_iterations × projection_max_sweeps` sweeps, every time. The longest
possible run is unchanged; every run is now that long. A caller who sized the two for the worst
case misses no deadline that was met before; one who timed typical runs will see them slower
(RFC 078).

**Several results said more than had happened, and no longer do:** a semidefiniteness check, a
coverage record, a device box solve, constant iteration and the cached cluster path (RFC 078).

**A `Q32` solve no longer returns an answer computed from a clamped value.** `Q32`, behind the
`fixed-point-hooks` feature, clamps what does not fit its range, and the library built results
from the clamped numbers without saying so: one constrained solve left an optimal start for a
worse point and reported `Converged`. Sums of products are now accumulated exactly and rounded
once, and a result that does not fit is `Err(SolverError::Overflow)`. The one clamp left is the
projection onto the box (RFC 077). Under `EarlyExitAllowed`, `f32` and `f64` iterates are
unchanged, bit for bit, over the conformance corpus, except that the device box kernel now
refuses its one case with an inverted bound.

### Breaking changes

1. **`Q32::from_f64` returns a `Result`.** NaN and infinities are `NonFiniteInput` and a value
   outside the range is `Overflow`; before, NaN built zero and `1e9` built the largest value.
   *Remedy:* handle the result.
2. **The kernels, `gradient_into`, `curvature_bounds` and `suggested_step_scale` require the new
   `AccumulateScalar` tier.** `f32`, `f64` and `Q32` implement it. *Remedy:* a scalar type of your
   own implements it. It has no default implementation, because a default over the clamping
   operations would report nothing.
3. **`require_positive_semidefinite` requires the new `FloatScalar` marker, so it no longer
   accepts `Q32`.** Over `Q32<16>` it passed two indefinite matrices. *Remedy:* for `Q32`,
   `require_positive_semidefinite_fixed`, behind `fixed-point-hooks`; a floating scalar type of
   your own adds `impl FloatScalar`, which also requires `FiniteScalar`.
4. **`Q32` results change in the last bits, and some solves that returned a report now return
   `Overflow`.** In this repository's harness, of 9,634 `Q32` solves that returned a report
   before, 381 are now refused, 227 of which had said `Converged`; all are at `FRAC_BITS` 21 or
   more. In the other direction, 170 solves at `FRAC_BITS` 6 or fewer that were refused as
   `InvalidInput` now solve: each square in a row norm had rounded to zero separately. So do 47
   at `FRAC_BITS` 26 or more that were `Overflow`, over rows satisfied by a wide margin.
   *Remedy:* fewer fraction bits, or rows scaled to coefficients of order one.
5. **`TimingMode::ConstantIteration` fixes the sweep count too.** The constrained kernel runs
   exactly `projection_max_sweeps` sweeps in every outer iteration, visits every row in each, and
   judges the projection at the last sweep only. So results may differ from `EarlyExitAllowed` by
   more than rounding, and by more than `projection_tolerance`, because early exit stops while the
   projection may still be moving. A projection that met the criterion and left it again is capped.
   *Remedy:* size `max_iterations × projection_max_sweeps` for the time you have, or use
   `EarlyExitAllowed`.
6. **A semidefiniteness check that passed may now refuse, or report `NonFiniteInput`.** It passed
   matrices whose row bound underflowed and matrices with non-finite elements, and its verdict
   could depend on the units of the data. It now scales the matrix first, and never answers
   `Overflow` for a finite one. The command line now names a non-finite entry of `quadratic`;
   it called some such matrices not positive semidefinite. The exit status is `4` as before.
   *Remedy:* a matrix newly refused is one the check should not have passed: correct it.
7. **A device box solve with an inverted or non-finite bound is an error.** It could return `Ok`
   with a value outside any box. It was never an answer. *Remedy:* correct the bounds.
8. **`ValidationCoverage::new(ValidationScope::ALL, …)` no longer records semidefiniteness.**
   A pipeline that requires `ALL` refuses until the check is run and recorded. *Remedy:* run
   `require_positive_semidefinite`, then record it with `with_positive_semidefinite`.
9. **`ValidationCoverage::symmetry()` returns an `Option`.** `None` means no check was recorded.
   *Remedy:* match `Some(SymmetryCoverage::Checked)`.
10. **`ProjectedFirstOrderFiniteEvidence` gains `Cached`.** A solve that skipped the model scan
    on cached or supplied evidence records it, where it recorded `Scanned`. The evidence is what
    the caller recorded; Loeres does not verify it. *Remedy:* handle it in an exhaustive `match`.
11. **The cached cluster entry point scans under `ValidateAllInputs`,** and under
    `TrustedByCaller` without `FINITE`. It used supplied evidence to skip the scan under every
    policy. *Remedy:* `RespectBackendValidationState`, where the skip is wanted.

### Behaviour that also changes over `f32` and `f64`

- After any error, cancellation included, every kernel leaves `x` at the last completed iterate
  or the initial guess. A constrained kernel could leave a candidate that had not been projected,
  and a box kernel could leave some coordinates updated and others not. A box step now checks
  every value before it writes, at the cost of one pass over `x` per iteration. *Remedy:* none
  needed.
- A constraint row that is not zero, but whose squared norm rounds to zero, is
  `NumericalDomain`. It was reported as `InvalidInput`, the answer for an all-zero row.
- A satisfied row whose residual over its squared norm is below the scalar's range takes a zero
  multiplier; the solve returned `Overflow`. Over `Q32` with small coefficients this happens at
  ordinary values. Over `f32` and `f64` it needs an infinite quotient, so ordinary problems are
  unaffected.
- A constrained solve no longer reports a constraint violation computed from a sum that is not
  finite; it is `NumericalDomain`. At values near the type's limit, `0.32.1` could report a
  violation of `0.0` for a row violated by `1e308`.
- A constrained solve whose box correction does not fit the type is `Overflow`. `0.32.1` kept an
  infinite value and could report `Converged` at a point that was not the projection. Only values
  near the type's limit are affected. In the cluster kernel some of these were already refused, as
  `NumericalDomain`; they are `Overflow` now.
- `ValidationScope` prints the names of its bits in `Debug` output, where it printed a number.

### The command line

`loeres --help` now states what is solved and prints a problem file that solves. A script that
reads the binary's output should check these five (RFC 079).

1. **The status `0` line says `converged`, not `solved`,** and that this does not prove the point
   is the minimum: on a badly scaled problem it can stop moving far from it. *Remedy:* match
   `converged`, or read the exit status, which is unchanged.
2. **`x` and `initial` are printed in full.** They were rounded to six places, so `3e-7` printed
   as `0.000000`. *Remedy:* parse them as numbers.
3. **The status `1` label `converged, but refused` is now `not accepted`,** as is a run that
   stopped and failed a check, which said `not converged` and blamed `max_iterations`.
   `not converged` now means the iteration cap was reached. Other message texts change, the
   notes on the `step_scale` and `initial` lines among them. *Remedy:* match the exit status.
4. **A problem of more than 4096 variables, or a file of more than 8 MiB, is refused** with status
   `3`. A small file in the sugar form could ask for 20 GB and abort. *Remedy:* use the library.
5. **A file with a non-finite entry, which is also refused for what its values are,** is refused
   for the entry, with status `4`. *Remedy:* correct the entry.

### What `Converged` means over `Q32`

Every box bound holds exactly, no linear constraint is exceeded by more than
`projection_tolerance` measured exactly and rounded up, the last outer step moved no coordinate by
more than `tolerance`, and nothing the library computed was clamped except by the box. It does not
claim closeness to the optimum, which the criterion never measured; anything about a gradient
oracle you write; or full accuracy for constraint rows much smaller than one.

### What `tolerance` means

`tolerance` is now documented, on every field and in both user guides, as a bound on the last
step's movement and not on the distance to the minimizer or the objective gap. No behaviour
changes.

### Claims the documents no longer make

**A claim is withdrawn:** that a `Converged` linear program (`Q = 0`) is optimal. No step that moves
little, or nothing, is proof.

**Other documents promised more than the code does, and are corrected (RFC 080).** `Converged` does
not mean that the projection was exact, or that the point is a minimum; a step below `2/U` converges
only with an exact projection; a step of `2/L` or more can diverge, and is not proven to; the
definiteness check has a tolerance; a set empty by less than `projection_tolerance` can converge,
and an infeasible one can end in an error, as it can over `Q32` at a large cap; over `f32` and `f64`
rounding can hide a violation; a cut-off projection can show none; `TrustedByCaller` skips the scan
of the current iterate; the dense element limit does not bound memory; no gate asserts determinism
or the absence of `alloc`. Two messages of the command line change: a constraint row too small to
square is named as such, and no longer said to be too large, and a refused step is one that can
diverge. No result, exit status or signature changes.

### Checks on this repository

**This version also adds checks that refuse what this repository used to accept.** Every item
below makes a gate reject a state that passed before it, and none of them changes what the library
or the binary does. The immediate cause was `0.32.2`, a version that spent a number on a release
in which no line under `crates/` changed, and which a reader can still open today while
`cargo add loeres@0.32.2` fails.

- **`watch-runs` refuses a workflow whose `push` trigger it cannot classify,** naming the file.
  It read some forms as no trigger at all, and watched nothing.
- **A release that changes no crate source is refused, with no override.** `release-gate` now
  compares the candidate's `crates/` tree against the newest tag below it and refuses an empty
  diff. Tested against this repository's own history: `0.31.0`, `0.31.1`, `0.32.0` and `0.32.1`
  are allowed, with 6, 8, 5 and 2 files changed; `0.32.2` and `0.30.2` are refused, with none. The
  predicate tests paths, not behaviour, so a comment-only change under `crates/` satisfies it — a
  limit stated in RFC 075 §5 rather than left for a reader to discover.
- **A tree carrying an unreleased entry must state what triggers its cut.** The condition has to
  be a condition: a clock word or a calendar date is rejected, as is a sentence that only records
  the absence of a trigger. Two scope documents in a row had omitted one, the second after a cut
  plan had named the hole in writing. **The first form of this check did not read the trigger.**
  It accepted any bold span containing the word, so a section label and a retired trigger
  satisfied it while the live trigger's own sentence, which never used the word, did not. It now
  requires exactly one span beginning `Cut trigger` — exactly one, because a document asserting
  two triggers is a worse failure than one asserting none.
- **An `Amendment N` claim about another RFC is checked against that RFC's own headings.** A
  handoff claimed a fourth amendment to an RFC carrying two, and the wrong figure reached the RFC
  index and an accepted RFC's approval paragraph before a person caught it. The check reads
  ordinals only; it cannot compare a summary against the argument it summarizes.
- **An index row must sit in the table its own link names.** This defect occurred while RFC 075
  was being accepted: its row moved out of the proposed table into the done table rather than the
  accepted one, and every gate passed at exit 0.
- **Semantic Versioning's own patch and initial-development clauses are quoted verbatim in
  `docs/src/development.md`, scoping included.** §6's `MUST` applies to `x > 0`; this project is
  `0.y.z`, so it was never binding here. That question was answered from memory three times and
  wrong each time, and the first correction then overstated it as a rule violation. The quotation
  exists so the next reader meets the scoping instead of recalling it.
- **The adversarial conformance suite's five known failures are now part of `cargo xtask check`,
  not left for someone to remember to run the suite by hand.** The suite fails at the five
  smallest angles in a nearly-parallel constraint family, a conditioning limit of the geometry,
  disclosed in the device user guide without a count. The gate now pins the exact set of
  `(fixture, category)` pairs this produces and refuses either direction of drift — a new failure,
  or one of the pinned pairs unexpectedly passing — printing `PASS (5 pinned expected failures)`
  rather than a bare `PASS` that would read as "the adversarial geometry works." Nothing under
  `crates/` changed: the kernels, the fixtures, and the tolerances are exactly as they were.
  `cargo xtask conformance --suite adversarial`, which the corpus README already instructs the
  architect to run directly, still exits non-zero on exactly the same failures and now names which
  of them are these five pinned expected ones and which are not — its verdict is unchanged.

## [0.32.2] — 2026-12-22 — The claims this repository made about itself

**Release status:** released (tagged 2026-12-22, distributed 2026-12-22); not published to crates.io

**No crate source changed in this version.** `crates/` is unchanged from `0.32.1`, every line of
it. Nothing a user can call, type or link against is different, and no bug in the library or the
binary is fixed here. Everything below is a correction to what this repository states about
itself, or to a check that holds one of those statements — which is why the number is a patch.
Whether this version was published to crates.io at all is recorded by this entry's release status
line in `CHANGELOG.md`, which the generated release page deliberately does not carry.

- **The release page stops publishing a digest of a file nobody has.** It used to also state the
  SHA-256 of the gate's own compressed archive, which is never attached to the release and
  reproduces a different value on every machine that builds it — measured on `0.32.1`'s own page
  against a local rendering of the same tag, the two disagreed, and neither named anything a
  reader could fetch. The uncompressed-tar anchor and the command that reproduces it, which RFC
  056 §S3 actually requires, are unchanged.
- **Two installable versions had no entry, and one entry named a version that never shipped.**
  `0.7.2` and `0.8.0` are both on crates.io today, and this file's own first sentence says every
  notable change is recorded here; it was false for both. Their content was not lost — it had
  been filed under `0.9.0`'s entry by version instead of under its own — so the new `## [0.8.0]`
  and `## [0.7.2]` headings are written where the file already had their prose, not re-described.
  The mirror defect is `0.10.2`, an entry for a version that was never tagged or published; it now
  carries `**Release status:** withdrawn candidate`, one of the three values the gate already
  accepts.
- **All 34 of the changelog's version links were dead, and a gate now holds them.** Every
  `[<version>]:` definition pointed at `releases/tag/v<version>`, and no tag in this repository
  carries a `v` prefix, so every one 404'd. All 34 now point at the un-prefixed form the tags
  actually use, and every heading from `0.20.0` to `0.32.1` but `0.20.1` gained the definition it
  never had. The new check asserts the three things that broke: every heading has exactly one
  definition and the reverse, every definition's URL is exactly right, and every linked version
  is a real tag — except `unreleased` and `withdrawn candidate` entries, neither of which may be
  linked at all. That exception was widened by measurement, not assumption: `0.20.1` is
  `withdrawn candidate` and *is* a local tag, yet its own GitHub release page 404s, so `git tag`
  alone does not decide whether a withdrawn candidate is linkable, and the check does not ask it
  to. A duplicate definition for one version used to collapse silently to the last one seen,
  while `mdbook` (via CommonMark) renders the first; the check now reads the first and reports
  the duplicate instead of hiding it.
- **`docs/src/specifications.md` now says what a version number meant before 2026-12-19.** The
  correction to the patch test — recorded in `docs/src/development.md`, maintainer-facing — never
  reached the one document a user actually reads the release table from. A new paragraph beneath
  that table names `0.31.1`, `0.21.1` and `0.6.3` as the clearest cases, states plainly that
  nothing is yanked or withdrawn, and is itself gated: the paragraph and its three version numbers
  are now asserted, beside the crates.io paragraph's own clause.
- **A line number cited into a prose document now fails a gate.** §4 of
  `docs/src/documentation-convention.md` has long required a citation to name a section or a
  symbol, and the same document's claim table recorded the rule as review-only rather than
  enforced — while this repository went on breaking it, including a deferral-register row pointing
  seventy lines away from the decision it cited. RFC 074 makes it a check over the documents a
  reader is actually pointed at: the book, the specifications beside it, the README, the roadmap,
  the deferral register, the destination sequence, the accepted RFCs and the unreleased entry of
  this file.
  Records are deliberately out of scope — a handoff, a finished RFC or a released entry states
  what was read when it was written, and editing one to keep a citation fresh would falsify the
  record. Nine citations were re-anchored to sections and symbols; five uses that must keep a line
  number — one counter-example, two that reproduce what a gate prints, two kept as the record of a
  correction — are named in a registry with a written reason each, so a permitted line number is a
  decision on the record rather than an oversight. One of the nine was never right rather than
  merely stale: the register's own preamble quoted a sentence that the commit creating the
  register deleted in that same commit. Two more were in RFC 074 itself, which was accepted before
  anyone ran the check it specifies against its own text; its Amendment 1 says so.

- **`D11` is retired from the deferral register, not re-measured.** Its closure check,
  `awk 'NR==166 {print length($0)}' docs/src/development.md`, pinned a line this cycle's own
  edit moved to `:176`, text unchanged at 87 characters, so the command would have read as
  closed. The premise did not survive either: the row called 87 characters a deviation from an
  *"80-character prose convention"* that a repo-wide search finds nowhere but in the row itself,
  while the same file carries over 250 prose lines above 80, one of them 108. Rule 6 deletes a
  retired row rather than striking it and names the closing release here.

## [0.32.1] — 2026-12-21 — The checks that did not check what they claimed

**Release status:** released (tagged 2026-12-21, distributed 2026-12-21); published to crates.io

**Published artifact identity.** RFC 066 S1. Two SHA-256 digests per published crate, measured
on 2026-12-21 from a detached worktree at this tag, packaged with cargo 1.100.1: the package
digest (the `.crate` file a `cargo install` or registry download receives) and the content digest
(the manifest of `sha256  path` lines over every extracted file, sorted bytewise by path, with
the `<name>-<version>/` root prefix stripped). Each package digest below was also compared,
before this block was written, against the sparse index's own `cksum` for the version it names —
six comparisons, six matches, `yanked=false` on all six. A reader verifies these against a
downloaded `.crate` with no clone and no tag, as `docs/src/verification.md` documents.

| crate | package SHA-256 | content SHA-256 |
| --- | --- | --- |
| `loeres` | `e2df44b65a0aa9f586047b64fd6700eb40655d79d3b2b2b739291468ed1879f5` | `10a93ab00d1e6699252e4f5dd47bf95f7552b431a2cda9c7d55714b2381e8461` |
| `loeres-backend-static` | `d5754a9acfc196d7961b2d7a0f188c1d2865ceea3d23f75c32bce47a519ed34d` | `e9848cc9073319fe3e455e2bac00356184b9da29b712aa881a2a7b9e1c861a1d` |
| `loeres-backend-std` | `bf525a21d2c740c7d6b3040597d80419e28f937b663413c118072187bc091656` | `60aca3d152d56a357a8d142a2bfcbdae8cb955661cdd076b3645cdc2c01d4ce6` |
| `loeres-device` | `26480bbc0b6ae48703d727a6d5c2f95c2fda5cde8388441be742ce717a02bfd5` | `8ab379616a54a3440081a552d80c3b64555a3d088f22d45249588bb8f49a2b52` |
| `loeres-cluster` | `fba3d225b21eb720b5b35d213141661c094513c71c44abad6bec08701eaff71a` | `1f9edb355e860b9a972fc000383a227566b8288c071798e5adadda082c49319a` |
| `loeres-cli` | `be053bdc03064c2197c2445c3feda8122ab730a1aeb3c190a417afab5334f381` | `98ba3e35340c7154df8cefae0a2f0ac238f8e879d1484084970e01adef20c1d6` |

**A check that reports on the wrong thing is worse than no check, because its silence is read as
evidence.** Four of them are repaired here. Nothing a user can type behaves differently: no public
API, no printed output and no exit status moves, which is what makes this a patch. What moves is
what this project's own machinery can truthfully say about itself — and `0.32.0` is what the gap
cost. It was tagged while its own `CHANGELOG.md` heading still read `unreleased`, and the release
page is rendered from the tagged tree, so the page published that word as the title of a shipped
release. **One tag in sixty-four.**

- **The release gate now reads the heading's date, which nothing read before.** The only heading
  assertion the gate had counted headings without reading what one said. It now also requires the
  heading's date field to be shaped `YYYY-MM-DD` before a real tag is cut, so `unreleased`, `TBD`
  and every other placeholder are refused alike, with no special case carved out for the one
  spelling that has already gone out. It stays silent on a developer's dry run, where an entry
  under development correctly says `unreleased`.
- **The closed-pipe behaviour is pinned by a test that cannot pass by doing nothing.** Both tests
  covering `loeres FILE | head` accepted exit `0` — the status of a solve whose pipe never broke —
  so either could pass without the pipe having broken at all. A new unit test now drives the
  report renderer against a writer that always fails and asserts that the error is propagated
  rather than panicked on, which is the defect `0.32.0` fixed and no test was holding. Of the two
  integration arms, the one whose premise was a race measured failing 1 run in 3 is gone; the one
  that breaks a real OS pipe after a byte has already been read through keeps its place, because a
  fabricated writer assumes what a real pipe proves.
- **A deferral's closure check now reads the definition it is about.** `D6` cited a file that only
  imports the constant deciding the behaviour, and its closure check counted references inside
  that importer — so deleting the definition would have left the row reading exactly as before.
  Both now name `crates/loeres-cli/src/contract.rs` and count the constant's own members. The
  deferral itself is untouched and still open.
- **`published-identity` names the version whose digests it compared.** Every failing branch of
  the registry comparison already named it; the branch that succeeds did not, so a reader could
  not tell a confirmation about this release from one about any other.

**One date corrected.** `docs/src/specifications.md` said `0.32.0` was published on 2026-12-19. It
was published on 2026-12-20 JST, 88 seconds after it was distributed, as that document's own
release table and `CHANGELOG.md`'s identity block for the same release both already said. No gate
reads that date; a gate that would is recorded as a candidate rather than written here, because
new release machinery is not a patch-release change.

## [0.32.0] — 2026-12-20 — One report, and the promises the book stopped making

**Release status:** released (tagged 2026-12-20, distributed 2026-12-20); published to crates.io

**Published artifact identity.** RFC 066 S1. Two SHA-256 digests per published crate, measured
on 2026-12-20 from a detached worktree at this tag, packaged with cargo 1.100.1: the package
digest (the `.crate` file a `cargo install` or registry download receives) and the content digest
(the manifest of `sha256  path` lines over every extracted file, sorted bytewise by path, with
the `<name>-<version>/` root prefix stripped). Each package digest below was also compared,
before this block was written, against the sparse index's own `cksum` for the version it names —
six comparisons, six matches, `yanked=false` on all six. A reader verifies these against a
downloaded `.crate` with no clone and no tag, as `docs/src/verification.md` documents.

| crate | package SHA-256 | content SHA-256 |
| --- | --- | --- |
| `loeres` | `2ce16b8d418e710119c0e8939a412eadce8a00bf2571f44b6cee57b69e2e5162` | `a90c6a588fd332d4e679854665eefe44f81fe48217744ed3c6a08f496844e2f2` |
| `loeres-backend-static` | `2fa3c6c8c3b01c3891de70b801b2fc43403469d4803a3a1cee123e68eb057be1` | `2ae23b136b30aa27eb68f80934805534d77f8649692c0dcb5fda09cd4405ffa7` |
| `loeres-backend-std` | `68c9c331f11d592e8cf26644288e7f782758fc73672dcca6bf3d894fee074fc6` | `81266808168f9337d5b48169bfb176d142a8eae149688b21b83c95498db3d5b9` |
| `loeres-device` | `4667b6d6ed88cb0c846b0acfab1b15e7120643ef1ddf7df50fef32687bbdc29b` | `a2787e0ef14db62a15aa9873cb165df60d1905a427368ece3557c4d55e8f6d52` |
| `loeres-cluster` | `9e22ed97966d7a1b9c117ec89bd9afb359dfd281dbde432020f5c628d2419519` | `5508ca1ed8b31942f68d6083e48087f1473c4c7821449eada17760efa5eed545` |
| `loeres-cli` | `73a2189f066de7d5c29954bb844b4e2e234cf4f72d4ff46a53b0201a172a7d6f` | `f59c3389f4cae441081a71dcdf7c9d667505aa72c73091ee01a085c70bb871e2` |

**This door printed numbers seven different ways and promised an output format that was never
planned.** Both are fixed, and the second is the more important: `docs/src/cli.md` said *"There is
no machine-readable output yet."* That `yet` was a commitment with no date, no condition and no
owner, in the document users actually read, while every other deferral this project carries is
controlled from a register with a gate. The register now carries this one too, and the chapter
says what is true instead of what might happen.

- **One rule decides how every number in the report is printed.** Seven report sites each chose
  their own format, so the same magnitude could appear as `0.001` in one line and `1e-3` in
  another. The rule is now single: plain for `0` and for any magnitude in `1e-4 ..= 1e6`,
  scientific outside it, whatever the field. Indices are unaffected. A script that read these
  lines saw an inconsistency that depended on which line it was reading; it no longer does.
- **An infeasible problem can now say so, without a status that claims to prove it.** The kernel
  already computed a heuristic sign that a problem may have no feasible point, and the door threw
  it away. The door now prints it — but only when the kernel finds something, never as its own
  negation, because the signal is wrong in both directions: it misses most weakly infeasible
  systems and can fire on a feasible one. There is still no `Infeasible` status and no proof of
  infeasibility either way; `SolveStatus` is unchanged.
- **The book no longer tells you to verify a download that does not exist.** `docs/src/
  verification.md` told a reader to hash `loeres-vX.Y.Z.tar.gz`. No release attaches one — that
  has been a deliberate anti-goal since `0.25.1`, because a channel without verifiable artifact
  identity is worse than no channel. The chapter now gives the command that reproduces the
  published anchor from the tag, and says plainly that no source archive is attached.
- **The door survives a reader that stops listening.** `loeres FILE | head` closes the pipe
  mid-write, and the door panicked, exiting `101` — a status outside its own documented set. It
  now reports `5`, the operational status, for every outcome including a refusal whose message
  cannot be delivered. The tests assert that the exit status stays inside the documented set, which
  is what the panic broke; they deliberately do not assert which member, because that depends on a
  race this project will not pretend to control.
- **The chapter no longer promises a machine-readable rendering.** The format the door prints is
  specified in the chapter and now asserted by a gate. A second format is not planned; the
  condition that would reopen the question is recorded in the deferral register, and it is a user
  asking for one and naming what they parse today.

**Internal, with no change a user can observe.** The door now builds one structured report and
renders it, instead of computing inside each `writeln!` — byte-for-byte identical output,
asserted. Four governance gates were repaired: the deferral register's cycle key can no longer
attest to a cycle that has ended, the RFC amendment check now covers `accepted/` RFCs as RFC 025's
own title always implied, the gate table in the verification chapter is asserted against the
runner rather than maintained by hand, and a failing `review-evidence` run now names what failed
instead of reporting only a count of findings it had already called non-blocking.

## [0.31.1] — 2026-12-19 — A refusal that names what is wrong

**Release status:** released (tagged 2026-12-19, distributed 2026-12-19); published to crates.io

**A claim this book made about one of its own gates was false, and the deferral that carried the
question is retired rather than renewed.** `docs/src/verification.md` said `check-public-api`
asserts *"the public surface matches its recorded shape."* There is no recorded shape. The gate is
a source-level token scan: eleven forbidden tokens and `dyn AsCoreReport` in the public signatures
of the three edge crates, two forbidden `SolverError` taxonomy tokens in `crates/loeres/src/
error.rs`, seven runtime-leak tokens in `loeres-cluster`, and no empty public module in any
published crate. A public item added or removed without one of those tokens passes all 21 gates.

- **A refusal now names which of eight conditions caused it, and naming one cannot change what the
  kernel already refused (RFC 072 S1).** `loeres: refused: invalid_input` was one byte-identical
  line for eleven files and eight different reasons, all in
  `crates/loeres-cluster/src/solve/constrained.rs`: `max_iterations == 0`,
  `projection_max_sweeps == 0`, a non-positive `tolerance`, a non-positive `projection_tolerance`,
  a non-positive `step_scale` read from `[config]`, a `step_scale` positive but too large for the
  problem's own curvature (RFC 032), crossed bounds, and an all-zero `constraint_matrix` row. A
  script reading stderr now sees one of eight new sentences instead of that one line, for exactly
  these eleven files. The diagnosis runs strictly after the refusal is decided and returns only
  text, never a different error, so no exit status moves: every file RFC 071 §1 and the
  singular-but-PSD accept case already covered keeps its `0.31.0` status, and all eleven of these
  still exit `3`. The all-zero-objective detail string, which shipped before this slice but was
  never checked against the chapter, is now checked the same way as the eight new ones, and the
  chapter now states, for each of the five `[config]` keys that carries one, the range this door
  actually enforces rather than a necessary condition presented as if it were sufficient (an
  earlier draft of this paragraph said three keys and that positivity was `step_scale`'s whole
  range; architect review 182 measured both false before anything shipped).
- **Three more codes a file can drive this door's kernel to are now diagnosed too (RFC 072 S2).**
  `non_finite_input`, `invalid_dimension` and `overflow` were, like `invalid_input` before S1, one
  byte-identical line regardless of which kernel check produced them. Six more sentences cover all
  of it: a non-finite value, named by the key the file actually wrote and its index — never
  `linear` for a reader who wrote `quadratic_diag`, and never `quadratic` for one who wrote
  `quadratic_diag` either; zero variables; and, measured at architect review 183 and restated by
  `## 0.4 Amendment 3`, three distinct overflow origins (`quadratic`'s own curvature bound, the
  step this door would suggest from it, and a `constraint_matrix` row's squared norm), each a file
  whose every value is finite, refused as though it were not. The strongest instance —
  `quadratic_diag = [1e200]`, `center = [1e200]` — printed `non_finite_input` with no detail at all
  on `0.31.0`, even though nothing in that file is non-finite; it now names the derived term that
  overflowed instead. No status moves: the eleven RFC 071/S1 files and eight regression files keep
  their `0.31.0` statuses, measured through the rebuilt binary.
- **A fifth code a file can drive this door's kernel to is now diagnosed too (RFC 072 `## 0.5
  Amendment 4`).** `numerical_domain` is reached when every value in a file, and everything this
  door derives from it, is finite, but a value computed **during** the solve is not — measured
  from three file shapes: `quadratic = [1e308]` inside a small box; a wide box with a large linear
  term; and the sugar form. Nine sites in `crates/loeres-cluster/src/solve/constrained.rs` produce
  it, every one an in-loop finiteness guard. Any of the nine would have printed `loeres: refused
  (an unrepresentable precision): numerical_domain` with nothing after it on `0.31.0`, which had no
  arm for the code at all; one sentence now covers all
  nine, with no second clause — the iteration state that overflowed is gone by the time the
  refusal prints, so there is no index or value left to name.
- **The row now states what the gate asserts, and the chapter states the non-claim beside it.** No
  gate records which symbols a published crate exposes; catching such a change is architecture
  review's work, and this project does not claim otherwise. The mechanism that would hold the
  stronger claim needs a nightly toolchain beside the pinned stable channel — measured 2026-12-15,
  `cargo rustdoc -p loeres -- -Z unstable-options --output-format json` exits **101** on
  `rustc 1.100.1`.
- **The same table listed 19 of the 21 gates the aggregate runs.** `workflow-files-required` and
  `bench-baseline` had no row, so a reader counting `cargo xtask check`'s summary lines against the
  book found two it did not explain. Both now have rows, the table is in the runner's order, and
  the preamble states the count. Measured after the edit: the table's gate names and
  `release_gate.rs`'s list are equal as ordered sequences.
- **Deferral `D16` is retired by this release**, under the register's rule 6, which deletes a
  retired row rather than striking it through. Its question — whether a gate should record a
  published crate's symbols — was answered on 2026-12-15 by deciding not to make the claim. The
  register's §6 records the non-claim where the rows used to point.
- **One stale count in the gate's own source**: `xtask/src/checks/public_api.rs:14` described
  `PUBLISHED_SRC` as *"All five published crates"* while the list holds six.

**Published artifact identity.** RFC 066 S1. Two SHA-256 digests per published crate, measured on
2026-12-19 from a detached worktree at this tag, packaged with cargo 1.100.1: the package digest
(the `.crate` file a `cargo install` or registry download receives) and the content digest (the
manifest of `sha256  path` lines over every extracted file, sorted bytewise by path, with the
`<name>-<version>/` root prefix stripped). Each package digest below was also compared, before
this block was written, against the sparse index's own `cksum` for the version it names — six
comparisons, six matches, `yanked=false` on all six. A reader verifies these against a downloaded
`.crate` with no clone and no tag, as `docs/src/verification.md` documents.

| crate | package SHA-256 | content SHA-256 |
| --- | --- | --- |
| `loeres` | `8adc7451c38dd9be5fdae63f435392baa9d221c4dde8b897b981a207f14b6263` | `48e27498fb16d5d64f1ef8b17bdee47987dac854eb5feeca5393e999bbd6e846` |
| `loeres-backend-static` | `8153f4a7f78d187aa7ecbefbdaf016d037cfe798ae8cce30afe1f6e73a7052e9` | `756e84d2b88d0f435d9c2944ab78923e2c8f791f4a57bca81cda40f80d707a26` |
| `loeres-backend-std` | `e35f3f02eabc1b6854ba5b3451dcb7732572b374e2e7e4a92b2823aa22c8d1ba` | `8ca0774b5c9d2b50915eecf9a41aaf6cce8c5bc3c2a6ac1d25b9bef68dfe2c56` |
| `loeres-device` | `0e5255d8b89da092cbb0e99f816efd7ce658684f33a3ce1496e4ba33dc029223` | `62d71f357934cc35a9114c67ea0ddac36df7e199123bd7abd349395a106faa77` |
| `loeres-cluster` | `a28b3348ef74bd413454da07b9eac2997b6ce1a513b2c23aaa97601502c2871a` | `707e53c55b07a1b82ea0b23a0cffd307219137678d35702fe21773089d95b879` |
| `loeres-cli` | `8c150b4ae3284192cc764c52ab146a796c044ee54bccb66c8e553f505cb99a1f` | `679698a4ce84a3826aec705d75f6d78e1d4e742b6fb6c6d0faad240ff20abc0f` |

## [0.31.0] — 2026-12-15 — A door that refuses what it cannot solve

**Release status:** released (tagged 2026-12-15, distributed 2026-12-15); published to crates.io

**This entry now reaches a user, and the measurement that said otherwise is superseded.** Until
2026-12-15 the entry opened with a **zero**: `git diff --name-only ab85e6d..HEAD -- crates/ docs/
README.md` returned nothing, so there was no release to cut. **RFC 071 S1 and S2 ended that.**
Measured 2026-12-15 against the `0.30.2` tag: `crates/` carries the door's two new precondition
checks, two new refusal detail strings and one corrected API-documentation figure, and `docs/` and
the root `README.md` carry the statements that describe them. The earlier paragraph is kept out of
this entry rather than struck through, because what it measured — a cycle whose every line was
`rfcs/`, `xtask/`, one workflow and this changelog — stopped being this cycle's shape the moment
S1 landed.

**This is a minor, and the reason is a break rather than a size.** `docs/src/development.md` makes
the test narrow: a slice that **adds functionality a caller can call** or **breaks a caller** bumps
the minor. A script that reads exit `0` from a file whose `quadratic` is outside the class now
reads exit **`3`**. That is a break, so the first slice carrying it took `0.31.0`, and the bump
rode in its own commit — four gated places, eight lockfiles, seven apex `This tree` fields.

**The `0.30.3` placeholder is retired, and this entry is published as `0.31.0`.** Authorized
2026-12-14 at `rfcs/handoffs/release-0.31.0/scope-and-decision-points.md` §8 decision 3. **The cut
condition this entry carried until 2026-12-14 — the first commit after `ab85e6d` touching
`crates/`, `docs/` or the root `README.md` — is superseded by that decision and gates nothing**,
which is said here rather than left for a reader to infer from a condition the same decision
authorized a commit to fire.

What the tree has gained, for the record:

- **The door refuses a problem whose `quadratic` it cannot solve (RFC 071 S1).** Between the
  dimension check and the step-scale choice it now calls `require_symmetric` and
  `require_positive_semidefinite` — in that order, which `require_positive_semidefinite`'s own
  contract forces, since `LDLᵗ` over an asymmetric matrix is meaningless. A file outside the class
  is refused with **exit `3`** and a detail naming what is wrong; the symmetry refusal also names
  the first `(row, col)` whose entries disagree, because a flat row-major array is not something a
  person can eyeball. **No new error variant, no new exit status, no new public type, and no new
  row in the chapter's exit-status table** — `UnsupportedProblemStructure` and status `3` already
  existed and were already documented. **If you read exit `0` from such a file in a script, you now
  read `3`**: that break is why this release is a minor. A singular but positive semidefinite
  `quadratic` is still accepted and solved — the class RFC 061 exists to admit, and the half of the
  proof that matters, verified through the compiled binary rather than the corpus.
- **Both refusal sentences were wrong when first written, and were corrected before anything
  shipped (architect reviews 180 and 181).** The first draft told a reader their `quadratic` was
  *indefinite* — false for a negative definite one, which this same check also refuses and which is
  what flipping every diagonal sign produces — and that an indefinite problem *has no minimum*,
  which is false for every file that can reach the refusal: the door rejects non-finite bounds, so
  the feasible set is always compact and the minimum is always attained. What this solver cannot do
  is find it. Both sentences now name the predicate actually tested and say what goes wrong: a
  solve outside the class can stop at a point that is not a minimum **and report it as solved**.
  Neither uses a word the chapter does not define. Recorded because a refusal is the product here,
  not a side effect of it — the sentence is what a stranger gets instead of an answer.
- **A claim RFC 071 made about this project's own gate was false, and the cut is where it was
  caught.** Its §6.1 said the `Governing scoping` field *"as written moves nothing"* — meaning the
  six-RFC coverage pin. It moved it: the first action of the cut, the `git mv` into `rfcs/done/`,
  took `examined` from `6` to `7` and failed the pin's test. The cause is that the field **did**
  contain both of the tokens the detector looks for — inside the sentence explaining that it
  deliberately contained neither, since the extractor reads every line up to the first blank one
  and a citation field is no place for a paragraph of rationale. The decision itself never
  changed; what was wrong was a statement about a detector's behaviour, asserted over this
  project's own text without running the detector that was sitting right there. The field now
  carries the citation alone, §6.1 carries the explanation and the measurement, and the cut plan's
  §7.1 is why the test ran before `cargo xtask check` rather than after.
- **The step the door picks now rests on a precondition it established rather than assumed.**
  `suggested_step_scale`'s bound `1/U ∈ (0, 2/λ_max)` is proved for symmetric positive semidefinite
  `Q` (RFC 064 §3.2), and the new checks run before it.
- **RFC 047 §2.2 states the obligation for every front door, not only this one (Amendment 3).** The
  library's default is unchanged — *"neither checked by default"* stays exactly as Amendment 2 left
  it — because a door is not a default: its audience has no place to make the request §2.2 offers.
  The amendment landed in S1's own commit, so no window opened in either direction.

- **The door does not check the preconditions the library owns, and nothing had measured it.**
  RFC 047 §2.2 is normative for every front door and requires `Q` symmetric and positive
  semidefinite, *"each checkable on request"*; the door offers no request — nine problem keys, five
  config keys, two flags, none of them validation. Measured with the release binary built from
  `2613723`: a symmetric indefinite `Q` returns `status = 0 (solved)` at a saddle; the same file
  with a different `initial` returns a point one unit lower, also *solved*; one minus sign in
  `quadratic_diag` makes the objective unbounded below in that coordinate and the door reports that
  coordinate's **maximum** as solved; an asymmetric `Q` is answered rather than refused.
  `require_symmetric` and `require_positive_semidefinite` have **zero** production callers anywhere
  in the tree — their only non-test caller is this project's own conformance gate — so the checks
  run when *we* examine the corpus and never when a user runs the binary. Measured at the `0.28.0`,
  `0.29.1` and `0.30.2` tags: the gap is as old as the door. **Closed in this release, not
  disclosed.** An interim disclosure was added to `docs/src/cli.md` §6 and
  `crates/loeres-cli/README.md` on 2026-12-14, for the days between measuring the defect and
  refusing it; RFC 071 S1 removed both, because prose saying the door does not check, left beside a
  door that does, is a false claim in the one chapter a stranger reads.
- **RFC 071 was written this cycle, and writing it found a false claim in a published crate's API
  documentation.** `crates/loeres/src/access/matrix.rs:159` describes
  `require_positive_semidefinite` as *"`O(n²)` `LDLᵗ`"*; its body is `for k` containing `for i`
  containing `for j`, which is **`O(n³)`** time — `n*n` is its *space*. The figure was carried from
  the sibling line `:100`, where `O(n²)` is correct because `require_symmetric`'s body is a double
  loop. It renders into the API reference a library caller reads when deciding whether the check is
  affordable, and it understates the cost by a factor of `n`. Scheduled as that RFC's **S2**, not
  fixed in passing: a false claim in a published crate's documentation is what property **B**
  exists for, and it earns a line of its own rather than a sentence inside someone else's slice.
  The complexity is also why §7.2 declines to add a benchmark pin — a caller who reads the
  corrected figure can decide at their own `n`, which is where the decision belongs.
- **RFC 071's design is frozen (2026-12-14), and RFC 047 §2.2 gains an obligation it never
  stated.** The owner authorized **Amendment 3**: every front door establishes symmetry and
  positive semidefiniteness before it solves, and refuses a problem that fails either. The
  library's default is untouched — *"neither checked by default"* stays exactly as Amendment 2
  left it — because the amendment binds a **door**, whose audience has no place to make the
  request §2.2 offers. It is not a repair, which is why it was the owner's to authorize and not
  the architect's to make: Amendments 1 and 2 each struck a sentence that had gone false, while
  this one adds a constraint binding every door this project has not built yet. Its text is
  fixed verbatim at RFC 071 §7.3.1 and lands in **S1's own commit** — amending earlier would
  describe a door that does not check, and RFC 047 is the document whose own property **G**
  forbids a false present-tense claim; amending later would leave §2.2 silent about a door
  already refusing.
- **RFC 071 carries an amendment of its own, written hours after it froze.** §3's fourth
  assertion row required *"the three `psd-singular` fixtures still pass end to end"* against
  *"the real binary"* — and the binary cannot read those files: they are corpus fixtures, and
  the door refuses an unknown top-level key by design. The row named evidence that cannot be
  produced, and the only reading that could produce it — the conformance gate — cannot regress
  from a `loeres-cli`-only slice, so it was vacuous in a table whose third column exists to say
  why each row is not. Found while writing the implementation handoff, which is the step that
  would have transcribed it. Restated as a **door file** carrying `Q = [[1,1],[1,1]]`, the
  singular-but-PSD matrix the corpus already fixes and explains.
- **The scoping that found it also records why four previous cycles did not.** All four enumeration
  sources the previous scope ran read this project's governance about itself; none ran the product.
  A fifth source is now permanent: *run the product as a stranger would*. The previous page's
  claim that no additive work was queued is the architect's error, named as such.
- **The channel question is answered: no prebuilt binaries until someone asks.** Phase V is the only
  phase in `rfcs/destination-sequence.md` whose `Properties.` field names no property of RFC 047 §3;
  one ecosystem is already done well; the phase's own words name the *user's* trust root, which our
  own binaries would invert; and demand is zero. **D1's trigger becomes an `event:`** — a packager
  or a consumer asking — and RFC 070's S2 and S3 stay unauthorized.
- **`D4` is retired in `0.31.0` rather than carried a third time**, under register rule 6, which
  deletes a retired row instead of striking it through. Its item is recorded as a known weakness in
  `rfcs/destination-sequence.md`'s Phase IV paragraph. Two reasons, both measured: its trigger — *a
  third instance of a phase claim a gate cannot check* — can be met by nobody but a person noticing,
  and **the escalation rule meant to force the question does not fire**, because it derives the
  cycle from the newest `rfcs/handoffs/post-*-scope/` directory and so advances only when a release
  ships. A cycle that does not cut carries every row a third time with rule 5 silent.
- **`D16` is created**: no gate records which symbols a published crate exposes, forwarded as prose
  since `0.26.0` by RFC 058's A5.4 and now controlled with a `release:` trigger. Cited by a dated
  in-place amendment to the newest scope document, as rule 7 requires.
- **Three closure checks could not be decided by running them, and two of my replacements were wrong
  before they were measured.** `D9`'s check stated no value to compare against, so it could not
  fail; `D10`'s was written with `<sha>` and `<version>` placeholders and was **not runnable**;
  `D14`'s expectation was prose. The first replacements asserted `141` suffixed directories against
  a true `135`, and `36` published-version directories against a glob that returns `41` — the glob
  also catching four directories for `0.29.2`, a version never released. Both figures were written
  into a control document before the command was run, which is the error the `0.30.3` preamble was
  rewritten for two commits earlier. All three now read the **generator** rather than its output
  (`xtask/src/checks/release_gate/package.rs:260` and `:720`, and the phrase a yank entry would have
  to carry), because a figure counted over releases goes stale at the next one.
- **RFC 069 answers the binary-identity question** that RFC 047 §5 item 2 left undecided. A binary
  artifact has no release identity of its own: it inherits RFC 028's source anchor through a build
  whose every input is named — the triple of source anchor, exact `rustc` version and target
  triple, bound to a recorded digest, falsifiable by a stranger who rebuilds and compares.
  Measured before it was written: byte-identical across build paths, **not** identical across one
  `rustc` patch release, and at that point unmeasured across machines — which was the reason Phase V
  stayed deferred **as this bullet was written**. Three bullets below supersede it in order, and the
  last of them is the current state.
- **The deferral register's D1 and D2 were rewritten when their triggers fired.** A discharged
  trigger leaves a row controlled by nothing, so each was replaced rather than removed, and D1's
  closure check was replaced too: the old one read RFC 047 for a sentence that will always be there
  and so could never have closed the row.
- **One candidate was closed rather than deferred**, after a philosophy test reversed the
  architect's own twice-committed recommendation.
- **The cross-machine measurement RFC 069 §4 item 2 required was made, and it failed.** Holding the
  commit, the `rustc` version and the target triple fixed, a CI runner and a local host produced
  binaries eight bytes apart with different digests. The cause is identified: the binary carries the
  host's C toolchain version from the system CRT objects the linker pulls in, plus a build-id.
  **RFC 069's Amendment 1 corrects §1 accordingly** — the triple is necessary but not jointly
  sufficient, because the build environment reaches the bytes. Phase V is therefore blocked by a
  build recipe rather than by an open question, which is a narrower state than before, and §6's
  named risk — that this project cannot ship binaries — is **not** reached.
- **The remedy was then measured too, and it also failed.** A musl static build links its C runtime
  from rustup's own component rather than from the host, which was the architect's reason for
  expecting it to close Amendment 1's gap. Across machines it differs by **sixteen bytes**, and its
  `.comment` section is byte-identical everywhere — so nothing *written into* the binary varies and
  the cause is the **host linker's** layout. Linking with the toolchain's own `rust-lld` would close
  it, but `-C link-self-contained=+linker` is rejected on stable and this project pins
  `channel = "stable"`. **RFC 069's Amendment 2** records that the build environment is the C
  runtime *and the linker*, and states Phase V's blocker exactly: a reproducible binary needs the
  linker pinned, which on this channel only a pinned build container can do. Reviewed at architect
  review 176, which also records that the architect measured one component of that input and
  generalized to all of it.
- **A pinned-container build reproduces across machines, and that closes RFC 069 §6's named risk.**
  Built inside the official Rust image pinned by digest, the binary is byte-identical from a CI
  runner under `docker` and a development host under `podman` — `689da626…`, 1 476 320 bytes, with
  an identical `.comment`. The image names the compiler **and** the linker, which is the input the
  gnu and musl recipes each left host-supplied, and it also insulates the build from the runner's
  environment. **RFC 069's Amendment 3** records the result and corrects Amendment 2's cost
  statement: an existing official image pinned by digest means nobody builds and nobody hosts an
  image. Deferral register **D1's condition has fired** — Phase V is **unblocked, not done**: a gate
  binding identity to digest, a reader-findable place for the digest, and the decision to distribute
  at all all remain. Reviewed at architect review 177.
- **`rfcs/destination-sequence.md`'s Phase V was a four-line stub and is now a paragraph**, naming
  RFC 069 and recording the three measured recipes in order. `deferred` stays, for a different
  reason than before: the phase is no longer waiting on evidence but on work and on a decision. The
  same edit corrects **Phase VI**, which still described D2's *old* trigger — the first scope
  document after RFC 068 item A shipped, which fired and was discharged at that document's §4 — and
  now names D2's live `event:`. This is the defect class the deferral register's own preamble was
  written against: a note outliving the item it describes.
- **RFC 069 §4 item 1 is answered, and its stated trade-off is dissolved rather than decided.** The
  item asks whose toolchain is pinned and warns that pinning the repository's *"would change every
  contributor's build"*. The container pins only the release build's, by image digest, so
  `rust-toolchain.toml` keeps floating and no contributor is affected. Measured rather than assumed:
  the image resolves `1.100.1` with **no network at all**, and every toolchain download in the CI
  run belongs to a host step, not the container. The mechanism introduces one checkable hazard —
  the toolchain is named twice, by digest and by `RUSTUP_TOOLCHAIN`, and a bump to one without the
  other would look pinned and not be — which is recorded for item 3's gate to assert.
- **A gate could not express an amended Accepted RFC, and now can.** `parse_design_freeze` required
  an `accepted/` RFC's status to be exactly `Accepted (design frozen YYYY-MM-DD)`, while
  `unaccounted_amendments` required that same line to name every amendment ordinal; both could not
  hold, so RFC 069 could not be amended at all. The status line now admits a trailing clause.
  Reviewed at architect review 175, where the fix was proved on the real document rather than on a
  probe.
- **Three documents still asserted a superseded state, and the cause is appending over replacing.**
  A correction appended below a claim leaves the claim standing. In a *record* that is history and
  the later entry supersedes it; in an *index* or a *control* the cell is read as current state, so
  the stale half is simply false. Measured 2026-12-14: `rfcs/README.md`'s RFC 069 row said
  *"cross-machine unmeasured"* in the same cell that then summarized the amendment which measured
  it; the register's **D1** said *"item 2 is unmeasured"* four sentences before saying the blocker
  was removed; and this entry's first bullet gave a reason for Phase V's deferral that its own later
  bullets replace. Each is corrected in the form its document calls for — rewritten in the index and
  the register, marked as the then-state here. **No project-wide rule is claimed about the index
  naming amendments.** Measured: **18** of the **35** amended RFCs have an index cell that does not
  name every amendment, counting ranges and lists, and `rfcs/README.md` defines no Notes column — so
  RFC 069's cell is made internally consistent, not compliant with a convention that does not exist.
- **RFC 070 is drafted and proposed, and it finds that item 4 was never an open question.**
  RFC 069 §4 calls the place for a recorded binary digest *"an implementation question"*, but §1.1
  of the same RFC rejects a digest a reader *"could compare only against a number we publish"* — and
  a digest served by the channel that serves the binary has exactly that defect, since a channel
  able to substitute the artifact can substitute the number beside it. So the record goes in the
  released `CHANGELOG.md` entry, inside the artifact RFC 028's anchor covers. **The argument was
  measured, not assumed**, because this project has two artifacts whose digests are routinely
  confused: the anchored `git archive` tarball carries `CHANGELOG.md` and the published `.crate`
  does not. Item 3 is split by what each assertion can read — three tracked-bytes checks that can
  run in `check`, and the rebuild comparison, which needs a container and stays in the dispatch-only
  workflow. §2.2 states the limit rather than papering over it: no gate asserts *this binary is what
  that source becomes* from tracked bytes, which is weaker than RFC 066's position on source digests
  and is the debt RFC 069 §6 said this RFC inherits. **S2 and S3 may not land before the first
  release that distributes a binary**, because a shape check for a block no release carries examines
  nothing. **Not authorized**: §7 states what the owner is asked to decide, and §4 argues the only
  buildable-today slice against its own cost rather than assuming it is worth paying.
- **RFC 070 is authorized, and amended before any implementation on a measurement of its own
  target.** The owner authorized §1's decision on item 4 — the recorded binary digest lives in the
  released `CHANGELOG.md` entry, inside the artifact RFC 028's anchor covers — and **S1** on its
  own, with §4's cost on the record. §7.1 states exactly what S1 buys: the toolchain becomes named
  in **three** tracked places where it was named in two, so **no single-site edit can pass**; and
  what it does not buy, since no step in `check` runs a container and the image's contents are
  therefore not verified. **Amendment 1 widens S1 before the handoff**: §4 described the hazard as
  the toolchain being named *twice*, a figure carried forward from scope §13.6.1 without
  re-measuring the file. Measured — the literal `1.100.1` occurs **11** times in
  `.github/workflows/reproducibility.yml`, 3 in the container block and 8 host-side including the
  `dtolnay/rust-toolchain` pin the gnu and musl recipes run under, and the image digest occurs 3
  times as one distinct value with **0** tag-form references. Asserting `RUSTUP_TOOLCHAIN` alone
  would have left ten sites unasserted, and the gnu and musl blocks' recorded *failures* are claims
  about a particular `rustc`. S1 now covers every version literal and every image reference in that
  file. **S2 and S3 stay unauthorized**, gated on the channel decision.
- **RFC 070 S1 is implemented: the reproducibility workflow's pins now agree by assertion.**
  `doc-currency` reads `.github/workflows/reproducibility.yml` and requires every `rustc`-version
  literal at a named site to equal one recorded constant, every `rust@sha256:` reference to equal
  one recorded image, and any tag-form reference to be a finding on sight. No container is run and
  no image is pulled, so the guarantee is exactly that no edit leaving the file internally
  inconsistent can pass. The gate count stays **21** — this is an assertion inside `doc-currency`,
  not a twenty-second name — and the real run prints `11 rustc-version site(s) and 3
  image-reference site(s) agree with the recorded pins`, which is also what proves the check is
  called rather than merely written. Suite **942** passed, up from 935 by exactly seven, one per
  new test. Reviewed at architect review 178, **Go with one finding**: the five-anchor list is an
  absence claim — *no version literal appears outside these sites* — and nothing searches for a
  violation. The file holds 11 occurrences of the literal and the scan examines 11 sites, so the
  claim holds today; the tag-form test's own mutated input holds **12** while asserting 11, which
  is the drift made visible. One assertion in the existing real-file test closes it.
- **RFC 070 Amendment 2 voids the register row its own §6 promised.** The trigger §6 named — the
  recorded `rustc` version ceasing to be the one releases are built with — is a clock in disguise,
  because `rust-toolchain.toml` is deliberately unpinned and so the recorded version is superseded
  at every stable release, which is the shape RFC 068 §0.1 refuses. And nothing is deferred: the
  pin is a dated measurement, and after S1 the gate will not let one site move alone. **§6's
  premise had already been removed by this RFC's own §1** — RFC 069 §6's concern was that a pinned
  compiler withholds fixes, which is about `rust-toolchain.toml`, and item 1 is answered by *not*
  pinning it. The obligation outlived its premise, which is the near relative of the three stale
  claims corrected earlier this cycle.
- **Review 178's finding is closed: the anchor list's absence claim is now a measurement.** The
  real-file test asserts that the raw count of the recorded `rustc` version in
  `.github/workflows/reproducibility.yml` equals the number of anchored sites the scan examined, so
  a version literal sitting outside every anchor can no longer pass unseen. The two assertions are
  sound only together and that is deliberate: an unanchored occurrence raises the raw count alone,
  a disagreeing anchored site lowers it by one, and a file carrying both at once keeps the counts
  equal — which `findings.is_empty()`, directly above, catches. **The detector was proved to fire on
  the real gate rather than from the report**, because the implementer's own proof was a scratch
  test they then removed and a removed test cannot be verified: appending
  `# this recipe is pinned to 1.100.1` took the file from 11 occurrences to 12 and the test failed
  at real exit `101` with its own message, after which the file's SHA-256 was checked back against
  `git show HEAD:`'s. One limit is stated rather than filed — the assertion lives in the suite, not
  in `check`, which is inherent to the closure review 178 asked for, and `.github/workflows/ci.yml`
  runs both on every push. Reviewed at architect review 179, **Go**, no new finding.
- **A zero was measured from a base nobody stated, and the owner found it by instinct rather than by
  reading it.** The owner asked whether this cycle is really a patch. It is, and the version test is
  narrow and mechanical — but checking the question exposed that this entry's own *"zero changed
  files under `docs/`"* was false against the `0.30.2` tag, where the figure is **six**. All six are
  the post-release bump's currency fields and one release-history row, so the conclusion held while
  the measurement did not. Worse, the cut condition was stated as *"a commit touching `crates/`,
  `docs/` or the root `README.md`"* with no base, and the bump itself touches six files under
  `docs/` — so the condition had **already fired before the cycle's first slice** and gated nothing.
  Both are corrected in the preamble above, with `ab85e6d` named as the base and the command written
  beside the claim. The pattern is this cycle's fourth: a count restated as an invariant is still
  wrong if its base is left implicit, and a figure that needs intuition to catch was not doing its
  job.

**Published artifact identity.** RFC 066 S1. Two SHA-256 digests per published crate, measured on
2026-12-15 from a detached worktree at this tag, packaged with cargo 1.100.1: the package digest
(the `.crate` file a `cargo install` or registry download receives) and the content digest (the
manifest of `sha256  path` lines over every extracted file, sorted bytewise by path, with the
`<name>-<version>/` root prefix stripped). Each package digest below was also compared, before
this block was written, against the sparse index's own `cksum` for the version it names — six
comparisons, six matches, `yanked=false` on all six. A reader verifies these against a downloaded
`.crate` with no clone and no tag, as `docs/src/verification.md` documents.

| crate | package SHA-256 | content SHA-256 |
| --- | --- | --- |
| `loeres` | `55b2262fedb947a61a96fbf7e8969202921b93a2f1abae5459ddba9182a8f11e` | `84196e6f87324f554ebdabecaee5704b187b61bff452f7ab96073d4b7262d1a9` |
| `loeres-backend-static` | `9251291663b0a57c3b37904a6380dec95a23db87b6e1d86cd06e7ea9ed521188` | `64f58f7ddde9b2750e71e3a7d1277e807e9daca802c3ecd9e6d3d3376e1c29c1` |
| `loeres-backend-std` | `b54bfc3dcfede3b4d926fafa5cfb37bd89e319ebe893d1c78e6cf2b4b4c80efd` | `d8103eca7d2d06a672a1db32118d30c29a2cc81d11d80fb8fe09cd68a4ccf757` |
| `loeres-device` | `882a25106208a1dc8c284f42b188830c1955fd99beb7680b95517d76b1e7d65d` | `ef9737bd479013e81a67c86fff9cd14115487ea18105c74ae96c495b2bfd6825` |
| `loeres-cluster` | `a758331943830378b35eb66eac39910a14be9d13af8829399bc84ce4d33387d5` | `cf5e6c2dcaf52034ed0d1d1123e8ede616fafd049c061d104be1299a2ec2b77f` |
| `loeres-cli` | `2c03e8c374cd708f66f1e2df2efe16dae31169d4766e172c974466dab504563f` | `dc511f195414b7bff811387d2ed7f24804bcccf2463743430df39137034d21c4` |

## [0.30.2] — 2026-12-12 — What you can verify with nothing but a download

**Release status:** released (tagged 2026-12-12, distributed 2026-12-12); not published to crates.io

**`published-identity --against-registry` now runs from `main`, keyed on the published version,
not the workspace one.** RFC 068 S2. `run_against_registry()` read `workspace_version()`, which on
`main` is the *next* patch — so the command looked for an identity block that cannot exist there
and failed from every commit between releases. Measured before the change: real exit `1`,
`` `## [0.30.2]`'s entry carries no `**Published artifact identity.**` block to compare against ``.
It now resolves through `doc_currency::newest_published_version` (made `pub(crate)`, not
re-derived — one source for "published", not two), propagating that function's own findings and
failing closed when it names no published version at all. `run`/`--check`'s version resolution is
untouched: it repackages, so it still needs the tagged commit, and exactly one of the file's two
`workspace_version()` call sites changed. Measured after: real exit `0`, six lines, each naming its
crate and `yanked=false`. Two negative runs close the proof: an altered package digest gives real
exit `1` naming both the recorded and the registry value; a simulated `yanked=true` gives real exit
`1` naming the crate. `doc-currency`'s existing requirement that a released-and-published entry
carry exactly one identity block (`check_published_artifact_identity`) is what keeps this keying
from silently comparing a stale release while a newer, unblocked one ships with no block at all
(RFC 068 §13's stated risk).

**The comparison now fires on an event in this repository, never a clock.** RFC 068 S2 /
Amendment 1. A new workflow, `.github/workflows/published-identity.yml`, runs
`published-identity --against-registry` on `push` to `main` touching `CHANGELOG.md`, plus
`workflow_dispatch`. Derived rather than chosen: the comparison's outcome can change in exactly
three ways, and only one is an event this repository can watch — a recorded digest is added or
edited; the registry side cannot change for a version already published; a yank is an act only
this project's own owners perform, one RFC 066 §2.6 already places outside what we claim, so no
standing `yanked=false` claim exists anywhere for a clock to protect. No new trigger kind: three
workflows already use `push`/`branches: [main]`, and every workflow already carries
`workflow_dispatch`. An unreachable registry fails the job rather than skipping it, since the job
only ever runs when a recorded block changed and a skip would let that change land unverified.

**Both recorded digests now have a documented command a reader can run on their own download, with
no clone, no `xtask` and no tag.** RFC 068 S1. `docs/src/verification.md` told a reader that
`` `--check` re-derives and compares the two digests from a checkout of that release's tag ``,
which is false from every commit in the repository: the identity block is written by the
post-release commit, so no tag ever carries both itself and its own block, and the structural
reason is a fixed point stated plainly for the first time — both digests cover
`.cargo_vcs_info.json`, which is packaged *inside* the `.crate`, so writing the block into the
tagged commit would change that commit's own hash, which changes the sha1 every package embeds,
which changes the digests the block states. `--check` is removed from that chapter entirely and
documented instead in `docs/src/development.md`, with the window (a tree that is not any commit)
and this fixed point stated as the reason, replacing a sentence that blamed a dirty manifest
instead. The chapter now carries, for each digest, its audience and a fenced command: `sha256sum
loeres-X.Y.Z.crate` for the package digest's download form (alongside the existing sparse-index
`cksum` convenience, kept), and a four-line `tar`/`find`/`sha256sum` manifest pipeline for the
content digest, with `LC_ALL=C sort` stated as load-bearing — a locale collation produces a
different file order and a digest that looks like a false mismatch. Both fences are asserted:
`doc-currency` compares the chapter's copy against an `xtask` constant, following
`check_sparse_index_url_documented`'s precedent exactly — the constant is the source, the chapter
is the asserted copy. Three shipped `CHANGELOG.md` entries carrying the same false "from this same
tag" instruction — `0.30.1`'s, `0.30.0`'s, and `0.29.1`'s (written retroactively, false from the day
it was added) — are corrected in place and dated, replaced rather than deleted, so each still tells
a reader what to do and why the digits are believable.

**The corpus guard now asserts the command ran the corpus's own test target, not just that
something exited `0` with tests passing.** RFC 068 S3, closing architect review 169's R3. A
coordinated edit of both `docs/src/verification.md`'s device fenced line and
`crates/loeres-device/tests/conformance_smoke.rs`'s guard message to another *working*
`loeres-device` command, `cargo test -p loeres-device --lib`, satisfied the guard's existing two
assertions — real exit `0`, non-zero `passed` — while running 10 unrelated library tests and none
of the twenty device fixtures. `run_and_assert_corpus_command` now also asserts the command's
output names `cargo test`'s own "Running tests/conformance_smoke.rs" line — cargo's own text, not
a stable interface, so a future cargo change fails this loudly for no defect of ours, and the fix
is one string, not a second accepted shape. Measured directly (not transcribed): `cargo test -p
loeres-cluster --test conformance_smoke` and `cargo test -p loeres-device --features
owned-arrays --test conformance_smoke` each print that exact line; `cargo test -p loeres-device
--lib` prints `Running unittests src/lib.rs (...)` instead. With the fix, the drift mutation gives
real exit `1` naming the defect; without it (isolated via a scoped stash of only this file's
change), the same mutation gave real exit `0`.

**`ROADMAP.md`'s `## Current status` now answers the forward question by pointer, not by
restating a plan.** RFC 068 S4. The `## Next (approved 2026-09-12)` section held only finished
work, so it is renamed `## History`. `## Current status` now opens with a paragraph naming
`rfcs/destination-sequence.md` (the order the destination is approached) and
`rfcs/deferral-register.md` (everything currently deferred, with its trigger for coming back) by
pointer, rather than a hand-maintained forward plan that would duplicate both and drift from them
the way RFC 048 removed from seven other documents and RFC 053 found still present. Capability
claims already under `## Current status` are untouched. `doc-currency` asserts both links are
present — a positive, offline check that deliberately does not try to detect a heading that
promises a future it does not hold, since that would require reading intent (property G). Removing
either link from the gate's fence: real exit `1` naming the missing link; restored: real exit `0`.

**A stale deferral paragraph in `rfcs/handoffs/release-0.28.0/cut-plan.md` is replaced with a
pointer to what closed it.** RFC 068 S5. F23 recorded that `release_table_crates_io_paragraph`'s
version clause was a substring test a running paragraph of version mentions could satisfy
vacuously — a hazard `0.29.0` already fixed: `paragraph_states_newest_published` reads the
paragraph's lead as a prefix, not a substring, and
`paragraph_states_newest_published_is_not_satisfied_by_a_mention_elsewhere` is the dedicated
negative test naming the exact hazard this entry recorded. The paragraph is replaced, not
deleted, with a pointer naming the function and test that closed it, dated to this release.

**A deferral cannot survive a cycle without a person having re-read it.** RFC 068 S6.
`doc-currency` now finds the newest `rfcs/handoffs/post-*-scope/` directory, sorted by its own
version, and asserts it names every row of `rfcs/deferral-register.md`, each as its own bare
token (`D4`; architect review 170 N1 withdrew the range form `D5-D13`, below), and that each
row's `Confirmed` cell equals that document's own cycle — failing closed,
citing RFC 063's zero-files-walked-and-passed precedent, if no directory matches the naming
convention at all. Rule 1 of the register (no tracked document defers work by prose alone) is
deliberately **not** mechanized: that would need a gate reading deferral language, a phrase
blocklist, which property G exists to condemn. Running this check against the real tree found
`rfcs/handoffs/post-0.30.1-scope/scope-and-decision-points.md` — the only, and therefore newest,
scope document — naming none of D1, D2, D3, or D14. D1, D2, and D3 are real deferrals already
discussed in that document's §3.8/§3.9, predating the register; they are cited there now, dated.
**D14 is not cited anywhere in that document** — it was created by RFC 068 Amendment 1, after
that document was finalized, which never discusses yanking at all. Fabricating a citation would
rewrite history to pass a tool. `cargo xtask doc-currency` therefore reports one true, open
finding — that no scope document yet names D14 — rather than a fabricated clean pass; see the
review request for this slice.

Both proof branches verified separately, by construction (RFC 064 A1.2 precedent — a
strengthening condition implemented as the whole test can silently replace what it strengthens):
corrupting the just-added D1 citation gives real exit `1` additionally naming D1 as missing;
editing register row D1's `Confirmed` cell to a stale cycle gives real exit `1` naming both the
wrong and the correct cycle. Both restored; back to the single D14 finding each time.

**Architect review 170: No-Go on the cut, five findings with one common root cause.** Measured in
a detached worktree, never the project tree: `git diff -- xtask/` added **0** test functions
across every slice above, so every negative behaviour each one proved was a working-tree
mutation that leaves nothing behind — nobody could re-run it, and nothing stopped the next edit
from reopening it (N6). Three of the other four findings are exactly what one such test would
have caught before it shipped; each is now also a test in the suite, not only a mutation proof.

- **N1 — the range form let fourteen deferrals through on one token, unread.** One sentence,
  `Rows D1-D14 are all deferred.`, took `doc-currency` to real exit `0` with zero findings, D14
  included — measured over the document as it stood: 5 rows named individually, 8 resting only on
  a range, 1 nowhere. RFC 068 Amendment 2 withdraws the range form and narrows §7's claim to what
  the mechanism can actually hold: contact, by row, not reading. `scope_document_named_row_ids`
  now recognises bare `Dn` only — a hyphen stays part of a token's extent rather than becoming a
  separator, so `D1-D14` is one token that fails to parse and names nothing, rather than splitting
  into the two bare ids either side of it.
- **N2 — a cosmetic edit erased a row from both halves of the check.** Bolding `D14`'s id cell to
  `**D14**`, in a file whose other cells already use bold, took the row out of the citation
  requirement and the `Confirmed` check at once — real exit `0`, zero findings, including for the
  one open finding this release was disclosing. `deferral_register_rows` now strips `*`, `` ` ``
  and whitespace from the id cell before testing it.
- **N3 — withdrawn by the architect at review 171; it was not a defect.** The finding held that
  the corpus guard could not tell the two crates' corpora apart, since both name their corpus test
  file `tests/conformance_smoke.rs`. The `conformance` step alone indeed cannot: pointing the
  device guard's extracted command at `loeres-cluster`'s own invocation left
  `cargo xtask conformance` at real exit `0`, `PASS`. **But the gate was never fooled**, which the
  finding did not establish before asserting it. `doc-currency` ties the chapter's fence to the
  test file's guard message, so on the pre-fix tree `cargo xtask check` is real exit `1` for every
  shape of that edit: changing the guard message alone gives `DOC: docs/src/verification.md:201
  does not name ...`; changing the chapter's line alone gives `DOC: ... names no 'cargo test'
  command for loeres-device` (architect review 168 N8); and changing both consistently to the
  cluster command leaves no device command named at all, which is the same finding. The architect
  reported one gate step's result as the gate's. `run_and_assert_corpus_command` now also asserts
  the command's own `-p`/`--package` argument names the crate it is run for — **kept, as
  defence in depth rather than a fix**: the step now proves its own precondition instead of
  depending on a check in a different gate step, and eight unit tests exercise it.
- **N4 — this release's own entry would have broken the identity-block count at its own
  publication.** `0.30.2`'s entry quotes the marker inside a code span, to show the error message
  a reader used to get; `published_artifact_identity_blocks` counted that quotation as a second
  block. Simulating this release's publication gave real exit `1`, `` `## [0.30.2]`'s entry
  carries 2 `**Published artifact identity.**` blocks, not exactly one `` — the post-release commit
  of the very release whose S5 retires F23's "mention satisfies a count" note, failing on that
  same shape one function away. Only a marker that starts its own line now counts as a block.
- **N5 — the chapter named two assurances as one.** `sha256sum <download>` proves the bytes a
  reader has match the record; the sparse-index `cksum` proves the registry's own claim matches
  the record and says nothing about any file the reader has. A reader who ran only the second form
  could reasonably believe they had verified the file in front of them. Each form's paragraph in
  `docs/src/verification.md` now states what it establishes.

Every new check, parser and assertion this release adds now has a unit test asserting it fires on
the defect it exists for, in addition to the mutation proofs below — `git diff -- xtask/` against
this commit adds **25**. Four proof transitions, each mutation confirmed applied before the gate
ran and confirmed restored after: editing the chapter's device or cluster line alone, each real
exit `1` naming it; pointing the device guard's message at `loeres-cluster`'s own command, real
exit `1` naming the missing `-p loeres-device`; and the original `--features banana` probe, still
caught at real exit `1`. `cargo xtask check` real exit `0`, 21 summary lines, 2 near-miss
citations; `cargo test --workspace --all-features` real exit `0`, 18 `test result:` lines, **929**
passed, 0 failed; `fmt`, `clippy` and `check-public-api` each real exit `0`; property F empty.

**Architect review 172 held the cut: CI was red on the cut commit, on a colour-fragile match.**
`CORPUS_TEST_TARGET_LINE` searched captured output for the literal `Running
tests/conformance_smoke.rs`, and a GitHub Actions runner colourises a child's own output with
nothing in `.github/workflows/` requesting it — the real log read
`` \x1b[1m\x1b[92m     Running\x1b[0m tests/conformance_smoke.rs (…) ``, with an ANSI reset
between the two words, so the literal occurred **zero** times and `[conformance] FAIL` on a
corpus that had in fact passed 28/28. Two independent fixes, as the handoff's own split demands:
`run_cargo` now sets `CARGO_TERM_COLOR=never` on the spawned process's environment — never
appended to the command string, since `doc-currency` asserts the gate runs the chapter's command
byte for byte — and captured output is stripped of ANSI CSI escapes regardless, so a runner or a
future cargo that colourises anyway cannot reopen this. The stripping also runs inside
`corpus_command_findings` itself, so the function holds even called with output its caller did
not already clean. Measured on the cut commit before the fix: `CARGO_TERM_COLOR=always cargo
xtask conformance --suite smoke` real exit `1` (both the device and the cluster command's
findings, naming the uncoloured text they could not find); `CARGO_TERM_COLOR` unset, real exit
`0` — the defect was invisible locally and loud only under a runner's own colour. After the fix,
both give real exit `0`. A dedicated unit test feeds `corpus_command_findings` the exact coloured
bytes above, with its own assertion that the fixture still carries an escape byte — the same
discipline a mutation proof needs, applied to a fixture instead of a `sed`; reverting the fix
alone makes that one test fail and nothing else.

## [0.30.1] — 2026-12-12 — What you can finish checking yourself

**Release status:** released (tagged 2026-12-12, distributed 2026-12-12); published to crates.io

**The verification chapter stops overstating `CHANGELOG.md`'s invariant.** RFC 067 S1. It claimed
`CHANGELOG.md` was *"the only file this project never rewrites"* — false, measured twice: commit
`7768fa4` changed the `0.30.0` entry by 36 insertions and 7 deletions after the cut, and commit
`1169833` added `0.29.1`'s identity block after that release had already shipped and been
published. The chapter now states the invariant that actually holds: a released entry's heading,
date and body claims are fixed at the cut; its status line and identity block are completed once,
afterwards, because neither fact can exist before publication; and a body claim is corrected only
when a later event falsifies it, in place and dated. `doc-currency` already asserts the second of
the three (RFC 066 §2.4); the first and third are process claims, not artifact claims, and no gate
is added for them (RFC 047 property B covers artifact claims, and that gap is disclosed rather than
closed — `rfcs/handoffs/release-0.30.1/philosophy-test.md` §2).

**Publishing now asserts that what it published is the tag's bytes.** RFC 067 S2. A new
`--against-registry` mode on `cargo xtask published-identity` closes the link the previous release
left open: that the recorded **package** digest equals the registry's own `cksum` for the workspace
version, and that the version is not yanked. It fetches each crate's sparse-index entry
(`https://index.crates.io/<a>/<b>/<name>`, the two-character-pair layout every name in
`PUBLISHED_CRATES` is long enough to use) by shelling out to `curl` and reads the JSON response with
a hand-rolled field reader, not a new dependency — `grep -rn 'reqwest\|ureq' xtask/` stays empty, and
neither `xtask/Cargo.toml` nor `Cargo.lock` changed. It is a subcommand, not a gate: `cargo xtask
check` never calls it, and reaches no network either way. It runs in the same post-release window
`--check` already does — after the identity block is written, before the version bump — so the
release process gains a second assertion in its existing step rather than a new one.

**The verification chapter tells a reader how to check the registry, as a convenience, not the
authority.** RFC 067 S3. The recorded block plus S2's assertion are the authority; a reader's own
one-liner — `curl -s https://index.crates.io/lo/er/loeres | grep '"vers":"X.Y.Z"'` — reproduces
`published-identity --against-registry`'s own comparison for one crate rather than standing as the
only thing between a user and a wrong byte (RFC 046 §0's own rejection of that shape). A new
`doc-currency` clause asserts the fenced URL matches `published_identity::index_url`'s own output
for `loeres`, offline — the door chapter's shape, a constant and an asserted copy — so the command
cannot rot silently if crates.io changes the index layout; that change would fail here first, and
fail S2 loudly at publication. Run live against all six crates at `0.30.0`: six of six `cksum`
values matched the recorded package digests exactly.

**The conformance corpus now runs from inside the two published crates that can assert it.**
RFC 067 S4, Amendment 1 A1.2/A1.3. `conformance/smoke` stays the single source; `loeres-cluster`
and `loeres-device` each hold a byte-identical copy, under their own `tests/conformance/smoke`, of
exactly the fixtures their own group can assert — all 28 for `loeres-cluster`
(`cluster-reference-smoke`, with `trusted-cache-smoke`'s nine already inside it), the 20-file
`device-reference-smoke` subset for `loeres-device`. A new `published-metadata` clause asserts
byte equality between every packaged copy and its source, in both directions, so a copy cannot rot
into a second truth; it is wired into `cargo xtask check`, since the comparison is local and
touches no network. Each crate's own new integration test (`tests/conformance_smoke.rs`) reads its
copy and solves every fixture against that crate's own public API directly — no cross-backend
comparison, difficulty scoring, or RFC 016 identity check, which stay `xtask`'s own corpus runner's
job (RFC 067 §5: each carrying crate asserts the groups *it* can). `loeres-cluster`'s nine "cache"
fixtures exercise the real RFC 015 validation-evidence cache; `loeres-device` has no cache concept,
so its three carry as plain solves. `loeres-cluster` gains `toml` and `serde` as `[dev-dependencies]`
to parse the fixtures — both already workspace-shared and used elsewhere, so no new external crate
enters the graph. `loeres-device` also gains an unconditional `[dev-dependency]` on
`loeres-backend-static`, since its own constrained kernel is gated behind the `owned-arrays` feature
a caller may not have enabled. The two crates stay separate: `loeres-cluster` never depends on
`loeres-device`, not even as a dev-dependency (RFC 067 §5's forbidden design).

**Architect review 165 found three things this slice got wrong, all now closed.** `loeres-device`'s
`#![cfg(feature = "owned-arrays")]`-gated test reported `0 passed` at real exit `0` without the
feature — the exact command a stranger extracting the published `.crate` would type, reading as
success while running none of the twenty fixtures. The file now compiles unconditionally; without
`owned-arrays`, `cargo test -p loeres-device --test conformance_smoke` fails loudly, naming the
command with the feature flag, which `docs/src/verification.md` now also states. Being an edge
crate, `loeres-device` is not allowed the `toml`/`serde` dev-dependencies after all — RFC 030 §4.2/§5
already rejected that trade-off for the same reason, twice — so its fixture reader is hand-rolled
and fails closed: an unrecognized key, a missing required key, or an unparsable value is a hard
error, proved by corrupting one key and recording the test at real exit `1`, naming the key.
`published-metadata`'s fixture-parity check compared a packaged copy only against the hardcoded
`CLUSTER_SMOKE_FIXTURES`/`DEVICE_SMOKE_FIXTURES` lists, never against `conformance/smoke/` itself,
so a fixture the corpus gained was invisible; a new `corpus_drift_findings` derives both sets
directly from the source directory and its fixtures' own `conformance_groups`, and a 29th fixture
now fails the gate by name instead of passing silently.

**Architect review 166 found two more things, both introduced while closing review 165's findings,
both now closed.** The verification chapter's *"all 28 for `loeres-cluster`, the
`device-reference-smoke` subset of 20 for `loeres-device`"* named two numerals nothing asserted —
`corpus_drift_findings` ties the settled lists to the corpus, but nothing tied the chapter's own
prose to those lists, so the first legitimate corpus-size change would have left every gate green
while the chapter stated a stale count. A new `doc-currency` clause, on S3's own precedent, asserts
each numeral against `CLUSTER_SMOKE_FIXTURES.len()`/`DEVICE_SMOKE_FIXTURES.len()` directly; the two
`xtask` doc comments stating the same counts now state none, rather than carrying a number no gate
reads. Separately, nothing ever ran the one command that proves review 165's `loeres-device` guard
still works — CI and every workspace build unify `owned-arrays` on, which is exactly the feature the
guard exists to catch the *absence* of, so restoring the file-level `#![cfg(feature =
"owned-arrays")]` the prior fix removed, or deleting the guard test, left every gate and workflow
green. `conformance`'s own gate now runs `cargo test -p loeres-device --test conformance_smoke`
with and without the feature, asserting the no-feature run exits `101` **and** contains the guard's
own panic message (read out of the test's source rather than duplicated), and the feature-on run
exits `0` with a non-zero passed count. Exit status alone cannot tell a real guard failure apart
from a broken build — measured directly: deliberately breaking the test binary's compilation also
exits `101` — which is why the message is asserted too; proved by restoring the old `cfg` (gate
fails, naming the wrong exit code and the missing message) and, separately, by breaking compilation
(gate still fails, this time on the missing message alone, with the exit code unchanged at `101`).

**Architect review 167 found one more thing, in the fix review 166 asked for, now closed.** The
feature-on half of that gate ran a hardcoded argument list rather than the command extracted from
the guard's own message, so the message-match on the *no-feature* run was comparing the guard's
output to a substring taken from that same output — true whatever the command said. Measured:
editing only the command text inside the message to `--features banana`, a command that cannot
run, left the gate at real exit `0`. The feature-on run now executes the **extracted** command
itself, as an argument vector and never through a shell, instead of a second copy of it — an edited
command is the one that runs, so an edited command that cannot run is what now fails the gate.
Proved by the same mutation: real exit `1`, naming the broken command and the missing passed count;
restored, real exit `0`. The gate's own doc comment is corrected to say this plainly rather than cite
`check_sparse_index_url_documented` as a precedent it does not share — that clause compares a
document literal against a value computed independently in code, which is exactly the second source
this gate lacked until now.

**Architect review 168 enumerated every claim in the same paragraph at once, rather than finding one
more by reading it again, and found two.** The chapter's own two fenced commands —
`cargo test -p loeres-cluster --test conformance_smoke` and
`cargo test -p loeres-device --features owned-arrays --test conformance_smoke` — were asserted by
nothing: renaming either test target or feature would leave a stranger's first read of the book
pointing at a command that errors, with every gate green. Both were correct today, measured, so this
was drift risk, not a live falsehood. Separately, the guard gate proved its extracted command
*worked*, not that it ran *this* corpus — measured by swapping in `cargo test -p loeres --lib`, which
still left the gate at real exit `0`. A hardcoded expected passed count would have fixed that by
reintroducing the hardcoded-list defect two rounds old, so neither finding is closed with a count. One
new `doc-currency` clause instead ties three sites to two sources: the chapter's cluster line to the
fixed invocation the guard gate itself runs, and the chapter's device line to the same command the
guard gate extracts from its own message and runs. A wrong-but-working edit to either the chapter or
the message now disagrees with the other, which is what fails it — proved by four mutations, each
restored: an edited chapter line (both crates, separately) at real exit `1`; the working-but-wrong
message edit, green at the guard gate as before but now caught by the new clause at real exit `1`;
and the original `--features banana` probe, still caught by the guard gate itself at real exit `1`.
The guard gate's own doc comment states the now-conditional claim precisely, rather than leave it
unconditional for an edit this release had already shown it does not catch.

**Published artifact identity.** RFC 066 S1. Two SHA-256 digests per published crate, measured on
2026-12-12 from a checkout of this tag, packaged with cargo 1.100.1: the package digest (the
`.crate` file a `cargo install` or registry download receives) and the content digest (the
manifest of `sha256  path` lines over every extracted file, sorted bytewise by path, with the
`<name>-<version>/` root prefix stripped). `--against-registry` — new in this release, RFC 067 S2
— compares every package digest below against the sparse index's own `cksum`, so the link the
architect closed by hand at `0.30.0` is now a command anyone can run. **Corrected 2026-12-12 (RFC
068 §1).** This paragraph said `--check` reproduces both digests from this same tag; it cannot —
no commit ever carries both the tag and this block together, since the block is written by the
*next* commit. A reader instead verifies these digests against a downloaded `.crate`, with no
clone and no tag, as `docs/src/verification.md` documents; `--check` is the architect's own
pre-publication reproduction, from a tree that is not any commit (`docs/src/development.md`
states why).

| crate | package SHA-256 | content SHA-256 |
| --- | --- | --- |
| `loeres` | `c59cfca6fa9a983e1cb365434eda9add012946520a8280858691af222d67359f` | `695c8eca333cb93928c854b9351c352436bd7edbc034ce628b5a744d76de2380` |
| `loeres-backend-static` | `6c6704d752bd82b424993fa7f7ba34ea675310dc8dd807b6eb3dfd05bb8890b7` | `df6d555bc4139356e34ff95478885d22f2c9c2c5b2fe29fdbb6ece83ce6f9ab8` |
| `loeres-backend-std` | `3af0e0cd00996c68d9764fb24296b7793079df098cf8e701b9949d3adce02182` | `d522ab0ae694d3579db3fcd8e4e12b6665793b760cb3956d87efeb4a78864133` |
| `loeres-device` | `25f977ba088bb374fdd864971eaf1022ff5e36e6e65b8c77a966d7439383f0f1` | `7811a98a1b91ab7b0a2d148388bebe0376a523c90ad2d33c626ac8ba16e85fb8` |
| `loeres-cluster` | `753bd03daa5ddd89bf6306c4f836fd52a97e09453a170fe3dde5cbfaeef0858f` | `a9538f5093be9aa3d0f1973b1eee9bffb9773bd1ca998c8f8c6e12ff7d130c77` |
| `loeres-cli` | `425a9164cc5f95c3c039ecd5fe1af77fb51b8ed7391980312db0c7d87c5f3ae5` | `e9b9750c78e49b430b7bf2744bd28b401bd7c2d855c576b63adf190a6f110966` |

## [0.30.0] — 2026-12-11 — What you installed, and how to check it

**Release status:** released (tagged 2026-12-11, distributed 2026-12-11); published to crates.io

**`loeres --version` and `loeres -V` now print the version you installed, instead of exiting `2`
with `clap`'s own "unexpected argument" error.** The flag was never decided and never documented —
absent from RFC 064, RFC 065 and `docs/src/cli.md` §6's list of what the door does not do — so it
was simply unclaimed. `command()` now calls `.version(env!("CARGO_PKG_VERSION"))`, so the printed
string is structurally the workspace version rather than a copy of it; nothing to update at the
next bump. Exit `2` for a genuine usage error is unchanged. `docs/src/cli.md` §1 states the flag
exists; no fenced example, since that would pin a version literal into the chapter.

**A `scheduled` phase can no longer name an RFC that does not exist.** `rfcs/destination-sequence.md`'s
`scheduled` state required at least one named RFC and at least one not yet in `rfcs/done/` — both
satisfied by a number naming nothing. `phase_rfc_findings` now also checks every RFC a `scheduled`
phase names against the full set of numbers present anywhere under `rfcs/`, not only `rfcs/done/`;
`deferred` is unaffected. `rfcs/done/053-a-sequence-the-repository-holds.md` gains Amendment 3.

**What a published crate's bytes actually are is now recorded, not assumed.** RFC 066 S1. A new
`cargo xtask published-identity [--check]` subcommand computes, per published crate, the package
SHA-256 (of the `.crate` file) and the content SHA-256 (of a manifest over every extracted file,
sorted bytewise by path, with the `<name>-<version>/` root prefix stripped) — the same
cross-environment-identity idea RFC 028 already applied to the source archive, one level further
out, to the artifact a consumer actually installs. Not a gate: `cargo package` needs the registry
to resolve a dependent's internal siblings, and five of the six crates cannot be packaged at all
before publication (measured: `loeres` alone exits `0` at an unpublished workspace version; the
other five exit `101`). The values live in the release's own entry here, written by the
post-release commit, because a release's artifact digests are a fact about that release, not the
tree — this entry cannot carry a block for `0.30.0` itself, only for a version already published,
so the `0.29.1` entry above gains one retroactively, reproduced and `--check`-verified from that
tag. `doc-currency` asserts the newest published version's block's shape only (exactly one block,
names exactly the six published crates in both directions, every digest 64 lowercase hex, a named
cargo version) — not a digest's value, which needs the registry and is `--check`'s job alone.
`docs/src/verification.md` states what the clean-extraction gate actually proves (the source
archive, not the installed artifact) and what covers the gap.

**Every test in a published crate now runs from the package.** RFC 066 S2. RFC 065 S1's
chapter-reading test asserted `chapter == binary` directly, in one test that could not run from
`loeres-cli`'s own `.crate` — it joined `CARGO_MANIFEST_DIR` with `../../docs/src/cli.md`, a path
outside the package. Measured directly against the real `0.29.1` package: extracted into its own
empty directory, `cargo test` there exits `101`, with `tests/door_chapter.rs` itself reporting
`0 passed; 2 failed` — the package carries the test and not the chapter it read (C1).
`crates/loeres-cli/tests/door_chapter.rs` now asserts `binary == fixture` against a new fixture
pair (`tests/door/problem.toml`, `tests/door/expected-stdout.txt`) that is *inside* the package;
`doc-currency` asserts `chapter == fixture`, byte for byte, repository-only. The two together give
`chapter == binary`, so this is a replacement, not an addition: nothing is left behind to disclaim.
§7's trait-set assertion moves the same way — `TRAITS_SECTION_7_MUST_NAME` becomes
`loeres_cli::contract::DOOR_EXIT_TRAITS`, the twelfth constant, since `xtask` cannot read a crate's
own `tests/`; the compiler direction stays in the crate, the chapter direction moves to
`doc-currency`. A new `published-metadata` clause checks the class, not the instance: no file under
a publishable crate's `tests/` may contain a quote immediately followed by `..`, or `../` anywhere
— the two raw byte sequences a *relative* path literal must contain in order to leave the package
root, checked with no string-literal or quote-parity reasoning at all. An *absolute* literal leaves
the package root by replacing the path rather than climbing out of it (`Path::join` discards its
receiver), which no `..` scan can see; C1 and its class are relative, and that is the class this
closes. At the cut, `loeres-cli`'s own `.crate` could not be built to re-run the C1 measurement
against the fix — `0.30.0` was not published yet, so `cargo package` exited `101` on an
unresolvable internal dependency — so the proof used the packaged file set instead (19 paths now,
two of them the new fixtures): copied into a fresh empty directory, with the copy's manifest
hand-edited to repoint its three internal dependencies at local paths in place of the version
requirements a real packaging would write. `cargo test` there passed every test target.

**The proof RFC 066 §5 item 6 actually asks for ran at publication, on the artifact itself.** That
item requires `cargo test` inside an extraction of the published `.crate`, which §7.1 of the same
RFC measured impossible before publication; Amendment 1 moved it to the publication step rather
than weakening it. On 2026-12-11 the published `loeres-cli` `.crate` was downloaded, its SHA-256
checked against the registry index, and extracted into an empty directory. `cargo test` there gave
real exit `0`: five test targets, 40 passed, 0 failed — including the two `door_chapter` tests that
gave `0 passed; 2 failed` from `0.29.1`'s package. The item is closed, and the class it belongs to
is held by the `published-metadata` clause above rather than by this measurement.

**Published artifact identity.** RFC 066 S1. Two SHA-256 digests per published crate, measured on
2026-12-11 from a checkout of this tag, packaged with cargo 1.100.1: the package digest (the
`.crate` file a `cargo install` or registry download receives) and the content digest (the
manifest of `sha256  path` lines over every extracted file, sorted bytewise by path, with the
`<name>-<version>/` root prefix stripped). **Corrected 2026-12-12 (RFC 068 §1).** This paragraph
said `cargo xtask published-identity --check` reproduces both digests from this same tag; it
cannot — no commit ever carries both the tag and this block together, since the block is written
by the *next* commit. A reader instead verifies these digests against a downloaded `.crate`, with
no clone and no tag, as `docs/src/verification.md` documents; `--check` is the architect's own
pre-publication reproduction, from a tree that is not any commit (`docs/src/development.md`
states why).

| crate | package SHA-256 | content SHA-256 |
| --- | --- | --- |
| `loeres` | `bb4b9eb60905980bd1b49f5b5bcf8efff28f15e1d1c5ca494a6d21fcf4e7a139` | `ae59303ec0e0c2c313d5888d8d327d93a0b127456296086db14e1003648a0429` |
| `loeres-backend-static` | `343caf61c407e946c6b1f611a8791c9f94788aeb48357c40ba5f1ba7491dd72c` | `4bd09a264f71e9b9b6b32b74d4a2cf17a5b24f3529d46d7bf4748e05d218c268` |
| `loeres-backend-std` | `8842c74cfc2b862c938408c8702d693db33cc395b5e71351bb6a3bd8423d19cf` | `5af7a8d0ea614c6646900479c0d23f0aa40c565573f958b1329165d4b5870939` |
| `loeres-device` | `85dd55e07c9329d30d3c75496325692fca5bb4065e21025dba79457f3d142568` | `2cd53e3104111f3caf91b021bb36d443292fad0f41edd134a637d30186f145e3` |
| `loeres-cluster` | `3d7d87c816853b2bfd096672bd6fb12afddeec4491ac539adcd0fc0c4529a921` | `1e8e3f3894913c784e164d5aa66d6582e34d5b53aedd66b91667c822fb0cf725` |
| `loeres-cli` | `141c1d509a7f3c6219bbd89cbfa6d788e1987541f24ed35cf51f860facf54540` | `b0659355a95da256a519e6e05de3901b66daa82439d494874f8f76eaecb388e3` |

## [0.29.1] — 2026-12-10 — What the door prints, and where it leads

**Release status:** released (tagged 2026-12-10, distributed 2026-12-10); published to crates.io

**The door's printed output is now asserted, not held by memory.** RFC 047 property B's fifth
claim — "the printed output" — had no gate and no test; it was checked by hand, four times, by the
architect. `crates/loeres-cli/tests/door_chapter.rs` now reads `docs/src/cli.md` itself, runs the
real `loeres` binary on the chapter's own `[problem]` example, and asserts stdout equals the
chapter's own output fence byte for byte. The chapter is the only copy of both; if either drifts
from the binary, this test fails, not a person. No new `xtask` gate: it runs under every
`cargo test`, every CI run, and `release-gate`, which already builds the binary this test runs.
One limit, stated rather than left to be found: the test reads the chapter from the repository
tree, so it runs from a clone and from this release's source archive, but not from the
`loeres-cli` package on crates.io, which carries the test and not the book.

**The door chapter now points out of itself, and §7's own claim is asserted, not just the traits
it names.** A new §7, *"If you outgrow this door,"* names the `loeres` traits
(`QuadraticObjective`, `BoxBounds`, `LinearInequalities`, and `QuadraticProgram`, which the other
three give for free) the `[problem]` table's keys actually carry, and points to the Device and
Cluster user guides for the Rust path. Measured rather than transcribed: the door's objective keys
map onto `QuadraticObjective`, a trait the original scoping did not name. Architect review 159
caught that asserting the traits exist is a different claim from asserting that §7 names the
traits that exist: a trait renamed inside §7's prose alone passed every gate, including the test
meant to catch it, because that test only read the library side. The test now also reads §7 itself
and compares its named `loeres::`-prefixed identifiers against the bound list as a set, in both
directions, so a name added to one side without the other fails.

**A test named for RFC 064's example did not read it.** `the_rfc_064_example_reads`
(`crates/loeres-cli/src/read/tests.rs`) embedded the chapter's example as a string literal, so a
changed chapter would leave it passing against a stale copy. Renamed to
`a_general_form_problem_with_a_constraint_reads`, which is what it actually checks; its assertions
are unchanged.

**Published artifact identity.** RFC 066 S1. Two SHA-256 digests per published crate, measured on
2026-12-10 from a checkout of this tag, packaged with cargo 1.100.1: the package digest (the
`.crate` file a `cargo install` or registry download receives) and the content digest (the
manifest of `sha256  path` lines over every extracted file, sorted bytewise by path, with the
`<name>-<version>/` root prefix stripped). **Corrected 2026-12-12 (RFC 068 §1).** This paragraph
said `cargo xtask published-identity --check` reproduces both digests from this same tag; it
cannot — no commit ever carries both the tag and this block together, since the block is written
by the *next* commit. This entry's instruction was false from the day it was added, since this
block was itself written retroactively after RFC 066 shipped in `0.30.0` (see above). A reader
instead verifies these digests against a downloaded `.crate`, with no clone and no tag, as
`docs/src/verification.md` documents; `--check` is the architect's own pre-publication
reproduction, from a tree that is not any commit (`docs/src/development.md` states why).

| crate | package SHA-256 | content SHA-256 |
| --- | --- | --- |
| `loeres` | `b871daf817773b1e7efd090f5d730060207ee22933528ac54c6e4b59f78f5a2c` | `421d9d04d41a1c431328a4c21754483c324ddcb8c7fe36e6ef5202444b7ffeda` |
| `loeres-backend-static` | `18c5f1a8e942e42647d9d55990e12b8cf928629c00e9ddce5798191a6332754c` | `a0a137f00f3b9d1b3d0702c66ea8158774636fee48e353705efacdeb2e295c29` |
| `loeres-backend-std` | `976b18eeb52d0300b756364f000b963fe1eb2b7db6c14c89fb62af277c92e619` | `f1602ae149fe6effb0737d45ae164e38f1fb835e7a88375b1ec2dc0811ecb7e4` |
| `loeres-device` | `77b5f8b918d5761273d0fec753caad2535059497bc5067117d22c3a857d04257` | `9a93c2abdab2fad4ccbc4f21c73a49e09b8c10e71a014be726d2b94be634b2e5` |
| `loeres-cluster` | `cc82eb742cd1c0c266827ae7e80b61c95b8a18c000d5433ddd4edad0afec8955` | `3680480669cd70025d0ccf9a390f14b573a33585a59432798cedf3d5927a8dd4` |
| `loeres-cli` | `a9c35f06de97bdeabe2e8910802925ebce90b5fab41245a7f6b83cc69983655c` | `2f367be20dc84e65453717bf3dadd1a08534e7d5da8d2ed082344dbd49f123c5` |

## [0.29.0] — 2026-12-09 — A door whose surface we designed

**Release status:** released (tagged 2026-12-09, distributed 2026-12-09); published to crates.io

**`loeres-cli`'s published surface is now the surface it was designed to have.** The crate's
`cli`, `read` and `solve` modules are no longer public. They were public only as a side effect of
`pub mod`: nothing outside the crate ever called `read::read`, `solve::solve` or `cli::command`,
so a dependent that did `use loeres_cli::read::read;` or `use loeres_cli::solve::solve;` now fails
to compile. In their place, exactly one function and one module: `loeres_cli::run() -> ExitCode`
runs the door, and `loeres_cli::contract` re-exports the eleven constants this repository's own
`xtask` gate uses to check the book against the code — the `[problem]` grammar (`PROBLEM_KEYS`),
the `[config]` defaults (`DEFAULT_MAX_ITERATIONS`, `DEFAULT_TOLERANCE`,
`DEFAULT_PROJECTION_MAX_SWEEPS`, `DEFAULT_PROJECTION_TOLERANCE`), and the six exit statuses
(`EXIT_SOLVED`, `EXIT_NOT_CONVERGED`, `EXIT_FILE_NOT_FOUND`, `EXIT_SCOPE`, `EXIT_PRECISION`,
`EXIT_OPERATIONAL`). The binary, its name, its usage and its six exit statuses are unchanged;
`cargo install loeres-cli` and `loeres <FILE>` behave exactly as before. If any dependent took
`loeres_cli::read` or `loeres_cli::solve` in the days since `0.28.0` shipped them, this removes
them — pre-`1.0` the minor is the compatibility unit (`docs/src/development.md:335-361`), which is
why this ships as a minor rather than a patch.

**Two assertions that could not fail now can, and one description stops claiming more than it
checks.** The release table's `What is on crates.io.` paragraph was checked by asking whether the
paragraph *mentioned* the newest published version anywhere in it. That paragraph is a running
history which deliberately names every recent release, so the check passed a paragraph whose
opening sentence named the **wrong** version — measured, not supposed: with that sentence reading
`0.27.0` while the rest of the paragraph still mentioned `0.28.0`, the old check exited `0`. It now
reads the opening sentence itself. The root `README.md`'s door check asserted that the file names
the installed binary, which it could not fail: `loeres` recurs throughout that file regardless of
the door section, and is a substring of `loeres-cli`. It now asserts what that file can actually get
wrong — that it points a reader at the chapter which does check the binary's name. And RFC 024's
description of the apex `Last reconciled repository release` field called it the release the
document was *reconciled against*, which reads as a claim that someone checked the document's
content against that release. No gate does, and the field is moved mechanically across all seven
apex documents by every post-release commit. The description now says what the field is.

**The three phase-state literals have meanings.** `rfcs/destination-sequence.md` marks each phase
`deferred`, `scheduled` or `shipped`, and RFC 053 fixed that set of three words without defining
any of them — so a phase whose work had partly landed had no word that was simply true of it, and
carried explanatory prose instead, which then went stale. The three are now defined against each
phase's own RFC list, which this repository already holds in machine-readable form: `shipped` means
every RFC the phase names resolves in `rfcs/done/`, `scheduled` means at least one does not, and
`deferred` constrains nothing. A phase marked `scheduled` whose RFCs have all landed is now a
finding saying it should be `shipped`. **No phase's state changes in this release**: the definitions
pin down what the three words already meant, and a gate now holds them to it.

**No new gate.** `cargo xtask check` reports the same **21** summary lines as `0.28.0`. Two existing
assertions changed what they test, one `xtask` function gained a branch, and `loeres-cli` is the
only published crate whose API moved — `loeres`, `loeres-backend-std`, `loeres-backend-static`,
`loeres-cluster` and `loeres-device` are unchanged apart from their version strings.

## [0.28.0] — 2026-12-09 — A door a stranger can open

**Release status:** released (tagged 2026-12-09, distributed 2026-12-09); published to crates.io

**A command-line front door.** A new published crate, `loeres-cli`, installs a binary named
`loeres` — not `loeres-cli` — which reads a TOML problem file and prints the answer. A user who has
never written Rust and has never cloned this repository can now solve their own problem:
`cargo install loeres-cli`, then `loeres problem.toml`. There is no subcommand and no flag to
learn — the usage is `loeres <FILE>`. It accepts a **stated subset** of the input grammar RFC 058
specified — the keys a problem needs, and none of the keys a conformance harness needs — refuses
unknown keys rather than ignoring them, and recognises a conformance fixture and refuses it by
name.

**Six exit statuses, contiguous, one meaning each.** `0` solved; `1` not converged, which is a
first-class answer and not a failure of the tool; `2` usage, the command line itself wrong before
any file was read; `3` out of scope; `4` unrepresentable precision; `5` operational. Nothing
negative and nothing at `255`, so a script can branch on them. `2` is usage because `clap` exits
`2` on a bad argument by its own default and that default was adopted rather than overridden.

**Status `0` requires the solver's own convergence claim, and not only the two conditions around
it.** A run reports success when the report says `Converged` **and** the projection hit no sweep
cap **and** the largest constraint violation is within `projection_tolerance`. The first
implementation of this release took the last two as the whole test, and with `max_iterations = 1`
it printed `status = 0 (solved)` and exited `0` for an answer **25% away** from the true optimum —
`x = [0.375, 0]` where the optimum is `[0.5, 0]`. The door's own test suite could not tell the two
rules apart: all 33 tests passed under both. Caught in architect review 152 before the release, and
the reason this paragraph exists is that a tool reporting a wrong answer as a correct one is the
worst thing this project can ship.

**`loeres` gains exactly two items: `RefusalClass` and `refusal_class`.** Nothing else in the
kernel's public surface changes. The classification of an error into *scope*, *precision* or
*operational* lives in `loeres` because `SolverError` is `#[non_exhaustive]`, which blocks
exhaustive matching from outside the defining crate; the process exit numbers live in the door,
because a process exit status is not a kernel concept. `RefusalClass` is deliberately **not**
`#[non_exhaustive]`, so the door's match over it stays exhaustive. A new `SolverError` variant can
therefore never renumber an exit status, and adding one without deciding its class is a compile
error.

**`loeres-cli`'s library target is not a supported API.** The crate is published so the binary can
be installed, and its modules are public so a gate can assert against the real constants rather
than a transcription. `cargo add loeres-cli` is not a supported way to use this project; the five
library crates are.

**No new gate.** The suite is unchanged at **21** summary lines — 20 named gates plus the advisory
size-budget report. The door's exit-status table, its input grammar and its refusal vocabulary are
asserted by gates that already existed, against the crate's own constants.

## [0.27.2] — 2026-12-07 — A phase claim read in the other direction, and three crates that forbid unsafe

**Release status:** released (tagged 2026-12-07, distributed 2026-12-07); not published to crates.io

**No library code changes, and no public API change.** The only published-crate files this release
touches are `crates/loeres-backend-static/src/lib.rs`, `crates/loeres-backend-std/src/lib.rs` and
`crates/loeres-cluster/src/lib.rs`, each gaining exactly one line: `#![forbid(unsafe_code)]`. A
crate-level lint attribute constrains the source of the crate that declares it and binds nothing a
caller compiles, so upgrading from `0.27.1` cannot change what a caller compiles against.
Everything else in this release is the repository's own documentation, one conformance fixture's
header, and release machinery in `xtask`, which is never published.

**Three published crates now fail on `unsafe` rather than report it.** `loeres` and `loeres-device`
already declared `#![forbid(unsafe_code)]`; `loeres-backend-static`, `loeres-backend-std` and
`loeres-cluster` did not. All five contain no `unsafe`, and the `unsafe-audit` gate scans for it,
but that gate **reports and does not enforce**: its verdict turns false only when a file cannot be
read, so its findings are printed and never consulted. The attribute is therefore the only thing
in this repository that makes `unsafe` in those three crates a compile error. It also removes an
asymmetry a reader could not explain: two of five crates declaring the attribute, with no record of
why the other three did not.

**One reader-visible correction.** The header of
`conformance/smoke/qp-linear-2d-psd-singular-negative-pivot-001.toml` said the acceptance verdict
was decided by comparing `d2` alone against `-tolerance`. The predicate tests **every** pivot; `d2`
is merely the binding one for that instance. This fixture is not part of any crates.io package —
`conformance/` lies outside every crate directory — so it reaches readers through the repository
and through the release archive attached to this release's page, not through a dependency download.

**A phase claim is now read in the other direction.** `rfcs/destination-sequence.md` records what
this project is aiming at as numbered phases, each naming the RFCs that landed it. `doc-currency`
already checked that a phase claiming `shipped` names RFCs that exist — one direction, and only for
that one state. It now also checks the reverse: an RFC under `rfcs/done/` whose `Governing scoping`
field names the sequence and a phase numeral must appear in that phase's own `RFCs.` field,
**whatever state the phase claims**. That is the gap that let Phase III sit through two releases
saying no work had begun while RFC 058's own summary reported landing three of its four elements.
The two directions are **not** symmetric and the new one is **not** complete: of the twenty-four
`rfcs/done/` files carrying a `Governing scoping` field, three name a phase and two of those name
the sequence's path as well, which is what the check can see. An RFC that takes a phase's work
without declaring it stays invisible, because nothing connects the two. The measured figure is
asserted by the check's own test, so a later tree cannot quietly reduce it.

**Four claims that outran what held them.** The symmetry-coverage detector moved
into the `conformance` gate's verdict by `0.27.1` was asserted to find nothing without any proof it
could find something; it now has a test that drives it to a finding. The malformed-table test
asserted its findings were empty without asserting the scan had examined anything. A doc comment
counted "five of this project's own releases were distributed and never published" — six by the
time it was read, and removed rather than renumbered, because a tally in prose that nothing updates
reinstates the same defect with a later expiry date. And a doc comment ended by claiming it pinned
a visited count "to the real 65" three lines above an assertion of 52 and a comment explaining why
52 is correct; the false clause is gone.

The gate suite is unchanged at **20 named gates**.

## [0.27.1] — 2026-12-06 — Claims held where they are made

**Release status:** released (tagged 2026-12-06, distributed 2026-12-06); not published to crates.io

**No library code changes, and no public API change.** The only file this release touches in any
published crate is `crates/loeres/src/access/tests.rs`, which `crates/loeres/src/access.rs` declares
under `#[cfg(test)]` and which therefore compiles out of the library entirely. Upgrading from
`0.27.0` cannot change what a caller compiles against. What else changed is this repository's own
documentation, one conformance fixture's header, and its release machinery — the machinery in
`xtask`, which is never published. The documentation is not in that category: the book is published
and its Effectiveness chapter is exactly what the fix below is about.

**One user-visible fix.** The accuracy table in the Effectiveness chapter of the book rendered as a
run-on line of literal `|` characters rather than as a table. Its header cell count disagreed with
its delimiter row, and GitHub-Flavored Markdown renders no table at all in that case — so the
measured solver-versus-exact-optimum figures, which are the evidence behind this project's
effectiveness claims, were unreadable to anyone who opened that page. Fixed, and verified by
re-rendering the book rather than by inspecting the source.

**A gate now holds the thing that broke it.** `doc-currency` asserts, for every current-facing
markdown file, that each table row carries the number of cells it writes. The check counts only
unescaped `|`, deliberately does not mask code spans — a bar inside backticks still splits a cell,
so masking would have passed the very defect that motivated the check — and skips fenced code
blocks, because a document showing an example table is the common case among the files it scans.
Frozen RFCs under `rfcs/done/` are outside its scope: it asserts that current documents are
current, and a frozen record makes no claim about the present. Three such records render degraded
and stay that way by design, with their correct notation recorded in RFC 063.

**Release pages no longer state a count that could not stay true.** Every release page used to
carry a sentence counting the releases distributed and never published. The page is immutable and
the count is not, so the sentence was true only at the moment of rendering and went false as soon as
a later release was published. It is gone, together with the function that computed it, which had no
other caller.

**Two assertions moved to where they are claimed.** The conformance suite's symmetry-coverage
invariant — every diagonal-sourced fixture reporting `NotApplicable`, every general-form one
`Checked` — now runs inside the `conformance` gate itself and contributes to its verdict, rather
than holding only under `cargo test`. And a near-zero-pivot tolerance test computed
`sqrt(n * eps * max)` where the documented bound is `sqrt(n * eps) * max`; the two agree only when
the largest diagonal entry is exactly 1, which is what the test used, so the formula was corrected
and a case with a largest diagonal of 10000 was added, where the two differ by a factor of exactly
100.

The gate suite is unchanged at **20 named gates**.

## [0.27.0] — 2026-12-05 — A precondition a stranger cannot violate silently

**Release status:** released (tagged 2026-12-05, distributed 2026-12-05); published to crates.io

**The precondition `0.26.0` said callers own is now one they can ask about.** That release closed
symmetry and said plainly that positive semidefiniteness "remains unverified, and that is a
precondition rather than an oversight". It is now checkable: `require_positive_semidefinite` is
available alongside `require_symmetric`, and a `Q` with no minimum is refused with
`UnsupportedProblemStructure` instead of answered. The two together are why this is a minor — a
caller can call a function that did not exist before.

**The check is opt-in and never runs inside a solve loop**, exactly as symmetry is. A caller who
does not ask for it sees no behavioural change, and no kernel gained a check. What changes for a
caller who does ask is that a non-PSD Hessian now produces an error where previously it produced a
confidently converged answer to a problem with no minimum.

**It is an `LDLᵗ` factorisation with symmetric diagonal pivoting, and the algorithm follows from
the scalar family rather than from preference.** A Cholesky test would have needed a square root,
and `Q32` fixed-point does not implement `AdvancedNumericalScalar` — so Cholesky would have left
every embedded caller with no PSD check at all. `require_positive_semidefinite` is bounded
`DivisibleScalar + MetricScalar`, which `Q32` satisfies, so the embedded and hosted paths get the
same verdict from the same code. Pivoting is by largest remaining |diagonal| with physical row and
column swaps, which keeps the workspace at `n·n` rather than needing a permutation vector.

**The acceptance predicate is scaled, not absolute.** A pivot is accepted when
`dᵢ ≥ −(n · S::epsilon() · maxᵢ|Qᵢᵢ|)`. A bare `ε` was measured refusing genuinely singular PSD
matrices from `n = 10` upward — the kind of matrix a rank-deficient least-squares problem produces
— so the bound carries `n` and the matrix's own scale, making the verdict invariant to the units
`Q` is written in. The tolerance is `MetricScalar::epsilon()` rather than a literal because no
literal is representable across both `f64` and `Q32`.

**One limit is documented rather than hidden.** A near-zero pivot needs its row checked, not just
skipped, and that row bound inherits a square root: it admits indefiniteness of order
`√(n·ε)·maxᵢ|Qᵢᵢ|` when two or more diagonals vanish together, which is looser than the pivot
tolerance itself. A sharper bound against the companion diagonal was **measured rather than
assumed and is worse** — it false-refused 215 of 1000 random singular PSD matrices against this
one's zero — so the looser bound shipped deliberately. RFC 047 §2.2's mandatory `lo ≤ x ≤ hi`
keeps the feasible set compact, so a residue of that order cannot produce unbounded descent.

**`MetricScalar::epsilon()` keeps its name.** RFC 001 §3.6 had required a rename before the first
public release *if* users were found to confuse it with machine epsilon. Both implementations were
read: `f32`/`f64` return `EPSILON` and `Q32` returns one ULP, so the name is accurate and the
rename would have made it wrong. Its doc comment, which claimed the value was "not necessarily
machine epsilon", was the actual defect and is corrected.

**Separately, the gates now fire where they claim to.** Five assertion messages named a predicate
broader than the one they checked — a gate that says "every fixture" while checking one is a
claim a reader cannot audit. Each is narrowed to what it tests or widened to test what it says, and
a new assertion resolves every row of the documentation convention's gate list to a real function,
so the document listing the project's assertions is itself asserted. It landed inside an
existing gate rather than as a new one, so the suite is unchanged at 20 named gates.

## [0.26.0] — 2026-12-05 — A format that can state the class we claim

**Release status:** released (tagged 2026-12-05, distributed 2026-12-05); published to crates.io

**The problem class this project claims to solve is now expressible, and an asymmetric Hessian is
refused instead of answered.** `loeres` has always admitted a general `Q`: `QuadraticObjective`'s
`Hessian` is an `n × n` `MatrixAccess` and `gradient_into` has always been a full mat-vec. What
could not state a general `Q` was the declarative problem format — every conformance fixture wrote
a diagonal `quadratic_diag` plus a `center`, so the first file a newcomer would write could not
express a correlated Hessian, which is what a covariance matrix or a least-squares normal equation
is.

`[problem]` now carries **`quadratic`** (the Hessian, flat row-major, following the existing
`constraint_matrix` convention) and **`linear`** (the coefficient vector `c`), together
`f(x) = ½xᵀQx + cᵀx`. The diagonal `quadratic_diag` plus `center` spelling is **kept as sugar
defined in terms of the general form**, with `Q = diag(quadratic_diag)` and
`c = −(quadratic_diag ⊙ center)` stated normatively. A file carrying **both** forms is refused
rather than reconciled, because a reader that silently preferred one would answer a different
problem than half its readers expect. `linear` and `center` stay distinct spellings: a coefficient
vector and a minimiser coincide only at `Q = I`. The objective *value* convention is stated
because the sugar translation drops a constant: a sugar file's reported objective differs from the
hand-computed `½ Σ qᵢ(xᵢ − centerᵢ)²` by that constant, and the minimiser is identical.

**Symmetry of `Q` becomes a validation dimension, and this is the change that makes this release a
minor.** `ValidationScope::SYMMETRY` joins the scope bits, `ValidationCoverage` reports symmetry
as **checked** or **not applicable** — the latter for a `Q` that came from `quadratic_diag`, where
asymmetry is unrepresentable by construction — and `require_symmetric` refuses an asymmetric `Q`
with `UnsupportedProblemStructure`. Once a *file* can carry a general `Q`, a transposition typo
yields a confidently converged answer to a different problem than the file states; that path is
what this closes. **The check is opt-in and never runs inside a solve loop**, so a caller who does
not ask for symmetry coverage sees no behavioural change. A caller who passes an asymmetric `Q` to
`require_symmetric` now receives an error where none was available before, which is why this is
not a patch.

**Positive semidefiniteness remains unverified, and that is a precondition rather than an
oversight.** Symmetry is the half that a mechanical check settles; PSD is not checked anywhere, in
the kernels or outside them. A non-PSD `Q` describes a problem with no minimum, and nothing in
this release will say so — callers own that precondition. "Symmetry is validated" must not be read
as "the Hessian is validated".

Two symbols are added to `loeres`'s public API: `require_symmetric`, and
`refusal_vocabulary_case`, which maps a `SolverError` to its refusal category. The refusal
vocabulary is now enumerated once and asserted against `SolverError` in both directions — no
document names a refusal the code cannot produce, and no producible refusal goes unnamed — with
the exhaustiveness enforced inside the crate that defines the enum, since `SolverError` is
`#[non_exhaustive]`.

Inside the repository, the conformance corpus's contract discriminator is renamed from
`schema_version` to **`fixture_contract`**, with the named values `baseline`, `cache` and
`constrained`. The key had never been a format generation: it selected one of three coexisting
fixture contracts, while the same name means a genuine single-valued format version in
`xtask/target-profiles.toml`. One name now denotes one concept. The corpus grows to 62 fixtures,
including the first with a genuinely correlated `Q`, whose optimum is derived by exact rational
active-set enumeration; the specification of each contract's key set is asserted against the real
corpus in both directions, per contract. No published crate reads these files.

For developers, `cargo xtask watch-runs <sha>` waits for every workflow that triggers on a push to
`main` and fails closed unless every run for every expected workflow completed successfully.

Also for developers, `doc-currency`'s README assertion now names the newest version this
project has **published** rather than the newest it has released. The two had always
coincided, so the distinction was invisible until this release: the dependency snippet a
reader copies must resolve against crates.io, which a released-but-unpublished version does
not. The check reads the same `CHANGELOG.md` publication clause the release table already
trusts, so no second source of truth was introduced.

RFCs 058, 059 and 060, with architect reviews 141, 142, 143, 144 and 145.

## [0.25.2] — 2026-12-03 — The release run is the gate's verdict

**Release status:** released (tagged 2026-12-03, distributed 2026-12-03); published to crates.io

**The release run is the gate's verdict, and the Release page has left the gated workflow.**
`release.yml` no longer posts the page: its run conclusion is now the gate's verdict and nothing
else, which is what RFC 021 §11 clause 6 reads. The page is posted by
`.github/workflows/release-page.yml`, triggered by the gate run's successful completion. At
`0.25.1` the repository's two definitions of *distributed* could disagree for the first time, and
did — the gate passed and the run failed, because the page job had no repository to resolve
(`gh` reads its target from git remotes, and that job deliberately holds no checkout). The fix is
one `GH_REPO`, now held by an assertion. The page's workflow file is the default branch's copy
rather than the tag's, so a later fix reaches a tag already pushed. RFC 057, with architect
reviews 138, 139 and 140.

## [0.25.1] — 2026-12-01 — A release page that states its anchor, a push gated by a hook, and one dependency that became optional

**Release status:** released (tagged 2026-12-01, distributed 2026-12-01); published to crates.io

**A convention, not a code change.** `docs/src/development.md` gains "The local machine is part
of the budget" (architect review 134): `cargo xtask release-gate` runs its five-command suite
twice, and this project's own convention asked every review request to run those five commands
by hand first, then `release-gate` — three full passes per slice on an uncapped 16-core/32-thread
machine, a third of it pure duplication. The convention now asks that `release-gate`'s own log be
cited instead of re-run, that `release-gate` run once per slice at the end rather than per
iteration, that iteration use the one gate a slice actually touches, and that local concurrency
be capped (`CARGO_BUILD_JOBS`, `RUST_TEST_THREADS`, or a `systemd-run` cgroup quota for heat
rather than occupancy) — none of which can change a result, since cargo's `-j` does not touch
codegen. It also records that CI already runs most of the same suite on every push, and that
`release-gate` itself can be dispatched there instead of run locally. **No gate enforces any of
this** — a gate cannot assert that a human ran cooler — and nothing about what must be verified
changes: every gate still runs and the clean-extraction phase still runs; what is removed is the
hand-run pass that duplicated `release-gate`'s own source-tree phase for no additional evidence.

**A release page that states the anchor.** `cargo xtask release-gate` now renders
`RELEASE_NOTES.md` into its own evidence bundle, beside `EVIDENCE.md`: the version's
`CHANGELOG.md` section (with the `**Release status:**` line dropped — correct in
`CHANGELOG.md`, absurd on a release announcement), the RFC 028 **uncompressed-tar SHA-256**
anchor with the exact `git archive --format=tar <tag> | sha256sum` command that reproduces it,
one sentence that GitHub's auto-generated *Source code (zip/tar.gz)* downloads are **not** that
anchor, and the recorded tool versions. `.github/workflows/release.yml` gains a second job,
`github-release`, `needs: release-gate` and scoped to its own `contents: write` (the
twenty-gate job keeps `contents: read`), that posts that file as a GitHub Release body via
`gh release create`, only on a tag push — a `workflow_dispatch` run cannot create one. **No
artifact is attached**: attaching one would be a channel, and this project's anti-goal is no
channel without verifiable artifact identity. This page records distribution, never
publication; whether a version is on crates.io is still stated only in `CHANGELOG.md` — named
rather than referred to, because every sentence of this entry is also rendered onto that page,
where *this file* would point at the wrong one.

**One dependency becomes optional, and it is a patch.** `loeres-device` declared
`loeres-backend-static` unconditionally while every use of it —
`loeres_backend_static::array::FixedVector` in `problem.rs`, `solve.rs` and
`solve/constrained.rs` — sits behind the `owned-arrays` feature. `rustc 1.100`'s new
`cargo::unused_dependencies` lint said so on every `--no-default-features` build, inside the
`no-std` gate's own output. The dependency is now `optional = true`, enabled by `owned-arrays`.
**No public API changes, which is why this is a patch** rather than a minor: Cargo treats a
transitive dependency as an implementation detail. **Who is affected:** a caller that reached
`loeres-backend-static` *through* `loeres-device` without enabling `owned-arrays` must now depend
on it directly — nothing that compiled against this library's own API is affected. The feature
set of `loeres-device` is unchanged at five (`constant-iteration`, `default`,
`diagnostic-snapshot`, `owned-arrays`, `panic-gate`), measured with `cargo metadata` before and
after: the `owned-arrays` feature lists `dep:loeres-backend-static` explicitly, because an
optional dependency with no `dep:` reference anywhere would otherwise gain an implicit public
feature of its own name.

**Every CI action is pinned to a Node 24 runtime, and one was not pinned at all.** The `0.25.0`
tag run was annotated that `actions/checkout` and `actions/upload-artifact` target the deprecated
Node 20 and were being forced onto Node 24; both are now `checkout@v7.0.1` and
`upload-artifact@v7.0.2`, each `using: node24`, across all four workflows rather than only the
release one. Each SHA was obtained from upstream and confirmed to resolve to the tag named beside
it from two independent endpoints, and every input the steps pass was confirmed to still exist in
the v7 manifests — `include-hidden-files` in particular, since the evidence bundle lives under a
hidden directory. **Found while doing it: `no-std.yml` carried two unpinned references** —
`actions/checkout@v4` and `dtolnay/rust-toolchain@stable`, both mutable refs rather than commits —
while every other site was SHA-pinned. The assertion that every action is pinned read only
`release.yml`, **and would have seen nothing in the other three even if it had read them**: they
write a step as `- uses: …` on one line where `release.yml` puts `uses:` on its own, and the parse
matched only the second form. Both references are now pinned — `rust-toolchain` to the same commit
the other three workflows already use, so no new upstream revision enters the build — the parse
accepts both step forms, and the assertion covers all four workflows, proven by unpinning one and
watching it fail.

**A push is now gated by a tracked hook, not by remembering.** Two pushes to `main` carried a
tree that failed `review-evidence` — both a review cited from a tracked document whose index row
was not ticked, both because a subset of gates was run instead of the aggregate, and the second
after the rule had already been written down. `.githooks/pre-push` runs the four gates that
compile nothing (`doc-currency`, `check-rfcs`, `link-audit`, `review-evidence`, about 1.5 s on a
warm tree — the minimum set that would have caught both) and refuses the push on failure; enable
it per clone with `git config core.hooksPath .githooks`, which Git will not do from a clone by
design. It respects an ambient concurrency cap and sets one when there is none, and
`git push --no-verify` overrides it, because a hook that cannot be bypassed is a hook someone
deletes. It compiles nothing on purpose, so `docs/src/development.md` also records the other half:
**read the `ci` run after pushing** — it runs the whole aggregate, and the second failing push sat
red on `main` while the next batch was committed on top of it.

**A run GitHub never created could not be asked for.** Exercising that rule for the first time
found `ci` with **no run at all** for the commit that added it, while `msrv` and `no-std` both ran
and passed on the same push — all three workflows active, their trigger blocks byte-equivalent
when parsed, and the API reporting two runs rather than three. The cause is not established on our
side, and nothing here claims to fix it. What was actionable is that the three push-triggered
workflows carried **no `workflow_dispatch:`**, which only `release.yml` had, so a run that did not
happen could not be requested — only waited for. All four now carry it, and
`docs/src/development.md` records the recourse (`gh workflow run ci --ref main`) beside the rule
that sends a reader to look for the run in the first place.

**Three maintenance corrections, no behaviour change.** `release.yml`'s three job-scoped
assertions are anchored to the `github-release` job rather than searched for anywhere in the file
— searched file-wide they were satisfied by any job carrying the string, so a job with neither
`needs:` nor a tag guard passed while a decoy carried them. `cargo_in_declared_env`'s printed
policy line is rendered from `CLEARED_BUILD_CONFIG_VARS` instead of a second copy of those names
in a format string. And `docs/src/documentation-convention.md` records that a citation names a
section or a symbol, never a line — seven line citations in this repository broke in two days
when a section moved and a constant shifted.

## [0.25.0] — 2026-11-24 — Who this is for, said once in properties, and four public modules that declared nothing

**Release status:** released (tagged 2026-11-24, distributed 2026-11-24); published to crates.io

Repository release `0.25.0` carries RFC 054 (a suitability claim a gate can assert) and RFC 055
(no public module that declares nothing), and is a minor because RFC 055 removes four public
paths, which is a source break (see below).

**A source break, and who it affects.** Four `pub mod` declarations that resolved to a file
declaring no public item are removed: `loeres_backend_std::{adapter, batch, view}` and
`loeres_device::diagnostic`. **Naming any of these paths no longer compiles** — `use
loeres_backend_std::batch;` fails with `error[E0432]`, and a bare path mention such as
`loeres_device::diagnostic::Anything` fails with `error[E0433]`. The only code affected is a `use`
of one of these modules that imports nothing from it — since the module declared no public item,
nothing could ever have been imported *from* it, and the compiler already warns about such an
import as unused. The fix is to delete the import. **No capability is lost**: device diagnostics
are `loeres::diagnostic`'s core categories, together with `DeviceSolveReport` and
`DeviceWorkspaceDiagnostic`, and always were — `loeres_device::diagnostic` never held any.

**The addition.** `check-public-api` gains `EMPTY PUBLIC MODULE`, an assertion wider than the
`check-public-api` edge-crate scan: it resolves every `pub mod` declaration across all five
published crates' `src` trees and fails closed when the resolved file declares no public item, or
when it cannot be found at all. It is why nothing caught three of these four modules before now —
three sat outside the narrower scan's edge-crate set.

### RFC 055 — no public module that declares nothing

- `loeres-backend-std::{adapter, batch, view}` and `loeres-device::diagnostic` are removed, each
  having carried only a rustdoc placeholder naming a milestone that had already shipped.
- `docs/specs/loeres-external-design-v1.md`'s module maps drop the four corresponding rows.
  Two normative sentences the modules' removal would otherwise have orphaned survive, reworded to
  the policy they actually state rather than the specific module: the feature-gating rule for a
  third-party numerical adapter added later, and the device path's diagnostics sentence, now
  naming `DeviceSolveReport` and `DeviceWorkspaceDiagnostic` directly.
- `check-public-api` gains the `EMPTY PUBLIC MODULE` assertion described above.

### RFC 054 — a suitability claim a gate can assert

**Documentation only. Semver: none.** No crate source, no public API, no new gate, no new
command, and no behavior changes.

Three tracked documents disagreed about who Loeres is for, and the most permissive of them —
`docs/specs/loeres-requirements-v1.md` and the book's first chapter — named domains this project
has never gated: *"embedded, control-loop, and safety-relevant environments"*, and *"robotics,
model predictive control, industrial controllers, autonomous systems, medical IoT, smart-grid
devices"*. Elsewhere, the threat model already recorded that no safety-critical disclaimer existed
and that the project is not certified for safety-critical control.

**What was deleted, and not replaced with a corrected list:** the domain and sector lists naming
specific application areas (robotics, medical IoT, autonomous systems, smart-grid devices,
logistics, scheduling platforms, energy-grid analysis, and others), the *"real-time-safe"* and
*"safety-relevant"* adjectives describing the device path, four representative-requirement rows
describing capabilities the tree does not have (FFI adapters to mature numerical engines, large
sparse/dense matrix support, non-deterministic-enough solver families, multi-tenant isolation
policies, and WCET-suitable timing behavior), and the *"high-throughput"* claim from two crate
purpose lines. A corrected domain list is not an acceptable replacement for a deleted one — the
defect is naming any domain at all, not which domains are named.

**What replaced them:** `docs/specs/loeres-requirements-v1.md` §2 now opens with a single
statement of who this is for — engineers writing Rust who already have a model — the one problem
class both paths solve (quoted from RFC 047 §2.2), and the device path's engineering properties
exactly as they are gate-asserted in `cargo xtask check`, with an explicit "what is not claimed"
paragraph pointing at `TERMS_OF_USE.md` and the threat model rather than restating them.
`docs/src/introduction.md` carries the same gate-asserted property list. `TERMS_OF_USE.md`'s
opening now names the domains an *integrator* may be considering, rather than reporting them as
the project's own self-description.

**This document does not say the project is now suitable for any of the deleted domains.** It
says less than it did, not more: no application domain is named as one Loeres is fit for, and
`TERMS_OF_USE.md` continues to state only what the project does and does not establish.

**What is left, and why it is not a residue.** `high-throughput`/`high throughput` still appears
at `loeres-requirements-v1.md:730` (a requirement about the *caller's* paths, not this project's),
`:1287` (a traceability row naming a requirement theme), `loeres-roadmap-milestones-v1.md:658` (a
stated objective, not an achievement claim), and `loeres-external-design-v1.md:723`, `:829`,
`:1370` (a design permission, a *Purpose* column, and rationale for why isolation matters to such
workloads — none of them a claim about what this project has built). Two more are disclaimers that
must survive: `loeres-roadmap-milestones-v1.md:730` and `docs/src/threat-model.md:82`, both stating
that a control *does not* establish high-throughput. Two more are RFC 008's own section title and its
node in the dependency graph, at `loeres-roadmap-milestones-v1.md:726` and `:1143` — historical
text, not claims. A reader who greps the word themselves will find **ten** occurrences, and every
one of them is deliberately kept.

- Adds `doc-currency`'s `SUITABILITY CLAIM` assertion: the safety-and-compliance vocabulary
  (`safety-relevant`, `safety-critical`, `medical iot`, `medical device`, `autonomous system`, and
  their variants) may not appear, case-insensitively, in any claim-making document — `README.md`,
  the five crate `README.md`s, `docs/src/introduction.md`, `loeres-requirements-v1.md`,
  `loeres-external-design-v1.md`, or `loeres-roadmap-milestones-v1.md`. `TERMS_OF_USE.md`,
  `docs/src/threat-model.md` and `docs/specs/loeres-reconciliation-traceability-v020.md` are
  excluded by rule, not convenience: a document whose purpose is to name a standard and disclaim
  it must be able to name it.

## [0.24.2] — 2026-10-31 — A sequence the repository holds, and a roadmap that cannot call a shipped release upcoming

**Release status:** released (tagged 2026-10-31, distributed 2026-10-31); published to crates.io

**RFC 053 — a sequence the repository holds.** RFC 047's phases — the order in which its
destination is approached — lived only in an untracked review file (`.gitignore:24`), yet a
`done/` RFC cited "Phase III" and "Phase V" by name: workflow held in a prompt, which this
project's working rule forbids. `rfcs/destination-sequence.md` is now the single, tracked
definition of the six phases, deliberately **not** an RFC — so revising which phase is next, or
what it costs, needs no amendment — with each phase's state one of three literals, `deferred`,
`scheduled` or `shipped`, checked by **equality**, never `contains`: the obvious word for an
unstarted phase, `unscheduled`, contains `scheduled`, which is the exact substring shape RFC
052's clause 5 shipped a defect through before this. `doc_currency.rs` gains one assertion,
reusing `link_audit::collect_md` and `check_rfcs::mask_code_spans` rather than a third file walk
or a second masker: every `Phase <roman-numeral>` reference anywhere in the tracked tree —
`done/` RFCs included, by design — must resolve to a phase the new file defines, every phase's
state must be one of the three literals, and a `shipped` phase must name at least one RFC that
resolves to a file in `rfcs/done/`. **Phase I is `shipped`, by RFCs 049, 050 and 051; Phases
II–VI are `deferred`.** Three stale claims recurring in `ROADMAP.md` — a hand-maintained RFC
range RFC 048 had already deleted from seven other documents, a shipped release still described
as upcoming, and the assertion that `README.md`'s headline still claims "high-throughput server
solving" (`grep -c -i throughput README.md` is `0`) — are deleted and replaced with a pointer to
the fields that already hold them, following RFC 048's own remedy rather than rewriting the
numbers. No crate, no public API, no new gate: this release is the patch already on `main`.

## [0.24.1] — 2026-10-31 — Documents that cannot quietly go stale, and tools installed by identity

**Release status:** released (tagged 2026-10-31, distributed 2026-10-31); published to crates.io

**No library code changed in this release.** `git diff 0.24.0..0.24.1 -- crates/` is empty: no
public API was added and none broke, which is why this is a patch. Everything below is
verification, documentation and CI — the claims this project's documents make about themselves,
moved from a person's memory to a gate.

**`tokio` advanced to `1.54.1` for RUSTSEC-2026-0386.** `cargo deny` began failing on `main`
after the advisory database picked up an `unsound` advisory against `tokio 1.52.3`:
`AsyncFd`'s safe constructors accept any `T: AsRawFd` without proof of ownership, so safe code
can build one from a closed or replaced file descriptor. **Loeres was never exposed.** `tokio`
is an optional dependency of `loeres-cluster` behind the default-off `async-tokio` feature,
declared with only the `rt` feature; `AsyncFd` lives in `tokio::io::unix` behind `net`, which
this workspace does not enable, and nothing under `crates/` names `AsyncFd` or `as_raw_fd`.
The `supply-chain` gate fails closed on an `unsound` advisory regardless of reachability
(RFC 026), which is why this is a version bump and not a justification. Root lockfile only —
`tokio` appears in none of the other seven.

**RFC 045 — gates that fire where they matter.** Of this project's twenty verification gates,
seventeen ran only on a tag push or when a human remembered to type `cargo xtask check` — not
for cost (the whole suite is three seconds warm against a `ci` workflow that already spent
three minutes), but because they were wired to the wrong trigger. `ci.yml`'s two
individually-named `xtask` invocations (`zero-bleed`, `supply-chain`) are replaced by the full
`cargo xtask check` aggregate, provisioned with the `thumbv7em-none-eabihf` target and pinned
`cargo-deny 0.20.2` (both already used elsewhere in this repository's workflows); `mdbook` is
**not** added, since a full `cargo xtask check` never invokes it — only `release-gate`'s
clean-extraction step does. `no-std.yml` and `msrv.yml` are unchanged: `no-std` is now covered
twice, which is cheap, and `msrv.yml` pins a toolchain the aggregate does not exercise. No new
gate added (architect review 106 §4's four proposed assertions are explicitly deferred to their
own future RFC). No library change, no version bump.

**A scheduled run was proposed for the twenty days `main` sat on a `supply-chain`-failing
lockfile, and the owner rejected it (RFC 045 Amendment 1).** Nothing was ever exposed — the
flagged `tokio` API was behind two default-off features this workspace never enables — and the
only window in which an advisory reaches a user is a release, which `release.yml` already gates
in full on every tag push. A timer would have run about twenty times against an unchanged tree
to report the same thing. In its place: `docs/src/development.md` and this release's
finalization checklist now state that advisory drift at cut time is expected, normal
maintenance, with the fix pattern named (a **scoped** `cargo update -p <crate>`, never a bare
one); and the handoff workflow documentation carries a standing line that a `supply-chain`
failure on a dependency a slice did not touch is not that slice's fault.

**What is deliberately exempt, written down rather than left to be inferred** (`docs/src/development.md`):
the RFC 028 archive anchor is hand-recomputed on purpose, not automated; `no-std`,
`panic-audit` and `check-public-api` cover only the three edge crates, leaving
`loeres-cluster` and `loeres-backend-std` with no equivalent assertion; only two targets (host,
`thumbv7em-none-eabihf`) are ever asserted; `size-budget`'s advisory label applies only to the
reported rlib composition figure, not to the pinned reference-instantiation delta it also
checks, which is enforced and fails the whole suite if the `size` tool is missing; and `bench`,
`throughput` and `lp` remain standalone commands, with `bench-baseline` the only part of that
picture a gate binds.

**RFC 046 (A) — pinned tools installed by verified hash, not rebuilt from source.**
`ci.yml`'s `gates` job spent `1m 56s` of its `2m 47s` compiling `cargo-deny` from a crate
version that pins the tool but not the compiler or image that builds it — the same asymmetry
RFC 028's hand-verified archive anchor already exists to close for this tree's own source, now
closed for the tools that run the gates too. A new composite action,
`.github/actions/install-pinned-tool`, downloads the pinned release asset into a fresh directory,
computes its SHA-256 and compares it against a table committed in the action itself — on
mismatch it prints both values and fails **before** extracting or executing anything in the
archive — then locates the binary by name (the two tools' archives have different internal
layouts) and puts it on `PATH`. Both hashes were downloaded and recomputed independently rather
than copied from the handoff; both match. The mismatch path was exercised directly, not merely
read: run against a deliberately wrong hash, the step fails at the comparison with no
`extracted/` directory ever created. `ci.yml`'s `gates` job now calls the action for
`cargo-deny`; `docs/src/development.md`'s exemption list gains a sixth item recording that no
gate re-checks a pin against upstream, and why that is acceptable (the failure mode is closed
and loud, not silent).

**Measured, not predicted, on the push that landed this**: `gates` went `2m 47s` → **`28s`**
(beating RFC 046's own "under a minute" estimate), the `ci` workflow total `2m 53s` → **`1m
10s`**, and the download-verify-install action itself — read from the run's own sub-second log
markers, not estimated — took **`355ms`** end to end. `release.yml` is not part of this entry;
see RFC 046 (B) below.

**RFC 046 (B) — the same action, `release.yml`'s two call sites.** `cargo +stable install
mdbook --version 0.5.4 --locked` and the equivalent `cargo-deny` line are replaced the same way,
in place, without reordering them relative to the steps around them — they no longer need the
Rust toolchain installed first, but keeping their position means a future diff against the
`0.24.0` cut's own step list stays readable. The "Record tool versions" step, which prints both
`rustc` versions, `mdbook --version` and `cargo deny --version` as the tracked record of what
ran at a cut, is byte-for-byte unchanged. A tracked test
(`release_workflow_selects_canonical_tags_and_pins_actions`) that asserted the literal old
`cargo install` line is updated to assert the new call sites instead, and a local composite
action is now correctly exempted from the SHA-pin check that still applies to every third-party
action in the file — a local action is pinned by being part of the gated commit itself. No tag
was created to test this; per RFC 046 §3.5, `release.yml`'s path cannot be exercised without
one, so its verification is the next real cut's `release-gate` run.

**RFC 046 (C) — assert the operative pin table, and stop telling a human to contradict it**
(review 109 F2, Amendment 1 S6). The two pinned hashes lived in three tracked places — this
RFC's own text, the implementation handoff, and `.github/actions/install-pinned-tool/action.yml`
— and only the third ever ran; nothing asserted that file still existed or still held the
reviewed bytes, so deleting it or flipping one hex digit would have passed every test and every
gate and failed only at a cut. The test B already touched now also asserts the action file
exists and that each pinned SHA-256 occurs in it **exactly twice** — the table comment and the
`case` arm — which also catches the two copies inside that one file drifting apart. Verified
directly: flipping one hex digit of one hash in a scratch edit drops its count from `2` to `1`
and fails the assertion with both numbers printed; the edit was reverted before committing
anything. Separately, two user-facing texts still told a human to obtain `cargo-deny` by version
number — `docs/src/development.md`'s local-install instructions, and
`xtask/src/checks/supply_chain.rs`'s own failure hint, the text a developer reads when the gate
reports the tool missing, which **named no version at all** and so was looser than the
documentation it should have agreed with. Both now say CI installs by verified hash with the
action's table as the authority, and both name the pinned version explicitly; `cargo install` as
a local convenience is kept, per RFC 046 §4 — the fix is not making a human run a curl-and-hash
incantation. No gate added, no pinned version changed, no tag created.

**RFC 046 (D) — assert the pinned *version*, not only the hash** (review 110 F4). (C) named the
pinned version everywhere a human is told to install the tool, which was right and moved the
same omission (F2) one level up: a version string nobody checks goes stale exactly as silently
as a hash nobody checks, and a stale version is worse than a vague one — it is confidently
wrong. The test already holding the hashes now also holds both version strings and asserts each
occurs in `action.yml`'s own pinned URL and in every file that claims it —
`docs/src/development.md`, `xtask/src/checks/supply_chain.rs`'s failure hint, and
`docs/src/recovery-roadmap.md`. Verified directly, one scratch edit per tool: bumping either
version string in one claiming file fails the matching assertion by name, then reverted before
committing. `recovery-roadmap.md`'s own narrative sentence about the release workflow was wrong
in two ways after RFC 046 landed — "action references are full reviewed SHAs" no longer covers
the two local `install-pinned-tool` references `release.yml` now holds, and "mdBook is pinned to
`0.5.4`" understated that this is now by verified SHA-256, not `cargo install --version` — both
corrected in place, in that document's own narrative register. The test renamed from
`release_workflow_selects_canonical_tags_and_pins_actions` to
`release_workflow_and_its_pinned_tool_table_match_what_was_reviewed`, since it now checks a file
shared by two workflows, not one workflow's own text. No gate added, no pinned version changed,
no tag created. **Two of the four version assertions this slice added turned out to assert
nothing — see RFC 046 (E) below, in this same unreleased version.**

**RFC 046 (E) — assert the claim, not the version string** (review 111 F5). Two of (D)'s four
new assertions checked whether a bare version string appeared anywhere in a file, and in two of
those files something unrelated keeps the string present regardless of what the real claim
says: `docs/src/development.md`'s own `cargo publish --dry-run` failure example quotes
`loeres`'s unrelated historical versions including `0.20.2`, and
`xtask/src/checks/supply_chain.rs`'s `tool_gate` test fixtures hard-code the literal string
`"cargo-deny 0.20.2"` twice. Both assertions passed while the real claim — the install command,
the CI-installs-by-hash sentence — could be silently wrong underneath them; a stale claim with a
green assertion is worse than no assertion, because it stops anyone from looking again. All four
are replaced with the exact claim each names: the whole pinned release **URL** in
`action.yml` (not the bare version, so editing the `case` arm alone while leaving the comment
table untouched can no longer pass), the exact `cargo install` command in `development.md` and
in `supply_chain.rs`'s hint, and the exact sentence in `recovery-roadmap.md`. Verified per
assertion, not per file: each of the six claims was broken individually, with every *other*
occurrence of that version in that file left untouched — including, for `development.md` and
`supply_chain.rs`, the unrelated occurrences that previously masked the defect — and each
failure named the broken claim by its own message before being reverted. (C)'s hash assertions
are unchanged; a hash cannot collide with unrelated prose the way a bare version number can, so
the exact-count form was already correct there. No gate added, no pinned version changed, no
tag created. Each of the six claims (D) named — the hash and the version, across
`action.yml`'s pinned URL, `development.md`, `supply_chain.rs`, and `recovery-roadmap.md` — is
now held by a predicate naming that exact claim. **`action.yml`'s own comment table, which
nominates itself as the source of truth over the upstream, unsigned `.sha256` sidecar, still had
two of its three columns — the asset name and the byte count — unheld; see RFC 046 (F) below,
in this same unreleased version.**

**RFC 046 (F) — hold the pin table's own asset-name and byte-count columns, and stop
certifying completeness** (review 112 F7, F8). `action.yml`'s pin table nominates itself as the
source of truth over the upstream, unsigned `.sha256` sidecar, but only its hash column was
held — by (C)'s exact-count-2 — leaving the asset-name and byte-count columns free to drift from
what RFC 046 §3.2 reviewed without failing anything; the operative `case` arm could stay correct
while the table lied about which asset was reviewed or how large it was. The test now adds, per
tool, a row predicate: locate the table's one row for that tool by its line prefix (never by
column padding, which the next realignment would legitimately change), require exactly one such
row before reading it — `find(...).unwrap()` would silently check only the first of two — and
require that row to carry the reviewed asset name, byte count, and hash, each a literal from
this handoff and never derived from the file it checks, with a failure message naming the cell
rather than the file. `action.yml:14-15` and `:25` restate parts of the table in explanatory
prose and stay deliberately unasserted — holding prose verbatim would fail the next person who
improves the explanation, for improving it rather than for getting the table wrong — and that
exemption is recorded beside the predicate itself, not in `docs/src/development.md`'s exemption
list, since it is a test-design note rather than a contributor-facing consequence. Verified per
cell, not per file: each of the six cells was broken individually, with the operative `case` arm
and the row's other two cells left untouched. Deleting a row, or editing its hash cell, also
drops that hash's occurrence count from 2 to 1, so (C)'s earlier assertion fires first and the
row predicate is never reached — a correct earlier detection of the same corruption, not a gap.
Reaching the row predicate itself takes a corruption that leaves (C)'s counts intact, and
architect review 113 §1 confirmed it against this test with three: swapping the two rows' hash
cells, so each row carries the other tool's reviewed hash while every count stays correct;
deleting a row while restoring its hash's count elsewhere, which fails the exactly-one-row
assertion by its own name with `left: 0` rather than indexing an empty vector; and duplicating a
row with a different hash in the copy, which fails it with `left: 2`. The first of those is a
table that lies about which hash belongs to which tool with no count anywhere in the file wrong,
which is the defect the row predicate exists for and the one (C) cannot see. (E)'s closing
sentence claimed every tracked claim was now checked by a predicate that names it; F7 is a
tracked claim that sentence was wrong about — the same shape as (D)'s "RFC 046 is complete" — so
it is removed above rather than amended, the same honest form (E) used for (D). No gate added,
no pinned version changed, no tag created. Whether RFC 046 is complete is for the architect to
judge against the tree; this entry states what (F) held and what it deliberately left
unasserted, not that claim.

**RFC 048 — one release list that cannot rot.** Seven tracked documents carried the same
hand-maintained sentence — *"Repository release `X` shipped `DATE` and carries RFCs
`NNN-NNN`."* — appended once per release on one run-on line. All seven stopped at `0.22.0`;
five releases shipped since (`0.22.1` through `0.24.0`) were missing from every one of them,
including all three normative apex specifications, a few lines from a machine-checked currency
block that was itself correct. `docs/src/threat-model.md` opened by naming `v0.20.0` and
repository release `0.20.2`, four releases behind the tree, in the one document a cautious
integrator reads to decide whether to trust this library. `cargo xtask check` passed throughout,
twenty gates, because nothing compared a document's release claims against the workspace —
`doc-currency` held a blocklist of specific stale phrases, not a comparison. The sentence is
deleted everywhere it was found — eight sites across the seven documents, forty-seven
occurrences of its leading phrase — except `CHANGELOG.md` itself (the record every other
document now defers to) and one historical mention in `docs/src/recovery-roadmap.md` (a past
recovery narrative, not a currency claim). The RFC 024 apex currency block — this tree's
identity, the release last reconciled against, and the implemented RFC scope, already
machine-checked across the three normative specs — now also covers `ROADMAP.md`,
`docs/src/introduction.md`, `docs/src/specifications.md`, and `docs/src/threat-model.md`: the
four current-facing documents that were making release-scope claims under no gate at all.
`docs/src/threat-model.md`'s opening sentence no longer names a version or a date in prose; its
disclaimers that this is not a formal security proof, safety certification, or release-readiness
claim are untouched, verbatim. `docs/src/introduction.md` has no `##` heading to place the block
before, as the handoff's placement table assumed for all four documents — reported here rather
than guessed around: the block sits immediately after the document's title instead, which this
entry records as a deviation from the handoff's literal instruction, not a silent fix.
`ROADMAP.md`'s preamble now names `rfcs/accepted/047-the-state-worth-aiming-at.md` as the
destination its milestones are milestones toward, without restating RFC 047's own goal sentence.
Verified against the committed tree, not by eye: the seven apex blocks are byte-identical under
the gate's own whitespace normalization, and five exercises — one per assertion, each in a
different one of the four new documents bar one repeat, each reverted — reproduce the gate's
`APEX RELEASE`, strict-inequality, stale-scope, `APEX MISMATCH`, and missing-marker failures by
name. No new gate, no new predicate, no pinned version changed, no tag created.

**RFC 049 — the README tells a user what to write.** `README.md`'s dependency snippet told a
user to write `version = "0.x"` for all four crates — a wildcard requirement, the exact form
`deny.toml:49` denies in this project's own manifests. It resolved correctly today and would have
kept resolving correctly until the first `0.25.0`, at which point `cargo update` alone would move
every reader of the snippet across a minor-compatibility boundary with nothing to warn them. The
snippet now pins each crate to `"0.24"`, the last released minor per the RFC 024/048 apex block,
with one sentence saying why a minor is named rather than left open. `## Quick Start` now opens
with the user's own instruction — the "choose by where the solve runs" table, the dependency
snippet, and the device control step — and the three contributor commands move to their own
`## Building from source` section below it; the README's own "Start here" line no longer says
"install" where the reader means *add the dependency* and the chapter means *clone the
repository*. `docs/src/getting-started.md` gains one paragraph saying it is a from-source tour
and pointing a library user at the README's snippet instead, by absolute repository URL rather
than a relative path: mdBook rewrites a relative `.md` target to `.html`, so a book-relative link
to a repository-root file resolves outside the rendered book and is dead there, while `link-audit`
resolves it against the repository and passes (architect review 117 F1, which also records that
no gate renders the book). `doc_currency.rs` gains one
assertion, joining the gate RFC 048 already keyed to the apex block rather than opening a new
one: every `version = "…"` inside a `toml` fence in `README.md` must equal `MAJOR.MINOR` of the
apex block's `Last reconciled repository release`, and no such requirement anywhere in
`README.md` or any `crates/*/README.md` may be a wildcard — `deny.toml`'s own rule, applied to
what this project tells a user to write. `docs/src/documentation-convention.md`'s tables are
updated to match: the Quick Start row now names the dependency requirement rather than a build
command, the build command's new home is recorded in the Setup row, and §5 lists the new
assertion beside the other README rows `doc-currency` already held. **Four sites remain**:
`docs/specs/loeres-external-design-v1.md:238,239,252,253` carry the identical wildcard in a
normative apex spec's own Public Import Model, measured by RFC 049 Amendment 1 and deferred to
the owner's choice of treatment — this slice does not touch them and the new assertion is scoped
to `README.md` and `crates/*/README.md` only, not to that file.

**RFC 051 — one import model, one requirement.** `docs/specs/loeres-external-design-v1.md`
§1.4's Public Import Model, a normative spec rather than an example, still named the same
`version = "0.x"` wildcard RFC 049 removed from the README — so the project gave two answers to
one question, in a document the README itself implements. Treatment B: the two `toml` fences keep
every crate name and every feature exactly as they were and drop the version requirement entirely,
each line ending in a comment pointing at `README.md`; one new sentence before the fences says the
import model fixes crates and features only, and that the version requirement's one home is the
README. `doc_currency.rs` gains one assertion, reusing RFC 049's `requirement_sites` scanner
rather than a second one: any `version = "…"` site anywhere in that file is a finding, naming the
line and the crate — a *correct* version is still a finding, because under treatment B no version
belongs there at all. `check_stale_ledger`'s separate, independently-ordered copy of the five
`crates/*/README.md` paths is retired in favor of RFC 049's `CRATE_README_PATHS`, so a future
sixth crate cannot fall outside one ledger while remaining inside the other; the only visible
effect is that findings naming more than one of those paths now print in a different order.
**The eight sites RFC 049 Amendment 1 measured are now all held** — no sentence beyond that: this
says nothing about any version claim outside those eight. No new gate, no pinned version changed,
no tag created.

**RFC 052 — a release table that cannot omit a release.** `docs/src/specifications.md`'s
`## Release currency` section carries a hand-read table, a crates.io paragraph, and (one file up)
a machine-held apex block, none of which were checked against each other or against
`CHANGELOG.md`'s own release-status record. One cell was already wrong: the `0.20.2` row's
`Shipped` cell read `released` where every other row names a date, and the blockquote above the
table did not say which date the column means. The cell now reads `2026-07-30`, the distribution
date — `0.20.2` is the one release this project has tagged and distributed on different days — and
the blockquote states the column's meaning. `doc_currency.rs` gains one assertion: the table's
versions are exactly the versions `CHANGELOG.md` marks released, in ascending order, each
`Shipped` cell matching that version's own `distributed` date; the last row's version matches the
apex block's last reconciled release, and each row's `Carries RFCs` maximum is non-decreasing and
never exceeds the apex block's own implemented-scope maximum — bounded and ordered, never equated,
because the apex scope runs ahead of every row during a release cut; and the crates.io paragraph
names the newest version `CHANGELOG.md` marks published, not the newest reconciled one, since five
of this project's own releases were distributed and never published. **The `Carries RFCs` column
is bounded and ordered by this gate, not verified**: nothing in this repository records which RFCs
a given release actually carried, so a row that understates its own scope by one RFC is still
invisible. No new gate, no pinned version changed, no tag created.

**RFC 052 corrections — clause 5's derivation did not hold what it said.** Its "newest published
version" was found by testing whether a status line *contains* `published to crates.io`, and
`not published to crates.io` contains that same substring: the derivation admitted an unpublished
release as published, and matched today's tree only because the newest release happens to be the
one that is published. No document was wrong as a result; the assertion was unsound in a way the
committed data could not expose. Four changes inside the functions that feed clause 5: a
released version's publication verdict is read from its status line's own final clause,
compared for equality against the two literals this project writes rather than searched for as a
substring, with a third phrasing failing closed rather than silently defaulting to "not
published"; the `distributed` date is read from the status line's parenthesised clause structure
rather than a second substring search, the same shape one clause to the left; a table whose
header cannot be found now raises one finding naming the header it looked for, instead of
clauses 1 and 5 each reporting every row as a derived, misleading symptom; and
`implemented_scope` is derived once in `validate_repository` and threaded to both callers that
need it, rather than being read from `rfcs/done/` twice and reporting a malformed file there
twice. Clauses 1-4's predicates, their messages, and all twelve of their existing tests are
unchanged. No new gate, no pinned version changed, no tag created.

**RFC 050 — a link the book can follow.** `link-audit` resolved every Markdown link relative to
the file that contains it and checked that the target exists in the repository — the wrong frame
of reference for a book chapter, whose rendered artifact is the published book, where nothing
above `docs/src/` exists and a relative `.md` target has been rewritten to `.html`. That let
`docs/src/getting-started.md` link the repository root's `README.md` in `e328aea`, pass every
gate, and 404 in the rendered book; it was corrected by hand in `438c5d3`, by building the book
and reading the rendered `href`. `link-audit` now also asserts, for every chapter under
`docs/src/`, that a relative link resolves to a path inside `docs/src/` itself — composing with
the existing repository-wide existence check rather than replacing it. A second fidelity defect
in the shared link scanner is fixed in the same slice: a link quoted inside backticks, as text,
was being resolved as though it were a real link, which cost RFC 049's own handoff three drafts
to word around; inline code spans are now excluded before a line is scanned for targets. **Both
assertions adopt with zero document changes** — the tree already satisfied them: of the relative
links in the book, none resolved outside it, and no tracked Markdown file anywhere quoted a link
inside a code span. No new gate, no library change, no version changed, no tag created.

## [0.24.0] — 2026-10-08 — A predicate that survives a bounded scalar, and a precision a caller cannot get wrong

**Release status:** released (tagged 2026-10-08, distributed 2026-10-08); published to crates.io

**If you use `Q32` with the constrained kernel, this release carries a correctness fix and
you must raise your requirement to get it.** The infeasibility-evidence predicate could
manufacture a false "this problem is infeasible" diagnosis under a bounded scalar; RFC 043 S2
fixes it. Because this is a minor, a dependency pinned at `loeres = "0.23"` resolves to
`>=0.23.1, <0.24.0` and **will not pick the fix up from `cargo update` alone** — move the
requirement to `0.24`. Nothing in this release breaks a caller: the `f64` path's comparisons
are bit-identical and the whole pinned conformance corpus is unchanged.

**RFC 043 S1 (+ A1) — the constrained kernel over `Q32`, measured across its documented
`FRAC_BITS` range.** RFC 041 S3 found that `has_infeasibility_evidence`'s cross-multiplied
comparisons can saturate under a bounded scalar and manufacture a false infeasibility
diagnosis; this slice measures whether a real constrained solve reaches that case, before S2
fixes the predicate's form.

- A tracked `#[cfg(test)]` harness (`xtask/src/checks/fixed_point_constrained.rs`, no gate, no
  reported command) confirms the constrained kernel compiles and runs over `Q32` in both the
  device and the cluster path, and re-runs the same 300-instance random corpus and 32-instance
  adversarial batch (16 feasible thin-sliver, 16 genuinely infeasible) at
  `FRAC_BITS ∈ {12, 16, 20, 24, 26, 28, 30}` — the type's full documented `1 ≤ FRAC_BITS ≤ 30`
  range, not the single precision (`20`) S1 first measured.
- **S1's "did not fire" was true only at `FRAC_BITS = 20`, not in general — the original
  entry overstated its own scope, and this corrects it rather than restating it.** At
  `FRAC_BITS = 24`, the genuinely-infeasible adversarial batch shows `infeasibility_evidence`
  disagreement in **both** directions (`Q32`-only on 1 of 16 instances, `f64`-only on 7 of
  16), contradicting the one-directional claim RFC 043 §2 drew from the `FRAC_BITS = 20`
  measurement. At `FRAC_BITS ∈ {26, 28, 30}` the `Q32`-only direction persists (1 of 16) and
  the `f64`-only direction does not recur; the mechanism behind this asymmetry is not
  established by this harness and is reported as open, not assumed.
- **A second, independent mechanism, needing no adversarial data at all.** The predicate's
  own constants are themselves built by repeated addition inside `Q32`'s documented range: at
  `FRAC_BITS = 26` the `100·final ≥ 99·midpoint` factor (`99/100`, measured directly via the
  kernel's own `scalar_from` formula, not assumed) degrades from `0.99` to exactly `1.0`;
  at `FRAC_BITS = 28` the `10·final ≥ 19·midpoint` factor (`19/10`) degrades from `1.9` to
  `1.0` as well — the exact band RFC 034 Amendment 1 already proved unsound, reached by
  construction rather than by any adversarial trajectory.
- On the random corpus, `Q32` also stops tracking the `f64`/exact-optimum reference at both
  ends of the swept range: 300 of 300 converged-but-wrong instances at `FRAC_BITS = 12`, 77 of
  300 at `16`, zero across `{20, 24, 26, 28}`, then 68 of 300 at `FRAC_BITS = 30` alongside 99
  of 300 `Err(Overflow)` outcomes (2 at `26`, 11 at `28`) as the representable range shrinks.
- The predicate's defect in isolation (independent of any real solve), on 200 000
  independently drawn snapshot quadruples per scale at `FRAC_BITS = 20` specifically: the
  false-negative column is empty at every scale there — a property of that one precision, not
  of the type in general, matching architect review 096 §0.1's finding at that precision only.
- No crate changed; no public API change. **Decision 1 revised: S2 is a correctness fix, not
  hardening against an unreached defect** — per `rfcs/handoffs/release-0.24.0/scope-and-decision-points.md`
  §3, architect review 097 ruled against "hardening" on exactly this evidence, now reproduced
  directly rather than taken on the architect's word.

**RFC 043 S2 (+ A2) — the predicate, reformulated by division.** `has_infeasibility_evidence`
(duplicated character-for-character in `crates/loeres-device/src/solve/constrained.rs` and
`crates/loeres-cluster/src/solve/constrained.rs`) no longer cross-multiplies. Both copies change
in step, per RFC 043 Amendment 2's three-part construction discipline:

- The two factors (`1.9`, `0.99`) are built by dividing `one()` down
  (`1.9 = one + (one − one/10)`, `0.99 = one − (one/10)/10`, new `infeasibility_factors`),
  never by multiplying a large integer up — the former `scalar_from(19)`/`scalar_from(99)`
  clamped before any arithmetic involving them ran, within `Q32`'s own documented range.
- The one upward build that remains — `10`, needed as a divisor — is checked for the clamp a
  monotonic accumulation of `one()` would never produce (`build_monotonic`, widened from the
  removed `scalar_from`): a step that fails to increase the accumulator means `n` is not
  representable, and the predicate returns `false` rather than building on a wrong value.
- The ratio itself goes through `DivisibleScalar::checked_div`, already present in the private
  helper's call sites; an `Err` — `midpoint == 0` or an unrepresentable quotient — yields
  `false`, the same "cannot tell, so no evidence" rule a failed constant build uses. The
  private helper's bound widens from `MetricScalar` to `MetricScalar + DivisibleScalar`
  (already present at every call site), a one-line change, not an API change.

Measured, not assumed: the full `conformance` corpus (both kernels, every pinned fixture) and
the RFC 037 `bench-baseline` device-profile harness both report figures **identical** to the
pre-change tree (`infeasibility_evidence` set on the same `2` of `17` constrained conformance
paths; the same `11` pinned counted-work points) — no `f64` verdict moved on any pinned case,
and the division's device-profile cost is within the existing baseline's tolerance, so no
fallback to the multiplicand form is needed.

**The fix changes which direction the predicate can be wrong in, and A2's full `1..=30` sweep
(re-run against this fixed predicate) measures the new shape — corrected below from an earlier
revision of this entry, which misstated both the onset and the direction (architect review 099
§1; the CHANGELOG is never edited once released, which is why this is fixed while `[0.23.1]` is
still unreleased).** Measured on the 16-instance genuinely-infeasible adversarial batch, across
all 30 precisions:

| | fabricated evidence | missed evidence |
| --- | --- | --- |
| before S2 | `1/16` at `FRAC_BITS` 24, 26, 28, 30 | `7/16` at `FRAC_BITS` 24 only |
| after S2 | `1/16` at `FRAC_BITS` 4, 5 | `4/16` at 21 rising to **`15/16`** across `FRAC_BITS` **21–30** |

The specific disagreement A1 found at `FRAC_BITS = 24` — evidence in both directions on this
batch — does not reproduce under the division form at that precision or any other: the
predicate never manufactures evidence from a saturated *comparison* any more. What it trades
instead is wider: `Q32`'s *inner* multiplier and violation snapshots themselves saturate, so the
ratio the predicate computes can read `≈ 1.0` (saturated/saturated) rather than the true, larger
value, and a true positive the predicate cannot represent as such is reported as no evidence —
missed evidence rises from `0/16` to `15/16` between `FRAC_BITS 20` and `24`, with onset at
**21**, not 27. **The reverse is not absent**: at `FRAC_BITS` 4 and 5 the division form still
fabricates one instance each, so "never the reverse" is false. S2 removed the fabricated
diagnosis from every precision a caller would plausibly choose (`7..=20`) and widened the loss
of true positives from one precision to ten, `7/16` to `15/16` — a trade this RFC accepts and
records as one, not a footnote: a fabricated "there is evidence this problem is infeasible"
misleads a caller about their problem, while missing the hint under-informs them about the
solver, and `infeasibility_evidence` is a hint, not a status. No new kernel API, no accessor —
closing this gap further is out of scope here, same as A1; RFC 043 S6 documents the usable band
this trade leaves (`7..=20`) in `Q32`'s own module doc.

A2's four other measurement-hygiene items on the same harness: the sweep now covers every
`FRAC_BITS` from `1` to `30`, not seven chosen points (`25` and `27` — the row where the
condition-3 factor was `1.6` under the old form — were the ones the seven-point sweep skipped);
`Q32`'s tolerance and `FRAC_BITS` are no longer coupled as one swept parameter — reproduced
independently under a fixed `1e-3` tolerance, the feasible-sliver batch's converged-status
mismatches flatten to a constant `8` across `FRAC_BITS 16`–`28` (not at `30`, an honest
addendum to the architect's claim rather than a restatement of it); the `converged_but_wrong`
classifier's absolute guard is now expressed in quantization steps (`> 1000` steps, chosen with
six orders of magnitude of headroom on both sides of the measured data) rather than a
precision-independent constant; per-instance lists are capped at the worst ten, sorted by
deviation; and the module doc now records that no single absolute tolerance is representable
across the documented range (`2.44e-4` per step at `FRAC_BITS = 12` to `2` at `30`).

**RFC 043 S6 — document the usable band.** `Q32`'s module doc (`crates/loeres/src/scalar/fixed_point.rs`)
now states the constrained kernel's measured `FRAC_BITS = 7..=20` band directly, with the full
disagreement table by region, in numeric order, with no region described as failing in a
direction no single precision in it actually exhibits: `1..=3` and `6` miss evidence only; `4, 5`
fabricate one instance each and nothing else; `7..=20` clean; `21..=23` rising missed evidence
(`4 → 7 → 7` of `16`); `24..=30` at `15/16`. For some instances at the coarse end (`1..=3`) a
constraint row quantizes to all-zero and the solve reports `InvalidInput` instead of a
comparison at all — stated as occurring for *some* instances, not the region failing outright,
since the same row's `15/16` missed-evidence count could not have been measured if it had. All
of this is named plainly as a measurement of one corpus against this one kernel, not a type
invariant, since the box kernel is sound at precisions this one is not.

A `#[cfg(test)]` harness test (`s6_missed_evidence_onset_grouped_by_sweep_cap`) groups the
existing missed-evidence figures by the adversarial batch's four sweep caps, now across
`FRAC_BITS 18..=24` — no new measurement. The onset tracks the cap, not a uniform threshold, and
the four numbers already collected support a bracket on `max|λ|` per cap, stated with its
assumption named rather than claimed as settled: **if** the onset is `max|λ|` crossing `Q32`'s
representable bound at a fixed precision, then for cap `1000` it lies in `(1024, 2048]`, for
`300` in `(512, 1024]`, and for both `65` and `100` in `(128, 256]` — a quantitative measurement
of the figure S1 reported as unobtainable through the public API, to within a factor of two,
per cap, from numbers the harness already prints. The assumption itself remains open.

**RFC 044 — a `FRAC_BITS` a caller cannot get wrong.** `Q32<const FRAC_BITS: u32>` had no bound
on `FRAC_BITS` beyond its module doc's stated precondition; outside the documented `1..=30`,
`Q32<31>` has a negative `one()` and `Q32<32>` has `one() == zero()`, both silently, with every
tolerance comparison and `is_finite()` guard still passing. A new **private** associated const,
`VALID_FRAC_BITS`, asserts the range at compile time and is forced in all four constructors
that can produce a `Self` (`zero`, `one`, `from_raw`, `from_f64` — `to_raw` and `to_f64` consume
one instead, so no fifth route exists). Privacy costs nothing: a downstream crate calling
`Q32::<32>::one()` still fails to compile with the same error below, and `Q32::<20>::one()`
still builds and runs — verified against a separate crate with a path dependency on `loeres`,
not inferred. An out-of-range instantiation fails to compile rather than silently misbehaving:

```text
error[E0080]: evaluation panicked: Q32's FRAC_BITS must satisfy 1 <= FRAC_BITS <= 30
   --> crates/loeres/src/scalar/fixed_point.rs:143:37
    | evaluation of `scalar::fixed_point::Q32::<32>::VALID_FRAC_BITS` failed here
```

`Q32<64>` and above was already a compile error (the scale shift itself overflows); this closes
the previously-silent `31..=63` window. The module doc's "nothing here enforces that at compile
time" is corrected, keeping the contrast with `OrderedScalar::clamp`'s `lo <= hi` (a genuine
runtime value, which this mechanism cannot and does not touch) rather than erasing it. **This is
deliberately not RFC 043 S6's `7..=20` usable band** — that is a measured property of one
kernel's behaviour on one corpus, this is an algebraic invariant of the type itself, and
asserting the narrower band would forbid box-kernel instantiations that are perfectly sound at
those same precisions.

**RFC 043 S3 — the checked-arithmetic tier question, answered.** RFC 041 S3 deferred whether a
future checked-arithmetic scalar tier is warranted to this release's trigger. `crates/loeres/src/scalar.rs`'s
module doc now answers it: no tier between `BaseScalar` and `AdvancedNumericalScalar` can report
whether a result was clamped in general, since `BaseScalar`'s arithmetic has no failure channel
by construction — but that is false for a construction known to be monotonic, which is the only
case a bounded-scalar kernel has needed so far, and RFC 043 S2's own `build_monotonic` detects
exactly that case through ordering alone, no new trait method and no new tier. S2 removes the
need for an overflow signal at that one site; it does not settle the general question. What
would: a kernel whose correctness needs an overflow signal for a construction that is not
monotonic, where neither the ordering trick nor an existing tier (`DivisibleScalar`,
`MetricScalar`) can help. Documentation only; no code change.

**RFC 043 S4 — the coarser-precision box-kernel measurement, and a step-relative threshold in
both harnesses.** `xtask/src/checks/fixed_point.rs` (RFC 041 S2's box-kernel demonstration) now
measures at a second, coarser `FRAC_BITS = 12` alongside the original `20`, on the same
300-instance corpus and seed. Both precisions are clean against both references. The
converged-but-wrong classifier's guard is now expressed in quantization steps rather than an
absolute constant, in this harness and in `fixed_point_constrained.rs` alike (RFC 043 Amendment
3 extended the requirement to both): the box kernel's own worst measured deviation is `≈47`
steps at *either* precision — `4.5e-5` at `FRAC_BITS = 20`, `1.1e-2` at `FRAC_BITS = 12`, the
same `47` steps read in absolute terms at each — confirming directly what the former absolute
`1e-3` guard would have misread: the `FRAC_BITS = 12` figure is `11×` past that constant while
being exactly as correct as the `FRAC_BITS = 20` one. `#[cfg(test)]`-only; no gate, no pinned
threshold beyond the step count itself.

**RFC 043 S5 — inherent `checked_add`/`checked_sub`/`checked_mul` on `Q32`.** Three new inherent
methods, returning `Option<Self>` — **not** a trait, not a tier, and no existing `BaseScalar`
implementor (including `Q32` itself) commits to anything beyond what it already implements; no
kernel in this crate calls them. `checked_add`/`checked_sub` report `None` exactly where
`BaseScalar::add`/`sub` would have saturated. `checked_mul` checks the **shift**, not the
product: the `i64` intermediate `(self.0 as i64) * (rhs.0 as i64)` can never overflow for two
`i32` operands (`i32::MAX² < 2^62`), so the only possible failure is the rescaled result
(`product >> FRAC_BITS`) leaving `[i32::MIN, i32::MAX]` — the same condition `BaseScalar::mul`
saturates instead of reporting. `check-public-api` and `published-metadata` both passed with no
specific commentary on the three new methods: `check-public-api` is a forbidden-token sweep over
public API source text, not an API-shape diff (the same reason it had nothing to say about RFC
044's associated const), so three `pub const fn … -> Option<Self>` signatures clear it with
nothing to flag.

**This slice performs the version bump.** Inherent `checked_*` methods are the first callable
API this release adds, so `0.23.1`'s placeholder becomes `0.24.0`: the workspace version and the
five internal `[workspace.dependencies]` pins, all eight lockfiles (scoped to only this
workspace's own packages — no third-party dependency moved), the three apex `This tree` fields,
and this heading. `Last reconciled repository release` stays at `0.23.0` throughout; RFC 024's
inequality is strict and the release has not happened yet.

## [0.23.0] — 2026-10-08 — A batch caller sees what the solve found, and a scalar that is not a float

**Release status:** released (tagged 2026-10-08, distributed 2026-10-08); published to crates.io

Repository release `0.23.0` carries the batch seam's constrained-solve detail (RFC 042),
and is a minor because that is a source break (see below). RFC 041 (a fixed-point scalar
baseline) targets the same release.

**A source break, and who it affects.** `loeres-cluster`'s `BatchItemOutcome<S>`, which
shipped with public fields and no `#[non_exhaustive]`, gains a field on its `Solved`
variant and the variant is now `#[non_exhaustive]`. **A pattern match on `Solved` without a
trailing `..` no longer compiles** (`error[E0638]`, plus `error[E0027]` naming the missing
field), and **constructing it by struct literal from outside the crate no longer compiles**
(`error[E0639]` — this fires regardless of whether every field is supplied, so a caller does
not see `E0063` here; that code is only possible from inside the defining crate). The
outcome is an *output* of `solve_batch`: add `..` to an existing pattern, or stop
constructing it directly (a test double should wrap the solve). Under Cargo's `0.x` rules
the minor is the compatibility unit, so a breaking change cannot ship as a patch — see
`docs/src/development.md`'s release version convention for what that does and does not
imply.

### RFC 042 — the batch seam carries what the solve found

- `BatchItemOutcome::Solved` gains `constrained: Option<ConstrainedBatchDetail<S>>`, read
  through the new `constrained_detail()` accessor: `projection_cap_hits`,
  `max_constraint_violation` and `infeasibility_evidence` for an item whose problem had
  linear inequalities, under the same heuristic warning `ConstrainedSolveRecord`'s own
  `infeasibility_evidence` carries (wrong in both directions, never for control flow).
  `None` means the item had **no** linear inequalities at all, distinct from `Some` with a
  zero violation, which means it had constraints and they were satisfied.
- A batch caller can now distinguish RFC 039's two non-convergence causes from the outcome
  alone: a nonzero `projection_cap_hits` means the projection's sweep cap bound; a zero one,
  on a `NotConverged` item, means the outer iteration cap did instead.
- `examples/cluster-qp-constrained` no longer says the batch seam carries status only; its
  captured output now shows the same detail on both paths.
- `Solved` is `#[non_exhaustive]` rather than following `SolveReport`'s private-field
  pattern (RFC 014 §311): Rust gives enum-variant fields no per-field visibility, so that
  pattern cannot be reapplied to the variant's own field list — only to a plain struct
  nested inside it, which `SolveReport` already is.

### RFC 041 — a fixed-point scalar baseline

RFC 001 reserved hooks for a non-float scalar family and none shipped. `fixed-point-hooks`, one
of the features RFC 036 registered as declared-but-inert, now gates something.

- **`Q32<const FRAC_BITS: u32>`** — a signed fixed-point scalar over an `i32` representation,
  with the fractional bit count a const parameter rather than baked in. Arithmetic is
  **saturating**, which RFC 001 §100 requires a bounded family to state: wrapping would silently
  return a wrong answer, and a type whose arithmetic may panic must not implement `BaseScalar`
  device-facing at all.
- **What it does not get, stated at the type.** `FiniteScalar` is satisfied *vacuously* — a
  fixed-point type has no NaN and no infinity, so all three predicates are constant. That means
  the solve kernels' **43 `is_finite()` guards across 12 files do not protect this family**:
  for floats they catch an overflow that became `±inf`, and `Q32` has no `inf` to become.
  `Q32`'s own documentation says so, because a reader who sees those guards would otherwise
  reasonably assume they apply.
- **`checked_div` keeps a failure channel.** Its documented trigger — a non-finite quotient from
  finite operands — cannot arise here, so `Q32` reports `Overflow` when the true quotient's
  magnitude does not fit instead, computed in `i64` and range-checked rather than saturated and
  reported as success.
- **`AdvancedNumericalScalar` is not implemented**, and that is deliberate: it would need a real
  fixed-point `sqrt`/`ln`/`exp`, which no shipped kernel requires.
- **Measured, not asserted.** The box kernel over `Q32<20>` on 300 random separable problems,
  including bounds-active geometries: 300 converged, **zero converged-but-wrong**, and `Q32`'s
  worst deviation from the exact optimum (`4.52e-5`) matched the `f64` solve's own deviation to
  five significant figures — so the error is `Q32`'s quantization step, not drift introduced by
  the saturating arithmetic.
- **No checked-arithmetic tier was added.** RFC 001 §100 sanctions one as the route for anything
  beyond saturating `BaseScalar`; the decision is recorded as "not yet", and explicitly as an
  absence of demonstrated need rather than a proof of safety — unlike RFC 039's decision, which
  rested on a structural guarantee. The constrained kernel over `Q32`, where the projection does
  far more arithmetic per iteration, is the named trigger to revisit it.

**The constrained kernel over `Q32` is not supported.** Only the box kernel is demonstrated.

## [0.22.3] — 2026-10-07 — A linear objective, answered honestly

**Release status:** released (tagged 2026-10-07, distributed 2026-10-07); published to crates.io

**RFC 038, an entry guide at every example.** Every example directory now has a
`README.md`, and `examples/` has an index.

- **A guide where the link lands.** The root README's example table links to each
  example's directory; GitHub shows a directory's `README.md`, and there was none, so a
  visitor following a link saw `Cargo.lock`, `Cargo.toml`, `src` and had to know to open
  the source. Each directory now carries a short guide: the problem it solves, how to run
  it, and where to read next. The three conformance examples say plainly that they are API
  artifacts rather than worked problems.
- **The problem statement cannot drift from the code.** A worked example's README problem
  paragraph is the second paragraph of its own module comment, and `doc-currency` compares
  them.
- **The example tables are checked in both directions.** Every directory under `examples/`
  must appear in the root README's table and in `examples/README.md`, and every row in
  either must name a directory that exists. `cluster-counted-work`, added in `0.22.2`, was
  listed in neither; the gate was built to fail on that and does.

No crate changed: no public API, no behaviour, no dependency, and no example's code or
printed output. `cargo xtask check` stays at twenty gates.

**RFC 039, what the kernel does with a linear objective.** The library used to tell an LP user
to go elsewhere. It was wrong, and thirteen documents said so — three of them this crate's own
published README and reference.

- **An LP (`Q = 0`) is solved soundly.** A `Converged` result is optimal regardless of
  curvature, because a fixed point of the projected-gradient map is optimal for a convex
  feasible set. Measured on 300 random instances: **zero** sub-optimal, worst deviation
  `6.08e-10` against an exact reference.
- **Convergence is still not guaranteed, for two reasons you can tell apart.** The projection's
  sweep cap can bind — nonzero `projection_cap_hits`, and raising `projection_max_sweeps`
  resolved every such instance. Or the outer iteration cap can, with **zero** cap hits, when a
  fixed step must cross a wide feasible region.
- **For the second, the step is the lever, and it has no ceiling.** A linear objective has no
  curvature to overshoot, so the step scale is bounded from above by nothing: it sets distance
  per iteration, and the count needed is about `extent / (α · |c|)`. One case that fails at
  `α = 0.3` after 50 000 iterations converges in **eleven** at `α = 1e5`, exactly.
  `suggested_step_scale` still refuses at `Q = 0` — there is no *curvature-derived* step — and
  now says what to do instead.
- **No dedicated LP algorithm was added**, and the decision is recorded with its evidence: the
  gap was documentation and guidance, not correctness.

**RFC 040, a device budget worth enforcing.** `size-budget` has reported the device artifact
advisorily since RFC 010 asked for a threshold. The figure it reported was the wrong one: of the
device rlib's 25 512 bytes, **23 845 are compiler metadata** and 193 are every other section,
because the device entry points are generic and a standalone build emits almost no code.

- `.text + .rodata` of a **reference instantiation that calls the kernel** is now measured
  instead — **10 736 bytes** at `(N, M) = (8, 4)`, release, `panic = "abort"` — and **enforced**
  against a pinned baseline with a bounded delta rather than an absolute ceiling nobody could
  justify. The delta fraction is interim and says so.
- The rlib figure stays, labelled advisory, with its composition stated so it cannot be
  mistaken for a device budget again.

**RFC 038, 039 and 040 change no crate behaviour and no public API.** `cargo xtask check` runs
twenty gates.

## [0.22.2] — 2026-10-07 — Measured effectiveness and cost

**Release status:** released (tagged 2026-10-07, distributed 2026-10-07); published to crates.io

**RFC 037, measuring effectiveness and cost.** The project's own question — *how effective
or powerful is this?* — now has an answer with its evidence attached, and the claim that
stood in for one is gone.

- **A new chapter, *How Effective and How Powerful*** (`docs/src/effectiveness.md`). It
  separates three things a single benchmark number would blur, and marks each: counted work
  is reproducible and checked against a real run; the truthfulness of `Converged` is
  checked against the solve records; wall-clock throughput is **not** reproducible and is
  labelled unchecked wherever it appears.
- **What the figures say.** Outer iterations are flat in problem size — 30 at four
  variables, 48 at sixty-four — and grow with how tightly the objective couples its
  variables: 25, 48, 232, 578, 989 as the off-diagonal goes 0.10 to 0.99 at a fixed size.
  So dimension drives memory and per-iteration work, while conditioning drives the
  iteration count. Device workspace size is exact: `(3N + 2M)·8 + 16` bytes.
- **How close to optimal.** For the four- and eight-variable cases the solver's answer is
  within `1.4e-10` and `1.6e-10` of the exact optimum, measured against an independent
  reference built for this purpose. Past eight variables no exact reference exists, and the
  chapter says so rather than leaving the absence to be read as a result.
- **The README no longer claims "high-throughput server solving."** That line is removed,
  not reworded: the throughput figure behind it moved by a third between runs on one host,
  and the line below it already summarised the project accurately. No performance claim now
  appears in the README or in any published crate.

**No crate changed.** No public API, no behaviour, no dependency: every line of RFC 037 is
in `xtask`, the book, an example and the README.

**Gates.** `cargo xtask check` now runs **twenty**. `bench-baseline` pins eleven
counted-work points on the host target, so a change that moves an iteration count fails
until someone re-measures and says why. `published-metadata` gained the two RFC 036
corrections this release carries: the packaged-source check is skipped as not-applicable
inside the release gate's own extracted copy, and an unusable `git` now fails it instead of
silently passing. Wall-clock time gates nothing, by design.

A patch release with no change to any crate, public API or feature. It changes the
`published-metadata` gate, which checks the package a crates.io user receives against
what git tracks (RFC 036).

- **An unusable git is now a failure.** If git is absent, broken, or the directory is not
  a repository, the packaged-source assertion fails and says so. Before this, the assertion
  was skipped and `cargo xtask check` still passed.
- **Another repository is still not applicable.** The clean extraction that `release-gate`
  makes inside this repository is reported as not applicable, in one line, with no finding.
- **The empty-tracked-`src/` case is covered end to end.** A crate with no tracked `src/`
  file fails the assertion by name.

**No public API changed.** `check-public-api` passes.

## [0.22.1] — 2026-10-07 — Visitor-facing documentation, and a package worth publishing

**Release status:** released (tagged 2026-10-07, distributed 2026-10-07); published to crates.io

Repository release `0.22.1` makes the landing page and the example set legible to a
visitor, and makes the examples maintained documents. RFC 035 is implemented and
moves to `rfcs/done/` with its release. **No crate behaviour changed in RFC 035**: no
line under `crates/` is part of it.

- **The README is a landing page.** It opens with a summary and features, carries a
  Quick Start example of under twenty lines, and links the book and the RFC index.
  The release bookkeeping that stood above the summary moved to one table in the book
  (*Specifications & RFCs*, release currency). The README is 100–200 lines, checked by
  `doc-currency`.
- **The README example is extracted, not written.** It is a marked region of the
  `device-mpc-step` example, copied verbatim, and `doc-currency` fails when the two
  differ by one character.
- **Two new examples, each naming the problem it solves before the types it uses.**
  `device-mpc-step` plans the moves of a process with an actuator limit (model-predictive
  control, on the device path). `cluster-capacity-dispatch` dispatches production units
  against a demand floor, and shows the shortfall when demand exceeds capacity (on the
  server path). Both are workspace-excluded with their own lockfiles.
- **A getting-started tutorial** is the first entry after the introduction: install,
  solve one problem, read the result, and change one thing.
- **A documentation convention** is in the book's maintainer section and linked from
  `CONTRIBUTING.md`. It states the four criteria for a new example, and the rule that a
  slice changing a public surface or a printed record says in its review request whether
  an example is affected.
- **The `examples` gate runs each example and checks captured output.** Each example
  must run to a successful exit. Every output block the book quotes is marked
  (`<!-- example-output: NAME -->`) and must be a contiguous, byte-for-byte run of that
  example's own output; a block with `...` in it is refused. The three blocks that
  elided lines are now complete.

**Lint-driven refactor, identical semantics (not a behaviour change).** The release gate
runs clippy with `-D warnings` on a floating `stable` toolchain, and rustc 1.99 deprecated
`AtomicU64::fetch_update`, which `loeres-cluster`'s model identity used. `next_model_identity`
now uses an explicit compare-exchange loop. It returns the value before the increment, as
before, and fails only at saturation; identities are issued in the same sequence. The
replacement `try_update` is not available on MSRV 1.85, so it was not used, and no
`#[allow]` was added. The MSRV and the toolchain pin are unchanged.

**RFC 036, the published artifact.** What a user can observe in the packages and the reference:

- Internal dependency requirements state the exact workspace version, `"0.22.1"`, instead
  of `"0"`. A published crate no longer advertises compatibility with siblings it cannot
  compile against.
- The Apache-2.0 text ships inside every crate.
- Each crate declares `keywords` and `categories`, so crates.io search can find it.
- `[package.metadata.docs.rs]` builds with all features, and each gated public item carries
  a feature banner, so the published reference shows the whole API.
- The packaged READMEs link the repository by absolute URL, so the links work away from
  GitHub. Their feature lists mark each feature as on or off, and mark the reserved ones
  as having no effect yet.
- `distributed` and `published` are separate words, and each release-status line says which
  hold. `0.20.2` is the newest published version.
- Two gates: `published-metadata` checks the packaged artifact, including that each crate's
  packaged `src/` matches what git tracks; `doc-build` builds the API reference under
  `-D warnings`. `cargo xtask check` now runs nineteen gates.
- The five rustdoc diagnostics are fixed.

**No public API changed.** `check-public-api` passes. The changes are manifests, package
contents, documentation and gates.

## [0.22.0] — 2026-09-24 — An honest infeasibility hint

**Release status:** released (tagged 2026-09-24, distributed 2026-09-24); not published to crates.io

Repository release `0.22.0` adds a heuristic hint that a constrained solve may be
infeasible, and is the first minor release since `0.21.0`. RFC 034 is implemented and
moves to `rfcs/done/` in this revision.

**A source break, and who it affects.** `loeres-cluster`'s `ConstrainedSolveRecord<S>`,
which shipped in `0.21.1` with public fields and no `#[non_exhaustive]`, gains a field
and is now `#[non_exhaustive]`. **Anyone who constructs a `ConstrainedSolveRecord` by
struct literal no longer compiles** (`error[E0063]` for the missing field; `error[E0639]`
now that the struct cannot be built by literal from outside the crate), and a
destructuring pattern without `..` no longer compiles either (`error[E0638]`). The
record is an *output* of `solve_constrained_projected_first_order_dyn`: stop constructing
it (a test double should wrap the solve), destructure with a trailing `..`, or read its
public fields, which is unaffected. Under Cargo's `0.x` rules the minor is the breaking
position, hence `0.22.0` rather than `0.21.4`. **No other type changed shape**: the
device's `ConstrainedSolveReport` keeps its `from_core` signature and gains
`with_infeasibility_evidence`; `BatchSolveReport`, `ProjectedFirstOrderSolveRecord`,
`DeviceSolveReport` and `SolveStatus` are untouched (a `SolveStatus::Infeasible` was added
during development and withdrawn before release).

**What the new field is, and is not.** Both constrained solve records now carry
`infeasibility_evidence: bool`, set at a stationary outer step only when the final
projection hit its sweep cap, the cap is at least 64 sweeps, the largest Hildreth
multiplier at the final sweep is at least 1.9 times its midpoint value, and the terminal
violation is not shrinking and exceeds `projection_tolerance`. It is a **heuristic, wrong in
both directions, and never a status**. Measured on random problems, it is set on about **3
in 100,000** feasible near-(anti)parallel trials and **2 in 10,000** feasible thin slivers
(wedges whose projection needs `10^6`-`10^7` sweeps, which no signal computed inside the cap
distinguishes from an infeasible system), and it misses most weakly infeasible systems: set
for 15% / 25% / 38% / 45% of random infeasible polytopes at caps of 100 / 300 / 1000 / 3000
sweeps, about 86% of the strongly infeasible ones and about 21% of the weakly infeasible ones
at 3000. Do not use it for control flow.

**No answer changes.** Every solve returns the same iterate and the same status as in
`0.21.3`; the field is additional information. The batch path carries the status only and
never carries the hint. The conformance corpus (smoke 24/24, extended 6/6, adversarial 26 of
31, the same five nearly-parallel fixtures) is unchanged in outcome, and its runner now also
reports on how many constrained paths the hint was set.

### RFC 034 — infeasibility evidence (S1, C1, C2, C3; a heuristic field, not a status)

- Both solve records gain **`infeasibility_evidence: bool`** (`ConstrainedSolveReport::
  infeasibility_evidence()` on the device, a public field on the cluster's
  `ConstrainedSolveRecord`), beside `projection_cap_hits` and `max_constraint_violation`. It
  is set at a stationary outer step only when **all five** hold (RFC 034 Amendment 1): the
  final projection hit `projection_max_sweeps`; the cap is at least 64 sweeps; `max|λ|` at
  the final sweep is at least 1.9 times its value at the midpoint sweep; the terminal
  violation is not shrinking between the two (`≥ 0.99 ×`); and it exceeds
  `projection_tolerance`. State is four scalar snapshots, no allocation. **The status is
  unchanged**: there is no `SolveStatus::Infeasible` (it was added in S1 and withdrawn in C2
  before any release, by Amendment 2), so an infeasible polyhedron is still `NotConverged` /
  `NoProgress` as RFC 033 leaves it, and the batch seam, which carries the status only,
  never carries the hint.
- **Source-breaking change (`loeres-cluster`):** `ConstrainedSolveRecord<S>`, which shipped in
  `0.21.1` with public fields and no `#[non_exhaustive]`, gains the field above, so **building
  one by struct literal no longer compiles** (`error[E0063]: missing field
  infeasibility_evidence`). It is now `#[non_exhaustive]`, so outside the crate it also cannot
  be built by struct literal at all (`error[E0639]`) and cannot be destructured without `..`
  (`error[E0638]`). *Affected pattern:* `ConstrainedSolveRecord { report, projection_cap_hits,
  max_constraint_violation, checked_scope, finite }` as an expression or a `let`/`match`
  pattern. *Fix:* the record is an output of `solve_constrained_projected_first_order_dyn`; stop
  constructing it (a test double should wrap the solve instead), and destructure with a trailing
  `..` or read the public fields (`record.report`, `record.projection_cap_hits`, …). Reading
  fields is unaffected. No other type changed shape: `ConstrainedSolveReport` (device) keeps its
  `from_core` signature and gains `with_infeasibility_evidence`; `BatchSolveReport` and
  `ProjectedFirstOrderSolveRecord` are untouched. Under Cargo's `0.x` rules this is a minor bump,
  so the release carrying it is `0.22.0` (RFC 034 Amendment 3).
- **A heuristic in both directions.** It misses most weakly infeasible systems (on random
  Farkas-certificate polytopes it is set for about 15% to 45% depending on the cap, and for
  about 86% of the strongly infeasible ones at a cap of 3000), and it is set on about `3e-5` of
  random feasible near-(anti)parallel trials and `2e-4` of thin slivers: feasible wedges whose
  convergence time exceeds the cap by orders of magnitude, which no signal computed inside the
  cap distinguishes from an infeasible system.
- The smoke infeasible fixture and the three exactly-cancelling adversarial fixtures declare
  `not-converged` / `no-progress` and assert `infeasibility_evidence = true`; the five
  nearly-parallel feasible fixtures assert `false`. The fixture schema gains the optional
  `[expected] infeasibility_evidence`.
- **Documentation (S2):** `TERMS_OF_USE.md`, both user guides, the crate READMEs, the kernels'
  rustdoc, the introduction, architecture and threat-model chapters and the conformance READMEs
  describe the field as a heuristic hint, **wrong in both directions**, with the measured rates
  (set on about 3 in 100,000 feasible near-parallel problems and 2 in 10,000 thin slivers;
  set for 15% to 45% of random infeasible polytopes depending on the cap) and the reason
  (a feasible wedge needing `10^6`–`10^7` sweeps is, at a cap of `10^4`, indistinguishable from
  an infeasible system). The earlier "one-sided" framing is gone. The example prints the field;
  the conformance runner reports on how many constrained paths it was set, and the
  barely-feasible fixtures assert it `false`.
- Rate tests bound the evidence's false-positive rate on ordinary and thin-sliver feasible
  polytopes (below `3e-4` and `1e-3` of trials; measured `3e-5` and `2e-4`).

## [0.21.3] — 2026-09-24 — Measured limits and a truthful `Converged`

**Release status:** released (tagged 2026-09-24, distributed 2026-09-24); not published to crates.io

Repository release `0.21.3` measures what the constrained kernels actually do on
hard geometry, and narrows what `Converged` claims. RFCs 031, 032 and 033 are
implemented and move to `rfcs/done/` in this revision.

**Two observable behaviour changes.** A `step_scale` at or above `2/L`, where
`L = maxᵢ Qᵢᵢ` is a lower bound on `λ_max(Q)`, is now rejected as `InvalidInput`;
it previously ran to the iteration cap and reported `NotConverged`. And a solve
whose **final** projection hit `projection_max_sweeps` now reports
`NotConverged` with `NoProgress` rather than `Converged`. **No answer changes**
— the kernel returns the same iterate and stops claiming it is the projection.
A caller who treats `NotConverged` as failure will see new failures on nearly
parallel constraint normals; those solves were previously reported as converged
while being as much as `1.3e-3` from the optimum.

The `extended/` and `adversarial/` conformance suites, staged as placeholders
since RFC 013, are populated, and every fixture now reports its outer iterations,
projection cap hits, terminal violation and deviation from the exact optimum.
The suites are **reported, not enforced**: neither is part of `cargo xtask check`.

**The adversarial suite ships failing 5 of its 31 fixtures, deliberately.** Four
are nearly-parallel-normal geometries whose optimum the projection does not reach
within its cap, and one binds the cap while landing within tolerance. That is a
measured limitation of the shipped kernels — the limitation RFC 027 §11.6 stated
without measuring — recorded rather than hidden.

`loeres::problem` gains `curvature_bounds` and `suggested_step_scale`: a
Gershgorin upper bound and a diagonal lower bound on `λ_max(Q)`, needing no
`sqrt` and no new scalar tier, licensing a provably safe step and a provably
divergent rejection with an honest indeterminate band between them.

Development toward the next release.

### RFC 033 — an exact projection is part of the `Converged` claim

- Both constrained kernels now report `Converged` only when the **final** outer
  iteration's projection returned without hitting `projection_max_sweeps`; otherwise
  `NotConverged` with `NoProgress`. This joins the two existing requirements — feasible
  (RFC 027 Amendment 5) and stationary at the final iteration (RFC 029) — so `Converged`
  is now three claims together. It applies to the early exit on both kernels and to the
  device's `ConstantIteration` return. `projection_cap_hits` still counts every capped
  projection, early ones included, and only the final one decides the status.
- **A status some callers currently see as `Converged` becomes `NotConverged` on hard
  geometry — nearly parallel constraint normals — and no answer changes.** The RFC 031
  adversarial suite showed solves that were feasible, stationary, reported `Converged`,
  and up to `1.3e-3` from the exact optimum. The kernels still return the same point; they
  no longer claim it is the projection. Callers who treat `NotConverged` as failure will
  see new failures on such geometry, and should read `projection_cap_hits` and
  `max_constraint_violation` on the typed entrypoint. Smoke, extended and every feasible
  fixture without a capped final projection are unchanged.
- The five RFC 031 nearly-parallel fixtures that declared `converged` now declare
  `not-converged` / `no-progress`, so `status_match` passes on all 31 adversarial fixtures;
  their expected solutions, tolerances and caps are untouched and four still fail
  `solution_within_tolerance`, which this change does not improve.
- `TERMS_OF_USE.md`, both user guides, the crate READMEs and the kernels' rustdoc state the
  three requirements together. RFC 027 §0.5.4's claim about the batch seam is superseded
  by RFC 033 §6, not edited (RFC 027 is in `done/`).

### RFC 032 S2 — kernel validation, and the docs

- Both constrained kernels now reject `step_scale >= 2/L` (`L = maxᵢ Qᵢᵢ ≤ λ_max`) as
  `InvalidInput`, an `O(n)` diagonal scan. This is a **behaviour change**: a step that could
  never converge was previously accepted and reported `NotConverged` after running to the
  cap. The indeterminate band `2/U ≤ step_scale < 2/L` is accepted unchanged, and `L = 0`
  never rejects. The check is structural, so `TrustedByCaller` does not skip it. The RFC 006
  and RFC 016 box kernels are unchanged.
- **Two RFC 029 device tests were re-based**, not weakened: they diverged through a diagonal
  `Q` at a step at or above `2/λ_max`, which is exactly what is now rejected (for a diagonal
  `Q`, `L = λ_max`, so every divergent step is provably divergent). They now diverge through
  a non-diagonal `Q` whose step lies in the indeterminate band, with the same eigenvalue
  factors, and the mid-run dip is asserted from a kernel-free simulation. Both still fail
  against the set-once revert.
- `TERMS_OF_USE.md`, both user guides, the crate READMEs and the kernels' rustdoc replace
  "no convergence rate is claimed" with what each bound licenses (including that the middle
  band is accepted without a claim) and the *form* of the rate; no numeric rate is stated,
  because the library computes neither `λ_min` nor `λ_max`.
- The cluster README, user guide and kernel rustdoc note that `m = 0`, while the RFC 016 step
  operation for operation, additionally validates `step_scale` against `2/L`, so a provably
  divergent step is rejected where RFC 016 would run to its cap.
- The conformance runner's difficulty report gains the deviation from the exact optimum
  (reporting only), because cap hits alone cannot judge a step rule.
- Measured effect on the corpus: none. The per-fixture output of smoke, extended and the
  adversarial suite is identical before and after, as RFC 032 §4 predicts: every fixture
  already uses a step below `2/U`.

### RFC 032 S1 — curvature bounds and a suggested step

- `QuadraticProgram` gains two provided methods (additive; the trait is
  blanket-implemented, so neither can be overridden). `curvature_bounds()` returns a new
  `#[non_exhaustive]` `CurvatureBounds<S>` with `lambda_max_upper = maxᵢ Σⱼ |Qᵢⱼ|`
  (Gershgorin, `≥ λ_max`) and `lambda_max_lower = maxᵢ Qᵢᵢ` (`≤ λ_max`);
  `suggested_step_scale()` returns `1 / lambda_max_upper`, a step provably inside the
  convergent interval `(0, 2/λ_max)`: always safe, never optimal. They need only
  `abs`, `add`, `mul`, `max` and one checked division: no new scalar tier, no square
  root, no iteration. Both assume `Q` is symmetric positive semidefinite, the existing
  unverified caller precondition. Nothing calls `suggested_step_scale` on the caller's
  behalf, and the kernels are unchanged in this slice.
- Tested against an independent power-iteration `λ_max` over 600 random non-diagonal PSD
  matrices (`L ≤ λ_max ≤ U` every time), including that the suggested step contracts.

### RFC 031 handoff 5a (F1) — a box-interacting adversarial family

- Five new adversarial fixtures (`qp-adv-box-row-*`, 2 to 4 dimensions) each have a
  constraint row **and** a box face active at the optimum, including two whose target
  lies inside the box and only meets a face after the row projection has moved the
  iterate. Every other adversarial geometry uses a box wide enough never to bind, which
  hid a plain `clamp` in place of the box Dykstra increment from smoke, the adversarial
  suite and the randomized cluster tests alike (architect review 067). With that defect
  injected the five new fixtures all fail, and all pass on the unmodified kernels. Expected
  values come from the same exact rational reference; the suite is still reported, not
  enforced, and the five nearly-parallel failures are unchanged.

### RFC 031 S2 — the adversarial suite

- `cargo xtask conformance --suite adversarial` runs 26 schema-3 fixtures, one family
  per property RFC 027 §11.6 names as hard: nearly parallel constraint normals (nine
  angles, smallest `atan(0.001)`), degenerate boxes (including `lo == hi` on every
  coordinate), ill-conditioned `Q` (condition numbers 10 to 1000), barely feasible regions
  (volume down to `1.7e-16`) and exactly cancelling infeasible geometry (each with a
  Farkas certificate). Expected values come from an exact rational active-set reference
  and are cross-checked on every `cargo test`; none was read off a kernel. The suite is
  reported, not enforced.
- **Finding, not fixed:** 5 of the 26 fixtures fail. All are nearly parallel normals at
  angles of 0.01 rad or less: the projection hits its sweep cap, the returned point is
  feasible but up to `9e-4` from the exact projection, and the solve is still reported
  `Converged`. This is RFC 027 §11.6's "nearly parallel constraints can make the inner
  cap bind", now measured; it is reported to the architect and no fixture or tolerance
  was adjusted. No kernel, crate or dependency changed.

### RFC 031 S1 — difficulty reporting and the extended suite

- The conformance runner now reports, per solve path and per fixture, the outer
  iterations executed against the configured cap and, for the constrained kernels, the
  `projection_cap_hits` and the terminal `max_constraint_violation`, with a per-suite
  aggregate (including the projection cap-hit rate). It is reporting only: no pass
  criterion, threshold or budget was added, and `cargo xtask conformance` still prints
  `24 total / 24 passed / 0 failed`.
- `cargo xtask conformance --suite extended` runs six new schema-3 fixtures at
  `n = 4` to `12` and up to six halfspaces (device and cluster where the device kernel is
  instantiated for the shape, cluster only otherwise). Expected values come from an exact
  rational active-set reference, cross-checked on every `cargo test` by a second `f64`
  implementation; none was read off a kernel. The suite is reported, not enforced, and
  `cargo xtask check` still runs smoke only.
- Outside smoke, a fixture's `quadratic_diag` may be any positive diagonal, and
  `[expected]` may carry an `infeasibility_certificate` (a Farkas certificate) that a test
  checks. No kernel, crate or dependency changed.

## [0.21.2] — 2026-09-24 — Enforced differential testing

**Release status:** released (tagged 2026-09-24, distributed 2026-09-24); not published to crates.io

Repository release `0.21.2` makes randomized differential testing of numerical
kernels an enforced gate. RFC 030 is implemented and moves to `rfcs/done/` in
this revision.

`cargo xtask check` is seventeen gates: the new `differential` gate asserts that
every numerical solve kernel carries a randomized differential test against an
independently constructed exact reference, or an explicit reasoned exemption,
and fails closed on a missing row, a row naming no entrypoint, a missing
`#[test]`, or an empty reason. The two projected-first-order box kernels, which
had 23 and 30 tests between them and none differential, are retrofitted.

The motivation was measured rather than assumed: during `0.21.1` a constrained
kernel returned a wrong projection on 20.6% of random feasible polytopes while
reporting `Converged`, and passed every unit test, every gate and the conformance
corpus, because its fixtures all used a single constraint. A fixture corpus tests
answers; a randomized differential test tests the formulation.

**No production code, public API, behaviour, feature or dependency changed.**
Everything under `crates/` in this release is test code. A consumer upgrading
from `0.21.1` observes nothing different; what changes is what the project can
detect about itself.

### RFC 030 S1 — the `differential` gate

- `cargo xtask check` gains a seventeenth gate, `differential` (also runnable as
  `cargo xtask differential`, and part of the `release-gate` developer suite). It
  asserts that every numerical solve kernel carries a randomized differential test
  against an independently constructed exact reference, or an explicit reasoned
  exemption. A const-table registry in `xtask/src/checks/differential.rs` names each
  entrypoint, its test file and test, and the mutation the test detects. The gate
  discovers `pub fn solve_*` entrypoints in `loeres-device` and `loeres-cluster`
  (including inside `mod owned`) and fails closed on: an entrypoint with no row, a row
  naming no entrypoint (reported separately), a duplicate row, a missing test file or
  `#[test]` function, an empty exemption reason, or an empty `detects`.
- It checks that the discipline is present, not that it is sound: judging a
  reference's independence is left to architect review (RFC 030 §8).
- The RFC 006 and RFC 016 rows started `Exempt` ("retrofit pending") and moved to
  `Differential` in the same change as each retrofit (S2, S3 below).

### RFC 030 S2 — randomized differential test for the RFC 006 device kernel

- `solve_projected_first_order` gains `random_separable_quadratics_match_the_exact_box_minimiser`:
  400 seeded random separable quadratics (`N = 3`, per-coordinate curvature, per-coordinate
  non-uniform bounds) compared with the closed form `clamp(tᵢ, loᵢ, hiᵢ)`, asserting
  `Converged`, agreement within `1e-6` **and** feasibility. Its registry row moves from
  `Exempt` to `Differential`. It detects a kernel that clamps every coordinate to
  coordinate 0's bounds, which every existing box test survives. No kernel behaviour,
  signature or dependency changed.

### RFC 030 S3 — randomized differential test for the RFC 016 cluster kernel

- `solve_projected_first_order_dyn` gains
  `random_separable_quadratics_match_the_exact_box_minimiser`: 400 seeded random
  separable quadratics over `DenseVector` at runtime dimensions 1 to 6, with
  per-coordinate weights and non-uniform bounds, under `ValidateAllInputs`, compared
  with `clamp(cᵢ, loᵢ, hiᵢ)`, asserting `Converged`, agreement within `1e-6` **and**
  feasibility. Its registry row moves from `Exempt` to `Differential`, so the gate has no
  remaining retrofit-pending row. No kernel behaviour, signature or dependency changed.

## [0.21.1] — 2026-09-24 — Constrained quadratic programming

**Release status:** released (tagged 2026-09-24, distributed 2026-09-24); not published to crates.io

Repository release `0.21.1` is the first capability release after the `0.21.0`
consolidation baseline. RFCs 027, 028 and 029 are implemented and move to
`rfcs/done/` in this revision.

`loeres::problem`, reserved since v0.6, now defines a storage-agnostic
quadratic-program contract, and the device and cluster projected-first-order
kernels solve `lo ≤ x ≤ hi, Ax ≤ b` by bounded Dykstra projection over `m + 1`
sets — each halfspace its own set carrying a scalar Hildreth multiplier, the box
its own set with an `n`-length increment. The conformance corpus grows from 12
fixtures to 24, adding an `m0_identity` category that runs every existing solve
fixture through the constrained cluster kernel with `m = 0`.

Both convergence claims are now truthful about the returned iterate. `Converged`
means feasible within `projection_tolerance` (RFC 027 Amendment 5), and under
`ConstantIteration` the criterion is evaluated at the final iteration rather than
latched from an earlier one (RFC 029). Release evidence additionally records the
uncompressed tar SHA-256 as the cross-environment identity of the source artifact
(RFC 028), because the compressed digest is not expected to reproduce across
environments.

RFC 028's fourth exit criterion is satisfied by this release, and confirms the
finding that motivated it. For revision `8cd6da9`, tagged CI and a local run
produced **different** archive digests — `d0f5af99…3a62` in CI against
`b33100d9…d561` locally — while the uncompressed tar SHA-256 was **identical**:
`10facd1444a155588363cd980ced4ed00c39ea816bfca8f9d727f045a7fb84b1`. A consumer
verifying a rebuild compares that value, not the compressed digest.

What this release does **not** add: LP or SOCP solving, interior-point or ADMM
methods, infeasibility *detection*, any convergence-rate guarantee, bitwise
device/cluster parity, or a batch seam exposing the constrained record's two
honest fields. The public API is additive; no existing signature changed and no
dependency was added.

### RFC 028 — cross-environment archive identity anchor

- `0.21.0`'s release gate produced different archive SHA-256 digests in CI and
  in a local run of the same revision, even though the tracked content
  manifest and the uncompressed tar stream were byte-identical; only gzip
  output differed by implementation and level. `EVIDENCE.md` now also records
  **Uncompressed tar SHA-256**, computed from the archive the gate itself
  produced — `gzip -dc` piped straight into `sha256sum`, no shell string, no
  second `git archive` run — and states which digest answers which question:
  the uncompressed digest is the cross-environment identity of the source
  artifact's content and layout, and the archive digest identifies this
  build's bytes and is not expected to reproduce elsewhere.
- A unit test compresses the same ≥ 64 KiB input at gzip levels `-1` and `-9`,
  asserts the archive digests differ as a stated precondition, and asserts the
  uncompressed digests are equal. A second test asserts a non-gzip input fails
  closed rather than yielding a partial digest.
- No workspace dependency added; hashing stays on the existing `sha256sum`
  convention and decompression on `gzip`, already required because extraction
  uses `tar --gzip`. `ToolVersions` gains `gzip --version`.

### RFC 027 S1 — quadratic-program contract in `loeres::problem`

- `loeres::problem`, reserved since v0.6, now defines the storage-agnostic
  quadratic-program contract: `QuadraticObjective` (`Q`, `c`), `BoxBounds`
  (`lo`, `hi`), `LinearInequalities` (`A`, `b`), and `QuadraticProgram`,
  implemented automatically for any type with all three. Everything is reached
  through the RFC 002 access traits: no layout, no allocation, no `dyn`.
- A provided first-order oracle `gradient_into` computes `∇f = Qx + c` in a
  documented, fixed accumulation order, and `QuadraticProgram::shape` checks
  structure only — numeric validation stays with the kernels under RFC 012.
- A static (`FixedMatrix`/`FixedVector`) and a dynamic
  (`DenseMatrix`/`DenseVector`) program satisfy the same traits in tests that do
  not import each other's backend.
- No kernel consumes the contract yet; RFC 027 S2 and S3 add the constrained
  device and cluster kernels. `Q` symmetry and positive semidefiniteness remain a
  caller precondition, and LP is expressible but not solved.

### RFC 027 S2 — constrained projected first-order device kernel

- `loeres-device::solve::solve_constrained_projected_first_order` extends the
  RFC 006 kernel to `lo ≤ x ≤ hi, Ax ≤ b` via a bounded Dykstra projection over
  `m + 1` sets (RFC 027 Amendment 3): each halfspace is its own set, its
  increment stored as the scalar Hildreth multiplier `λᵢ`; the box is the one
  remaining set, exact `clamp` with its own `n`-length increment (architect
  review 043 R1). There is no polyhedron-level increment vector. Consumes
  `loeres::QuadraticProgram` directly; `step_scale` is its own parameter,
  since the contract carries none (RFC 027 §0.2.1).
- The projection stops only when the iterate's change, the multipliers'
  change, **and** the terminal constraint violation are all within
  `projection_tolerance` in the same sweep — a dual method may not be stopped
  on the primal iterate alone. Multipliers persist for the whole projection
  call. An infeasible polyhedron needs no special handling: it runs to
  `projection_max_sweeps` and reports `projection_cap_hits > 0` and its true
  `max_constraint_violation`.
- `ConstrainedProjectedWorkspace<S, N, M>` (`M ≥ 1`, const-asserted; a device
  problem with no inequalities uses the RFC 006 entrypoint), footprint
  `(3N + 2M)·size_of::<S>() + header` as RFC 027 §11.4 states.
  `ConstrainedSolveConfig` adds `projection_max_sweeps` and
  `projection_tolerance`; the cap must suit the tolerance (roughly 2700 sweeps
  at `1e-12` on the review-054 polytope). `ConstrainedSolveReport` adds
  `projection_cap_hits` and `max_constraint_violation`.
- The first submission implemented Dykstra over two sets with a single Hildreth
  pass per sweep, which double-counted the polyhedral correction and returned
  a wrong projection on about 20% of random feasible polytopes while reporting
  `Converged`. Every earlier functional test used a single constraint, where a
  single pass is exact. Tests now include the review-054 regression case, a
  two-active-constraint vertex, a constraint that flips from active to
  inactive, a feasibility assertion in every feasible-problem test, and a
  randomized differential test against an exact active-set reference.

### RFC 027 S3 — constrained projected first-order cluster kernel

- `loeres-cluster::solve_constrained_projected_first_order_dyn` is the device
  kernel's algorithm over runtime-sized storage: bounded Dykstra over `m + 1`
  sets, multipliers persisting for the whole projection call, no
  polyhedron-level increment, and the three-part stopping rule (RFC 027
  Amendment 3). It consumes `loeres::QuadraticProgram` through the RFC 002
  access traits, so `A` may be dense or sparse; it reads `A` only through
  `MatrixAccess::get` and needs no contiguous fast path.
- `ClusterConstrainedWorkspace` (allocated once for `(n, m)`; `m` may be zero),
  `ConstrainedProjectedConfig`, `ConstrainedSolveRecord`
  (`projection_cap_hits`, `max_constraint_violation`, plus RFC 016's validation
  evidence), and `ClusterConstrainedJob` for the `ClusterJob` seam beside RFC
  016's adapter.
- `m = 0` is accepted at runtime (a zero-row `MatrixAccess`, canonically core's
  `MatrixView` over an empty slice) and short-circuits to the single exact box
  projection with no sweep. It is bit-identical to RFC 016 on five fixtures when
  the oracles coincide (`Q = I`).
- Validation per RFC 012/016: structural checks always; finite scans of
  `Q, c, A, b, lo, hi, x₀` skippable under `TrustedByCaller(FINITE)`; in-loop
  non-finite values are `NumericalDomain` and never skippable.
- Tests include the review-054 regression case, a vertex, an activity flip, and
  randomized differential tests against an exact active-set reference at
  `N = M = 2` and `N = M = 3`.

### RFC 027 S4 — constrained-kernel conformance

- `cargo xtask conformance` (smoke) grows a `m0_identity` category: every
  existing schema-1/2 solve fixture is also run through the constrained *cluster*
  kernel with `m = 0` and the fixtures' own oracle, and must be identical to
  RFC 016 up to the sign of zero — numeric equality plus a NaN check, never raw
  `to_bits()` (RFC 027 Amendment 4). A new `pfo-box-zero-coordinate-001` fixture
  keeps the zero-coordinate case in the corpus.
- New schema-3 fixtures run `m ≥ 1` polyhedra at dimension 2 and 3 with 1–3
  halfspaces through the constrained device **and** cluster kernels against
  closed-form optima (each derived and KKT-checked in its own comment), plus an
  infeasible polyhedron asserting `projection_cap_hits > 0` and a violation that
  does not shrink at ten times the sweep cap, an all-zero constraint row
  (`InvalidInput`), a trust-skip case, and a hot-loop NaN under trust
  (`NumericalDomain`). A `feasibility_within_tolerance` category asserts that a
  feasible fixture's returned point satisfies its own constraints.
- A host property test runs random feasible polyhedra at every instantiated
  shape and asserts the constraints hold within `projection_tolerance` and the box
  exactly, on both kernels.
- `loeres-cluster` gains a `[dev-dependencies]` entry enabling
  `loeres-backend-std/sparse` for its tests only, and a test that solves over a
  real CSR `A`, bit-identical to the same `A` stored densely. The normal and
  build feature graphs of `loeres-cluster` are unchanged.
- The S3 bit-identity test now uses the same numeric-equality rule and adds
  review 056's zero-coordinate reproducer.

### RFC 027 S4 corrections — `Converged` means feasible (Amendment 5)

- Both constrained kernels now report `Converged` only when the outer step is
  stationary **and** the terminal constraint violation is within
  `projection_tolerance`; otherwise they report `NotConverged` with
  `TerminationReason::NoProgress`. Before, an infeasible polyhedron settled on a
  fixed point of the capped projection map and was reported `Converged`. This
  applies to the early exit on both kernels and to the device's
  `ConstantIteration` return. Feasible results, `projection_cap_hits` and
  `max_constraint_violation` are unchanged.
- `qp-linear-2d-infeasible-001` asserts `not-converged` / `no-progress`, and the
  fixture schema's `not-asserted` status escape hatch is removed.

### RFC 027 S5 — documentation, example, and follow-ups

- New `examples/cluster-qp-constrained/` (workspace-excluded, own lockfile, on the
  `examples` gate): a `QuadraticProgram` with box and linear-inequality
  constraints solved through the cluster kernel, printing the terminal constraint
  violation beside the status for a slack, an active, and an infeasible polyhedron,
  and showing that the batch seam carries the status only.
- RFC 027's disposition is recorded across the requirements (§5.1.3: PF-002
  implemented, PF-001 contract-only and not solved, PF-003 unchanged), the external
  design (§3.2: the trait satisfies the `DynamicQp` category, the builder is
  deferred), the crate READMEs and rustdoc, both user guides, the architecture,
  threat-model, verification and development chapters, `TERMS_OF_USE.md`, and the
  roadmaps. §11.6's limitations appear in every user-facing surface, and
  `Converged` is documented as meaning feasible within `projection_tolerance`.
- The apex external design's stale "records convergence internally" sentence for
  `ConstantIteration` now states the RFC 029 behaviour (review 059 F1).
- A device test pins a run whose largest coordinate change dips within tolerance
  mid-run and rises again, so a narrowing to "distrust only the first iteration"
  cannot reintroduce the sticky-flag defect (review 059 F2).
- The version-bump procedure now takes four lockfile updates (one per excluded
  example plus the workspace).
- Review 060 corrections: the second stale "records convergence internally"
  sentence in the external design's constant-iteration table now states the RFC 029
  behaviour; the cluster README and user guide no longer claim `m = 0` is identical
  to RFC 016 for every `Q` — it is the same step operation for operation, identical
  up to the sign of zero only when the two oracles coincide (`Q = I`, `c = -t`), and
  within tolerance otherwise (RFC 027 §0.2.5).

### RFC 029 — terminal convergence, not sticky convergence

- Under `TimingMode::ConstantIteration` both device kernels
  (`solve_projected_first_order` and `solve_constrained_projected_first_order`)
  now evaluate the convergence criterion at the **final** iteration. Before, the
  status came from a flag set the first time an outer step fell within tolerance
  and never cleared, so a run that stepped within tolerance once and then
  diverged was reported `Converged`; `converged_at_cap` is now a claim about the
  returned iterate. This changes a reported status only where that status was
  false: for a divergent run (`x ← −1.1·x` from `1e-13`, 400 iterations) both
  kernels move from `Converged` to `NotConverged`, and a genuinely converged run
  still reports `Converged` with `IterationCap`. `EarlyExitAllowed`, the cluster
  kernels, and every signature, workspace and config are unchanged.

## [0.21.0] — 2026-09-12 — Consolidation baseline

**Release status:** released (tagged 2026-09-12, distributed 2026-09-12); not published to crates.io

Repository release `0.21.0` is the consolidation baseline: RFCs 022 through 026
are implemented and move to `rfcs/done/` in this revision, carrying the
architecture-review evidence index, the user-facing surface, post-release
documentation steady state, the codified in-place-amendment rule, and the
enforced supply-chain gate. `cargo xtask check` is sixteen gates. The public API,
solver behavior, feature set, and dependency boundaries are unchanged from
`0.20.2`: every unit in this release is verification, governance, or
documentation.

RFC 027 stays in `rfcs/accepted/` — design frozen, unimplemented — and is the
first capability work after this baseline.

### RFC 024 Amendment 1 — post-release documentation steady state

This release corrects RFC 024's documentation-currency checker (blockers B1-B4
and N1/N2 from review 036/re-review 037; see the RFC 024 developer handoff).
`doc-currency` now recognizes one permanent post-release apex form instead of
a one-release conditional mode: the apex block records this tree's identity
and the release this documentation was last reconciled against, never release
status (Amendment 1 §0.1), and the implemented-scope field binds the exact
`rfcs/done/` set rather than a hard-coded or highest-number-derived range
(Amendment 1 §0.2). Every current-facing claim that the RFC 021 conditional
apparatus is still active or pending has been retired; the protocol's history
remains, described as history. `CHANGELOG.md` release-status markers now give
`doc-currency` a machine-checkable ground truth for which past version a
lineage claim may name. No runtime crate source, public API, feature,
dependency boundary, solver behavior, or release workflow changed.

### RFC 026 — enforced supply-chain gate

- Added `cargo xtask supply-chain` and the tracked `deny.toml`: RustSec
  advisories, an exhaustive license allow-list, duplicate/wildcard bans, and
  crates.io-only sources, run with `--all-features`. `cargo-deny` is a pinned
  tool (`0.20.2`), never a workspace dependency.
- Each edge crate additionally runs `cargo deny check bans` with
  `--no-default-features` and must reach an empty external dependency set — a
  second zero-bleed witness independent of the `zero-bleed` gate's internal-edge
  scan.
- A missing `cargo-deny` reports `unavailable` **and fails**: a missing tool is
  an environment defect, unlike RFC 022's maintainer-held review corpus, which is
  legitimately absent from a clean extraction.
- On arrival the gate found RUSTSEC-2026-0204 in `crossbeam-epoch 0.9.18`,
  reached through `crossbeam-deque → rayon-core → rayon → loeres-cluster`.
  Remediated with the advisory's own fix — `crossbeam-epoch` updated to `0.9.21`
  — with no ignore entry, no skip, and no policy relaxation.
- The threat model records supply-chain scanning as an enforced control with
  stated limits, rather than as a residual risk.

### RFC 024 Amendment 2 — the retired conditional module is removed

- Deleted `xtask`'s conditional-finalization module and its call site. RFC 021's
  one-release apparatus is gone from live code; the RFC document and git history
  are its record. Nothing was retained under a lint allowance.
- `doc-currency` keeps one constant for the retired apex marker, as the guard
  that it never reappears.

### RFC 022 Amendment 3 — the cited column and row count are enforced

- `review-evidence` now asserts that the index's **Cited in release** ticks equal
  the cited set it derives from tracked documents, failing in either direction,
  and that a ticked row carries a reference number at all. These depend only on
  tracked bytes, so they hold in a clean extraction.
- When the maintainer-held corpus is present, the registered row count must equal
  the corpus file count. Hash verification and coverage symmetry both reason over
  sets, so a row entered twice is invisible to each; the count catches it.
- The index prose that declared the column known-unenforced is replaced rather
  than kept.

### RFC 025 — in-place amendment of Accepted RFCs is codified

- RFC 000 gains one narrow section, beside the RFC 021 exception: an RFC in
  `accepted/` may be corrected in place through a numbered, dated
  `0.N Amendment` section under stated conditions, while an RFC in `done/` is
  superseded by a new RFC rather than amended.
- `check-rfcs` enforces the `done/` half fail-closed, at any heading level, as
  **accountability rather than absence** (Amendment 1): a shipped RFC may carry
  the amendment sections it acquired while Accepted — that record is history, and
  deleting it at transition time would destroy what the rule exists to preserve —
  but every `0.N Amendment` heading must be named by the file's Status line.
  Appending an amendment to a shipped RFC and leaving the Status line untouched
  fails.
- The first version of that assertion required *absence*, and so barred every RFC
  that had used the new rule from ever shipping. It passed review because nothing
  exercised it: until this release no amended RFC had transitioned to `done/`. The
  `0.21.0` finalization revision was the first attempt, and it failed closed —
  which is the gate working, on its own governing RFC.
- RFC 024 §0.4 and RFC 022 §0.3 now reference that section instead of each
  stating a condition of its own.

### RFC 023 — user-facing surface and obligation closure

- Added two example crates, **excluded from the workspace** with their own
  lockfiles: `examples/cluster-batch-solve/` (batch solve under
  `parallel-rayon`, per-item outcomes including a non-converged item handled as
  an `Ok` status) and `examples/device-box-pfo/` (fixed-size box-constrained
  solve, caller-owned typed workspace, workspace reuse across calls). Excluded
  rather than members so each example's resolved dependency graph is its own
  evidence instead of a product of feature unification.
- Added `cargo xtask examples`: each example builds under its declared feature
  set, and its **resolved** graph — read against its own lockfile, not parsed
  from its manifest — must carry no forbidden crate. The device forbidden set is
  `loeres-cluster`, `loeres-backend-std`, `tokio`, `rayon`, `tracing`. An absent
  example fails rather than passing vacuously. Enforced in the developer
  aggregate and in `release-gate`'s source and clean-extraction suites.
- Added `TERMS_OF_USE.md`, stating the engineering limitations for integrators:
  no safety certification, panic-averse rather than panic-free, target-scoped
  determinism, one solver family, bounded smoke conformance, server-side
  boundaries, pre-1.0 instability, and integrator responsibility. It complements
  the Apache-2.0 warranty disclaimer rather than restating it, and every
  limitation it records is already stated elsewhere in the project. This
  resolves requirements **OQ-012**.
- Added the user-facing book section — `cluster-user-guide.md`,
  `device-user-guide.md`, `verification.md` — ahead of the maintainer section in
  `SUMMARY.md`, closing the persona gap. `verification.md` summarizes the
  existing gate set and its evidence classes and introduces no new claim.
- Renamed the device example path from requirements §4.1's `device-fixed-qp/` to
  `device-box-pfo/`, amending §4.1 and external design §1.1 atomically: no QP
  contract ships, OQ-001 resolved the family to bounded box projected
  first-order, and a directory name must not claim a family the project does not
  have.
- No runtime crate source, public API, feature, or dependency boundary changed.
  Both examples were written against the existing public surface with no
  widening.

## [0.20.2] — 2026-07-22 — RFC 021 conditional finalization

**Release status:** released (tagged 2026-07-22, distributed 2026-07-30); published to crates.io

Version 0.20.2 uses RFC 021's exact conditional-finalization state.
Repository release `0.20.2` is released and carries RFCs 001-021. The
development line that followed it is recorded above.

### Finalization state

- Added the host-only, non-mutating `release-gate --intended-tag 0.20.2`
  preflight and fail-closed conditional metadata, lifecycle, and apex
  validators. These tools do not infer external activation from tracked state.
- Bound the active one-release schema to version/tag `0.20.2`, authoritative
  remote `origin`, exact RFC set `[19, 20, 21]`, the reviewed distribution
  bundle, and the 30/120-minute workflow boundaries.
- Replaced the legacy draft apex marker with the canonical conditional block
  and staged RFCs 019/020/021 together in `done/` with their exact conditional
  Status, synchronized index, links, roadmaps, traceability, and handoffs.
- Kept runtime APIs, solver behavior, features, dependencies, and release
  workflow unchanged.
- Retained immutable local tag `0.20.1` as an unpublished blocked candidate;
  it is never moved, reused, pushed, or treated as the `0.20.2` release.

### Conditional activation boundary

- Predicate `P` includes accepted local and tag-bound evidence, architecture
  release Go, explicit project-owner distribution authorization, remote
  acceptance of canonical tag `0.20.2`, and successful completion of its
  inseparable release workflow under RFC 021.
- Failure before `P` completes leaves these bytes a non-current candidate and
  invokes RFC 021's fail-closed or partial-distribution handling; it never
  permits a post-tag activation edit or tag movement.
- Branch pushes, GitHub release creation, registry publication, and
  certification are outside `P` and require their own authorization.

## [0.20.1] — 2026-07-17 — RFC 019/RFC 020 architecture recovery (candidate)

**Release status:** withdrawn candidate

Version 0.20.1 is an immutable tagged corrective candidate that was never
published. Joint S6/R2 closeout review found its own tagged bytes said
release-readiness was No-Go and RFCs 019/020 were Accepted and unshipped, so
it could never honestly be called the finished release (audit blocker B6);
RFC 021 formally classified it as a permanently blocked, unpublished
candidate, and `0.20.2` shipped as the corrected release under RFC 021's
conditional-finalization protocol instead. These changes are documentation
and release-integrity recovery work; they do not change runtime crate APIs,
solver semantics, features, publication, or package approval. The immutable
tag contains revision `ed282545...`; this closeout-preparation wording is
post-tag governance state and is not part of that archive. `0.20.1` must
never be moved, reused, pushed, or treated as a release.

### Documentation reconciliation

- Reconciled the requirements, external design, and detailed roadmap through
  the implemented v0.20.0 / RFC 001-018 baseline while keeping their shared
  RFC 020 currency marker explicitly draft. Corrected supporting documents and
  semantic checks and the S5 integrated baseline are owner-durable. Architecture
  review 024 accepted the clean tagged source/package/clean-extraction evidence
  for canonical tag `0.20.1` at `ed282545...`; S6/R2 closeout later found that
  evidence insufficient for release (blocker B6) and the owner authorized the
  RFC 021 conditional-finalization protocol that shipped `0.20.2` instead.
- Updated supporting threat/security, recovery, root/crate, RFC-index, book,
  and manifest-comment surfaces to distinguish implemented controls from
  narrow evidence, residual risk, and future work.
- Corrected RFC 016's index record to
  `ProjectedFirstOrderSolveRecord { report, checked_scope, finite }` and its
  explicit finite-evidence semantics.
- Removed external publication/version badges whose truth is not established
  by repository state; external publication remains unverified.
- Retained OQ-012 as open: Apache-2.0 warranty language is not a dedicated
  safety-critical engineering-use disclaimer.
- Added enforced `cargo xtask doc-currency` developer checks for bounded shared
  apex fields, RFC lifecycle/index status, accepted design-freeze metadata,
  recovery markers, mdBook navigation, release-local paths, and explicit stale
  current-status phrases. Historical roadmap prose is excluded by a pinned
  section boundary; the checker does not claim semantic prose proof.

### Release-integrity recovery

- Completed the non-publishing RFC 019 candidate gate: clean revision/tag and
  version preconditions, the ordered source suite, tracked-input root-layout
  archive construction, pre-extraction path/type/file-set and SHA-256
  validation, extracted Git-object content/mode verification, and the same
  applicable suite in the clean extraction.
- Retained successful workflow evidence only after the gate passes. The
  workflow still creates no GitHub release and performs no registry
  publication; tags and release actions remain separately owner-authorized.
- Created canonical annotated tag `0.20.1` on `ed282545...` without moving or
  reusing `0.20.0`; architecture review 024 accepted its retained
  non-publishing evidence. This does not claim that `0.20.1` is released or
  published.
- Retained the evidence classifications accepted by review 024: soft-float and
  RISC-V profiles are advisory-unavailable, WASM and Linux AArch64 are
  documented-only, and the size budget remains advisory.

## [0.20.0] — 2026-07-04 — RFC 017: trusted/cache conformance fixtures

RFC 017 is implemented as a verification-only conformance hardening release.
Runtime crate APIs are unchanged.

### Added

- Added nine `schema_version = 2` smoke fixtures for RFC 015 validation-cache
  semantics: reusable cache hit, cache miss, insufficient scope, stale epoch,
  wrong identity, current-iterate finite-scan retention, hot-loop
  numerical-domain retention, trusted-evidence insertion rejection, and
  sentinel-identity insertion rejection.
- Extended `cargo xtask conformance` with host-only v2 fixture parsing,
  `execution_mode = "solve" | "cache-insert"`, and explicit `evidence_state`
  setup for the cached projected-first-order path.
- Added schema tests for v1/v2 evidence-state separation and execution-mode
  contradiction rejection.

### Verification behavior

- Successful cache variants are compared against the device baseline and the
  cluster `ValidateAllInputs` baseline.
- Fail-closed solve and cache-insert variants compare structured
  `SolverError` categories instead of formatted strings.
- Runtime crates still do not parse conformance fixtures or depend on
  conformance schema types.

### Changed

- Batched RFC 018 test cleanup: removed the opaque `kinds()` helper from
  `loeres-cluster` solve tests and inlined the feature-gated sequential/parallel
  and sync/async outcome comparisons.

## [0.19.0] — 2026-07-03 — RFC 015: trusted pipeline validation cache

RFC 015 is implemented as a cluster-only validation-cache release. Edge/runtime
crate boundaries are unchanged.

The pre-release implementation reviewed as `0.19.0-pre.1` was corrected before
publication; the final v0.19.0 includes the fail-closed mutation epoch fix.

### Added

- Added `loeres-cluster::validation_cache` with model identity, mutation epochs,
  validation evidence keys/lookups, cached/provided evidence, and a host-side
  `ValidationEvidenceCache`.
- Added `CacheableProjectedFirstOrderProblem<P>`, a Loeres-owned identity/epoch
  carrier for cacheable cluster projected-first-order models.
- Added `solve_projected_first_order_dyn_cached`, a carrier-only `f64` cached
  solve path. Existing generic projected-first-order solves remain
  source-compatible and non-cacheable.

### Safety and validation behavior

- Cached evidence is model-owned only: current iterates, workspace/config
  compatibility, current `step_scale`, cancellation, and hot-loop finite checks
  remain non-skippable.
- `ValidationEvidenceCache::insert` rejects non-cacheable evidence such as
  `Trusted(..)` and `DomainInapplicable` for `f64`.
- Wrong identity or stale epoch in provided evidence fails closed with
  `SolverError::InvalidInput`.
- `CacheableProjectedFirstOrderProblem::mutate` advances the mutation epoch
  before exposing mutable access to the inner model. If the closure mutates and
  then returns `Err` or unwinds under `catch_unwind`, stale cached evidence from
  the previous epoch no longer matches.
- `ValidationEvidenceCache::insert` rejects entries keyed by
  `ModelIdentity::NON_CACHEABLE`.
- The local cache key-dimension enums are `#[non_exhaustive]` for future
  solver/problem/scalar family expansion.

## [0.18.0] — 2026-07-03 — RFC 013: conformance corpus and numerical parity

RFC 013 is implemented as a conformance-corpus release. Runtime crate APIs are
unchanged.

### Added

- Added `conformance/README.md`, enforced smoke fixtures, and placeholder
  `extended/` / `adversarial/` suite documentation.
- `cargo xtask conformance` now loads the smoke corpus, materializes
  dimension-2 diagonal box quadratic fixtures, and compares the real device and
  cluster projected-first-order solver paths.
- The smoke suite includes converged, iteration-cap/not-converged, and
  invalid-bound structured-error fixtures.
- Conformance output reports per-fixture and per-category results:
  `status_match`, `solution_within_tolerance`, `expected_failure_match`,
  `objective_within_tolerance`, and `residual_within_tolerance`.
- `cargo xtask check` / `release-gate` now treats default conformance as an
  enforced gate; extended and adversarial placeholder suites remain explicit
  `NOT-ENFORCED` reports until populated.

## [0.17.0] — 2026-07-03 — RFC 011: target profiles and deterministic math policy

RFC 011 is implemented as a target-profile governance release. Runtime crate APIs
are unchanged.

### Added

- Added `xtask/target-profiles.toml`, the schema-versioned target-profile
  manifest consumed by `cargo xtask target-profiles`.
- `cargo xtask target-profiles` is now manifest-driven and validates schema
  version, unique profile names, enum values, buildable profile fields, and
  documented-only metadata.
- The command records `rustc -vV` host metadata and reports profile evidence by
  class: mandatory, advisory-installed, and documented-only.
- Mandatory profiles are enforced now: `cluster-linux-host` and
  `device-thumbv7em-hardfloat`.
- Device hard-float builds are invoked with manifest rustflags
  `-C panic=abort`; the command prints the applied flags without claiming formal
  panic absence.
- `device-thumbv7em-softfloat` and `device-riscv32-advisory` are advisory when
  their targets are installed; missing optional targets report advisory
  unavailable and do not fail the standard aggregate gate.
- `wasm32-no-threads` and `cluster-linux-aarch64` are documented-only in
  v0.17.0.
- Target-profile output emits RFC 013 conformance groups as metadata only;
  fixtures remain RFC 013-owned.

## [0.16.1] — 2026-07-03 — RFC 010 review hardening

This patch tightens the v0.16.0 verification-governance contract. Runtime crate
APIs are unchanged.

### Changed

- RFC 010 now classifies aggregate gate results as enforced,
  advisory/reporting, or owner-RFC hooks.
- `cargo xtask check` / `release-gate` summaries label `size-budget` as an
  advisory baseline and `conformance` as a not-enforced RFC 013 hook while no
  corpus exists.
- `size-budget` output labels enforced, advisory, and unavailable measurements;
  unavailable required measurements fail the command.
- `feature-matrix` treats `cluster-ffi` as conditional on the `ffi-gateway`
  feature existing, while preserving explicit opt-in and non-default behavior.
- `target-profiles` documents and reports RFC 010's interim host/device
  profiles, with full taxonomy still owned by RFC 011.
- `check-public-api` now also scans `loeres-cluster` public signatures for
  accidental Tokio/Rayon runtime-type leaks.
- RFC 010 now specifies local relative repository Markdown link auditing.

## [0.16.0] — 2026-07-03 — RFC 010: xtask verification governance

RFC 010 is implemented as a verification-governance release. Runtime crate APIs are
unchanged from v0.15.0.

### Added

- `cargo xtask check` is now the canonical aggregate release gate; `cargo xtask
  release-gate` remains an alias for CI continuity.
- Implemented the RFC 010 command namespace: `check-rfcs`, `zero-bleed`, `no-std`,
  `check-public-api`, `feature-matrix`, `target-profiles`, `panic-audit`,
  `size-budget`, `unsafe-audit`, `conformance`, and `link-audit`.
- `check-rfcs` now validates RFC filename shape, unique RFC numbers, folder/status
  consistency, RFC index coverage, and relative RFC links.
- `check-public-api` scans edge-facing public API source for forbidden heap/std/dyn
  types and forbidden non-convergence error taxonomy.
- `feature-matrix`, `target-profiles`, and `size-budget` compile/report the current
  canonical profiles and reference device artifact size.
- `unsafe-audit` scans workspace Rust sources for unsafe/FFI/raw-pointer markers.
- `conformance` is wired as the RFC 013 smoke-corpus hook and reports an explicit
  pass-through while no corpus fixtures exist.

### Verification

- Observed green on the working tree: `cargo fmt --all --check`,
  `cargo clippy --workspace --all-features --all-targets -- -D warnings`,
  `cargo test --workspace --all-features`, `cargo xtask check`, and
  `cargo xtask release-gate`.
- Observed green on an ignored clean working copy:
  `cargo xtask check` (rerun outside the sandbox after the first attempt hit
  the known linker temporary-file restriction).

## [0.15.0] — 2026-07-03 — RFC 009: observability and gateway boundary

RFC 009 is implemented for `loeres-cluster`, adding cluster-only metadata observability
and the safe gateway boundary while keeping edge crates untouched.

### Added

- **`loeres-cluster::observe`** — bounded, metadata-only telemetry categories
  (`SolverFamilyId`, `ProblemClassId`, `DimensionBucket`, `IterationsBucket`,
  `ElapsedBucket`, `OutcomeKind`), `SolveTelemetryEvent`, `SolveObservationContext`,
  `SolveObserver`, and `NoopObserver`.
- **Pure classifiers** — `outcome_kind_from_solver_error` is total over the current
  `SolverError` variants and fails closed to `InternalError` for future unclassified
  variants; `outcome_kind_from_item` preserves the RFC 014 status/error split so
  non-convergence remains a solved status.
- **Observed batch helpers** — `observe_batch_report`, `observe_batch_report_with_metadata`,
  `telemetry_event_from_item`, and the thin `solve_batch_observed` wrapper. The wrapper
  forwards the caller's `ClusterCancellationToken`, leaves `ClusterJob` and
  `ClusterSolveConfig` unchanged, and emits no per-item event for batch-level
  `ClusterError`.
- **`loeres-cluster::gateway`** — safe gateway boundary categories
  (`GatewayBackendKind`, `GatewayThreadSafety`, `GatewayFailureKind`), the
  `solver_error_from_gateway_failure` mapping, and a pure Rust `MockGatewayJob` /
  `MockGatewayResponse` for exercising gateway status/error behavior.

### Security and boundary behavior

- Telemetry fields and labels are redacted by construction: bounded enums and static
  labels only, with no raw vectors, matrices, dimensions, objective values, residuals,
  final solution values, paths, tenant IDs, request IDs, caller strings, or
  `TrustedByCaller` labels.
- `ClusterError` remains batch-level and outside `OutcomeKind`; `OrchestrationFailure`
  is not a per-item outcome.
- Gateway thread-safety is adapter-side in v1. The mock gateway rejects unwrapped
  `SingleThreadOnly` construction; orchestrator scheduling by gateway class is not added.
- RFC 009 ships no concrete native solver adapter, no modeling DSL, no trusted validation
  cache, and no tracing/metrics/native dependency.

### Verification

- Added observability and gateway tests, bringing the workspace to 216 tests
  (71 core + 22 static backend + 32 device + 23 dynamic backend + 68 cluster).
- Observed green on the working tree: `cargo fmt --all --check`,
  `cargo clippy --workspace --all-features --all-targets -- -D warnings`,
  `cargo test --workspace --all-features`, and `cargo xtask release-gate`.
- Observed green on an ignored clean working copy:
  `cargo xtask release-gate` (rerun outside the sandbox after the first attempt hit
  the known linker temporary-file restriction).

## [0.14.1] — 2026-06-30 — RFC 016 implementation-review corrections (B1–B4, N1–N3)

A corrective patch addressing the v0.14.0 implementation review, before RFC 015 builds on
the typed kernel surface. The numerical loop is unchanged; the public solve-record shape
changes (a contract refinement).

### Changed (validation evidence — B1)

- **`ProjectedFirstOrderSolveRecord` is reshaped** from `{ report, checked: ValidationCoverage,
  trust: Option<TrustedByCaller> }` to `{ report, checked_scope: ValidationScope,
  finite: ProjectedFirstOrderFiniteEvidence }`. The new `ProjectedFirstOrderFiniteEvidence`
  enum (`Scanned` / `Trusted(TrustedByCaller)` / `DomainInapplicable`) names the finite-discharge
  state directly. v0.14.0 recorded a trusted-away `f64` scan as `FiniteCoverage::NotApplicable`,
  which RFC 012 reserves for finite-*incapable* domains — a misencoding (and a single
  `ValidationCoverage` cannot express mixed checked-`PROBLEM_CONFIG` + trusted-`FINITE`).
  `checked_scope` now carries `FINITE` only when actually scanned; caller trust lives inside
  the `Trusted(..)` variant. The `f64` kernel emits only `Scanned` or `Trusted`;
  `DomainInapplicable` is reserved.

### Documentation

- **`RespectBackendValidationState` honesty (B2).** RFC 016 §3.5/§3.6 and the crate README now
  state that v1 has **no provided/cached backend-state channel** (`ClusterExecutionContext`
  carries only the policy): this policy **scans here / fills missing coverage here**, behaving
  like `ValidateAllInputs` for this kernel. Consuming provided/cached evidence — model identity,
  cached state, mutation epochs — is **RFC 015-owned**. No channel was added (it would
  pre-commit a shape RFC 015 must own).
- **`crates/loeres-cluster/README.md` (B3)** updated for RFC 016: it no longer claims
  `model` is a placeholder or that no std-side kernel exists; it now describes the typed kernel
  surface and the v1 validation behavior.
- **Apex specs deferral (B4).** The `docs/specs/loeres-external-design-v1.md`,
  `loeres-requirements-v1.md`, and `loeres-roadmap-milestones-v1.md` trio remains at the
  **v0.13.1 design baseline** and still predates the std-side kernel; refreshing the apex trio
  for RFC 016 is a separate, post-sign-off pass and is **not** included here.
- **Oracle-stability invariants (N1)** documented on `ClusterProjectedFirstOrderProblem`:
  `dimension()` / `bounds()` / `step_scale()` are stable for the duration of a solve and
  `gradient_at` writes all `dimension()` entries.
- **`DimensionMismatch` convention (N3)** stated in RFC 016 §3.7: `lhs = expected`
  (`problem.dimension()`), `rhs = actual` length, mirroring the RFC 006 device kernel.

### Tests (N2)

- Added pre-loop error-mapping tests: non-finite initial `x` / bound under `ValidateAllInputs`
  (→ `NonFiniteInput`), non-finite bound under `TrustedByCaller` (→ `NumericalDomain`),
  non-finite `step_scale` (→ `NonFiniteInput`), non-positive `step_scale` (→ `InvalidInput`),
  and the `RespectBackendValidationState` scan-here path. 204 tests total
  (71 core + 22 static backend + 32 device + 23 dynamic backend + 56 cluster); all five gates
  green on both the working tree and a clean extraction.

## [0.14.0] — 2026-06-30 — RFC 016: std-side projected first-order cluster kernel

The first production std-side numerical kernel for `loeres-cluster`, resolving RFC 016 and
graduating cluster orchestration from deterministic test jobs to real solving.

### Added

- **`loeres-cluster::model`** — the typed projected first-order surface: the
  `ClusterProjectedFirstOrderProblem<S>` first-order oracle over box bounds, the reusable
  single-scratch `ClusterProjectedFirstOrderWorkspace<S>`, the `ProjectedFirstOrderConfig<S>`
  numeric configuration (`max_iterations`, `tolerance`), and the two-field
  `ProjectedFirstOrderSolveRecord` (`report` plus a `{ checked: ValidationCoverage,
  trust: Option<TrustedByCaller> }` validation ledger).
- **`loeres-cluster::solve::projected_first_order`** — the kernel:
  `solve_projected_first_order_dyn` (typed in/out-iterate entrypoint) and the
  `ClusterProjectedFirstOrderJob` adapter erasing a solve onto the RFC 008 `ClusterJob` seam
  (a `&self`-safe template cloning the initial iterate and allocating a local workspace per
  run). Dynamic box/bound-constrained projected first-order over `DenseVector`, the
  dynamic-storage analog of the RFC 006 device kernel.

### Behavior

- Step-norm convergence `max_i |x_next[i] − x[i]| ≤ tolerance`, aligned with RFC 006.
  Iteration counting mirrors RFC 006: `converged_early(executed)` on the converging step
  (first-step / `max_iterations == 1` → `converged_early(1)`), `not_converged_cap(max_iterations)`
  at the cap. Non-convergence is a *solved* `NotConverged` item, never `Failed`.
- Validation (RFC 012): structural checks (dimension/bound shape, finite `lo ≤ hi`,
  `step_scale` finite and `> 0`, config) always run; policy-governed `FINITE` scans of bounds
  and the initial iterate may be skipped under `TrustedByCaller`. Hot-loop finiteness checks
  are never skippable — an in-loop non-finite gradient, bound, or candidate maps to
  `NumericalDomain` even under trust, so a trusted solve never yields `Solved` over NaN/Inf.
  The record's `checked.finite()` is recorded as `NotApplicable` (not fabricated as `Checked`)
  when the finite scan was trusted away — an evidence-integrity refinement noted in RFC 016 §7.

### Internal

- `loeres-cluster` `model` and `solve::projected_first_order` populated (previously a
  placeholder); `lib.rs` / `solve.rs` scope notes updated. Trusted-pipeline / model-identity
  caching over this typed surface is deferred to RFC 015. `cargo fmt` / clippy / workspace
  tests / `xtask release-gate` (check / zero-bleed / no-std `thumbv7em-none-eabihf` /
  check-rfcs / panic-audit) green on both the working tree and a clean extraction. 198 tests
  (71 core + 22 static backend + 32 device + 23 dynamic backend + 50 cluster). Zero-bleed
  holds: the kernel is server-only and unreachable from edge crates.

## [0.13.3] — 2026-06-30 — Apex requirements/roadmap currency sync + workspace dependency centralization

A documentation- and build-metadata patch: no code, contract, or public-surface change.

### Documentation

- `docs/specs/loeres-requirements-v1.md` and `docs/specs/loeres-roadmap-milestones-v1.md`
  advanced from "current as of v0.10.1" (Milestone 2) to the **v0.13.1** design baseline,
  completing the apex trio (external-design was synced in v0.13.2). Both now record
  Milestone 3 in progress with RFC 007 (dynamic dense/sparse), RFC 012 (validation-state
  vocabulary), and RFC 008 (cluster orchestration foundation, orchestration-first); the
  requirements §5.2 / §5.4 / §12.4 implementation annotations and the roadmap snapshot
  table are updated accordingly. The cluster annotation states explicitly that RFC 008
  does **not** implement FFI / `gateway` (that remains an RFC 009-owned future boundary),
  and the docs use count-free green-gate wording to reduce churn.

### Build

- Centralized the `rayon` and `tokio` dependency versions in the root
  `[workspace.dependencies]`; `crates/loeres-cluster/Cargo.toml` now inherits them via
  `{ workspace = true, optional = true }`. No member crate carries a specific external
  dependency version. The resolved dependency graph and feature set are unchanged
  (tokio 1.x with `rt`, rayon 1.x).

### Verification

- 180 tests; all gates pass — check, zero-bleed, no-std (`thumbv7em-none-eabihf`),
  check-rfcs, panic-audit — on both the working tree and a clean extraction; the optional
  `parallel-rayon` / `async-tokio` backends build and test as before.

## [0.13.2] — 2026-06-30 — Apex external-design currency sync (RFC 008)

A documentation-only patch: no code, contract, or public-surface change. It mirrors the
approved RFC 008 apex external-design refresh into the spec, bringing that document
current from v0.10.1 (Milestone 2) to **v0.13.1**.

### Documentation

- `docs/specs/loeres-external-design-v1.md` advanced from "current as of v0.10.1" to
  **v0.13.1**: the document-currency block now records the Milestone-3 releases (RFC 007
  dynamic dense/sparse, RFC 012 validation vocabulary, RFC 008 cluster orchestration —
  with the "infrastructure, not a production solver" caveat); `loeres::validation` is added
  to the `loeres` module topography; the `loeres-cluster` topography is annotated for
  populated (`solve` / `batch` / `runtime`) vs planned (`model` / `observe` / `gateway`)
  modules; the `loeres-cluster` feature matrix drops the removed `sync` / `batch` features
  (baseline batch execution is unconditional; only `parallel-rayon` / `async-tokio` are
  gated); the cluster import example drops the nonexistent `batch` feature; and §3 gains a
  note distinguishing the shipped orchestration contracts from the still-planned model
  builders and std-side kernel. The currency marker tracks the design baseline (v0.13.1);
  this v0.13.2 release only packages the mirrored document.

### Verification

- 180 tests unchanged (documentation-only release). All gates pass — check, zero-bleed,
  no-std (`thumbv7em-none-eabihf`), check-rfcs, panic-audit.

## [0.13.1] — 2026-06-30 — RFC 008 implementation-review corrections

A corrective patch over v0.13.0 addressing the RFC 008 implementation review
(B1–B6). No new public types; the orchestration contracts are unchanged.

### Changed

- `ClusterValidationPolicy::resolve` is now **pure policy/evidence resolution**: it
  runs no validation scans and never fabricates a `ValidationState::Validated`.
  `ValidateAllInputs` requires the validating job to supply recorded coverage (and
  rejects a trust assertion offered in lieu of validation); `RespectBackendValidationState`
  accepts a provided validated *or* trusted state. Docs no longer imply the cluster
  boundary performs scans no code can perform yet. (B1)
- Timeout deadlines are computed with `Instant::checked_add`; an extreme timeout that
  would overflow `Instant` now returns `ClusterError::InvalidConfig` instead of risking a
  panic. (B5)

### Documentation

- Root `README.md` quick-start no longer references a nonexistent `batch` feature; the
  cluster baseline is unconditional, only `parallel-rayon` is shown. (B2)
- `crates/loeres-cluster/README.md` updated from the Phase-0 skeleton note to the
  populated `batch` / `runtime` / `solve` surface, stating there is still no production
  std-side numerical kernel. (B3)
- DONE RFC 008 body reconciled with the shipped API: the `DispatchPolicy::AutoByBudget`
  sketch (removed by T3), the `DiagnosticSnapshot` open-question (resolved by D3), and the
  `sync` / `batch` feature-name posture (resolved by D6) are corrected, and an
  "Implementation decisions and departures" section records D1–D10 / T1–T3 / B1. (B4)
- `cancellation_poll_interval` and `ClusterExecutionContext::poll_interval` are documented
  as a hint for job-internal polling; the executor always checks cancellation and the
  timeout deadline at every item boundary. (B6)

### Verification

- 180 tests (2 net new cluster tests around the tightened `ValidateAllInputs` semantics).
  All gates pass — check, zero-bleed, no-std (`thumbv7em-none-eabihf`), check-rfcs,
  panic-audit.

## [0.13.0] — 2026-06-30 — RFC 008 cluster orchestration infrastructure

RFC 008 is implemented as an **orchestration-first** `loeres-cluster` slice: the
cluster orchestration machinery and contracts — **not** a production numerical
cluster solver. No std-side solver kernel exists yet (core exposes only the RFC
014 outcome vocabulary; the RFC 006 device kernel is edge-only and unreachable
from cluster), so `ClusterJob` is the stable dispatch seam where a future kernel
plugs in, and the machinery is validated against deterministic in-crate test jobs
that exercise orchestration behavior, **not** numerical correctness.

### Added — orchestration foundation (`loeres-cluster` `batch` / `runtime` / `solve`)

- `batch`: the per-item outcome contract — `BatchItemOutcome` (`Solved` /
  `Failed` / `Cancelled` / `Panicked`), `ClusterSolution` (`#[non_exhaustive]`,
  `DenseVector` variant), `BatchSolveReport`, and an explicit-count `BatchSummary`
  (`solved_converged` / `solved_not_converged` / `failed` / `cancelled` /
  `panicked`) so callers need not scan the outcome vector. The status/error split
  holds: a bounded-terminus non-convergence is `Solved` carrying
  `SolveStatus::NotConverged`, never `Failed`.
- `runtime`: `ClusterSolveConfig`, `BatchExecutionPolicy`, a reserved-but-inert
  `DispatchPolicy` (no `AutoByBudget` until RFC 010 supplies a metric),
  `ClusterValidationPolicy` consuming the RFC 012 vocabulary (`ValidateAllInputs`
  / `RespectBackendValidationState` / `TrustedByCaller`, with a `MissingCoverage`
  rejection that does not silently trust missing coverage), the cluster-owned
  `ClusterCancellationToken` (`Arc<AtomicBool>`; `cancel()` stores `Release`,
  `is_cancelled()` loads `Acquire`; cooperative, not preemptive), and a small
  `#[non_exhaustive]` `ClusterError` (`InvalidConfig` / `ExecutorInit` /
  `Shutdown`).
- `solve`: the `ClusterJob` hybrid-dispatch seam, `ClusterExecutionContext`,
  `solve_batch`, and (behind `async-tokio`) `solve_batch_async`. An empty batch is
  valid and returns an empty report. A contained worker panic is `Panicked` only
  under `panic = "unwind"`; under `panic = "abort"` the process aborts and no
  containment is promised. An inner `SolverError::Cancelled` is normalized to
  `BatchItemOutcome::Cancelled`.

### Features

- New optional, default-off feature gates `parallel-rayon` (a bounded Rayon worker
  pool) and `async-tokio` (Tokio blocking offload). The baseline synchronous batch
  path is unconditional and runtime-agnostic — no Tokio or Rayon type appears in
  the baseline public surface. The vestigial `sync` / `batch` skeleton features are
  removed.

### Verification

- 178 tests (30 new cluster tests covering summary tallying, cancellation /
  timeout / panic isolation, the inner-cancel normalization, the validation-policy
  arms, and sequential/parallel/async parity). All gates pass — check, zero-bleed,
  no-std (`thumbv7em-none-eabihf`), check-rfcs, panic-audit.

## [0.12.1] — 2026-06-30 — RFC 012 coherence hardening and doc cleanup

A corrective patch over v0.12.0 addressing the RFC 012 implementation review,
before RFC 008 consumes the validation vocabulary. No new types.

### Changed — `ValidationCoverage` coherent by construction (`loeres::validation`)

- `ValidationCoverage` fields are now private, read via `scope()` / `finite()`
  accessors, and `new(scope, finite)` normalizes the scope to always include
  `ValidationScope::FINITE`. Every `ValidationCoverage` addresses finite coverage
  (via `finite`), so the scope bit and the `finite` field can no longer
  contradict (e.g. `finite: Checked` with a scope lacking `FINITE`), and a struct
  literal can no longer bypass the invariant. (Source-incompatible only for code
  reading the fields directly; the type shipped in v0.12.0 and has no external
  consumers yet.)

### Documentation

- `crates/loeres/README.md` updated from the Phase-0 placeholder to the v0.12.0+
  implemented core surface (`scalar`, `access` / `dimension`, `error` /
  `diagnostic`, `solver`, `validation`).
- RFC 012 (done) gains a §7 implementation-decision closeout recording I1–I11,
  and §3.4 documents the `ValidationCoverage` coherence rule.

### Verification

- 148 tests (1 new: scope-normalization coherence). All gates pass — check,
  zero-bleed, no-std (`thumbv7em-none-eabihf`), check-rfcs, panic-audit.

## [0.12.0] — 2026-06-30 — RFC 012 core validation-state vocabulary

RFC 012 is implemented as a **core-first** addition: the `loeres::validation`
vocabulary describing *what input validation has been performed*. RFC 012 owns
only the representation — it runs no scans and changes no shipped solver
signature; backends remain the validators and record their outcome in these
types. Structural validity stays a construction precondition (RFC 004 / 007). All
core types are `no_std` / no-`alloc`. No new `SolverError` category; no
device / backend / cluster signature change.

### Added — `loeres::validation` (re-exported at the `loeres` root)

- `ValidationScope` — a `#[repr(transparent)]` `u8` coverage bitset with consts
  `EMPTY`, `FINITE`, `PROBLEM_CONFIG`, `PRELOOP`, and a release-local `ALL`
  (composed from the current bits, not a forever claim), plus `const fn`
  `empty` / `contains` / `union` / `intersect` and `BitOr` / `BitAnd`
  conveniences. Structural dimensions / bounds are construction-owned and are not
  bits here.
- `FiniteCoverage::{Checked, NotApplicable}` — finite-coverage for a `Validated`
  state. `NotApplicable` is permitted only for domains explicitly
  non-finite-incapable; a missing `FiniteScalar` capability is *unavailable*
  (rejected), not `NotApplicable`.
- `TrustKind` — a `#[non_exhaustive]` enum with `CallerAssertion` (RFC 008
  pipeline-trust categories added later).
- `TrustToken(u32)` — a compact numeric audit token (`new` / `value`).
- `ValidationCoverage { scope, finite }` — the recording descriptor for
  `Validated`; `const fn new` records coverage *after* the owning backend/solver
  ran the checks (not a proof-producing function).
- `TrustedByCaller { scope, kind, token, label }` — caller-assertion evidence;
  the asserted scope is visible in the value.
- `ValidationState::{Unvalidated, Validated(ValidationCoverage), Trusted(TrustedByCaller)}`
  — the state category enum.

### Notes

- Deferred by design: cluster trusted-pipeline mechanics, validation caching,
  model identity, and mutation epochs are RFC 008-owned; the shared conformance
  corpus and `xtask conformance` fixtures are RFC 013-owned. RFC 006's shipped
  `solve_projected_first_order` signature is unchanged (F3c — its existing inline
  checks satisfy the contract internally).
- RFC 012 moved `rfcs/proposed/ → rfcs/done/`; the RFC index and cross-links were
  updated accordingly. Tests: 147 total (8 new validation-vocabulary tests). All
  gates pass — check, zero-bleed, no-std (`thumbv7em-none-eabihf`), check-rfcs,
  panic-audit.

## [0.11.1] — 2026-06-30 — RFC 007 closeout corrections (construction hardening)

A corrective patch over v0.11.0, addressing the RFC 007 implementation review.
The dynamic storage constructors now fail closed on degenerate dimensions the
construction contract always intended to reject; one additive field is added to
`SparseIngestOptions`. No other public-type change.

### Fixed — dense construction (`loeres-backend-std::dense`)

- `DenseVector::from_vec` / `from_vec_with_options` reject an empty vector with
  `SolverError::InvalidDimension` (zero length), checked **before** the memory
  limit so `max_elements: Some(0)` still rejects empty rather than admitting it.

### Fixed — sparse construction (`loeres-backend-std::sparse`)

- `SparseMatrix::from_triplets` guards the CSR `row_ptr` length with
  `rows.checked_add(1)` → `InvalidDimension`, rejecting an extreme `rows` before
  any allocation (previously `rows + 1` could overflow).
- The three CSR buffers (`row_ptr`, `col_idx`, `values`) are built with
  `Vec::try_reserve_exact` as defense-in-depth; an unexpected capacity failure
  maps to `SolverError::Overflow` instead of aborting.

### Added — sparse row-dimension limit (`SparseIngestOptions::max_rows`)

- `SparseIngestOptions` gains `max_rows: Option<usize>` (additive; `Default` is
  `None`). `max_entries` bounds the stored-entry buffers; `max_rows` bounds the
  logical `rows` (the `row_ptr` buffer that `max_entries` does not cover).
  `from_triplets` rejects `rows > max_rows` with `InvalidInput` before
  allocation. Check order, all pre-allocation: zero dimensions →
  `InvalidDimension`; `rows + 1` overflow → `InvalidDimension`; `max_rows` →
  `InvalidInput`; `max_entries` → `InvalidInput`.

### Documentation

- `DenseIngestOptions::max_elements` documented as a final element-count limit
  (`len`, or `rows * cols`).
- RFC 007 (done) §3.5 reconciled with the implemented ingestion API: the
  `DenseIngestPolicy` / `SparseIngestPolicy` sketches are marked non-public
  design notes, and the Touches list reflects the as-built inline constructors
  and `internal.rs`.
- `crates/loeres-backend-std/README.md` updated from the Phase-0 placeholder to
  the v0.11.0+ public surface.

### Verification

- 139 tests (3 new dynamic-backend regressions: empty-vector rejection,
  extreme-row rejection, `max_rows` overrun). All gates pass — check, zero-bleed,
  no-std (`thumbv7em-none-eabihf`), check-rfcs, panic-audit.

## [0.11.0] — 2026-06-30 — RFC 007 dynamic dense/sparse storage adapters (Milestone 3 opens)

RFC 007 is implemented, opening Milestone 3 with the server-side dynamic storage
foundation in `loeres-backend-std`. The RFC is **storage-first**: it defines no
canonical validation-state type — that ownership is deferred to RFC 012, which is
sequenced next, ahead of RFC 008/009. All server-side `std`; zero-bleed-clean
(no dynamic type leaks into `loeres` core or `loeres-device`).

### Added — dynamic dense adapters (`loeres-backend-std::dense`, feature `dense`, default)

- `DenseVector<S>` (row-major `Vec<S>`) implements `VectorAccess`,
  `VectorAccessMut`, `ContiguousVectorAccess`, and `ContiguousVectorAccessMut`;
  `DenseMatrix<S>` (`{ rows, cols, data: Vec<S> }`, row-major) implements
  `MatrixAccess`, `MatrixAccessMut`, and `ContiguousMatrixAccess`. Both report
  `DimensionKind::Dynamic`. RFC 002 provides no `ContiguousMatrixAccessMut`, and
  none is invented.
- Constructors `from_vec` / `from_row_major_vec`, plus `_with_options` variants
  taking `DenseIngestOptions { max_elements: Option<usize> }`.
- `validate_finite() -> Result<(), SolverError>` (bound `S: FiniteScalar`) — a
  plain finite scan returning `NonFiniteInput` on the first non-finite element;
  no validation-state wrapper (RFC 012-owned).

### Added — dynamic sparse adapter (`loeres-backend-std::sparse`, feature `sparse`)

- `SparseMatrix<S>` in compressed-sparse-row (CSR) layout. `MatrixAccess::get`
  returns implicit zero (`S::zero()`) for in-bounds unstored entries;
  out-of-bounds returns `DimensionMismatch`. The
  `try_get_stored(row, col) -> Result<Option<S>, SolverError>` extension
  distinguishes a stored zero from an implicit one; `nnz()` reports the stored
  count.
- `from_triplets` ingestion with `SparseIngestOptions { max_entries: Option<usize> }`:
  rejects zero dimensions (`InvalidDimension`), over-limit payloads
  (`InvalidInput`, checked before final-storage allocation), out-of-bounds
  coordinates (`DimensionMismatch`), and duplicate `(row, col)` coordinates
  (`InvalidInput`, post-sort detection; no combine policy in the baseline).
- `validate_finite()` scans stored values only; absent entries are implicit zero
  and need no scan.

### Added — construction error mapping and internal helper

- A precise construction-error mapping: zero or overflowing extents →
  `InvalidDimension`; row-major length and sparse coordinate disagreements →
  `DimensionMismatch { lhs, rhs }` under a checked `u32` payload-fallback rule
  (both values fit `u32` → payload; otherwise `InvalidDimension`; never a
  truncating cast); duplicate and memory-limit failures → `InvalidInput`.
- `pub(crate) internal::dimension_mismatch` implementing the fallback rule,
  shared by the dense and sparse adapters (compiled only when at least one of the
  two features is enabled).

### Notes

- Features: `dense` (default) and `sparse` gate their modules; `serde`,
  `adapter-ndarray`, `adapter-nalgebra`, and `native-linalg` remain off by
  default and inert pending later RFCs. `view` / `batch` / `adapter` remain
  placeholders.
- `SparseVector` is out of scope for the baseline (deferred). Mutable sparse
  editing and efficient sparse traversal are deferred to extension APIs / later
  RFCs.
- RFC 007 moved `rfcs/proposed/ → rfcs/done/`; the RFC index and cross-links were
  updated accordingly. Tests: 136 total (20 new dynamic-backend tests). All gates
  pass — check, zero-bleed, no-std (`thumbv7em-none-eabihf`), check-rfcs, and
  panic-audit.

## [0.10.2] — 2026-06-29 — Apex `docs/specs` mirror resync (Milestone 2 currency)

**Release status:** withdrawn candidate

Documentation-only release. No code, API, or gate behavior changes.

The in-repo apex specification mirrors under `docs/specs/` are resynced from the
owner-approved canonical specifications, advancing their currency from v0.7.0 /
Milestone-1 to **v0.10.1 / Milestone-2-complete**:

- `docs/specs/loeres-requirements-v1.md`
- `docs/specs/loeres-external-design-v1.md`
- `docs/specs/loeres-roadmap-milestones-v1.md`

The refreshed specs record Milestone 2 as complete (RFC 004 static storage,
v0.8.0; RFC 005 typed workspace mechanics, v0.9.0; RFC 006 baseline device
kernel, v0.10.0, hardened v0.10.1), the always-reusable workspace lifecycle, the
`loeres-device` `owned-arrays` feature gate, and the implemented `panic-audit`
gate. The External Design carries the owner's review patches reconciling the
workspace-lifecycle and configuration-category wording to the v0.10.1 baseline
(including ED-011, "Device Workspace Failure Semantics Are Explicit"). Mirrored
verbatim from the approved canonical artifacts.

## [0.10.1] — 2026-06-29 — RFC 006 fail-safe hardening and closeout corrections

A corrective patch over v0.10.0, addressing the RFC 006 implementation review.
No API contract change: the kernel now fails closed on inputs the fail-safe
design always intended to reject, and the closeout artifacts/gates are brought
into line. All `no_std` / no-`alloc`, verified on `thumbv7em-none-eabihf`.

### Fixed — kernel fail-safe validation (`loeres-device::solve`)

- The step scale `step_scale()` is validated before the loop: non-finite →
  `NonFiniteInput`, `<= 0` → `InvalidInput`. A zero scale produced zero iterate
  change (false `Converged`); a negative scale inverted the descent direction.
- The initial iterate is checked finite up front; each gradient and bound
  coordinate is checked finite per step (`NonFiniteInput`). With finite inputs
  and a finite positive scale, the `clamp`-projected iterate is provably finite,
  so a buggy oracle that returns `Ok(())` after writing NaN is now rejected
  rather than silently mutating the iterate.
- Dimension-mismatch payloads use a checked `usize -> u32` conversion
  (`InvalidDimension` on overflow), matching the `loeres` / `loeres-backend-static`
  convention; the previous truncating `as u32` casts are gone.
- Defensive guard: a `ContiguousVectorAccess` bound whose returned slice length
  disagrees with `len()` now yields `InternalInvariantViolation` rather than a
  silently short `zip`.

### Added — verification

- `xtask panic-audit` is implemented and wired into `release-gate`: it scans the
  `no_std` production crates (`loeres`, `loeres-backend-static`, `loeres-device`,
  excluding `tests.rs`) for `unwrap` / `expect` / `panic!` / `todo!` /
  `unimplemented!` and logging macros on code lines (RFC 006 §6.2).
- Tests for zero / negative / NaN / infinite step scale, non-finite initial
  iterate, non-finite gradient output, and a kernel-side non-finite bound check.

### Changed — documentation

- RFC 006 normative text (§3.3, the error/recovery table, §3.8, §6.6 acceptance)
  now describes the concrete `ProjectedFirstOrderWorkspace<S, N>` binding by
  shared `S, N`, with `WorkspaceFor<P>` as the sizing contract — removing the
  contradiction with §7. A new §7.1 records measured size/footprint evidence.
- `loeres-device` crate docs updated: RFC 006 is implemented (v0.10.0), not a
  placeholder.

## [0.10.0] — 2026-06-29 — Baseline deterministic device solver kernel (RFC 006)

The final Milestone 2 contract, and the first solver kernel in the library: a
bounded-iteration box/bound-constrained projected first-order solver for
`loeres-device`, all `no_std` / no-`alloc` and verified on `thumbv7em-none-eabihf`.
Minor bump: an RFC is resolved. **With RFC 004, 005, and 006 implemented,
Milestone 2 is complete.**

The kernel reports outcomes through the RFC 014 core `SolveReport`: non-convergence
at the iteration cap is an `Ok(DeviceSolveReport)` with status `NotConverged` and
termination `IterationCap`, never a `SolverError`. Errors are reserved for invalid
configuration, invalid bounds, dimension mismatch, and oracle failures.

The kernel surface lands behind the `owned-arrays` feature, since the primal and
gradient work vectors are RFC 004 `FixedVector<S, N>`.

### Added — `loeres-device::problem` (problem contract)

- `ProjectedFirstOrderProblem<S, N>` — a box/bound-constrained first-order-oracle
  contract: a read-only `Bounds` associated type (distinct from the work vectors),
  `validate_boundary`, `lower_bound` / `upper_bound`, a problem-provided
  `step_scale` (no internal division, keeping the bound at
  `FiniteScalar + MetricScalar`), `gradient_at`, and a reporting-only
  `objective_at`.

### Added — `loeres-device::solve` (kernel, report, workspace)

- `solve_projected_first_order` — the bounded-iteration kernel. Validates the
  config and problem boundary before the loop, then iterates
  `x <- clamp(x - alpha * grad f(x), lo, hi)` until the largest coordinate change
  is within `tolerance`. `x` is an explicit in/out parameter; the workspace is pure
  gradient scratch. Panic-averse (no indexing or unwrap; RFC 002 contiguous fast
  path with per-element fallback for bounds).
- `DeviceSolveReport` — a thin wrapper over the core `SolveReport`, re-exposing
  `status` / `iterations_executed` and implementing `AsCoreReport`.
- `ProjectedFirstOrderWorkspace<S, N>` — caller-owned gradient scratch, type-pinned
  to the iterate and problem by the shared `N`; implements `DeviceWorkspace` and
  `DeviceWorkspaceDiagnostic`. `WorkspaceFor<P>` remains the RFC 005 sizing
  contract, implemented by the concrete problem family.

### Timing modes

- `EarlyExitAllowed` returns as soon as the criterion is met (`converged_early`) or
  at the cap (`not_converged_cap`). Under `constant-iteration`, `ConstantIteration`
  always runs the full `max_iterations`, reporting `converged_at_cap` /
  `not_converged_cap` with `iterations_executed == max_iterations`.

### Notes

- RFC 006 moves `proposed/ -> done/`; its `§7` records the implementation-decision
  pass (I1–I10) and the departures (concrete workspace binding, concrete work
  vectors, fast-path scope, reporting-only objective).

## [0.9.0] — 2026-06-29 — Caller-owned typed workspace mechanics (RFC 005)

The second Milestone 2 contract: the two-crate caller-owned workspace boundary,
all `no_std` / no-`alloc` and verified on `thumbv7em-none-eabihf`. Minor bump:
an RFC is resolved. Only RFC 006 (the deterministic device kernel) now remains
in Milestone 2.

This RFC defines the workspace *lifecycle and storage boundary* only. Concrete
solver workspaces, problem families, the device report type, and the solve
kernel are deliberately left to RFC 006.

### Added — `loeres-backend-static::workspace` (storage-block footprint)

- `WorkspaceFootprint` — a byte-footprint contract (`footprint_bytes()`), defined
  in the baseline; impls for the RFC 004 owned arrays (`FixedVector` /
  `FixedMatrix`) sit behind `owned-arrays`. No wrapper types are introduced — the
  RFC 004 fixed arrays are themselves the storage blocks — and no `BYTES` constant
  is added to those types (`size_of`-based, consistent with v0.8.0).

### Added — `loeres-device::workspace` (lifecycle) and `::config` (policy)

- `DeviceWorkspace` — the single essential lifecycle method `reset_for_entry`
  (overwrite-on-use; no full-buffer zeroing in the correctness path).
- `DeviceWorkspaceDiagnostic` — an always-available, ungated compact-diagnostic
  extension returning the core `DiagnosticSnapshot`; the `diagnostic-snapshot`
  feature governs only richer/optional diagnostics, never this accessor.
- `WorkspaceFor<P>` — associates a solver family with its `Workspace` type and a
  `required_workspace_bytes()` footprint (computed from `size_of`).
- `DeviceSolveConfig<S>` and `TimingMode` — runtime execution policy (not
  const-generic solver identity). `TimingMode` is `#[non_exhaustive]` with the
  `ConstantIteration` variant gated behind the `constant-iteration` feature, so
  unsupported constant-iteration use fails at compile time; downstream matches use
  a wildcard arm.
- `DeviceSolveConfig::validate()` — structural validation: rejects
  `max_iterations == 0`, non-finite tolerance (`NonFiniteInput`), and negative
  tolerance (`InvalidInput`). **It does not reject zero tolerance** — whether a
  concrete solver forbids zero is RFC 006's decision (recorded closeout
  confirmation). Returns a structured `SolverError`; never panics.
- `loeres-device` gains a forwarded `owned-arrays` feature
  (`= ["loeres-backend-static/owned-arrays"]`); baseline lifecycle/config compile
  without it.

### Notes

- Implementation-decision pass (M1–M8) accepted; correction P1 (RFC 014
  report/status wording) and the five pre-coding patches applied to the RFC.
- The cross-crate §3 boundary is enforced for free by the dependency graph and
  zero-bleed; the intra-crate workspace-vs-kernel gate is deferred to RFC 006.
- RFC 005 moved `proposed/` → `done/` (status *Implemented (v0.9.0)*); RFC index
  and cross-links updated.
- 95 tests pass (62 core + 22 static backend + 11 device); full release gate
  green (check / zero-bleed / no-std / check-rfcs).

## [0.8.0] — 2026-06-29 — Static storage engine (RFC 004); Milestone 2 underway

The first Milestone 2 contract. `loeres-backend-static` graduates from a
documented skeleton to a working static storage engine implementing the RFC 002
access surface, all `no_std` / no-`alloc` and verified on the bare-metal
`thumbv7em-none-eabihf` target. Minor bump: an RFC is resolved.

The const-assertion pattern used for the compile-time dimension invariants was
validated against the pinned MSRV (1.85.0, edition 2024) before the public
constructor signatures were frozen — a valid construction compiles, a mismatched
one fails with `error[E0080]` — so the `const fn -> Self` constructors carry no
runtime-`Result` fallback (RFC 004 §8.1).

### Added — `loeres-backend-static` static storage (feature-gated)

- `dimension` (baseline): re-exports `Dim2` / `DimensionKind`, the `STATIC_KIND`
  marker and `static_dim2` descriptor, plus the shared bounds-checked access
  primitives that the owned arrays and static views delegate to, using the
  RFC 002 §5.1 / ADR-020 error mapping (per-axis 2-D bounds, no silent
  `usize`→`u32` truncation, overflow failed closed as
  `InternalInvariantViolation`).
- `array` (feature `owned-arrays`): `FixedVector<S, N>` and
  `FixedMatrix<S, R, C, N>`, `#[repr(transparent)]` owned wrappers with
  compile-time dimension invariants (`N > 0`; `N == R*C` and `R,C > 0`),
  footprint constants (`ELEMENTS`, plus `ROWS` / `COLS` for matrices), and the
  RFC 002 access, mutable, and contiguous fast-path traits. Both report
  `DimensionKind::Static`.
- `view` (baseline): `StaticVectorView` / `StaticVectorViewMut` /
  `StaticMatrixView` / `StaticMatrixViewMut` — const-sized contiguous views over
  caller-owned `&[S; N]` / `&mut [S; N]` (peripheral buffers, DMA regions,
  RTOS-owned state). They implement the access traits **directly** — not as
  wrappers around the core `Dynamic`-reporting views — and report `Static`.

### Notes

- Implementation-decision pass (D1–D6) accepted: core-mirroring constructor
  names (`from_array` / `from_row_major_array`; `from_array_ref` / `_mut`;
  `from_row_major_ref` / `_mut`), `ELEMENTS` / `ROWS` / `COLS` footprint
  constants, module-level feature gating, no `trybuild` dev-dependency (the
  compile-fail property is documented and MSRV-validated), single `array.rs`
  (133 ELOC), and advanced `static-views` deferred (RFC 004 §7.2).
- RFC 004 moved `proposed/` → `done/` (status *Implemented (v0.8.0)*); RFC index
  and cross-links updated. A stale README enumeration of `rfcs/done/` (omitting
  `002` since v0.7.0) was corrected while adding `004`.
- 82 tests pass (62 core + 20 static backend); full release gate green
  (check / zero-bleed / no-std / check-rfcs).

## [0.7.2] — 2026-06-27 — In-repo spec mirror caught up to v0.7.0 (docs only)

A documentation-currency release that closes the apex-spec lag opened by v0.7.0.
The in-repo `docs/specs/` mirrors were last synced at v0.6.3 (RFC 002 shown as
design-finalized / not implemented); the canonical v0.7.0 specs have now been
reviewed, approved by the project owner, and replaced upstream, so this release
mirrors them into the repository. No design, contract, code, or public API
change; patch bump.

### Changed — `docs/specs/` resynced to the approved v0.7.0 design

The three in-repo specs are mirrored byte-identical from the approved canonical
v0.7.0 set. Net effect:

- RFC 002 moves from "design-finalized, not yet implemented" to **implemented in
  v0.7.0** across the requirements, external-design, and roadmap mirrors;
  **Milestone 1 is marked complete**; RFC 004–006 become the next (Milestone 2)
  work.
- **ADR-020** now appears in the requirements mirror, recording the exact-size
  `MatrixView::from_row_major` constructor contract (decision A1).
- Currency framing advanced from "as of v0.6.3" to "as of v0.7.0"; the v0.6.3
  crate-rename history (ADR-019) is preserved, not rewritten.
- The external-design mirror incorporates the two owner-review corrections: a
  leftover "Milestone 1 (`loeres`) is in progress" in the document-currency block
  fixed to "complete," and a §2.2 sentence reworded so trait method names are
  described as governed by the implemented Milestone 1 RFCs (changes via accepted
  RFC amendment or superseding RFC) rather than as future RFC topics.

As with the v0.6.4 reconciliation, the specs' "as of v0.7.0" framing reflects
design state, while this repository release carrying the mirror is v0.7.2.

### Security / threat model

No new data flows, external integrations, or auth logic. Existing controls
re-verified and remain valid.

### Verification

`cargo check`, `clippy -D warnings`, `fmt`, 62 tests, `xtask zero-bleed`,
`xtask no-std` (bare-metal `thumbv7em-none-eabihf`), and `xtask check-rfcs` all
pass; the mirrored specs are byte-identical to the approved canonical set.

## [0.7.1] — 2026-06-27 — Colocated unit-test layout (internal)

A test-organization refactor to match the project's testing guideline: a
module's unit tests live in a colocated `tests.rs` beside the module, not in a
centralized `src/tests/` tree. No production code, public API, or behavior
change; all 62 tests still run (now reported under their module path, e.g.
`access::tests::…`).

### Changed

- Moved each module's unit tests next to it and declared `#[cfg(test)] mod tests;`
  in the module:
  - `src/tests/access.rs` → `src/access/tests.rs`
  - `src/tests/scalar.rs` → `src/scalar/tests.rs`
  - `src/tests/error.rs`  → `src/error/tests.rs`  (new `src/error/` dir)
  - `src/tests/solver.rs` → `src/solver/tests.rs` (new `src/solver/` dir)
- Removed the central `src/tests.rs` and `src/tests/` and the `mod tests;`
  declaration in `lib.rs`.
- `CONTRIBUTING.md` "Tests" section reworded to state the colocated convention
  explicitly (keep `#[test]` out of the module file; pair `some_module.rs` with
  `some_module/tests.rs`; escalate to `some_module/tests/(group).rs`; do not
  centralize).

### Verification

`cargo check`, `clippy -D warnings`, `fmt`, 62 tests, `xtask zero-bleed`,
`xtask no-std` (bare-metal `thumbv7em-none-eabihf`), and `xtask check-rfcs` all
pass. `check-rfcs` scans the same core module files (unaffected by the test move).

## [0.7.0] — 2026-06-27 — RFC 002 storage-agnostic access contracts; Milestone 1 complete

The final Milestone 1 core contract. `loeres` gains the storage-agnostic vector
and matrix **access** contracts and the **dimension** descriptors, implemented
from the v0.6.1-patched RFC 002 (B1–B6) plus the implementation-decision review
(A1/B1/C1). This is a public-API addition; minor bump. Milestone 1 (the `loeres`
core contracts) is now closed.

### Added — `loeres::dimension`

- **`Dim2`** — a `Copy`, allocation-free row/column pair (`{ rows, cols }`) with
  a `const fn new`.
- **`DimensionKind`** — `Static` / `Dynamic` only; no `Borrowed` variant
  (ownership is not a dimension property, RFC 002 §3.2 / B6). The borrowed core
  views report `Dynamic`; `Static` is the const-generic backend's (RFC 004).

### Added — `loeres::access`

- **Access traits** (layout-agnostic, fallible): `VectorAccess` /
  `VectorAccessMut` and `MatrixAccess` / `MatrixAccessMut`. Element access
  returns `Result<_, SolverError>`; no panics, no layout commitment.
- **Optional contiguous fast path**: `ContiguousVectorAccess`,
  `ContiguousVectorAccessMut`, and `ContiguousMatrixAccess` — a kernel branches
  in once on `Some(slice)` for a tight loop and falls back to per-element access
  on `None` (scoped for the RFC 006 device kernel).
- **Borrowed reference views**: `VectorView` / `VectorViewMut`, and a simple
  contiguous **row-major** `MatrixView` / `MatrixViewMut`. Column-major,
  strided, and sub-matrix views are deferred to the backends (RFC 004 / 007).
- Files split by domain (`access/vector.rs`, `access/matrix.rs`) under the
  `access.rs` root (decision C1).

### Decisions recorded (implementation-decision review)

- **A1 — exact-size row-major views.** `MatrixView::from_row_major` requires
  `data.len() == rows * cols` exactly (overflow-checked). Both undersized and
  oversized slices are rejected; a prefix of a larger buffer must be sliced
  explicitly. Length mismatch → `DimensionMismatch { lhs: actual, rhs: required }`;
  `rows * cols` overflow → `InvalidDimension`. Chosen as the strict, safer
  baseline (relaxable later without breaking callers).
- **B1 — per-axis 2-D bounds.** Bounds checked row-then-column; a row violation
  reports `{ lhs: row, rhs: rows }`, a column violation `{ lhs: col, rhs: cols }`;
  both-invalid reports the row first. Coordinates are validated before any
  `row * cols + col` arithmetic.
- **B4 — checked `usize` → `u32`.** All index/dimension payloads are converted
  with `u32::try_from`; an oversized value maps to `InvalidDimension`, never a
  truncated payload.

### Changed

- RFC 002 moved `proposed/` → `done/` (Status "Implemented (v0.7.0)"); §3.6 and
  §5.1 wording firmed to the A1/B1 decisions; RFC index and cross-links updated.
- `ROADMAP.md` and the `README.md` state callout advanced to v0.7.0 / Milestone 1
  complete. Workspace version `0.6.4` → `0.7.0` (`[workspace.package]` only;
  internal path-dep requirements are now `version = "0"`).
- Tests: 37 → 62 (25 spec-driven access tests covering the RFC 002 §6.2 corpus,
  including too-large rejection, overflow, checked-conversion, per-axis bounds,
  the square-matrix axis-ambiguity limitation, and the fast-path `None` fallback).

### Security / threat model

The access contracts are pure in-process, safe-Rust slice access — no new data
flow, FFI, or auth surface. They uphold the existing edge controls:
`#![forbid(unsafe_code)]`, checked indexing (no `unwrap`/unchecked access in the
baseline), and no overlapping mutable views in core (B5). Existing controls
remain valid; no threat-model change required.

### Verification

`cargo check`, `clippy -D warnings`, `fmt`, 62 core tests, `xtask zero-bleed`,
`xtask no-std` (bare-metal `thumbv7em-none-eabihf` — `loeres::access` compiles
`#![no_std]` without `alloc`, RFC 002 §6.5), and `xtask check-rfcs` all pass.

> **Note — apex spec currency.** The canonical design specs (`docs/specs/` and
> the upstream project files) still describe RFC 002 as design-finalized /
> not-implemented and are dated "as of v0.6.3." They are owner-maintained apex
> artifacts and are intentionally not edited here; their RFC-002 status and
> currency will be reconciled in the next canonical revision.

## [0.6.4] — 2026-06-27 — In-repo spec mirror caught up to v0.6.3 (docs only)

A documentation-currency release that closes the spec divergence opened by the
v0.6.3 rename. In v0.6.3 the workspace was renamed `loeres-core` → `loeres`
everywhere except the canonical design specs under `docs/specs/`, which are the
project owner's apex artifacts and were left for the next canonical revision.
That revision is now accepted and replaced upstream, so this release mirrors it
into the repository. No design, contract, code, or public API change; hence a
patch bump.

### Changed — `docs/specs/` resynced to the accepted v0.6.3 design

The three in-repo specs are mirrored from the canonical design specifications
(byte-identical). Net effect:

- The `loeres-core` → `loeres` rename (and `loeres_core::` → `loeres::` module
  paths) now reflected throughout the specs.
- Currency bumped from v0.6.1 to v0.6.3 framing: Status lines, Document-currency
  blocks, the requirements §15 status snapshot, and the roadmap snapshot heading.
- **ADR-019** recorded in the requirements spec: the core contracts crate is
  named `loeres` (namespace reservation; foundation-crate-as-library-name
  convention; structural rename only).

No design content changed across v0.6.1 → v0.6.3; the specs' "current as of
v0.6.3" framing reflects design state, while this repository release carrying
the mirror is v0.6.4.

### Fixed — lagged narrative version labels

The v0.6.3 rename pass updated crate names but not release labels, leaving two
markers at v0.6.2. Both corrected to v0.6.4:

- `README.md` — Milestone 1 state callout.
- `ROADMAP.md` — "Current status" heading.

### Security / threat model

No new data flows, external integrations, or auth logic. Existing controls
re-verified and remain valid.

### Verification

`cargo check`, `clippy -D warnings`, `fmt --check`, 37 core tests,
`xtask zero-bleed`, `xtask no-std` (bare-metal `thumbv7em-none-eabihf`), and
`xtask check-rfcs` all pass; whole-tree currency sweep clean.

## [0.6.3] — 2026-06-22 — `loeres-core` renamed to `loeres`

Structural rename only. The core crate — the shared mathematical contracts
that all five crates depend on — is renamed from `loeres-core` to `loeres`,
and its directory moves from `crates/loeres-core/` to `crates/loeres/`. No
public API, contract, trait, type, or test changes; hence a patch bump under
Direction A of the rename review.

### Rationale

Naming the foundation crate `loeres` matches the Rust ecosystem convention
(`serde` / `serde_json`, `tokio` / `tokio-util`, etc.). 
Every downstream user of either the server or edge environment must
depend on this crate; `loeres = { … }` is the natural name for that import.

### Changed

- `crates/loeres-core/` directory renamed to `crates/loeres/`.
- `[package] name` in the crate manifest changed from `loeres-core` to
  `loeres`.
- Root `[workspace.dependencies]` key updated from `loeres-core` to `loeres`;
  path updated to `crates/loeres`.
- All four dependent crate manifests updated: `loeres-core = { workspace =
  true }` → `loeres = { workspace = true }`.
- `xtask` path strings updated throughout (`check_rfcs`, `no_std`, `zero_bleed`).
- Doc comments, crate-level README headings, `docs/src/` narrative, root
  `README.md`, `ROADMAP.md`, `CONTRIBUTING.md`, `SECURITY.md`, CI workflow
  comment, and sibling crate READMEs updated from `loeres-core` / `loeres_core`
  to `loeres`.
- **`done/` RFC Status fields updated** (R1 policy): rename noted in
  RFC 000, 001, 003, and 014.
- Workspace version bumped `0.6.2` → `0.6.3`.

### Not changed

- Public module paths inside the crate (`loeres::scalar`, `loeres::access`,
  etc.) are unchanged at the Rust level — the old `loeres_core::` prefix is
  replaced by `loeres::` automatically by the rename; module structure is
  identical.
- CHANGELOG historical entries for v0.1.0–v0.6.2 retain `loeres-core` as
  accurate historical record.
- `docs/specs/` canonical design specifications retain `loeres-core`; they are
  your apex artifacts and will be updated in the next canonical revision.

### Security / threat model

No executable logic change, no data flows, no integrations, no auth. Existing
controls remain valid.

### Verification

`cargo check`, `clippy -D warnings`, `fmt --check`, 37 core tests,
`xtask zero-bleed`, `xtask no-std` (bare-metal `thumbv7em-none-eabihf`), and
`xtask check-rfcs` all pass; whole-tree sweep clean (excluding CHANGELOG
history and canonical specs).

## [0.6.2] — 2026-06-22 — In-repo spec currency sync (docs only)

A documentation-currency release. The in-repo design specs under `docs/specs/`
had drifted behind the accepted design; most notably the **requirements** spec
was never reconciled with RFC 014, so it still framed non-convergence as a
panic/error case and lacked the status/error split — contradicting code shipped
in v0.5.0. This release resyncs them. No design, contract, code, or public API
change; hence a patch bump.

### Changed — `docs/specs/` resynced to the accepted v0.6.1 design

The three in-repo specs are now mirrored from the canonical design specifications
(byte-identical). Net effect of the reconciliation:

- **Requirements** — advanced from the `Draft for architecture review` / `v0.2`
  framing to `Accepted — Milestone 1 in progress`; added the Document-currency
  block; reconciled with **RFC 014** throughout (NG-007 and §3.5 no longer treat
  non-convergence as a panic/error case; **ADR-018** — non-convergence is a
  status, not an error — recorded). The §5.1.3 base-scalar amendment (ADR-017)
  and the six-tier scalar model were already present.
- **External design** and **Roadmap** — advanced to the `Accepted` /
  current-as-of-v0.6.1 framing with their Document-currency blocks.

### Fixed — stale narrative

- `docs/src/threat-model.md` — corrected the "contains no executable code yet"
  framing; `loeres-core` has shipped contracts since v0.4.0.
- `ROADMAP.md` — corrected the core test count (36 → 37, matching v0.6.1) and
  bumped the status label to v0.6.2.

### Security / threat model

No new data flows, external integrations, or auth logic. Per the release policy,
existing controls were re-verified and remain valid; the threat-model change is
limited to the stale framing sentence above.

### Verification

`cargo check`, `clippy -D warnings`, `fmt --check`, 37 core tests,
`xtask zero-bleed`, `xtask no-std` (bare-metal `thumbv7em-none-eabihf`), and
`xtask check-rfcs` all pass; whole-tree currency sweep clean.

## [0.6.1] — 2026-06-21 — v0.6.0 architect-review response; RFC 002 design patched

The v0.6.0 architecture review **conditionally approved** the implemented core
(RFC 001/003/014 — accepted, no rollback) and directed design patches to RFC 002
before coding, plus a few hygiene items. This patch release applies them; no
shipped public API changes (hence a patch bump).

### Changed — RFC 002 design (patched before implementation, per review B1–B6)

`rfcs/proposed/002-storage-agnostic-contracts.md` revised:

- **B1** — module is `dimension` (matching the crate and external design), not
  `dim`; the `Touches` line and re-exports updated.
- **B6** — `DimensionKind` drops `Borrowed` (an ownership property, not a
  dimension property); it now carries only `Static` / `Dynamic`.
- **B2** — core owns only a **simple contiguous row-major** matrix view;
  column-major / strided / sub-matrix views are deferred to
  `loeres-backend-static` (RFC 004). `StrideKind` removed from core.
- **B3** — added an **optional** contiguous fast-path surface
  (`ContiguousVectorAccess` / `ContiguousVectorAccessMut` / `ContiguousMatrixAccess`,
  returning `Option<&[S]>`), narrowly scoped to RFC 006 kernel needs; the
  fallible per-element traits remain the baseline. No sparse traversal (RFC 007).
- **B4** — added an explicit **access-error mapping** over the RFC 003
  `SolverError` set, with a rule that `usize` → `u32` diagnostic conversions are
  checked and **never silently truncated**.
- **B5** — core admits **no overlapping mutable views**; any future custom-strided
  mutable view (RFC 004) must be injective or read-only.
- Aligned the static-dispatch audit to `xtask check-public-api` (RFC 010),
  consistent with RFC 014.

### Changed — hygiene

- **M2** — Requirements title `v0.2 (Actually v1)` → `v1`.
- **M1** — `xtask` now documents that its command semantics (`release-gate` as the
  aggregate; `check-rfcs` as a core-module source scan) are **temporary
  scaffolding** to be reconciled with RFC 010 before that RFC is accepted (where
  `check` is the aggregate, source scans move to `check-public-api`/a source-lint,
  and `check-rfcs` validates the RFC index).

### Added — tests

- Pinned `DivisibleScalar::checked_div` behavior on **NaN / infinity operands**
  (architect §5.1): non-finite operands do not yield `Ok(NaN/inf)`; `2.0 / inf`
  legitimately yields `Ok(0.0)`. (`loeres-core`: 37 tests now.)

### Not changed (deferred by the review)

- The full `xtask` ↔ RFC 010 command reconciliation lands before RFC 010 is
  accepted. `MetricScalar::epsilon()` remains provisionally named (RFC 006/013).
  `AdvancedNumericalScalar` remains baseline-unimplemented for primitives.

### Release audit

- **Security.** No code behavior change beyond an added test; the RFC 002 and
  documentation edits introduce no data flows, integrations, or auth. No
  threat-model change; existing controls remain valid. The RFC 002 access-error
  mapping and no-overlapping-mutable-view rule *strengthen* the eventual access
  layer's fail-closed and aliasing posture.
- **Docs.** Requirements (title), ROADMAP, README state, RFC 002, and CHANGELOG
  reconciled; whole-tree link/version sweep verified.

## [0.6.0] — 2026-06-21 — RFC 001: stratified scalar capability model

Third Milestone 1 contract, and resolution of the base-scalar ordering blocker.
The architect chose **Direction B** (base scalar excludes ordering; ordering is
the separate `OrderedScalar` tier — the RFC 001 model). RFC 001 moves to
`rfcs/done/`.

### Decided / reconciled

- **Architect decision (Direction B), recorded as ADR-017:** the base scalar tier
  excludes ordering; ordering is `OrderedScalar`, and metric comparison is
  `MetricScalar: OrderedScalar`. This keeps storage/access traits free of
  comparison semantics and lets solvers state their numerical needs explicitly.
- **Requirements §5.1.3 amended** to match: the "Base scalar" row no longer
  claims ordering, and a new "Ordered scalar" row was added. (The blocker was
  tracked informally as "§5.1.2"; the wording is actually in §5.1.3.) RFC 001,
  the External Design, and the Roadmap already reflected this model.

### Added

- **`loeres_core::scalar`** — the six-tier capability model (RFC 001):
  - `BaseScalar: Copy + Clone + PartialEq + Sized` — method-based arithmetic
    (`zero`/`one`/`add`/`sub`/`mul`/`neg`/`is_zero`); requires neither
    `PartialOrd` nor `Debug`.
  - `OrderedScalar: BaseScalar + PartialOrd` — `min`/`max`/`clamp`, with a
    **NaN-propagating** float contract (deliberately unlike `f32::min`) and a
    panic-free `clamp` (returns `hi` if `lo > hi`).
  - `FiniteScalar: BaseScalar` — `is_finite`/`is_nan`/`is_infinite`.
  - `DivisibleScalar: BaseScalar` — `checked_div`/`checked_recip` returning
    `Result<_, SolverError>` (zero denominator → `NumericalDomain`; non-finite
    quotient → `Overflow`; never `Ok(inf/NaN)`).
  - `MetricScalar: OrderedScalar` — `abs`/`epsilon`/`lte_tolerance`.
  - `AdvancedNumericalScalar: DivisibleScalar + MetricScalar` — `checked_sqrt`/
    `checked_ln`/`checked_exp`; **not** implemented for primitive floats in
    baseline core (requires `libm` or a later adapter).
  - Baseline `f32`/`f64` implementations of the five non-advanced tiers
    (`crates/loeres-core/src/scalar/primitive.rs`), via a DRY macro.
- Crate-root re-exports of all six scalar traits.
- 15 spec-driven tests (`loeres-core/src/tests/scalar.rs`): base algebra,
  ordering/NaN propagation, clamp bounds + NaN + inverted-bounds, guarded
  division (including overflow-to-non-finite), finite mutual-exclusivity, and the
  scalar laws. Tests use UFCS where the trait method shadows an inherent float
  method.

### Changed

- RFC 001 moved `proposed/` → `done/` (Implemented (v0.6.0)); RFC index and all
  cross-references updated.
- `cargo xtask check-rfcs` now also audits `scalar.rs` and `scalar/primitive.rs`.
- ADR-017 added to Requirements §15 and to `docs/src/adr.md`.
- Workspace version `0.5.0` → `0.6.0`.

### Verified

- 36 tests pass (12 error + 9 solver + 15 scalar); `release-gate` green
  (check / zero-bleed / **no-std** / check-rfcs) — the scalar tiers add only
  `core`, so the edge crates still build `no_std`/no-`alloc` for
  `thumbv7em-none-eabihf`; fmt + clippy `-D warnings` clean.

### Design notes

- On a concrete `f64`, `x.min(y)` resolves to the **inherent** (NaN-ignoring)
  method; Loeres's NaN-propagating semantics apply through the trait in generic
  solver code (`S: OrderedScalar`), which is the intended use. The primitive impl
  documents this.
- `MetricScalar::epsilon()` returns the type's machine epsilon as a provisional
  default tolerance unit; the name is provisional (RFC 001 §3.6), to be confirmed
  or renamed by RFC 006/013 before first public release.
- `AdvancedNumericalScalar` is defined but intentionally has no baseline
  primitive impl; a `libm`-gated impl is a later increment.

### Release audit

- **Security.** RFC 001 adds pure `no_std` math traits and `f32`/`f64` impls — no
  `unsafe`, data flows, integrations, or auth. No threat-model change; existing
  controls remain valid. The contract *strengthens* the device safety posture:
  division is guarded (`Result`, never a panic or silent inf/NaN), `min`/`max`/
  `clamp` are panic-free, and NaN propagation surfaces contract violations to the
  next finite check rather than masking them.
- **Docs.** Requirements (§5.1.3, ADR-017), ROADMAP, README, CHANGELOG, RFC index
  updated; whole-tree cross-reference sweep verified.

## [0.5.0] — 2026-06-21 — RFC 014: core solver outcome/status taxonomy

Second Milestone 1 contract. `loeres-core` gains the `Ok`-side of the outcome
split, completing the core taxonomy alongside RFC 003's `Err` side. RFC 014
moves to `rfcs/done/`. Taken out of strict sequence ahead of RFC 001/002
because RFC 014 depends only on the (done) RFC 003, is fully scalar-agnostic,
and the RFC itself specifies implementation "directly after RFC 003"; RFC 001
(scalars) remains gated on the requirements §5.1.2 flag, and RFC 002 (access)
bounds on RFC 001.

### Added

- **`loeres_core::solver`** implementing the RFC 014 status/error split, where
  **non-convergence is a status, not an error**:
  - `StepOutcome` (`Continue` / `Converged` / `NoProgress`), `SolveStatus`
    (`Converged` / `NotConverged`, with `const is_converged`), and
    `TerminationReason` (`ConvergenceCriterion` / `IterationCap` / `NoProgress`)
    — all `#[repr(u8)]`, `#[non_exhaustive]`, **1 byte** each.
  - `IterationReport` and `SolveReport` — `#[repr(C)]`, private fields, public
    `const` constructors/accessors. `SolveReport` exposes only the four valid
    `(status, termination)` combinations via named constructors
    (`converged_early`, `converged_at_cap`, `not_converged_cap`,
    `not_converged_stalled`); the two invalid combinations are unconstructable.
    `SolveReport` is **12 bytes** (`IterationReport` 8), scalar-agnostic, and
    deliberately excludes `DiagnosticSnapshot` to stay within the 16-byte core
    ceiling.
  - `AsCoreReport` — the static-dispatch projection trait by which device
    (RFC 006) and cluster (RFC 008) reports map losslessly onto `SolveReport`.
  - Compile-time size/representation assertions per RFC 014 §4.1.
- Crate-root re-exports of all six solver types.
- 9 spec-driven tests in `loeres-core/src/tests/solver.rs` (sizes, one-byte
  enums, the four valid combinations, accessor round-trips, the `AsCoreReport`
  round-trip via a reference report, and the RFC 003 reconciliation).

### Changed

- RFC 014 moved `proposed/` → `done/` (Implemented (v0.5.0)); RFC index and all
  cross-references updated.
- Tests reorganized into `loeres-core/src/tests/` (`error.rs`, `solver.rs`) per
  the file-separation guidance, with `tests.rs` as the module index.
- `cargo xtask check-rfcs` now also audits `solver.rs` (same no-format/no-alloc
  and `#[non_exhaustive]` rules).
- Workspace version `0.4.0` → `0.5.0`.

### Verified

- 21 tests pass (12 error + 9 solver); `release-gate` green
  (check / zero-bleed / no-std / check-rfcs); fmt + clippy `-D warnings` clean.
- RFC 003 reconciliation holds: `SolverError` carries no non-convergence
  variant and no `PanicGateViolation` (confirmed by test).

### Deferred (RFC 000 granularity)

- The concrete `AsCoreReport` derivations — `DeviceSolveReport` (RFC 006,
  Milestone 2) and the cluster per-item report (RFC 008, Milestone 3) — land
  with those crates; the core trait and a reference round-trip are complete now.
- `xtask check-public-api` enforcement of the §6.3 rules (`dyn AsCoreReport`
  absent from edge APIs, no non-convergence error variant) is owned by RFC 010;
  the core satisfies the rules by construction.

### Release audit

- **Security.** RFC 014 adds only `Copy` plain-data types — no `unsafe`, data
  flows, integrations, or auth. No threat-model change; existing controls remain
  valid. The status/error split *strengthens* the device posture: non-convergence
  is a well-defined bounded outcome rather than a panic or error path.
- **Docs.** RFC index, CHANGELOG, ROADMAP, README updated; whole-tree
  cross-reference sweep verified.

## [0.4.0] — 2026-06-21 — RFC 003: allocation-free error topology

First Milestone 1 contract. `loeres-core` now ships real public API: the
allocation-free error and diagnostic topology specified by RFC 003. RFC 003
moves to `rfcs/done/` (Implemented). This is the first unit of the core
sequence (RFC 003 → 001 → 002 → 014).

### Added

- **`loeres_core::error`** — `SolverError`, a 13-variant `#[non_exhaustive]`,
  `Copy` error enum (the canonical set: `DimensionMismatch { lhs, rhs }`,
  `InvalidDimension`, `InvalidInput`, `NonFiniteInput`,
  `UnsupportedProblemStructure`, `SingularMatrix`, `IllConditioned`,
  `NumericalDomain`, `Overflow`, `WorkspaceTooSmall`, `Cancelled`,
  `BackendUnavailable`, `InternalInvariantViolation`). Implements `Debug` but
  **not** `Display`/`core::error::Error`. Adds `const fn error_code_to_str`
  (stable `snake_case` codes) and `const` classifiers `is_input_error` /
  `is_numerical_error` / `is_resource_error`.
- **`loeres_core::diagnostic`** — `DiagnosticCode` (`#[non_exhaustive]`) and the
  data-only `DiagnosticSnapshot { code, iteration, primary_index,
  secondary_index }` with a `const EMPTY` and `Default`.
- Crate-root re-exports: `SolverError`, `error_code_to_str`, `DiagnosticCode`,
  `DiagnosticSnapshot`.
- **Compile-time size budgets** (RFC 003 §3.3/§3.4): `const` assertions pin
  `size_of::<SolverError>() <= 16` and `size_of::<DiagnosticSnapshot>() <= 16`
  (both measure **12 bytes**).
- **`cargo xtask check-rfcs`** promoted from scaffold to a real gate enforcing
  RFC 003 §6.2 (no `Display`/`error::Error`/`format!`/`String`/`Vec`/`Box`/
  `alloc` in core error code) and §6.4 (`#[non_exhaustive]` on public
  error/diagnostic enums); added to `release-gate`.
- 12 spec-driven tests in `loeres-core/src/tests.rs` validating the variant set,
  size budgets, code stability/uniqueness, classification exclusivity, `Debug`,
  and that non-convergence is **not** an error variant (RFC 014).

### Changed

- RFC 003 moved `proposed/` → `done/` (Status: Implemented (v0.4.0)); RFC index
  updated; all inbound/outbound RFC cross-references rewritten to the new paths.
- Workspace version `0.3.0` → `0.4.0` (a resolved RFC is a minor bump).

### Design notes / deferred

- `error_code_to_str` matches exhaustively inside the crate, so adding a variant
  is a compile error until the mapping is updated — totality by construction.
- The three classifier helpers use a documented grouping (input = malformed
  caller data; numerical; resource); `UnsupportedProblemStructure` and
  `InternalInvariantViolation` are intentionally in no group. Flagged for
  architect confirmation of the exact partition.
- `loeres-cluster` will later wrap `SolverError` in a `Display`/`std::error::Error`
  type at the server boundary (RFC 003 §4.4); not part of core.

### Release audit

- **Security.** RFC 003 adds only plain, `Copy`, allocation-free data types —
  no `unsafe`, no data flows, no external integrations, no auth. No threat-model
  change; existing controls remain valid. The structured fail-closed error set
  in fact *supports* the threat model (no panics, no string leakage on device
  paths), and the new `check-rfcs` gate mechanically enforces the no-format /
  no-alloc core constraint.
- **Docs.** RFC index, CHANGELOG, ROADMAP, and README reflect the new state;
  whole-tree cross-reference sweep verified (no stale `proposed/003` links).

### Still open (architect)

- Requirements §5.1.2 base-scalar wording flag — gates **RFC 001** (next in the
  sequence), not RFC 003. Recommend clearing it before scalar implementation.

## [0.3.0] — 2026-06-21 — Phase 0: Cargo workspace skeleton

First implementation phase (roadmap §12.1; external design §1). This release
instantiates the workspace structure and the verification gates the structure
can already satisfy. It contains **no** solver, scalar, access, or validation
logic — those land in Milestone 1+. Design-before-code is preserved: the
skeleton realizes already-accepted structure and does not pre-empt the open
design rounds.

### Added

- **Cargo workspace** (`resolver = "3"`, edition 2024, MSRV 1.85) with the five
  crates and shared metadata via `[workspace.package]`:
  - `loeres-core` — `#![no_std]`, no `alloc`, `#![forbid(unsafe_code)]`, no deps.
  - `loeres-backend-static` — `#![no_std]`, no `alloc`; depends on `loeres-core`.
  - `loeres-device` — `#![no_std]`, no `alloc`, `#![forbid(unsafe_code)]`;
    depends on `loeres-core` + `loeres-backend-static`.
  - `loeres-backend-std` — `std`; depends on `loeres-core`.
  - `loeres-cluster` — `std`; depends on `loeres-core` + `loeres-backend-std`.
  Each crate carries its public module topography (external design §1.5) as
  documented placeholder modules, each tracing to its owning RFC. The feature
  surface from external design §1.6 is declared (no-op until its RFC wires it).
- **`xtask` automation crate** with the gates the skeleton supports implemented
  for real — `zero-bleed` (forbidden server↔edge dependency edges, roadmap §5.5),
  `no-std` (edge crates build for `thumbv7em-none-eabihf`), `check`, and an
  aggregate `release-gate` — plus the remaining RFC 010 / §5.4 gates registered
  as honest scaffolds. `cargo xtask <cmd>` alias added.
- **`rust-toolchain.toml`** pinning stable + rustfmt/clippy + the bare-metal
  target; **CI workflows** (`ci`, `no-std`, `msrv`, `release`) wired to `xtask`;
  `.github/SECURITY.md` and issue templates.
- **Docs:** per-crate `README.md`; maintainer docs `docs/src/development.md`
  (local dev / xtask) and `docs/src/adr.md` (ADR index), wired into the mdbook
  `SUMMARY.md`.

### Verified

- `cargo check --workspace --all-features` — clean.
- `cargo clippy --workspace --all-features -- -D warnings` — clean.
- `cargo xtask zero-bleed` — **PASS** (no forbidden dependency edge).
- `cargo xtask no-std` — **PASS** (`loeres-core`, `loeres-backend-static`,
  `loeres-device` build `no_std`/no-`alloc` for `thumbv7em-none-eabihf`).
- `cargo fmt --all` applied.

This meets the Phase 0 acceptance criteria (roadmap §12.1): the workspace
compiles with placeholder crates, edge-facing crates have no forbidden
dependency path, and the docs explain the server/edge split.

### Release audit

- **Security.** No executable application logic, data flows, external
  integrations, or auth were introduced — the crates expose no public API and
  the only runtime code (`xtask`) is a local dev tool that shells out to cargo.
  No new attack surface; the design-level threat model and its controls
  (compile-time server/edge isolation, FFI cluster-only/default-off,
  panic-aversion, boundary validation) remain valid. The structural isolation
  control is now **machine-enforced** by `zero-bleed` + `no-std` rather than
  asserted only in prose. `SECURITY.md` added.
- **Docs consistency.** README, ROADMAP, and CHANGELOG reflect the Phase 0
  state; the workspace layout matches external design §1.1/§1.5.

### Deferred (unchanged from v0.2.0)

- `examples/` (cluster/device) arrive with their solver milestones (M2/M3).
- Requirements §5.1.2 base-scalar wording flag remains open for the architect;
  it gates Milestone 1 scalar code, not this skeleton.

## [0.2.0] — 2026-06-21 — RFC 001 `OrderedScalar` split resolved

Design / governance baseline increment. This release resolves the first open
design round (RFC 001 — `OrderedScalar` scalar-tier split) and reconciles the
design-layer documents with it. No implementation code is included yet; coding
still follows the design-before-code workflow once Phase 0 (workspace skeleton)
lands.

### Changed

- **RFC 001 — Stratified Scalar Capability Model: five tiers → six tiers.**
  Adds `OrderedScalar` as Tier 2 (between `BaseScalar` and `FiniteScalar`):
  - `BaseScalar` now requires only `Copy + Clone + PartialEq + Sized` — it no
    longer requires `PartialOrd` or `core::fmt::Debug`. Ordering, `min`, `max`,
    and `clamp` move to `OrderedScalar`.
  - `OrderedScalar: BaseScalar + PartialOrd` defines Loeres-owned `min` / `max` /
    `clamp` with a **NaN-propagating** contract for floating-point (deliberately
    unlike `f64::min` / `f64::max`); `clamp` is panic-free with a documented
    `lo <= hi` precondition validated at the solve boundary.
  - Supertrait graph: `FiniteScalar: BaseScalar`, `DivisibleScalar: BaseScalar`,
    `MetricScalar: OrderedScalar`, `AdvancedNumericalScalar: DivisibleScalar +
    MetricScalar`. A `MetricScalar` bound therefore implies `OrderedScalar`.
  - `DivisibleScalar::checked_div` must not return `Ok` containing NaN/∞: finite
    operands whose quotient is non-finite return `Err` (`Overflow` / numerical
    domain), keeping near-zero conditioning a solver-level `MetricScalar` concern.
  - `AdvancedNumericalScalar` for primitive floats is **not** baseline core work
    (requires `libm` or a later adapter decision); transcendentals stay out of
    baseline core.
  - `epsilon()` accepted only as a provisional name (candidate
    `algorithmic_epsilon()`); to be re-decided by RFC 006 / RFC 013 before first
    public release.
  - New verification: ordering/NaN tests (§6.4) and scalar-law tests (§6.5).
- **External design reconciled to six tiers.** §2.2 scalar-family table adds the
  `OrderedScalar` row and corrects `BaseScalar` (equality only, no ordering);
  §2.3 adds an `OrderedScalar` opt-in row; §9 open question #2 (whether
  `BaseScalar` requires `PartialOrd`) is marked **resolved**.
- **Roadmap reconciled to six tiers.** §2.3 (RFC 001) capability table adds the
  `OrderedScalar` row; the "must not require division" constraint becomes "must
  not require ordering or division"; the `PartialOrd`-sufficiency and NaN-
  semantics risks are annotated as resolved.
- **ROADMAP.md / README.md** updated: open design round #1 (RFC 001
  `OrderedScalar`) is resolved; the README Design Notes describe the six tiers.

### Known reconciliation flag (deferred to the architect)

- **Requirements §5.1.2** still describes the base scalar as having
  "equality/ordering behavior", which now contradicts the six-tier `BaseScalar`
  (equality only). This apex requirements wording was **left unchanged** pending
  architect confirmation; the suggested amendment is to move "ordering" to the
  `OrderedScalar` capability. (Sibling RFCs 002/004/005/006/007 remain valid:
  `BaseScalar` is still the correct storage bound and `MetricScalar` now implies
  `OrderedScalar`, so RFC 006's box-projection step gains `clamp` for free.)

### Release audit

- **Security.** Documentation/RFC-only change — no executable code, data flows,
  external integrations, or auth logic — so no new attack surface is introduced.
  The design-level threat model (requirements §8; external design §5;
  `docs/src/threat-model.md`) and its controls (compile-time server/edge
  isolation, FFI restricted to the cluster crate and default-off, boundary
  validation, panic-aversion) remain valid and unchanged.
- **Documentation consistency.** The scalar model is now uniform across RFC 001,
  the external design, and the roadmap (no residual "five-tier" wording and no
  `BaseScalar`-with-ordering statements outside the flagged requirements line).

## [0.1.0] — 2026-06-21 — Design baseline

First release. This is a **design / governance baseline**: the public boundary,
crate topology, and contracts are frozen as accepted and proposed RFCs. No
implementation code is included yet; coding follows the design-before-code
workflow once the remaining design rounds land.

### Added

- Governing specifications (`docs/specs/`): requirements, external design, and
  roadmap & milestones (all v1).
- RFC set under `rfcs/`:
  - `done/000` — RFC lifecycle policy.
  - `proposed/001`–`009` — Milestone 1–3 contracts (scalar capabilities;
    storage-agnostic access; allocation-free errors; static storage; typed
    workspace; deterministic device kernel; dynamic/sparse backend; async
    orchestration; observability/FFI).
  - `proposed/010`–`013` — cross-cutting contracts (xtask verification
    governance; target profiles & deterministic math; validation-state policy;
    conformance corpus & numerical parity).
  - `proposed/014` — core solver outcome & status taxonomy.
- Standard project scaffolding: `README.md`, `CONTRIBUTING.md`, `LICENSE`
  (Apache-2.0), `NOTICE`, and `ROADMAP.md`; plus an mdbook skeleton (`docs/src/`)
  with a Maintainers & Contributors section that bridges the rendered book to
  the raw specifications and RFCs.

### Changed (design reconciliation incorporated into this baseline)

- Introduced RFC 014 as the single owner of the `loeres_core::solver` taxonomy;
  non-convergence at the iteration cap is now a **status**
  (`SolveStatus::NotConverged` + `TerminationReason::IterationCap`), not a
  `SolverError`.
- Reconciled RFCs 003, 005, 006, 008, 010, 011, and 013 with RFC 014: the
  canonical 13-variant `SolverError` set (`u32` dimension payloads; no
  `MaxIterationsReached`; no runtime `PanicGateViolation`); device report
  derivation via `AsCoreReport`; per-item batch outcomes carrying a core report;
  `check-public-api` governance; `SolveStatus`-based conformance.
- Cross-document cleanup: unified the RFC folder scheme to `proposed/done/archive`
  (RFC 000), flat-renumbered the roadmap and external-design RFC references,
  inserted RFC 014 into the dependency graphs, and corrected the RFC 011 target
  profiles (`thumbv7em-none-eabi` soft-float; `riscv32imac-unknown-none-elf`
  advisory; f32-first hard-float reference).

### Release audit

- **Security.** This release contains documentation and RFCs only — no
  executable code, no data flows, no external integrations, and no
  authentication logic — so no new attack surface is introduced. The
  design-level threat model (requirements §8; external design §5; consolidated
  in `docs/src/threat-model.md`) remains valid, and its controls (compile-time
  server/edge isolation, FFI restricted to the cluster crate and default-off,
  boundary validation, panic-aversion) are preserved by the current RFC set.
- **Documentation consistency.** The governing docs were verified against the
  reconciled RFC set: no stale `MaxIterationsReached` / `ConvergenceStatus`
  terminology, no milestone-style RFC numbering, and no folder-scheme drift
  outside RFC 014's explanatory prose.

[0.33.0]: https://github.com/nabbisen/loeres/releases/tag/0.33.0
[0.32.2]: https://github.com/nabbisen/loeres/releases/tag/0.32.2
[0.32.1]: https://github.com/nabbisen/loeres/releases/tag/0.32.1
[0.32.0]: https://github.com/nabbisen/loeres/releases/tag/0.32.0
[0.31.1]: https://github.com/nabbisen/loeres/releases/tag/0.31.1
[0.31.0]: https://github.com/nabbisen/loeres/releases/tag/0.31.0
[0.30.2]: https://github.com/nabbisen/loeres/releases/tag/0.30.2
[0.30.1]: https://github.com/nabbisen/loeres/releases/tag/0.30.1
[0.30.0]: https://github.com/nabbisen/loeres/releases/tag/0.30.0
[0.29.1]: https://github.com/nabbisen/loeres/releases/tag/0.29.1
[0.29.0]: https://github.com/nabbisen/loeres/releases/tag/0.29.0
[0.28.0]: https://github.com/nabbisen/loeres/releases/tag/0.28.0
[0.27.2]: https://github.com/nabbisen/loeres/releases/tag/0.27.2
[0.27.1]: https://github.com/nabbisen/loeres/releases/tag/0.27.1
[0.27.0]: https://github.com/nabbisen/loeres/releases/tag/0.27.0
[0.26.0]: https://github.com/nabbisen/loeres/releases/tag/0.26.0
[0.25.2]: https://github.com/nabbisen/loeres/releases/tag/0.25.2
[0.25.1]: https://github.com/nabbisen/loeres/releases/tag/0.25.1
[0.25.0]: https://github.com/nabbisen/loeres/releases/tag/0.25.0
[0.24.2]: https://github.com/nabbisen/loeres/releases/tag/0.24.2
[0.24.1]: https://github.com/nabbisen/loeres/releases/tag/0.24.1
[0.24.0]: https://github.com/nabbisen/loeres/releases/tag/0.24.0
[0.23.0]: https://github.com/nabbisen/loeres/releases/tag/0.23.0
[0.22.3]: https://github.com/nabbisen/loeres/releases/tag/0.22.3
[0.22.2]: https://github.com/nabbisen/loeres/releases/tag/0.22.2
[0.22.1]: https://github.com/nabbisen/loeres/releases/tag/0.22.1
[0.22.0]: https://github.com/nabbisen/loeres/releases/tag/0.22.0
[0.21.3]: https://github.com/nabbisen/loeres/releases/tag/0.21.3
[0.21.2]: https://github.com/nabbisen/loeres/releases/tag/0.21.2
[0.21.1]: https://github.com/nabbisen/loeres/releases/tag/0.21.1
[0.21.0]: https://github.com/nabbisen/loeres/releases/tag/0.21.0
[0.20.2]: https://github.com/nabbisen/loeres/releases/tag/0.20.2
[0.20.0]: https://github.com/nabbisen/loeres/releases/tag/0.20.0
[0.19.0]: https://github.com/nabbisen/loeres/releases/tag/0.19.0
[0.18.0]: https://github.com/nabbisen/loeres/releases/tag/0.18.0
[0.17.0]: https://github.com/nabbisen/loeres/releases/tag/0.17.0
[0.16.1]: https://github.com/nabbisen/loeres/releases/tag/0.16.1
[0.16.0]: https://github.com/nabbisen/loeres/releases/tag/0.16.0
[0.15.0]: https://github.com/nabbisen/loeres/releases/tag/0.15.0
[0.14.1]: https://github.com/nabbisen/loeres/releases/tag/0.14.1
[0.14.0]: https://github.com/nabbisen/loeres/releases/tag/0.14.0
[0.13.3]: https://github.com/nabbisen/loeres/releases/tag/0.13.3
[0.13.2]: https://github.com/nabbisen/loeres/releases/tag/0.13.2
[0.13.1]: https://github.com/nabbisen/loeres/releases/tag/0.13.1
[0.13.0]: https://github.com/nabbisen/loeres/releases/tag/0.13.0
[0.12.1]: https://github.com/nabbisen/loeres/releases/tag/0.12.1
[0.12.0]: https://github.com/nabbisen/loeres/releases/tag/0.12.0
[0.11.1]: https://github.com/nabbisen/loeres/releases/tag/0.11.1
[0.11.0]: https://github.com/nabbisen/loeres/releases/tag/0.11.0
[0.10.1]: https://github.com/nabbisen/loeres/releases/tag/0.10.1
[0.10.0]: https://github.com/nabbisen/loeres/releases/tag/0.10.0
[0.9.0]: https://github.com/nabbisen/loeres/releases/tag/0.9.0
[0.8.0]: https://github.com/nabbisen/loeres/releases/tag/0.8.0
[0.7.2]: https://github.com/nabbisen/loeres/releases/tag/0.7.2
[0.7.1]: https://github.com/nabbisen/loeres/releases/tag/0.7.1
[0.7.0]: https://github.com/nabbisen/loeres/releases/tag/0.7.0
[0.6.4]: https://github.com/nabbisen/loeres/releases/tag/0.6.4
[0.6.3]: https://github.com/nabbisen/loeres/releases/tag/0.6.3
[0.6.2]: https://github.com/nabbisen/loeres/releases/tag/0.6.2
[0.6.1]: https://github.com/nabbisen/loeres/releases/tag/0.6.1
[0.6.0]: https://github.com/nabbisen/loeres/releases/tag/0.6.0
[0.5.0]: https://github.com/nabbisen/loeres/releases/tag/0.5.0
[0.4.0]: https://github.com/nabbisen/loeres/releases/tag/0.4.0
[0.3.0]: https://github.com/nabbisen/loeres/releases/tag/0.3.0
[0.2.0]: https://github.com/nabbisen/loeres/releases/tag/0.2.0
[0.1.0]: https://github.com/nabbisen/loeres/releases/tag/0.1.0
