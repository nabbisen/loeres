//! RFC 081 §6, §0.10, §0.11: `Step::PerVariable` on both sides. The first
//! example of §1, variables without curvature, variables with no room, and what
//! is refused.

use loeres::scalar::Q32;
use loeres::validation::{TrustToken, TrustedByCaller, ValidationScope};
use loeres::{
    BoxBounds, BoxConfig, ConstrainedConfig, Fault, Input, InputFault, NoInequalities, Objective,
    SolveStatus, SolverError, Step,
};
use loeres_backend_static::array::FixedVector;
use loeres_backend_std::DenseVector;
use loeres_cluster::{
    BoxWorkspace, ClusterCancellationToken, ClusterExecutionContext, ClusterValidationPolicy,
    ConstrainedWorkspace,
};
use loeres_device::config::TimingMode;
use loeres_device::solve as device;

use super::rows::Rowed;
use super::{Boxed, Matrix, Number};
use crate::checks::exact::DenseQp;

const ITERATIONS: u32 = 1000;

/// What a solve answered, and `x` after it, after an error too.
type Answer = (Result<SolveStatus, SolverError>, Vec<f64>);

fn context() -> ClusterExecutionContext {
    ClusterExecutionContext::new(
        ClusterCancellationToken::new(),
        0,
        ClusterValidationPolicy::ValidateAllInputs,
    )
}

/// A box solve on the device and on the cluster, from `start`.
fn box_solves<P, S, const N: usize>(problem: &P, step: Step<S>, start: [f64; N]) -> [Answer; 2]
where
    P: BoxBounds<Scalar = S, Inequalities = NoInequalities>,
    S: Number,
{
    let mut config = BoxConfig::new(step, S::of(S::TOLERANCE));
    config.max_iterations = ITERATIONS;
    let back = |x: &[S]| x.iter().map(|v| v.value()).collect::<Vec<f64>>();

    let mut x = FixedVector::from_array(start.map(S::of));
    // Whatever the workspace holds, the objective's buffer arrives as zeros.
    let mut workspace = device::BoxWorkspace::filled(S::of(7.0));
    let timing = TimingMode::EarlyExitAllowed;
    let report = device::solve_box(problem, &mut x, &mut workspace, &config, timing);
    let on_device = (report.map(|r| r.status()), back(x.as_slice()));

    let mut x = DenseVector::from_vec(start.map(S::of).to_vec()).expect("not empty");
    let mut workspace = BoxWorkspace::new(N).expect("not empty");
    // The second solve of one workspace is the one that is looked at.
    let mut before = x.clone();
    let _ = loeres_cluster::solve_box(problem, &mut before, &mut workspace, &config, &context());
    let record = loeres_cluster::solve_box(problem, &mut x, &mut workspace, &config, &context());
    let on_cluster = (record.map(|r| r.report().status()), back(x.as_slice()));
    [on_device, on_cluster]
}

/// A constrained solve on the device and on the cluster, from `start`.
fn rows_solves<S, const N: usize, const M: usize>(
    problem: &Rowed<S>,
    step: Step<S>,
    start: [f64; N],
) -> [Answer; 2]
where
    S: Number,
{
    let tolerance = S::of(S::TOLERANCE);
    let mut config = ConstrainedConfig::new(step, tolerance, tolerance);
    config.max_iterations = ITERATIONS;
    config.projection_max_sweeps = 1000;
    let back = |x: &[S]| x.iter().map(|v| v.value()).collect::<Vec<f64>>();

    let mut x = FixedVector::from_array(start.map(S::of));
    let mut workspace = device::ConstrainedWorkspace::<S, N, M>::filled(S::of(7.0));
    let timing = TimingMode::EarlyExitAllowed;
    let report = device::solve_constrained(problem, &mut x, &mut workspace, &config, timing);
    let on_device = (report.map(|r| r.status()), back(x.as_slice()));

    let mut x = DenseVector::from_vec(start.map(S::of).to_vec()).expect("not empty");
    let mut workspace = ConstrainedWorkspace::new(N, M).expect("not empty");
    let record =
        loeres_cluster::solve_constrained(problem, &mut x, &mut workspace, &config, &context());
    let on_cluster = (record.map(|r| r.report().status()), back(x.as_slice()));
    [on_device, on_cluster]
}

fn assert_solved(answers: &[Answer; 2], best: &[f64], distance: f64, what: &str) {
    for (side, (status, x)) in ["device", "cluster"].iter().zip(answers) {
        assert_eq!(*status, Ok(SolveStatus::Converged), "{what} {side}: {x:?}");
        for (x_j, best_j) in x.iter().zip(best) {
            assert!(
                (x_j - best_j).abs() <= distance,
                "{what} {side}: {x:?} for {best:?}"
            );
        }
    }
}

