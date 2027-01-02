//! What a problem is (RFC 027 §11.1, RFC 082 §3.1). Both execution crates take
//! these traits, so a problem is written once and solved on either.
//!
//! A quadratic program
//!
//! ```text
//! minimize    f(x) = ½ xᵀQx + cᵀx
//! subject to  lo ≤ x ≤ hi
//!             A x ≤ b
//! ```
//!
//! The contract names *what* a problem is, never *how* it is stored. A vector is
//! a slice, so a fixed-size array and a heap buffer serve alike; `Q` and `A` are
//! reached through [`MatrixAccess`], so they may be static, dense or sparse.
//! Nothing here commits to a layout, allocates, or dispatches dynamically.
//!
//! | a problem | implements | is solved by |
//! |---|---|---|
//! | a quadratic in a box | [`QuadraticObjective`], [`BoxBounds`] | `solve_box` |
//! | any smooth objective in a box | [`Objective`], [`BoxBounds`] | `solve_box` |
//! | a quadratic in a box with inequalities | [`QuadraticObjective`], [`BoxBounds`], [`LinearInequalities`] | `solve_constrained` |
//!
//! Every [`QuadraticObjective`] is an [`Objective`] already. A problem says in
//! [`BoxBounds::Inequalities`] whether it has inequalities, and one that does
//! cannot be passed to `solve_box`, which would ignore them.
//! [`QuadraticProgram`] is implemented automatically for a quadratic with
//! inequalities.
//!
//! What the contract does **not** carry:
//!
//! - **A proof that `Q` is symmetric positive semidefinite.** A solve refuses
//!   what [`Objective::check_convexity`] can see (RFC 081 §7): every solve a
//!   negative diagonal entry, the cluster solves also an asymmetric `Q` and,
//!   over `f32` and `f64`, one that is not positive semidefinite. On a device,
//!   and over `Q32` for semidefiniteness, that is the caller's promise.
//! - **Numeric validation** — finiteness scans of `Q`, `c`, `A`, `b`, and the
//!   bounds, and the row norms a projection needs — belongs to the solving kernel,
//!   where RFC 012's trust policy decides what may be skipped. [`QuadraticProgram::shape`]
//!   checks structure only.
//! - **The step.** It is a solve's configuration ([`crate::Step`]), not the
//!   problem's.
//! - **LP (`Q = 0`) is expressible, without a convergence guarantee.** A
//!   variable without curvature passes the test of `Converged` only at a bound,
//!   with no slope, or with a row's price that balances its slope to rounding
//!   (see [`crate::SolveStatus::Converged`]). Convergence can fail at the
//!   projection's sweep cap, or — since a linear objective sets no stability
//!   upper bound on the step — at the outer iteration cap when a wide box is
//!   paired with a small step scale, with **zero** projection cap hits in that
//!   case; scale the step to the problem's extent to clear it (RFC 027 §11.6,
//!   RFC 039).
//!
//! Contracts only — no modeling DSL, no expression parsing (external design §2.7).

use crate::access::{MatrixAccess, mismatch};
use crate::error::{Extent, Fault, Input, InputFault, SolverError};
use crate::scalar::{
    AccumulateScalar, BaseScalar, DivisibleScalar, FiniteScalar, MetricScalar, Narrowed,
    OrderedScalar,
};
use crate::validation::ValidationScope;

mod convexity;
mod slope;
mod steps;

pub use slope::{SlopeFact, SlopeQuery};

/// The number type of a matrix.
pub type ScalarOf<M> = <M as MatrixAccess>::Scalar;

/// A smooth objective `f`, known to a solve through its gradient.
///
/// Implement it for an objective of your own. A [`QuadraticObjective`] is one
/// already.
///
/// **Stability (RFC 016 N1).** For the duration of one solve, `variables` and the
/// bounds of [`BoxBounds`] must return stable values, and `gradient_into` must
/// write every entry of `gradient`. A solve checks sizes once, before its loop,
/// and checks finiteness at every iteration, but it does not check `lo <= hi`
/// again: an implementation that changes its bounds during a solve, through
/// interior mutability, breaks this contract.
pub trait Objective {
    /// The number type.
    type Scalar: BaseScalar;

