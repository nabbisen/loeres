//! RFC 081 §3: a `converged` solve is near the exact solution, on both sides.
//!
//! Small random problems of the families the rule was measured on, solved by
//! the device and cluster kernels over `f64`, `f32` and `Q32<16>`, as a
//! quadratic and, where a kernel takes one, as a custom objective: the box
//! kernels do, the constrained ones are quadratic only. Every
//! `converged` is compared with [`exact_optimum`] or [`exact_lp_optimum`].
//!
//! RFC 081 §4: every bound, converged or not, is at least `f(x) − f*`, both
//! taken over the problem as the type stores it.

use loeres::scalar::Q32;
use loeres::{
    AccumulateScalar, BoxBounds, Dim2, DimensionKind, DivisibleScalar, FiniteScalar, MatrixAccess,
    MetricScalar, NoInequalities, QuadraticObjective, SolveStatus, SolverError, Step,
};

use crate::checks::exact::{DenseQp, exact_lp_optimum, exact_optimum};

mod boxes;
mod large;
mod long_rows;
mod rows;
mod steps;
mod table;

const N: usize = 4;

/// A number type of the corpus, with the tolerances it is solved to and how far
/// from the exact solution a `converged` point of it may be.
trait Number:
    FiniteScalar + MetricScalar + DivisibleScalar + AccumulateScalar + Send + Sync + 'static
{
    const NAME: &'static str;
    /// `tolerance`, and `projection_tolerance` with it, as the rule was
    /// measured.
    const TOLERANCE: f64;
    const DISTANCE: f64;
    /// What the rows of the `units` family are multiplied by.
    const UNITS: f64;
    fn of(value: f64) -> Self;
    fn value(self) -> f64;
}

impl Number for f64 {
    const NAME: &'static str = "f64";
    const TOLERANCE: f64 = 1e-10;
    const DISTANCE: f64 = 1e-6;
    const UNITS: f64 = 1000.0;
    fn of(value: f64) -> Self {
        value
    }
    fn value(self) -> f64 {
        self
    }
}

impl Number for f32 {
    const NAME: &'static str = "f32";
    const TOLERANCE: f64 = 1e-4;
    const DISTANCE: f64 = 2e-3;
    const UNITS: f64 = 1000.0;
    fn of(value: f64) -> Self {
        value as f32
    }
    fn value(self) -> f64 {
        f64::from(self)
    }
}

impl Number for Q32<16> {
    const NAME: &'static str = "q32";
    const TOLERANCE: f64 = 16.0 / 65536.0;
    const DISTANCE: f64 = 5e-3;
    // A row's squared norm has to fit.
    const UNITS: f64 = 30.0;
    fn of(value: f64) -> Self {
        Q32::from_raw((value * 65536.0).round() as i32)
    }
    fn value(self) -> f64 {
        f64::from(self.to_raw()) / 65536.0
    }
}

/// A seeded source of numbers, the same on every run.
struct Draw(u64);

impl Draw {
    fn unit(&mut self) -> f64 {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        (self.0 >> 11) as f64 / (1_u64 << 53) as f64
    }

    /// A normal deviate, by Box and Muller.
    fn gauss(&mut self) -> f64 {
        let radius = (-2.0 * (1.0 - self.unit()).ln()).sqrt();
        radius * (core::f64::consts::TAU * self.unit()).cos()
    }
}

/// `MᵀM + I`, symmetric exactly.
fn positive_definite(draw: &mut Draw) -> Vec<f64> {
    let m: Vec<f64> = (0..N * N).map(|_| draw.gauss()).collect();
    let mut q = vec![0.0; N * N];
    for i in 0..N {
        for j in 0..=i {
            let mut sum: f64 = (0..N).map(|k| m[k * N + i] * m[k * N + j]).sum();
            if i == j {
                sum += 1.0;
            }
            q[i * N + j] = sum;
            q[j * N + i] = sum;
        }
    }
    q
}

const ROWS: usize = 3;

/// Three rows that a point inside the box keeps.
fn add_rows(qp: &mut DenseQp, draw: &mut Draw, nearly_parallel: bool) {
    let inside: Vec<f64> = (0..N).map(|_| 1.6 * draw.unit() - 0.8).collect();
    let first: Vec<f64> = (0..N).map(|_| draw.gauss()).collect();
    for i in 0..ROWS {
        let row: Vec<f64> = match i {
            0 => first.clone(),
            1 if nearly_parallel => first.iter().map(|a| a + 0.05 * draw.gauss()).collect(),
            _ => (0..N).map(|_| draw.gauss()).collect(),
        };
        let at: f64 = row.iter().zip(&inside).map(|(a, x)| a * x).sum();
        qp.b.push(at + 0.3 * draw.unit());
        qp.a.extend(row);
    }
}

