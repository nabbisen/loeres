# RFC 082: One Problem, One Report, Errors That Name the Input

**Status.** Accepted (design frozen 2026-12-26). Amendment 1 is approved. Amendment 2 was made the
same day, under RFC 000's in-place-amendment rule, and awaits the owner.

**Design approval.** The project owner accepted this RFC on 2026-12-26 (*"Yes. Accepted. Verify
carefully it matches my fundamental philosophy."*). The verification found that the first text let a
solve ignore a problem's inequalities, and other defects; the owner approved Amendment 1, which
repairs them (*"Yes. Approved."*). Amendment 2 came from writing the S2 handoff against every site
that raises an input error. **The handoff is not in force until Amendment 2 is approved.** What was
run is in `rfcs/handoffs/0.34.0-scope/rfc082-verification.md`.

**Author.** Architect, 2026-12-26.
**Governing scoping.** `rfcs/handoffs/0.34.0-scope/release-plan-proposal.md`, slices S2 and S3.
**Supersedes.** The named shapes only; the rest of each stands. RFC 003: the variants of
`SolverError` that reject input, its diagnostic snapshot, and its §3.5, which forbids `Display` in
`loeres`. RFC 005: its diagnostic and workspace-sizing traits, and `DeviceSolveConfig`. RFC 004:
its `diagnostic-snapshot` feature. RFC 007: the rejection of zero rows. RFC 014: `StepOutcome`.
RFC 006 and RFC 016: their problem traits and where the step scale comes from. RFC 008:
`DispatchPolicy`, and the `Solved` outcome. RFC 027: the problem-trait storage types, and the
constrained configs, reports and workspace constructors. RFC 042: `ConstrainedBatchDetail`.

## 0.1 Amendment 1 — verification against the code (2026-12-26)

1. **`solve_box` would have ignored inequalities.** A problem with inequalities also met what
   `solve_box` asked for. It compiled, solved the problem without them, and could report `converged`
   on a point that breaks them. Today's two separate traits prevent this; the first text removed the
   protection, and its own acceptance test asked for the call. Now a problem declares whether it has
   inequalities, and one that does cannot be passed to `solve_box` (§3.1).
2. **The coherence proof failed.** A user's wrapper that is generic over the number type did not
   compile beside the blanket implementation. The number type is now part of the problem, taken from
   its matrix, not a parameter of every trait (§3.1).
3. **`problem.validate()` did not compile** on a quadratic: two traits had the method. There is one
   hook (§3.1).
4. **A box problem could not ask for a safe step**: the helper needed inequalities (§3.1).
5. **One tolerance set two quantities in different units** in the constrained config (§3.3).
6. **Workspaces could no longer be built in static memory**, which today's constructors allow
   (§3.7).
7. **Removing `WorkspaceFor` left the box workspace with no size report**, which RFC 005 requires
   (§3.7).
8. **The error did not fit its own size limit**, and the fault list missed four cases (§3.5).
9. **`Display` in `loeres` reverses a recorded decision**, without saying so. It now says so, with the
   reason and a measured condition (§3.5).

## 0.2 Amendment 2 — the error names, against every site that raises one (2026-12-26)

1. **The fault list could not say two things the code refuses**: a matrix that is not square, and a
   size too large to hold. Both are added. A size of zero is *not positive*.
2. **Two faults had nothing behind them.** *Not symmetric* and *not semidefinite* go: those refusals
   are `UnsupportedProblemStructure` (RFC 058), which carries no detail and stays as it is, with the
   tool's messages.
3. **A size mismatch could not say which size.** `DimensionMismatch` gains `extent`: length, row
   count, column count, variable count or constraint count.
4. **`Input` also names `Point`**, the point a caller hands to a gradient directly. `Start` is the
   start of a solve.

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
pub type ScalarOf<M> = <M as MatrixAccess>::Scalar;

pub trait Objective {
    type Scalar: BaseScalar;
    fn variables(&self) -> usize;
    fn gradient_into(&self, x: &[Self::Scalar], gradient: &mut [Self::Scalar])
        -> Result<(), SolverError>;
}

pub trait QuadraticObjective {
    type Hessian: MatrixAccess;
    fn hessian(&self) -> &Self::Hessian;
    fn linear_term(&self) -> &[ScalarOf<Self::Hessian>];
    // Defaulted: quadratic_gradient_into (Qx + c, accumulated as today; override it to use
    // structure), curvature_bounds and suggested_step_scale.
}

pub trait BoxBounds: Objective {
    type Inequalities: InequalityKind; // NoInequalities or HasInequalities; sealed
    fn lower_bounds(&self) -> &[Self::Scalar];
    fn upper_bounds(&self) -> &[Self::Scalar];
    /// What else the problem must check; called once before every solve.
    fn validate(&self) -> Result<(), SolverError> { Ok(()) }
}

pub trait LinearInequalities: BoxBounds<Inequalities = HasInequalities> {
    type Constraints: MatrixAccess<Scalar = Self::Scalar>;
    fn constraint_matrix(&self) -> &Self::Constraints;
    fn constraint_rhs(&self) -> &[Self::Scalar];
}
```

Every `QuadraticObjective` is an `Objective` by a blanket implementation, with its matrix's number
type; other objectives implement `Objective` themselves. A user never names the number type for a
quadratic. `QuadraticProgram` stays the name for `QuadraticObjective + LinearInequalities`, with
`shape`.

| solve | needs |
|---|---|
| `solve_box` | `BoxBounds`, with `Inequalities = NoInequalities` |
| `solve_constrained` | `QuadraticProgram` |

So a quadratic is written once. Adding inequalities is one more `impl` and one changed line:

```rust
impl BoxBounds for Portfolio {
    type Inequalities = NoInequalities; // HasInequalities, once LinearInequalities is implemented
    // lower_bounds, upper_bounds
}
```

The compiler holds both halves: rows cannot be added without changing the line, and once it is
changed `solve_box` no longer accepts the problem. The refusal says so in words, not as a type
mismatch: `solve_box` asks for a sealed marker that carries the message *this problem has inequality
constraints, which `solve_box` would ignore: call `solve_constrained`*. The constrained solve stays
quadratic-only, as now; a custom objective cannot take inequalities, as now.

One limit. A generic wrapper of a *quadratic* must write the bound
`BoxBounds<Scalar = ScalarOf<P::Hessian>>` where it forwards the bounds, or the compiler reports two
number types that do not match. The rustdoc of `QuadraticObjective` shows the wrapper, and a test
compiles it.

### 3.2 One name for each solve

| today | `loeres_device` | `loeres_cluster` |
|---|---|---|
| `solve_projected_first_order[_dyn]` | `solve_box` | `solve_box`, `solve_box_cached` |
| `solve_constrained_projected_first_order[_dyn]` | `solve_constrained` | `solve_constrained` |

The types are named the same way: `BoxWorkspace` and `ConstrainedWorkspace` in each crate, and
`BoxJob` and `ConstrainedJob` in the cluster.

Arguments are in one order on both: problem, `x`, workspace, config, then what only that side has
(`TimingMode` on the device, the execution context in the cluster). Each crate re-exports the
`loeres` types its signatures name, and `loeres-device` also `FixedVector`, `FixedMatrix` and
`WorkspaceFootprint`.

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

- `BoxConfig::new(step, tolerance)` and
  `ConstrainedConfig::new(step, tolerance, projection_tolerance)` fill the rest with the tool's
  defaults, `max_iterations = 5_000` and `projection_max_sweeps = 100_000`. A tolerance has no
  default, because what is reachable depends on the number type and the units; the two differ,
  because one is how far a variable moves and the other how far a constraint is broken. The fields
  are public and are changed after construction.
- **One rule for every tolerance: finite and not negative**, everywhere (P6). The tool still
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

RFC 003 §3.5 forbade this in `loeres`, for device binary size and to keep strings out of device
code. The price was paid by every user, who could not use `?` or print an error. The size cost is
paid only by a program that formats one. Measured on `thumbv7em-none-eabihf` with a constrained
solve: 7,669 bytes of code and constants as released, 7,669 with `Display` and `Error` implemented
and unused, 9,672 when the firmware formats an error once. The
implementation is not accepted unless a firmware image that formats no error is unchanged.
`Display` stays something a caller may use and never must (CORE-010).

The variants that reject input say which input, and what rule it broke:

```rust
SolverError::InvalidInput(InputFault)
SolverError::NonFiniteInput(InputFault)
SolverError::InvalidDimension(InputFault)
SolverError::DimensionMismatch { input: Input, extent: Extent, expected: u32, actual: u32 }
```

- `Input` names what the caller supplied: each problem part, the start, a point, each config field,
  the workspace, an oracle's output, validation evidence, and `matrix`, `vector` or `unspecified`
  for a backend that cannot know the role.
- `InputFault` has `input()`, `fault()` (not finite, lower above upper, not positive, negative, zero
  row, step at or above `2/L`, not square, too large, over an element limit, duplicate entry, index
  out of range, evidence does not match, rejected without detail) and `position()`, an element, a
  row, or a row and column, where there is one. Its fields are private, and it has a public
  constructor, for backends and for a problem's `validate`.
- Both enums are `#[non_exhaustive]`. `size_of::<SolverError>() <= 16` stays asserted. The position
  is stored as a row, a column and a tag; nested `Option`s would make the error 20 bytes.
- The other variants are unchanged, so an oracle still returns `SolverError::Overflow`.
- The names from `error_code_to_str`, and `refusal_class`, are unchanged.

**Three rules.** `expected` is what the program's size requires and `actual` what was given (P4). A
value found non-finite **during** the loop is `NumericalDomain` on both sides (P5); one found before
it is `NonFiniteInput`. An index out of range is `InvalidInput`, not `DimensionMismatch`: it is not
a size that disagrees.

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

- Workspaces are built by `filled(value)` on the device, a `const fn`, so one can live in static
  memory; contents are overwritten before use, so any value does. In the cluster they are built by
  `new(variables[, constraints])`. The buffer-by-buffer constructors go, so a later release can add
  a buffer without breaking a caller.
- Both device workspaces implement `WorkspaceFootprint`, which takes over RFC 005's size report from
  `WorkspaceFor`.
- Jobs, the validation cache and the CLI are renamed to match.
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
- **Refusing inequalities inside `solve_box` when it runs.** A mistake the compiler can refuse should
  not wait for the program to run.
- **Two unrelated traits for the two kinds of bounds.** A type could implement both, and the old
  implementation would be left behind when rows are added.
- **The number type as a parameter of each trait.** It blocks generic wrappers (Amendment 1).
- **Deprecated aliases for the old names.** Two ways to do each thing, in the release meant to end
  that.

## 5. Implementation order

1. **S2, errors.** §3.5 and its three rules, on today's traits.
2. **S3a.** The traits, configs, reports, names and workspaces (§3.1 to §3.4, and the workspaces of
   §3.7).
3. **S3b.** Batches and the rest (§3.6, §3.7).

## 6. Acceptance

- The differential, conformance and exact-rational suites pass with **no expected number changed**.
  An expected error changes only where one of §3.5's three rules requires it.
- Before S3a, a test records iterates, iteration counts, statuses and violations over the corpus on
  both sides; after, they are equal bit for bit.
- A box problem is solved by `solve_box` on both sides, and a constrained one by `solve_constrained`
  on both.
- Tests that do not compile, each for its stated reason: a problem with inequalities passed to
  `solve_box`; inequalities implemented on a problem that declares none.
- Tests outside the crates that compile: a custom `Objective`; wrappers generic over the inner
  problem, of a quadratic and of a custom objective; `validate` called on a quadratic; a device
  workspace in a `static`; a `ClusterJob` returning `Finished`.
- For each input and fault that a caller can produce, a test names both, on device and cluster
  alike. `size_of::<SolverError>() <= 16`.
- A firmware image that formats no error is no larger for `Display` and `Error`.
- Every example and user-guide snippet compiles against the new names, and `0.34.0`'s changelog has
  an old-to-new table.
- `no-std`, `public-api`, `panic-audit` and the workspace-footprint benchmarks pass.
