//! Problem-family contracts (RFC 027 §11.1).
//!
//! A quadratic program
//!
//! ```text
//! minimize    f(x) = ½ xᵀQx + cᵀx
//! subject to  lo ≤ x ≤ hi
//!             A x ≤ b
//! ```
//!
//! expressed through the RFC 002 access traits. The contract names *what* a
//! problem is, never *how* it is stored: every datum is reached through
//! [`MatrixAccess`] / [`VectorAccess`], so a fixed-size static backend and a
//! dynamic heap backend satisfy the same traits without either importing the
//! other, and nothing here commits to a layout, allocates, or dispatches
//! dynamically.
//!
//! Three component traits carry the three parts of the program, and
//! [`QuadraticProgram`] is implemented automatically for any type that
//! implements all three. A problem with no inequality constraints supplies a
//! zero-row constraint matrix and an empty right-hand side; the canonical form
//! is [`MatrixView`](crate::access::MatrixView) and
//! [`VectorView`](crate::access::VectorView) over empty slices. A device
//! problem with no inequalities uses the RFC 006 entrypoint instead
//! (RFC 027 §0.2).
//!
//! What the contract does **not** carry:
//!
//! - **`Q` symmetry and positive semidefiniteness are caller preconditions**, not
//!   checked. Verifying them needs a factorization (RFC 027 §11.5).
//! - **Numeric validation** — finiteness scans of `Q`, `c`, `A`, `b`, and the
//!   bounds, and the row norms a projection needs — belongs to the solving kernel,
//!   where RFC 012's trust policy decides what may be skipped. [`QuadraticProgram::shape`]
//!   checks structure only.
//! - **LP (`Q = 0`) is expressible, without a convergence guarantee.**
//!   `Converged` does not mean optimal: it says the last step moved no
//!   coordinate by more than `tolerance`, which a small `step_scale · |c|`
//!   meets far from the optimum (see [`crate::SolveStatus::Converged`]). At a
//!   tolerance of `1e-10`, no converged result of a random sample was
//!   sub-optimal (RFC 039: 298-300 of 300 instances converged). Convergence can
//!   fail at the projection's sweep cap, or — since a linear objective sets no
//!   stability upper bound on the step — at the outer iteration cap when a wide
//!   box is paired with a small step scale, with **zero** projection cap hits in
//!   that case; scale the step to the problem's extent to clear it
//!   (RFC 027 §11.6, RFC 039).
//!
//! Contracts only — no modeling DSL, no expression parsing (external design §2.7).

use crate::access::{MatrixAccess, VectorAccess, VectorAccessMut, mismatch};
use crate::error::{Extent, Fault, Input, InputFault, SolverError};
use crate::scalar::{
    AccumulateScalar, BaseScalar, DivisibleScalar, FiniteScalar, MetricScalar, Narrowed,
};

/// The objective `f(x) = ½ xᵀQx + cᵀx`.
///
/// `Q` is `n × n` and `c` has length `n`, where `n` is the number of variables.
/// `Q` must be symmetric positive semidefinite; that is the caller's
/// responsibility and is not verified.
pub trait QuadraticObjective<S: BaseScalar> {
    /// Storage for the quadratic term `Q`.
    type Hessian: MatrixAccess<Scalar = S>;
    /// Storage for the linear term `c`.
    type Linear: VectorAccess<Scalar = S>;

    /// The quadratic term `Q` (`n × n`).
    fn hessian(&self) -> &Self::Hessian;

    /// The linear term `c` (length `n`).
    fn linear_term(&self) -> &Self::Linear;

