//! What `converged` means on the server (RFC 081 §3), at sizes a device does
//! not have, and cancellation inside the test.

use loeres::scalar::Q32;
use loeres::validation::{TrustToken, TrustedByCaller, ValidationScope};
use loeres::{
    BaseScalar, BoxBounds, BoxConfig, Dim2, DimensionKind, MatrixAccess, NoInequalities, Objective,
    QuadraticObjective, SolveStatus, SolverError, Step,
};
use loeres_backend_std::DenseVector;
use loeres_cluster::{
    BoxWorkspace, ClusterCancellationToken, ClusterExecutionContext, ClusterValidationPolicy,
    solve_box,
};

/// A vector of `values`.
fn vector<S: BaseScalar>(values: Vec<S>) -> DenseVector<S> {
    DenseVector::from_vec(values).unwrap_or_else(|error| panic!("{error:?}"))
}

/// Trusting `Q`: its symmetry and semidefiniteness are not checked above 4,096
/// variables, and its finite scan would read all `n²` entries.
fn context(token: ClusterCancellationToken) -> ClusterExecutionContext {
    let scope = ValidationScope::SYMMETRY
        .union(ValidationScope::POSITIVE_SEMIDEFINITE)
        .union(ValidationScope::FINITE);
    let trust = TrustedByCaller::caller_assertion(scope, TrustToken::new(1), None);
    ClusterExecutionContext::new(token, 0, ClusterValidationPolicy::TrustedByCaller(trust))
}

/// A solve from zero, with its status, iterations and point.
fn solve<P>(
    problem: &P,
    step: P::Scalar,
    tolerance: P::Scalar,
) -> (SolveStatus, u32, Vec<P::Scalar>)
where
    P: BoxBounds<Inequalities = NoInequalities>,
    P::Scalar: loeres::FiniteScalar
        + loeres::MetricScalar
        + loeres::DivisibleScalar
        + loeres::AccumulateScalar,
{
    let n = problem.variables();
    let mut x = vector(vec![P::Scalar::zero(); n]);
    let mut workspace = BoxWorkspace::new(n).unwrap_or_else(|error| panic!("{error:?}"));
    let mut config = BoxConfig::new(Step::Uniform(step), tolerance);
    config.max_iterations = 2000;
    let context = context(ClusterCancellationToken::new());
    let record = solve_box(problem, &mut x, &mut workspace, &config, &context);
    let record = record.unwrap_or_else(|error| panic!("{error:?}"));
    let report = record.report();
    (
        report.status(),
        report.iterations_executed(),
        x.as_slice().to_vec(),
    )
}

/// `Q = diag(d) + uuᵀ`, its entries held as `f32`. The gradient is written by
/// its structure, so the test costs `O(n)` and not `O(n²)` a step.
struct Dense {
    d: Vec<f32>,
    u: Vec<f32>,
    c: Vec<f32>,
    lo: Vec<f32>,
    hi: Vec<f32>,
}

impl MatrixAccess for Dense {
    type Scalar = f32;
    fn dims(&self) -> Dim2 {
        Dim2::new(self.d.len(), self.d.len())
    }
    fn dimension_kind(&self) -> DimensionKind {
        DimensionKind::Dynamic
    }
    fn get(&self, row: usize, col: usize) -> Result<f32, SolverError> {
        let diagonal = if row == col { self.d[row] } else { 0.0 };
        Ok(self.u[row] * self.u[col] + diagonal)
    }
}

impl QuadraticObjective for Dense {
    type Hessian = Self;
    fn hessian(&self) -> &Self {
        self
    }
    fn linear_term(&self) -> &[f32] {
        &self.c
    }
    fn quadratic_gradient_into(&self, x: &[f32], gradient: &mut [f32]) -> Result<(), SolverError> {
        let along: f32 = self.u.iter().zip(x).map(|(u, x)| u * x).sum();
        for (j, slot) in gradient.iter_mut().enumerate() {
            *slot = self.d[j] * x[j] + self.u[j] * along + self.c[j];
        }
        Ok(())
    }
    fn quadratic_term_sizes_into(&self, x: &[f32], sizes: &mut [f32]) -> Result<(), SolverError> {
        let along: f32 = self.u.iter().zip(x).map(|(u, x)| (u * x).abs()).sum();
        for (j, slot) in sizes.iter_mut().enumerate() {
            // No less than `|c_j| + Σ_k |Q_jk x_k|`.
            *slot = self.c[j].abs() + (self.d[j] * x[j]).abs() + self.u[j].abs() * along;
        }
        Ok(())
    }
}

