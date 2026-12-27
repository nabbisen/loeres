//! What a solve reports (RFC 082 §3.4). A device returns these, and a server
//! returns the same types inside its record.
//!
//! Every report projects onto the core [`SolveReport`] through
//! [`AsCoreReport`]. Non-convergence at the iteration cap is an `Ok` report
//! whose status is [`SolveStatus::NotConverged`], never a
//! [`SolverError`](crate::SolverError).

use core::marker::PhantomData;

use crate::solver::{AsCoreReport, SolveReport, SolveStatus, TerminationReason};

/// The outcome of a box solve.
#[derive(Copy, Clone, Debug, Eq, PartialEq)]
pub struct BoxReport<S> {
    core: SolveReport,
    scalar: PhantomData<S>,
}

impl<S> BoxReport<S> {
    /// Wrap a core [`SolveReport`].
    #[inline]
    #[must_use]
    pub const fn new(core: SolveReport) -> Self {
        Self {
            core,
            scalar: PhantomData,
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
        }
    }

    /// Set [`infeasibility_evidence`](Self::infeasibility_evidence).
    #[inline]
    #[must_use]
    pub const fn with_infeasibility_evidence(mut self, infeasibility_evidence: bool) -> Self {
        self.infeasibility_evidence = infeasibility_evidence;
        self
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
    #[inline]
    #[must_use]
    pub const fn projection_cap_hits(&self) -> u32 {
        self.projection_cap_hits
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

    /// A **heuristic observation** that the polyhedron may be empty (RFC 034
    /// Amendment 2); not a status and not a proof. Set only at an outer step
    /// within `tolerance` whose final projection hit `projection_max_sweeps`,
    /// when the cap was at least 64 sweeps, `max|λ|` at the final sweep was at
    /// least 1.9 times its value at the midpoint sweep, the terminal violation
    /// was not shrinking between the two, and the violation exceeds
    /// `projection_tolerance`.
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

impl<S: Copy> AsCoreReport for ConstrainedReport<S> {
    #[inline]
    fn as_core_report(&self) -> SolveReport {
        self.core
    }
}

#[cfg(test)]
mod tests;
