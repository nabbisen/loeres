//! The checks both kernels make before their loops (RFC 082 §3.1, §3.5).
//!
//! A kernel runs them in one order, the cluster's too: the configuration, the
//! sizes, the finite values, the step-size test, `lower <= upper`, the rows,
//! and last the problem's own
//! [`validate`](loeres::BoxBounds::validate).

use loeres::{Extent, Fault, FiniteScalar, Input, InputFault, OrderedScalar, SolverError, Step};

/// The one step a kernel takes, or `None` where each variable has its own. A
/// variant it does not know is refused, not guessed.
pub(crate) fn uniform_step<S: Copy>(step: Step<S>) -> Result<Option<S>, SolverError> {
    match step {
        Step::Uniform(value) => Ok(Some(value)),
        Step::PerVariable => Ok(None),
        _ => Err(SolverError::InternalInvariantViolation),
    }
}

/// `actual` is `required`, or this is a [`SolverError::DimensionMismatch`] on
/// `input`; where a size does not fit the payload's `u32`, it is too large.
/// Never truncated.
pub(crate) fn require_size(
    input: Input,
    extent: Extent,
    required: usize,
    actual: usize,
) -> Result<(), SolverError> {
    if actual == required {
        return Ok(());
    }
    match (u32::try_from(required), u32::try_from(actual)) {
        (Ok(expected), Ok(actual)) => Err(SolverError::DimensionMismatch {
            input,
            extent,
            expected,
            actual,
        }),
        _ => Err(SolverError::InvalidDimension(InputFault::new(
            input,
            Fault::TooLarge,
        ))),
    }
}

/// Every value of `values` is finite, or the first that is not is named.
pub(crate) fn scan_slice<S: FiniteScalar>(values: &[S], input: Input) -> Result<(), SolverError> {
    for (i, value) in values.iter().enumerate() {
        if !value.is_finite() {
            let fault = InputFault::new(input, Fault::NotFinite).at_element(i);
            return Err(SolverError::NonFiniteInput(fault));
        }
    }
    Ok(())
}

/// `lo <= hi` elementwise, for bounds already known finite (RFC 078 §3.2).
pub(crate) fn require_ordered<S: OrderedScalar>(lo: &[S], hi: &[S]) -> Result<(), SolverError> {
    for (i, (low, high)) in lo.iter().zip(hi).enumerate() {
        if low > high {
            let fault = InputFault::new(Input::LowerBound, Fault::LowerAboveUpper).at_element(i);
            return Err(SolverError::InvalidInput(fault));
        }
    }
    Ok(())
}
