//! A deadline and a work limit (RFC 083), from outside the crate: on the
//! context, in a batch and its telemetry, and against the checks a solve makes
//! before its first iteration.

use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use loeres_cluster::{
    BatchItemOutcome, BoxBounds, BoxConfig, BoxJob, BoxWorkspace, ClusterCancellationToken,
    ClusterExecutionContext, ClusterJob, ClusterSolveConfig, ClusterValidationPolicy,
    ConstrainedConfig, ConstrainedWorkspace, DenseMatrix, DenseVector, DivisibleScalar,
    ElapsedBucket, FiniteScalar, HasInequalities, LinearInequalities, MetricScalar, NoInequalities,
    Objective, OutcomeKind, QuadraticObjective, SolveObservationContext, SolverError, Step,
    TerminationReason, ValidationScope, outcome_kind_from_item, solve_batch, solve_box,
    solve_constrained, telemetry_event_from_item,
};

fn context() -> ClusterExecutionContext {
    ClusterExecutionContext::new(
        ClusterCancellationToken::new(),
        0,
        ClusterValidationPolicy::ValidateAllInputs,
    )
}

/// `½‖x‖² − x₀ − x₁` over `0 ≤ x ≤ 2`.
struct Bowl {
    q: DenseMatrix<f64>,
}

fn bowl() -> Bowl {
    let q = DenseMatrix::from_row_major_vec(2, 2, vec![1.0, 0.0, 0.0, 1.0]).unwrap();
    Bowl { q }
}

impl QuadraticObjective for Bowl {
    type Hessian = DenseMatrix<f64>;
    fn hessian(&self) -> &Self::Hessian {
        &self.q
    }
    fn linear_term(&self) -> &[f64] {
        &[-1.0, -1.0]
    }
}

impl BoxBounds for Bowl {
    type Inequalities = NoInequalities;
    fn lower_bounds(&self) -> &[f64] {
        &[0.0, 0.0]
    }
    fn upper_bounds(&self) -> &[f64] {
        &[2.0, 2.0]
    }
}

/// A solve that no number of iterations a test can wait for would finish.
fn endless() -> Box<dyn ClusterJob<f64>> {
    let mut config = BoxConfig::new(Step::Uniform(1e-12), 0.0);
    config.max_iterations = u32::MAX;
    let start = DenseVector::from_vec(vec![0.0, 0.0]).unwrap();
    Box::new(BoxJob::new(bowl(), start, config))
}

fn short() -> Box<dyn ClusterJob<f64>> {
    let config = BoxConfig::new(Step::Uniform(1.0), 1e-9);
    let start = DenseVector::from_vec(vec![0.0, 0.0]).unwrap();
    Box::new(BoxJob::new(bowl(), start, config))
}

#[test]
fn of_two_deadlines_the_earlier_holds_and_of_two_limits_the_smaller() {
    let now = Instant::now();
    let later = now + Duration::from_secs(60);
    assert_eq!((context().deadline(), context().work_limit()), (None, None));
    for (first, second) in [(now, later), (later, now)] {
        let held = context().with_deadline(first).with_deadline(second);
        assert_eq!(held.deadline(), Some(now));
    }
    for (first, second) in [(7, 9), (9, 7)] {
        let held = context().with_work_limit(first).with_work_limit(second);
        assert_eq!(held.work_limit(), Some(7));
    }
}

/// `timeout` stops the solve that is running, and what has not started by then
/// is not started (RFC 083 §3.5).
#[test]
fn a_timeout_stops_the_running_item_and_starts_no_other() {
    let mut config = ClusterSolveConfig::default();
    config.timeout = Some(Duration::from_millis(100));
    let jobs = vec![endless(), short(), short()];
    let report = solve_batch(jobs, config, ClusterCancellationToken::new()).unwrap();

    let BatchItemOutcome::Finished { report: item, .. } = &report.outcomes[0] else {
        panic!("{:?}", report.outcomes[0]);
    };
    assert_eq!(item.core().termination(), TerminationReason::TimeLimit);
    assert!(item.core().iterations_executed() > 0);
    for outcome in &report.outcomes[1..] {
        assert!(
            matches!(outcome, BatchItemOutcome::NotStarted),
            "{outcome:?}"
        );
    }
    let summary = &report.summary;
    assert_eq!(
        (
            summary.not_converged,
            summary.not_started,
            summary.cancelled
        ),
        (1, 2, 0)
    );
    assert_eq!(summary.total(), 3);

    // In telemetry both take the bucket of a timeout.
    let observed = |outcome| {
        let context = SolveObservationContext::projected_first_order();
        let unknown = loeres_cluster::DimensionBucket::Unknown;
        telemetry_event_from_item(outcome, context, unknown, ElapsedBucket::Short)
    };
    let stopped = observed(&report.outcomes[0]);
    assert_eq!(stopped.outcome, OutcomeKind::NotConverged);
    assert_eq!(stopped.elapsed_bucket, ElapsedBucket::TimeoutOrCancelled);
    let never = observed(&report.outcomes[1]);
    assert_eq!(never.outcome, OutcomeKind::NotStarted);
    assert_eq!(never.outcome.as_label(), "not_started");
    assert_eq!(never.elapsed_bucket, ElapsedBucket::TimeoutOrCancelled);
    assert_eq!(
        outcome_kind_from_item(&report.outcomes[2]),
        OutcomeKind::NotStarted
    );
}

