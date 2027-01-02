//! A job that panics when it is dropped loses no outcome (RFC 082, `0.34.0` S3b
//! handoff §4). Every job a batch is given is dropped under the same containment
//! as its run, on every path out.

use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use loeres_cluster::{
    BatchItemOutcome, BoxReport, ClusterCancellationToken, ClusterError, ClusterExecutionContext,
    ClusterJob, ClusterSolution, ClusterSolveConfig, DenseVector, ItemReport, NoopObserver,
    ProblemClassId, SolveObservationContext, SolveReport, SolverFamilyId, solve_batch,
    solve_batch_observed,
};

/// Finishes, or panics when run, and panics when dropped either way.
struct Bomb {
    drops: Arc<AtomicUsize>,
    run_panics: bool,
}

impl ClusterJob<f64> for Bomb {
    fn run_boxed(&self, _: &ClusterExecutionContext) -> BatchItemOutcome<f64> {
        assert!(!self.run_panics, "run");
        BatchItemOutcome::finished(
            ClusterSolution::DenseVector(DenseVector::from_vec(vec![1.0]).unwrap()),
            ItemReport::Box(BoxReport::new(SolveReport::converged_early(1))),
        )
    }
}

impl Drop for Bomb {
    fn drop(&mut self) {
        self.drops.fetch_add(1, Ordering::SeqCst);
        panic!("drop");
    }
}

const JOBS: usize = 3;

fn bombs(run_panics: bool) -> (Vec<Box<dyn ClusterJob<f64>>>, Arc<AtomicUsize>) {
    let drops = Arc::new(AtomicUsize::new(0));
    let jobs = (0..JOBS)
        .map(|_| {
            let drops = Arc::clone(&drops);
            Box::new(Bomb { drops, run_panics }) as Box<dyn ClusterJob<f64>>
        })
        .collect();
    (jobs, drops)
}

/// The configs a batch runs under, each path through the executor.
fn configs() -> Vec<ClusterSolveConfig> {
    #[allow(unused_mut)]
    let mut configs = vec![ClusterSolveConfig::default()];
    #[cfg(feature = "parallel-rayon")]
    configs.push(ClusterSolveConfig::parallel());
    configs
}

#[test]
fn every_outcome_is_kept_when_each_job_panics_on_drop() {
    for config in configs() {
        let (jobs, drops) = bombs(false);
        let report = solve_batch(jobs, config, ClusterCancellationToken::new()).unwrap();
        assert_eq!(report.summary.converged, JOBS);
        assert_eq!(report.outcomes.len(), JOBS);
        assert_eq!(drops.load(Ordering::SeqCst), JOBS);
    }
}

#[test]
fn a_job_that_panics_running_and_dropping_is_panicked() {
    for config in configs() {
        let (jobs, drops) = bombs(true);
        let report = solve_batch(jobs, config, ClusterCancellationToken::new()).unwrap();
        assert_eq!(report.summary.panicked, JOBS);
        assert_eq!(drops.load(Ordering::SeqCst), JOBS);
    }
}

#[test]
fn jobs_that_never_run_are_dropped_under_containment_too() {
    for config in configs() {
        let cancel = ClusterCancellationToken::new();
        cancel.cancel();
        let (jobs, drops) = bombs(false);
        let report = solve_batch(jobs, config, cancel).unwrap();
        assert_eq!(report.summary.cancelled, JOBS);
        assert_eq!(drops.load(Ordering::SeqCst), JOBS);
    }

    let mut config = ClusterSolveConfig::default();
    config.timeout = Some(std::time::Duration::ZERO);
    let (jobs, drops) = bombs(false);
    let report = solve_batch(jobs, config, ClusterCancellationToken::new()).unwrap();
    assert_eq!(report.summary.not_started, JOBS);
    assert_eq!(drops.load(Ordering::SeqCst), JOBS);
}

/// Returned before any job is looked at.
#[test]
fn the_early_errors_drop_the_jobs_under_containment() {
    let mut no_threads = ClusterSolveConfig::default();
    no_threads.max_parallelism = 0;
    let mut no_deadline = ClusterSolveConfig::default();
    no_deadline.timeout = Some(std::time::Duration::MAX);
    for config in [no_threads, no_deadline] {
        let (jobs, drops) = bombs(false);
        let error = solve_batch(jobs, config, ClusterCancellationToken::new()).err();
        assert_eq!(error, Some(ClusterError::InvalidConfig));
        assert_eq!(drops.load(Ordering::SeqCst), JOBS);
    }
}

#[test]
fn an_observed_batch_keeps_its_outcomes() {
    let context = SolveObservationContext {
        solver_family: SolverFamilyId::Unknown,
        problem_class: ProblemClassId::Unknown,
    };
    let (jobs, drops) = bombs(false);
    let report = solve_batch_observed(
        jobs,
        ClusterSolveConfig::default(),
        ClusterCancellationToken::new(),
        context,
        &NoopObserver,
    )
    .unwrap();
    assert_eq!(report.summary.converged, JOBS);
    assert_eq!(drops.load(Ordering::SeqCst), JOBS);
}

#[cfg(feature = "async-tokio")]
#[test]
fn the_async_batch_is_contained_inside_a_runtime_and_outside_one() {
    use std::future::Future;
    use std::task::{Context, Poll, Waker};

    use loeres_cluster::solve_batch_async;

    let (jobs, drops) = bombs(false);
    let runtime = tokio::runtime::Builder::new_current_thread()
        .build()
        .unwrap();
    let config = ClusterSolveConfig::default();
    let report = runtime
        .block_on(solve_batch_async(
            jobs,
            config.clone(),
            ClusterCancellationToken::new(),
        ))
        .unwrap();
    assert_eq!(report.summary.converged, JOBS);
    assert_eq!(drops.load(Ordering::SeqCst), JOBS);

    let (jobs, drops) = bombs(false);
    let future = std::pin::pin!(solve_batch_async(
        jobs,
        config,
        ClusterCancellationToken::new()
    ));
    let polled = future.poll(&mut Context::from_waker(Waker::noop()));
    assert!(matches!(
        polled,
        Poll::Ready(Err(ClusterError::ExecutorInit))
    ));
    assert_eq!(drops.load(Ordering::SeqCst), JOBS);
}
