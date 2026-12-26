# RFC 082: One Problem, One Report, Errors That Name the Input

**Status.** Proposed

**Design approval.** Pending: the project owner.

**Author.** Architect, 2026-12-26.
**Governing scoping.** `rfcs/handoffs/0.34.0-scope/release-plan-proposal.md`, slices S2 and S3.
**Supersedes, on acceptance.** The named shapes only; the rest of each stands. RFC 003: the variants
of `SolverError` that reject input, and its diagnostic snapshot. RFC 005: its diagnostic and
workspace-sizing traits, and `DeviceSolveConfig`. RFC 004: its `diagnostic-snapshot` feature.
RFC 007: the rejection of zero rows. RFC 014: `StepOutcome`. RFC 006 and RFC 016: their problem traits and
where the step scale comes from. RFC 008: `DispatchPolicy`, and the `Solved` outcome. RFC 027: the
problem-trait storage types, and the constrained configs, reports and workspace constructors.
RFC 042: `ConstrainedBatchDetail`.

## 1. Summary

A newcomer meets three problem descriptions, four configs, four report types and two error types
that do not work with `?`. This RFC leaves one of each wherever the difference was not real.

**No computed number changes.** Every solve that succeeds today returns the same iterate, iteration
count, status and violation, bit for bit. The changes are to names, types and errors. What
`converged` means, proof of infeasibility and the step per variable are RFC 081.

This breaks most calling code. Below `1.0` a minor may, and `0.34.0` does it once.

## 2. What is wrong

| # | today |
|---|---|
| P1 | Three problem traits (`ProjectedFirstOrderProblem`, `ClusterProjectedFirstOrderProblem`, `QuadraticProgram`), with different names for the bounds and the step scale on the problem in two and an argument in the third. Adding one inequality to a box problem is a rewrite. |
| P2 | `SolverError` and `ClusterError` implement neither `Display` nor `Error`. |
| P3 | An infinite bound, a `NaN` cost and a bad start are all `NonFiniteInput`. |
| P4 | `DimensionMismatch { lhs, rhs }` is filled *actual, expected* by the constrained kernels and *expected, actual* by the box kernels. |
| P5 | A non-finite gradient is `NonFiniteInput` on the device and `NumericalDomain` in the cluster kernels. |
| P6 | Zero tolerance is accepted by device kernels and refused by cluster kernels. |
| P7 | A zero-row constraint matrix is the documented form of "no constraints", and `DenseMatrix` rejects it. |
| P8 | `BatchItemOutcome::Solved` holds points that did not converge and points that break constraints. It is `#[non_exhaustive]` with no constructor, so a `ClusterJob` written outside the crate cannot return one. |
| P9 | Public things with nothing behind them: `DiagnosticSnapshot` is only ever empty, `WorkspaceFor` is implemented only by tests, `DispatchPolicy` changes nothing, `StepOutcome` is returned by nothing, `objective_at` is required and never called. |
| P10 | The constrained device workspace takes five same-typed buffers in order. |

## 3. Design

### 3.1 One problem description

Vectors are slices. Matrices keep `MatrixAccess`, which is what lets `Q` and `A` be static, dense or
sparse. All traits live in `loeres::problem`, and both execution crates use them.

```rust
pub trait Objective<S> {
    fn variables(&self) -> usize;
    fn gradient_into(&self, x: &[S], gradient: &mut [S]) -> Result<(), SolverError>;
    fn validate(&self) -> Result<(), SolverError> { Ok(()) }
}

pub trait BoxBounds<S> {
    fn lower_bounds(&self) -> &[S];
    fn upper_bounds(&self) -> &[S];
}

pub trait LinearInequalities<S> {
    type Constraints: MatrixAccess<Scalar = S>;
    fn constraint_matrix(&self) -> &Self::Constraints;
    fn constraint_rhs(&self) -> &[S];
}

pub trait QuadraticObjective<S> {
    type Hessian: MatrixAccess<Scalar = S>;
    fn hessian(&self) -> &Self::Hessian;
    fn linear_term(&self) -> &[S];
    // Defaulted: Qx + c, accumulated as today. Override it to use structure.
    fn quadratic_gradient_into(&self, x: &[S], gradient: &mut [S]) -> Result<(), SolverError>;
    fn validate(&self) -> Result<(), SolverError> { Ok(()) }
}
```