    /// The number of variables `n`.
    fn variables(&self) -> usize;

    /// Write `∇f(x)` into `gradient`; both have length `n`. This is the
    /// operation a solve repeats.
    ///
    /// A solve cannot tell a value the implementation clamped from any other.
    /// Over a bounded scalar, accumulate with [`AccumulateScalar`] and return
    /// [`SolverError::Overflow`] when a result does not fit (RFC 077 §4.6);
    /// `add` and `mul` there saturate without saying so.
    ///
    /// # Errors
    ///
    /// Whatever the implementation cannot compute. The solve returns it.
    fn gradient_into(
        &self,
        x: &[Self::Scalar],
        gradient: &mut [Self::Scalar],
    ) -> Result<(), SolverError>;

    /// Refuse an objective that is visibly not convex, before the first step,
    /// and say what was checked (RFC 081 §7).
    ///
    /// A solve calls it after its checks of the sizes. `trusted` is what needs
    /// no check: what the caller vouched for, what cached evidence covers, or
    /// what the solve has scanned already. The scopes returned are the ones
    /// checked here, of [`FINITE`](ValidationScope::FINITE),
    /// [`SYMMETRY`](ValidationScope::SYMMETRY) and
    /// [`POSITIVE_SEMIDEFINITE`](ValidationScope::POSITIVE_SEMIDEFINITE).
    ///
    /// **`scratch` is memory to work in, and may be empty.** Every solve first
    /// passes an empty one, for what needs none. A cluster solve then passes one
    /// value, unless the caller vouched for both symmetry and semidefiniteness.
    /// A method that has a check left which needs more returns
    /// [`SolverError::WorkspaceTooSmall`], and the solve calls it again with
    /// `n × n` values. Above 4,096 variables the solve makes no such call: it
    /// refuses.
    ///
    /// **Answering `Ok` for a check that could not be made means it is not
    /// run.** The solve takes `Ok` as the last word and does not ask again. A
    /// method that needs more scratch answers `WorkspaceTooSmall`.
    ///
    /// # A custom objective
    ///
    /// It need not write this. The method here checks nothing and returns the
    /// empty scope, and that the objective is convex stays the caller's promise.
    ///
    /// A type that wraps an objective, and forwards `gradient_into` but not this,
    /// loses the check of what it wraps: a solve runs no check, and nothing says
    /// so. A wrapper that implements [`QuadraticObjective`] has the check
    /// already.
    ///
    /// # A quadratic
    ///
    /// Every [`QuadraticObjective`] does these, in this order, and refuses at the
    /// first that fails:
    ///
    /// | check | when | refusal |
    /// |---|---|---|
    /// | `Q` is `n × n` | always | [`SolverError::DimensionMismatch`] |
    /// | every entry of `c`, then of `Q`, is finite | `trusted` lacks `FINITE` | [`SolverError::NonFiniteInput`] |
    /// | no diagonal entry of `Q` is negative | always | [`SolverError::InvalidInput`], [`Fault::Negative`] |
    /// | `Q` is symmetric, exactly | `scratch` holds `n × n`, and `trusted` lacks `SYMMETRY` | [`Fault::NotSymmetric`] |
    /// | `Q` is positive semidefinite | `scratch` holds `n × n`, `trusted` lacks `POSITIVE_SEMIDEFINITE`, and the number type has a check | [`Fault::NotPositiveSemidefinite`] |
    ///
    /// The last two are [`require_symmetric`](crate::access::require_symmetric)
    /// and what [`MetricScalar::semidefinite_check`] returns, with their
    /// tolerances. Where `trusted` contains `FINITE` and one of them meets a
    /// value that is not finite, it judges nothing and returns neither scope:
    /// the solve's loop reports the value.
    ///
    /// # Stopping
    ///
    /// `go_on` answers whether the check may go on (RFC 083). A solve with a
    /// deadline, or one that can be cancelled, answers `false` when it must
    /// stop, so a check that works for long must ask. The factorization of a
    /// quadratic asks after each column. **Return [`SolverError::Cancelled`]
    /// when told to stop, and never `Ok` for a check you have not finished.**
    ///
    /// # Errors
    ///
    /// As in the table, and [`SolverError::Cancelled`] where `go_on` answered
    /// `false`. Element-access errors propagate unchanged.
    fn check_convexity(
        &self,
        trusted: ValidationScope,
        scratch: &mut [Self::Scalar],
        go_on: &mut dyn FnMut() -> bool,
    ) -> Result<ValidationScope, SolverError>
    where
        Self::Scalar: FiniteScalar + MetricScalar,
    {
        let _ = (trusted, scratch, go_on);
        Ok(ValidationScope::EMPTY)
    }

