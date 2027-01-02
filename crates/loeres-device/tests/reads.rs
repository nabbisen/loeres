//! How much of `Q` and `A` a device solve reads (RFC 083 §3.6, Amendment 2):
//! a device has no clock and takes no limit, and its configuration bounds its
//! work. At most, for each iteration, two gradients' work and
//! `4 × projection_max_sweeps + 128` readings of the rows, and for a custom
//! objective two gradients a variable; and one gradient more before the first.
//!
//! A gradient is `n·n + 10`, and a reading of the rows `m·(n + 8) + n + 10`.

#![cfg(feature = "owned-arrays")]

use std::cell::Cell;

use loeres_device::config::TimingMode;
use loeres_device::solve::{BoxWorkspace, ConstrainedWorkspace, solve_box, solve_constrained};
use loeres_device::{
    BoxBounds, BoxConfig, ConstrainedConfig, Dim2, DimensionKind, FixedMatrix, FixedVector,
    HasInequalities, LinearInequalities, MatrixAccess, NoInequalities, Objective,
    QuadraticObjective, SolveStatus, SolverError, Step,
};

thread_local! {
    static READS: Cell<u64> = const { Cell::new(0) };
    /// The reads before the first gradient, where the loop begins.
    static BEGAN: Cell<Option<u64>> = const { Cell::new(None) };
}

fn begin() {
    if BEGAN.get().is_none() {
        BEGAN.set(Some(READS.get()));
    }
}

/// What the loop of the solve just run has read.
fn finished() -> u64 {
    READS.get() - BEGAN.take().expect("a solve asked for a gradient")
}

struct Counted<const R: usize, const C: usize, const L: usize>(FixedMatrix<f64, R, C, L>);

impl<const R: usize, const C: usize, const L: usize> MatrixAccess for Counted<R, C, L> {
    type Scalar = f64;
    fn dims(&self) -> Dim2 {
        self.0.dims()
    }
    fn dimension_kind(&self) -> DimensionKind {
        self.0.dimension_kind()
    }
    fn get(&self, row: usize, col: usize) -> Result<f64, SolverError> {
        READS.set(READS.get() + 1);
        self.0.get(row, col)
    }
}

/// `Qx + c`, read through the counting matrix.
fn gradient<const N: usize, const L: usize>(
    q: &Counted<N, N, L>,
    c: &[f64; N],
    x: &[f64],
    into: &mut [f64],
) -> Result<(), SolverError> {
    begin();
    for (i, slot) in into.iter_mut().enumerate() {
        let mut sum = c[i];
        for (j, &xj) in x.iter().enumerate() {
            sum += q.get(i, j)? * xj;
        }
        *slot = sum;
    }
    Ok(())
}

/// `½ xᵀQx + cᵀx` over `±1`, and over `Ax ≤ b` where `K` says so.
struct Quadratic<K, const M: usize, const LA: usize> {
    q: Counted<3, 3, 9>,
    c: [f64; 3],
    a: Counted<M, 3, LA>,
    b: [f64; M],
    kind: std::marker::PhantomData<K>,
}

impl<K, const M: usize, const LA: usize> QuadraticObjective for Quadratic<K, M, LA> {
    type Hessian = Counted<3, 3, 9>;
    fn hessian(&self) -> &Self::Hessian {
        &self.q
    }
    fn linear_term(&self) -> &[f64] {
        &self.c
    }
    fn quadratic_gradient_into(&self, x: &[f64], into: &mut [f64]) -> Result<(), SolverError> {
        gradient(&self.q, &self.c, x, into)
    }
}

impl<const M: usize, const LA: usize> BoxBounds for Quadratic<NoInequalities, M, LA> {
    type Inequalities = NoInequalities;
    fn lower_bounds(&self) -> &[f64] {
        &[-1.0; 3]
    }
    fn upper_bounds(&self) -> &[f64] {
        &[1.0; 3]
    }
}

