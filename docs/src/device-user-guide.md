# Device User Guide

The edge path: a deterministic, allocation-free, bounded-iteration solve you can
run inside a control loop. This page is for an integrator writing that loop, not
for a maintainer of the repository.

The runnable companion to this page is
[`examples/device-box-pfo/`](https://github.com/nabbisen/loeres/tree/main/examples/device-box-pfo).
Everything below appears there in full.

## What ships

One solver family: a **projected first-order** kernel over fixed-size static
storage. `x <- clamp(x - alpha * grad f(x), lo, hi)`, until the point passes a
test of each variable (below). It comes in two forms: over a box (the
rest of this page), and over a box together with linear inequalities `Ax <= b`
(a quadratic program; see [Adding linear inequalities](#adding-linear-inequalities)).
No LP, SOCP, or interior-point solver ships. See
[Terms of Engineering Use](https://github.com/nabbisen/loeres/blob/main/TERMS_OF_USE.md)
for the full scope statement.

Two crates, both `#![no_std]` with no `alloc`:

| Crate | What you use from it |
|---|---|
| `loeres-device` | the kernels, their workspaces and `TimingMode`; the problem traits, configs and reports are `loeres`'s, re-exported at the crate root |
| `loeres-backend-static` | `FixedVector<S, N>` — the fixed-size storage the kernel works over |

Enable the `owned-arrays` feature on both. Nothing else is required, and default
features are off in the example on purpose.

## The shape of a solve

Four things, in this order.

**1. Describe the problem.** Implement two traits. `Objective` says how many
variables there are and writes the gradient into a slice the caller supplies.
`BoxBounds` gives the lower and upper bounds as slices, with
`type Inequalities = NoInequalities`. A quadratic `½xᵀQx + cᵀx` implements
`QuadraticObjective` instead of `Objective`, by giving `Q` and `c`; `Objective`
comes with it. The cluster crate solves the same implementations.

The dimension `N` of the workspace and of `x` is a const generic, so a workspace
of the wrong size for `x` is a compile error. The problem's own sizes are checked
before the loop.

Your oracle is called inside the loop, so keep it free of panics: walk the slices
with iterators rather than indexing.

**2. Build the workspace once, and keep it.** The workspace is caller-owned and
carries only scratch — the iterate is a separate `&mut x` argument. Build it with
`BoxWorkspace::filled(0.0)`; any value does, since the kernel overwrites it
before reading. `filled` is a `const fn`, so on a device the workspace can live
in a static as well as on your stack. Reuse it across every solve; nothing in the
solve path allocates, so the second call costs no more memory than the first. The
example solves three problems with one workspace.

**3. Configure.** `BoxConfig::new(Step::Uniform(a), tolerance)` sets the step
size and the tolerance; `Step::PerVariable` in its place computes a step for each variable (see
**Choosing the step** below). `max_iterations` is a hard cap, 5,000 unless you change
it, and `tolerance` is how near each variable must be to its best value for the
solve to stop as `Converged`; it must be finite and not negative. The timing mode is an argument of the solve:
`TimingMode::EarlyExitAllowed` returns as soon as the criterion is met. The `constant-iteration` feature adds a mode that always
runs the full cap, and in the constrained kernel the full
`projection_max_sweeps` in every iteration, so neither *count* depends on the
data. Every solve then takes as long as the longest one could, so size both caps
for the time you have. This is not constant-time execution in the cryptographic
sense and must not be relied on for side-channel resistance.

**What `tolerance` means.** A solve is `Converged` when no single variable is
more than `tolerance` from its best value, the others held. It does **not** bound
the distance to the minimizer or the objective gap. With `Q = [[1, k], [k, 1]]`,
`k = 0.999999999999`, `c = (-3e-12, 3e-12)`, a box of `±5`, a start of `(0, 0)`,
a step of `0.5` and a tolerance of `1e-8`, a solve is `Converged` after one
iteration beside `(0, 0)`; the minimizer is `(3, -3)`. A smaller value is a
stricter test, and still no bound. In the constrained kernel,
`projection_tolerance` bounds how far a constraint may be broken, and how far
short of its limit one that the projection holds may stop. It is absolute, in the
units of the row: where values are near `1e4` or more, raise it and `tolerance`.

**4. Call, then read the status.** This is the part most worth internalizing:

> **Non-convergence is not an error.** Reaching the iteration cap returns
> `Ok(report)` with `SolveStatus::NotConverged`, and `x` holds the last projected
> iterate. `Err(SolverError)` is reserved for invalid configuration, invalid
> bounds, dimension mismatch, and oracle failure.

After any error, `x` holds the last completed iterate, or the initial guess.

A control loop that treats "did not converge in 5 iterations" as a failure will
discard a usable iterate. Decide deliberately what your loop does with a
`NotConverged` result — use it, extend the budget, or fall back — rather than
letting an error path make that decision for you.

`SolveStatus` is `#[non_exhaustive]` downstream, so match it with a catch-all
arm: a future status is something for your code to name, never a reason to panic.

## Adding linear inequalities

When the feasible set is a polyhedron rather than a box, use the constrained
kernel (RFC 027) instead. The problem is `minimize ½xᵀQx + cᵀx` over
`lo <= x <= hi` and `Ax <= b`. Implement `QuadraticObjective`, `BoxBounds` with
`type Inequalities = HasInequalities`, and `LinearInequalities` (which together
give `QuadraticProgram`) over fixed-size storage, then call `solve_constrained`.
`solve_box` does not accept such a problem, so its rows cannot be ignored by
mistake.

What differs from the box-only solve:

- **The constraint count `M` is a const generic and must be at least 1.** The
  workspace, `ConstrainedWorkspace<S, N, M>`, is caller-owned like the
  box-only one and reusable across solves; its footprint is
  `(5N + 3M) * size_of::<S>()` and one word, and the box workspace's is `4N * size_of::<S>()`,
  both reported through `WorkspaceFootprint`. A problem with no inequalities is not an `M = 0`
  instantiation: it uses `solve_box`.
- **The step is in the config**, since the problem description carries no
  execution parameter. `Q` must be symmetric positive semidefinite, of which a device
  checks the diagonal and no more.
  The step is only partly checked: a step at or above `2/L` is rejected, and
  nothing else about it is verified (see **Choosing the step** below).
- **There are two caps and two tolerances.** `ConstrainedConfig` adds
  `projection_max_sweeps` and `projection_tolerance` to the outer
  `max_iterations` and `tolerance`. The sweep cap is 100,000 unless you change
  it: Dykstra converges linearly, so a tight `projection_tolerance` needs a far
  larger cap than a loose one. Under `ConstantIteration` every solve runs both
  caps in full, so set them.
- **The report has two extra fields.** `projection_cap_hits` counts outer
  iterations whose projection hit its cap, and `max_constraint_violation` is
  `max(0, max_i(a_i . x - b_i))` at the returned iterate. A cap hit is not an
  error, and the returned point may then be only feasible-approximate: read both
  fields before trusting the answer. A projection that was cut off can still show
  a violation of `0`.

**Read what `Converged` says.** It is a test of the returned point, not of the
last step (RFC 081): the point is inside its bounds, no row is broken, **as
computed**, by more than `projection_tolerance`, and no single variable is more
than `tolerance` from its best value, the others held, with each row at its limit
priced into that judgement. A projection that was cut off does not refuse a point
that passes. `NotConverged` with `TerminationReason::NoProgress` means that no
further step could help: the point stays where it is and does not pass, or a row
stays broken, or the projection is cut off. `IterationCap` means the point was
still moving. The last iterate is returned either way. `projection_cap_hits`
counts every capped projection.

**With no iteration completed, `x` is your start**, which need not be inside the
box or meet any row. A solve proved `Infeasible` in its first projection is one
such. After an iteration, `x` is inside its bounds.

A device solve takes no deadline: its configuration bounds it. Each iteration
reads at most what two gradients do and, with rows,
`4 × projection_max_sweeps + 128` readings of the rows; the first iteration takes
one gradient more, and a custom objective's `gradient_into` may be called twice
more for each variable.

**It is no proof of a minimum, and no bound on the distance to one.**

- Each variable is judged alone. Variables that nearly cancel pass beside a
  point far from the minimum, and along a nearly flat edge of a linear program a
  passing point can be far from the solution.
- A row counts as at its limit when it is within
  `projection_tolerance + tolerance ×` its smallest non-zero coefficient (in
  size) of it.
- Rows close to parallel (within about 1%) are slow to project, and such a
  problem mostly ends without converging.
- A long row with most of its variables on their bounds is also slow to project,
  and the more so the longer it is.
- The slope is judged as the arithmetic computes it, so a `tolerance` finer than
  that resolves ends without converging. Rounding excuses only a linear
  variable's balance with a row's price.
- A row's price is made from the projection's multipliers, so it is only as exact
  as the projection, which `projection_tolerance` and `projection_max_sweeps`
  set.
- Over `f32` and `f64` the violation is computed in rounded arithmetic, which can
  hide one that is small beside a row's terms: `x₁ + x₂ <= 1e9` at
  `(1e9, 1e-8)` computes as met. Over `Q32` each row is rounded up.
- A correction too small to change a value is lost: over fixed point one smaller
  than a step, over floating point one small beside a large multiplier. A row the
  projection holds can then be left further short of its limit than
  `projection_tolerance`. A broken row can likewise stay broken by more than a
  fine `projection_tolerance`, and the projection run to its sweep cap; over
  fixed point, on a row with many or large coefficients.

**A bound on the objective.** The report's `objective_gap_bound()` is a bound on
`f(x) − f*`, converged or not, and `max_objective_gap` in the config makes
`Converged` need one within it. It rests on `Q` being positive semidefinite,
which on a device is your promise, and it grows with the width of the box.

**The cost of the test.** It is made after every step, or once at the end under
`ConstantIteration`. A custom objective of a box solve is tested only once its
step is within `tolerance`, and each variable tried costs one gradient: up to `N`
of them, unless its `slope_facts` answers `SlopeQuery::Value` with the one partial
derivative asked for. Where moving a variable by `tolerance` does not change the
computed slope, its curvature cannot be seen, and only a row's price can excuse
it. With rows, a test that fails at a point that has stopped moves the
prices 16 times over, about 50 reads of `A`. The bound reads `Q`'s terms once a
solve.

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
  Under `ConstantIteration` nothing ends early: every sweep and iteration runs.
  A solve that the early exit proves gets the same status, weights and `x`, and
  nothing met after the proof is an error. Where the early exit gives up with no
  proof, reporting `NotConverged`, this mode runs on and may still find one.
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
  `Converged` says that each variable alone passed the test above, so along a
  nearly flat edge of a linear program a passing point can be far from the
  optimum.
  Convergence can fail two ways. The projection's sweep cap can
  bind (`projection_max_sweeps`): the report reads `NoProgress`, with a nonzero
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
  constraint normals, and nearly parallel constraints can make the inner cap bind
  routinely.
- The step is bounded, not chosen for you; see **Choosing the step** below. No
  numeric convergence rate is claimed.
- **`Q` symmetric positive semidefinite is your promise on a device** (RFC 081).
  A solve refuses a negative diagonal entry, however small (write zero where it
  is rounding noise), and `c` or `Q` entries that are not finite, before the first
  step, and checks no more. A `Q` that is not can be
  solved to a result that is no minimum. The cluster solves check both, so test
  your problem data there.
- Device and cluster results agree within tolerance, not bitwise.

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
**meaningless unless `Q` is symmetric positive semidefinite**, which is your
responsibility on a device.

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

**The two timing modes can disagree between `converged` and `not converged`,** mostly over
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

The cluster counterpart, with a runnable example, is in the
[Cluster User Guide](cluster-user-guide.md#constrained-quadratic-programs).

## What running the example shows

<!-- example-output: device-box-pfo -->
```text
interior optimum:      converged in 100 iteration(s); x = [1.4999999999999998, -2.0, 3.9999999991851856], f(x) = 1.659806e-19
bounds active:         converged in 28 iteration(s); x = [1.0, -1.0, 0.24999999906867743], f(x) = 1.600000e1
cap reached:           not converged (iteration cap reached) in 5 iteration(s); x = [0.4410895508999999, 0.4410895508999999, 0.4410895508999999], f(x) = 1.098824e2
```

Three cases: an optimum inside the box, an optimum outside it (so the solution
sits on the boundary at `clamp(center, lower, upper)`), and a cap deliberately
set far below what the problem needs.

## What the example does and does not prove

It proves **dependency reachability**: a device integrator can solve a bounded
problem with no server-side crate in the graph. `cargo xtask examples` asserts
that against the example's *resolved* dependency graph — not its manifest — and
the example is excluded from the workspace precisely so that graph is its own
evidence rather than a product of feature unification with a sibling.

It does **not** prove bare-metal buildability. The example is a host program and
its own `main` uses `std`; that changes nothing about the edge crates, which are
`#![no_std]` with no `alloc`. The bare-metal claim belongs to `cargo xtask
no-std`, which builds the edge crates for `thumbv7em-none-eabihf`. The two
claims are separate and are kept separate deliberately — see
[Verification & Evidence](verification.md).

## Before you deploy this in something that matters

Read [Terms of Engineering Use](https://github.com/nabbisen/loeres/blob/main/TERMS_OF_USE.md).
Loeres holds no safety certification, is panic-averse rather than proven
panic-free, and makes target-scoped rather than universal determinism claims.
Timing, numerical, and certification evidence for your target is yours to
establish.
