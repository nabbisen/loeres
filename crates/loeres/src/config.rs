//! What a solve is asked to do (RFC 082 §3.3). Both execution crates take these
//! types, so a solve is configured the same way on a device and on a server.
//!
//! What only one side has is not here: a device's timing mode and a server's
//! execution context are arguments of its solve.

use crate::error::{Fault, Input, InputFault, SolverError};
use crate::scalar::{FiniteScalar, OrderedScalar};

/// The step of a projected gradient solve: how far it moves against the
/// gradient, before it projects.
///
/// `#[non_exhaustive]`: a later release adds other ways to step.
#[non_exhaustive]
#[derive(Copy, Clone, Debug, Eq, PartialEq)]
pub enum Step<S> {
    /// The same step `α` for every variable and every iteration: finite and
    /// greater than zero.
    ///
    /// For a quadratic,
    /// [`suggested_step_scale`](crate::QuadraticObjective::suggested_step_scale)
    /// offers one; nothing calls it on the caller's behalf.
    Uniform(S),
    /// A step for each variable, computed from the problem before the first
    /// iteration, and with rows a projection weighted by the same steps
    /// (RFC 081 §6). The objective gives the steps
    /// ([`Objective::per_variable_steps_into`](crate::Objective::per_variable_steps_into));
    /// every quadratic does.
    ///
    /// **It is for variables written in different units**, where one step for
    /// all has to suit the stiffest and hardly moves the rest. It is not better
    /// in general, and `converged` is the same test with either step.
    ///
    /// # Limits
    ///
    /// - A variable without curvature takes a step from the width of its box,
    ///   its cost and the rows it is in.
    /// - With constraints, a variable with a little curvature, beside variables
    ///   with much more, can keep the solve from converging: give it none, or
    ///   use [`Uniform`](Step::Uniform).
    /// - Over `Q32<16>` it helps where units differ and can do much worse than
    ///   one step elsewhere: on problems that minimise a largest value, none of
    ///   20 solved against 19 or 20.
    /// - Over fixed point a row is met only to about `Σⱼ aᵢⱼ² dⱼ` steps of the
    ///   type, so give a `projection_tolerance` at least that large.
    /// - Over fixed point a step is never above the rule's, and where many
    ///   variables are weakly coupled it is smaller: safe, and slower.
    /// - **`infeasible` is proved less often near the tolerance, and after more
    ///   sweeps** than with one step. On systems of 4 variables with no solution
    ///   by a small margin, within 16,384 sweeps: over `f64`, empty by `1e-8`,
    ///   8 of 60 were proved against 15; over `f32`, empty by `1e-4`, 3 of 100
    ///   against 11; over `Q32<16>`, two opposite rows `1e-2` apart, 53 of 60
    ///   against 60. The median proof took up to 8,192 sweeps, against 64 to
    ///   128. What is not proved reads `NotConverged`.
    /// - **On a device the two timing modes can disagree between `Converged` and
    ///   `NotConverged`,** mostly over fixed point: constant iteration tests only
    ///   the last point, and that point can move after early exit would have
    ///   stopped. Neither answer is wrong. In one test over `Q32<16>`, of 8
    ///   variables in units `1e2` apart with tolerances of 16 steps of the type,
    ///   10 of 30 problems converged with early exit and not with constant
    ///   iteration; with one step none differed. A larger `projection_tolerance`
    ///   leaves fewer.
    /// - It is not a method for linear programs.
    PerVariable,
}

/// The default `max_iterations` of [`BoxConfig`] and [`ConstrainedConfig`].
const MAX_ITERATIONS: u32 = 5_000;
/// The default `projection_max_sweeps` of [`ConstrainedConfig`].
const PROJECTION_MAX_SWEEPS: u32 = 100_000;

