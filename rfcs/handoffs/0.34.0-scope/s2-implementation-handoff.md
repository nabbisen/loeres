# Implementation handoff — `0.34.0` slice S2: errors that name the input

**Architect, 2026-12-26.** RFC 082 §3.5, its three rules, and Amendment 2.

**In force: S1 passed review on 2026-12-27.** The owner approved Amendment 2 on 2026-12-26.
**Passed review 2026-12-27, after the second round at the end.**
Line numbers are not given, because S1 moves them.

**No iterate, iteration count, status or violation changes, and no exit status or message of the
tool changes.** This slice is on today's traits and names; S3 renames them.

The test for every choice not made here: someone who has only the printed error must know what to
fix.

## 1. The types (`loeres`)

All new enums and `InputFault` are `#[non_exhaustive]`, `Copy`, `Debug`, `Eq`, and exported at the
crate root.

```rust
pub enum SolverError {
    DimensionMismatch { input: Input, extent: Extent, expected: u32, actual: u32 },
    InvalidDimension(InputFault),
    InvalidInput(InputFault),
    NonFiniteInput(InputFault),
    // the rest unchanged
}
```

| `Input` | printed as |
|---|---|
| `Variables` | number of variables |
| `Hessian` | quadratic matrix |
| `LinearTerm` | linear term |
| `LowerBound` / `UpperBound` | lower bound / upper bound |
| `ConstraintMatrix` | constraint matrix |
| `ConstraintRhs` | constraint right-hand side |
| `Start` / `Point` / `Gradient` | starting point / point / gradient |
| `Step` | step |
| `MaxIterations`, `Tolerance`, `ProjectionMaxSweeps`, `ProjectionTolerance` | the field's name, as `max_iterations` |
| `Workspace` | workspace |
| `ValidationEvidence` | validation evidence |
| `Matrix` / `Vector` / `Unspecified` | matrix / vector / input |

The names are those S3 gives the fields: `Step` covers today's `step_scale`.

| `Fault` | printed as |
|---|---|
| `NotFinite` | not a finite number |
| `NotPositive` | must be greater than zero |
| `Negative` | must not be negative |
| `LowerAboveUpper` | above the upper bound |
| `ZeroRow` | every entry of the row is zero |
| `StepTooLarge` | too large, the solve can diverge (at or above 2 divided by the largest diagonal entry) |
| `NotSquare` | not a square matrix |
| `TooLarge` | too large to hold |
| `OverElementLimit` | over the element limit |
| `DuplicateEntry` | the same entry is given twice |
| `IndexOutOfRange` | index out of range |
| `EvidenceMismatch` | does not match this solve |
| `Rejected` | rejected, with no further detail |

`Position` is `Element(u32)`, `Row(u32)` or `Entry { row: u32, column: u32 }`, counted from zero and
documented so. `Extent` is `Length`, `Rows`, `Columns`, `Variables` or `Constraints`.

`InputFault::new(input, fault)` is `const`, with `const` builders `at_element`, `at_row` and
`at_entry` that take `usize`. An index that does not fit `u32` leaves the position out; nothing is
truncated. Fields are private; `input()`, `fault()` and `position()` read them. Store the position as
two `u32` and a tag. The assertion `size_of::<SolverError>() <= 16` stays.

## 2. Printing

`SolverError`, `InputFault`, `ClusterError` and `MissingCoverage` implement `Display`; the three
errors implement `core::error::Error`. One line, lower case, no final full stop, no allocation, no
panic.

- An input fault: `<input>: <fault>`, or `<input>, element 3: …`, `<input>, row 1: …`,
  `<input>, row 1, column 2: …`. So: `upper bound, element 3: not a finite number`.
- A mismatch: `<input>: <extent> is 2, where 3 is required`, with the extent printed as `length`,
  `row count`, `column count`, `variable count` or `constraint count`.
- The others:

| error | printed as |
|---|---|
| `UnsupportedProblemStructure` | this problem's structure is not supported (for example, an asymmetric or indefinite quadratic matrix) |
| `SingularMatrix` | the matrix is singular |
| `IllConditioned` | the problem is too badly conditioned for this solver |
| `NumericalDomain` | the computation produced a value the solver cannot use |
| `Overflow` | a value does not fit the number type |
| `WorkspaceTooSmall` | the workspace is too small |
| `Cancelled` | the solve was cancelled |
| `BackendUnavailable` | a required backend is not available |
| `InternalInvariantViolation` | internal error in the library; please report it |
| `ClusterError::InvalidConfig` | the cluster configuration is invalid |
| `ClusterError::ExecutorInit` | the executor could not be started: no thread pool, or no Tokio runtime |
| `ClusterError::Shutdown` | the runtime shut down before the batch finished |
| `MissingCoverage` | the validation done does not cover what dispatch requires |

`error_code_to_str`, `refusal_class` and `refusal_vocabulary_case` return what they return now.

Rewrite the module doc of `error.rs`, which says these traits are deliberately absent.

## 3. Which value each site raises

