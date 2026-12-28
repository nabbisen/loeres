# Implementation handoff — `0.34.0` slice S3a: one problem description, one shape on both sides

**Architect, 2026-12-27.** RFC 082 §3.1 to §3.4, the workspaces of §3.7, and Amendments 1 and 2.
**Passed review 2026-12-28.** Three items carried into S3b.

**No computed number changes.** A solve that succeeds today returns the same iterate, iteration
count, status and violation, bit for bit. §1 proves it, and comes first.

The test for every choice not made here: a user who writes one quadratic can solve it on a device and
on a server without learning two vocabularies, and cannot solve it while silently losing a part of it.

## 1. The record, before anything else changes

One commit, on today's code: a test in `xtask` and the file it compares against.

- **Cases:** every conformance fixture that reaches a kernel, on each side it runs on; and generated
  problems from a fixed seed, at least 200 box and 200 constrained, with several sizes and row counts,
  step sizes, and both reached and unreached iteration caps. Device cases over `f64`, `f32` and
  `Q32`; cluster cases over the types it runs today.
- **One line per case:** its name, status or error code, iterations, and the bits of every element of
  `x` and, where there is one, of the violation and the cap-hit count.
- The later commits rewrite the test's calls. **The file is not edited again**; the review checks that
  one commit touched it. S4 retires it.

## 2. The traits (`loeres::problem`)

As RFC 082 §3.1 writes them: `Objective`, `QuadraticObjective`, `BoxBounds` with
`type Inequalities`, `LinearInequalities`, and `QuadraticProgram` with `shape`; the sealed
`InequalityKind` with `NoInequalities` and `HasInequalities`. Vectors are slices.

- Every `QuadraticObjective` is an `Objective` by the blanket implementation.
  `curvature_bounds` and `suggested_step_scale` move to `QuadraticObjective`.
- Every solve that ignores inequalities (`solve_box` on both sides, `solve_box_cached`, `BoxJob`)
  bounds `P::Inequalities` by a sealed marker, `BoxOnly`, implemented for `NoInequalities` alone, with
  `#[diagnostic::on_unimplemented]` saying: *this problem has inequality constraints, which
  `solve_box` would ignore: call `solve_constrained`*.
- `ProjectedFirstOrderProblem` and `ClusterProjectedFirstOrderProblem` go, with `objective_at`.
  `loeres_device::problem` goes with them.
- A box solve sees an `Objective`, so it cannot check a quadratic's shape before the first gradient.
  A `Q` of the wrong size is then `DimensionMismatch` on `Hessian` with `x` untouched. Test it.
- `DenseVector` gains `as_slice` and `as_mut_slice`.

## 3. Configs and reports (`loeres`)

`Step`, `BoxConfig`, `ConstrainedConfig`, `BoxReport`, `ConstrainedReport` as RFC 082 §3.3 and §3.4.

- `new` takes a `Step<S>`, not a bare number. `max_iterations` is 5,000 and `projection_max_sweeps`
  100,000.
- `validate` checks, in this order: `max_iterations`, `projection_max_sweeps`, `tolerance`,
  `projection_tolerance`, then the step (finite, then greater than zero).
- **One rule for every tolerance: finite and not negative.** A server now accepts zero, and both sides
  say `must not be negative` below it.
- A kernel meeting a `Step` variant it does not know returns `InternalInvariantViolation`; it does not
  guess a step.
- `ConstrainedReport::new(core, projection_cap_hits, max_constraint_violation)` with
  `with_infeasibility_evidence`, as today's device report.
- The cluster returns `ClusterRecord<R>`, private fields, with `report()`, `checked_scope()`,
  `finite()`. Batch outcomes keep their shape until S3b.
- **The documentation of today's configs and reports moves with them.** What it says `converged`, the
  tolerances and the flags do not mean is not shortened or lost.

## 4. Names and arguments

| today | from S3a |
|---|---|
| `solve_projected_first_order` / `_dyn` / `_dyn_cached` | `solve_box`, `solve_box_cached` |
| `solve_constrained_projected_first_order` / `_dyn` | `solve_constrained` |
| `ProjectedFirstOrderWorkspace`, `ClusterProjectedFirstOrderWorkspace` | `BoxWorkspace` |
| `ConstrainedProjectedWorkspace`, `ClusterConstrainedWorkspace` | `ConstrainedWorkspace` |
| `ClusterProjectedFirstOrderJob`, `ClusterConstrainedJob` | `BoxJob`, `ConstrainedJob` |
| `DeviceSolveConfig`, `ProjectedFirstOrderConfig` | `BoxConfig` |
| `ConstrainedSolveConfig`, `ConstrainedProjectedConfig` | `ConstrainedConfig` |
| `DeviceSolveReport` | `BoxReport` |
| `ConstrainedSolveReport` | `ConstrainedReport` |
| `ProjectedFirstOrderSolveRecord`, `ConstrainedSolveRecord` | `ClusterRecord<R>` |
| `ProjectedFirstOrderFiniteEvidence` | `FiniteEvidence` |
| `ProjectedFirstOrderSolveOptions` | `BoxCacheOptions` |
| `CacheableProjectedFirstOrderProblem` | `CacheableBoxProblem` |
| its `projected_first_order_key` / `_lookup` | `evidence_key` / `evidence_lookup` |