impl BoxBounds for Dense {
    type Inequalities = NoInequalities;
    fn lower_bounds(&self) -> &[f32] {
        &self.lo
    }
    fn upper_bounds(&self) -> &[f32] {
        &self.hi
    }
}

/// A number in `[0, 1)` from a counter's state.
fn unit(seed: &mut u64) -> f64 {
    *seed = seed
        .wrapping_mul(6_364_136_223_846_793_005)
        .wrapping_add(1_442_695_040_888_963_407);
    (*seed >> 11) as f64 / (1_u64 << 53) as f64
}

/// The problem and the minimum of its stored data, by conjugate gradients in
/// `f64`.
fn dense(n: usize) -> (Dense, Vec<f64>) {
    let mut seed = 7_u64;
    let d: Vec<f32> = (0..n).map(|_| (1.0 + unit(&mut seed)) as f32).collect();
    let scale = (3.0 / n as f64).sqrt();
    let u: Vec<f32> = (0..n)
        .map(|_| ((unit(&mut seed) * 2.0 - 1.0) * scale) as f32)
        .collect();
    let mul = |v: &[f64]| -> Vec<f64> {
        let along: f64 = u.iter().zip(v).map(|(&u, v)| f64::from(u) * v).sum();
        (0..n)
            .map(|i| f64::from(d[i]) * v[i] + f64::from(u[i]) * along)
            .collect()
    };
    let target: Vec<f64> = (0..n).map(|_| unit(&mut seed) * 2.0 - 1.0).collect();
    let c: Vec<f32> = mul(&target).iter().map(|&v| -v as f32).collect();
    let dot = |a: &[f64], b: &[f64]| a.iter().zip(b).map(|(x, y)| x * y).sum::<f64>();
    let mut best = vec![0.0; n];
    let mut residual: Vec<f64> = c.iter().map(|&v| -f64::from(v)).collect();
    let mut direction = residual.clone();
    let mut norm = dot(&residual, &residual);
    for _ in 0..200 {
        if norm < 1e-24 {
            break;
        }
        let image = mul(&direction);
        let along = norm / dot(&direction, &image);
        for i in 0..n {
            best[i] += along * direction[i];
            residual[i] -= along * image[i];
        }
        let next = dot(&residual, &residual);
        for i in 0..n {
            direction[i] = residual[i] + next / norm * direction[i];
        }
        norm = next;
    }
    let problem = Dense {
        d,
        u,
        c,
        lo: vec![-10.0; n],
        hi: vec![10.0; n],
    };
    (problem, best)
}

/// Amendment 4: an allowance of `n + 4` units confirmed a point 757 tolerances
/// from the minimum here.
#[test]
fn a_dense_problem_of_four_thousand_variables_converges_only_near_its_minimum() {
    let n = 4000;
    let (problem, best) = dense(n);
    // Gershgorin's bound on the largest eigenvalue.
    let sum: f32 = problem.u.iter().map(|u| u.abs()).sum();
    let upper = (0..n)
        .map(|i| problem.d[i] + problem.u[i].abs() * sum)
        .fold(0.0, f32::max);
    for tolerance in [1e-4_f32, 1e-6] {
        let (status, _, x) = solve(&problem, 1.0 / upper, tolerance);
        let away = x
            .iter()
            .zip(&best)
            .map(|(&x, best)| (f64::from(x) - best).abs())
            .fold(0.0, f64::max)
            / f64::from(tolerance);
        assert!(
            status == SolveStatus::NotConverged || away <= 8.0,
            "converged {away} tolerances away at {tolerance}"
        );
        if tolerance > 1e-5 {
            assert_eq!(status, SolveStatus::Converged);
        }
    }
}

type Q = Q32<16>;

/// `f = ½‖x‖² − Σx` over `Q32`: the identity, with every `c_j = −1`.
struct Separable {
    n: usize,
    c: Vec<Q>,
    lo: Vec<Q>,
    hi: Vec<Q>,
}

impl MatrixAccess for Separable {
    type Scalar = Q;
    fn dims(&self) -> Dim2 {
        Dim2::new(self.n, self.n)
    }
    fn dimension_kind(&self) -> DimensionKind {
        DimensionKind::Dynamic
    }
    fn get(&self, row: usize, col: usize) -> Result<Q, SolverError> {
        Ok(if row == col { Q::one() } else { Q::zero() })
    }
}

