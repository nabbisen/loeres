//! What a batch item says is what a direct call says (RFC 082 §3.6). Written
//! from outside the crate, against its root alone.

use loeres_cluster::{
    BatchItemOutcome, BoxBounds, BoxConfig, BoxJob, BoxReport, BoxWorkspace,
    ClusterCancellationToken, ClusterExecutionContext, ClusterJob, ClusterSolution,
    ClusterSolveConfig, ClusterValidationPolicy, ConstrainedConfig, ConstrainedJob,
    ConstrainedWorkspace, DenseMatrix, DenseVector, HasInequalities, ItemReport,
    LinearInequalities, MatrixAccess, MatrixView, NoInequalities, QuadraticObjective, SolveReport,
    SolveStatus, Step, TerminationReason, solve_batch, solve_box, solve_constrained,
};

/// `x² − 2x` over `0 <= x <= 2`.
struct Boxed {
    q: DenseMatrix<f64>,
}

/// The same, with rows `A x <= b`.
struct Program<A> {
    boxed: Boxed,
    a: A,
    b: Vec<f64>,
}

fn boxed() -> Boxed {
    let q = DenseMatrix::from_row_major_vec(1, 1, vec![2.0]).unwrap();
    Boxed { q }
}

impl QuadraticObjective for Boxed {
    type Hessian = DenseMatrix<f64>;
    fn hessian(&self) -> &Self::Hessian {
        &self.q
    }
    fn linear_term(&self) -> &[f64] {
        &[-2.0]
    }
}

impl BoxBounds for Boxed {
    type Inequalities = NoInequalities;
    fn lower_bounds(&self) -> &[f64] {
        &[0.0]
    }
    fn upper_bounds(&self) -> &[f64] {
        &[2.0]
    }
}

impl<A> QuadraticObjective for Program<A> {
    type Hessian = DenseMatrix<f64>;
    fn hessian(&self) -> &Self::Hessian {
        &self.boxed.q
    }
    fn linear_term(&self) -> &[f64] {
        &[-2.0]
    }
}

impl<A> BoxBounds for Program<A> {
    type Inequalities = HasInequalities;
    fn lower_bounds(&self) -> &[f64] {
        &[0.0]
    }
    fn upper_bounds(&self) -> &[f64] {
        &[2.0]
    }
}

impl<A: MatrixAccess<Scalar = f64>> LinearInequalities for Program<A> {
    type Constraints = A;
    fn constraint_matrix(&self) -> &Self::Constraints {
        &self.a
    }
    fn constraint_rhs(&self) -> &[f64] {
        &self.b
    }
}

/// Rows of one column, with right-hand sides.
fn program(rows: &[f64], b: &[f64]) -> Program<DenseMatrix<f64>> {
    Program {
        boxed: boxed(),
        a: DenseMatrix::from_row_major_vec(b.len(), 1, rows.to_vec()).unwrap(),
        b: b.to_vec(),
    }
}

fn zero() -> DenseVector<f64> {
    DenseVector::from_vec(vec![0.0]).unwrap()
}

fn context() -> ClusterExecutionContext {
    ClusterExecutionContext::new(
        ClusterCancellationToken::new(),
        0,
        ClusterValidationPolicy::ValidateAllInputs,
    )
}

fn box_config() -> BoxConfig<f64> {
    BoxConfig::new(Step::Uniform(0.25), 1e-10)
}

fn constrained_config() -> ConstrainedConfig<f64> {
    ConstrainedConfig::new(Step::Uniform(0.25), 1e-10, 1e-10)
}

fn finished(outcome: &BatchItemOutcome<f64>) -> (&[f64], &ItemReport<f64>) {
    match outcome {
        BatchItemOutcome::Finished {
            solution: ClusterSolution::DenseVector(x),
            report,
            ..
        } => (x.as_slice(), report),
        other => panic!("expected a finished item, got {other:?}"),
    }
}

