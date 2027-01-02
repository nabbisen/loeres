//! Per-item batch outcome contract (RFC 008 §3.2).
//!
//! One ill-conditioned model must never fail the whole batch: every item
//! carries its own structured outcome. The status/error split is preserved —
//! a bounded-terminus non-convergence is a *finished* item carrying
//! [`SolveStatus::NotConverged`](loeres::SolveStatus), and a proof of
//! infeasibility one carrying `Infeasible`, never `Failed`. `Failed`
//! is reserved for fail-safe [`SolverError`] conditions; `Panicked` is an
//! executor-caught worker panic (RFC 008 §4.4); `Cancelled` is cooperative
//! cancellation (§3.6). A batch's `timeout` is the deadline its jobs are given
//! (RFC 083): an item running then finishes with
//! [`TimeLimit`](loeres::TerminationReason::TimeLimit), and one not started by
//! then is `NotStarted`.
//!
//! A finished item carries the report a direct call returns, not a copy of some
//! of it ([`ItemReport`]), so a batch says what the call would have said.

use loeres::{
    AsCoreReport, BoxReport, ConstrainedReport, SolveReport, SolveStatus, SolverError,
    TerminationReason,
};
use loeres_backend_std::DenseVector;

/// A concrete, inspectable erased solution over the supported shapes
/// (RFC 008 §3.2 / F5).
///
/// Dense-vector first; sparse / dense-matrix variants are added (feature-gated)
/// only once a producer exists. `#[non_exhaustive]` so new variants are not a
/// breaking change.
#[derive(Clone, Debug)]
#[non_exhaustive]
pub enum ClusterSolution<S> {
    /// A dense solution vector.
    DenseVector(DenseVector<S>),
}

/// The report of a finished item: the one a direct call returns.
#[derive(Clone, Copy, Debug, PartialEq)]
#[non_exhaustive]
pub enum ItemReport<S> {
    /// What [`solve_box`](crate::solve_box) reports.
    Box(BoxReport<S>),
    /// What [`solve_constrained`](crate::solve_constrained) reports, a problem
    /// over no rows included.
    Constrained(ConstrainedReport<S>),
}

impl<S> ItemReport<S> {
    /// The status, iteration count and termination, common to both.
    #[must_use]
    pub const fn core(&self) -> SolveReport {
        match self {
            Self::Box(report) => report.core(),
            Self::Constrained(report) => report.core(),
        }
    }

    /// The solve status.
    #[must_use]
    pub const fn status(&self) -> SolveStatus {
        self.core().status()
    }

    /// The number of outer iterations executed.
    #[must_use]
    pub const fn iterations_executed(&self) -> u32 {
        self.core().iterations_executed()
    }

    /// Why the bounded loop stopped.
    #[must_use]
    pub const fn termination(&self) -> TerminationReason {
        self.core().termination()
    }
}

impl<S> AsCoreReport for ItemReport<S> {
    fn as_core_report(&self) -> SolveReport {
        self.core()
    }
}

/// The outcome of a single batch item.
///
/// `Finished` means the solve returned a report and a [`ClusterSolution`]; it
/// does **not** imply [`SolveStatus::Converged`](loeres::SolveStatus), nor that
/// the solve was not stopped by a deadline. `Failed` carries a fail-safe
/// [`SolverError`]. `Cancelled` is cooperative cancellation, and `NotStarted`
/// an item the batch's timeout came before.
/// `Panicked` is a worker-task panic caught at the item boundary under
/// `panic = "unwind"` (none is produced under `panic = "abort"`).
#[derive(Clone, Debug)]
pub enum BatchItemOutcome<S> {
    /// The solve returned a report: converged, not converged, or infeasible.
    /// One stopped by the batch's timeout is `NotConverged` with
    /// [`TimeLimit`](loeres::TerminationReason::TimeLimit), and its solution is
    /// that of the iterations it completed.
    ///
    /// `#[non_exhaustive]`: match with a trailing `..`, and build one with
    /// [`finished`](BatchItemOutcome::finished), so that a later field breaks
    /// no caller.
    #[non_exhaustive]
    Finished {
        /// The produced solution.
        solution: ClusterSolution<S>,
        /// What the solve reported (may be `NotConverged` or `Infeasible`).
        report: ItemReport<S>,
    },
    /// A fail-safe solver error prevented a solution.
    Failed {
        /// The structured solver error.
        error: SolverError,
    },
    /// The item was cancelled (pre-dispatch, cooperatively mid-run, or an
    /// inner `SolverError::Cancelled` mapped here — RFC 008 §3.6).
    Cancelled,
    /// The batch's timeout had passed before the item could start: its job was
    /// not run.
    NotStarted,
    /// The worker task panicked and was contained at the item boundary
    /// (RFC 008 §4.4); only possible under `panic = "unwind"`.
    Panicked,
}