/// A diagonal `Q` and a cost, in the box `[lower, upper]`.
fn diagonal(q: &[f64], c: &[f64], lower: &[f64], upper: &[f64]) -> DenseQp {
    let n = c.len();
    let mut full = vec![0.0; n * n];
    for (j, &value) in q.iter().enumerate() {
        full[j * n + j] = value;
    }
    DenseQp {
        n,
        q: full,
        c: c.to_vec(),
        lower: lower.to_vec(),
        upper: upper.to_vec(),
        a: Vec::new(),
        b: Vec::new(),
    }
}

fn rowed<S: Number>(qp: &DenseQp, a: &[f64], b: &[f64]) -> Rowed<S> {
    Rowed {
        boxed: Boxed::of(qp),
        a: Matrix {
            rows: b.len(),
            columns: qp.n,
            values: a.iter().map(|&v| S::of(v)).collect(),
        },
        b: b.iter().map(|&v| S::of(v)).collect(),
    }
}

/// §1's first example, `Q = diag(1e6, 1e-6)` with its minimum at `(1, 1)`, and
/// with the row `x₀ + x₁ ≤ 3/2`, which moves the second variable to ½. One step
/// for both, `1/U`, does not converge. Fixed point holds neither curvature.
#[test]
fn variables_in_different_units_are_solved_by_a_step_each() {
    let qp = diagonal(&[1e6, 1e-6], &[-1e6, -1e-6], &[-10.0; 2], &[10.0; 2]);
    let boxed = Boxed::<f64>::of(&qp);
    let stiffest = Step::Uniform(1e-6);
    for (status, x) in box_solves(&boxed, stiffest, [0.0; 2]) {
        assert_eq!(status, Ok(SolveStatus::NotConverged), "{x:?}");
    }
    let each = box_solves(&boxed, Step::PerVariable, [0.0; 2]);
    assert_solved(&each, &[1.0, 1.0], 1e-9, "box");

    let problem = rowed::<f64>(&qp, &[1.0, 1.0], &[1.5]);
    for (status, x) in rows_solves::<_, 2, 1>(&problem, stiffest, [0.0; 2]) {
        assert_eq!(status, Ok(SolveStatus::NotConverged), "{x:?}");
    }
    let each = rows_solves::<_, 2, 1>(&problem, Step::PerVariable, [0.0; 2]);
    assert_solved(&each, &[1.0, 0.5], 1e-6, "row");
}

/// `½x₀² − 3x₀ + s` with `x₀ − s ≤ 1`: a slack `s` in a box of width `1e4`,
/// without curvature. The minimum is at `(2, 1)`.
fn a_slack<S: Number>() {
    let qp = diagonal(&[1.0, 0.0], &[-3.0, 1.0], &[-10.0, 0.0], &[10.0, 1e4]);
    let problem = rowed::<S>(&qp, &[1.0, -1.0], &[1.0]);
    let answers = rows_solves::<_, 2, 1>(&problem, Step::PerVariable, [0.0; 2]);
    assert_solved(&answers, &[2.0, 1.0], S::DISTANCE, S::NAME);
}

#[test]
fn a_slack_in_a_wide_box_is_solved() {
    a_slack::<f64>();
    a_slack::<f32>();
    a_slack::<Q32<16>>();
}

/// A variable with a cost and no curvature goes to its bound in one step, the
/// width of its box over its cost: a step of 1 would take 5,000. One with
/// neither stays where it started.
fn a_linear_variable<S: Number>() {
    let qp = diagonal(
        &[2.0, 0.0, 0.0],
        &[-2.0, -1.0, 0.0],
        &[-5000.0; 3],
        &[5000.0; 3],
    );
    let answers = box_solves(&Boxed::<S>::of(&qp), Step::PerVariable, [0.0, 0.0, 0.25]);
    assert_solved(&answers, &[1.0, 5000.0, 0.25], S::DISTANCE, S::NAME);
}

#[test]
fn a_linear_variable_in_a_box_solve_reaches_its_bound() {
    a_linear_variable::<f64>();
    a_linear_variable::<f32>();
    a_linear_variable::<Q32<16>>();
}

/// `lo = hi` for a variable with curvature and for one without: each stays, and
/// the free one is solved, with a row and without.
fn fixed_variables<S: Number>() {
    let qp = diagonal(
        &[4.0, 0.0, 1.0],
        &[-8.0, -1.0, -2.0],
        &[0.5, 1.0, -10.0],
        &[0.5, 1.0, 10.0],
    );
    let start = [0.5, 1.0, 0.0];
    let answers = box_solves(&Boxed::<S>::of(&qp), Step::PerVariable, start);
    assert_solved(&answers, &[0.5, 1.0, 2.0], S::DISTANCE, S::NAME);
    let problem = rowed::<S>(&qp, &[1.0, 1.0, 1.0], &[2.5]);
    let answers = rows_solves::<_, 3, 1>(&problem, Step::PerVariable, start);
    assert_solved(&answers, &[0.5, 1.0, 1.0], S::DISTANCE, S::NAME);
}

