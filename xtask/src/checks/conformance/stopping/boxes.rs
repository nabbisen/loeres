//! The families without rows, on the box kernels.

use loeres::scalar::Q32;
use loeres::{
    BoxBounds, BoxConfig, NoInequalities, Objective, QuadraticObjective, SolverError, Step,
};
use loeres_backend_static::array::FixedVector;
use loeres_backend_std::DenseVector;
use loeres_cluster::{
    BoxWorkspace, ClusterCancellationToken, ClusterExecutionContext, ClusterValidationPolicy,
};
use loeres_device::config::TimingMode;
use loeres_device::solve as device;

use super::{Boxed, ITERATIONS, N, Number, Solved, Stored, Tally, exact, problem, step};

/// The same function told only through its gradient.
struct Custom<S>(Boxed<S>);

impl<S: Number> Objective for Custom<S> {
    type Scalar = S;
    fn variables(&self) -> usize {
        N
    }
    fn gradient_into(&self, x: &[S], gradient: &mut [S]) -> Result<(), SolverError> {
        self.0.quadratic_gradient_into(x, gradient)
    }
}

impl<S: Number> BoxBounds for Custom<S> {
    type Inequalities = NoInequalities;
    fn lower_bounds(&self) -> &[S] {
        &self.0.lo
    }
    fn upper_bounds(&self) -> &[S] {
        &self.0.hi
    }
}

/// A solve on the device.
fn on_device<P, S>(problem: &P, step: f64) -> Option<Solved>
where
    P: BoxBounds<Scalar = S, Inequalities = NoInequalities>,
    S: Number,
{
    let mut x = FixedVector::from_array([S::of(0.0); N]);
    let mut workspace = device::BoxWorkspace::filled(S::of(0.0));
    let mut config = BoxConfig::new(Step::Uniform(S::of(step)), S::of(S::TOLERANCE));
    config.max_iterations = ITERATIONS;
    let report = device::solve_box(
        problem,
        &mut x,
        &mut workspace,
        &config,
        TimingMode::EarlyExitAllowed,
    )
    .unwrap_or_else(|error| panic!("{error:?}"));
    let bound = report.objective_gap_bound();
    Some(Solved::of(report.status(), x.as_slice(), bound))
}

/// A solve on the cluster.
fn on_cluster<P, S>(problem: &P, step: f64) -> Option<Solved>
where
    P: BoxBounds<Scalar = S, Inequalities = NoInequalities>,
    S: Number,
{
    let mut x = DenseVector::from_vec(vec![S::of(0.0); N]).unwrap_or_else(|e| panic!("{e:?}"));
    let mut workspace = BoxWorkspace::new(N).unwrap_or_else(|e| panic!("{e:?}"));
    let mut config = BoxConfig::new(Step::Uniform(S::of(step)), S::of(S::TOLERANCE));
    config.max_iterations = ITERATIONS;
    let context = ClusterExecutionContext::new(
        ClusterCancellationToken::new(),
        0,
        ClusterValidationPolicy::ValidateAllInputs,
    );
    let record = loeres_cluster::solve_box(problem, &mut x, &mut workspace, &config, &context)
        .unwrap_or_else(|error| panic!("{error:?}"));
    let bound = record.report().objective_gap_bound();
    Some(Solved::of(record.report().status(), x.as_slice(), bound))
}

/// `count` problems of `family`, each with its step divided by `divisor`.
fn box_family<S: Number>(family: &str, count: u64, divisor: f64) -> Tally {
    let mut tally = Tally::default();
    for seed in 0..count {
        let qp = problem(family, seed, S::UNITS);
        let Some(best) = exact(family, &qp) else {
            continue;
        };
        let step = step(&qp) / divisor;
        let quadratic = Boxed::<S>::of(&qp);
        let custom = Custom(Boxed::<S>::of(&qp));
        let stored = Stored::of::<S>(family, &qp);
        for (solved, kind) in [
            (on_device(&quadratic, step), "device quadratic"),
            (on_cluster(&quadratic, step), "cluster quadratic"),
            (on_device(&custom, step), "device custom"),
            (on_cluster(&custom, step), "cluster custom"),
        ] {
            let what = format!("{family} {seed} {} {kind} /{divisor}", S::NAME);
            tally.judge(solved, &stored, &best, S::DISTANCE, &what);
        }
    }
    tally
}

/// Over a type, both families and both steps. With the step `1/U` most solves
/// must converge, so that the test says something.
fn box_problems<S: Number>() {
    for family in ["box", "lp"] {
        for divisor in [1.0, 100.0] {
            let tally = box_family::<S>(family, 30, divisor);
            println!(
                "{} {family} /{divisor}: {} converged, {} not, widest bound {:e}",
                S::NAME,
                tally.converged,
                tally.not,
                tally.widest
            );
            if divisor == 1.0 {
                assert!(tally.converged > 2 * tally.not, "{family} {}", S::NAME);
            }
        }
    }
}

#[test]
fn box_problems_in_double_precision_are_converged_only_near_the_solution() {
    box_problems::<f64>();
}

#[test]
fn box_problems_in_single_precision_are_converged_only_near_the_solution() {
    box_problems::<f32>();
}

#[test]
fn box_problems_in_fixed_point_are_converged_only_near_the_solution() {
    box_problems::<Q32<16>>();
}
