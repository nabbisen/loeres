//! Solver outcome and status taxonomy for `loeres` (RFC 014).
//!
//! This module owns the single shared vocabulary for solver outcomes, so device
//! and cluster crates do not each grow a parallel taxonomy. Its central rule is
//! a clean status/error split:
//!
//! > **Status** is expected, bounded solver progress and is returned in `Ok`.
//! > **Error** ([`crate::error::SolverError`]) is a boundary-validation
//! > rejection or fail-safe condition and is returned in `Err`. The same
//! > condition is never representable as both.
//!
//! The headline consequence: **non-convergence at the iteration cap is a
//! status, not an error** — `Ok(`[`SolveReport::not_converged_cap`]`)`, never
//! an `Err`. Every type here is `Copy` plain data: no `std`, no `alloc`, no
//! scalar generic, no allocation.

/// Did the solver meet its convergence criterion? Returned (inside a
/// [`SolveReport`]) in `Ok` — both variants are expected, bounded outcomes.
#[repr(u8)]
#[non_exhaustive]
#[derive(Copy, Clone, Debug, Eq, PartialEq)]
pub enum SolveStatus {
    /// The convergence criterion was satisfied within the iteration cap.
    ///
    /// For the projected first-order kernels the criterion is a test of the
    /// returned point, not of the last step (RFC 081 §3): every variable is
    /// within `tolerance` of its best value, the others held. A constrained
    /// kernel also requires every row within `projection_tolerance`, and prices
    /// the rows at their limit into the test. Where the configuration sets
    /// `max_objective_gap`, the report's bound must also be within it. Each
    /// solve function says exactly what it tests.
    ///
    /// **This is no bound on the distance to the minimizer, nor on the objective
    /// gap.** With `Q = [[1, k], [k, 1]]`, `k = 0.999999999999`,
    /// `c = (-3e-12, 3e-12)`, a box of `±5`, a start of `(0, 0)`, a step of
    /// `0.5` and a tolerance of `1e-8`, a solve is `Converged` after one
    /// iteration beside `(0, 0)`. The minimizer is `(3, -3)`. A smaller
    /// tolerance is a stricter test, and still no bound.
    Converged,
    /// The solver terminated without meeting the convergence criterion. Bounded,
    /// expected progress information — never an error.
    NotConverged,
    /// No point within the bounds meets every row within
    /// `projection_tolerance`, and the workspace holds the weights that prove it
    /// (RFC 081 §5). Only a constrained solve reports it: a box is never empty.
    Infeasible,
}

impl SolveStatus {
    /// `true` iff this status is [`SolveStatus::Converged`].
    #[inline]
    #[must_use]
    pub const fn is_converged(self) -> bool {
        matches!(self, SolveStatus::Converged)
    }
}

/// Why did the bounded loop stop? Orthogonal to [`SolveStatus`] in concept but
/// constrained in combination (see [`SolveReport`]).
#[repr(u8)]
#[non_exhaustive]
#[derive(Copy, Clone, Debug, Eq, PartialEq)]
pub enum TerminationReason {
    /// Stopped because the convergence criterion was met (early-exit mode).
    ConvergenceCriterion,
    /// Stopped because the configured iteration cap was reached.
    IterationCap,
    /// Stopped early because the solver detected no usable progress.
    NoProgress,
    /// The projection's weights proved the problem infeasible. Under
    /// `ConstantIteration` the solve ran its full length all the same.
    InfeasibilityProved,
    /// The deadline a caller gave passed, and the solve stopped where it was
    /// (RFC 083). Only a cluster solve is given one.
    TimeLimit,
    /// The work a caller allowed was done, and the solve stopped where it was
    /// (RFC 083). Only a cluster solve is given a limit.
    WorkLimit,
}

/// How many steps ran, and why the loop stopped. Any `(u32, TerminationReason)`
/// pair is individually well-formed, so this carries a public constructor.
#[repr(C)]
#[derive(Copy, Clone, Debug, Eq, PartialEq)]
pub struct IterationReport {
    iterations_executed: u32,
    termination: TerminationReason,
}

impl IterationReport {
    /// Construct a report from a completed-step count and a termination reason.
    #[inline]
    #[must_use]
    pub const fn new(iterations_executed: u32, termination: TerminationReason) -> Self {
        Self {
            iterations_executed,
            termination,
        }
    }

    /// Number of completed solver-step calls.
    #[inline]
    #[must_use]
    pub const fn iterations_executed(&self) -> u32 {
        self.iterations_executed
    }

    /// Why the bounded loop stopped.
    #[inline]
    #[must_use]
    pub const fn termination(&self) -> TerminationReason {
        self.termination
    }
}