- **A kernel names the problem part, never `Matrix` or `Vector`.** Where it calls a backend's scan
  (`lo.validate_finite()?`), it maps the result to the part, keeping the position.
- **A backend or view, which cannot know the role,** says `Matrix` or `Vector`, with the position.
- **A scan reports the first offending position** in its existing order.
- A size of zero is `InvalidDimension`, `NotPositive`, on `Variables` (also for a workspace built
  with zero variables). A size that does not fit, or a failed reservation, is `TooLarge`. In the
  cluster workspaces' constructors, which S1 made fallible, it is on `Workspace` for either size.
- A matrix that is not square, where `InvalidDimension` is raised today, is `NotSquare`.
- Cached evidence that is stale, wrong, for a problem that cannot be cached, or of a kind that
  cannot be cached is `ValidationEvidence`, `EvidenceMismatch`.
- A gateway's `InvalidModel` is `Unspecified`, `Rejected`. So is a refusal of the tool's own file
  reader in `ReadError::as_solver_error`, except its dimension case.

## 4. The three rules — each its own commit, each test seen failing first

1. **`expected` is what the program's size requires, `actual` what was given.** Today the two kernel
   families fill the payloads in opposite orders. One test for each mismatch a caller can produce,
   asserting both numbers and the extent, on device and cluster.
2. **Non-finite found during the loop is `NumericalDomain`**, on both sides; before the loop it is
   `NonFiniteInput`. The device kernels change: look in the box step and in the constrained
   candidate and projection.
3. **An index out of range is `InvalidInput`, `IndexOutOfRange`,** not `DimensionMismatch`: `get`,
   `set`, triplet ingest and `try_get_stored`.

Zero tolerance is not this slice (S3).

## 5. The tool

Where the error now says what `diagnose_invalid_input` and `diagnose_invalid_dimension` work out
from the problem a second time, take it from the error. Every line the tool prints is byte for byte
what it is now; the values quoted in second clauses are still read from the problem, at the position
the error gives.

## 6. Order and evidence

One commit each, trunk green: the payloads at every site; rule 2; rule 3; `Display` and `Error`; the
tool. Rule 1 goes with the payloads.

- For each `(Input, Fault)` a caller can produce, a test names both, and a test pins the printed
  line. List in the review request any pair of §1 that no code can raise.
- An expected value in an existing test changes only for the payload's new shape or for one of the
  three rules. Say which, per file.
- **Size.** Run `cargo xtask size-budget` before the slice, after the payloads, and after `Display`,
  and report the three figures. `Display` and `Error` must add nothing to it. If the payloads move it
  past the gate, re-pin in that commit and say why, as the gate requires.
- `public-api`, `panic-audit`, `no-std`, `refusal-vocabulary` and the MSRV build pass.
- Changelog under `0.34.0`: an old-to-new table for the variants, and the two behaviour changes of
  rules 2 and 3. Update documents that show the old variants in the present tense.

## Carried from S1's review

Each its own commit.

- The rustdoc of `loeres_cli::run`, which is public, still says *"(0.29.0 item A)"*. Say what it does.
- `cargo clippy -p loeres-cluster --all-targets` without features fails on an unused import in
  `solve/tests.rs`.

## Running it

The local rule holds, and was not followed in S1: before pushing, run `cargo fmt --all --check`, then
`cargo clippy` and `cargo test` **of the changed crates only**; CI runs the matrix. Limit both build
jobs and test threads to half the cores or fewer (`CARGO_BUILD_JOBS`, `RUST_TEST_THREADS`), at the
lowest priority, under the heat guard. §6's size figures are a local run; its other gates may be left
to CI.

## Not in this slice

Trait, config, report or workspace changes (S3); any new error variant beyond §1.

## Review request

`.git-exclude/review-requests/0.34.0-S2/REVIEW_REQUEST.md`.

## Second round

From the review of `9fd3773..60521b5`, 2026-12-27; the reasons are there. Each item its own commit.

1. **A non-finite `c`, `Q` or `b` on a device.** The constrained kernel checks all three before its
   loop and raises `NonFiniteInput` with the input and position, `c` and `Q` before the step-size
   test. The checks inside the loop stay `NumericalDomain`. A test for each of the three inputs, seen
   failing first; `a_value_the_loop_finds_not_finite_is_numerical_domain` uses values the computation
   produces instead. Update the comments on the step-size test and the boundary check, the solve's
   `# Errors`, and the changelog's sentence on rule 2. **Re-pin the size budget in this commit**, with
   the note the review gives.
2. **A zero size** prints `matrix: a size must be greater than zero` and
   `vector: a size must be greater than zero`, from `InputFault`'s `Display`. Document what
   `NotPositive` means on those two.
3. **False statements:** the rustdoc of `VectorAccess::get` (no length in the payload); the rustdoc of
   `CROSSED_BOUNDS_DETAIL`, and the line numbers of `matrix.rs` cited in `loeres-cli/src/solve.rs`;
   ADR-020 in the requirements document.
4. **`InputFault::with_input(self, input)`**, `const`, keeping fault and position. The cluster's
   `named` uses it.

"Running it" holds. The review request keeps its path, with a section for this round.
