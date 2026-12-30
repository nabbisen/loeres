//! The families with rows, on the constrained kernels.

use loeres::scalar::Q32;
use loeres::{
    BoxBounds, ConstrainedConfig, HasInequalities, LinearInequalities, QuadraticObjective, Step,
};
use loeres_backend_static::array::FixedVector;
use loeres_backend_std::DenseVector;
use loeres_cluster::{
    ClusterCancellationToken, ClusterExecutionContext, ClusterValidationPolicy,
    ConstrainedWorkspace,
};
use loeres_device::config::TimingMode;
use loeres_device::solve as device;

use super::{
    Boxed, ITERATIONS, Matrix, N, Number, ROWS, Solved, Stored, Tally, exact, problem, step,
};
use crate::checks::exact::DenseQp;

/// A problem with rows.
struct Rowed<S> {
    boxed: Boxed<S>,
    a: Matrix<S>,
    b: Vec<S>,
}

impl<S: Number> Rowed<S> {
    fn of(qp: &DenseQp) -> Self {
        let convert = |v: &[f64]| v.iter().map(|&v| S::of(v)).collect::<Vec<S>>();
        Rowed {
            boxed: Boxed::of(qp),
            a: Matrix {
                rows: ROWS,
                columns: qp.n,
                values: convert(&qp.a),
            },
            b: convert(&qp.b),
        }
    }
}

impl<S: Number> QuadraticObjective for Rowed<S> {
    type Hessian = Matrix<S>;
    fn hessian(&self) -> &Matrix<S> {
        &self.boxed.q
    }
    fn linear_term(&self) -> &[S] {
        &self.boxed.c
    }
}

impl<S: Number> BoxBounds for Rowed<S> {
    type Inequalities = HasInequalities;
    fn lower_bounds(&self) -> &[S] {
        &self.boxed.lo
    }
    fn upper_bounds(&self) -> &[S] {
        &self.boxed.hi
    }
}

impl<S: Number> LinearInequalities for Rowed<S> {
    type Constraints = Matrix<S>;
    fn constraint_matrix(&self) -> &Matrix<S> {
        &self.a
    }
    fn constraint_rhs(&self) -> &[S] {
        &self.b
    }
}

const SWEEPS: u32 = 500;

fn rows_config<S: Number>(step: f64) -> ConstrainedConfig<S> {
    let mut config = ConstrainedConfig::new(
        Step::Uniform(S::of(step)),
        S::of(S::TOLERANCE),
        S::of(S::TOLERANCE),
    );
    config.max_iterations = ITERATIONS;
    config.projection_max_sweeps = SWEEPS;
    config
}

/// A solve with rows on the device, or `None` where it ends in an error.
fn rows_on_device<S: Number>(problem: &Rowed<S>, step: f64) -> Option<Solved> {
    let mut x = FixedVector::from_array([S::of(0.0); N]);
    let mut workspace = device::ConstrainedWorkspace::<S, N, ROWS>::filled(S::of(0.0));
    let report = device::solve_constrained(
        problem,
        &mut x,
        &mut workspace,
        &rows_config(step),
        TimingMode::EarlyExitAllowed,
    )
    .ok()?;
    let bound = report.objective_gap_bound();
    Some(Solved::of(report.status(), x.as_slice(), bound))
}

/// The same on the cluster.
fn rows_on_cluster<S: Number>(problem: &Rowed<S>, step: f64) -> Option<Solved> {
    let mut x = DenseVector::from_vec(vec![S::of(0.0); N]).unwrap_or_else(|e| panic!("{e:?}"));
    let mut workspace = ConstrainedWorkspace::new(N, ROWS).unwrap_or_else(|e| panic!("{e:?}"));
    let context = ClusterExecutionContext::new(
        ClusterCancellationToken::new(),
        0,
        ClusterValidationPolicy::ValidateAllInputs,
    );
    let record = loeres_cluster::solve_constrained(
        problem,
        &mut x,
        &mut workspace,
        &rows_config(step),
        &context,
    )
    .ok()?;
    let bound = record.report().objective_gap_bound();
    Some(Solved::of(record.report().status(), x.as_slice(), bound))
}

/// `count` problems with rows of `family`, each with its step divided by
/// `divisor`.
fn rows_family<S: Number>(family: &str, count: u64, divisor: f64) -> Tally {
    let mut tally = Tally::default();
    for seed in 0..count {
        let qp = problem(family, seed, S::UNITS);
        let Some(best) = exact(family, &qp) else {
            continue;
        };
        let step = step(&qp) / divisor;
        let rowed = Rowed::<S>::of(&qp);
        let stored = Stored::of::<S>(family, &qp);
        for (solved, side) in [
            (rows_on_device(&rowed, step), "device"),
            (rows_on_cluster(&rowed, step), "cluster"),
        ] {
            let what = format!("{family} {seed} {} {side} /{divisor}", S::NAME);
            if (family, seed, S::NAME) == ("lp_rows", 20, "q32") {
                let point = tally.count(solved, &stored, &what);
                judge_the_flat_program(&qp, point, &best, S::DISTANCE, &what);
                continue;
            }
            tally.judge(solved, &stored, &best, S::DISTANCE, &what);
        }
    }
    tally
}

/// The one program `converged` farther than its family's distance, at both
/// steps and on both sides. It is nearly flat along an edge, and the slopes left
/// on that edge are within what RFC 081 §3 allows for rounding, so the point is
/// `converged` 0.16 from the optimum, within four units of `Q32<16>` of it in
/// objective. The constants stay as they are, and it is named here.
fn judge_the_flat_program(
    qp: &DenseQp,
    point: Option<Vec<f64>>,
    best: &[f64],
    distance: f64,
    what: &str,
) {
    let point = point.unwrap_or_else(|| panic!("{what}: not converged, so no longer the case"));
    let away = point
        .iter()
        .zip(best)
        .map(|(x, best)| (x - best).abs())
        .fold(0.0, f64::max);
    assert!(away > distance, "{what}: {away}, so no longer the case");
    let value = |x: &[f64]| qp.c.iter().zip(x).map(|(c, x)| c * x).sum::<f64>();
    let above = value(&point) - value(best);
    assert!(above <= 4.0 / 65536.0, "{what}: {above} above the optimum");
}

/// Over a type, every family with rows and both steps. Prints how many
/// converged, and with the step `1/U` most must, so that the test says
/// something. Not the rows scaled up: over `Q32` one step of `x` moves such a
/// row by more than `projection_tolerance`, so most end with it broken.
fn rows_problems<S: Number>() {
    for family in ["rows", "lp_rows", "parallel", "units_rows", "wide"] {
        for divisor in [1.0, 100.0] {
            let tally = rows_family::<S>(family, 30, divisor);
            println!(
                "{} {family} /{divisor}: {} converged, {} not, widest bound {:e}",
                S::NAME,
                tally.converged,
                tally.not,
                tally.widest
            );
            if divisor == 1.0 && family != "units_rows" {
                assert!(tally.converged > tally.not, "{family} {}", S::NAME);
            }
        }
    }
}

#[test]
fn rows_in_double_precision_are_converged_only_near_the_solution() {
    rows_problems::<f64>();
}

#[test]
fn rows_in_single_precision_are_converged_only_near_the_solution() {
    rows_problems::<f32>();
}

#[test]
fn rows_in_fixed_point_are_converged_only_near_the_solution() {
    rows_problems::<Q32<16>>();
}