/// A problem of `family`. The box is `±1`.
fn problem(family: &str, seed: u64, units: f64) -> DenseQp {
    let mut draw = Draw(seed.wrapping_mul(2_654_435_761).wrapping_add(17));
    let q = positive_definite(&mut draw);
    let c: Vec<f64> = (0..N).map(|_| 3.0 * draw.gauss()).collect();
    let mut qp = DenseQp {
        n: N,
        q,
        c,
        lower: vec![-1.0; N],
        upper: vec![1.0; N],
        a: Vec::new(),
        b: Vec::new(),
    };
    match family {
        "box" => {}
        "lp" => qp.q = vec![0.0; N * N],
        "rows" => add_rows(&mut qp, &mut draw, false),
        "lp_rows" => {
            qp.q = vec![0.0; N * N];
            add_rows(&mut qp, &mut draw, false);
        }
        "parallel" => add_rows(&mut qp, &mut draw, true),
        "units_rows" => {
            add_rows(&mut qp, &mut draw, false);
            for v in qp.a.iter_mut().chain(&mut qp.b) {
                *v *= units;
            }
        }
        // A box a hundred times as wide, so that most rows and few bounds bind.
        "wide" => {
            add_rows(&mut qp, &mut draw, false);
            qp.lower = vec![-100.0; N];
            qp.upper = vec![100.0; N];
            qp.c.iter_mut().for_each(|c| *c *= 10.0);
        }
        other => panic!("no family {other}"),
    }
    qp
}

fn exact(family: &str, qp: &DenseQp) -> Option<Vec<f64>> {
    match family {
        "lp" | "lp_rows" => exact_lp_optimum(qp),
        _ => exact_optimum(qp),
    }
}

/// `1/U`, `U` Gershgorin's bound on the largest eigenvalue; `0.1` for a linear
/// objective, which has none.
fn step(qp: &DenseQp) -> f64 {
    let upper = (0..qp.n)
        .map(|i| qp.q[i * qp.n..(i + 1) * qp.n].iter().map(|v| v.abs()).sum())
        .fold(0.0, f64::max);
    if upper > 0.0 { 1.0 / upper } else { 0.1 }
}

/// A square or rectangular matrix, row by row.
struct Matrix<S> {
    rows: usize,
    columns: usize,
    values: Vec<S>,
}

impl<S: Number> MatrixAccess for Matrix<S> {
    type Scalar = S;
    fn dims(&self) -> Dim2 {
        Dim2::new(self.rows, self.columns)
    }
    fn dimension_kind(&self) -> DimensionKind {
        DimensionKind::Dynamic
    }
    fn get(&self, row: usize, column: usize) -> Result<S, SolverError> {
        self.values
            .get(row * self.columns + column)
            .copied()
            .ok_or(SolverError::InternalInvariantViolation)
    }
}

/// A box problem as a quadratic.
struct Boxed<S> {
    q: Matrix<S>,
    c: Vec<S>,
    lo: Vec<S>,
    hi: Vec<S>,
}

impl<S: Number> Boxed<S> {
    fn of(qp: &DenseQp) -> Self {
        let convert = |v: &[f64]| v.iter().map(|&v| S::of(v)).collect::<Vec<S>>();
        Boxed {
            q: Matrix {
                rows: qp.n,
                columns: qp.n,
                values: convert(&qp.q),
            },
            c: convert(&qp.c),
            lo: convert(&qp.lower),
            hi: convert(&qp.upper),
        }
    }
}

impl<S: Number> QuadraticObjective for Boxed<S> {
    type Hessian = Matrix<S>;
    fn hessian(&self) -> &Matrix<S> {
        &self.q
    }
    fn linear_term(&self) -> &[S] {
        &self.c
    }
}

impl<S: Number> BoxBounds for Boxed<S> {
    type Inequalities = NoInequalities;
    fn lower_bounds(&self) -> &[S] {
        &self.lo
    }
    fn upper_bounds(&self) -> &[S] {
        &self.hi
    }
}

