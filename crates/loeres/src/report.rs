//! What a solve reports (RFC 082 §3.4). A device returns these, and a server
//! returns the same types inside its record.
//!
//! Every report projects onto the core [`SolveReport`] through
//! [`AsCoreReport`]. Non-convergence at the iteration cap is an `Ok` report
//! whose status is [`SolveStatus::NotConverged`], never a
//! [`SolverError`](crate::SolverError).

use crate::solver::{AsCoreReport, SolveReport, SolveStatus, TerminationReason};

/// The outcome of a box solve.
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
/// verify. The box always holds exactly, since the box step is an exact clamp
/// and the last operation of a completed sweep.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct ConstrainedReport<S> {
    core: SolveReport,
    projection_cap_hits: u32,
    max_constraint_violation: S,
    infeasibility_evidence: bool,
    objective_gap_bound: Option<S>,
}

impl<S: Copy> ConstrainedReport<S> {
    /// Wrap a core [`SolveReport`] with the constrained fields.
    /// `infeasibility_evidence` starts `false`; see
    /// [`with_infeasibility_evidence`](Self::with_infeasibility_evidence).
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
            infeasibility_evidence: false,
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
    /// plus a margin for rounding, and never below zero. `None` where a row is
    /// broken by more than `projection_tolerance`, or where a value in it does
    /// not fit or is not finite. At a point that breaks a row by less, `f(x)`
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

    /// Set [`infeasibility_evidence`](Self::infeasibility_evidence).
    #[inline]
    #[must_use]
    pub const fn with_infeasibility_evidence(mut self, infeasibility_evidence: bool) -> Self {
        self.infeasibility_evidence = infeasibility_evidence;
        self
    }

    /// `max(0, maxᵢ(aᵢᵀx − bᵢ))` at the returned iterate, as computed (zero
    /// when there are no inequalities); the box always holds exactly, by
    /// construction. Positive means the returned point is only
    /// feasible-approximate. Zero means every linear inequality computes as met:
    /// over `f32` and `f64` the sum is rounded to nearest, which can hide a
    /// violation that is small beside a row's terms.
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
    ///   moving and its last projection was cut off, so the count is not zero.
    ///   The set may be empty, or `projection_max_sweeps` too low for it.
    /// - [`IterationCap`](TerminationReason::IterationCap): the iterate was
    ///   still moving when `max_iterations` ran out. With a count of zero no
    ///   projection was cut off. With a count above zero some were, and the
    ///   count does not say whether that is what kept it from converging.
    #[inline]
    #[must_use]
    pub const fn projection_cap_hits(&self) -> u32 {
        self.projection_cap_hits
    }

    /// A **heuristic observation** that the polyhedron may be empty (RFC 034
    /// Amendment 2); not a status and not a proof, and never for control flow.
    /// Set only at an outer step
    /// within `tolerance` whose final projection hit `projection_max_sweeps`,
    /// when the cap was at least 64 sweeps, `max|λ|` at the final sweep was at
    /// least 1.9 times its value at the midpoint sweep, the terminal violation
    /// was not shrinking between the two, and the violation exceeds
    /// `projection_tolerance`. It is never set on a report whose termination is
    /// not [`NoProgress`](TerminationReason::NoProgress).
    ///
    /// It is wrong in **both** directions. It misses most weakly infeasible
    /// systems (on random infeasible polytopes it is set for 15% to 45% of
    /// them, depending on the cap, and for about 86% of the strongly infeasible
    /// ones at a cap of 3000), and it can be set on a *feasible* problem whose
    /// projection would need far more than the cap to converge (about `3e-5` of
    /// random feasible near-(anti)parallel trials, `2e-4` of thin slivers). No
    /// signal computed inside the cap separates a feasible wedge that needs
    /// `10^7` sweeps from an infeasible system.
    #[inline]
    #[must_use]
    pub const fn infeasibility_evidence(&self) -> bool {
        self.infeasibility_evidence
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