#[test]
fn a_variable_with_no_room_stays_where_it_is() {
    fixed_variables::<f64>();
    fixed_variables::<f32>();
    fixed_variables::<Q32<16>>();
}

/// `½Σ(x − 1)²` told only by its gradient, writing `steps` where it has any.
struct Custom {
    lower: [f64; 2],
    upper: [f64; 2],
    steps: Option<[f64; 2]>,
}

impl Custom {
    fn writing(steps: Option<[f64; 2]>) -> Self {
        Custom {
            lower: [-10.0; 2],
            upper: [10.0; 2],
            steps,
        }
    }
}

impl Objective for Custom {
    type Scalar = f64;
    fn variables(&self) -> usize {
        2
    }
    fn gradient_into(&self, x: &[f64], gradient: &mut [f64]) -> Result<(), SolverError> {
        for (g, x) in gradient.iter_mut().zip(x) {
            *g = x - 1.0;
        }
        Ok(())
    }
    fn per_variable_steps_into(&self, steps: &mut [f64]) -> Result<(), SolverError> {
        match self.steps {
            // The buffer arrives holding zeros: only what is meant is written.
            Some(mine) => {
                for (step, mine) in steps.iter_mut().zip(mine) {
                    assert_eq!(*step, 0.0);
                    *step = mine;
                }
                Ok(())
            }
            None => Err(SolverError::InvalidInput(InputFault::new(
                Input::Step,
                Fault::Unavailable,
            ))),
        }
    }
}

impl BoxBounds for Custom {
    type Inequalities = NoInequalities;
    fn lower_bounds(&self) -> &[f64] {
        &self.lower
    }
    fn upper_bounds(&self) -> &[f64] {
        &self.upper
    }
}

/// A custom objective that says nothing of steps.
struct Silent(Custom);

impl Objective for Silent {
    type Scalar = f64;
    fn variables(&self) -> usize {
        2
    }
    fn gradient_into(&self, x: &[f64], gradient: &mut [f64]) -> Result<(), SolverError> {
        self.0.gradient_into(x, gradient)
    }
}

impl BoxBounds for Silent {
    type Inequalities = NoInequalities;
    fn lower_bounds(&self) -> &[f64] {
        &self.0.lower
    }
    fn upper_bounds(&self) -> &[f64] {
        &self.0.upper
    }
}

fn assert_refused(answers: &[Answer; 2], error: SolverError, start: &[f64]) {
    for (side, (status, x)) in ["device", "cluster"].iter().zip(answers) {
        assert_eq!(*status, Err(error), "{side}");
        assert_eq!(x, start, "{side}: x was written");
    }
}

fn invalid(fault: InputFault) -> SolverError {
    SolverError::InvalidInput(fault)
}

#[test]
fn an_objective_without_steps_is_refused() {
    let problem = Silent(Custom::writing(None));
    let answers = box_solves(&problem, Step::PerVariable, [0.25, -0.5]);
    let fault = InputFault::new(Input::Step, Fault::Unavailable);
    assert_refused(&answers, invalid(fault), &[0.25, -0.5]);
}

#[test]
fn a_custom_objective_s_steps_are_checked_and_used() {
    let start = [0.25, -0.5];
    let run = |steps| box_solves(&Custom::writing(Some(steps)), Step::PerVariable, start);
    let negative = InputFault::new(Input::Step, Fault::Negative).at_element(1);
    assert_refused(&run([1.0, -1.0]), invalid(negative), &start);
    let not_finite = InputFault::new(Input::Step, Fault::NotFinite).at_element(0);
    for bad in [f64::NAN, f64::INFINITY] {
        let error = SolverError::NonFiniteInput(not_finite);
        assert_refused(&run([bad, 1.0]), error, &start);
    }
    assert_solved(&run([1.0, 0.5]), &[1.0, 1.0], 1e-9, "its own steps");
    // Zero leaves it to the solve, which asks a custom objective nothing more
    // and takes 1.
    assert_solved(&run([0.0, -0.0]), &[1.0, 1.0], 1e-9, "no steps of its own");
}