    /// A step for each variable, for [`Step::PerVariable`](crate::Step)
    /// (RFC 081 §6). A solve calls it once, before its first iteration.
    ///
    /// # What to write
    ///
    /// For each variable with curvature, a step greater than zero and finite;
    /// for one without, zero, and the solve chooses. `steps` has length `n` and
    /// arrives holding zeros. A value that is not finite, or negative, is
    /// refused.
    ///
    /// A step `dⱼ` is safe where `diag(1/dⱼ) − ∇²f` is positive semidefinite:
    /// the gradient step `xⱼ − dⱼ·∂f/∂xⱼ` then does not increase a convex
    /// objective. A smaller step is safe and slower.
    ///
    /// # A custom objective
    ///
    /// It need not write this. The method here refuses, so a solve asked for a
    /// step per variable says that it has none:
    /// [`SolverError::InvalidInput`], [`Fault::Unavailable`] on the step.
    ///
    /// A type that wraps an objective and does not forward this refuses the
    /// same way.
    ///
    /// # A quadratic
    ///
    /// Every [`QuadraticObjective`] writes, where `Qⱼⱼ > 0`,
    ///
    /// ```text
    /// dⱼ = 1 / (Qⱼⱼ · sⱼ),   sⱼ = 1 + Σ |Qⱼₖ| / √(Qⱼⱼ Qₖₖ)
    /// ```
    ///
    /// over the other `k` with `Qⱼₖ ≠ 0` and `Qₖₖ > 0`, and zero where
    /// `Qⱼⱼ = 0`. A ratio counts as at most one, which is what it is where `Q`
    /// is convex, and is bounded from above: over floating point to rounding.
    ///
    /// **Over fixed point a step is never above the rule's** for the entries the
    /// type holds. It can be below: a weak coupling counts for more than it is,
    /// over `Q32<16>` for at least about `1/256`.
    ///
    /// # Errors
    ///
    /// [`SolverError::InvalidInput`], [`Fault::Unavailable`], from the method
    /// here. A quadratic refuses a step that the number type cannot hold,
    /// [`Fault::NotRepresentable`] on the step of that variable;
    /// [`SolverError::NumericalDomain`] where a diagonal entry of `Q` is not
    /// finite; and it passes element-access errors on.
    fn per_variable_steps_into(&self, steps: &mut [Self::Scalar]) -> Result<(), SolverError>
    where
        Self::Scalar: FiniteScalar + MetricScalar + DivisibleScalar,
    {
        let _ = steps;
        Err(SolverError::InvalidInput(InputFault::new(
            Input::Step,
            Fault::Unavailable,
        )))
    }

