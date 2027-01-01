//! Public solve entrypoints and the hybrid dispatch barrier (RFC 008 §3.3 / §3.5).
//!
//! [`ClusterJob`] is the stable seam where a std-side numerical kernel plugs in.
//! RFC 016 adds the first such kernel — [`solve_box`] and
//! its [`BoxJob`] adapter — alongside the orchestration
//! machinery (still exercised by deterministic test jobs for orchestration
//! behavior). A job produces a per-item [`BatchItemOutcome`]; solver-domain
//! failures belong in that outcome, never in a top-level [`ClusterError`].

use loeres::{SolverError, Step};

use crate::batch::{BatchItemOutcome, BatchSolveReport};
use crate::runtime::executor;
use crate::runtime::{
    BatchExecutionPolicy, ClusterCancellationToken, ClusterError, ClusterSolveConfig,
    ClusterValidationPolicy,
};

/// Per-item runtime context handed to each [`ClusterJob`].
///
/// Runtime-agnostic and shareable across workers: it carries the cooperative
/// cancellation handle, the cancellation poll interval, and the validation
/// policy (RFC 012 vocabulary) the job should apply to its input.
#[derive(Clone, Debug)]
pub struct ClusterExecutionContext {
    cancel: ClusterCancellationToken,
    poll_interval: u32,
    validation_policy: ClusterValidationPolicy,
}

impl ClusterExecutionContext {
    /// Build a context from the shared cancellation handle, poll interval, and
    /// validation policy.
    #[must_use]
    pub fn new(
        cancel: ClusterCancellationToken,
        poll_interval: u32,
        validation_policy: ClusterValidationPolicy,
    ) -> Self {
        Self {
            cancel,
            poll_interval,
            validation_policy,
        }
    }

    /// Whether cooperative cancellation has been requested.
    #[must_use]
    pub fn is_cancelled(&self) -> bool {
        self.cancel.is_cancelled()
    }

    /// A hint for job-internal cancellation polling; `0` means "poll as often as
    /// practical". The executor checks cancellation at every item boundary
    /// independently of this value.
    #[must_use]
    pub fn poll_interval(&self) -> u32 {
        self.poll_interval
    }

    /// The validation policy to apply to this item's input.
    #[must_use]
    pub fn validation_policy(&self) -> ClusterValidationPolicy {
        self.validation_policy
    }
}

/// A unit of cluster work behind the dynamic dispatch barrier (RFC 008 §3.3).
///
/// Erasing a monomorphized kernel into `dyn ClusterJob<S>` bounds code bloat at
/// the orchestration boundary while the output stays a concrete
/// [`ClusterSolution`](crate::batch::ClusterSolution). Not part of `loeres`;
/// never used by `loeres-device` (zero-bleed).
pub trait ClusterJob<S>: Send + Sync {
    /// Run the job to a per-item outcome. Solver-domain failures are returned as
    /// `Failed`/`Cancelled` here, not as a top-level error.
    fn run_boxed(&self, ctx: &ClusterExecutionContext) -> BatchItemOutcome<S>;
}

/// Solve a batch, returning a per-item report.
///
/// An empty batch is valid and returns an empty report (RFC 008 T1).
///
/// The jobs are dropped before this returns, the ones never run and those of a
/// refused batch included, each under the containment its run has. Under
/// `panic = "unwind"` a panic in a job's `Drop` is caught, and an outcome the
/// job produced is kept: the solve finished, and only its cleanup failed. Under
/// `panic = "abort"` nothing is caught.
///
/// Each job checks the convexity of its own `Q`, also when jobs share one. To
/// check a shared matrix once, run
/// [`require_symmetric`](loeres::require_symmetric) and then
/// [`require_positive_semidefinite`](loeres::require_positive_semidefinite)
/// yourself, and vouch for both in the config's `validation_policy`. That vouches
/// for every job of the batch, so every matrix in it must have passed.
///
/// # Errors
/// [`ClusterError`] only for orchestration-level failures (invalid global
/// config, worker-pool init, runtime shutdown) — never for per-item solver
/// failures, which are carried in the returned outcomes.
pub fn solve_batch<S>(
    jobs: Vec<Box<dyn ClusterJob<S>>>,
    config: ClusterSolveConfig,
    cancel: ClusterCancellationToken,
) -> Result<BatchSolveReport<S>, ClusterError>
where
    S: Send,
{
    run_batch(executor::Jobs::new(jobs), config, cancel)
}

