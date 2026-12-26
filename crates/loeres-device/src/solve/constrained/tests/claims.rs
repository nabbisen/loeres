//! What `converged`, a step bound and a printed violation do **not** establish
//! (RFC 080 §2). Each test is one case of that table, so the documents that
//! describe it cannot go stale unnoticed.

use super::super::{
    ConstrainedSolveConfig, ConstrainedSolveReport, solve_constrained_projected_first_order,
};
use super::{Qp2x1, Qp2x2, identity_2x2, workspace_2x1, workspace_2x2};
use crate::config::TimingMode;
use loeres::{Fault, Input, InputFault, QuadraticProgram, SolveStatus, SolverError};
use loeres_backend_static::array::{FixedMatrix, FixedVector};

/// The command line's defaults, with the given projection cap.
fn config(projection_max_sweeps: u32) -> ConstrainedSolveConfig<f64> {
    ConstrainedSolveConfig {
        max_iterations: 5_000,
        tolerance: 1e-10,
        timing_mode: TimingMode::EarlyExitAllowed,
        projection_max_sweeps,
        projection_tolerance: 1e-10,
    }
}

/// One row, `a · x ≤ b`, from `start`.
fn one_row(
    problem: &Qp2x1,
    step: f64,
    start: [f64; 2],
    sweeps: u32,
) -> Result<(ConstrainedSolveReport<f64>, [f64; 2]), SolverError> {
    let mut x = FixedVector::from_array(start);
    let report = solve_constrained_projected_first_order(
        problem,
        step,
        &mut x,
        &mut workspace_2x1(),
        &config(sweeps),
    )?;
    Ok((report, [x.as_slice()[0], x.as_slice()[1]]))
}

/// Two rows, from `start`, with step `1`.
fn two_rows(
    problem: &Qp2x2,
    start: [f64; 2],
) -> Result<(ConstrainedSolveReport<f64>, [f64; 2]), SolverError> {
    let mut x = FixedVector::from_array(start);
    let report = solve_constrained_projected_first_order(
        problem,
        1.0,
        &mut x,
        &mut workspace_2x2(),
        &config(100_000),
    )?;
    Ok((report, [x.as_slice()[0], x.as_slice()[1]]))
}

/// `Q = diag(q)` and a row that never binds.
fn loose_row(q: f64, c: [f64; 2], lo: [f64; 2], hi: [f64; 2]) -> Qp2x1 {
    Qp2x1 {
        q: FixedMatrix::from_row_major_array([q, 0.0, 0.0, q]),
        c: FixedVector::from_array(c),
        lo: FixedVector::from_array(lo),
        hi: FixedVector::from_array(hi),
        a: FixedMatrix::from_row_major_array([1.0, 0.0]),
        b: FixedVector::from_array([1e12]),
    }
}

/// G2: a step that moves nothing is not an optimum. `1 + 1e-20` is `1`; the
/// minimum is at `x₀ = 1000`.
#[test]
fn a_point_a_step_leaves_where_it_was_need_not_be_optimal() {
    let problem = loose_row(0.0, [-1e-20, 0.0], [0.0, 0.0], [1000.0, 1000.0]);
    let result = one_row(&problem, 1.0, [1.0, 0.0], 100_000);
    assert!(
        matches!(result, Ok((report, x))
            if report.core().status() == SolveStatus::Converged && x == [1.0, 0.0]),
        "{result:?}"
    );
}

/// G3 and G4: the projection met its stopping test, the step is below `2/U`,
/// and the point is not the minimum, which is `(0, 0)`.
#[test]
fn a_step_below_two_over_u_with_an_inexact_projection_converges_off_the_minimum() {
    let problem = Qp2x2 {
        q: identity_2x2(),
        c: FixedVector::from_array([-1.0, 0.0]),
        lo: FixedVector::from_array([-10.0, -10.0]),
        hi: FixedVector::from_array([10.0, 10.0]),
        // x₁ ≤ 0 and 1e-11·x₀ ≤ x₁.
        a: FixedMatrix::from_row_major_array([0.0, 1.0, 1e-11, -1.0]),
        b: FixedVector::from_array([0.0, 0.0]),
    };
    let upper = problem.curvature_bounds().map(|b| b.lambda_max_upper);
    assert_eq!(upper, Ok(1.0), "the step `1` is below `2/U`");
    let result = two_rows(&problem, [1.0, 0.0]);
    assert!(
        matches!(result, Ok((report, x))
            if report.core().status() == SolveStatus::Converged
                && report.projection_cap_hits() == 0
                && x == [1.0, 1e-11]),
        "{result:?}"
    );
}