impl<const M: usize, const LA: usize> BoxBounds for Quadratic<HasInequalities, M, LA> {
    type Inequalities = HasInequalities;
    fn lower_bounds(&self) -> &[f64] {
        &[-1.0; 3]
    }
    fn upper_bounds(&self) -> &[f64] {
        &[1.0; 3]
    }
}

impl<const M: usize, const LA: usize> LinearInequalities for Quadratic<HasInequalities, M, LA> {
    type Constraints = Counted<M, 3, LA>;
    fn constraint_matrix(&self) -> &Self::Constraints {
        &self.a
    }
    fn constraint_rhs(&self) -> &[f64] {
        &self.b
    }
}

/// The same objective, told as a gradient alone.
struct Custom {
    q: Counted<3, 3, 9>,
    c: [f64; 3],
}

impl Objective for Custom {
    type Scalar = f64;
    fn variables(&self) -> usize {
        3
    }
    fn gradient_into(&self, x: &[f64], into: &mut [f64]) -> Result<(), SolverError> {
        gradient(&self.q, &self.c, x, into)
    }
}

impl BoxBounds for Custom {
    type Inequalities = NoInequalities;
    fn lower_bounds(&self) -> &[f64] {
        &[-1.0; 3]
    }
    fn upper_bounds(&self) -> &[f64] {
        &[1.0; 3]
    }
}

const Q: [f64; 9] = [2.0, 0.5, 0.0, 0.5, 2.0, 0.5, 0.0, 0.5, 1.0];
const C: [f64; 3] = [-2.0, -3.0, 0.5];

fn quadratic<K, const M: usize, const LA: usize>(a: [f64; LA], b: [f64; M]) -> Quadratic<K, M, LA> {
    Quadratic {
        q: Counted(FixedMatrix::from_row_major_array(Q)),
        c: C,
        a: Counted(FixedMatrix::from_row_major_array(a)),
        b,
        kind: std::marker::PhantomData,
    }
}

#[derive(Clone, Copy)]
struct Settings {
    step: Step<f64>,
    max_iterations: u32,
    tolerance: f64,
    sweeps: u32,
    max_objective_gap: Option<f64>,
}

const DEFAULTS: Settings = Settings {
    step: Step::Uniform(0.3),
    max_iterations: 8,
    tolerance: 1e-3,
    sweeps: 40,
    max_objective_gap: None,
};

fn settings() -> Vec<(&'static str, Settings)> {
    vec![
        ("as it is", DEFAULTS),
        (
            "one sweep",
            Settings {
                sweeps: 1,
                ..DEFAULTS
            },
        ),
        (
            "many sweeps",
            Settings {
                sweeps: 600,
                ..DEFAULTS
            },
        ),
        // Every step is within the tolerance and no test passes, so the prices
        // are refined at every iteration.
        (
            "refined at every iteration",
            Settings {
                step: Step::Uniform(1e-6),
                ..DEFAULTS
            },
        ),
        (
            "a step per variable",
            Settings {
                step: Step::PerVariable,
                ..DEFAULTS
            },
        ),
        // A gap no bound meets: the bound is made at every test that passes.
        (
            "a gap of zero",
            Settings {
                max_iterations: 40,
                max_objective_gap: Some(0.0),
                ..DEFAULTS
            },
        ),
    ]
}

fn modes() -> Vec<TimingMode> {
    #[allow(unused_mut)]
    let mut modes = vec![TimingMode::EarlyExitAllowed];
    #[cfg(feature = "constant-iteration")]
    modes.push(TimingMode::ConstantIteration);
    modes
}

/// The stated bound for `iterations` of `n = 3` variables and `m` rows.
fn bound(iterations: u32, m: u64, sweeps: u32, custom: bool) -> u64 {
    let (n, k) = (3_u64, u64::from(iterations.max(1)));
    let gradient = n * n + 10;
    let rows = m * (n + 8) + n + 10;
    let gradients = if custom { 2 + 2 * n } else { 2 };
    gradient + k * (gradients * gradient + (4 * u64::from(sweeps) + 128) * rows)
}