/// The step is made after every refusal a solve with one step makes.
#[test]
fn an_earlier_refusal_keeps_its_place() {
    let mut problem = Silent(Custom::writing(None));
    problem.0.lower[1] = 20.0;
    let answers = box_solves(&problem, Step::PerVariable, [0.0; 2]);
    let fault = InputFault::new(Input::LowerBound, Fault::LowerAboveUpper).at_element(1);
    assert_refused(&answers, invalid(fault), &[0.0; 2]);
}

/// Over `Q32<16>`: a curvature of one unit has a step of `65536`, past the
/// range; a row of `100` on a step of `10` has a norm of `1e5`; and a
/// coefficient of one unit times a step below one is zero.
#[test]
fn what_the_type_cannot_hold_is_refused_and_x_is_untouched() {
    type Q = Q32<16>;
    let unit = 1.0 / 65536.0;
    let start = [0.5, -0.25];
    let step_of = |j| invalid(InputFault::new(Input::Step, Fault::NotRepresentable).at_element(j));
    let norm_of = |i| invalid(InputFault::new(Input::Step, Fault::NotRepresentable).at_row(i));

    let flat = diagonal(&[1.0, unit], &[-1.0, -1.0], &[-1.0; 2], &[1.0; 2]);
    let answers = box_solves(&Boxed::<Q>::of(&flat), Step::PerVariable, start);
    assert_refused(&answers, step_of(1), &start);
    let problem = rowed::<Q>(&flat, &[1.0, 1.0], &[1.0]);
    let answers = rows_solves::<_, 2, 1>(&problem, Step::PerVariable, start);
    assert_refused(&answers, step_of(1), &start);

    // The rows' norms, `‖a‖²`, fit: one step of 1 solves past this.
    let shallow = diagonal(&[0.1, 1.0], &[-0.01, -1.0], &[-1.0; 2], &[1.0; 2]);
    let problem = rowed::<Q>(&shallow, &[0.0, 1.0, 100.0, 0.0], &[1.0, 50.0]);
    let answers = rows_solves::<_, 2, 2>(&problem, Step::PerVariable, start);
    assert_refused(&answers, norm_of(1), &start);

    let steep = diagonal(&[1000.0, 1000.0], &[-1.0, -1.0], &[-1.0; 2], &[1.0; 2]);
    let problem = rowed::<Q>(&steep, &[1.0 / 256.0, 0.0], &[1.0]);
    let answers = rows_solves::<_, 2, 1>(&problem, Step::PerVariable, start);
    assert_refused(&answers, norm_of(0), &start);
}

/// A policy that vouches for finite values the problem does not have: with
/// either step the solve ends in the numerical domain, and `x` stays.
#[test]
fn a_value_vouched_for_and_not_finite_ends_the_same_with_either_step() {
    let trust = TrustedByCaller::caller_assertion(ValidationScope::ALL, TrustToken::new(1), None);
    let trusting = ClusterExecutionContext::new(
        ClusterCancellationToken::new(),
        0,
        ClusterValidationPolicy::TrustedByCaller(trust),
    );
    let start = [0.25, -0.5];
    let qp = diagonal(&[4.0, 2.0], &[-1.0, -1.0], &[-1.0; 2], &[1.0; 2]);
    let nan = f64::NAN;
    type Spoil = fn(&mut Rowed<f64>, f64);
    let spoils: [(&str, Spoil); 7] = [
        ("Q diagonal", |p, v| p.boxed.q.values[3] = v),
        ("Q coupling", |p, v| {
            p.boxed.q.values[1] = v;
            p.boxed.q.values[2] = v;
        }),
        ("c", |p, v| p.boxed.c[1] = v),
        ("A", |p, v| p.a.values[1] = v),
        ("b", |p, v| p.b[0] = v),
        ("lower", |p, v| p.boxed.lo[1] = v),
        ("upper", |p, v| p.boxed.hi[1] = v),
    ];
    for (what, spoil) in spoils {
        let mut problem = rowed::<f64>(&qp, &[1.0, 1.0], &[1.0]);
        spoil(&mut problem, nan);
        let answers = [Step::Uniform(0.25), Step::PerVariable].map(|step| {
            let config = ConstrainedConfig::new(step, 1e-9, 1e-9);
            let mut x = DenseVector::from_vec(start.to_vec()).expect("not empty");
            let mut workspace = ConstrainedWorkspace::new(2, 1).expect("not empty");
            let solve = loeres_cluster::solve_constrained;
            let record = solve(&problem, &mut x, &mut workspace, &config, &trusting);
            (record.map(|r| r.report().status()), x.as_slice().to_vec())
        });
        assert_eq!(answers[0].0, Err(SolverError::NumericalDomain), "{what}");
        assert_eq!(answers[0], answers[1], "{what}");
        assert_eq!(answers[0].1, start, "{what}");
    }
}
