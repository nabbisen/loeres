//! Small problems that reach every part of both kernels, over matrices that
//! count what is read of them.

use loeres::{
    BoxBounds, BoxConfig, BoxOnly, ConstrainedConfig, Dim2, DimensionKind, HasInequalities,
    LinearInequalities, MatrixAccess, NoInequalities, Objective, QuadraticObjective, SolveStatus,
    SolverError, Step, TerminationReason,
};
use loeres_backend_std::{DenseMatrix, DenseVector};

use super::watch;
use crate::model::BoxWorkspace;
use crate::solve::{ClusterExecutionContext, ConstrainedWorkspace, solve_box, solve_constrained};

pub(super) struct Counted(DenseMatrix<f64>);

impl MatrixAccess for Counted {
    type Scalar = f64;
    fn dims(&self) -> Dim2 {
        self.0.dims()
    }
    fn dimension_kind(&self) -> DimensionKind {
        self.0.dimension_kind()
    }
    fn get(&self, row: usize, col: usize) -> Result<f64, SolverError> {
        watch::read();
        self.0.get(row, col)
    }
}

fn counted(rows: usize, cols: usize, data: &[f64]) -> Counted {
    Counted(DenseMatrix::from_row_major_vec(rows, cols, data.to_vec()).unwrap())
}

/// `½ xᵀQx + cᵀx` over a box, and over `Ax ≤ b` where `A` has rows.
pub(super) struct Quadratic<K> {
    q: Counted,
    c: Vec<f64>,
    lower: Vec<f64>,
    upper: Vec<f64>,
    a: Counted,
    b: Vec<f64>,
    kind: std::marker::PhantomData<K>,
}

impl<K> QuadraticObjective for Quadratic<K> {
    type Hessian = Counted;
    fn hessian(&self) -> &Counted {
        &self.q
    }
    fn linear_term(&self) -> &[f64] {
        &self.c
    }
}

impl BoxBounds for Quadratic<NoInequalities> {
    type Inequalities = NoInequalities;
    fn lower_bounds(&self) -> &[f64] {
        &self.lower
    }
    fn upper_bounds(&self) -> &[f64] {
        &self.upper
    }
}

impl BoxBounds for Quadratic<HasInequalities> {
    type Inequalities = HasInequalities;
    fn lower_bounds(&self) -> &[f64] {
        &self.lower
    }
    fn upper_bounds(&self) -> &[f64] {
        &self.upper
    }
}

impl LinearInequalities for Quadratic<HasInequalities> {
    type Constraints = Counted;
    fn constraint_matrix(&self) -> &Counted {
        &self.a
    }
    fn constraint_rhs(&self) -> &[f64] {
        &self.b
    }
}

/// The same objective as a quadratic, told as a gradient alone: the test asks
/// it for a gradient for each variable it tries.
pub(super) struct Custom(pub(super) Quadratic<NoInequalities>);

impl Objective for Custom {
    type Scalar = f64;
    fn variables(&self) -> usize {
        self.0.c.len()
    }
    fn gradient_into(&self, x: &[f64], gradient: &mut [f64]) -> Result<(), SolverError> {
        for (i, slot) in gradient.iter_mut().enumerate() {
            let mut sum = self.0.c[i];
            for (j, &xj) in x.iter().enumerate() {
                sum += self.0.q.get(i, j)? * xj;
            }
            *slot = sum;
        }
        Ok(())
    }
}

impl BoxBounds for Custom {
    type Inequalities = NoInequalities;
    fn lower_bounds(&self) -> &[f64] {
        &self.0.lower
    }
    fn upper_bounds(&self) -> &[f64] {
        &self.0.upper
    }
}

pub(super) fn quadratic<K>(q: &[f64], c: &[f64], bound: f64, a: &[f64], b: &[f64]) -> Quadratic<K> {
    let n = c.len();
    Quadratic {
        q: counted(n, n, q),
        c: c.to_vec(),
        lower: vec![-bound; n],
        upper: vec![bound; n],
        a: counted(b.len(), n, a),
        b: b.to_vec(),
        kind: std::marker::PhantomData,
    }
}

pub(super) enum Problem {
    Box(Quadratic<NoInequalities>),
    Custom(Custom),
    Rows(Quadratic<HasInequalities>),
}

#[derive(Clone, Copy)]
pub(super) struct Settings {
    pub step: Step<f64>,
    pub max_iterations: u32,
    pub tolerance: f64,
    pub projection_tolerance: f64,
    pub sweeps: u32,
    pub max_objective_gap: Option<f64>,
}

pub(super) const DEFAULTS: Settings = Settings {
    step: Step::Uniform(0.3),
    max_iterations: 8,
    tolerance: 1e-3,
    projection_tolerance: 1e-6,
    sweeps: 40,
    max_objective_gap: None,
};

pub(super) struct Case {
    pub name: &'static str,
    pub problem: Problem,
    pub start: Vec<f64>,
    pub settings: Settings,
}