Every `QuadraticObjective` is an `Objective` by a blanket implementation; other objectives implement
`Objective` themselves. `QuadraticProgram` stays the name for the three quadratic-and-constraint
traits together, with `shape`, `curvature_bounds` and `suggested_step_scale`.

| solve | needs |
|---|---|
| `solve_box` | `Objective + BoxBounds` |
| `solve_constrained` | `QuadraticProgram` |

So a quadratic is written once, every kernel takes it, and adding inequalities is one more `impl`.
The constrained solve stays quadratic-only, as now. A custom objective cannot take inequalities, as
now.

**S3 begins with the proof that a crate outside `loeres` can implement `Objective` beside the
blanket implementation.** If it cannot, this section comes back.

### 3.2 One name for each solve

| today | `loeres_device` | `loeres_cluster` |
|---|---|---|
| `solve_projected_first_order[_dyn]` | `solve_box` | `solve_box`, `solve_box_cached` |
| `solve_constrained_projected_first_order[_dyn]` | `solve_constrained` | `solve_constrained` |

The types are named the same way: `BoxWorkspace` and `ConstrainedWorkspace` in each crate, and
`BoxJob` and `ConstrainedJob` in the cluster.

Arguments are in one order on both: problem, `x`, workspace, config, then what only that side has
(`TimingMode` on the device, the execution context in the cluster). Each crate re-exports the
`loeres` types its signatures name, and `loeres-device` also `FixedVector`.

Workspaces are built by `new()` (device) and `new(variables[, constraints])` (cluster). The buffer
constructors go: a later release can then add a buffer without breaking a caller. Jobs, the
validation cache and the CLI are renamed to match.

### 3.3 Two configs, in `loeres`

```rust
#[non_exhaustive]
pub enum Step<S> { Uniform(S) }          // RFC 081 adds a variant

#[non_exhaustive]
pub struct BoxConfig<S> { pub step: Step<S>, pub max_iterations: u32, pub tolerance: S }

#[non_exhaustive]
pub struct ConstrainedConfig<S> {
    pub step: Step<S>, pub max_iterations: u32, pub tolerance: S,
    pub projection_max_sweeps: u32, pub projection_tolerance: S,
}
```

- `new(step, tolerance)` fills the rest with the tool's defaults: `max_iterations = 5_000`,
  `projection_max_sweeps = 100_000`, `projection_tolerance = tolerance`. Tolerance has no default,
  because what is reachable depends on the scalar and the units. The fields are public and are
  changed after construction.
- **One rule for both tolerances: finite and not negative**, everywhere (P6). The tool still
  refuses zero, which is its own rule.
- The step is in the config. No problem trait carries it.

### 3.4 Two reports, in `loeres`

`BoxReport<S>` and `ConstrainedReport<S>`, private fields, accessors, both `AsCoreReport`:

- both: `status()`, `iterations_executed()`, `termination()`;
- constrained: `projection_cap_hits()`, `max_constraint_violation()`, and
  `infeasibility_evidence()` until RFC 081 replaces it.

The device returns a report. The cluster returns `ClusterRecord<R>` with `report()`,
`checked_scope()` and `finite()`, `R` being the same report type. RFC 081 adds its fields to the two
reports, and so to both sides at once.

### 3.5 Errors

`SolverError`, `ClusterError` and `MissingCoverage` implement `Display` and `core::error::Error`,
with no allocation. Display is one plain sentence: *upper bound, element 3: not a finite number*.

The variants that reject input say which input, and what rule it broke:

```rust
SolverError::InvalidInput(InputFault)
SolverError::NonFiniteInput(InputFault)
SolverError::InvalidDimension(InputFault)
SolverError::DimensionMismatch { input: Input, expected: u32, actual: u32 }
```

- `Input` names what the caller supplied: each problem part, the start, each config field, the
  workspace, an oracle's output, and `Unspecified` for a backend that cannot know.
- `InputFault` has `input()`, `fault()` (not finite, lower above upper, not positive, negative,
  zero row, step at or above `2/L`, not symmetric, not semidefinite, over an element limit) and
  `position()`, a row and column where there is one. Its fields are private, and it has a public
  constructor, for backends and for a problem's `validate`.
- Both enums are `#[non_exhaustive]`. `size_of::<SolverError>() <= 16` stays asserted.
- The other variants are unchanged, so an oracle still returns `SolverError::Overflow`.
- The names from `error_code_to_str`, and `refusal_class`, are unchanged.

**Two rules.** `expected` is what the program's size requires and `actual` what was given (P4). A
value found non-finite **during** the loop is `NumericalDomain` on both sides (P5); one found before
it is `NonFiniteInput`.

The tool keeps its exit statuses and message texts. Where the error now says what the tool worked
out for itself, the tool uses the error.

### 3.6 Batches

- `Solved` becomes `Finished { solution, report }`: the solve ran to its end. `report` is an
  `ItemReport`, `Box` or `Constrained`, carrying the same report a direct call returns, with a
  `status()` for both. `ConstrainedBatchDetail` goes.
- `BatchItemOutcome::finished(solution, report)` lets an outside `ClusterJob` return one (P8).
- `BatchSummary` counts `converged` and `not_converged`.
- `DispatchPolicy` goes. `ClusterSolveConfig` stays sequential by default, so that no thread is
  started unasked; with `parallel-rayon`, `ClusterSolveConfig::parallel()` asks for it.

### 3.7 Also

- `DenseMatrix` and `SparseMatrix` accept zero rows, never zero columns (P7). `DenseVector` gains
  `as_slice` and `as_mut_slice`.
- Removed, having nothing behind them (P9): `DiagnosticSnapshot`, `DiagnosticCode`,
  `DeviceWorkspaceDiagnostic`, the `diagnostic-snapshot` features, `WorkspaceFor`, `DispatchPolicy`,
  `StepOutcome`, `objective_at`.

## 4. Rejected

- **A second error type that wraps `SolverError` with a location.** Two types to learn, and the
  plain one would still be the one in every trait.
- **Keeping generic vector storage in the problem traits.** Slices lose only strided vectors, which
  no backend here has, and remove two associated types from every implementation.
- **One `solve` that picks box or constrained from the problem's type.** Stable Rust cannot, and two
  names say what runs.
- **Deprecated aliases for the old names.** Two ways to do each thing, in the release meant to end
  that.

## 5. Implementation order

1. **S2, errors.** §3.5 and the two rules, on today's traits.
2. **S3a.** The coherence proof, then the traits, configs, reports, names and workspaces (§3.1 to
   §3.4).
3. **S3b.** Batches and the rest (§3.6, §3.7).

## 6. Acceptance

- The differential, conformance and exact-rational suites pass with **no expected number changed**.
  An expected error changes only where one of §3.5's two rules requires it.
- Before S3a, a test records iterates, iteration counts, statuses and violations over the corpus on
  both sides; after, they are equal bit for bit.
- One quadratic problem value is solved by all four solve functions in one test.
- For each input and fault that a caller can produce, a test names both, on device and cluster
  alike.
- A test outside the crate implements `Objective` and one implements `ClusterJob` returning
  `Finished`.
- Every example and user-guide snippet compiles against the new names, and `0.34.0`'s changelog has
  an old-to-new table.
- `no-std`, `public-api`, `panic-audit` and the workspace-footprint benchmarks pass.