/// The configuration of a box solve.
///
/// Build it with [`new`](Self::new) and change the public fields.
#[non_exhaustive]
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct BoxConfig<S> {
    /// The step.
    pub step: Step<S>,
    /// Maximum iterations (`> 0`).
    pub max_iterations: u32,
    /// A solve is `Converged` when each variable is within this of its best
    /// value, the others held. Finite and not negative.
    ///
    /// It is **not** a bound on the distance to the minimizer or on the
    /// objective gap. A smaller value is a stricter test, and still no bound:
    /// see [`SolveStatus::Converged`](crate::SolveStatus::Converged).
    ///
    /// It is also what counts as a small step: a custom objective is tested
    /// once a step moves no coordinate by more than this.
    pub tolerance: S,
    /// Where set, a solve is `Converged` only if it also has a bound on
    /// `f(x) − f*` within this, `f*` being the minimum: see
    /// [`BoxReport::objective_gap_bound`](crate::BoxReport::objective_gap_bound).
    /// It is in the objective's units. Finite and not negative; `None` by
    /// default.
    ///
    /// The bound grows with the width of the box, and what rounding adds to it
    /// sets a floor: a value below that floor is never met.
    pub max_objective_gap: Option<S>,
}

impl<S> BoxConfig<S> {
    /// A configuration with `max_iterations = 5_000`.
    ///
    /// A tolerance has no default: what is reachable depends on the number type
    /// and on the units of the problem.
    #[inline]
    #[must_use]
    pub const fn new(step: Step<S>, tolerance: S) -> Self {
        Self {
            step,
            max_iterations: MAX_ITERATIONS,
            tolerance,
            max_objective_gap: None,
        }
    }
}

impl<S: FiniteScalar + OrderedScalar> BoxConfig<S> {
    /// Check the fields, in this order: `max_iterations`, `tolerance`,
    /// `max_objective_gap`, `step`. A solve calls this first.
    ///
    /// # Errors
    ///
    /// [`SolverError::InvalidInput`] for `max_iterations == 0`, a negative
    /// `tolerance` or `max_objective_gap`, or a step that is not greater than
    /// zero; [`SolverError::NonFiniteInput`] for any of these that is not
    /// finite. Each names its input.
    pub fn validate(&self) -> Result<(), SolverError> {
        positive(Input::MaxIterations, self.max_iterations)?;
        tolerance(Input::Tolerance, self.tolerance)?;
        gap(self.max_objective_gap)?;
        step(self.step)
    }
}

/// The configuration of a constrained solve: an outer loop of gradient steps,
/// and in each a projection onto the box and the inequalities, by sweeps.
///
/// Build it with [`new`](Self::new) and change the public fields.
#[non_exhaustive]
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct ConstrainedConfig<S> {
    /// The step.
    pub step: Step<S>,
    /// Maximum outer gradient iterations (`> 0`).
    pub max_iterations: u32,
    /// A solve is `Converged` when each variable is within this of its best
    /// value, the others held, with the rows at their limits priced into the
    /// test. Finite and not negative.
    ///
    /// It is **not** a bound on the distance to the minimizer or on the
    /// objective gap. A smaller value is a stricter test, and still no bound:
    /// see [`SolveStatus::Converged`](crate::SolveStatus::Converged).
    ///
    /// It also decides how close to its limit a row counts as at it, and what
    /// counts as a small outer step (gradient move plus projection).
    pub tolerance: S,
    /// Maximum projection sweeps per outer iteration (`> 0`).
    ///
    /// **The cap must suit `projection_tolerance`.** The projection converges
    /// linearly at a rate set by the angles between constraint normals, so tight
    /// tolerances need far more sweeps than loose ones (roughly 2700 at `1e-12`
    /// on the review-054 polytope). A cap that is too small is not an error, it
    /// is reported as `projection_cap_hits > 0`. The violation of a cut-off
    /// projection can still be `0`.
    ///
    /// A device solve with `TimingMode::ConstantIteration` runs every sweep of
    /// every iteration, so there the two caps together set how long it takes.
    pub projection_max_sweeps: u32,
    /// Inner convergence tolerance, finite and not negative: how far a
    /// constraint may be broken, and how far short of its limit one that the
    /// projection holds may stop. A projection is converged only when, in one
    /// sweep, the iterate's change, the multipliers' change and the terminal
    /// constraint violation are all within it (RFC 027 §0.3.3), and every row
    /// with a multiplier is that near its limit, or as near as rounding
    /// explains. A point reads `Converged` only if its violation is within it
    /// too, and a solve reads `Infeasible` only with weights that prove no point
    /// within the bounds breaks every row by no more than it (RFC 081 §5).
    ///
    /// A sweep that changes neither the iterate nor a multiplier is not asked
    /// how near the rows with a multiplier are, since every later sweep would
    /// repeat it.
    ///
    /// A correction too small to change a value is lost: over fixed point one
    /// smaller than a step, over floating point one small beside a large
    /// multiplier. A row the projection holds can then be left further short of
    /// its limit than `projection_tolerance`. A broken row can likewise stay
    /// broken by more than it, and the projection run to its cap.
    ///
    /// It is absolute, in the units of the rows, where `tolerance` is in the
    /// units of the variables: for values near `1e4` or more, raise both. Rows
    /// close to parallel, within about 1%, are slow to project and mostly end
    /// without converging. Nothing else is checked against it: it is no bound on
    /// the distance to the exact projection, or to the minimizer.
    pub projection_tolerance: S,
    /// Where set, a solve is `Converged` only if it also has a bound on
    /// `f(x) − f*` within this, `f*` being the minimum: see
    /// [`ConstrainedReport::objective_gap_bound`](crate::ConstrainedReport::objective_gap_bound).
    /// It is in the objective's units. Finite and not negative; `None` by
    /// default.
    ///
    /// The bound grows with the width of the box and the rows' prices, and what
    /// rounding adds to it sets a floor: a value below that floor is never met.
    pub max_objective_gap: Option<S>,
}