#[test]
fn without_a_timeout_nothing_is_stopped() {
    let config = ClusterSolveConfig::default();
    let report = solve_batch(vec![short()], config, ClusterCancellationToken::new()).unwrap();
    assert_eq!(
        (report.summary.converged, report.summary.not_started),
        (1, 0)
    );
}

/// The same on a worker pool: every item that ran was stopped by the deadline
/// or had finished, and every other is not started.
#[cfg(feature = "parallel-rayon")]
#[test]
fn a_timeout_stops_a_parallel_batch() {
    let mut config = ClusterSolveConfig::parallel();
    config.max_parallelism = 2;
    config.timeout = Some(Duration::from_millis(100));
    let jobs = (0..8).map(|_| endless()).collect();
    let started = Instant::now();
    let report = solve_batch(jobs, config, ClusterCancellationToken::new()).unwrap();
    // Each would run for hours: a machine of any load returns long before.
    assert!(started.elapsed() < Duration::from_secs(60));

    let (mut stopped, mut never) = (0, 0);
    for outcome in &report.outcomes {
        match outcome {
            BatchItemOutcome::Finished { report, .. } => {
                assert_eq!(report.core().termination(), TerminationReason::TimeLimit);
                stopped += 1;
            }
            BatchItemOutcome::NotStarted => never += 1,
            other => panic!("{other:?}"),
        }
    }
    // At most one item to a thread can have begun before the deadline.
    assert!(stopped <= 2, "{stopped}");
    assert_eq!((stopped + never, report.summary.not_started), (8, never));
}

/// A job can bring its deadline nearer, and not move it further.
#[test]
fn a_job_that_sets_a_later_deadline_is_still_stopped_at_the_batch_s() {
    struct Later(Box<dyn ClusterJob<f64>>);
    impl ClusterJob<f64> for Later {
        fn run_boxed(&self, context: &ClusterExecutionContext) -> BatchItemOutcome<f64> {
            let far = Instant::now() + Duration::from_secs(3600);
            self.0.run_boxed(&context.clone().with_deadline(far))
        }
    }
    let mut config = ClusterSolveConfig::default();
    config.timeout = Some(Duration::from_millis(50));
    let jobs: Vec<Box<dyn ClusterJob<f64>>> = vec![Box::new(Later(endless()))];
    let report = solve_batch(jobs, config, ClusterCancellationToken::new()).unwrap();
    let BatchItemOutcome::Finished { report: item, .. } = &report.outcomes[0] else {
        panic!("{:?}", report.outcomes[0]);
    };
    assert_eq!(item.core().termination(), TerminationReason::TimeLimit);
}

/// A job of the caller's own is handed the batch's deadline in its context.
#[test]
fn every_job_receives_the_deadline() {
    struct Records(Arc<Mutex<Option<Instant>>>);
    impl ClusterJob<f64> for Records {
        fn run_boxed(&self, context: &ClusterExecutionContext) -> BatchItemOutcome<f64> {
            *self.0.lock().unwrap() = context.deadline();
            BatchItemOutcome::Cancelled
        }
    }
    for timeout in [None, Some(Duration::from_secs(60))] {
        let seen = Arc::new(Mutex::new(None));
        let mut config = ClusterSolveConfig::default();
        config.timeout = timeout;
        let before = Instant::now();
        let jobs: Vec<Box<dyn ClusterJob<f64>>> = vec![Box::new(Records(seen.clone()))];
        solve_batch(jobs, config, ClusterCancellationToken::new()).unwrap();
        let after = Instant::now();
        let seen = *seen.lock().unwrap();
        match timeout {
            None => assert_eq!(seen, None),
            Some(wait) => {
                let deadline = seen.expect("a deadline");
                assert!(before + wait <= deadline && deadline <= after + wait);
            }
        }
    }
}

