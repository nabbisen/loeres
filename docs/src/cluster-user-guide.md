# Cluster User Guide

The server path: many problems, solved as a batch, with per-item outcomes. This
page is for an integrator embedding the cluster crate in a service, not for a
maintainer of the repository.

The runnable companion to this page is
[`examples/cluster-batch-solve/`](https://github.com/nabbisen/loeres/tree/main/examples/cluster-batch-solve).
Everything below appears there in full.

## What ships

The same solver family as the edge path — a **projected first-order** kernel, over
a box and over a box with linear inequalities — over dynamic, runtime-dimensioned
storage, plus the batch orchestration around it. No LP, SOCP, or interior-point
solver ships. See
[Terms of Engineering Use](https://github.com/nabbisen/loeres/blob/main/TERMS_OF_USE.md)
for the full scope statement.

| Crate | What you use from it |
|---|---|
| `loeres-cluster` | the solves, their workspaces and job adapters, and the batch entrypoint; the problem traits, configs and reports are `loeres`'s, re-exported at the crate root |
| `loeres-backend-std` | `DenseVector<S>` — dynamic dense storage |

The example enables `parallel-rayon` on `loeres-cluster` and `dense` on
`loeres-backend-std`. Every cluster feature is server-only; `ffi-gateway` is a
reserved activation gate and is never a default.

## The shape of a batch

**1. Describe the problem.** Implement `Objective`, which says how many
variables there are and writes the gradient into a slice, and `BoxBounds`, which
gives the lower and upper bounds as slices, with
`type Inequalities = NoInequalities`. A quadratic implements
`QuadraticObjective` instead of `Objective`. These are the traits the device
crate solves; here the sizes are runtime values.

**2. Wrap each problem in a job.** `BoxJob::new` takes the
problem, a starting iterate, and a `BoxConfig`, which holds the step. Then erase
it:
`Box<dyn ClusterJob<S>>`. That erasure is the dispatch barrier — the
monomorphized kernel is erased once, at the orchestration boundary, so batch
handling stays one code path regardless of how many problem types you submit.

**3. Configure the batch.** `ClusterSolveConfig::default()` runs the jobs one at
a time. `ClusterSolveConfig::parallel()`, with `parallel-rayon`, runs them on a
thread pool. Its fields are public: `max_parallelism`, an optional cooperative
`timeout` for the whole batch, a cancellation poll hint, the validation
policy, and the execution policy. `BatchExecutionPolicy`
normalizes `Parallel` to `Sequential` when `parallel-rayon` is not compiled in,
so a build without the feature behaves deterministically rather than failing.
`max_parallelism` is an upper limit: a batch starts at most one thread for each
job, and at most as many as the machine offers, so **jobs must not wait on one
another**.

**4. Call `solve_batch`, then read each outcome.** The separation that matters:

> A top-level `Err(ClusterError)` means an **orchestration** failure — invalid
> global config, worker-pool init, runtime shutdown. Per-item solver failures
> never surface there. They are carried in the returned outcomes.

So one bad problem does not fail the batch. Its neighbours still solve.

## Reading per-item outcomes

`BatchItemOutcome` has four shapes, and the first one carries a distinction worth
reading twice:

| Outcome | Meaning |
|---|---|
| `Finished { solution, report }` | the solve ran to its end and produced a solution — **`report.status()` may be `NotConverged`** |
| `Failed { error }` | a fail-safe `SolverError` prevented a solution |
| `Cancelled` | cooperative cancellation, pre-dispatch cancellation included |
| `NotStarted` | the batch's `timeout` had passed before the item began: its job was not run |
| `Panicked` | a worker panic contained at the item boundary |

A kernel called directly on your own `x` leaves it, after any error and after
cancellation, at the last completed iterate or the initial guess.

`Finished` does not mean converged. An item that hit its iteration cap is
`Finished` with a `NotConverged` report and a usable last iterate; what to do
about it is the caller's decision, not an error path's. An item proved
infeasible is `Finished` with an `Infeasible` report, and its iterate is no
solution. `BatchSummary` counts `converged`, `not_converged` and `infeasible`
separately for exactly this reason — a dashboard that sums them into "succeeded"
throws away the distinction. A batch item gives the report and not the weights
of the proof; solve it with `solve_constrained` and your own workspace for those.

`report` is an `ItemReport`, `Box` or `Constrained`, holding the same report a
direct call returns. It answers `status()`, `iterations_executed()` and
`termination()` for either kind. A `ClusterJob` of your own returns
`BatchItemOutcome::finished(solution, report)`.

`Panicked` has one precondition: worker-panic containment applies only when the
host process uses `panic = "unwind"`. Under `panic = "abort"` a panic aborts the
process and no containment is promised.

Both `ClusterSolution` and `SolveStatus` are `#[non_exhaustive]` downstream.
Match with a catch-all arm.

## A deadline and a work limit

A batch's `timeout` stops a running solve too: it is the deadline of the context
every job receives, and an item it stops is `Finished` with `TimeLimit`. A solve
you call yourself takes a deadline, a work limit or both through its context:

```rust,ignore
let context = context
    .with_deadline(Instant::now() + Duration::from_millis(100))
    .with_work_limit(1_000_000_000);
```

With neither, a solve runs as its config says. One that reaches a limit returns
`Ok`, `NotConverged`, with `TerminationReason::TimeLimit` or `WorkLimit`. It is
the solve without the limit, stopped: `x` is that of as many iterations,
`iterations_executed` says how many, and it answers `converged` or `infeasible`
only where that solve would too. A cancelled solve still returns
`Err(Cancelled)`, whatever limit has passed.

- **With no iteration completed, `x` is your start, and need not be inside the
  box**, and there is no bound. A constrained solve stopped inside its first
  projection is such a solve.
- **The work limit counts units of about one entry of `Q` or `A` read.** The same
  solve stops at the same place on every machine; what a unit counts may change
  between releases. Each solve is given the whole limit.
- **Neither is exact to the instruction.** They are looked at before each
  iteration, each projection sweep, each pass that refines the prices, and each
  gradient the test asks of a custom objective, and between the columns of the
  convexity check for the deadline. A solve overruns by what runs between two of
  these, which is more for a larger problem. A call of your own objective, and
  the checks that read the input once, run to their end.
- A `ClusterJob` of your own stops only as far as it reads
  `ClusterExecutionContext::deadline` and `work_limit`.

The device solves take neither: `max_iterations` and `projection_max_sweeps`
bound them.

## What running the example shows

<!-- example-output: cluster-batch-solve -->
```text
interior optimum:          converged in 100 iteration(s); x = [1.4999999999999998, -2.0, 3.9999999991851856]
bounds active:             converged in 2 iteration(s); x = [1.0, -1.0]
cap reached:               not converged (cap reached) in 5 iteration(s); x = [0.4410895508999999, 0.4410895508999999]
inverted bounds:           failed: lower bound, element 0: above the upper bound

4 item(s): 2 converged, 1 not converged, 1 failed, 0 cancelled, 0 panicked
```

Four items: two that converge, one whose cap is deliberately too low, and one
with `lower > upper`, which is rejected before the loop as a per-item `Failed`.
The batch itself returns `Ok`.

## Constrained quadratic programs

The runnable companion for this section is
[`examples/cluster-qp-constrained/`](https://github.com/nabbisen/loeres/tree/main/examples/cluster-qp-constrained).

When the feasible set is a polyhedron, use the constrained kernel (RFC 027):
`minimize ½xᵀQx + cᵀx` over `lo <= x <= hi` and `Ax <= b`. The problem is
described by implementing `QuadraticObjective`, `BoxBounds` with
`type Inequalities = HasInequalities`, and `LinearInequalities`, which together
give `QuadraticProgram` — over dynamic storage; `A` may be dense, CSR, or any
`MatrixAccess`. Then call `solve_constrained` with the problem, an iterate, a
`ConstrainedWorkspace::new(n, m)` (allocated once, reusable), a
`ConstrainedConfig`, which holds the step, and a `ClusterExecutionContext`.

It returns a `ClusterRecord`, whose `report()` is a `ConstrainedReport`: status,
iterations, termination, `projection_cap_hits()`,
and `max_constraint_violation()` — the terminal constraint violation
`max(0, max_i(a_i . x - b_i))`. **Read the violation beside the status.** An inner
projection cap hit is not an error, so the returned point may be only
feasible-approximate.

**What `tolerance` means.** A solve is `Converged` when no single variable is
more than `tolerance` from its best value, the others held (RFC 081). It does
**not** bound the distance to the minimizer or the objective gap. With
`Q = [[1, k], [k, 1]]`, `k = 0.999999999999`, `c = (-3e-12, 3e-12)`, a box of
`±5`, a start of `(0, 0)`, a step of `0.5` and a tolerance of `1e-8`, a solve is
`Converged` after one iteration beside `(0, 0)`; the minimizer is `(3, -3)`. A
smaller value is a stricter test, and still no bound.
`projection_tolerance` bounds how far a constraint may be broken, and how far
short of its limit one that the projection holds may stop. It is absolute, in the
units of the row: where values are near `1e4` or more, raise it and `tolerance`.

**`Converged` is a test of the returned point.** The point is inside its bounds,
no row is broken, **as computed**, by more than `projection_tolerance`, and no
single variable is more than `tolerance` from its best value, the others held,
with each row at its limit priced into that judgement. A projection that was cut
off does not refuse a point that passes. `NotConverged` with
`TerminationReason::NoProgress` means that no further step could help: the point
stays where it is and does not pass, or a row stays broken, or the projection is
cut off. `projection_cap_hits` counts every capped projection. A projection that
was cut off can still show a violation of `0`.

**That is all it says.** It does not make the point a minimum. Each variable is
judged alone; a row counts as at its limit when it is within
`projection_tolerance + tolerance ×` its smallest non-zero coefficient (in size)
of it; and along a nearly flat edge of a linear program a passing point can be far from
the solution. The slope is judged as the arithmetic computes it, so a tolerance
finer than that resolves ends without converging, and rounding excuses only a
linear variable's balance with a row's price. A row's price is made from the
projection's multipliers, so it is only as exact as the projection, which
`projection_tolerance` and `projection_max_sweeps` set; rows close to parallel
(within about 1%) are slow to project, and such a problem mostly ends without
converging. A long row with most of its variables on their bounds is also slow
to project, and the more so the longer it is. Over `f32` and `f64` the violation is computed in rounded
arithmetic, which can hide one that is small beside a row's terms: `x₁ + x₂ <=
1e9` at `(1e9, 1e-8)` computes as met. Over `Q32` each row is rounded up.

A correction too small to change a value is lost: over fixed point one smaller
than a step, over floating point one small beside a large multiplier. A row the
projection holds can then be left further short of its limit than
`projection_tolerance`. A broken row can likewise stay broken by more than a fine
`projection_tolerance`, and the projection run to its sweep cap; over fixed point,
on a row with many or large coefficients.

**A bound on the objective.** The report's `objective_gap_bound()` is a bound on
`f(x) − f*`, converged or not, and `max_objective_gap` in the config makes
`Converged` need one within it. It rests on convexity, so where that was not
checked it rests on your promise, and it grows with the width of the box.

**The cost of the test.** A custom objective of a box solve is tested only once
its step is within `tolerance`, and each variable tried costs one gradient: up to
`n` of them, unless its `slope_facts` answers `SlopeQuery::Value` with the one
partial derivative asked for. Where moving a variable by `tolerance` does not
change the computed slope, its curvature cannot be seen, and only a row's price
can excuse it. With rows, a test that fails at a point that has stopped moves the
prices 16 times over, about 50 reads of `A`. The bound asks for the terms of the
gradient once a solve: for a sparse `Q`, override `quadratic_term_sizes_into` as
you override the gradient.

The example shows three cases:

<!-- example-output: cluster-qp-constrained -->
```text
slack halfspace:     converged in 58 iteration(s); x = [1.714286, 1.142857]; violation = 0.000e0; projection cap hits = 0
active halfspace:    converged in 42 iteration(s); x = [1.500000, 0.500000]; violation = 0.000e0; projection cap hits = 0
infeasible:          infeasible in 0 iteration(s); projection cap hits = 0; proved by weights [65.6]
```

The first two agree with the closed forms, `Q⁻¹(4, 2) = (12/7, 8/7)` and the KKT
point `(1.5, 0.5)`. The third asks for `x0 <= -1` where `x0 >= 0`: it is proved to
have no point before an iteration completes, so there is no solution to print.

**A batch item says what a direct call says** (RFC 082). A `ConstrainedJob`
finishes with `ItemReport::Constrained`, holding the `ConstrainedReport` that
`solve_constrained` returns: `projection_cap_hits()` and
`max_constraint_violation()` included. The weights of a proof are held by the
workspace, which a batch job does not give back: solve such a problem directly to
read them. A problem over no rows is `Constrained` too, with a violation of zero. The `m = 0` case (no inequalities)
is accepted and performs the single exact box projection with no Dykstra sweep —
the RFC 016 step, operation for operation. Results match RFC 016 up to the sign of
zero **when the two oracles coincide** (`Q = I`, `c = −t`); for a general `Q` the
oracles differ in floating point and the agreement is within tolerance, not exact
(RFC 027 §0.2.5). It additionally rejects a step at or above `2/L`
(RFC 032), which RFC 016 would run.

**`Infeasible`, with a proof** (RFC 081 §5). A constrained solve answers
`SolveStatus::Infeasible`, with `TerminationReason::InfeasibilityProved`, when it
holds weights proving that no point within your bounds meets every row within
`projection_tolerance`. For weights `λ ≥ 0` and `a = Aᵀλ`,
`φ = Σⱼ min(aⱼ loⱼ, aⱼ hiⱼ) − λᵀb` is at most `projection_tolerance · Σλ`
wherever such a point exists, and the kernel claims only when `φ` is above that
by more than rounding can have put into it. The weights come from the projection,
tried at sweeps 64, 128, 256 and so on, and at its last. Box solves are never
infeasible.

- The solve ends at once. `x` is the last completed iterate, **not a solution**.
- `workspace.infeasibility_weights()` then gives the proof, one weight a row, so
  that you can check it yourself.
- After `Converged`, `workspace.constraint_prices()` gives each row's price: how
  fast the objective falls as that row's limit is raised, in the objective's units
  per unit of the row. Both return `None` after any other outcome, and before a
  solve.

**What is not proved reads `not converged`.**
A problem is proved when it is clearly empty, and goes unproved as the
contradiction nears the tolerance. On generated sets in four variables within
`±1`, three rows contradicting each other by a margin:

| Margin of the contradiction | `f64` | `f32` | `Q32<16>` |
|---|---|---|---|
| `1e-1` (100 sets) | 100 | 100 | 100 |
| `1e-4` (100 sets) | 100 | 11 | 0 |
| `1e-8` (60 sets) | 15 | 0 | 0 |

The tolerance was `1e-10` over the floating types and one raw unit over
`Q32<16>`, and the sweep cap up to 16,384. Most proofs came at sweep 64 or 128;
the slowest took 8,192.

- **Give the bounds your problem has.** The proof is about points within them.
  Over `f64`, with bounds of `±1e9` standing for no bound, sets contradicting by
  `1e-1` were all still proved; by `1e-4`, 2 of 30 in four variables and none of
  10 in twenty.
- **Over `Q32<16>`, a very wide margin can end in an error.** The multipliers,
  and the box's correction that grows with them, can leave the type's range,
  which ends at 32,768, before the first test, at sweep 64. The solve then
  returns an overflow error. Three rows contradicting each other by `10` or by
  `100`, in four variables within `±1`, were proved in all of 100 sets; by
  `1,000`, in 87, and the other 13 overflowed.
- **A sweep cap below 64 tries the weights at its last sweep**, and
  `projection_max_sweeps = 16` proved those 13. The row `−1.125·x ≤ −600` with
  `x` within `±2.5` is proved with a cap up to 61 and overflows from 62;
  `−1.125·x ≤ −39.7` is proved at every cap. A low cap also limits what a
  feasible problem gets.

**Limits of this kernel** (RFC 027 §11.6):

- **LP is expressible (`Q = 0`), without a convergence guarantee** (RFC 039).
  A linear variable must have no more than `tolerance` of room against its cost
  and its rows' prices, so a small step along a cost is not `Converged`. Along a
  nearly flat edge, rounding can still pass a point far from the solution.
  Convergence can fail two ways. The projection's sweep cap can bind
  (`projection_max_sweeps`): the report reads `NoProgress`, with a nonzero
  `projection_cap_hits`. Or, since a linear objective sets no stability upper
  bound on the step, the outer iteration cap can run out, when a wide box is
  paired with a small step scale: the report reads `IterationCap`, here with
  **zero** cap hits. `termination()` tells the two apart; the count alone does
  not. The iteration count in that case is about
  `extent / (step_scale · |c|)`; the remedy is to scale the step to the
  problem's extent, not to raise `max_iterations` indefinitely.
- **Not every empty set is proved empty.** One that is not reads `NotConverged`
  with a positive violation, so that status does not say that a point exists. One
  that is empty by less than `projection_tolerance` can read `Converged`. An
  empty set can also end in an error, when a value leaves the scalar's range
  before a proof is found.
- The projection is inexact by design. Its rate is set by the angles between
  constraint normals, nearly parallel constraints can make the inner cap bind
  routinely, and `projection_max_sweeps`, 100,000 unless changed, must suit
  `projection_tolerance`.
- The step is bounded, not chosen for you; see **Choosing the step** below. No
  numeric convergence rate is claimed.
- `Q` must be symmetric positive semidefinite; see **Convexity** below for what
  is checked.
- Device and cluster results agree within tolerance, not bitwise.

**Convexity (RFC 081).** Before the first step a solve refuses a problem that it
can see is not convex, as `InvalidInput` naming `Q`:

| check of a quadratic's `Q` | `f32`, `f64` | `Q32` |
|---|---|---|
| no diagonal entry is negative | always | always |
| exactly symmetric | unless you vouch for `SYMMETRY` | unless you vouch for `SYMMETRY` |
| positive semidefinite, within a tolerance | unless you vouch for `POSITIVE_SEMIDEFINITE` | your promise |

You vouch for a check with its scope in `TrustedByCaller`, or, under
`RespectBackendValidationState`, with cached evidence that records it. The record's
`checked_scope` names what was checked, and never what you vouched for.

The tolerance does not cover the diagonal. A diagonal entry below zero is refused
however small, vouching does not skip that check, and
`require_positive_semidefinite` refuses it too. Where the entry is rounding noise,
write zero. A matrix that is very slightly not convex elsewhere still passes,
within rounding.

The last two checks take `n²` values and `O(n³)` operations before the first
step. The workspace allocates the memory at the first solve that needs it and
keeps it, each job of a batch its own, and the check does not poll for
cancellation. Each job checks its own `Q`, also when jobs share one. To check once,
run `require_symmetric` and `require_positive_semidefinite` yourself and vouch for
both for the batch, which vouches for every matrix in it. **Above 4,096 variables neither is started:** the solve returns
`InvalidDimension`, `too large for the convexity check`, unless you vouched for
every check the number type has. So a large sparse problem that you know to be
convex needs `SYMMETRY` and `POSITIVE_SEMIDEFINITE` in the trusted scope.

A custom `Objective` is checked only if it writes `check_convexity`. A wrapper of
your own that forwards `Objective` and not that method loses the check of what it
wraps.

**Choosing the step (RFC 032).** The kernels take the step from the config: one number,
`Step::Uniform(a)`, which they never choose, or `Step::PerVariable`, further down. With one step,
for symmetric positive semidefinite `Q`, projected gradient with
an exact projection converges, in exact arithmetic, for a step below
`2 / lambda_max(Q)`, which the library does not compute. It gives you two cheap bounds instead, from
`QuadraticObjective::curvature_bounds()`:

| Bound | Value | Guarantees |
|---|---|---|
| `lambda_max_upper` (`U`, Gershgorin) | `max_i sum_j abs(Q_ij)` | `U >= lambda_max` |
| `lambda_max_lower` (`L`) | `max_i Q_ii` | `L <= lambda_max` |

| Your step `a` | What is known | What the kernel does |
|---|---|---|
| `a < 2 / U` | converges, **when the projection is exact** | accepts |
| `2 / U <= a < 2 / L` | **indeterminate**: it holds steps that converge and steps that do not | **accepts, and makes no claim** |
| `a >= 2 / L` | can diverge | rejects as `InvalidInput` |

A projection onto a box is exact. The projection onto linear inequalities is not,
so over those **no convergence claim is made**. At or above `2 / L` the step is
rejected also where a bound would have held it. Over `f32` and `f64`, `U` and `L`
are computed in rounded arithmetic.

`suggested_step_scale()` returns `1 / U`, which is in the first row. It is not
tuned to the problem, and `U` can overestimate `lambda_max`. **Nothing calls it for you** —
substituting a step silently would change results — so put it in the config yourself. If you
know `lambda_max`, or have measured your own step, use that. Both bounds are
**meaningless unless `Q` is symmetric positive semidefinite**, which
`curvature_bounds()` does not check; a solve checks what **Convexity** above
says.

None of this table applies to an LP (`Q = 0`): `U = 0`, so `suggested_step_scale()`
returns `NumericalDomain` rather than a number — correctly, since there is no
curvature-derived step to offer. That does not mean no safe step exists: with no
curvature to overshoot, a linear objective has **no stability upper bound** on
`a` at all. See **Limits of this kernel** above for how to choose one instead.

**A step for each variable (RFC 081).** Where variables are written in different units, one step
for all has to suit the stiffest and hardly moves the rest: with `Q = diag(1e6, 1e-6)`, one step of
`1e-6` does not converge. `Step::PerVariable`, which carries no number, computes a step for each
variable from the problem before the first iteration, and with constraints weights the projection by
the same steps. A variable with curvature takes `1 / (Qⱼⱼ·sⱼ)`, where `sⱼ` is 1 plus its couplings
`|Qⱼₖ| / √(Qⱼⱼ Qₖₖ)`; one without takes a step from the width of its box, its cost and the rows it
is in. The `2 / L` refusal does not apply, and the prices and `converged` mean what they do with one
step.

**It is not better in general.** With constraints, a variable with a little curvature, beside
variables with much more, can keep the solve from converging: give it none, or use
`Step::Uniform`. Over `Q32<16>` it helps where units differ and can do much worse than one step
elsewhere: on problems that minimise a largest value, none of 20 solved against 19 or 20. Over fixed
point a row is met only to about `Σⱼ aᵢⱼ² dⱼ` steps of the type, `dⱼ` being the step of variable
`j`, so give a `projection_tolerance` at least that large. Over fixed point a step is never above the
rule's, and where many variables are weakly coupled it is smaller: safe, and slower. It is not a
method for linear programs. A step, or a row's norm weighted by the steps, that the number type
cannot hold refuses the solve with `InvalidInput`, and `x` is not written.

**`infeasible` is proved less often near the tolerance, and after more sweeps** than with one step.
On systems of 4 variables with no solution by a small margin, within 16,384 sweeps: over `f64`, empty
by `1e-8`, 8 of 60 were proved against 15; over `f32`, empty by `1e-4`, 3 of 100 against 11; over
`Q32<16>`, two opposite rows `1e-2` apart, 53 of 60 against 60. The median proof took up to 8,192
sweeps, against 64 to 128. What is not proved reads `not converged`.

**On a device the two timing modes can disagree between `converged` and `not converged`,** mostly over
fixed point: constant iteration tests only the last point, and that point can move after early exit
would have stopped. Neither answer is wrong. In one test over `Q32<16>`, of 8 variables in units
`1e2` apart with tolerances of 16 steps of the type, 10 of 30 problems converged with early exit and
not with constant iteration; with one step for all none differed. A larger `projection_tolerance`
leaves fewer.

A custom `Objective` writes `per_variable_steps_into`: into a buffer of zeros, a step greater than
zero and finite for each variable with curvature, and nothing for one without. Without it the solve
answers `InvalidInput`, `step: not available for this objective`. A wrapper of your own must
forward it.

**The rate.** With an exact projection, `Q` positive *definite* and a step in
`(0, 2 / U)`, the iteration contracts linearly by
`max(|1 - a*lambda_min|, |1 - a*lambda_max|)`. The library computes neither
eigenvalue, so it states this *form* and its dependence on `lambda_min`, not a
number; for a merely semidefinite `Q` no rate is claimed. The inexact projection
is a separate matter (see the limits above). Choosing the suggested step does
**not** make the projection exact: the nearly-parallel-constraint fixtures in the
adversarial conformance suite fail *at* the suggested step.

The two caps multiply: worst-case work is `max_iterations x projection_max_sweeps`
sweeps. A service that takes those values from a request should bound both.

## Server-side boundaries to know about

These are stated in full in
[Terms of Engineering Use](https://github.com/nabbisen/loeres/blob/main/TERMS_OF_USE.md);
the short form:

- **Observability** is metadata-only and redacted by default. That reduces
  disclosure risk; it does not by itself establish multi-tenant isolation, and no
  multi-tenant stress or isolation evidence exists.
- **The gateway surface is a safe mock only.** No native or FFI adapter ships,
  and enabling `ffi-gateway` does not provide one.
- **Validation evidence caching is process-local** — neither persistent nor
  distributed — and never skips per-call current-iterate or hot-loop
  numerical-domain checks.
- **Conformance evidence is a bounded smoke corpus**, small and fixed-dimension.
  It is not broad numerical parity, large-N validation, or throughput evidence.
