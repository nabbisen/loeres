//! What [`Objective::check_convexity`](super::Objective::check_convexity) does
//! for a quadratic (RFC 081 §7).

use super::{QuadraticObjective, ScalarOf, require_len};
use crate::access::{MatrixAccess, first_asymmetry};
use crate::error::{Extent, Fault, Input, InputFault, SolverError};
use crate::scalar::{BaseScalar, FiniteScalar, MetricScalar};
use crate::validation::ValidationScope;

pub(super) fn check<P>(
    problem: &P,
    trusted: ValidationScope,
    scratch: &mut [ScalarOf<P::Hessian>],
    go_on: &mut dyn FnMut() -> bool,
) -> Result<ValidationScope, SolverError>
where
    P: QuadraticObjective + ?Sized,
    ScalarOf<P::Hessian>: FiniteScalar + MetricScalar,
{
    let linear = problem.linear_term();
    let hessian = problem.hessian();
    let n = linear.len();
    let dims = hessian.dims();
    require_len(Input::Hessian, Extent::Rows, n, dims.rows)?;
    require_len(Input::Hessian, Extent::Columns, n, dims.cols)?;

    let mut checked = ValidationScope::EMPTY;
    if !trusted.contains(ValidationScope::FINITE) {
        for (i, c) in linear.iter().enumerate() {
            if !c.is_finite() {
                let fault = InputFault::new(Input::LinearTerm, Fault::NotFinite);
                return Err(SolverError::NonFiniteInput(fault.at_element(i)));
            }
        }
        for i in 0..n {
            for j in 0..n {
                if !hessian.get(i, j)?.is_finite() {
                    let fault = InputFault::new(Input::Hessian, Fault::NotFinite);
                    return Err(SolverError::NonFiniteInput(fault.at_entry(i, j)));
                }
            }
        }
        checked = checked.union(ValidationScope::FINITE);
    }

    let zero = ScalarOf::<P::Hessian>::zero();
    for j in 0..n {
        let entry = hessian.get(j, j)?;
        // A trusted value that is not finite is not judged.
        if entry.is_finite() && entry < zero {
            let fault = InputFault::new(Input::Hessian, Fault::Negative);
            return Err(SolverError::InvalidInput(fault.at_entry(j, j)));
        }
    }

    // Before anything that needs `scratch`, so that a solve which passes none
    // carries none of it.
    if scratch.is_empty() {
        return Ok(checked);
    }
    let symmetry = !trusted.contains(ValidationScope::SYMMETRY);
    let semidefinite = if trusted.contains(ValidationScope::POSITIVE_SEMIDEFINITE) {
        None
    } else {
        ScalarOf::<P::Hessian>::semidefinite_check::<P::Hessian>()
    };
    if !symmetry && semidefinite.is_none() {
        return Ok(checked);
    }
    let square = n.checked_mul(n).and_then(|len| scratch.get_mut(..len));
    let Some(square) = square else {
        return Err(SolverError::WorkspaceTooSmall);
    };

    if symmetry {
        if let Some((i, j)) = first_asymmetry(hessian)? {
            // A pair with a value that is not finite is not an asymmetry.
            if !(hessian.get(i, j)?.is_finite() && hessian.get(j, i)?.is_finite()) {
                return Ok(checked.intersect(ValidationScope::FINITE));
            }
            let fault = InputFault::new(Input::Hessian, Fault::NotSymmetric);
            return Err(SolverError::InvalidInput(fault.at_entry(i, j)));
        }
        checked = checked.union(ValidationScope::SYMMETRY);
    }

    if let Some(check) = semidefinite {
        match check(hessian, square, go_on) {
            Ok(()) => checked = checked.union(ValidationScope::POSITIVE_SEMIDEFINITE),
            // Only under trust: the finite values were not scanned here.
            Err(SolverError::NonFiniteInput(_)) => {
                return Ok(checked.intersect(ValidationScope::FINITE));
            }
            Err(SolverError::InvalidInput(fault)) => {
                return Err(SolverError::InvalidInput(fault.with_input(Input::Hessian)));
            }
            Err(error) => return Err(error),
        }
    }
    Ok(checked)
}