/// The async batch fixes its deadline when it is called, not when a thread is
/// free to run it.
#[cfg(feature = "async-tokio")]
#[test]
fn an_async_batch_counts_its_timeout_from_the_call() {
    let runtime = tokio::runtime::Builder::new_current_thread()
        .max_blocking_threads(1)
        .build()
        .unwrap();
    let report = runtime.block_on(async {
        // Holds the only blocking thread past the batch's timeout.
        let busy = tokio::task::spawn_blocking(|| std::thread::sleep(Duration::from_millis(300)));
        let mut config = ClusterSolveConfig::default();
        config.timeout = Some(Duration::from_millis(50));
        let token = ClusterCancellationToken::new();
        let report = loeres_cluster::solve_batch_async(vec![short()], config, token).await;
        busy.await.unwrap();
        report.unwrap()
    });
    assert_eq!(report.summary.not_started, 1, "{:?}", report.outcomes);
}

/// `min −x₀` with `Q` as given, over a box and one row, by a problem that
/// counts what more it is asked after the checks of the input.
struct Asked {
    q: DenseMatrix<f64>,
    rows: DenseMatrix<f64>,
}

fn indefinite() -> Asked {
    Asked {
        q: DenseMatrix::from_row_major_vec(2, 2, vec![1.0, 2.0, 2.0, 1.0]).unwrap(),
        rows: DenseMatrix::from_row_major_vec(1, 2, vec![1.0, 1.0]).unwrap(),
    }
}

impl QuadraticObjective for Asked {
    type Hessian = DenseMatrix<f64>;
    fn hessian(&self) -> &Self::Hessian {
        &self.q
    }
    fn linear_term(&self) -> &[f64] {
        &[-1.0, 0.0]
    }
}

impl BoxBounds for Asked {
    type Inequalities = HasInequalities;
    fn lower_bounds(&self) -> &[f64] {
        &[-1.0, -1.0]
    }
    fn upper_bounds(&self) -> &[f64] {
        &[1.0, 1.0]
    }
    fn validate(&self) -> Result<(), SolverError> {
        Err(SolverError::UnsupportedProblemStructure)
    }
}

impl LinearInequalities for Asked {
    type Constraints = DenseMatrix<f64>;
    fn constraint_matrix(&self) -> &Self::Constraints {
        &self.rows
    }
    fn constraint_rhs(&self) -> &[f64] {
        &[-5.0]
    }
}

fn solve_asked(
    problem: &Asked,
    step: Step<f64>,
    context: &ClusterExecutionContext,
) -> Result<(TerminationReason, u32, ValidationScope, f64, Vec<f64>), SolverError> {
    let mut x = DenseVector::from_vec(vec![0.5, 0.25]).unwrap();
    let mut workspace = ConstrainedWorkspace::new(2, 1)?;
    let config = ConstrainedConfig::new(step, 1e-9, 1e-9);
    let record = solve_constrained(problem, &mut x, &mut workspace, &config, context)?;
    let report = record.report();
    assert_eq!(report.objective_gap_bound(), None);
    assert_eq!(workspace.constraint_prices(), None);
    assert_eq!(workspace.infeasibility_weights(), None);
    Ok((
        report.termination(),
        report.iterations_executed(),
        record.checked_scope(),
        report.max_constraint_violation(),
        x.as_slice().to_vec(),
    ))
}

/// A check of convexity stopped by the deadline is not a verdict: the solve
/// reports the time limit, claims no check, and asks the problem nothing more.
#[test]
fn a_convexity_check_stopped_by_the_deadline_ends_the_solve_with_no_iteration() {
    let problem = indefinite();
    // With no deadline the matrix is refused.
    let refused = solve_asked(&problem, Step::Uniform(0.1), &context());
    assert!(
        matches!(refused, Err(SolverError::InvalidInput(_))),
        "{refused:?}"
    );
    let passed = context().with_deadline(Instant::now());
    // `validate` would refuse, and a step per variable would be made: neither.
    for step in [Step::Uniform(0.1), Step::PerVariable] {
        let (termination, iterations, checked, violation, x) =
            solve_asked(&problem, step, &passed).unwrap();
        assert_eq!((termination, iterations), (TerminationReason::TimeLimit, 0));
        assert!(checked.contains(ValidationScope::FINITE));
        assert!(!checked.contains(ValidationScope::SYMMETRY));
        assert!(!checked.contains(ValidationScope::POSITIVE_SEMIDEFINITE));
        assert_eq!((violation, x), (5.75, vec![0.5, 0.25]));
    }
}

