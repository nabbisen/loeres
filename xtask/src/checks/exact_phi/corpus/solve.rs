//! One corpus problem on each constrained kernel.

use loeres::scalar::Q32;
use loeres::{
    AccumulateScalar, BoxBounds, ConstrainedConfig, DivisibleScalar, FiniteScalar, HasInequalities,
    LinearInequalities, MetricScalar, QuadraticObjective, SolveStatus, SolverError, Step,
};
use loeres_backend_static::array::{FixedMatrix, FixedVector};
use loeres_backend_std::{DenseMatrix, DenseVector};
use loeres_cluster as cluster;
use loeres_cluster::{ClusterCancellationToken, ClusterExecutionContext, ClusterValidationPolicy};
use loeres_device::config::TimingMode;
use loeres_device::solve as device;

use super::Case;

pub(super) trait Number:
    FiniteScalar + MetricScalar + DivisibleScalar + AccumulateScalar + Send + Sync + 'static
{
    const NAME: &'static str;
    /// The scale of the large rows.
    const LARGE: f64;
    /// `value`, rounded to the type.
    fn of(value: f64) -> Self;
    /// The value held, which `f64` holds exactly.
    fn back(self) -> f64;
    /// The least tolerance above zero.
    fn least() -> Self;
    /// The tolerance the detection figures are measured at: `1e-10`, the
    /// model's, or the least the type has above it.
    fn study_tolerance() -> Self;
}

impl Number for f64 {
    const NAME: &'static str = "f64";
    const LARGE: f64 = (1_u32 << 26) as f64;
    fn of(value: f64) -> Self {
        value
    }
    fn back(self) -> f64 {
        self
    }
    fn least() -> Self {
        f64::MIN_POSITIVE
    }
    fn study_tolerance() -> Self {
        1e-10
    }
}

impl Number for f32 {
    const NAME: &'static str = "f32";
    const LARGE: f64 = (1_u32 << 26) as f64;
    fn of(value: f64) -> Self {
        value as f32
    }
    fn back(self) -> f64 {
        f64::from(self)
    }
    fn least() -> Self {
        f32::MIN_POSITIVE
    }
    fn study_tolerance() -> Self {
        1e-10
    }
}

impl Number for Q32<16> {
    const NAME: &'static str = "q32";
    const LARGE: f64 = 16.0;
    fn of(value: f64) -> Self {
        Q32::from_f64(value).expect("the corpus fits the type")
    }
    fn back(self) -> f64 {
        self.to_f64()
    }
    fn least() -> Self {
        Q32::from_raw(1)
    }
    fn study_tolerance() -> Self {
        Q32::from_raw(1)
    }
}

pub(super) struct Settings<S> {
    pub projection_tolerance: S,
    pub sweeps: u32,
    pub iterations: u32,
}

/// A solve's status, and the weights the workspace gives back.
pub(super) type Answer = Result<(SolveStatus, Option<Vec<f64>>), SolverError>;

fn config<S: Number>(settings: &Settings<S>, each: bool) -> ConstrainedConfig<S> {
    let mut config = ConstrainedConfig::new(
        if each {
            Step::PerVariable
        } else {
            Step::Uniform(S::one())
        },
        settings.projection_tolerance,
        settings.projection_tolerance,
    );
    config.max_iterations = settings.iterations;
    config.projection_max_sweeps = settings.sweeps;
    config
}

struct Problem<V, M> {
    q: M,
    c: V,
    lower: V,
    upper: V,
    a: M,
    b: V,
}

macro_rules! program {
    ($matrix:ty, $vector:ty, [$($generics:tt)*], $problem:ty) => {
        impl<$($generics)*> QuadraticObjective for $problem {
            type Hessian = $matrix;
            fn hessian(&self) -> &Self::Hessian {
                &self.q
            }
            fn linear_term(&self) -> &[S] {
                self.c.as_slice()
            }
        }
        impl<$($generics)*> BoxBounds for $problem {
            type Inequalities = HasInequalities;
            fn lower_bounds(&self) -> &[S] {
                self.lower.as_slice()
            }
            fn upper_bounds(&self) -> &[S] {
                self.upper.as_slice()
            }
        }
    };
}

program!(DenseMatrix<S>, DenseVector<S>, [S: Number], Problem<DenseVector<S>, DenseMatrix<S>>);

impl<S: Number> LinearInequalities for Problem<DenseVector<S>, DenseMatrix<S>> {
    type Constraints = DenseMatrix<S>;
    fn constraint_matrix(&self) -> &Self::Constraints {
        &self.a
    }
    fn constraint_rhs(&self) -> &[S] {
        self.b.as_slice()
    }
}

struct DeviceProblem<S, const N: usize, const M: usize, const NN: usize, const MN: usize> {
    q: FixedMatrix<S, N, N, NN>,
    c: FixedVector<S, N>,
    lower: FixedVector<S, N>,
    upper: FixedVector<S, N>,
    a: FixedMatrix<S, M, N, MN>,
    b: FixedVector<S, M>,
}