impl Case {
    /// The most a solve stopped by a work limit counts past it: what runs from
    /// one place where the limit is looked at to the next, and the bound and
    /// the violation at the point returned. By the table: at most 16 readings
    /// of the rows, 4 gradients and the prices on each variable 3 times.
    pub(super) fn overrun(&self) -> u64 {
        let n = self.start.len() as u64;
        let m = match &self.problem {
            Problem::Rows(p) => p.b.len() as u64,
            Problem::Box(_) | Problem::Custom(_) => 0,
        };
        let reading = m * (n + 8) + n + 10;
        16 * reading + 4 * (n * n + 10) + 3 * n * (m + 8)
    }

    /// `f(x)`, read past the counting.
    pub(super) fn value(&self, x: &[f64]) -> f64 {
        let (q, c) = match &self.problem {
            Problem::Box(p) => (&p.q.0, &p.c),
            Problem::Custom(p) => (&p.0.q.0, &p.0.c),
            Problem::Rows(p) => (&p.q.0, &p.c),
        };
        let mut value = 0.0;
        for (i, &xi) in x.iter().enumerate() {
            let row: f64 = x
                .iter()
                .enumerate()
                .map(|(j, &xj)| q.get(i, j).unwrap() * xj)
                .sum();
            value += xi * (0.5 * row + c[i]);
        }
        value
    }
}

/// What a solve gave, bit for bit.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Outcome {
    pub x: Vec<u64>,
    pub status: SolveStatus,
    pub termination: TerminationReason,
    pub iterations: u32,
    pub bound: Option<u64>,
    pub violation: u64,
    pub cap_hits: u32,
}

impl Outcome {
    pub(super) fn x(&self) -> Vec<f64> {
        self.x.iter().map(|&bits| f64::from_bits(bits)).collect()
    }
}

fn bits(x: &[f64]) -> Vec<u64> {
    x.iter().map(|v| v.to_bits()).collect()
}

fn boxed<P>(
    problem: &P,
    case: &Case,
    settings: &Settings,
    context: &ClusterExecutionContext,
) -> Result<Outcome, SolverError>
where
    P: BoxBounds<Scalar = f64>,
    P::Inequalities: BoxOnly,
{
    let mut x = DenseVector::from_vec(case.start.clone())?;
    let mut workspace = BoxWorkspace::new(case.start.len())?;
    let mut config = BoxConfig::new(settings.step, settings.tolerance);
    config.max_iterations = settings.max_iterations;
    config.max_objective_gap = settings.max_objective_gap;
    let record = solve_box(problem, &mut x, &mut workspace, &config, context)?;
    let report = record.report();
    Ok(Outcome {
        x: bits(x.as_slice()),
        status: report.status(),
        termination: report.termination(),
        iterations: report.iterations_executed(),
        bound: report.objective_gap_bound().map(f64::to_bits),
        violation: 0,
        cap_hits: 0,
    })
}

fn rows(
    problem: &Quadratic<HasInequalities>,
    case: &Case,
    settings: &Settings,
    context: &ClusterExecutionContext,
) -> Result<Outcome, SolverError> {
    let mut x = DenseVector::from_vec(case.start.clone())?;
    let mut workspace = ConstrainedWorkspace::new(case.start.len(), problem.b.len())?;
    let mut config = ConstrainedConfig::new(
        settings.step,
        settings.tolerance,
        settings.projection_tolerance,
    );
    config.max_iterations = settings.max_iterations;
    config.projection_max_sweeps = settings.sweeps;
    config.max_objective_gap = settings.max_objective_gap;
    let record = solve_constrained(problem, &mut x, &mut workspace, &config, context)?;
    let report = record.report();
    Ok(Outcome {
        x: bits(x.as_slice()),
        status: report.status(),
        termination: report.termination(),
        iterations: report.iterations_executed(),
        bound: report.objective_gap_bound().map(f64::to_bits),
        violation: report.max_constraint_violation().to_bits(),
        cap_hits: report.projection_cap_hits(),
    })
}

/// Solve the case with `settings`, every read of the loop checked against the
/// count. The second value is what was counted, and what was read.
pub(super) fn solve(
    case: &Case,
    settings: &Settings,
    context: &ClusterExecutionContext,
) -> (Result<Outcome, SolverError>, Option<(u64, u64)>) {
    let _ = watch::finished();
    let outcome = match &case.problem {
        Problem::Box(p) => boxed(p, case, settings, context),
        Problem::Custom(p) => boxed(p, case, settings, context),
        Problem::Rows(p) => rows(p, case, settings, context),
    };
    (outcome, watch::finished())
}