/// A work limit does not count the checks, and stops none of them.
#[test]
fn a_work_limit_stops_no_check() {
    let none = context().with_work_limit(0);
    let refused = solve_asked(&indefinite(), Step::Uniform(0.1), &none);
    assert!(
        matches!(refused, Err(SolverError::InvalidInput(_))),
        "{refused:?}"
    );
}

/// What a custom check does with `go_on`.
enum Check {
    /// `Cancelled` of its own, never asking.
    CancelledUnasked,
    /// Another error once told to stop.
    ErrorOnceTold,
}

struct Custom(Check);

impl Objective for Custom {
    type Scalar = f64;
    fn variables(&self) -> usize {
        1
    }
    fn gradient_into(&self, x: &[f64], gradient: &mut [f64]) -> Result<(), SolverError> {
        gradient[0] = x[0] - 1.0;
        Ok(())
    }
    fn check_convexity(
        &self,
        _: ValidationScope,
        scratch: &mut [f64],
        go_on: &mut dyn FnMut() -> bool,
    ) -> Result<ValidationScope, SolverError>
    where
        f64: FiniteScalar + MetricScalar,
    {
        match self.0 {
            Check::CancelledUnasked => Err(SolverError::Cancelled),
            Check::ErrorOnceTold => {
                if !scratch.is_empty() && !go_on() {
                    return Err(SolverError::IllConditioned);
                }
                Ok(ValidationScope::EMPTY)
            }
        }
    }
}

impl BoxBounds for Custom {
    type Inequalities = NoInequalities;
    fn lower_bounds(&self) -> &[f64] {
        &[0.0]
    }
    fn upper_bounds(&self) -> &[f64] {
        &[2.0]
    }
}

fn solve_custom(
    problem: &Custom,
    context: &ClusterExecutionContext,
) -> Result<(TerminationReason, u32), SolverError>
where
    f64: DivisibleScalar,
{
    let mut x = DenseVector::from_vec(vec![0.0]).unwrap();
    let mut workspace = BoxWorkspace::new(1)?;
    let config = BoxConfig::new(Step::Uniform(1.0), 1e-9);
    let record = solve_box(problem, &mut x, &mut workspace, &config, context)?;
    let report = record.report();
    Ok((report.termination(), report.iterations_executed()))
}

/// What stops a check is decided by what `go_on` answered, not by the error.
#[test]
fn a_check_is_stopped_where_go_on_said_so_and_not_by_its_error() {
    let passed = context().with_deadline(Instant::now());
    let own = Custom(Check::CancelledUnasked);
    assert_eq!(solve_custom(&own, &context()), Err(SolverError::Cancelled));
    assert_eq!(solve_custom(&own, &passed), Err(SolverError::Cancelled));

    let told = Custom(Check::ErrorOnceTold);
    assert_eq!(
        solve_custom(&told, &passed),
        Ok((TerminationReason::TimeLimit, 0))
    );
    assert_eq!(
        solve_custom(&told, &context()).map(|(reason, _)| reason),
        Ok(TerminationReason::ConvergenceCriterion)
    );
}

/// A cancelled solve is `Cancelled`, whatever its limits.
#[test]
fn cancellation_comes_before_either_limit() {
    let token = ClusterCancellationToken::new();
    token.cancel();
    let cancelled =
        ClusterExecutionContext::new(token, 7, ClusterValidationPolicy::ValidateAllInputs);
    for limited in [
        cancelled.clone().with_work_limit(0),
        cancelled.with_deadline(Instant::now()),
    ] {
        let told = Custom(Check::ErrorOnceTold);
        assert_eq!(solve_custom(&told, &limited), Err(SolverError::Cancelled));
        let asked = solve_asked(&indefinite(), Step::Uniform(0.1), &limited);
        assert_eq!(asked, Err(SolverError::Cancelled));
    }
}
