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
    /// The solve meets its criterion when one step moves no coordinate by more
    /// than this. Finite and not negative.
    ///
    /// It bounds how far the point moved in the last step, **not** the distance
    /// to the minimizer or the objective gap. A smaller value is a stricter
    /// test, and still no bound: see
    /// [`SolveStatus::Converged`](crate::SolveStatus::Converged). Zero asks that
    /// no coordinate moved at all.
    pub tolerance: S,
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
        }
    }
}

impl<S: FiniteScalar + OrderedScalar> BoxConfig<S> {
    /// Check the fields, in this order: `max_iterations`, `tolerance`, `step`.
    /// A solve calls this first.
    ///
    /// # Errors
    ///
    /// [`SolverError::InvalidInput`] for `max_iterations == 0`, a negative
    /// `tolerance`, or a step that is not greater than zero;
    /// [`SolverError::NonFiniteInput`] for a `tolerance` or a step that is not
    /// finite. Each names its input.
    pub fn validate(&self) -> Result<(), SolverError> {
        positive(Input::MaxIterations, self.max_iterations)?;
        tolerance(Input::Tolerance, self.tolerance)?;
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
    /// The outer criterion is met when one whole outer step (gradient move plus
    /// projection) moves no coordinate by more than this. Finite and not
    /// negative.
    ///
    /// It bounds how far the point moved in the last step, **not** the distance
    /// to the minimizer or the objective gap. A smaller value is a stricter
    /// test, and still no bound: see
    /// [`SolveStatus::Converged`](crate::SolveStatus::Converged).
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
    /// Inner convergence tolerance, finite and not negative: a projection is
    /// converged only when, in one sweep, the iterate's change, the
    /// multipliers' change and the terminal constraint violation are all within
    /// it (RFC 027 §0.3.3): a dual method may not be stopped on the primal
    /// iterate alone. An outer step within `tolerance` reads `Converged` only if
    /// the violation is within it too, and `infeasibility_evidence` is set only
    /// if it is not.
    ///
    /// It is in the units of the constraints, where `tolerance` is in the units
    /// of the variables. Nothing else is checked against it: it is no bound on
    /// the distance to the exact projection, or to the minimizer.
    pub projection_tolerance: S,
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
        }
    }
}

impl<S: FiniteScalar + OrderedScalar> ConstrainedConfig<S> {
    /// Check the fields, in this order: `max_iterations`,
    /// `projection_max_sweeps`, `tolerance`, `projection_tolerance`, `step`. A
    /// solve calls this first.
    ///
    /// # Errors
    ///
    /// [`SolverError::InvalidInput`] for a cap of zero, a negative tolerance, or
    /// a step that is not greater than zero;
    /// [`SolverError::NonFiniteInput`] for a tolerance or a step that is not
    /// finite. Each names its input.
    pub fn validate(&self) -> Result<(), SolverError> {
        positive(Input::MaxIterations, self.max_iterations)?;
        positive(Input::ProjectionMaxSweeps, self.projection_max_sweeps)?;
        tolerance(Input::Tolerance, self.tolerance)?;
        tolerance(Input::ProjectionTolerance, self.projection_tolerance)?;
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
    let Step::Uniform(value) = step;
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