    /// The first-order oracle `∇f(x) = Qx + c`, written into `grad`.
    ///
    /// This is what lets the existing projected-first-order kernels consume a
    /// quadratic program: the gradient is fully determined by `Q` and `c`.
    ///
    /// Each coordinate is accumulated in a fixed order — `cᵢ`, then
    /// `Qᵢⱼ·xⱼ` for ascending `j` — so the result is reproducible for a given
    /// backend and target. It accumulates through [`AccumulateScalar`] and
    /// narrows each coordinate once, so a coordinate that fits is not refused
    /// because a partial sum did not. No division, no allocation, and fallible
    /// element access throughout.
    ///
    /// The oracle does not judge finiteness. A non-finite result is left for the
    /// kernel's hot-loop finiteness check, which RFC 012 never lets a caller skip.
    ///
    /// An implementation with structure to exploit — a sparse `Q`, say — may
    /// override this, and must keep the same result.
    ///
    /// # Errors
    ///
    /// [`SolverError::DimensionMismatch`] when `Q` is not `n × n`, or when `x` or
    /// `grad` does not have length `n`, with `n` taken from `c`. Element-access
    /// errors from the backends propagate unchanged.
    ///
    /// [`SolverError::Overflow`] when a coordinate does not fit the scalar.
    ///
    /// A shape error is detected before anything is written. The other errors
    /// can occur after some coordinates are written; `grad` is then
    /// unspecified and must not be used.
    fn gradient_into<X, G>(&self, x: &X, grad: &mut G) -> Result<(), SolverError>
    where
        S: AccumulateScalar,
        X: VectorAccess<Scalar = S>,
        G: VectorAccessMut<Scalar = S>,
    {
        let hessian = self.hessian();
        let linear = self.linear_term();
        let n = linear.len();
        let dims = hessian.dims();
        require_len(Input::Hessian, Extent::Rows, n, dims.rows)?;
        require_len(Input::Hessian, Extent::Columns, n, dims.cols)?;
        require_len(Input::Point, Extent::Length, n, x.len())?;
        require_len(Input::Gradient, Extent::Length, n, grad.len())?;

        for i in 0..n {
            let mut accumulated = linear.get(i)?.widen();
            for j in 0..n {
                accumulated = S::wide_add_product(accumulated, hessian.get(i, j)?, x.get(j)?);
            }
            grad.set(i, within(S::narrow(accumulated))?)?;
        }
        Ok(())
    }
}

/// Elementwise box bounds `lo ≤ x ≤ hi`.
///
/// The same shape the RFC 006 and RFC 016 projected-first-order problems
/// already use. One storage type serves both bounds.
pub trait BoxBounds<S: BaseScalar> {
    /// Storage for the lower and upper bounds.
    type Bound: VectorAccess<Scalar = S>;

    /// The lower bound `lo` (length `n`).
    fn lower_bounds(&self) -> &Self::Bound;

    /// The upper bound `hi` (length `n`).
    fn upper_bounds(&self) -> &Self::Bound;
}

/// Linear inequality constraints `A x ≤ b`.
///
/// `A` is `m × n` and `b` has length `m`. A problem with no inequality
/// constraints supplies `m = 0`: a matrix with zero rows and an empty `b`.
pub trait LinearInequalities<S: BaseScalar> {
    /// Storage for the constraint matrix `A`.
    type Constraints: MatrixAccess<Scalar = S>;
    /// Storage for the right-hand side `b`.
    type Rhs: VectorAccess<Scalar = S>;

    /// The constraint matrix `A` (`m × n`).
    fn constraint_matrix(&self) -> &Self::Constraints;

    /// The right-hand side `b` (length `m`).
    fn constraint_rhs(&self) -> &Self::Rhs;
}

/// The size of a quadratic program, from [`QuadraticProgram::shape`].
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct ProgramShape {
    /// The number of variables `n`.
    pub variables: usize,
    /// The number of linear inequality constraints `m` (possibly zero).
    pub constraints: usize,
}

/// Two cheap bounds on the largest eigenvalue of `Q`, from
/// [`QuadraticProgram::curvature_bounds`] (RFC 032).
///
/// Both assume `Q` is symmetric positive semidefinite — the unverified caller
/// precondition of RFC 027 §11.5 — and are meaningless without it.
#[derive(Copy, Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct CurvatureBounds<S> {
    /// `U = maxᵢ Σⱼ |Qᵢⱼ|` (Gershgorin): an upper bound, `U ≥ λ_max(Q)`.
    pub lambda_max_upper: S,
    /// `L = maxᵢ Qᵢᵢ`: a lower bound, `L ≤ λ_max(Q)`.
    pub lambda_max_lower: S,
}