/// [`solve_batch`], over jobs already under containment.
fn run_batch<S>(
    jobs: executor::Jobs<S>,
    config: ClusterSolveConfig,
    cancel: ClusterCancellationToken,
) -> Result<BatchSolveReport<S>, ClusterError>
where
    S: Send,
{
    config.validate()?;
    let items = jobs.as_slice();
    if items.is_empty() {
        return Ok(BatchSolveReport::empty());
    }
    let ctx = ClusterExecutionContext::new(
        cancel.clone(),
        config.cancellation_poll_interval,
        config.validation_policy,
    );
    // Resolve the wall-clock deadline once, up front. An extreme timeout that
    // would overflow `Instant` is a configuration error, not a panic (B5).
    let deadline = match config.timeout {
        Some(t) => match std::time::Instant::now().checked_add(t) {
            Some(d) => Some(d),
            None => return Err(ClusterError::InvalidConfig),
        },
        None => None,
    };
    match config.effective_execution() {
        BatchExecutionPolicy::Sequential => {
            Ok(executor::execute_sequential(items, &ctx, &cancel, deadline))
        }
        #[cfg(feature = "parallel-rayon")]
        BatchExecutionPolicy::Parallel => {
            executor::execute_parallel(items, &ctx, &cancel, deadline, config.max_parallelism)
        }
        // `effective_execution` only yields `Parallel` when `parallel-rayon` is
        // enabled; this arm keeps the match exhaustive otherwise.
        #[cfg(not(feature = "parallel-rayon"))]
        BatchExecutionPolicy::Parallel => {
            Ok(executor::execute_sequential(items, &ctx, &cancel, deadline))
        }
    }
}

/// Async wrapper over [`solve_batch`], offloading the blocking batch onto Tokio's
/// blocking pool. Runtime-agnostic in its public types — only the internals use
/// Tokio.
///
/// **Dropping the returned future does not stop the batch**: it runs on to its
/// end on the blocking pool, and its report is discarded. To stop it, cancel
/// `cancel`, which is observed before each item and, by the built-in jobs,
/// during a solve.
///
/// # Errors
/// As [`solve_batch`], plus [`ClusterError::ExecutorInit`] when polled outside a
/// Tokio runtime, and [`ClusterError::Shutdown`] if the blocking task cannot
/// complete (e.g. runtime shutdown).
#[cfg(feature = "async-tokio")]
#[cfg_attr(docsrs, doc(cfg(feature = "async-tokio")))]
pub async fn solve_batch_async<S>(
    jobs: Vec<Box<dyn ClusterJob<S>>>,
    config: ClusterSolveConfig,
    cancel: ClusterCancellationToken,
) -> Result<BatchSolveReport<S>, ClusterError>
where
    S: Send + 'static,
{
    // Before anything can return: the jobs go with whatever holds them.
    let jobs = executor::Jobs::new(jobs);
    let runtime = tokio::runtime::Handle::try_current().map_err(|_| ClusterError::ExecutorInit)?;
    runtime
        .spawn_blocking(move || run_batch(jobs, config, cancel))
        .await
        .map_err(|_| ClusterError::Shutdown)?
}

/// The one step of a [`Step::Uniform`], or `None` where each variable has its
/// own. A variant this release does not know is not guessed at.
fn uniform_step<S: Copy>(step: Step<S>) -> Result<Option<S>, SolverError> {
    match step {
        Step::Uniform(step) => Ok(Some(step)),
        Step::PerVariable => Ok(None),
        _ => Err(SolverError::InternalInvariantViolation),
    }
}

/// What a job checks before it builds its workspace from the problem's sizes:
/// cancellation, then the config, which is the order a solve checks in. Without
/// it a size would be named before them (RFC 082).
fn checked_before_sizing(
    ctx: &ClusterExecutionContext,
    config: Result<(), SolverError>,
) -> Result<(), SolverError> {
    if ctx.is_cancelled() {
        return Err(SolverError::Cancelled);
    }
    config
}

mod constrained;
mod proof;
mod steps;
mod stopping;
pub use constrained::{ConstrainedJob, ConstrainedWorkspace, solve_constrained};
mod projected_first_order;
pub use projected_first_order::{BoxCacheOptions, BoxJob, solve_box, solve_box_cached};

#[cfg(test)]
mod tests;
