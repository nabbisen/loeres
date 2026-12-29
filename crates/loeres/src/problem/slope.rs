//! What the test of `converged` asks an objective about its partial derivatives
//! (RFC 081 §3): [`Objective::slope_facts`](super::Objective::slope_facts).

use super::{QuadraticObjective, ScalarOf, require_len};
use crate::access::MatrixAccess;
use crate::error::{Extent, Input, SolverError};
use crate::scalar::{AccumulateScalar, BaseScalar, MetricScalar, Narrowed};

/// A question a solve asks through
/// [`Objective::slope_facts`](super::Objective::slope_facts).
///
/// `#[non_exhaustive]`: answer [`SlopeFact::Unknown`] to what you do not know.
#[non_exhaustive]
#[derive(Debug)]
pub enum SlopeQuery<'a, S> {
    /// How `∂f/∂x_j` changes with `x_j`, where that is known without evaluating
    /// anything. A quadratic answers [`SlopeFact::Quadratic`].
    Rate {
        /// `j`.
        variable: usize,
    },
    /// `∂f/∂x_j` at `point`. [`SlopeFact::Value`] answers it;
    /// [`SlopeFact::Unknown`] has the solve call
    /// [`gradient_into`](super::Objective::gradient_into) and take entry `j`.
    Value {
        /// `j`.
        variable: usize,
        /// Where: the solve's point with `x_j` moved.
        point: &'a [S],
    },
    /// For every variable, how large the terms are that its partial derivative
    /// at `point` sums. A quadratic writes `sizes` and answers
    /// [`SlopeFact::Written`].
    TermSizes {
        /// Where.
        point: &'a [S],
        /// One value for each variable.
        sizes: &'a mut [S],
    },
}

/// The answer to a [`SlopeQuery`].
#[non_exhaustive]
#[derive(Copy, Clone, Debug, PartialEq)]
pub enum SlopeFact<S> {
    /// Nothing is known.
    Unknown,
    /// The answer to [`SlopeQuery::Rate`] for a convex quadratic:
    /// `∂f/∂x_j` changes by `curvature` for each unit of `x_j`, and `linear` is
    /// `c_j`. Where `curvature` is zero, `∂f/∂x_j` is `c_j` everywhere.
    Quadratic {
        /// `Q_jj`.
        curvature: S,
        /// `c_j`.
        linear: S,
    },
    /// The answer to [`SlopeQuery::Value`].
    Value(S),
    /// The sizes of a [`SlopeQuery::TermSizes`] are written.
    Written,
}

pub(super) fn quadratic<P>(
    problem: &P,
    query: SlopeQuery<'_, ScalarOf<P::Hessian>>,
) -> Result<SlopeFact<ScalarOf<P::Hessian>>, SolverError>
where
    P: QuadraticObjective + ?Sized,
    ScalarOf<P::Hessian>: MetricScalar,
{
    match query {
        SlopeQuery::Rate { variable } => {
            let linear = problem.linear_term().get(variable).copied();
            Ok(SlopeFact::Quadratic {
                curvature: problem.hessian().get(variable, variable)?,
                linear: linear.ok_or(SolverError::InternalInvariantViolation)?,
            })
        }
        SlopeQuery::TermSizes { point, sizes } => {
            problem.quadratic_term_sizes_into(point, sizes)?;
            Ok(SlopeFact::Written)
        }
        // The kernel has `∂f/∂x_j` from the gradient and the rate.
        SlopeQuery::Value { .. } => Ok(SlopeFact::Unknown),
    }
}

/// `|c_j| + Σ_k |Q_jk x_k|` for every `j`, the default of
/// [`QuadraticObjective::quadratic_term_sizes_into`].
pub(super) fn term_sizes<P>(
    problem: &P,
    x: &[ScalarOf<P::Hessian>],
    sizes: &mut [ScalarOf<P::Hessian>],
) -> Result<(), SolverError>
where
    P: QuadraticObjective + ?Sized,
    ScalarOf<P::Hessian>: MetricScalar,
{
    let hessian = problem.hessian();
    let linear = problem.linear_term();
    let n = linear.len();
    let dims = hessian.dims();
    require_len(Input::Hessian, Extent::Rows, n, dims.rows)?;
    require_len(Input::Hessian, Extent::Columns, n, dims.cols)?;
    require_len(Input::Point, Extent::Length, n, x.len())?;
    require_len(Input::Gradient, Extent::Length, n, sizes.len())?;

    let zero = ScalarOf::<P::Hessian>::zero();
    for (i, (slot, &c)) in sizes.iter_mut().zip(linear).enumerate() {
        // Added or subtracted by sign, so that no magnitude is formed first.
        let mut total = if c >= zero {
            c.widen()
        } else {
            ScalarOf::<P::Hessian>::wide_sub(zero.widen(), c)
        };
        for (j, &xj) in x.iter().enumerate() {
            let q = hessian.get(i, j)?;
            total = if (q >= zero) == (xj >= zero) {
                ScalarOf::<P::Hessian>::wide_add_product(total, q, xj)
            } else {
                ScalarOf::<P::Hessian>::wide_sub_product(total, q, xj)
            };
        }
        *slot = match ScalarOf::<P::Hessian>::narrow_up(total) {
            Narrowed::Within(size) => size,
            Narrowed::Above | Narrowed::Below => return Err(SolverError::Overflow),
        };
    }
    Ok(())
}