/// The job's item, and the direct call's report and `x`, for one problem.
fn both<A>(problem: fn() -> Program<A>) -> (BatchItemOutcome<f64>, ItemReport<f64>, Vec<f64>)
where
    A: MatrixAccess<Scalar = f64> + Send + Sync + 'static,
{
    let config = constrained_config();
    let item = ConstrainedJob::new(problem(), zero(), config).run_boxed(&context());

    let mut x = zero();
    let problem = problem();
    let rows = problem.b.len();
    let mut workspace = ConstrainedWorkspace::new(1, rows).unwrap();
    let record = solve_constrained(&problem, &mut x, &mut workspace, &config, &context()).unwrap();
    let report = ItemReport::Constrained(*record.report());
    (item, report, x.as_slice().to_vec())
}

#[test]
fn a_box_job_reports_what_a_direct_call_reports() {
    let item = BoxJob::new(boxed(), zero(), box_config()).run_boxed(&context());

    let mut x = zero();
    let mut workspace = BoxWorkspace::new(1).unwrap();
    let record = solve_box(&boxed(), &mut x, &mut workspace, &box_config(), &context()).unwrap();

    let (solution, report) = finished(&item);
    assert_eq!(report, &ItemReport::Box(*record.report()));
    assert_eq!(item.report(), Some(report));
    assert_eq!(solution, x.as_slice());
    assert_eq!(report.status(), SolveStatus::Converged);
    assert_eq!(report.core(), record.report().core());
    assert_eq!(
        report.iterations_executed(),
        record.report().iterations_executed()
    );
    assert_eq!(report.termination(), record.report().termination());
}

#[test]
fn a_constrained_job_reports_what_a_direct_call_reports() {
    let (item, direct, x) = both(|| program(&[1.0], &[0.5]));
    let (solution, report) = finished(&item);
    assert_eq!(report, &direct);
    assert_eq!(solution, x);
    assert!(matches!(report, ItemReport::Constrained(_)));
}

#[test]
fn a_constrained_job_over_no_rows_reports_a_constrained_report() {
    fn no_rows() -> Program<MatrixView<'static, f64>> {
        Program {
            boxed: boxed(),
            a: MatrixView::from_row_major(&[], 0, 1).unwrap(),
            b: Vec::new(),
        }
    }
    let (item, direct, _) = both(no_rows);
    let (_, report) = finished(&item);
    assert_eq!(report, &direct);
    match report {
        ItemReport::Constrained(report) => {
            assert_eq!(report.max_constraint_violation(), 0.0);
            assert_eq!(report.projection_cap_hits(), 0);
        }
        other => panic!("expected a constrained report, got {other:?}"),
    }
}

// The next two hold `ConstrainedReport`'s account of its cap-hit count against
// its termination.

/// `x <= 0` and `x >= 1`: no point meets both, and the first projection proves
/// it. That projection completed no iteration and is not counted.
#[test]
fn an_item_proved_infeasible_counts_no_cut_off_projection() {
    let (item, direct, _) = both(|| program(&[1.0, -1.0], &[0.0, -1.0]));
    let (_, report) = finished(&item);
    assert_eq!(report, &direct);
    let ItemReport::Constrained(report) = report else {
        panic!("expected a constrained report");
    };
    assert_eq!(report.status(), SolveStatus::Infeasible);
    assert_eq!(report.termination(), TerminationReason::InfeasibilityProved);
    assert_eq!(report.iterations_executed(), 0);
    assert_eq!(report.projection_cap_hits(), 0);
}

/// One sweep cuts the projection off, and one iteration runs the outer cap out:
/// a count above zero does not say which cap stopped the solve.
#[test]
fn the_outer_cap_can_run_out_with_a_count_above_zero() {
    let mut config = constrained_config();
    config.max_iterations = 1;
    config.projection_max_sweeps = 1;
    // `x ≥ 0.75`: the one projection moves to it, and the minimum, 1, is beyond.
    let job = ConstrainedJob::new(program(&[-1.0], &[-0.75]), zero(), config);
    let item = job.run_boxed(&context());
    let (_, report) = finished(&item);
    let ItemReport::Constrained(report) = report else {
        panic!("expected a constrained report");
    };
    assert_eq!(report.status(), SolveStatus::NotConverged);
    assert_eq!(report.termination(), TerminationReason::IterationCap);
    assert_eq!(report.projection_cap_hits(), 1);
}

/// A job of a caller's own.
struct Answers(SolveReport);

