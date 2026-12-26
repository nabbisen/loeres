//! Internal helpers shared by the dynamic storage adapters.

use loeres::{Extent, Fault, Input, InputFault, SolverError};

/// The error for two sizes that disagree, applying the checked `u32`
/// payload-fallback rule (RFC 007 §3.2, Correction 2): where either number does
/// not fit `u32`, the size is too large (`InvalidDimension`). Never truncates.
pub(crate) fn mismatch(
    input: Input,
    extent: Extent,
    expected: usize,
    actual: usize,
) -> SolverError {
    match (u32::try_from(expected), u32::try_from(actual)) {
        (Ok(expected), Ok(actual)) => SolverError::DimensionMismatch {
            input,
            extent,
            expected,
            actual,
        },
        _ => too_large(input),
    }
}

/// A size of zero.
pub(crate) const fn empty(input: Input) -> SolverError {
    SolverError::InvalidDimension(InputFault::new(input, Fault::NotPositive))
}

/// A size that does not fit, or cannot be reserved.
pub(crate) const fn too_large(input: Input) -> SolverError {
    SolverError::InvalidDimension(InputFault::new(input, Fault::TooLarge))
}

/// More elements than the caller allows.
pub(crate) const fn over_limit(input: Input) -> SolverError {
    SolverError::InvalidInput(InputFault::new(input, Fault::OverElementLimit))
}

/// An index the vector does not have.
pub(crate) const fn no_element(index: usize) -> SolverError {
    let fault = InputFault::new(Input::Vector, Fault::IndexOutOfRange);
    SolverError::InvalidInput(fault.at_element(index))
}

/// An entry the matrix does not have, with the coordinates asked for.
pub(crate) const fn no_entry(row: usize, column: usize) -> SolverError {
    let fault = InputFault::new(Input::Matrix, Fault::IndexOutOfRange);
    SolverError::InvalidInput(fault.at_entry(row, column))
}