    /// What a solve may know of the partial derivatives without evaluating the
    /// gradient, for the test of `converged` and for
    /// `objective_gap_bound` (RFC 081 §3, §4).
    ///
    /// # A custom objective
    ///
    /// It need not write this: the method here answers
    /// [`SlopeFact::Unknown`] to every question. The solve then judges a
    /// variable by moving it by `tolerance` and evaluating the gradient there,
    /// so **a passing test costs up to `n` gradients**. To avoid that, answer
    /// [`SlopeQuery::Value`] with the one partial derivative asked for, and
    /// `Unknown` to everything else.
    ///
    /// Where moving `x_j` by `tolerance` leaves the computed derivative as it
    /// was, its curvature cannot be seen, and the variable is judged as one
    /// that has none.
    ///
    /// # A wrapper
    ///
    /// A type that wraps an objective, and forwards `gradient_into` but not this,
    /// is judged as a custom objective is. That loses a quadratic's `Q_jj`:
    /// where the curvature is too small to show in the computed derivative, a
    /// variable with a constraint's price is excused where the quadratic rule
    /// would not excuse it. A wrapper that implements [`QuadraticObjective`]
    /// has the quadratic rule already.
    ///
    /// # A quadratic
    ///
    /// Every [`QuadraticObjective`] answers [`SlopeQuery::Rate`] with `Q_jj` and
    /// `c_j`, and [`SlopeQuery::TermSizes`] through
    /// [`quadratic_term_sizes_into`](QuadraticObjective::quadratic_term_sizes_into).
    ///
    /// # Errors
    ///
    /// Whatever the implementation cannot compute. The solve returns it, but for
    /// an [`SolverError::Overflow`] to [`SlopeQuery::TermSizes`], after which
    /// there is no bound.
    fn slope_facts(
        &self,
        query: SlopeQuery<'_, Self::Scalar>,
    ) -> Result<SlopeFact<Self::Scalar>, SolverError>
    where
        Self::Scalar: MetricScalar,
    {
        let _ = query;
        Ok(SlopeFact::Unknown)
    }
}

/// The objective `f(x) = ½ xᵀQx + cᵀx`.
///
/// `Q` is `n × n` and `c` has length `n`, where `n` is the number of variables.
/// `Q` must be symmetric positive semidefinite. A solve refuses a `Q` that it
/// can see is not, as [`Objective::check_convexity`] says; what it does not
/// check stays the caller's responsibility. The number type is that of `Q`.
///
/// Every implementation is an [`Objective`] whose gradient is
/// [`quadratic_gradient_into`](Self::quadratic_gradient_into).
///
/// # A wrapper
///
/// A wrapper that is generic over the problem inside it writes one bound where
/// it forwards the box: that the inner problem's number type is that of its
/// matrix.
///
/// ```
/// use loeres::{BoxBounds, MetricScalar, QuadraticObjective, ScalarOf, SolverError};
///
/// struct Wrapper<P>(P);
///
/// impl<P: QuadraticObjective> QuadraticObjective for Wrapper<P> {
///     type Hessian = P::Hessian;
///     fn hessian(&self) -> &P::Hessian {
///         self.0.hessian()
///     }
///     fn linear_term(&self) -> &[ScalarOf<P::Hessian>] {
///         self.0.linear_term()
///     }
///     // Forwarded too, or an inner problem's own gradient is lost.
///     fn quadratic_gradient_into(
///         &self,
///         x: &[ScalarOf<P::Hessian>],
///         gradient: &mut [ScalarOf<P::Hessian>],
///     ) -> Result<(), SolverError> {
///         self.0.quadratic_gradient_into(x, gradient)
///     }
///     fn quadratic_term_sizes_into(
///         &self,
///         x: &[ScalarOf<P::Hessian>],
///         sizes: &mut [ScalarOf<P::Hessian>],
///     ) -> Result<(), SolverError>
///     where
///         ScalarOf<P::Hessian>: MetricScalar,
///     {
///         self.0.quadratic_term_sizes_into(x, sizes)
///     }
/// }
///
/// impl<P> BoxBounds for Wrapper<P>
/// where
///     P: QuadraticObjective + BoxBounds<Scalar = ScalarOf<P::Hessian>>,
/// {
///     type Inequalities = P::Inequalities;
///     fn lower_bounds(&self) -> &[Self::Scalar] {
///         self.0.lower_bounds()
///     }
///     fn upper_bounds(&self) -> &[Self::Scalar] {
///         self.0.upper_bounds()
///     }
///     fn validate(&self) -> Result<(), SolverError> {
///         self.0.validate()
///     }
/// }
/// ```
pub trait QuadraticObjective {
    /// Storage for the quadratic term `Q`.
    type Hessian: MatrixAccess<Scalar: AccumulateScalar>;