/// G5: refused although the box would have held it at the minimum, `(1, 0)`.
#[test]
fn a_step_over_two_over_l_is_refused_even_where_a_bound_would_hold_it() {
    let problem = loose_row(1.0, [-10.0, 0.0], [0.0, 0.0], [1.0, 1.0]);
    let refused = one_row(&problem, 3.0, [0.0, 0.0], 100_000);
    let fault = InputFault::new(Input::Step, Fault::StepTooLarge);
    assert!(
        matches!(refused, Err(SolverError::InvalidInput(f)) if f == fault),
        "{refused:?}"
    );
    let smaller = one_row(&problem, 1.0, [0.0, 0.0], 100_000);
    assert!(
        matches!(smaller, Ok((report, x))
            if report.core().status() == SolveStatus::Converged && x == [1.0, 0.0]),
        "{smaller:?}"
    );
}

/// G7: `x₀ ≤ 0` and `x₀ ≥ 5e-11` have no common point, and the gap is within
/// `projection_tolerance`.
#[test]
fn a_set_empty_by_less_than_the_projection_tolerance_can_converge() {
    let problem = Qp2x2 {
        q: identity_2x2(),
        c: FixedVector::from_array([0.0, 0.0]),
        lo: FixedVector::from_array([-1.0, -1.0]),
        hi: FixedVector::from_array([1.0, 1.0]),
        a: FixedMatrix::from_row_major_array([1.0, 0.0, -1.0, 0.0]),
        b: FixedVector::from_array([0.0, -5e-11]),
    };
    let result = two_rows(&problem, [0.0, 0.0]);
    assert!(
        matches!(result, Ok((report, _))
            if report.core().status() == SolveStatus::Converged),
        "{result:?}"
    );
}

/// G8: the bounds fix `x = (1e9, 1e-8)`, so `x₀ + x₁ ≤ 1e9` is broken by
/// `1e-8`, a hundred times the tolerance. The sum rounds to `1e9`.
#[test]
fn rounding_can_hide_a_violation_that_is_small_beside_a_rows_terms() {
    let problem = Qp2x1 {
        q: identity_2x2(),
        c: FixedVector::from_array([0.0, 0.0]),
        lo: FixedVector::from_array([1e9, 1e-8]),
        hi: FixedVector::from_array([1e9, 1e-8]),
        a: FixedMatrix::from_row_major_array([1.0, 1.0]),
        b: FixedVector::from_array([1e9]),
    };
    let result = one_row(&problem, 1.0, [1e9, 1e-8], 100_000);
    assert!(
        matches!(result, Ok((report, x))
            if report.core().status() == SolveStatus::Converged
                && report.max_constraint_violation() == 0.0
                && x == [1e9, 1e-8]),
        "{result:?}"
    );
}

/// G9: a projection cut off after one sweep, with a violation of `0`.
#[test]
fn a_projection_cut_off_need_not_show_a_violation() {
    let problem = Qp2x1 {
        q: identity_2x2(),
        c: FixedVector::from_array([-2.0, -2.0]),
        lo: FixedVector::from_array([-10.0, -10.0]),
        hi: FixedVector::from_array([10.0, 10.0]),
        a: FixedMatrix::from_row_major_array([1.0, 1.0]),
        b: FixedVector::from_array([1.0]),
    };
    let result = one_row(&problem, 1.0, [0.0, 0.0], 1);
    assert!(
        matches!(result, Ok((report, _))
            if report.core().status() == SolveStatus::NotConverged
                && report.projection_cap_hits() > 0
                && report.max_constraint_violation() == 0.0),
        "{result:?}"
    );
}
