//! RFC 077 §4.2: a box increment that is not finite is `Overflow`.
//!
//! `Q = qI`, `c = -qx₀` and a step of one, from `x₀`: the candidate is `x₀` and
//! the solve is its projection.

use super::super::{
    ConstrainedProjectedWorkspace, ConstrainedSolveConfig, solve_constrained_projected_first_order,
};
use crate::config::TimingMode;
use loeres::{BoxBounds, LinearInequalities, QuadraticObjective, SolveStatus, SolverError};
use loeres_backend_static::array::{FixedMatrix, FixedVector};

struct Nearest {
    q: FixedMatrix<f64, 2, 2, 4>,
    c: FixedVector<f64, 2>,
    lo: FixedVector<f64, 2>,
    hi: FixedVector<f64, 2>,
    a: FixedMatrix<f64, 2, 2, 4>,
    b: FixedVector<f64, 2>,
}

impl QuadraticObjective<f64> for Nearest {
    type Hessian = FixedMatrix<f64, 2, 2, 4>;
    type Linear = FixedVector<f64, 2>;
    fn hessian(&self) -> &Self::Hessian {
        &self.q
    }
    fn linear_term(&self) -> &Self::Linear {
        &self.c
    }
}

impl BoxBounds<f64> for Nearest {
    type Bound = FixedVector<f64, 2>;
    fn lower_bounds(&self) -> &Self::Bound {
        &self.lo
    }
    fn upper_bounds(&self) -> &Self::Bound {
        &self.hi
    }
}

impl LinearInequalities<f64> for Nearest {
    type Constraints = FixedMatrix<f64, 2, 2, 4>;
    type Rhs = FixedVector<f64, 2>;
    fn constraint_matrix(&self) -> &Self::Constraints {
        &self.a
    }
    fn constraint_rhs(&self) -> &Self::Rhs {
        &self.b
    }
}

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
fn solve(case: &Case, scale: f64, tolerance: f64) -> (Result<SolveStatus, SolverError>, [f64; 2]) {
    let x0 = case.x0.map(|value| value * scale);
    let problem = Nearest {
        q: FixedMatrix::from_row_major_array([case.q, 0.0, 0.0, case.q]),
        c: FixedVector::from_array(x0.map(|value| -case.q * value)),
        lo: FixedVector::from_array(case.lo.map(|value| value * scale)),
        hi: FixedVector::from_array(case.hi.map(|value| value * scale)),
        a: FixedMatrix::from_row_major_array(case.a),
        b: FixedVector::from_array(case.b.map(|value| value * scale)),
    };
    let mut workspace = ConstrainedProjectedWorkspace::<f64, 2, 2>::new(
        FixedVector::from_array([0.0; 2]),
        FixedVector::from_array([0.0; 2]),
        FixedVector::from_array([0.0; 2]),
        FixedVector::from_array([0.0; 2]),
        FixedVector::from_array([0.0; 2]),
    );
    let config = ConstrainedSolveConfig {
        max_iterations: 8,
        tolerance,
        timing_mode: TimingMode::EarlyExitAllowed,
        projection_max_sweeps: 200,
        projection_tolerance: tolerance,
    };
    let mut x = FixedVector::from_array(x0);
    let result =
        solve_constrained_projected_first_order(&problem, 1.0, &mut x, &mut workspace, &config)
            .map(|report| report.status());
    let mut after = [0.0; 2];
    after.copy_from_slice(x.as_slice());
    (result, after)
}

#[test]
fn an_infinite_box_target_is_overflow() {
    let (result, x) = solve(&CORNER, 1.0e308, 1.0e302);
    let given = CORNER.x0.map(|value| value * 1.0e308);
    assert_eq!((result, x), (Err(SolverError::Overflow), given));
}

#[test]
fn a_finite_target_with_an_infinite_increment_is_overflow() {
    let (result, x) = solve(&ABOVE, 1.0e308, 1.0e302);
    let given = ABOVE.x0.map(|value| value * 1.0e308);
    assert_eq!((result, x), (Err(SolverError::Overflow), given));
}

#[test]
fn the_same_problem_within_range_still_converges() {
    let (result, x) = solve(&CORNER, 1.0e8, 1.0e2);
    assert_eq!(result, Ok(SolveStatus::Converged));
    assert!(
        (x[0] - 0.1e8).abs() <= 1.0e3 && (x[1] - 1.4e8).abs() <= 1.0e3,
        "{x:?}"
    );
}