fn check(name: &str, read: u64, most: u64) {
    assert!(
        read > 0 && read <= most,
        "{name}: read {read}, at most {most}"
    );
    println!("{name:60} read {read:7}, at most {most:8}");
}

fn rows<const M: usize, const LA: usize>(
    name: &str,
    a: [f64; LA],
    b: [f64; M],
) -> Vec<SolveStatus> {
    let problem: Quadratic<HasInequalities, M, LA> = quadratic(a, b);
    let mut statuses = Vec::new();
    for (what, settings) in settings() {
        for timing in modes() {
            let mut x = FixedVector::from_array([0.0; 3]);
            let mut workspace = ConstrainedWorkspace::<f64, 3, M>::filled(0.0);
            let mut config = ConstrainedConfig::new(settings.step, settings.tolerance, 1e-6);
            config.max_iterations = settings.max_iterations;
            config.projection_max_sweeps = settings.sweeps;
            config.max_objective_gap = settings.max_objective_gap;
            let report = solve_constrained(&problem, &mut x, &mut workspace, &config, timing);
            let read = finished();
            let report = report.unwrap_or_else(|e| panic!("{name}, {what}: {e:?}"));
            // A constant-iteration solve runs every iteration.
            let iterations = match timing {
                TimingMode::EarlyExitAllowed => report.iterations_executed(),
                _ => settings.max_iterations,
            };
            let most = bound(iterations, M as u64, settings.sweeps, false);
            check(&format!("{name}, {what}, {timing:?}"), read, most);
            statuses.push(report.status());
        }
    }
    statuses
}

#[test]
fn a_constrained_solve_reads_no_more_than_its_configuration_bounds() {
    rows("two rows", [1.0, 1.0, 0.0, 0.0, 1.0, -1.0], [1.0, 0.5]);
    let empty = rows("empty", [1.0, 1.0, 0.0], [-3.0]);
    assert!(empty.contains(&SolveStatus::Infeasible));
    // Nearly parallel rows, which a low cap leaves held and not met.
    rows(
        "held and not met",
        [1.0, 1.0, 0.0, 1.0, 1.001, 0.0],
        [0.5, 0.5],
    );
}

fn boxed<P>(name: &str, problem: &P, custom: bool)
where
    P: BoxBounds<Scalar = f64, Inequalities = NoInequalities>,
{
    for (what, settings) in settings() {
        if custom && matches!(settings.step, Step::PerVariable) {
            continue;
        }
        for timing in modes() {
            let mut x = FixedVector::from_array([0.0; 3]);
            let mut workspace = BoxWorkspace::<f64, 3>::filled(0.0);
            let mut config = BoxConfig::new(settings.step, settings.tolerance);
            config.max_iterations = settings.max_iterations;
            config.max_objective_gap = settings.max_objective_gap;
            let report = solve_box(problem, &mut x, &mut workspace, &config, timing);
            let read = finished();
            let report = report.unwrap_or_else(|e| panic!("{name}, {what}: {e:?}"));
            let iterations = match timing {
                TimingMode::EarlyExitAllowed => report.iterations_executed(),
                _ => settings.max_iterations,
            };
            let most = bound(iterations, 0, 0, custom);
            check(&format!("{name}, {what}, {timing:?}"), read, most);
        }
    }
}

#[test]
fn a_box_solve_reads_no_more_than_its_configuration_bounds() {
    // A box solve never asks for the rows.
    let quadratic: Quadratic<NoInequalities, 1, 3> = quadratic([0.0; 3], [0.0]);
    boxed("box", &quadratic, false);
    let custom = Custom {
        q: Counted(FixedMatrix::from_row_major_array(Q)),
        c: C,
    };
    boxed("custom box", &custom, true);
}