/// Scalar-agnostic terminal report for a bounded solve. Carries no objective,
/// residual, or solution value — those travel in caller-owned workspace or a
/// separate typed output, keeping this a single small `Copy` type of uniform
/// size across every solver.
///
/// Fields are private; construct only through the named constructors, which
/// admit exactly the valid `(SolveStatus, TerminationReason)` combinations
/// (RFC 014 §3.3). `Converged + NoProgress` and `NotConverged +
/// ConvergenceCriterion` are unconstructable by design, and `Infeasible` and
/// `InfeasibilityProved` come only together.
#[repr(C)]
#[derive(Copy, Clone, Debug, Eq, PartialEq)]
pub struct SolveReport {
    status: SolveStatus,
    iteration: IterationReport,
}

impl SolveReport {
    /// Converged and stopped as soon as the criterion was met (early-exit).
    #[inline]
    #[must_use]
    pub const fn converged_early(iterations_executed: u32) -> Self {
        Self {
            status: SolveStatus::Converged,
            iteration: IterationReport::new(
                iterations_executed,
                TerminationReason::ConvergenceCriterion,
            ),
        }
    }

    /// Converged, but ran to the configured cap (constant-iteration mode).
    #[inline]
    #[must_use]
    pub const fn converged_at_cap(iterations_executed: u32) -> Self {
        Self {
            status: SolveStatus::Converged,
            iteration: IterationReport::new(iterations_executed, TerminationReason::IterationCap),
        }
    }

    /// Did not converge; the iteration cap was reached.
    #[inline]
    #[must_use]
    pub const fn not_converged_cap(iterations_executed: u32) -> Self {
        Self {
            status: SolveStatus::NotConverged,
            iteration: IterationReport::new(iterations_executed, TerminationReason::IterationCap),
        }
    }

    /// Did not converge; stopped early on no usable progress.
    #[inline]
    #[must_use]
    pub const fn not_converged_stalled(iterations_executed: u32) -> Self {
        Self {
            status: SolveStatus::NotConverged,
            iteration: IterationReport::new(iterations_executed, TerminationReason::NoProgress),
        }
    }

    /// Did not converge; stopped at a deadline (RFC 083). `iterations_executed`
    /// counts the completed iterations, so it can be zero.
    #[inline]
    #[must_use]
    pub const fn not_converged_time_limit(iterations_executed: u32) -> Self {
        Self {
            status: SolveStatus::NotConverged,
            iteration: IterationReport::new(iterations_executed, TerminationReason::TimeLimit),
        }
    }

    /// Did not converge; stopped at a work limit (RFC 083).
    /// `iterations_executed` counts the completed iterations, so it can be zero.
    #[inline]
    #[must_use]
    pub const fn not_converged_work_limit(iterations_executed: u32) -> Self {
        Self {
            status: SolveStatus::NotConverged,
            iteration: IterationReport::new(iterations_executed, TerminationReason::WorkLimit),
        }
    }

    /// Proved infeasible (RFC 081 §5). `iterations_executed` counts the
    /// completed iterations, so it can be zero.
    #[inline]
    #[must_use]
    pub const fn infeasible(iterations_executed: u32) -> Self {
        Self {
            status: SolveStatus::Infeasible,
            iteration: IterationReport::new(
                iterations_executed,
                TerminationReason::InfeasibilityProved,
            ),
        }
    }

    /// Did the solver meet its convergence criterion?
    #[inline]
    #[must_use]
    pub const fn status(&self) -> SolveStatus {
        self.status
    }

    /// The iteration count and termination reason.
    #[inline]
    #[must_use]
    pub const fn iteration(&self) -> IterationReport {
        self.iteration
    }

    /// Number of completed solver-step calls.
    #[inline]
    #[must_use]
    pub const fn iterations_executed(&self) -> u32 {
        self.iteration.iterations_executed
    }

    /// Why the bounded loop stopped.
    #[inline]
    #[must_use]
    pub const fn termination(&self) -> TerminationReason {
        self.iteration.termination
    }
}

/// Projection from a crate-specific report onto the core [`SolveReport`].
///
/// Device and cluster crates may define richer report types (timing, telemetry,
/// optional diagnostics), but every such type must project losslessly onto the
/// core status/termination, so no execution crate can expose a terminal status
/// outside this taxonomy. This is a static-dispatch trait: `dyn AsCoreReport`
/// must not appear in edge-facing public signatures (enforced by RFC 010's
/// `check-public-api`).
pub trait AsCoreReport {
    /// Project this report onto the canonical core report.
    fn as_core_report(&self) -> SolveReport;

    /// The core convergence status of this report.
    #[inline]
    fn core_status(&self) -> SolveStatus {
        self.as_core_report().status()
    }
}

// RFC 014 §4.1: data-free enums are one byte under `#[repr(u8)]`; the reports
// stay within the same 16-byte ceiling used for `SolverError`.
const _: () = {
    assert!(core::mem::size_of::<SolveStatus>() <= 2);
    assert!(core::mem::size_of::<TerminationReason>() <= 2);
    assert!(core::mem::size_of::<IterationReport>() <= 12);
    assert!(core::mem::size_of::<SolveReport>() <= 16);
};

#[cfg(test)]
mod tests;
