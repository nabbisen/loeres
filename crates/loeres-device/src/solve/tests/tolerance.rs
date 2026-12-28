//! What `tolerance` does not bound (`0.33.0` S5): the example of
//! `SolveStatus::Converged`, on the box kernel.

use super::fixtures::{Stepped, config, solve_stepped};
use super::*;
use loeres::{BoxBounds, NoInequalities, Objective};

/// `f(x) = ½ x₀² + ½ 1e-8 x₁² − 1e-6 x₁`, minimized at `(0, 100)`.
struct Flat {
    lo: FixedVector<f64, 2>,
    hi: FixedVector<f64, 2>,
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
fn solve(tolerance: f64) -> Result<(SolveStatus, u32, [f64; 2]), SolverError> {
    let problem = Flat {
        lo: FixedVector::from_array([-1000.0, -1000.0]),
        hi: FixedVector::from_array([1000.0, 1000.0]),
    };
    let mut x = FixedVector::from_array([0.0, 0.0]);
    let report = solve_stepped(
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