    /// The quadratic term `Q` (`n × n`).
    fn hessian(&self) -> &Self::Hessian;

    /// The linear term `c` (length `n`).
    fn linear_term(&self) -> &[ScalarOf<Self::Hessian>];

    /// The gradient `∇f(x) = Qx + c`, written into `gradient`.
    ///
    /// Each coordinate is accumulated in a fixed order — `cᵢ`, then
    /// `Qᵢⱼ·xⱼ` for ascending `j` — so the result is reproducible for a given
    /// backend and target. It accumulates through [`AccumulateScalar`] and
    /// narrows each coordinate once, so a coordinate that fits is not refused
    /// because a partial sum did not. No division, no allocation, and fallible
    /// element access throughout.
    ///
    /// It does not judge finiteness. A non-finite result is left for the
    /// kernel's hot-loop finiteness check, which RFC 012 never lets a caller skip.
    ///
    /// An implementation with structure to exploit — a sparse `Q`, say — may
    /// override this, and must keep the same result. Override
    /// [`quadratic_term_sizes_into`](Self::quadratic_term_sizes_into) with it:
    /// a solve asks for those once, and the default reads all `n²` elements.
    ///
    /// # Errors
    ///
    /// [`SolverError::DimensionMismatch`] when `Q` is not `n × n`, or when `x` or
    /// `gradient` does not have length `n`, with `n` taken from `c`.
    /// Element-access errors from the backends propagate unchanged.
    ///
    /// [`SolverError::Overflow`] when a coordinate does not fit the scalar.
    ///
    /// A shape error is detected before anything is written. The other errors
    /// can occur after some coordinates are written; `gradient` is then
    /// unspecified and must not be used.
    fn quadratic_gradient_into(
        &self,
        x: &[ScalarOf<Self::Hessian>],
        gradient: &mut [ScalarOf<Self::Hessian>],
    ) -> Result<(), SolverError> {
        let hessian = self.hessian();
        let linear = self.linear_term();
        let n = linear.len();
        let dims = hessian.dims();
        require_len(Input::Hessian, Extent::Rows, n, dims.rows)?;
        require_len(Input::Hessian, Extent::Columns, n, dims.cols)?;
        require_len(Input::Point, Extent::Length, n, x.len())?;
        require_len(Input::Gradient, Extent::Length, n, gradient.len())?;

        for (i, (slot, &c)) in gradient.iter_mut().zip(linear).enumerate() {
            let mut accumulated = c.widen();
            for (j, &xj) in x.iter().enumerate() {
                accumulated = ScalarOf::<Self::Hessian>::wide_add_product(
                    accumulated,
                    hessian.get(i, j)?,
                    xj,
                );
            }
            *slot = within(ScalarOf::<Self::Hessian>::narrow(accumulated))?;
        }
        Ok(())
    }