/// A complete quadratic program: objective, box bounds, and linear inequalities.
///
/// Implemented automatically for every type that implements
/// [`QuadraticObjective`], [`BoxBounds`], and [`LinearInequalities`]; it is never
/// implemented by hand.
pub trait QuadraticProgram<S: BaseScalar>:
    QuadraticObjective<S> + BoxBounds<S> + LinearInequalities<S>
{
    /// Check that every part agrees on the program's size, and return it.
    ///
    /// The number of variables `n` is taken from the linear term `c`, and must be
    /// non-zero. Then `Q` is `n × n`, both bounds have length `n`, and `b` has
    /// length `m` where `m` is the row count of `A`. `A` must have `n` columns
    /// unless it has no rows: an empty constraint set has no column count worth
    /// checking.
    ///
    /// Structure only. No element is read, so this is cheap and never skippable;
    /// finiteness, `lo ≤ hi`, and row norms are the kernel's to validate under
    /// RFC 012's trust policy.
    ///
    /// Because the trait is implemented automatically, this cannot be overridden.
    ///
    /// # Errors
    ///
    /// [`SolverError::InvalidDimension`] when `n` is zero;
    /// [`SolverError::DimensionMismatch`] when any other extent disagrees, naming
    /// the part of the problem, with the size the program requires as `expected`
    /// and the size given as `actual`.
    fn shape(&self) -> Result<ProgramShape, SolverError> {
        let variables = self.linear_term().len();
        if variables == 0 {
            return Err(NO_VARIABLES);
        }
        let n = variables;
        let hessian = self.hessian().dims();
        require_len(Input::Hessian, Extent::Rows, n, hessian.rows)?;
        require_len(Input::Hessian, Extent::Columns, n, hessian.cols)?;
        let lower = self.lower_bounds().len();
        require_len(Input::LowerBound, Extent::Length, n, lower)?;
        let upper = self.upper_bounds().len();
        require_len(Input::UpperBound, Extent::Length, n, upper)?;

        let constraints = self.constraint_matrix().dims();
        if constraints.rows > 0 {
            require_len(
                Input::ConstraintMatrix,
                Extent::Columns,
                n,
                constraints.cols,
            )?;
        }
        let rhs = self.constraint_rhs().len();
        require_len(Input::ConstraintRhs, Extent::Length, constraints.rows, rhs)?;

        Ok(ProgramShape {
            variables,
            constraints: constraints.rows,
        })
    }

    /// Bounds on `λ_max(Q)`: `U = maxᵢ Σⱼ |Qᵢⱼ|` from above (Gershgorin) and
    /// `L = maxᵢ Qᵢᵢ` from below (RFC 032).
    ///
    /// For symmetric positive semidefinite `Q`, projected gradient with an
    /// **exact** projection and step `α` converges, in exact arithmetic, for
    /// `α < 2/λ_max`, so:
    ///
    /// | Condition | Conclusion |
    /// |---|---|
    /// | `α < 2/U` | converges, when the projection is exact |
    /// | `α ≥ 2/L` | can diverge |
    /// | `2/U ≤ α < 2/L` | **indeterminate**: neither bound decides it |
    ///
    /// A projection onto a box is exact. The kernels' projection onto linear
    /// inequalities is not, and over those no convergence claim is made. The
    /// kernels reject only the second row, also where a bound would have held
    /// the step; the middle band is accepted and no claim is made about it.
    /// **Both bounds are meaningless unless `Q` is symmetric positive
    /// semidefinite**, which is the caller's responsibility and is not verified.
    ///
    /// Each row sum is accumulated through [`AccumulateScalar`], adding or
    /// subtracting each element so that no magnitude is formed first. Over
    /// `Q32` it is rounded up, so `U` is not understated there; over `f32` and
    /// `f64` each addition is rounded to nearest, which can leave `U` short by
    /// that rounding. No division, no square root, no
    /// iteration, no allocation. It reads every element of `Q` (`O(n²)`), in a
    /// fixed order. Because the trait is implemented automatically, this cannot
    /// be overridden.
    ///
    /// # Errors
    ///
    /// [`SolverError::InvalidDimension`] when `Q` has no rows;
    /// [`SolverError::DimensionMismatch`] when `Q` is not square;
    /// [`SolverError::NonFiniteInput`] for a non-finite element;
    /// [`SolverError::Overflow`] when a row sum does not fit the scalar or is
    /// not finite. Element-access errors propagate unchanged.
    fn curvature_bounds(&self) -> Result<CurvatureBounds<S>, SolverError>
    where
        S: FiniteScalar + MetricScalar + AccumulateScalar,
    {
        let hessian = self.hessian();
        let dims = hessian.dims();
        if dims.rows == 0 {
            return Err(NO_VARIABLES);
        }
        require_len(Input::Hessian, Extent::Columns, dims.rows, dims.cols)?;

        let mut upper = S::zero();
        let mut lower = S::zero();
        for i in 0..dims.rows {
            let mut accumulated = S::zero().widen();
            let mut row_sum = S::zero();
            for j in 0..dims.cols {
                let element = hessian.get(i, j)?;
                if !element.is_finite() {
                    let fault = InputFault::new(Input::Hessian, Fault::NotFinite).at_entry(i, j);
                    return Err(SolverError::NonFiniteInput(fault));
                }
                accumulated = if element >= S::zero() {
                    S::wide_add(accumulated, element)
                } else {
                    S::wide_sub(accumulated, element)
                };
                // The sum only grows, so a partial sum past the range means the
                // row sum is past it too.
                row_sum = within(S::narrow_up(accumulated))?;
                if !row_sum.is_finite() {
                    return Err(SolverError::Overflow);
                }
                if i == j {
                    lower = lower.max(element);
                }
            }
            upper = upper.max(row_sum);
        }
        Ok(CurvatureBounds {
            lambda_max_upper: upper,
            lambda_max_lower: lower,
        })
    }

    /// The step `1/U`, inside `(0, 2/λ_max)` for symmetric positive
    /// semidefinite `Q` (RFC 032): with an exact projection it converges. It is
    /// not tuned to the problem, and `U` can overestimate `λ_max`. Over linear
    /// inequalities the projection is not exact and no convergence claim is
    /// made.
    ///
    /// **Nothing calls this on the caller's behalf.** The kernels take the step
    /// they are given; substituting one silently would change results for
    /// existing callers. Cannot be overridden (blanket implementation).
    ///
    /// # Errors
    ///
    /// As [`curvature_bounds`](Self::curvature_bounds), plus
    /// [`SolverError::NumericalDomain`] when `1/U` rounds to zero, which no
    /// kernel would accept, and when `U = 0` — an all-zero `Q` has no
    /// curvature-derived step to offer, which is why this returns an error
    /// rather than a number. That refusal does not mean a linear objective has
    /// no safe step: with no curvature to overshoot, `α` has **no stability
    /// upper bound** at all when `Q = 0`. It only sets the distance travelled
    /// per outer iteration, so the right scale comes from the problem's
    /// **extent**, not from `curvature_bounds`: the iteration count to
    /// traverse an unopposed direction is about `extent / (α · |c|)`
    /// (RFC 039). Both the projection's sweep cap and the outer iteration cap
    /// are where non-convergence then shows up, and `projection_cap_hits`
    /// tells them apart — nonzero for the former, zero for the latter.
    fn suggested_step_scale(&self) -> Result<S, SolverError>
    where
        S: FiniteScalar + MetricScalar + DivisibleScalar + AccumulateScalar,
    {
        let step = S::one().checked_div(self.curvature_bounds()?.lambda_max_upper)?;
        if step.is_zero() {
            return Err(SolverError::NumericalDomain);
        }
        Ok(step)
    }
}

impl<S, T> QuadraticProgram<S> for T
where
    S: BaseScalar,
    T: QuadraticObjective<S> + BoxBounds<S> + LinearInequalities<S>,
{
}

/// The value, or [`SolverError::Overflow`] if it is outside the scalar's range.
#[inline]
fn within<S>(narrowed: Narrowed<S>) -> Result<S, SolverError> {
    match narrowed {
        Narrowed::Within(value) => Ok(value),
        Narrowed::Above | Narrowed::Below => Err(SolverError::Overflow),
    }
}

/// A program of no variables.
const NO_VARIABLES: SolverError =
    SolverError::InvalidDimension(InputFault::new(Input::Variables, Fault::NotPositive));

/// `actual == expected`, or a [`SolverError::DimensionMismatch`] carrying both.
#[inline]
fn require_len(
    input: Input,
    extent: Extent,
    expected: usize,
    actual: usize,
) -> Result<(), SolverError> {
    if actual == expected {
        Ok(())
    } else {
        Err(mismatch(input, extent, expected, actual))
    }
}

#[cfg(test)]
mod tests;