/// A custom objective in 24 variables whose first test tries every one: all
/// but the last are within the tolerance of their best value and not at it, so
/// that each is asked for a gradient.
fn many_variables() -> Case {
    const N: usize = 24;
    let mut q = vec![0.0; N * N];
    for i in 0..N {
        q[i * N + i] = 2.0;
    }
    let mut start = vec![0.5 + 1e-5; N];
    start[N - 1] = 0.0;
    Case {
        name: "custom, many variables",
        problem: Problem::Custom(Custom(quadratic(&q, &[-1.0; N], 1.0, &[], &[]))),
        start,
        settings: Settings {
            step: Step::Uniform(1e-9),
            max_iterations: 2,
            ..DEFAULTS
        },
    }
}

/// A linear program of two rows whose projection is loose: its prices do not
/// pass the test, and refined ones do, after more passes than one.
fn refinement_converges() -> Case {
    let a = [1.0, 3.0, 1.0, 0.0];
    let problem = quadratic(&[0.0; 4], &[-2.0, -1.0], 1.0, &a, &[0.5, 0.5]);
    Case {
        name: "rows, converged by refinement",
        problem: Problem::Rows(problem),
        start: vec![0.0; 2],
        settings: Settings {
            step: Step::Uniform(1.0),
            max_iterations: 6,
            projection_tolerance: 1e-2,
            sweeps: 5,
            ..DEFAULTS
        },
    }
}

/// A quadratic in three variables whose minimizer is inside some bounds and at
/// others.
const Q: [f64; 9] = [2.0, 0.5, 0.0, 0.5, 2.0, 0.5, 0.0, 0.5, 1.0];
const C: [f64; 3] = [-2.0, -3.0, 0.5];
/// `x₀ + x₁ ≤ 1` and `x₁ − x₂ ≤ 0.5`.
const A: [f64; 6] = [1.0, 1.0, 0.0, 0.0, 1.0, -1.0];
const B: [f64; 2] = [1.0, 0.5];

fn case(name: &'static str, problem: Problem, settings: Settings) -> Case {
    Case {
        name,
        problem,
        start: vec![0.0; 3],
        settings,
    }
}

pub(super) fn all() -> Vec<Case> {
    let plain = || Problem::Box(quadratic(&Q, &C, 1.0, &[], &[]));
    let custom = || Problem::Custom(Custom(quadratic(&Q, &C, 1.0, &[], &[])));
    let rows = |a: &[f64], b: &[f64]| Problem::Rows(quadratic(&Q, &C, 1.0, a, b));
    let with = |change: fn(&mut Settings)| {
        let mut settings = DEFAULTS;
        change(&mut settings);
        settings
    };
    vec![
        many_variables(),
        refinement_converges(),
        case("box", plain(), DEFAULTS),
        case("box, converging", plain(), with(|s| s.max_iterations = 40)),
        case(
            "box, a step per variable",
            plain(),
            with(|s| s.step = Step::PerVariable),
        ),
        case(
            "box, a gap asked",
            plain(),
            with(|s| s.max_objective_gap = Some(1e-2)),
        ),
        case("custom", custom(), DEFAULTS),
        case(
            "custom, converging",
            custom(),
            with(|s| {
                s.max_iterations = 40;
                s.tolerance = 1e-2;
            }),
        ),
        // Every step is within the tolerance, so every test of the custom
        // objective is made in full.
        case(
            "custom, stopped at once",
            custom(),
            with(|s| s.step = Step::Uniform(1e-6)),
        ),
        // The constrained kernel over no rows takes the box step, and has no
        // sweep to be stopped in.
        case("no rows", rows(&[], &[]), DEFAULTS),
        case("rows", rows(&A, &B), DEFAULTS),
        case(
            "rows, converging",
            rows(&A, &B),
            with(|s| s.max_iterations = 40),
        ),
        case(
            "rows, a sweep cap of 1",
            rows(&A, &B),
            with(|s| s.sweeps = 1),
        ),
        // Every step is within the tolerance and no test passes, so the prices
        // are refined at every iteration.
        case(
            "rows, refined at every iteration",
            rows(&A, &B),
            with(|s| s.step = Step::Uniform(1e-6)),
        ),
        case(
            "rows, a step per variable",
            rows(&A, &B),
            with(|s| s.step = Step::PerVariable),
        ),
        case(
            "rows, a gap asked",
            rows(&A, &B),
            with(|s| {
                s.max_iterations = 40;
                s.max_objective_gap = Some(1e-2);
            }),
        ),
        // `x₀ + x₁ ≤ −3` on `±1`: empty, and proved at a sweep of the first
        // projection.
        case(
            "rows, empty",
            rows(&[1.0, 1.0, 0.0], &[-3.0]),
            with(|s| s.sweeps = 70),
        ),
        // Nearly parallel rows, and a cap too low to hold them.
        case(
            "rows, held and not met",
            rows(&[1.0, 1.0, 0.0, 1.0, 1.001, 0.0], &[0.5, 0.5]),
            with(|s| {
                s.sweeps = 12;
                s.max_iterations = 5;
            }),
        ),
    ]
}