    /// For every variable `j`, `|c_j| + Σ_k |Q_jk x_k|`, written into `sizes`:
    /// how large the terms of `∂f/∂x_j` are at `x`. A solve asks once, for the
    /// rounding margin of `objective_gap_bound`.
    ///
    /// It reads every element of `Q`. An implementation with structure to
    /// exploit, a sparse `Q` say, may override this as it may
    /// [`quadratic_gradient_into`](Self::quadratic_gradient_into), and must not
    /// write less.
    ///
    /// # Errors
    ///
    /// [`SolverError::DimensionMismatch`] as
    /// [`quadratic_gradient_into`](Self::quadratic_gradient_into);
    /// [`SolverError::Overflow`] when a size does not fit the scalar.
    /// Element-access errors propagate unchanged.
    fn quadratic_term_sizes_into(
        &self,
        x: &[ScalarOf<Self::Hessian>],
        sizes: &mut [ScalarOf<Self::Hessian>],
    ) -> Result<(), SolverError>
    where
        ScalarOf<Self::Hessian>: MetricScalar,
    {
        slope::term_sizes(self, x, sizes)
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
    /// kernels, given [`Step::Uniform`](crate::Step), reject only the second
    /// row, also where a bound would have held the step; the middle band is
    /// accepted and no claim is made about it.
    /// **Both bounds are meaningless unless `Q` is symmetric positive
    /// semidefinite.** This method does not check that:
    /// [`Objective::check_convexity`] does, as far as it goes.
    ///
    /// Each row sum is accumulated through [`AccumulateScalar`], adding or
    /// subtracting each element so that no magnitude is formed first. Over
    /// `Q32` it is rounded up, so `U` is not understated there; over `f32` and
    /// `f64` each addition is rounded to nearest, which can leave `U` short by
    /// that rounding. No division, no square root, no
    /// iteration, no allocation. It reads every element of `Q` (`O(n²)`), in a
    /// fixed order.
    ///
    /// # Errors
    ///
    /// [`SolverError::InvalidDimension`] when `Q` has no rows;
    /// [`SolverError::DimensionMismatch`] when `Q` is not square;
    /// [`SolverError::NonFiniteInput`] for a non-finite element;
    /// [`SolverError::Overflow`] when a row sum does not fit the scalar or is
    /// not finite. Element-access errors propagate unchanged.
    fn curvature_bounds(&self) -> Result<CurvatureBounds<ScalarOf<Self::Hessian>>, SolverError>
    where
        ScalarOf<Self::Hessian>: FiniteScalar + MetricScalar,
    {
        let hessian = self.hessian();
        let dims = hessian.dims();
        if dims.rows == 0 {
            return Err(NO_VARIABLES);
        }
        require_len(Input::Hessian, Extent::Columns, dims.rows, dims.cols)?;

        let mut upper = ScalarOf::<Self::Hessian>::zero();
        let mut lower = ScalarOf::<Self::Hessian>::zero();
        for i in 0..dims.rows {
            let mut accumulated = ScalarOf::<Self::Hessian>::zero().widen();
            let mut row_sum = ScalarOf::<Self::Hessian>::zero();
            for j in 0..dims.cols {
                let element = hessian.get(i, j)?;
                if !element.is_finite() {
                    let fault = InputFault::new(Input::Hessian, Fault::NotFinite).at_entry(i, j);
                    return Err(SolverError::NonFiniteInput(fault));
                }
                accumulated = if element >= ScalarOf::<Self::Hessian>::zero() {
                    ScalarOf::<Self::Hessian>::wide_add(accumulated, element)
                } else {
                    ScalarOf::<Self::Hessian>::wide_sub(accumulated, element)
                };
                // The sum only grows, so a partial sum past the range means the
                // row sum is past it too.
                row_sum = within(ScalarOf::<Self::Hessian>::narrow_up(accumulated))?;
                if !row_sum.is_finite() {
                    return Err(SolverError::Overflow);
                }
                if i == j {
                    lower = OrderedScalar::max(lower, element);
                }
            }
            upper = OrderedScalar::max(upper, row_sum);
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
    /// existing callers.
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
    /// are where non-convergence then shows up, and a report's `termination()`
    /// tells them apart: [`NoProgress`](crate::TerminationReason::NoProgress)
    /// where the point stopped on a projection that was cut off,
    /// [`IterationCap`](crate::TerminationReason::IterationCap) where it was
    /// still moving. `projection_cap_hits` does not: it can be above zero
    /// either way.
    fn suggested_step_scale(&self) -> Result<ScalarOf<Self::Hessian>, SolverError>
    where
        ScalarOf<Self::Hessian>: FiniteScalar + MetricScalar + DivisibleScalar,
    {
        let upper = self.curvature_bounds()?.lambda_max_upper;
        let step = ScalarOf::<Self::Hessian>::one().checked_div(upper)?;
        if step.is_zero() {
            return Err(SolverError::NumericalDomain);
        }
        Ok(step)
    }
}

impl<P: QuadraticObjective + ?Sized> Objective for P {
    type Scalar = ScalarOf<P::Hessian>;

    /// The length of the linear term `c`.
    fn variables(&self) -> usize {
        self.linear_term().len()
    }

    fn gradient_into(
        &self,
        x: &[Self::Scalar],
        gradient: &mut [Self::Scalar],
    ) -> Result<(), SolverError> {
        self.quadratic_gradient_into(x, gradient)
    }

    fn check_convexity(
        &self,
        trusted: ValidationScope,
        scratch: &mut [Self::Scalar],
        go_on: &mut dyn FnMut() -> bool,
    ) -> Result<ValidationScope, SolverError>
    where
        Self::Scalar: FiniteScalar + MetricScalar,
    {
        convexity::check(self, trusted, scratch, go_on)
    }

    fn per_variable_steps_into(&self, steps: &mut [Self::Scalar]) -> Result<(), SolverError>
    where
        Self::Scalar: FiniteScalar + MetricScalar + DivisibleScalar,
    {
        steps::quadratic(self, steps)
    }

    fn slope_facts(
        &self,
        query: SlopeQuery<'_, Self::Scalar>,
    ) -> Result<SlopeFact<Self::Scalar>, SolverError>
    where
        Self::Scalar: MetricScalar,
    {
        slope::quadratic(self, query)
    }
}

mod sealed {
    pub trait Sealed {}
}

/// Whether a problem has inequality constraints: [`NoInequalities`] or
/// [`HasInequalities`], and no other.
pub trait InequalityKind: sealed::Sealed {}

/// A problem whose only constraints are its box.
#[derive(Debug)]
pub enum NoInequalities {}

/// A problem that also implements [`LinearInequalities`].
#[derive(Debug)]
pub enum HasInequalities {}

impl sealed::Sealed for NoInequalities {}
impl InequalityKind for NoInequalities {}
impl sealed::Sealed for HasInequalities {}
impl InequalityKind for HasInequalities {}

/// What every solve that ignores inequalities asks of
/// [`BoxBounds::Inequalities`]: implemented for [`NoInequalities`] alone.
#[diagnostic::on_unimplemented(
    message = "this problem has inequality constraints, which `solve_box` would ignore: call `solve_constrained`",
    label = "this problem has inequality constraints"
)]
pub trait BoxOnly: InequalityKind {}

impl BoxOnly for NoInequalities {}

/// Elementwise box bounds `lo ≤ x ≤ hi`, and what else a problem declares.
pub trait BoxBounds: Objective {
    /// [`NoInequalities`], or [`HasInequalities`] for a problem that implements
    /// [`LinearInequalities`].
    type Inequalities: InequalityKind;

