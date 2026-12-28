//! Pins every printed line (RFC 082 §3.5). Someone who has only the line must
//! know what to fix.

use crate::error::{Extent, Fault, Input, InputFault, SolverError};

const fn fault(input: Input, broke: Fault) -> InputFault {
    InputFault::new(input, broke)
}
const fn invalid(found: InputFault) -> SolverError {
    SolverError::InvalidInput(found)
}
const fn size(input: Input, broke: Fault) -> SolverError {
    SolverError::InvalidDimension(fault(input, broke))
}
const fn non_finite(input: Input) -> InputFault {
    fault(input, Fault::NotFinite)
}
const fn mismatch(input: Input, extent: Extent, expected: u32, actual: u32) -> SolverError {
    SolverError::DimensionMismatch {
        input,
        extent,
        expected,
        actual,
    }
}

/// One line for each `(Input, Fault)` a caller can produce, and, at the end,
/// three no code of this workspace raises.
fn faults() -> [(SolverError, &'static str); 45] {
    use Fault as F;
    use Input as I;
    let nf = |found| SolverError::NonFiniteInput(found);
    [
        (
            size(I::Variables, F::NotPositive),
            "number of variables: must be greater than zero",
        ),
        (
            nf(non_finite(I::Hessian).at_entry(0, 1)),
            "quadratic matrix, row 0, column 1: not a finite number",
        ),
        (
            nf(non_finite(I::LinearTerm).at_element(0)),
            "linear term, element 0: not a finite number",
        ),
        (
            nf(non_finite(I::LowerBound).at_element(1)),
            "lower bound, element 1: not a finite number",
        ),
        (
            invalid(fault(I::LowerBound, F::LowerAboveUpper).at_element(0)),
            "lower bound, element 0: above the upper bound",
        ),
        (
            nf(non_finite(I::UpperBound).at_element(3)),
            "upper bound, element 3: not a finite number",
        ),
        (
            nf(non_finite(I::ConstraintMatrix).at_entry(1, 2)),
            "constraint matrix, row 1, column 2: not a finite number",
        ),
        (
            invalid(fault(I::Hessian, F::NotSymmetric).at_entry(0, 1)),
            "quadratic matrix, row 0, column 1: not symmetric",
        ),
        (
            invalid(fault(I::Hessian, F::NotPositiveSemidefinite)),
            "quadratic matrix: not positive semidefinite",
        ),
        (
            invalid(fault(I::Matrix, F::NotSymmetric).at_entry(0, 1)),
            "matrix, row 0, column 1: not symmetric",
        ),
        (
            invalid(fault(I::Matrix, F::NotPositiveSemidefinite)),
            "matrix: not positive semidefinite",
        ),
        (
            size(I::Variables, F::TooLargeToCheck),
            "number of variables: too large for the convexity check",
        ),
        (
            invalid(fault(I::ConstraintMatrix, F::ZeroRow).at_row(1)),
            "constraint matrix, row 1: every entry of the row is zero",
        ),
        (
            nf(non_finite(I::ConstraintRhs).at_element(0)),
            "constraint right-hand side, element 0: not a finite number",
        ),
        (
            nf(non_finite(I::Start).at_element(2)),
            "starting point, element 2: not a finite number",
        ),
        (nf(non_finite(I::Step)), "step: not a finite number"),
        (
            invalid(fault(I::Step, F::NotPositive)),
            "step: must be greater than zero",
        ),
        (
            invalid(fault(I::Step, F::StepTooLarge)),
            "step: too large, the solve can diverge (at or above 2 divided by the largest \
             diagonal entry)",
        ),
        (
            invalid(fault(I::MaxIterations, F::NotPositive)),
            "max_iterations: must be greater than zero",
        ),
        (
            nf(non_finite(I::Tolerance)),
            "tolerance: not a finite number",
        ),
        (
            invalid(fault(I::Tolerance, F::Negative)),
            "tolerance: must not be negative",
        ),
        (
            invalid(fault(I::Tolerance, F::NotPositive)),
            "tolerance: must be greater than zero",
        ),
        (
            invalid(fault(I::ProjectionMaxSweeps, F::NotPositive)),
            "projection_max_sweeps: must be greater than zero",
        ),
        (
            nf(non_finite(I::ProjectionTolerance)),
            "projection_tolerance: not a finite number",
        ),
        (
            invalid(fault(I::ProjectionTolerance, F::Negative)),
            "projection_tolerance: must not be negative",
        ),
        (
            invalid(fault(I::ProjectionTolerance, F::NotPositive)),
            "projection_tolerance: must be greater than zero",
        ),
        (
            size(I::Workspace, F::TooLarge),
            "workspace: too large to hold",
        ),
        (
            invalid(fault(I::ValidationEvidence, F::EvidenceMismatch)),
            "validation evidence: does not match this solve",
        ),
        (size(I::Matrix, F::NotSquare), "matrix: not a square matrix"),
        (size(I::Matrix, F::TooLarge), "matrix: too large to hold"),
        (
            nf(non_finite(I::Matrix).at_entry(1, 1)),
            "matrix, row 1, column 1: not a finite number",
        ),
        (
            size(I::Matrix, F::NotPositive),
            "matrix: a size must be greater than zero",
        ),
        (
            invalid(fault(I::Matrix, F::OverElementLimit)),
            "matrix: over the element limit",
        ),
        (
            invalid(fault(I::Matrix, F::DuplicateEntry).at_entry(0, 0)),
            "matrix, row 0, column 0: the same entry is given twice",
        ),
        (
            invalid(fault(I::Matrix, F::IndexOutOfRange).at_entry(5, 9)),
            "matrix, row 5, column 9: index out of range",
        ),
        (
            size(I::Vector, F::NotPositive),
            "vector: a size must be greater than zero",
        ),
        (
            invalid(fault(I::Vector, F::OverElementLimit)),
            "vector: over the element limit",
        ),
        (
            nf(non_finite(I::Vector).at_element(1)),
            "vector, element 1: not a finite number",
        ),
        (
            invalid(fault(I::Vector, F::IndexOutOfRange).at_element(10)),
            "vector, element 10: index out of range",
        ),
        (
            invalid(fault(I::Vector, F::IndexOutOfRange)),
            "vector: index out of range",
        ),
        (
            invalid(fault(I::Unspecified, F::Rejected)),
            "input: rejected, with no further detail",
        ),
        (nf(non_finite(I::Unspecified)), "input: not a finite number"),
        // Not raised here: `Point` and `Gradient` appear only in a mismatch,
        // and no vector is refused as too large. A caller's own code prints
        // them the same way.
        (size(I::Vector, F::TooLarge), "vector: too large to hold"),
        (
            invalid(fault(I::Point, F::Rejected)),
            "point: rejected, with no further detail",
        ),
        (
            invalid(fault(I::Gradient, F::Rejected)),
            "gradient: rejected, with no further detail",
        ),
    ]
}

/// One line for each mismatch a caller can produce.
fn mismatches() -> [(SolverError, &'static str); 17] {
    use Extent as E;
    use Input as I;
    [
        (
            mismatch(I::Hessian, E::Rows, 2, 3),
            "quadratic matrix: row count is 3, where 2 is required",
        ),
        (
            mismatch(I::Hessian, E::Columns, 2, 3),
            "quadratic matrix: column count is 3, where 2 is required",
        ),
        (
            mismatch(I::Hessian, E::Length, 4, 3),
            "quadratic matrix: length is 3, where 4 is required",
        ),
        (
            mismatch(I::LinearTerm, E::Length, 2, 1),
            "linear term: length is 1, where 2 is required",
        ),
        (
            mismatch(I::LowerBound, E::Length, 2, 1),
            "lower bound: length is 1, where 2 is required",
        ),
        (
            mismatch(I::UpperBound, E::Length, 2, 3),
            "upper bound: length is 3, where 2 is required",
        ),
        (
            mismatch(I::ConstraintMatrix, E::Columns, 2, 3),
            "constraint matrix: column count is 3, where 2 is required",
        ),
        (
            mismatch(I::ConstraintMatrix, E::Length, 4, 3),
            "constraint matrix: length is 3, where 4 is required",
        ),
        (
            mismatch(I::ConstraintRhs, E::Length, 1, 3),
            "constraint right-hand side: length is 3, where 1 is required",
        ),
        (
            mismatch(I::Start, E::Length, 2, 3),
            "starting point: length is 3, where 2 is required",
        ),
        (
            mismatch(I::Point, E::Length, 2, 1),
            "point: length is 1, where 2 is required",
        ),
        (
            mismatch(I::Gradient, E::Length, 2, 3),
            "gradient: length is 3, where 2 is required",
        ),
        (
            mismatch(I::Workspace, E::Variables, 3, 2),
            "workspace: variable count is 2, where 3 is required",
        ),
        (
            mismatch(I::Workspace, E::Constraints, 2, 1),
            "workspace: constraint count is 1, where 2 is required",
        ),
        (
            mismatch(I::Matrix, E::Length, 6, 5),
            "matrix: length is 5, where 6 is required",
        ),
        (
            mismatch(I::Unspecified, E::Length, 2, 1),
            "input: length is 1, where 2 is required",
        ),
        (
            mismatch(I::Hessian, E::Rows, u32::MAX, 0),
            "quadratic matrix: row count is 0, where 4294967295 is required",
        ),
    ]
}

/// The variants that carry nothing.
fn others() -> [(SolverError, &'static str); 10] {
    use SolverError as S;
    [
        (
            S::UnsupportedProblemStructure,
            "this problem's structure is not supported",
        ),
        (S::SingularMatrix, "the matrix is singular"),
        (
            S::IllConditioned,
            "the problem is too badly conditioned for this solver",
        ),
        (
            S::NumericalDomain,
            "the computation produced a value the solver cannot use",
        ),
        (S::Overflow, "a value does not fit the number type"),
        (S::WorkspaceTooSmall, "the workspace is too small"),
        (S::Cancelled, "the solve was cancelled"),
        (S::BackendUnavailable, "a required backend is not available"),
        (
            S::InternalInvariantViolation,
            "internal error in the library; please report it",
        ),
        (
            invalid(fault(Input::Matrix, Fault::ZeroRow).at_row(0)),
            "matrix, row 0: every entry of the row is zero",
        ),
    ]
}

#[test]
fn every_error_prints_its_line() {
    let lines = faults().into_iter().chain(mismatches()).chain(others());
    for (error, line) in lines {
        assert_eq!(error.to_string(), line, "{error:?}");
        assert!(!line.ends_with('.'), "{line}");
        assert!(!line.contains('\n'), "{line}");
        assert_eq!(line, line.to_lowercase(), "{line}");
    }
}

#[test]
fn a_fault_prints_as_its_error_does() {
    let found = fault(Input::UpperBound, Fault::NotFinite).at_element(3);
    assert_eq!(
        found.to_string(),
        "upper bound, element 3: not a finite number"
    );
    assert_eq!(
        found.to_string(),
        SolverError::NonFiniteInput(found).to_string()
    );
}

/// Review 223: `matrix: must be greater than zero` reads as a rule about the
/// entries. On a matrix or a vector that is not named, the fault is about a size.
#[test]
fn a_zero_size_says_that_it_is_about_a_size() {
    for (input, line) in [
        (Input::Matrix, "matrix: a size must be greater than zero"),
        (Input::Vector, "vector: a size must be greater than zero"),
    ] {
        let found = fault(input, Fault::NotPositive);
        assert_eq!(found.to_string(), line);
        assert_eq!(SolverError::InvalidDimension(found).to_string(), line);
    }
}

#[test]
fn the_solver_error_is_a_standard_error() {
    fn standard<E: core::error::Error>() {}
    standard::<SolverError>();
}
