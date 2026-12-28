use super::*;

#[test]
fn job_runs_converging_problem_through_solve_batch() {
    let p = Quadratic {
        weights: vec![1.0, 1.0],
        centers: vec![3.0, -2.0],
        lo: dv(&[-10.0, -10.0]),
        hi: dv(&[10.0, 10.0]),
        alpha: 0.5,
    };
    let config = stepped(&p, &cfg(1000, 1e-9));
    let job = BoxJob::new(p, dv(&[0.0, 0.0]), config);
    let jobs: Vec<Box<dyn ClusterJob<f64>>> = vec![Box::new(job)];
    let report = solve_batch(
        jobs,
        ClusterSolveConfig::default(),
        ClusterCancellationToken::new(),
    )
    .unwrap();
    assert_eq!(report.summary.solved_converged, 1);
    assert_eq!(report.summary.failed, 0);
}

#[test]
fn job_maps_cancellation_to_cancelled_outcome() {
    let cancel = ClusterCancellationToken::new();
    cancel.cancel();
    let p = Quadratic {
        weights: vec![1.0],
        centers: vec![1.0],
        lo: dv(&[-1.0]),
        hi: dv(&[1.0]),
        alpha: 0.5,
    };
    let config = stepped(&p, &cfg(10, 1e-9));
    let job = BoxJob::new(p, dv(&[0.0]), config);
    let jobs: Vec<Box<dyn ClusterJob<f64>>> = vec![Box::new(job)];
    let report = solve_batch(jobs, ClusterSolveConfig::default(), cancel).unwrap();
    assert_eq!(report.summary.cancelled, 1);
}

/// No variables, which no workspace can be built for.
struct Empty;

impl Objective for Empty {
    type Scalar = f64;
    fn variables(&self) -> usize {
        0
    }
    fn gradient_into(&self, _: &[f64], _: &mut [f64]) -> Result<(), SolverError> {
        Ok(())
    }
}

impl BoxBounds for Empty {
    type Inequalities = NoInequalities;
    fn lower_bounds(&self) -> &[f64] {
        &[]
    }
    fn upper_bounds(&self) -> &[f64] {
        &[]
    }
}

#[test]
fn a_job_checks_cancellation_and_config_before_the_size() {
    let config = BoxConfig::new(Step::Uniform(0.5), -1.0);
    let job = BoxJob::new(Empty, dv(&[0.0]), config);
    let ctx = |cancel| {
        ClusterExecutionContext::new(cancel, 0, ClusterValidationPolicy::ValidateAllInputs)
    };
    let fault = InputFault::new(Input::Tolerance, Fault::Negative);
    assert!(matches!(
        job.run_boxed(&ctx(ClusterCancellationToken::new())),
        BatchItemOutcome::Failed { error } if error == SolverError::InvalidInput(fault)
    ));

    let cancel = ClusterCancellationToken::new();
    cancel.cancel();
    assert!(matches!(
        job.run_boxed(&ctx(cancel)),
        BatchItemOutcome::Failed {
            error: SolverError::Cancelled
        }
    ));
}
