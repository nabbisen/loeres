use super::*;
use crate::batch::{ClusterSolution, ItemReport};
use crate::runtime::{ClusterCancellationToken, ClusterValidationPolicy};
use crate::solve::{ClusterExecutionContext, ClusterJob};
use loeres::{BoxReport, SolveReport, SolverError};
use loeres_backend_std::DenseVector;
use std::time::Instant;

struct FixedJob(BatchItemOutcome<f64>);
impl ClusterJob<f64> for FixedJob {
    fn run_boxed(&self, _ctx: &ClusterExecutionContext) -> BatchItemOutcome<f64> {
        self.0.clone()
    }
}

struct PanicJob;
impl ClusterJob<f64> for PanicJob {
    fn run_boxed(&self, _ctx: &ClusterExecutionContext) -> BatchItemOutcome<f64> {
        panic!("worker boom");
    }
}

fn ctx(token: &ClusterCancellationToken) -> ClusterExecutionContext {
    ClusterExecutionContext::new(token.clone(), 0, ClusterValidationPolicy::ValidateAllInputs)
}

fn solved() -> BatchItemOutcome<f64> {
    BatchItemOutcome::finished(
        ClusterSolution::DenseVector(DenseVector::from_vec(vec![1.0]).unwrap()),
        ItemReport::Box(BoxReport::new(SolveReport::converged_early(1))),
    )
}

#[test]
fn panic_is_contained_as_panicked() {
    let token = ClusterCancellationToken::new();
    let jobs: Vec<Box<dyn ClusterJob<f64>>> = vec![Box::new(PanicJob)];
    let report = execute_sequential(&jobs, &ctx(&token), &token, None);
    assert!(matches!(report.outcomes[0], BatchItemOutcome::Panicked));
    assert_eq!(report.summary.panicked, 1);
}

#[test]
fn pre_cancelled_token_yields_all_cancelled() {
    let token = ClusterCancellationToken::new();
    token.cancel();
    let jobs: Vec<Box<dyn ClusterJob<f64>>> =
        vec![Box::new(FixedJob(solved())), Box::new(FixedJob(solved()))];
    let report = execute_sequential(&jobs, &ctx(&token), &token, None);
    assert_eq!(report.summary.cancelled, 2);
}

#[test]
fn inner_solver_cancelled_is_normalized_to_cancelled() {
    let token = ClusterCancellationToken::new();
    let jobs: Vec<Box<dyn ClusterJob<f64>>> = vec![Box::new(FixedJob(BatchItemOutcome::Failed {
        error: SolverError::Cancelled,
    }))];
    let report = execute_sequential(&jobs, &ctx(&token), &token, None);
    assert!(matches!(report.outcomes[0], BatchItemOutcome::Cancelled));
    assert_eq!(report.summary.failed, 0);
}

#[test]
fn other_solver_error_stays_failed() {
    let token = ClusterCancellationToken::new();
    let jobs: Vec<Box<dyn ClusterJob<f64>>> = vec![Box::new(FixedJob(BatchItemOutcome::Failed {
        error: SolverError::SingularMatrix,
    }))];
    let report = execute_sequential(&jobs, &ctx(&token), &token, None);
    assert!(matches!(
        report.outcomes[0],
        BatchItemOutcome::Failed { .. }
    ));
}

#[test]
fn an_item_past_the_deadline_is_not_started() {
    // A deadline already in the past: the job is not run (RFC 083).
    let token = ClusterCancellationToken::new();
    let jobs: Vec<Box<dyn ClusterJob<f64>>> = vec![Box::new(FixedJob(solved()))];
    let report = execute_sequential(&jobs, &ctx(&token), &token, Some(Instant::now()));
    assert!(matches!(report.outcomes[0], BatchItemOutcome::NotStarted));
    assert_eq!(report.summary.not_started, 1);
}

/// The pool is sized from what can run, not from what was asked for.
#[cfg(feature = "parallel-rayon")]
mod pool {
    use super::*;
    use std::sync::{Arc, Mutex};

    /// Records the size of the pool it runs on.
    struct PoolSizeJob(Arc<Mutex<Vec<usize>>>);
    impl ClusterJob<f64> for PoolSizeJob {
        fn run_boxed(&self, _ctx: &ClusterExecutionContext) -> BatchItemOutcome<f64> {
            self.0.lock().unwrap().push(rayon::current_num_threads());
            solved()
        }
    }

    fn pool_size(jobs: usize, max_parallelism: usize) -> usize {
        let seen = Arc::new(Mutex::new(Vec::new()));
        let jobs: Vec<Box<dyn ClusterJob<f64>>> = (0..jobs)
            .map(|_| Box::new(PoolSizeJob(Arc::clone(&seen))) as _)
            .collect();
        let token = ClusterCancellationToken::new();
        let report = execute_parallel(&jobs, &ctx(&token), &token, None, max_parallelism).unwrap();
        assert_eq!(report.summary.converged, jobs.len());
        let seen = seen.lock().unwrap();
        seen[0]
    }

    fn available() -> usize {
        std::thread::available_parallelism().map_or(1, std::num::NonZeroUsize::get)
    }

    #[test]
    fn the_pool_has_no_more_threads_than_jobs() {
        assert_eq!(pool_size(2, 64), 2.min(available()));
    }

    #[test]
    fn the_pool_has_no_more_threads_than_the_machine_offers() {
        let many = available() + 50;
        assert_eq!(pool_size(many, many), available());
    }

    /// Rayon reads `0` as one thread per core, which an empty batch must not
    /// get, and no more must a machine that will not say what it offers.
    #[test]
    fn the_size_is_never_zero() {
        assert_eq!(worker_count(64, 0, Some(32)), 1);
        assert_eq!(worker_count(64, 100, None), 1);
        assert_eq!(worker_count(64, 100, Some(32)), 32);
    }

    #[test]
    fn max_parallelism_is_still_a_limit() {
        assert_eq!(pool_size(8, 1), 1);
    }
}