impl QuadraticObjective for Separable {
    type Hessian = Self;
    fn hessian(&self) -> &Self {
        self
    }
    fn linear_term(&self) -> &[Q] {
        &self.c
    }
    fn quadratic_gradient_into(&self, x: &[Q], gradient: &mut [Q]) -> Result<(), SolverError> {
        for ((slot, &x), &c) in gradient.iter_mut().zip(x).zip(&self.c) {
            *slot = Q::from_raw(x.to_raw() + c.to_raw());
        }
        Ok(())
    }
    fn quadratic_term_sizes_into(&self, x: &[Q], sizes: &mut [Q]) -> Result<(), SolverError> {
        for ((slot, &x), &c) in sizes.iter_mut().zip(x).zip(&self.c) {
            *slot = Q::from_raw(x.to_raw().abs() + c.to_raw().abs());
        }
        Ok(())
    }
}

impl BoxBounds for Separable {
    type Inequalities = NoInequalities;
    fn lower_bounds(&self) -> &[Q] {
        &self.lo
    }
    fn upper_bounds(&self) -> &[Q] {
        &self.hi
    }
}

/// Amendment 4: over `Q32` an allowance of `n + 4` steps passed this at its
/// first iteration, 8,750 tolerances from the minimum.
#[test]
fn a_fixed_point_problem_of_a_hundred_thousand_variables_converges_only_near_its_minimum() {
    let n = 100_000;
    let problem = Separable {
        n,
        c: vec![Q::from_raw(-(1 << 16)); n],
        lo: vec![Q::from_raw(-(10 << 16)); n],
        hi: vec![Q::from_raw(10 << 16); n],
    };
    let tolerance = Q::from_raw(7);
    let (status, iterations, x) = solve(&problem, Q::from_raw(1 << 13), tolerance);
    assert_eq!(status, SolveStatus::Converged);
    assert!(iterations > 1);
    let away = x.iter().map(|x| ((1 << 16) - x.to_raw()).abs()).max();
    assert!(away <= Some(8), "{away:?} steps away");
}

/// A quadratic told only through its gradient, which cancels the solve from the
/// first call at a point that is not an iterate.
struct Cancels {
    token: ClusterCancellationToken,
    lo: Vec<f64>,
    hi: Vec<f64>,
    seen: std::cell::RefCell<Vec<Vec<f64>>>,
}

impl Objective for Cancels {
    type Scalar = f64;
    fn variables(&self) -> usize {
        3
    }
    fn gradient_into(&self, x: &[f64], gradient: &mut [f64]) -> Result<(), SolverError> {
        for (slot, x) in gradient.iter_mut().zip(x) {
            *slot = x - 0.5;
        }
        // A step moves every variable here, a test one.
        let mut seen = self.seen.borrow_mut();
        let moved = seen
            .last()
            .map(|last| last.iter().zip(x).filter(|(a, b)| a != b).count());
        if moved == Some(1) {
            self.token.cancel();
        } else {
            seen.push(x.to_vec());
        }
        Ok(())
    }
}

impl BoxBounds for Cancels {
    type Inequalities = NoInequalities;
    fn lower_bounds(&self) -> &[f64] {
        &self.lo
    }
    fn upper_bounds(&self) -> &[f64] {
        &self.hi
    }
}

#[test]
fn cancellation_is_seen_between_the_variables_of_the_test() {
    let token = ClusterCancellationToken::new();
    let problem = Cancels {
        token: token.clone(),
        lo: vec![0.0; 3],
        hi: vec![1.0; 3],
        seen: std::cell::RefCell::new(Vec::new()),
    };
    let mut x = vector(vec![0.0; 3]);
    let mut workspace = BoxWorkspace::new(3).unwrap_or_else(|error| panic!("{error:?}"));
    let config = BoxConfig::new(Step::Uniform(0.5), 1e-9);
    let result = solve_box(&problem, &mut x, &mut workspace, &config, &context(token));
    assert_eq!(result.err(), Some(SolverError::Cancelled));
    // `x` is the last iterate, not the moved copy.
    assert_eq!(
        x.as_slice(),
        problem.seen.borrow().last().unwrap().as_slice()
    );
}
