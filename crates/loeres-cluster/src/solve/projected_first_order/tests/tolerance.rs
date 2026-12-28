//! What `tolerance` does not bound (`0.33.0` S5): the example of
//! `SolveStatus::Converged`, on the box kernel.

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
    let mut workspace = ClusterProjectedFirstOrderWorkspace::new(2).unwrap();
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

#[test]
fn converged_is_no_bound_on_the_distance_to_the_minimizer() {
    assert_eq!(solve(1e-6), (SolveStatus::Converged, 1, [0.0, 1e-6]));

    // A smaller value stops later, and is still about 100 from `(0, 100)`.
    let (status, iterations, x) = solve(9.9999e-7);
    assert_eq!(status, SolveStatus::Converged);
    assert!(iterations > 100, "{iterations}");
    assert!(x[1] < 0.01, "{x:?}");
}