impl ClusterJob<f64> for Answers {
    fn run_boxed(&self, _: &ClusterExecutionContext) -> BatchItemOutcome<f64> {
        BatchItemOutcome::finished(
            ClusterSolution::DenseVector(zero()),
            ItemReport::Box(BoxReport::new(self.0)),
        )
    }
}

#[test]
fn a_job_written_outside_the_crate_is_counted() {
    let jobs: Vec<Box<dyn ClusterJob<f64>>> = vec![
        Box::new(Answers(SolveReport::converged_early(3))),
        Box::new(Answers(SolveReport::not_converged_cap(7))),
        Box::new(Answers(SolveReport::not_converged_stalled(2))),
    ];
    let batch = solve_batch(
        jobs,
        ClusterSolveConfig::default(),
        ClusterCancellationToken::new(),
    )
    .unwrap();
    assert_eq!(batch.summary.converged, 1);
    assert_eq!(batch.summary.not_converged, 2);
    assert_eq!(batch.summary.total(), 3);
}

/// `Q = diag(1e6, 1e-6)`, `c = (−5e5, −5e-6)` over `0 <= x <= 10`, with the row
/// `x₁ <= 4` (RFC 081 §1). One step for all does not move `x₁` far enough.
struct Unequal {
    q: DenseMatrix<f64>,
    a: DenseMatrix<f64>,
}

fn unequal() -> Unequal {
    let q = DenseMatrix::from_row_major_vec(2, 2, vec![1e6, 0.0, 0.0, 1e-6]).unwrap();
    let a = DenseMatrix::from_row_major_vec(1, 2, vec![0.0, 1.0]).unwrap();
    Unequal { q, a }
}

/// The same without the row.
struct UnequalBox(Unequal);

impl QuadraticObjective for Unequal {
    type Hessian = DenseMatrix<f64>;
    fn hessian(&self) -> &Self::Hessian {
        &self.q
    }
    fn linear_term(&self) -> &[f64] {
        &[-5e5, -5e-6]
    }
}

impl BoxBounds for Unequal {
    type Inequalities = HasInequalities;
    fn lower_bounds(&self) -> &[f64] {
        &[0.0, 0.0]
    }
    fn upper_bounds(&self) -> &[f64] {
        &[10.0, 10.0]
    }
}

impl LinearInequalities for Unequal {
    type Constraints = DenseMatrix<f64>;
    fn constraint_matrix(&self) -> &Self::Constraints {
        &self.a
    }
    fn constraint_rhs(&self) -> &[f64] {
        &[4.0]
    }
}

impl QuadraticObjective for UnequalBox {
    type Hessian = DenseMatrix<f64>;
    fn hessian(&self) -> &Self::Hessian {
        &self.0.q
    }
    fn linear_term(&self) -> &[f64] {
        self.0.linear_term()
    }
}

impl BoxBounds for UnequalBox {
    type Inequalities = NoInequalities;
    fn lower_bounds(&self) -> &[f64] {
        &[0.0, 0.0]
    }
    fn upper_bounds(&self) -> &[f64] {
        &[10.0, 10.0]
    }
}

#[test]
fn jobs_in_a_batch_take_a_step_per_variable() {
    let zeros = || DenseVector::from_vec(vec![0.0, 0.0]).unwrap();
    let mut box_config = BoxConfig::new(Step::PerVariable, 1e-10);
    box_config.max_iterations = 100;
    let mut config = ConstrainedConfig::new(Step::PerVariable, 1e-10, 1e-10);
    config.max_iterations = 100;
    let jobs: Vec<Box<dyn ClusterJob<f64>>> = vec![
        Box::new(BoxJob::new(UnequalBox(unequal()), zeros(), box_config)),
        Box::new(ConstrainedJob::new(unequal(), zeros(), config)),
    ];
    let batch = solve_batch(
        jobs,
        ClusterSolveConfig::default(),
        ClusterCancellationToken::new(),
    )
    .unwrap();

    assert_eq!(batch.summary.converged, 2);
    for (item, expected) in batch.outcomes.iter().zip([[0.5, 5.0], [0.5, 4.0]]) {
        let (x, _) = finished(item);
        for (x, expected) in x.iter().zip(expected) {
            assert!((x - expected).abs() < 1e-3, "{x} for {expected}");
        }
    }
}
