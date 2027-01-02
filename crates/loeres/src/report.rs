//! What a solve reports (RFC 082 §3.4). A device returns these, and a server
//! returns the same types inside its record.
//!
//! Every report projects onto the core [`SolveReport`] through
//! [`AsCoreReport`]. Non-convergence at the iteration cap is an `Ok` report
//! whose status is [`SolveStatus::NotConverged`], never a
//! [`SolverError`](crate::SolverError).

use crate::solver::{AsCoreReport, SolveReport, SolveStatus, TerminationReason};

/// The outcome of a box solve.
///
/// After a completed iteration `x` is within the box, by an exact clamp. **With
/// none** ([`iterations_executed`](Self::iterations_executed) zero, as where a
/// deadline or a work limit stopped the solve at once), **`x` is your start**,
/// wherever you put it.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct BoxReport<S> {
    core: SolveReport,
    objective_gap_bound: Option<S>,
}

impl<S: Copy> BoxReport<S> {
    /// A bound on `f(x) − f*`, how far the objective at the returned point is
    /// above its minimum `f*`, in the objective's units; converged or not.
    ///
    /// ```text
    /// Σⱼ max(rⱼ (xⱼ − loⱼ), rⱼ (xⱼ − hiⱼ)),   r = ∇f(x)
    /// ```
    ///
    /// plus a margin for rounding, and never below zero. `None` where a value in
    /// it does not fit or is not finite.
    ///
    /// **It rests on convexity**: where that was not checked, it rests on the
    /// caller's promise. **It grows with the width of the box**, so it can be
    /// large at a good point, and it says nothing about the distance to the
    /// best point. For a custom objective it is as accurate as its gradient.
    #[inline]
    #[must_use]
    pub const fn objective_gap_bound(&self) -> Option<S> {
        self.objective_gap_bound
    }

    /// Set [`objective_gap_bound`](Self::objective_gap_bound).
    #[inline]
    #[must_use]
    pub const fn with_objective_gap_bound(mut self, objective_gap_bound: Option<S>) -> Self {
        self.objective_gap_bound = objective_gap_bound;
        self
    }
}

impl<S> BoxReport<S> {
    /// Wrap a core [`SolveReport`].
    /// [`objective_gap_bound`](Self::objective_gap_bound) starts `None`; see
    /// [`with_objective_gap_bound`](Self::with_objective_gap_bound).
    #[inline]
    #[must_use]
    pub const fn new(core: SolveReport) -> Self {
        Self {
            core,
            objective_gap_bound: None,
        }
    }

    /// The wrapped core report.
    #[inline]
    #[must_use]
    pub const fn core(&self) -> SolveReport {
        self.core
    }

    /// The solve status.
    #[inline]
    #[must_use]
    pub const fn status(&self) -> SolveStatus {
        self.core.status()
    }

    /// The number of iterations actually executed.
    #[inline]
    #[must_use]
    pub const fn iterations_executed(&self) -> u32 {
        self.core.iterations_executed()
    }

    /// Why the bounded loop stopped.
    #[inline]
    #[must_use]
    pub const fn termination(&self) -> TerminationReason {
        self.core.termination()
    }
}

impl<S> AsCoreReport for BoxReport<S> {
    #[inline]
    fn as_core_report(&self) -> SolveReport {
        self.core
    }
}

/// The outcome of a constrained solve: the core [`SolveReport`], and the fields
/// RFC 027 §11.3 requires so that no solve claims a feasibility it did not
/// verify.
///
/// After a completed iteration the box holds exactly, since the box step is an
/// exact clamp and the last operation of a completed sweep. **With none**
/// ([`iterations_executed`](Self::iterations_executed) zero, after a proof of
/// `infeasible` or at a deadline or a work limit), **`x` is your start**, which
/// need not be within the box.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct ConstrainedReport<S> {
    core: SolveReport,
    projection_cap_hits: u32,
    max_constraint_violation: S,
    objective_gap_bound: Option<S>,
}

impl<S: Copy> ConstrainedReport<S> {
    /// Wrap a core [`SolveReport`] with the constrained fields.
    /// [`objective_gap_bound`](Self::objective_gap_bound) starts `None`; see
    /// [`with_objective_gap_bound`](Self::with_objective_gap_bound).
    #[inline]
    #[must_use]
    pub const fn new(
        core: SolveReport,
        projection_cap_hits: u32,
        max_constraint_violation: S,
    ) -> Self {
        Self {
            core,
            projection_cap_hits,
            max_constraint_violation,
            objective_gap_bound: None,
        }
    }

