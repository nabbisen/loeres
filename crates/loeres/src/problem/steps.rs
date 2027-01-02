//! A step for each variable of a quadratic (RFC 081 §6), as
//! [`Objective::per_variable_steps_into`](super::Objective::per_variable_steps_into)
//! writes it:
//!
//! ```text
//! dⱼ = 1 / (Qⱼⱼ · sⱼ),   sⱼ = 1 + Σ |Qⱼₖ| / √(Qⱼⱼ Qₖₖ)
//! ```
//!
//! over the other `k` with `Qⱼₖ ≠ 0` and `Qₖₖ > 0`. It needs no square root: a
//! ratio is found by Newton's iteration from one, which comes from above.

use super::{QuadraticObjective, ScalarOf, require_len};
use crate::access::MatrixAccess;
use crate::error::{Extent, Fault, Input, InputFault, SolverError};
use crate::scalar::{
    AccumulateScalar, BaseScalar, DivisibleScalar, FiniteScalar, MetricScalar, Narrowed,
};

/// The most iterations a ratio takes. It stops sooner, where an iterate no
/// longer falls.
const NEWTON_MOST: u32 = 64;

pub(super) fn quadratic<P>(
    problem: &P,
    steps: &mut [ScalarOf<P::Hessian>],
) -> Result<(), SolverError>
where
    P: QuadraticObjective + ?Sized,
    ScalarOf<P::Hessian>: FiniteScalar + MetricScalar + DivisibleScalar,
{
    let hessian = problem.hessian();
    let n = problem.linear_term().len();
    let dims = hessian.dims();
    require_len(Input::Hessian, Extent::Rows, n, dims.rows)?;
    require_len(Input::Hessian, Extent::Columns, n, dims.cols)?;
    require_len(Input::Step, Extent::Length, n, steps.len())?;

    let zero = ScalarOf::<P::Hessian>::zero();
    let one = ScalarOf::<P::Hessian>::one();
    for (j, step) in steps.iter_mut().enumerate() {
        let curvature = hessian.get(j, j)?;
        // Only a caller who vouched for a value that is not can bring one here.
        if !curvature.is_finite() {
            return Err(SolverError::NumericalDomain);
        }
        if curvature <= zero {
            *step = zero;
            continue;
        }
        let mut sum = one.widen();
        for k in 0..n {
            if k == j {
                continue;
            }
            let coupling = hessian.get(j, k)?;
            if coupling.is_zero() {
                continue;
            }
            let other = hessian.get(k, k)?;
            if other > zero {
                let r = ratio(coupling.abs(), curvature, other);
                sum = ScalarOf::<P::Hessian>::wide_add(sum, r);
            }
        }
        let refused = || {
            let fault = InputFault::new(Input::Step, Fault::NotRepresentable);
            SolverError::InvalidInput(fault.at_element(j))
        };
        let sum = fits(ScalarOf::<P::Hessian>::narrow_up(sum)).ok_or_else(refused)?;
        let found = one
            .checked_div(sum)
            .and_then(|inverse| inverse.checked_div(curvature))
            .map_err(|_| refused())?;
        if !(found > zero && found.is_finite()) {
            return Err(refused());
        }
        *step = found;
    }
    Ok(())
}

/// The value, where it fits and is finite.
fn fits<S: FiniteScalar>(narrowed: Narrowed<S>) -> Option<S> {
    match narrowed {
        Narrowed::Within(value) if value.is_finite() => Some(value),
        _ => None,
    }
}

/// An upper bound of `q / sqrt(a b)`, never more than one: over fixed point a
/// bound without exception, over floating point to rounding. `q` is not
/// negative; `a` and `b` are greater than zero. The divisions are made in this
/// order so that `a·b`, which can overflow or vanish, is never formed.
fn ratio<S>(q: S, a: S, b: S) -> S
where
    S: FiniteScalar + MetricScalar + DivisibleScalar + AccumulateScalar,
{
    let one = S::one();
    let (big, small) = if a >= b { (a, b) } else { (b, a) };
    // A quotient, raised by one unit of rounding: a division can cut as much off.
    let raised = |t: S| {
        fits(S::narrow_up(S::wide_add(
            t.widen(),
            S::rounding_allowance(t, 1),
        )))
    };
    let up = |d: S| q.checked_div(d).ok().and_then(raised);
    let (Some(u), Some(w)) = (up(big), up(small)) else {
        return one;
    };
    // v = q² / (a b), up.
    let Some(v) = fits(S::narrow_up(S::wide_add_product(S::zero().widen(), u, w))) else {
        return one;
    };
    if v >= one {
        return one;
    }
    // Newton for √v from 1: from above, so each iterate bounds it.
    let two = one.add(one);
    let mut x = one;
    for _ in 0..NEWTON_MOST {
        // Each of the two divisions raised, so that no iterate is below √v.
        let next = v
            .checked_div(x)
            .ok()
            .and_then(raised)
            .and_then(|r| fits(S::narrow_up(S::wide_add(x.widen(), r))))
            .and_then(|s| s.checked_div(two).ok())
            .and_then(raised);
        match next {
            Some(n) if n > S::zero() && n < x => x = n,
            _ => break,
        }
    }
    x
}

#[cfg(test)]
mod tests;