impl<S> BatchItemOutcome<S> {
    /// A finished item, as a [`ClusterJob`](crate::ClusterJob) returns one.
    #[must_use]
    pub const fn finished(solution: ClusterSolution<S>, report: ItemReport<S>) -> Self {
        Self::Finished { solution, report }
    }

    /// The report of a finished item; `None` for every other variant.
    #[must_use]
    pub const fn report(&self) -> Option<&ItemReport<S>> {
        match self {
            Self::Finished { report, .. } => Some(report),
            Self::Failed { .. } | Self::Cancelled | Self::NotStarted | Self::Panicked => None,
        }
    }
}

/// Explicit per-category counts so dashboards need not scan the outcome vector.
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq)]
pub struct BatchSummary {
    /// `Finished` items whose report is `Converged`.
    pub converged: usize,
    /// `Finished` items whose report is `NotConverged`.
    pub not_converged: usize,
    /// `Finished` items whose report is `Infeasible`; they are not counted in
    /// `not_converged`. An item gives the report and not the weights of the
    /// proof: for those, solve it with
    /// [`solve_constrained`](crate::solve_constrained) and a workspace of your
    /// own.
    pub infeasible: usize,
    /// `Failed` items.
    pub failed: usize,
    /// `Cancelled` items.
    pub cancelled: usize,
    /// `NotStarted` items: those the timeout came before.
    pub not_started: usize,
    /// `Panicked` items.
    pub panicked: usize,
}

impl BatchSummary {
    /// Total number of items summarized.
    #[must_use]
    pub const fn total(&self) -> usize {
        self.converged
            + self.not_converged
            + self.infeasible
            + self.failed
            + self.cancelled
            + self.not_started
            + self.panicked
    }
}

/// A completed batch: per-item outcomes plus a precomputed summary.
#[derive(Clone, Debug)]
pub struct BatchSolveReport<S> {
    /// Per-item outcomes, in submission order.
    pub outcomes: Vec<BatchItemOutcome<S>>,
    /// Precomputed per-category counts.
    pub summary: BatchSummary,
}

impl<S> BatchSolveReport<S> {
    /// An empty report (the result of an empty batch — RFC 008 T1).
    #[must_use]
    pub fn empty() -> Self {
        Self {
            outcomes: Vec::new(),
            summary: BatchSummary::default(),
        }
    }

    /// Build a report from outcomes, tallying the summary.
    #[must_use]
    pub fn from_outcomes(outcomes: Vec<BatchItemOutcome<S>>) -> Self {
        let mut summary = BatchSummary::default();
        for outcome in &outcomes {
            match outcome {
                BatchItemOutcome::Finished { report, .. } => match report.status() {
                    SolveStatus::Converged => summary.converged += 1,
                    SolveStatus::Infeasible => summary.infeasible += 1,
                    // `SolveStatus` is `#[non_exhaustive]`.
                    _ => summary.not_converged += 1,
                },
                BatchItemOutcome::Failed { .. } => summary.failed += 1,
                BatchItemOutcome::Cancelled => summary.cancelled += 1,
                BatchItemOutcome::NotStarted => summary.not_started += 1,
                BatchItemOutcome::Panicked => summary.panicked += 1,
            }
        }
        Self { outcomes, summary }
    }
}

#[cfg(test)]
mod tests;