    /// A bound on `f(x) − f*`, how far the objective at the returned point is
    /// above its minimum `f*` over the feasible set, in the objective's units;
    /// converged or not.
    ///
    /// ```text
    /// Σⱼ max(rⱼ (xⱼ − loⱼ), rⱼ (xⱼ − hiⱼ)) + Σᵢ λᵢ (bᵢ − aᵢᵀx),
    /// r = ∇f(x) + Aᵀλ,   λ ≥ 0 the rows' prices
    /// ```
    ///
    /// plus a margin for rounding, and never below zero. `None` where the status
    /// is [`SolveStatus::Infeasible`], where a row is broken by more than
    /// `projection_tolerance`, or where a value in it does not fit or is not
    /// finite. At a point that breaks a row by less, `f(x)`
    /// can be below `f*`; the bound is still on `f(x) − f*`.
    ///
    /// **It rests on convexity**: where that was not checked, it rests on the
    /// caller's promise. **It grows with the width of the box**, so it can be
    /// large at a good point, and it says nothing about the distance to the
    /// best point. For a custom objective it is as accurate as its gradient.
    #[inline]
    #[must_use]
    pub const fn objective_gap_bound(&self) -> Option<S> {
        self.objective_gap_bound
    }

    /// Set [`objective_gap_bound`](Self::objective_gap_bound).
    #[inline]
    #[must_use]
    pub const fn with_objective_gap_bound(mut self, objective_gap_bound: Option<S>) -> Self {
        self.objective_gap_bound = objective_gap_bound;
        self
    }

    /// `max(0, maxᵢ(aᵢᵀx − bᵢ))` at the returned iterate, as computed (zero
    /// when there are no inequalities). It says nothing of the box, which holds
    /// exactly after a completed iteration and need not with none, where `x` is
    /// your start and this is its violation. Positive means the returned point is only
    /// feasible-approximate. Zero means every linear inequality computes as met:
    /// over `f32` and `f64` the sum is rounded to nearest, which can hide a
    /// violation that is small beside a row's terms. After
    /// [`SolveStatus::Infeasible`] it is that of the last completed iterate,
    /// which is no solution.
    #[inline]
    #[must_use]
    pub const fn max_constraint_violation(&self) -> S {
        self.max_constraint_violation
    }
}

impl<S> ConstrainedReport<S> {
    /// The wrapped core report.
    #[inline]
    #[must_use]
    pub const fn core(&self) -> SolveReport {
        self.core
    }

    /// The solve status.
    #[inline]
    #[must_use]
    pub const fn status(&self) -> SolveStatus {
        self.core.status()
    }

    /// The number of outer iterations actually executed.
    #[inline]
    #[must_use]
    pub const fn iterations_executed(&self) -> u32 {
        self.core.iterations_executed()
    }

    /// Why the bounded loop stopped.
    #[inline]
    #[must_use]
    pub const fn termination(&self) -> TerminationReason {
        self.core.termination()
    }

    /// How many outer iterations' projection hit `projection_max_sweeps`
    /// without converging. Zero does not by itself prove every projection was
    /// exact — the cap could sit exactly at the convergence point — but a
    /// non-zero count is honest evidence the projection was inexact at least
    /// once.
    ///
    /// It counts over every outer iteration, so it does not by itself say why a
    /// report is `NotConverged`; [`termination`](Self::termination) does.
    ///
    /// - [`NoProgress`](TerminationReason::NoProgress): the iterate stopped
    ///   moving without passing. Where its last projection was cut off the count
    ///   is above zero, and the set may be empty, or `projection_max_sweeps` too
    ///   low for it. With a count of zero, `tolerance` may be finer than the
    ///   arithmetic resolves, or the step too small.
    /// - [`InfeasibilityProved`](TerminationReason::InfeasibilityProved): a
    ///   projection that ended in a proof did not complete its iteration, and is
    ///   not counted under `EarlyExitAllowed`.
    /// - [`TimeLimit`](TerminationReason::TimeLimit) and
    ///   [`WorkLimit`](TerminationReason::WorkLimit): a projection cut short by
    ///   the limit did not complete its iteration, and is not counted.
    /// - [`IterationCap`](TerminationReason::IterationCap): the iterate was
    ///   still moving when `max_iterations` ran out. With a count of zero no
    ///   projection was cut off. With a count above zero some were, and the
    ///   count does not say whether that is what kept it from converging.
    #[inline]
    #[must_use]
    pub const fn projection_cap_hits(&self) -> u32 {
        self.projection_cap_hits
    }
}

impl<S> AsCoreReport for ConstrainedReport<S> {
    #[inline]
    fn as_core_report(&self) -> SolveReport {
        self.core
    }
}

#[cfg(test)]
mod tests;
