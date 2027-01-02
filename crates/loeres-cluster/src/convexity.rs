//! Where the cluster solves run the checks of
//! [`check_convexity`](loeres::Objective::check_convexity) that need scratch
//! (RFC 081 §7, Amendment 2).

use loeres::validation::ValidationScope;
use loeres::{BaseScalar, Fault, FiniteScalar, Input, MetricScalar, Objective, SolverError};

use crate::fault::bad_size;
use crate::model::try_zeros;

/// The most variables a solve checks `Q` for symmetry and semidefiniteness at.
/// The check takes `n²` values and `O(n³)` operations.
pub(crate) const MAX_CHECKED_VARIABLES: usize = 4096;

/// The two checks that need scratch, and that a caller can vouch for.
pub(crate) const NEEDS_SCRATCH: ValidationScope =
    ValidationScope::SYMMETRY.union(ValidationScope::POSITIVE_SEMIDEFINITE);

/// Run the checks that need scratch and that `vouched` does not cover, for a
/// problem of `n` variables whose finite values are scanned or trusted.
/// Returns what was checked.
///
/// `scratch` is the workspace's: it is allocated at the first solve that needs
/// it and kept.
pub(crate) fn check_in_full<P>(
    problem: &P,
    n: usize,
    vouched: ValidationScope,
    scratch: &mut Vec<P::Scalar>,
    go_on: &mut dyn FnMut() -> bool,
) -> Result<ValidationScope, SolverError>
where
    P: Objective,
    P::Scalar: FiniteScalar + MetricScalar,
{
    if vouched.contains(NEEDS_SCRATCH) {
        return Ok(ValidationScope::EMPTY);
    }
    let trusted = ValidationScope::FINITE.union(vouched);
    // One value first: an objective with nothing left to check, a custom one
    // among them, says so, and nothing is allocated or refused for its size.
    let mut one = [P::Scalar::zero()];
    match problem.check_convexity(trusted, &mut one, go_on) {
        Err(SolverError::WorkspaceTooSmall) => {}
        answer => return answer,
    }
    if n > MAX_CHECKED_VARIABLES {
        return Err(bad_size(Input::Variables, Fault::TooLargeToCheck));
    }
    let len = n * n;
    if scratch.len() < len {
        *scratch = try_zeros(len)?;
    }
    let square = scratch
        .get_mut(..len)
        .ok_or(SolverError::InternalInvariantViolation)?;
    problem.check_convexity(trusted, square, go_on)
}
