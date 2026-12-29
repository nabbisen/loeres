//! What `tolerance` does and does not bound, on the constrained kernel with a
//! row that never binds: a small step is not convergence (RFC 081 §3), and
//! convergence is no bound on the distance to the minimizer.

use super::super::ConstrainedWorkspace;
use super::{Qp, dv, scan};
use super::{limits, solve_stepped};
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
    let config = limits(5_000, 1e-6, 100, 1e-10);
    let mut x = dv(&[0.0, 0.0]);
    let mut workspace = ConstrainedWorkspace::new(2, 1).unwrap();
    let record = solve_stepped(&problem, 1.0, &mut x, &mut workspace, &config, &scan()).unwrap();
    (
        record.report().status(),
        record.report().iterations_executed(),
        [x.get(0).unwrap(), x.get(1).unwrap()],
    )
}

/// A step no longer than `tolerance` moves this a hundred units short of its
/// minimum, `(0, 100)`; `x₁` can still be improved, so it is not `Converged`.
#[test]
fn a_small_step_is_not_convergence() {
    let (status, iterations, x) = solve([1.0, 1e-8], [0.0, -1e-6]);
    assert_eq!((status, iterations), (SolveStatus::NotConverged, 5_000));
    assert!(x[1] < 0.01, "{x:?}");
}

/// A linear objective: a variable without curvature or price is excused
/// nothing. The optimum is `(1000, 1000)`.
#[test]
fn a_linear_program_is_not_converged_while_it_can_be_improved() {
    let (status, iterations, x) = solve([0.0, 0.0], [-1e-6, -1e-6]);
    assert_eq!((status, iterations), (SolveStatus::NotConverged, 5_000));
    assert!(x[0] < 0.01, "{x:?}");
}

/// `Q = [[1, k], [k, 1]]`, `k` just under 1, minimized at `(3, −3)`. At the
/// origin each variable alone is within `tolerance` of its best value, so the
/// solve is `Converged` there: the example of `SolveStatus::Converged`.
#[test]
fn converged_is_no_bound_on_the_distance_to_the_minimizer() {
    let k = 0.999_999_999_999;
    let problem = Qp {
        q: DenseMatrix::from_row_major_vec(2, 2, vec![1.0, k, k, 1.0]).unwrap(),
        c: dv(&[-3e-12, 3e-12]),
        lo: dv(&[-5.0, -5.0]),
        hi: dv(&[5.0, 5.0]),
        a: DenseMatrix::from_row_major_vec(1, 2, vec![1.0, 0.0]).unwrap(),
        b: dv(&[2000.0]),
    };
    let config = limits(100, 1e-8, 100, 1e-10);
    let mut x = dv(&[0.0, 0.0]);
    let mut workspace = ConstrainedWorkspace::new(2, 1).unwrap();
    let record = solve_stepped(&problem, 0.5, &mut x, &mut workspace, &config, &scan()).unwrap();
    assert_eq!(record.report().status(), SolveStatus::Converged);
    assert!((0..2).all(|i| x.get(i).unwrap().abs() < 1e-8));
}
