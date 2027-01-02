# Implementation handoff — `0.34.0` slice S7: bounded time

**Architect, 2027-01-02.** RFC 083, with Amendments 1, 2 and 3.
**Status. Held** until the owner rules on Amendment 3 (§0.3 of the RFC). Do not start.

A `timeout` stops a running solve, a cluster solve can be given a deadline or a work limit, and the
tool has a work limit. **With no limit set, every result is as before, bit for bit.**

Read the RFC whole. Where its §3 and its amendments differ, the later amendment holds.

## 1. Surface

- `loeres`: `TerminationReason::TimeLimit`, `WorkLimit`; `SolveReport::not_converged_time_limit(n)`
  and `not_converged_work_limit(n)`.
- `loeres`: `Objective::check_convexity` gains `go_on: &mut dyn FnMut() -> bool`, and the function
  `MetricScalar::semidefinite_check` returns gains it too. Both are unpublished.
  `require_positive_semidefinite` and `_fixed` stay as they are.
- `loeres-cluster`: `ClusterExecutionContext::with_deadline(Instant)`, `with_work_limit(u64)`,
  `deadline()`, `work_limit()`. Of two deadlines the earlier holds, of two limits the smaller.
- `loeres-cluster`: `BatchItemOutcome::NotStarted`, `BatchSummary::not_started` (in `total()`),
  `OutcomeKind::NotStarted` labelled `not_started`.
- Tool: `loeres [--max-work <N>] FILE`.

## 2. Counting

One counter for a solve, saturating.

| where it happens | units |
|---|---|
| a gradient: the iteration's, one a custom test asks for, and the sizes of its terms the bound takes | `n·n + 10` |
| a reading of the rows from end to end | `m·(n + 8) + n + 10` |
| the prices on one variable, read a variable at a time | `m + 8` |

| code | counts |
|---|---|
| a projection sweep | 2 readings, whether or not a row is skipped |
| the test within a sweep: the violation; the held rows | 1 reading each, where made |
| a proof | 1 reading for each set of weights tried |
| `price_rows` | 2 readings |
| `rows.met` | 1 reading |
| the prices on the variables, in the test and for the refinement's slopes | `m + 8` for each variable |
| a refinement pass | 3 readings |
| the bound, beside its `rows.met` | 2 readings, and a gradient for the sizes where the objective writes them |
| `max_constraint_violation` | 1 reading |

Charge each where the read is. Box solves count the same way, with no rows. Nothing before the loop
is counted. **The rule that is tested: the loop never reads more entries of `Q` and `A` than it has
counted.**

## 3. Limits

**Where they are looked at:** before each iteration, the first gradient included; before each
projection sweep; before each refinement pass; before each gradient a custom test asks for. **Not**
before the gradient of a completed iteration, nor anywhere else.

No such step starts once the count has reached the work limit. The clock is read before the first
step, and then at the next of these places whenever 100,000 units have run since it was read. With no
deadline it is never read. A cancelled token comes before either limit and stays `Err(Cancelled)`.

**A solve that reaches a limit is the solve without it, stopped.** `x` is that of the same number of
iterations; `converged` and `infeasible` only where that solve finds them too; a test cut short, in a
refinement or among a custom objective's gradients, has not passed. An iteration that completed and
whose test was not cut short is judged as always, however late.

- `iterations_executed` is the count **completed**. The kernels' last arm reports
  `config.max_iterations`: a limit must not go through it. My trial did, and reported an iteration
  that had not run.
- The limit is named only where it stopped something: a solve that ends at its last iteration or in
  `NoProgress` with nothing cut says that.
- **A projection cut short:** restore `x` from `outer_previous`. The projection has overwritten the
  prices of the last test and the gradient: keep those prices after each test, one more vector of `m`
  in the workspace, compute the gradient again, and give the bound from them. Do not count the cut
  projection in `projection_cap_hits`.
- **Cut between iterations:** the bound from the prices of the last test, if not already computed.
- **No iteration completed:** no bound, and `x` is the caller's start. The violation is that of the
  start; where it does not fit, that error is returned, as on the proof path.

## 4. The convexity check

The kernel passes a `go_on` that answers `false` on a cancelled token or a passed deadline, and asks
it after each column of the factorization. A check told to stop returns `Err(SolverError::Cancelled)`.
**Decide by what `go_on` answered, not by the error:** a check of its own that returns `Cancelled`,
never told to stop, stays `Err(Cancelled)`. Told to stop by the deadline, the solve reports
`TimeLimit` with no iteration, without the scope of the check, and runs neither the problem's
`validate` nor the steps of `PerVariable`. The device passes one that always answers `true`.

The rustdoc of `check_convexity`: answer `Cancelled` when told to stop, and never `Ok` for a check
not finished.

## 5. Batches and telemetry

RFC 083 §3.5. `timeout` is the deadline of the context every job receives. In telemetry an item with
`TimeLimit` and one `NotStarted` take `ElapsedBucket::TimeoutOrCancelled` (Amendment 3).

## 6. Tool

- `--max-work <N>`, default `100_000_000_000`, a whole number of at least 1, else usage, exit `2`.
  It is not a key of the file.
- It applies to each solve. The second runs whenever the first ends not converged, as before.
- `max_work = 100000000000 (default)` among the settings.
- `status = 1 (not converged): stopped at the work limit, N, after k iteration(s); --max-work raises
  it`. The label is `not converged`; do not let it fall into `not accepted`.
- Where the second is stopped by the limit and not reported, the first's status line ends:
  `a second solve, with a step per variable, stopped at the work limit; --max-work raises it`.
- With no iteration completed: no `x`, violation or bound. Where the first projection did not finish,
  the status line says so.
- `--help`: the option, what a unit roughly is, that it is for each solve, and the exit status text.

## 7. Documents

- `ConstrainedReport` says the box always holds exactly. **It does not after no completed
  iteration:** `x` is then your start. Say so there, on `max_constraint_violation`, in `BoxReport`
  and in both guides. It is already untrue of a proof with no iteration.
- The device solves' rustdoc: at most, per iteration, two gradients' work and
  `4 × projection_max_sweeps + 128` readings of the rows, and for a custom objective two gradients a
  variable.
- What a unit counts may change between releases.
- `ClusterSolveConfig::timeout`, the workspace's count of buffers, both guides, `cli.md`, the
  READMEs, the `CHANGELOG`.

## 8. Tests

- RFC 083 §6, and the acceptance of Amendment 2.
- A matrix that counts its reads, on both cluster kernels and the device: reads never above the count
  (for the device, the bound of §7), over a sweep cap of 1, a proved empty system, held rows not met,
  refinement at every iteration, a custom objective.
- **Every work limit from 0 to the total** on a handful of small problems, and many limits on random
  ones: `x` is that of `max_iterations = k`; `converged` only as without the limit; no bound below
  the true gap; no new error.

## Local runs, and timing

Locally `fmt`, `clippy` and the tests of the changed crates with `CARGO_BUILD_JOBS=4`; corpus-wide
runs to CI. **The measurements of §6 need a quiet machine: ask the owner for one**, and give the load
with each figure.

## Report

A review request in `.git-exclude/review-requests/0.34.0-S7/`. Say what you did not try.
