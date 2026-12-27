//! How this crate's refusals are made (RFC 082 §3.5).

use loeres::{Extent, Fault, Input, InputFault, SolverError};

/// A rule `input` broke.
#[inline]
pub(crate) const fn invalid(input: Input, fault: Fault) -> SolverError {
    SolverError::InvalidInput(InputFault::new(input, fault))
}

/// A size of `input` that is itself invalid.
#[inline]
pub(crate) const fn bad_size(input: Input, fault: Fault) -> SolverError {
    SolverError::InvalidDimension(InputFault::new(input, fault))
}

/// A value of `input` that is not finite, before the solve.
#[inline]
pub(crate) const fn non_finite(input: Input) -> InputFault {
    InputFault::new(input, Fault::NotFinite)
}

/// `actual == expected`, or a [`SolverError::DimensionMismatch`] that names the
/// input. Never truncated: where either number does not fit the payload's `u32`,
/// the size is too large.
pub(crate) fn require_size(
    input: Input,
    extent: Extent,
    expected: usize,
    actual: usize,
) -> Result<(), SolverError> {
    if actual == expected {
        return Ok(());
    }
    match (u32::try_from(expected), u32::try_from(actual)) {
        (Ok(expected), Ok(actual)) => Err(SolverError::DimensionMismatch {
            input,
            extent,
            expected,
            actual,
        }),
        _ => Err(bad_size(input, Fault::TooLarge)),
    }
}

/// A backend's scan knows that it holds a vector, not what the vector is for.
/// The same refusal, on `input`, at the same place.
pub(crate) fn named(error: SolverError, input: Input) -> SolverError {
    let SolverError::NonFiniteInput(found) = error else {
        return error;
    };
    SolverError::NonFiniteInput(found.with_input(input))
}
