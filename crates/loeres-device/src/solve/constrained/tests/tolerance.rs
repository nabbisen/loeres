//! What `tolerance` does and does not bound, on the constrained kernel with a
//! row that never binds: a small step is not convergence (RFC 081 §3), and
//! convergence is no bound on the distance to the minimizer.

use super::{Qp2x1, workspace_2x1};
use super::{Run, solve_stepped};
use crate::config::TimingMode;
use loeres::{SolveStatus, SolverError};
use loeres_backend_static::array::{FixedMatrix, FixedVector};

/// The status, the iterations and the point, from `(0, 0)` with step `1`, for
/// `Q = diag(curvature)`, a box of `±1000` and tolerance `1e-6`.
fn solve(curvature: [f64; 2], c: [f64; 2]) -> Result<(SolveStatus, u32, [f64; 2]), SolverError> {
    let problem = Qp2x1 {
        q: FixedMatrix::from_row_major_array([curvature[0], 0.0, 0.0, curvature[1]]),
        c: FixedVector::from_array(c),
        lo: FixedVector::from_array([-1000.0, -1000.0]),
        hi: FixedVector::from_array([1000.0, 1000.0]),
        a: FixedMatrix::from_row_major_array([1.0, 0.0]),
        b: FixedVector::from_array([2000.0]),
    };
    let config = Run {
        max_iterations: 5_000,
        tolerance: 1e-6,
        timing_mode: TimingMode::EarlyExitAllowed,
        projection_max_sweeps: 100,
        projection_tolerance: 1e-10,
    };
    let mut x = FixedVector::from_array([0.0, 0.0]);
    let report = solve_stepped(&problem, 1.0, &mut x, &mut workspace_2x1(), &config)?;
    let core = report.core();
    Ok((
        core.status(),
        core.iterations_executed(),
        [x.as_slice()[0], x.as_slice()[1]],
    ))
}

/// A step no longer than `tolerance` moves this a hundred units short of its
/// minimum, `(0, 100)`; `x₁` can still be improved, so it is not `Converged`.
#[test]
fn a_small_step_is_not_convergence() {
    let outcome = solve([1.0, 1e-8], [0.0, -1e-6]);
    assert!(
        matches!(outcome, Ok((SolveStatus::NotConverged, 5_000, x)) if x[1] < 0.01),
        "{outcome:?}"
    );
}

/// A linear objective: a variable without curvature or price is excused
/// nothing. The optimum is `(1000, 1000)`.
#[test]
fn a_linear_program_is_not_converged_while_it_can_be_improved() {
    let outcome = solve([0.0, 0.0], [-1e-6, -1e-6]);
    assert!(
        matches!(outcome, Ok((SolveStatus::NotConverged, 5_000, x)) if x[0] < 0.01),
        "{outcome:?}"
    );
}

/// `Q = [[1, k], [k, 1]]`, `k` just under 1, minimized at `(3, −3)`. At the
/// origin each variable alone is within `tolerance` of its best value, so the
/// solve is `Converged` there: the example of `SolveStatus::Converged`.
#[test]
fn converged_is_no_bound_on_the_distance_to_the_minimizer() -> Result<(), SolverError> {
    let k = 0.999_999_999_999;
    let problem = Qp2x1 {
        q: FixedMatrix::from_row_major_array([1.0, k, k, 1.0]),
        c: FixedVector::from_array([-3e-12, 3e-12]),
        lo: FixedVector::from_array([-5.0, -5.0]),
        hi: FixedVector::from_array([5.0, 5.0]),
        a: FixedMatrix::from_row_major_array([1.0, 0.0]),
        b: FixedVector::from_array([2000.0]),
    };
    let config = Run {
        max_iterations: 100,
        tolerance: 1e-8,
        timing_mode: TimingMode::EarlyExitAllowed,
        projection_max_sweeps: 100,
        projection_tolerance: 1e-10,
    };
    let mut x = FixedVector::from_array([0.0, 0.0]);
    let report = solve_stepped(&problem, 0.5, &mut x, &mut workspace_2x1(), &config)?;
    assert_eq!(report.status(), SolveStatus::Converged);
    assert!(
        x.as_slice().iter().all(|v| v.abs() < 1e-8),
        "{:?}",
        x.as_slice()
    );
    Ok(())
}
