//! Amendment 4's cases: a row with one large coefficient, and a long row, each
//! at a step too small. A price or an allowance that grows with a row's size
//! would confirm a point far from the minimum.

use loeres::{
    BoxBounds, ConstrainedConfig, Dim2, DimensionKind, HasInequalities, LinearInequalities,
    MatrixAccess, QuadraticObjective, SolveStatus, SolverError, Step,
};
use loeres_backend_static::array::FixedVector;
use loeres_backend_std::DenseVector;
use loeres_cluster::{
    ClusterCancellationToken, ClusterExecutionContext, ClusterValidationPolicy,
    ConstrainedWorkspace,
};
use loeres_device::config::TimingMode;
use loeres_device::solve as device;

/// `Q = I`, and one row.
struct OneRow {
    identity: Identity,
    c: Vec<f64>,
    lo: Vec<f64>,
    hi: Vec<f64>,
    row: Row,
    b: [f64; 1],
}

struct Identity(usize);

impl MatrixAccess for Identity {
    type Scalar = f64;
    fn dims(&self) -> Dim2 {
        Dim2::new(self.0, self.0)
    }
    fn dimension_kind(&self) -> DimensionKind {
        DimensionKind::Dynamic
    }
    fn get(&self, row: usize, column: usize) -> Result<f64, SolverError> {
        Ok(if row == column { 1.0 } else { 0.0 })
    }
}

struct Row(Vec<f64>);

impl MatrixAccess for Row {
    type Scalar = f64;
    fn dims(&self) -> Dim2 {
        Dim2::new(1, self.0.len())
    }
    fn dimension_kind(&self) -> DimensionKind {
        DimensionKind::Dynamic
    }
    fn get(&self, _: usize, column: usize) -> Result<f64, SolverError> {
        self.0
            .get(column)
            .copied()
            .ok_or(SolverError::InternalInvariantViolation)
    }
}

impl QuadraticObjective for OneRow {
    type Hessian = Identity;
    fn hessian(&self) -> &Identity {
        &self.identity
    }
    fn linear_term(&self) -> &[f64] {
        &self.c
    }
    // `Q = I`, without reading its `n²` elements.
    fn quadratic_gradient_into(&self, x: &[f64], grad: &mut [f64]) -> Result<(), SolverError> {
        for ((g, &x), &c) in grad.iter_mut().zip(x).zip(&self.c) {
            *g = x + c;
        }
        Ok(())
    }
}

impl BoxBounds for OneRow {
    type Inequalities = HasInequalities;
    fn lower_bounds(&self) -> &[f64] {
        &self.lo
    }
    fn upper_bounds(&self) -> &[f64] {
        &self.hi
    }
}

impl LinearInequalities for OneRow {
    type Constraints = Row;
    fn constraint_matrix(&self) -> &Row {
        &self.row
    }
    fn constraint_rhs(&self) -> &[f64] {
        &self.b
    }
}

const TOLERANCE: f64 = 1e-4;

fn config(step: f64, max_iterations: u32) -> ConstrainedConfig<f64> {
    let mut config = ConstrainedConfig::new(Step::Uniform(step), TOLERANCE, TOLERANCE);
    config.max_iterations = max_iterations;
    config
}

/// Whether the solve is `Converged` and its point, on each side, from zero.
fn solve<const N: usize>(problem: &OneRow, step: f64, cap: u32) -> [(bool, Vec<f64>); 2] {
    let config = config(step, cap);
    let mut x = FixedVector::from_array([0.0; N]);
    let mut workspace = Box::new(device::ConstrainedWorkspace::<f64, N, 1>::filled(0.0));
    let report = device::solve_constrained(
        problem,
        &mut x,
        &mut workspace,
        &config,
        TimingMode::EarlyExitAllowed,
    )
    .unwrap_or_else(|error| panic!("{error:?}"));
    let on_device = (
        report.status() == SolveStatus::Converged,
        x.as_slice().to_vec(),
    );

    let mut x = DenseVector::from_vec(vec![0.0; N]).unwrap_or_else(|e| panic!("{e:?}"));
    let mut workspace = ConstrainedWorkspace::new(N, 1).unwrap_or_else(|e| panic!("{e:?}"));
    let context = ClusterExecutionContext::new(
        ClusterCancellationToken::new(),
        0,
        ClusterValidationPolicy::ValidateAllInputs,
    );
    let record =
        loeres_cluster::solve_constrained(problem, &mut x, &mut workspace, &config, &context)
            .unwrap_or_else(|error| panic!("{error:?}"));
    let on_cluster = (
        record.report().status() == SolveStatus::Converged,
        x.as_slice().to_vec(),
    );
    [on_device, on_cluster]
}

/// `1e6·x₀ + x₁ ≤ 1`, minimized at `(0, 1)`, with a step 10,000 times too
/// small: `x₁` creeps, and is not to be taken for done.
#[test]
fn a_large_coefficient_does_not_confirm_a_creeping_variable() {
    let problem = OneRow {
        identity: Identity(2),
        c: vec![10.0, -1.0],
        lo: vec![0.0, -2.0],
        hi: vec![1.0, 2.0],
        row: Row(vec![1e6, 1.0]),
        b: [1.0],
    };
    for (converged, x) in solve::<2>(&problem, 1e-4, 5_000) {
        assert!(!converged, "{x:?}");
    }
}

/// `Σxⱼ ≤ n − ½` with every variable but `x₀` at its upper bound, so that `x₀`
/// wants `½`, at a step 100 times too small: not `Converged` while `x₀` is far,
/// and `Converged` only within twice the tolerance of it.
fn long_row<const N: usize>() {
    let mut c = vec![-10.0; N];
    c[0] = -0.5;
    let problem = OneRow {
        identity: Identity(N),
        c,
        lo: vec![0.0; N],
        hi: vec![1.0; N],
        row: Row(vec![1.0; N]),
        b: [N as f64 - 0.5],
    };
    // At 500 steps `x₀` is still 33 tolerances from ½.
    for (converged, x) in solve::<N>(&problem, 0.01, 500) {
        assert!(!converged, "n = {N}: x₀ = {}", x[0]);
    }
    for (converged, x) in solve::<N>(&problem, 0.01, 5_000) {
        assert!(
            !converged || (x[0] - 0.5).abs() <= 2.0 * TOLERANCE,
            "n = {N}: x₀ = {}",
            x[0]
        );
    }
}

#[test]
fn a_long_row_does_not_confirm_a_creeping_variable() {
    long_row::<8>();
    long_row::<1000>();
}