    /// The lower bound `lo` (length `n`).
    fn lower_bounds(&self) -> &[Self::Scalar];

    /// The upper bound `hi` (length `n`).
    fn upper_bounds(&self) -> &[Self::Scalar];

    /// What else the problem must check; a solve calls it once, after its own
    /// checks and before the first iteration.
    ///
    /// By then the solve has checked the config, the sizes, that the values it
    /// reads are finite, and `lo ≤ hi`; a constrained solve also the step size
    /// and the rows of `A`. An implementation may assume those, and is for what
    /// else makes a problem unfit to solve. One exception: a cluster context
    /// that trusts finite values, or holds cached evidence for them, skips that
    /// check.
    ///
    /// # Errors
    ///
    /// What the problem refuses. The solve returns it, and `x` is untouched.
    fn validate(&self) -> Result<(), SolverError> {
        Ok(())
    }
}

/// Linear inequality constraints `A x ≤ b`.
///
/// `A` is `m × n` and `b` has length `m`. A server solve accepts `m = 0`: a
/// matrix with zero rows and an empty `b`, canonically
/// [`MatrixView`](crate::access::MatrixView) over an empty slice.
///
/// Implementing this takes [`BoxBounds::Inequalities`] being
/// [`HasInequalities`], so that rows cannot be added to a problem that
/// `solve_box` still accepts:
///
/// ```
/// use loeres::{
///     BoxBounds, HasInequalities, LinearInequalities, MatrixView, NoInequalities,
///     QuadraticObjective,
/// };
///
/// struct Program<'a> {
///     q: MatrixView<'a, f64>,
///     a: MatrixView<'a, f64>,
///     rest: &'a [f64],
/// }
///
/// impl<'a> QuadraticObjective for Program<'a> {
///     type Hessian = MatrixView<'a, f64>;
///     fn hessian(&self) -> &Self::Hessian { &self.q }
///     fn linear_term(&self) -> &[f64] { self.rest }
/// }
///
/// impl BoxBounds for Program<'_> {
///     type Inequalities = HasInequalities;
///     fn lower_bounds(&self) -> &[f64] { self.rest }
///     fn upper_bounds(&self) -> &[f64] { self.rest }
/// }
///
/// impl<'a> LinearInequalities for Program<'a> {
///     type Constraints = MatrixView<'a, f64>;
///     fn constraint_matrix(&self) -> &Self::Constraints { &self.a }
///     fn constraint_rhs(&self) -> &[f64] { self.rest }
/// }
/// ```
///
/// The same with `NoInequalities` does not compile:
///
/// ```compile_fail,E0271
/// use loeres::{
///     BoxBounds, HasInequalities, LinearInequalities, MatrixView, NoInequalities,
///     QuadraticObjective,
/// };
///
/// struct Program<'a> {
///     q: MatrixView<'a, f64>,
///     a: MatrixView<'a, f64>,
///     rest: &'a [f64],
/// }
///
/// impl<'a> QuadraticObjective for Program<'a> {
///     type Hessian = MatrixView<'a, f64>;
///     fn hessian(&self) -> &Self::Hessian { &self.q }
///     fn linear_term(&self) -> &[f64] { self.rest }
/// }
///
/// impl BoxBounds for Program<'_> {
///     type Inequalities = NoInequalities;
///     fn lower_bounds(&self) -> &[f64] { self.rest }
///     fn upper_bounds(&self) -> &[f64] { self.rest }
/// }
///
/// impl<'a> LinearInequalities for Program<'a> {
///     type Constraints = MatrixView<'a, f64>;
///     fn constraint_matrix(&self) -> &Self::Constraints { &self.a }
///     fn constraint_rhs(&self) -> &[f64] { self.rest }
/// }
/// ```
pub trait LinearInequalities: BoxBounds<Inequalities = HasInequalities> {
    /// Storage for the constraint matrix `A`.
    type Constraints: MatrixAccess<Scalar = Self::Scalar>;

