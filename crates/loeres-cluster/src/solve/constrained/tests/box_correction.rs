//! RFC 077 §4.2: a box increment that is not finite is `Overflow`.
//!
//! `Q = qI`, `c = -qx₀` and a step of one, from `x₀`: the candidate is `x₀` and
//! the solve is its projection.

use super::super::{
    ClusterConstrainedWorkspace, ConstrainedProjectedConfig,
    solve_constrained_projected_first_order_dyn,
};
use super::{Dense, dv, scan};
use loeres::{Fault, Input, InputFault, SolveStatus, SolverError, VectorAccess};
use loeres_backend_std::DenseMatrix;

/// A problem in units of `scale`.
struct Case {
    q: f64,
    x0: [f64; 2],
    lo: [f64; 2],
    hi: [f64; 2],
    a: [f64; 4],
    b: [f64; 2],
}

/// Two rows that both push `x₁` up, past the box's lower side of them. The
/// nearest point is `(0.1, 1.4)`.
const CORNER: Case = Case {
    q: 1.0,
    x0: [0.8, 0.5],
    lo: [-1.5, -1.5],
    hi: [0.8, 1.5],
    a: [0.0, -1.0, 1.0, -1.0],
    b: [-1.4, -1.3],
};

/// No row touches `x₀`, which starts above its upper bound by more than the
/// type holds at `1e308`. The target is finite and its difference from the
/// bound is not. `q = 0`, so that no later gradient overflows first.
const ABOVE: Case = Case {
    q: 0.0,
    x0: [1.5, 0.0],
    lo: [-1.5, -1.5],
    hi: [-1.0, 1.5],
    a: [0.0, 1.0, 0.0, -1.0],
    b: [1.0, 1.0],
};

/// The status or the error, and `x` afterwards.
fn solve(case: &Case, scale: f64, tolerance: f64) -> (Result<SolveStatus, SolverError>, Vec<f64>) {
    let scaled = |values: &[f64; 2]| values.map(|value| value * scale);
    let x0 = scaled(&case.x0);
    let q = DenseMatrix::from_row_major_vec(2, 2, vec![case.q, 0.0, 0.0, case.q]);
    let a = DenseMatrix::from_row_major_vec(2, 2, case.a.to_vec());
    let (Ok(q), Ok(a)) = (q, a) else {
        return (
            Err(SolverError::InvalidDimension(InputFault::new(
                Input::Matrix,
                Fault::Rejected,
            ))),
            Vec::new(),
        );
    };
    let problem = Dense {
        q,
        c: dv(&x0.map(|value| -case.q * value)),
        lo: dv(&scaled(&case.lo)),
        hi: dv(&scaled(&case.hi)),
        a,
        b: dv(&scaled(&case.b)),
    };
    let config = ConstrainedProjectedConfig {
        max_iterations: 8,
        tolerance,
        projection_max_sweeps: 200,
        projection_tolerance: tolerance,
    };
    let mut x = dv(&x0);
    let result = ClusterConstrainedWorkspace::new(2, 2).and_then(|mut workspace| {
        solve_constrained_projected_first_order_dyn(
            &problem,
            1.0,
            &mut x,
            &mut workspace,
            &config,
            &scan(),
        )
    });
    let after = (0..2).filter_map(|j| x.get(j).ok()).collect();
    (result.map(|record| record.report.status()), after)
}

#[test]
fn an_infinite_box_target_is_overflow() {
    let (result, x) = solve(&CORNER, 1.0e308, 1.0e302);
    let given = CORNER.x0.map(|value| value * 1.0e308).to_vec();
    assert_eq!((result, x), (Err(SolverError::Overflow), given));
}

#[test]
fn a_finite_target_with_an_infinite_increment_is_overflow() {
    let (result, x) = solve(&ABOVE, 1.0e308, 1.0e302);
    let given = ABOVE.x0.map(|value| value * 1.0e308).to_vec();
    assert_eq!((result, x), (Err(SolverError::Overflow), given));
}

#[test]
fn the_same_problem_within_range_still_converges() {
    let (result, x) = solve(&CORNER, 1.0e8, 1.0e2);
    assert_eq!(result, Ok(SolveStatus::Converged));
    assert!(
        x.len() == 2 && (x[0] - 0.1e8).abs() <= 1.0e3 && (x[1] - 1.4e8).abs() <= 1.0e3,
        "{x:?}"
    );
}
