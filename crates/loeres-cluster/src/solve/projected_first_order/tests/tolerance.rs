//! What `tolerance` does and does not bound, on the box kernel: a small step is
//! not convergence (RFC 081 §3), and convergence is no bound on the distance to
//! the minimizer.

use super::*;
use loeres::SolveStatus;

/// `f(x) = ½ x₀² + ½ 1e-8 x₁² − 1e-6 x₁`, minimized at `(0, 100)`.
struct Flat {
    lo: DenseVector<f64>,
    hi: DenseVector<f64>,
}

impl Objective for Flat {
    type Scalar = f64;
    fn variables(&self) -> usize {
        2
    }
    fn gradient_into(&self, x: &[f64], grad: &mut [f64]) -> Result<(), SolverError> {
        grad.copy_from_slice(&[x[0], 1e-8 * x[1] - 1e-6]);
        Ok(())
    }
}

impl BoxBounds for Flat {
    type Inequalities = NoInequalities;
    fn lower_bounds(&self) -> &[f64] {
        self.lo.as_slice()
    }
    fn upper_bounds(&self) -> &[f64] {
        self.hi.as_slice()
    }
}

impl Stepped for Flat {
    fn step(&self) -> f64 {
        1.0
    }
}

/// The status, the iterations and the point, from `(0, 0)`.
fn solve(tolerance: f64) -> (SolveStatus, u32, [f64; 2]) {
    let problem = Flat {
        lo: dv(&[-1000.0, -1000.0]),
        hi: dv(&[1000.0, 1000.0]),
    };
    let mut x = dv(&[0.0, 0.0]);
    let mut workspace = BoxWorkspace::new(2).unwrap();
    let record = solve_stepped(
        &problem,
        &mut x,
        &mut workspace,
        &cfg(5_000, tolerance),
        &ctx(ClusterValidationPolicy::ValidateAllInputs),
    )
    .unwrap();
    (
        record.report().status(),
        record.report().iterations_executed(),
        [x.get(0).unwrap(), x.get(1).unwrap()],
    )
}

/// A step no longer than `tolerance` moves this a hundred units short of its
/// minimum; `x₁` can still be improved, so it is not `Converged`.
#[test]
fn a_small_step_is_not_convergence() {
    for tolerance in [1e-6, 9.9999e-7] {
        let (status, iterations, x) = solve(tolerance);
        assert_eq!((status, iterations), (SolveStatus::NotConverged, 5_000));
        assert!(x[1] < 0.01, "{x:?}");
    }
}

/// `f(x) = ½ (x₀² + x₁²) + k x₀x₁ − 3e-12 x₀ + 3e-12 x₁`, `k` just under 1,
/// minimized at `(3, −3)`.
struct Cancelling {
    lo: DenseVector<f64>,
    hi: DenseVector<f64>,
}

impl Objective for Cancelling {
    type Scalar = f64;
    fn variables(&self) -> usize {
        2
    }
    fn gradient_into(&self, x: &[f64], grad: &mut [f64]) -> Result<(), SolverError> {
        let k = 0.999_999_999_999;
        grad.copy_from_slice(&[x[0] + k * x[1] - 3e-12, k * x[0] + x[1] + 3e-12]);
        Ok(())
    }
}

impl BoxBounds for Cancelling {
    type Inequalities = NoInequalities;
    fn lower_bounds(&self) -> &[f64] {
        self.lo.as_slice()
    }
    fn upper_bounds(&self) -> &[f64] {
        self.hi.as_slice()
    }
}

impl Stepped for Cancelling {
    fn step(&self) -> f64 {
        0.5
    }
}

/// Each variable alone is within `tolerance` of its best value and the point
/// is more than 4 from the minimum: the example of `SolveStatus::Converged`.
#[test]
fn converged_is_no_bound_on_the_distance_to_the_minimizer() {
    let problem = Cancelling {
        lo: dv(&[-5.0, -5.0]),
        hi: dv(&[5.0, 5.0]),
    };
    let mut x = dv(&[0.0, 0.0]);
    let mut workspace = BoxWorkspace::new(2).unwrap();
    let context = ctx(ClusterValidationPolicy::ValidateAllInputs);
    let config = cfg(100, 1e-8);
    let record = solve_stepped(&problem, &mut x, &mut workspace, &config, &context).unwrap();
    assert_eq!(record.report().status(), SolveStatus::Converged);
    assert!(
        x.as_slice().iter().all(|v| v.abs() < 1e-8),
        "{:?}",
        x.as_slice()
    );
}
