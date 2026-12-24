//! What `tolerance` does not bound (`0.33.0` S5): the example of
//! `SolveStatus::Converged`, on the box kernel.

use super::*;
use loeres::{VectorAccess, VectorAccessMut};

/// `f(x) = ½ x₀² + ½ 1e-8 x₁² − 1e-6 x₁`, minimized at `(0, 100)`.
struct Flat {
    lo: FixedVector<f64, 2>,
    hi: FixedVector<f64, 2>,
}

impl ProjectedFirstOrderProblem<f64, 2> for Flat {
    type Bounds = FixedVector<f64, 2>;
    fn validate_boundary(&self) -> Result<(), SolverError> {
        Ok(())
    }
    fn lower_bound(&self) -> &FixedVector<f64, 2> {
        &self.lo
    }
    fn upper_bound(&self) -> &FixedVector<f64, 2> {
        &self.hi
    }
    fn step_scale(&self) -> f64 {
        1.0
    }
    fn gradient_at(
        &self,
        x: &FixedVector<f64, 2>,
        grad: &mut FixedVector<f64, 2>,
    ) -> Result<(), SolverError> {
        grad.set(0, x.get(0)?)?;
        grad.set(1, 1e-8 * x.get(1)? - 1e-6)
    }
    fn objective_at(&self, x: &FixedVector<f64, 2>) -> Result<f64, SolverError> {
        let (x0, x1) = (x.get(0)?, x.get(1)?);
        Ok(0.5 * x0 * x0 + 0.5e-8 * x1 * x1 - 1e-6 * x1)
    }
}

/// The status, the iterations and the point, from `(0, 0)`.
fn solve(tolerance: f64) -> Result<(SolveStatus, u32, [f64; 2]), SolverError> {
    let problem = Flat {
        lo: FixedVector::from_array([-1000.0, -1000.0]),
        hi: FixedVector::from_array([1000.0, 1000.0]),
    };
    let mut x = FixedVector::from_array([0.0, 0.0]);
    let report = solve_projected_first_order(
        &problem,
        &mut x,
        &mut workspace(),
        &config(5_000, tolerance, TimingMode::EarlyExitAllowed),
    )?;
    let core = report.core();
    Ok((
        core.status(),
        core.iterations_executed(),
        [x.as_slice()[0], x.as_slice()[1]],
    ))
}

#[test]
fn converged_is_no_bound_on_the_distance_to_the_minimizer() {
    assert_eq!(solve(1e-6), Ok((SolveStatus::Converged, 1, [0.0, 1e-6])));

    // A smaller value stops later, and is still about 100 from `(0, 100)`.
    let smaller = solve(9.9999e-7);
    assert!(
        matches!(smaller, Ok((SolveStatus::Converged, iterations, x))
            if iterations > 100 && x[1] < 0.01),
        "{smaller:?}"
    );
}
