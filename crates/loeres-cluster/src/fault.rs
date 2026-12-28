//! How this crate's refusals are made (RFC 082 §3.5).

use loeres::{Extent, Fault, FiniteScalar, Input, InputFault, SolverError};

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

/// Every element of `values` is finite, or this names the first that is not.
pub(crate) fn scan_slice<S: FiniteScalar>(values: &[S], input: Input) -> Result<(), SolverError> {
    match values.iter().position(|value| !value.is_finite()) {
        Some(index) => Err(SolverError::NonFiniteInput(
            non_finite(input).at_element(index),
        )),
        None => Ok(()),
    }
}
