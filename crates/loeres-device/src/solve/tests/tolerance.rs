//! What `tolerance` does and does not bound, on the box kernel: a small step is
//! not convergence (RFC 081 §3), and convergence is no bound on the distance to
//! the minimizer.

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

/// A step no longer than `tolerance` moves this a hundred units short of its
/// minimum; `x₁` can still be improved, so it is not `Converged`.
#[test]
fn a_small_step_is_not_convergence() {
    for tolerance in [1e-6, 9.9999e-7] {
        let outcome = solve(tolerance);
        assert!(
            matches!(outcome, Ok((SolveStatus::NotConverged, 5_000, x)) if x[1] < 0.01),
            "{outcome:?}"
        );
    }
}

/// `f(x) = ½ (x₀² + x₁²) + k x₀x₁ − 3e-12 x₀ + 3e-12 x₁`, `k` just under 1,
/// minimized at `(3, −3)`.
struct Cancelling {
    lo: FixedVector<f64, 2>,
    hi: FixedVector<f64, 2>,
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
fn converged_is_no_bound_on_the_distance_to_the_minimizer() -> Result<(), SolverError> {
    let problem = Cancelling {
        lo: FixedVector::from_array([-5.0, -5.0]),
        hi: FixedVector::from_array([5.0, 5.0]),
    };
    let mut x = FixedVector::from_array([0.0, 0.0]);
    let run = config(100, 1e-8, TimingMode::EarlyExitAllowed);
    let report = solve_stepped(&problem, &mut x, &mut workspace(), &run)?;
    assert_eq!(report.status(), SolveStatus::Converged);
    assert!(
        x.as_slice().iter().all(|v| v.abs() < 1e-8),
        "{:?}",
        x.as_slice()
    );
    Ok(())
}
