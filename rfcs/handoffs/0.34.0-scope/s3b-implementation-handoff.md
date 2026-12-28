# Implementation handoff — `0.34.0` slice S3b: batches, and the rest of the API shape

**Architect, 2026-12-28.** RFC 082 §3.6 and what is left of §3.7.
**Passed review 2026-12-28.** Two items carried into S4a.

**No computed number changes.** `record.txt` stays as it is and passes.

The test for every choice not made here: a batch item says what a direct call would have said, and
no word in it says more than is true.

## 1. Carried from S3a, first

One commit each.

### 1.1 What a user can name

The rule, at both crate roots: **whatever it takes to write a problem, call a solve, and read all it
returns or refuses is exported there.** A user imports from one execution crate, and on a server from
that crate alone for vectors and matrices too.

| both roots, added | |
|---|---|
| from a report | `SolveStatus`, `TerminationReason`, `SolveReport`, `AsCoreReport`, and `IterationReport` if a public method returns it |
| from a refusal | `Input`, `InputFault`, `Fault`, `Extent`, `Position` |
| to write a problem | `ScalarOf`, `BaseScalar`, `MatrixAccess`, `Dim2`, `MatrixView`, `CurvatureBounds`, `ProgramShape`, `InequalityKind` |
| `loeres-cluster` | `ValidationScope`, `TrustedByCaller`, `DenseVector`, `DenseMatrix` |
| `loeres-device` | `solve_box`, `solve_constrained`, `BoxWorkspace`, `ConstrainedWorkspace`, `TimingMode`, as the cluster root exports its own |

If the rule needs a name the table misses, add it and say so. The module paths stay.

**Test:** one doctest on each crate root that uses no path but that crate's own: it writes a problem,
solves it, matches the status, and matches one refusal down to its `Input`.

### 1.2 One word for the number of variables

The cluster's `BoxWorkspace::dimension()` becomes `variables()`.

### 1.3 The old-to-new table

Add: `QuadraticObjective::gradient_into` is `quadratic_gradient_into` (an override must be renamed);
`curvature_bounds` and `suggested_step_scale` moved from `QuadraticProgram` to `QuadraticObjective`;
the associated types `Linear`, `Bound` and `Rhs` are gone; `dimension()` is `variables()`.

## 2. Batch outcomes

- `BatchItemOutcome::Solved` becomes `Finished { solution, report }`, still `#[non_exhaustive]`: the
  solve ran to its end.
- `ItemReport<S>` is `#[non_exhaustive]`, `Box(BoxReport<S>)` or `Constrained(ConstrainedReport<S>)`,
  with `status()`, `iterations_executed()`, `termination()`, `core()` and `AsCoreReport`. It is the
  report a direct call returns, not a copy of some of it.
- `BatchItemOutcome::finished(solution, report)` builds one, so a `ClusterJob` written outside the
  crate can return it. `report() -> Option<&ItemReport<S>>` reads it.
- `ConstrainedBatchDetail` and `constrained_detail()` go. A constrained job over no rows now returns
  `Constrained` with a violation of zero, as a direct call does. Say so in the changelog. What their
  documentation says about reading `projection_cap_hits` and the infeasibility flag is on
  `ConstrainedReport`'s accessors afterwards, checked against `TerminationReason`.
- The mock gateway: `MockGatewayResponse::Finished { solution, report: ItemReport<S> }`, so a test
  chooses which report it mocks.
- `BatchSummary` counts `converged` and `not_converged`, beside `failed`, `cancelled` and `panicked`.
- **Telemetry says the same words:** `OutcomeKind::SolvedConverged` and `SolvedNotConverged` become
  `Converged` and `NotConverged`, with the labels `converged` and `not_converged`. A dashboard keys on
  the labels, so the changelog names the old and the new.

## 3. `ClusterSolveConfig`

- `DispatchPolicy` and the `dispatch_policy` field go.
- The struct becomes `#[non_exhaustive]`, as the other configs are: built by `default()` or
  `parallel()`, fields public.
- `ClusterSolveConfig::parallel()`, only with `parallel-rayon`: the default with
  `execution_policy: Parallel` and `max_parallelism: usize::MAX`, since the pool is already held to
  the number of jobs and to what the machine reports. Its documentation repeats that jobs must not
  wait on one another.
- The default stays sequential.

## 4. A job that panics when dropped

Today `solve_batch` drops its jobs after the report is built, and a panic there loses every outcome.

- Every job `solve_batch` is given is dropped under the same containment as its run, **on every path
  out**, the items never run and the early error returns among them.
- An outcome already produced is kept: the solve finished, and only its cleanup failed. Say this on
  `solve_batch`.
- Under `panic = "abort"` nothing is caught, as now.
- Test: jobs whose `Drop` panics, sequential and parallel, run and cancelled; every outcome is in the
  report.

## 5. `StepOutcome`

It goes. Nothing returns it.

## 6. Matrices with no rows

`DenseMatrix`, both constructors, and `SparseMatrix` accept `rows == 0` with `cols >= 1` and no data.
No columns is refused as now, `0 × 0` included. The element limits are unchanged, and `DenseVector`
still refuses an empty vector (`b` is a slice, so `&[]` serves).

Read what else in those types assumes a row. Test: a cluster constrained solve with a `0 × n`
`DenseMatrix`, and one with a `0 × n` `SparseMatrix`, give what `MatrixView` gives, to the bit.

## 7. Acceptance

- `record.txt` unchanged; no expected number changed in any suite.
- A `ClusterJob` written outside the crate returns `finished(..)`, and the summary counts it.
- One problem solved directly and in a batch gives equal reports, box and constrained.
- Changelog: every name removed or changed here.
- Examples, READMEs and guides compile and say the new words.
- `public-api`, `panic-audit`, `no-std`, MSRV and `size-budget` pass.
- No removed name is left outside history (`CHANGELOG.md`, `ROADMAP.md`, `rfcs/`) and `docs/specs/`,
  which is the architect's.

## Order and running it

§1; then §2; §3 and §4; §5 and §6. Each commit green, `doc-build` among the checks.

The local rule holds: `fmt`, then `clippy` and tests of the changed crates, build jobs and test
threads at half the cores or fewer, lowest priority, under the heat guard. Check the load first.

## Not in this slice

Anything of RFC 081 or RFC 083.

## Review request

`.git-exclude/review-requests/0.34.0-S3b/REVIEW_REQUEST.md`. If something here cannot be done as
written, stop and report it.