The family identifiers of the cache and of telemetry keep their names: they name the method.

Arguments, both sides: problem, `x`, workspace, config, then `TimingMode` on a device and the context
in the cluster. `x` keeps its type on each side. Each crate re-exports at its root the `loeres` types
its signatures name, and `loeres-device` also `FixedVector`, `FixedMatrix` and `WorkspaceFootprint`.
No deprecated aliases.

`CacheableBoxProblem` is a `BoxBounds` only over a problem with `NoInequalities`, and forwards
`validate`.

## 5. One order of checks

Today the two sides check in different orders, and call a problem's own check at different points.
From S3a, both solves on both sides:

1. cancellation (cluster);
2. the config, as §3;
3. sizes: the program's parts, then `x`, then the workspace;
4. finite values: `c`, `Q`, the bounds, `A`, `b`, `x`, each where that solve can see it, governed by
   the cluster's policy as today;
5. the step-size test (constrained);
6. `lower <= upper`;
7. zero rows and row norms (constrained);
8. `problem.validate()`, so that it may assume all of the above;
9. the loop.

A test breaks two things at once, for each neighbouring pair above that both sides have, and asserts
the same error from both.

## 6. Workspaces

Device: `filled(value)`, a `const fn`; both implement `WorkspaceFootprint`. Cluster:
`new(variables)` and `new(variables, constraints)`. The buffer-by-buffer constructors go. With them go
what only they held: `WorkspaceFor`, `DeviceWorkspaceDiagnostic`, `DiagnosticSnapshot`,
`DiagnosticCode` and the `diagnostic-snapshot` features. (RFC 082 lists these as removals; they land
here because the workspaces are rewritten here.)

## 7. The tool

**Every line, and every exit status, stays byte for byte what it is,** including for a file that
breaks two rules.

The tool refuses a tolerance that is zero or negative itself, since the library now accepts zero. It
does so immediately before the solve call, after everything it checks today, and only where
`max_iterations` and `projection_max_sweeps` are not zero, which keeps today's order. Compare the tool
before and after on a set of broken files that includes each tolerance case with a second fault.

## 8. Acceptance

- §1's file, unchanged; conformance, differential and exact-rational suites with **no expected number
  changed**.
- Two `compile_fail` doctests, inequalities passed to `solve_box` and inequalities implemented on a
  problem that declares none. Each sits beside a passing one that differs only in the line under test.
  Quote both compiler messages in the review request.
- Tests outside the crates that compile: a custom `Objective`; wrappers generic over the inner
  problem, of a quadratic and of a custom objective; `validate` called on a quadratic; both device
  workspaces in a `static`.
- One quadratic type, written once, solved by both crates in one test.
- Every input and fault a caller can produce is still named, on device and cluster alike.
- Every example, README and user-guide snippet compiles against the new names. Changelog: an
  old-to-new table, and the three behaviour changes (zero tolerance, the order of checks, `validate`
  last).
- `no-std`, `public-api`, `panic-audit`, MSRV and the workspace-footprint benchmarks pass.
- **Size:** `device-size-reference` moves to the new names. Report it before and after the slice, write
  each finite scan once where that is smaller, and reset the pin to the final figure.

## Carried from S2

`cargo clippy -p loeres-device --all-targets -- -D warnings` without features fails on dead code in
`tests/conformance_smoke.rs`. Own commit.

## Order and running it

§1; then the configs and reports; the traits; the names; the workspaces; the order of checks. Each
commit green. Where two cannot compile apart, join them and say so.

The local rule holds: `fmt`, then `clippy` and tests of the changed crates, build jobs and test
threads at half the cores or fewer, lowest priority, under the heat guard. Check the load first.

## Not in this slice

`Finished` and `ItemReport`, `BatchSummary`, `DispatchPolicy`, `StepOutcome`, zero-row matrices,
`ClusterSolveConfig::parallel` and the dropped-job panic (all S3b); anything of RFC 081 or 083.

## Review request

`.git-exclude/review-requests/0.34.0-S3a/REVIEW_REQUEST.md`. If something here cannot be done as
written, stop and report it.
