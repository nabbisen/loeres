//! What `tolerance` does not bound (`0.33.0` S5): the example of
//! `SolveStatus::Converged`, and a linear objective, on the constrained kernel
//! with a row that never binds.

use super::super::{
    ClusterConstrainedWorkspace, ConstrainedProjectedConfig,
    solve_constrained_projected_first_order_dyn,
};
use super::{Qp, dv, scan};
use loeres::{SolveStatus, VectorAccess};
use loeres_backend_std::DenseMatrix;

/// The status, the iterations and the point, from `(0, 0)` with step `1`, for
/// `Q = diag(curvature)`, a box of `±1000` and tolerance `1e-6`.
fn solve(curvature: [f64; 2], c: [f64; 2]) -> (SolveStatus, u32, [f64; 2]) {
    let problem = Qp {
        q: DenseMatrix::from_row_major_vec(2, 2, vec![curvature[0], 0.0, 0.0, curvature[1]])
            .unwrap(),
        c: dv(&c),
        lo: dv(&[-1000.0, -1000.0]),
        hi: dv(&[1000.0, 1000.0]),
        a: DenseMatrix::from_row_major_vec(1, 2, vec![1.0, 0.0]).unwrap(),
        b: dv(&[2000.0]),
    };
    let config = ConstrainedProjectedConfig {
        max_iterations: 5_000,
        tolerance: 1e-6,
        projection_max_sweeps: 100,
        projection_tolerance: 1e-10,
    };
    let mut x = dv(&[0.0, 0.0]);
    let mut workspace = ClusterConstrainedWorkspace::new(2, 1).unwrap();
    let record = solve_constrained_projected_first_order_dyn(
        &problem,
        1.0,
        &mut x,
        &mut workspace,
        &config,
        &scan(),
    )
    .unwrap();
    (
        record.report.status(),
        record.report.iterations_executed(),
        [x.get(0).unwrap(), x.get(1).unwrap()],
    )
}

#[test]
fn converged_is_no_bound_on_the_distance_to_the_minimizer() {
    // The minimizer is `(0, 100)`.
    assert_eq!(
        solve([1.0, 1e-8], [0.0, -1e-6]),
        (SolveStatus::Converged, 1, [0.0, 1e-6])
    );
}

#[test]
fn a_converged_linear_program_need_not_be_optimal() {
    // `Q = 0`: the optimum is `(1000, 1000)`.
    assert_eq!(
        solve([0.0, 0.0], [-1e-6, -1e-6]),
        (SolveStatus::Converged, 1, [1e-6, 1e-6])
    );
}
