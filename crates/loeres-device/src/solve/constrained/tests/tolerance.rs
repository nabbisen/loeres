//! What `tolerance` does not bound (`0.33.0` S5): the example of
//! `SolveStatus::Converged`, and a linear objective, on the constrained kernel
//! with a row that never binds.

use super::super::{ConstrainedSolveConfig, solve_constrained_projected_first_order};
use super::{Qp2x1, workspace_2x1};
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
    let config = ConstrainedSolveConfig {
        max_iterations: 5_000,
        tolerance: 1e-6,
        timing_mode: TimingMode::EarlyExitAllowed,
        projection_max_sweeps: 100,
        projection_tolerance: 1e-10,
    };
    let mut x = FixedVector::from_array([0.0, 0.0]);
    let report = solve_constrained_projected_first_order(
        &problem,
        1.0,
        &mut x,
        &mut workspace_2x1(),
        &config,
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
    // The minimizer is `(0, 100)`.
    assert_eq!(
        solve([1.0, 1e-8], [0.0, -1e-6]),
        Ok((SolveStatus::Converged, 1, [0.0, 1e-6]))
    );
}

#[test]
fn a_converged_linear_program_need_not_be_optimal() {
    // `Q = 0`: the optimum is `(1000, 1000)`.
    assert_eq!(
        solve([0.0, 0.0], [-1e-6, -1e-6]),
        Ok((SolveStatus::Converged, 1, [1e-6, 1e-6]))
    );
}