    /// The constraint matrix `A` (`m × n`).
    fn constraint_matrix(&self) -> &Self::Constraints;

    /// The right-hand side `b` (length `m`).
    fn constraint_rhs(&self) -> &[Self::Scalar];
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
/// [`QuadraticObjective::curvature_bounds`] (RFC 032).
///
/// Both assume `Q` is symmetric positive semidefinite, which
/// [`QuadraticObjective::curvature_bounds`] does not check, and are meaningless
/// without it.
#[derive(Copy, Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct CurvatureBounds<S> {
    /// `U = maxᵢ Σⱼ |Qᵢⱼ|` (Gershgorin): an upper bound, `U ≥ λ_max(Q)`.
    pub lambda_max_upper: S,
    /// `L = maxᵢ Qᵢᵢ`: a lower bound, `L ≤ λ_max(Q)`.
    pub lambda_max_lower: S,
}

/// A quadratic program: a quadratic objective, box bounds, and linear
/// inequalities. What a constrained solve takes.
///
/// Implemented automatically for every [`QuadraticObjective`] that also
/// implements [`LinearInequalities`]; it is never implemented by hand.
pub trait QuadraticProgram:
    QuadraticObjective<Hessian: MatrixAccess<Scalar = <Self as Objective>::Scalar>> + LinearInequalities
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
}

impl<T> QuadraticProgram for T where
    T: QuadraticObjective
        + LinearInequalities
        + Objective<Scalar = ScalarOf<<T as QuadraticObjective>::Hessian>>
        + ?Sized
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