program!(
    FixedMatrix<S, N, N, NN>,
    FixedVector<S, N>,
    [S: Number, const N: usize, const M: usize, const NN: usize, const MN: usize],
    DeviceProblem<S, N, M, NN, MN>
);

impl<S: Number, const N: usize, const M: usize, const NN: usize, const MN: usize> LinearInequalities
    for DeviceProblem<S, N, M, NN, MN>
{
    type Constraints = FixedMatrix<S, M, N, MN>;
    fn constraint_matrix(&self) -> &Self::Constraints {
        &self.a
    }
    fn constraint_rhs(&self) -> &[S] {
        self.b.as_slice()
    }
}

/// `Q = I`, `c = −z`, the bounds and the rows, as values of `S`. With a step per
/// variable `Q` is diagonal, the curvatures 64 times apart, and `c = −Qz`: the
/// point projected is the same, in another measure of distance.
struct Values<S> {
    q: Vec<S>,
    c: Vec<S>,
    lower: Vec<S>,
    upper: Vec<S>,
    a: Vec<S>,
    b: Vec<S>,
}

fn values<S: Number>(case: &Case) -> Values<S> {
    let n = case.target.len();
    let all = |values: &[f64]| values.iter().map(|&v| S::of(v)).collect::<Vec<S>>();
    let curvature = |j: usize| {
        if case.each {
            [0.25, 1.0, 4.0, 16.0][j % 4]
        } else {
            1.0
        }
    };
    let diagonal = (0..n * n).map(|at| {
        if at % (n + 1) == 0 {
            S::of(curvature(at / (n + 1)))
        } else {
            S::zero()
        }
    });
    Values {
        q: diagonal.collect(),
        c: (0..n)
            .map(|j| S::of(-curvature(j) * case.target[j]))
            .collect(),
        lower: vec![S::of(-case.bound); n],
        upper: vec![S::of(case.bound); n],
        a: all(&case.rows.concat()),
        b: all(&case.b),
    }
}

pub(super) fn on_cluster<S: Number>(case: &Case, settings: &Settings<S>) -> Answer {
    let (n, m) = (case.target.len(), case.b.len());
    let v = values::<S>(case);
    let problem = Problem {
        q: DenseMatrix::from_row_major_vec(n, n, v.q).expect("n by n"),
        c: DenseVector::from_vec(v.c).expect("not empty"),
        lower: DenseVector::from_vec(v.lower).expect("not empty"),
        upper: DenseVector::from_vec(v.upper).expect("not empty"),
        a: DenseMatrix::from_row_major_vec(m, n, v.a).expect("m by n"),
        b: DenseVector::from_vec(v.b).expect("not empty"),
    };
    let mut x = DenseVector::from_vec(vec![S::zero(); n]).expect("not empty");
    let mut workspace = cluster::ConstrainedWorkspace::new(n, m)?;
    let context = ClusterExecutionContext::new(
        ClusterCancellationToken::new(),
        0,
        ClusterValidationPolicy::ValidateAllInputs,
    );
    let record = cluster::solve_constrained(
        &problem,
        &mut x,
        &mut workspace,
        &config(settings, case.each),
        &context,
    )?;
    Ok((
        record.report().status(),
        workspace
            .infeasibility_weights()
            .map(|w| w.iter().map(|w| w.back()).collect()),
    ))
}

fn device_run<S: Number, const N: usize, const M: usize, const NN: usize, const MN: usize>(
    case: &Case,
    settings: &Settings<S>,
) -> Answer {
    fn array<S: Number, const K: usize>(values: Vec<S>) -> [S; K] {
        values
            .try_into()
            .ok()
            .expect("the dispatch sizes each array")
    }
    let v = values::<S>(case);
    let problem = DeviceProblem::<S, N, M, NN, MN> {
        q: FixedMatrix::from_row_major_array(array(v.q)),
        c: FixedVector::from_array(array(v.c)),
        lower: FixedVector::from_array(array(v.lower)),
        upper: FixedVector::from_array(array(v.upper)),
        a: FixedMatrix::from_row_major_array(array(v.a)),
        b: FixedVector::from_array(array(v.b)),
    };
    let mut x = FixedVector::from_array([S::zero(); N]);
    let mut workspace = device::ConstrainedWorkspace::<S, N, M>::filled(S::zero());
    let report = device::solve_constrained(
        &problem,
        &mut x,
        &mut workspace,
        &config(settings, case.each),
        TimingMode::EarlyExitAllowed,
    )?;
    Ok((
        report.status(),
        workspace
            .infeasibility_weights()
            .map(|w| w.iter().map(|w| w.back()).collect()),
    ))
}

/// Four variables, one row to four.
pub(super) fn on_device<S: Number>(case: &Case, settings: &Settings<S>) -> Answer {
    assert_eq!(case.target.len(), 4, "no device instantiation at this size");
    match case.b.len() {
        1 => device_run::<S, 4, 1, 16, 4>(case, settings),
        2 => device_run::<S, 4, 2, 16, 8>(case, settings),
        3 => device_run::<S, 4, 3, 16, 12>(case, settings),
        4 => device_run::<S, 4, 4, 16, 16>(case, settings),
        m => panic!("no device instantiation for {m} rows"),
    }
}