/// The step a family is solved with.
#[derive(Clone, Copy, PartialEq)]
enum Pace {
    /// One for all: [`step`], divided by this.
    Over(f64),
    /// [`Step::PerVariable`] (RFC 081 §6).
    Each,
}

impl Pace {
    /// Every corpus is run with each of these.
    const ALL: [Pace; 3] = [Pace::Over(1.0), Pace::Over(100.0), Pace::Each];

    fn of<S: Number>(self, qp: &DenseQp) -> Step<S> {
        match self {
            Pace::Over(divisor) => Step::Uniform(S::of(step(qp) / divisor)),
            Pace::Each => Step::PerVariable,
        }
    }

    fn name(self) -> String {
        match self {
            Pace::Over(divisor) => format!("/{divisor}"),
            Pace::Each => "each".to_owned(),
        }
    }
}

const ITERATIONS: u32 = 1000;

/// What a solve left behind.
struct Solved {
    converged: bool,
    infeasible: bool,
    x: Vec<f64>,
    bound: Option<f64>,
}

impl Solved {
    fn of<S: Number>(status: SolveStatus, x: &[S], bound: Option<S>) -> Self {
        Solved {
            converged: status == SolveStatus::Converged,
            infeasible: status == SolveStatus::Infeasible,
            x: x.iter().map(|v| v.value()).collect(),
            bound: bound.map(S::value),
        }
    }
}

/// The problem as `S` stores it, and its minimum.
struct Stored {
    qp: DenseQp,
    best: Option<Vec<f64>>,
}

impl Stored {
    fn of<S: Number>(family: &str, qp: &DenseQp) -> Self {
        let held = |v: &[f64]| v.iter().map(|&v| S::of(v).value()).collect();
        let qp = DenseQp {
            n: qp.n,
            q: held(&qp.q),
            c: held(&qp.c),
            lower: held(&qp.lower),
            upper: held(&qp.upper),
            a: held(&qp.a),
            b: held(&qp.b),
        };
        let best = exact(family, &qp);
        Stored { qp, best }
    }

    /// Assert that `bound` is not below `f(x) − f*`, to the rounding of the
    /// two values here.
    fn holds(&self, x: &[f64], bound: f64, what: &str) {
        let Some(best) = &self.best else {
            return;
        };
        let value = |x: &[f64]| {
            let n = self.qp.n;
            let (mut value, mut size) = (0.0, 0.0);
            for i in 0..n {
                for j in 0..n {
                    let term = 0.5 * x[i] * self.qp.q[i * n + j] * x[j];
                    value += term;
                    size += term.abs();
                }
                value += self.qp.c[i] * x[i];
                size += (self.qp.c[i] * x[i]).abs();
            }
            (value, size)
        };
        let ((at, size), (least, _)) = (value(x), value(best));
        let difference = at - least;
        assert!(
            bound >= difference - 32.0 * f64::EPSILON * size,
            "{what}: a bound of {bound} under a difference of {difference} at {x:?}"
        );
    }
}

/// `converged` solves and solves that were not, of one family over one type.
#[derive(Default)]
struct Tally {
    converged: usize,
    not: usize,
    /// The largest bound of a `converged` solve.
    widest: f64,
}

impl Tally {
    /// Count a solve, and hold its bound to the exact difference. A solve that
    /// ended in an error claims nothing.
    fn count(&mut self, solved: Option<Solved>, stored: &Stored, what: &str) -> Option<Vec<f64>> {
        let Some(solved) = solved else {
            self.not += 1;
            return None;
        };
        // Every problem of the corpus has a point.
        assert!(!solved.infeasible, "{what}: infeasible");
        if let Some(bound) = solved.bound {
            stored.holds(&solved.x, bound, what);
        }
        if !solved.converged {
            self.not += 1;
            return None;
        }
        self.converged += 1;
        let bound = solved.bound;
        self.widest = self
            .widest
            .max(bound.unwrap_or_else(|| panic!("{what}: converged and no bound")));
        Some(solved.x)
    }

    fn judge(
        &mut self,
        solved: Option<Solved>,
        stored: &Stored,
        best: &[f64],
        distance: f64,
        what: &str,
    ) {
        let Some(point) = self.count(solved, stored, what) else {
            return;
        };
        let away = point
            .iter()
            .zip(best)
            .map(|(x, best)| (x - best).abs())
            .fold(0.0, f64::max);
        assert!(
            away <= distance,
            "{what}: converged {away} from {best:?} at {point:?}"
        );
    }
}