impl<S> ConstrainedConfig<S> {
    /// A configuration with `max_iterations = 5_000` and
    /// `projection_max_sweeps = 100_000`.
    ///
    /// Neither tolerance has a default: what is reachable depends on the number
    /// type and on the units, and the two differ, because one is how far a
    /// variable moves and the other how far a constraint is broken.
    #[inline]
    #[must_use]
    pub const fn new(step: Step<S>, tolerance: S, projection_tolerance: S) -> Self {
        Self {
            step,
            max_iterations: MAX_ITERATIONS,
            tolerance,
            projection_max_sweeps: PROJECTION_MAX_SWEEPS,
            projection_tolerance,
            max_objective_gap: None,
        }
    }
}

impl<S: FiniteScalar + OrderedScalar> ConstrainedConfig<S> {
    /// Check the fields, in this order: `max_iterations`,
    /// `projection_max_sweeps`, `tolerance`, `projection_tolerance`,
    /// `max_objective_gap`, `step`. A solve calls this first.
    ///
    /// # Errors
    ///
    /// [`SolverError::InvalidInput`] for a cap of zero, a negative tolerance or
    /// `max_objective_gap`, or a step that is not greater than zero;
    /// [`SolverError::NonFiniteInput`] for any of these that is not finite. Each
    /// names its input.
    pub fn validate(&self) -> Result<(), SolverError> {
        positive(Input::MaxIterations, self.max_iterations)?;
        positive(Input::ProjectionMaxSweeps, self.projection_max_sweeps)?;
        tolerance(Input::Tolerance, self.tolerance)?;
        tolerance(Input::ProjectionTolerance, self.projection_tolerance)?;
        gap(self.max_objective_gap)?;
        step(self.step)
    }
}

fn invalid(input: Input, fault: Fault) -> SolverError {
    SolverError::InvalidInput(InputFault::new(input, fault))
}

fn not_finite(input: Input) -> SolverError {
    SolverError::NonFiniteInput(InputFault::new(input, Fault::NotFinite))
}

fn positive(input: Input, cap: u32) -> Result<(), SolverError> {
    if cap == 0 {
        return Err(invalid(input, Fault::NotPositive));
    }
    Ok(())
}

/// `max_objective_gap`, where set, is held to the rule of the tolerances.
fn gap<S: FiniteScalar + OrderedScalar>(value: Option<S>) -> Result<(), SolverError> {
    value.map_or(Ok(()), |value| tolerance(Input::MaxObjectiveGap, value))
}

/// The one rule for every tolerance: finite and not negative.
fn tolerance<S: FiniteScalar + OrderedScalar>(input: Input, value: S) -> Result<(), SolverError> {
    if !value.is_finite() {
        return Err(not_finite(input));
    }
    if value < S::zero() {
        return Err(invalid(input, Fault::Negative));
    }
    Ok(())
}

fn step<S: FiniteScalar + OrderedScalar>(step: Step<S>) -> Result<(), SolverError> {
    // A step per variable has no value to check here.
    let Step::Uniform(value) = step else {
        return Ok(());
    };
    if !value.is_finite() {
        return Err(not_finite(Input::Step));
    }
    if value <= S::zero() {
        return Err(invalid(Input::Step, Fault::NotPositive));
    }
    Ok(())
}

#[cfg(test)]
mod tests;
