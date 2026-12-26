//! What `converged`, a step bound and a printed violation do **not** establish
//! (RFC 080 §2). Each test is one case of that table, so the documents that
//! describe it cannot go stale unnoticed.

use super::super::{
    ClusterConstrainedWorkspace, ConstrainedProjectedConfig, ConstrainedSolveRecord,
    solve_constrained_projected_first_order_dyn,
};
use super::{Qp, dv, run, scan, valid};
use crate::runtime::ClusterValidationPolicy;
use loeres::validation::{TrustToken, TrustedByCaller, ValidationScope};
use loeres::{Fault, Input, InputFault, QuadraticProgram, SolveStatus, SolverError, VectorAccess};
use loeres_backend_std::{DenseMatrix, DenseVector};

type Program = Qp<DenseMatrix<f64>, DenseVector<f64>>;

/// A record and the point it describes.
type Solved = Result<(ConstrainedSolveRecord<f64>, [f64; 2]), SolverError>;

/// From `start`, with the command line's defaults and the given projection cap.
fn solve(problem: &Program, step: f64, start: [f64; 2], sweeps: u32) -> Solved {
    let config = ConstrainedProjectedConfig {
        max_iterations: 5_000,
        tolerance: 1e-10,
        projection_max_sweeps: sweeps,
        projection_tolerance: 1e-10,
    };
    let shape = problem.shape()?;
    let mut x = dv(&start);
    let mut workspace = ClusterConstrainedWorkspace::new(shape.variables, shape.constraints)?;
    let record = solve_constrained_projected_first_order_dyn(
        problem,
        step,
        &mut x,
        &mut workspace,
        &config,
        &scan(),
    )?;
    Ok((record, [x.get(0)?, x.get(1)?]))
}

/// `Q`, `c`, the box and the rows of `a`, over two variables.
fn program(q: [f64; 4], c: [f64; 2], lo: [f64; 2], hi: [f64; 2], a: &[f64], b: &[f64]) -> Program {
    Qp {
        q: DenseMatrix::from_row_major_vec(2, 2, q.to_vec()).unwrap(),
        c: dv(&c),
        lo: dv(&lo),
        hi: dv(&hi),
        a: DenseMatrix::from_row_major_vec(b.len(), 2, a.to_vec()).unwrap(),
        b: dv(b),
    }
}

/// `Q = diag(q)` and a row that never binds.
fn loose_row(q: f64, c: [f64; 2], lo: [f64; 2], hi: [f64; 2]) -> Program {
    program([q, 0.0, 0.0, q], c, lo, hi, &[1.0, 0.0], &[1e12])
}

/// G2: a step that moves nothing is not an optimum. `1 + 1e-20` is `1`; the
/// minimum is at `x₀ = 1000`.
#[test]
fn a_point_a_step_leaves_where_it_was_need_not_be_optimal() {
    let problem = loose_row(0.0, [-1e-20, 0.0], [0.0, 0.0], [1000.0, 1000.0]);
    let result = solve(&problem, 1.0, [1.0, 0.0], 100_000);
    assert!(
        matches!(result, Ok((record, x))
            if record.report.status() == SolveStatus::Converged && x == [1.0, 0.0]),
        "{result:?}"
    );
}

/// G3 and G4: the projection met its stopping test, the step is below `2/U`,
/// and the point is not the minimum, which is `(0, 0)`.
#[test]
fn a_step_below_two_over_u_with_an_inexact_projection_converges_off_the_minimum() {
    // x₁ ≤ 0 and 1e-11·x₀ ≤ x₁.
    let problem = program(
        [1.0, 0.0, 0.0, 1.0],
        [-1.0, 0.0],
        [-10.0, -10.0],
        [10.0, 10.0],
        &[0.0, 1.0, 1e-11, -1.0],
        &[0.0, 0.0],
    );
    let upper = problem.curvature_bounds().map(|b| b.lambda_max_upper);
    assert_eq!(upper, Ok(1.0), "the step `1` is below `2/U`");
    let result = solve(&problem, 1.0, [1.0, 0.0], 100_000);
    assert!(
        matches!(result, Ok((record, x))
            if record.report.status() == SolveStatus::Converged
                && record.projection_cap_hits == 0
                && x == [1.0, 1e-11]),
        "{result:?}"
    );
}

/// G5: refused although the box would have held it at the minimum, `(1, 0)`.
#[test]
fn a_step_over_two_over_l_is_refused_even_where_a_bound_would_hold_it() {
    let problem = loose_row(1.0, [-10.0, 0.0], [0.0, 0.0], [1.0, 1.0]);
    let refused = solve(&problem, 3.0, [0.0, 0.0], 100_000);
    let fault = InputFault::new(Input::Step, Fault::StepTooLarge);
    assert!(
        matches!(refused, Err(SolverError::InvalidInput(f)) if f == fault),
        "{refused:?}"
    );
    let smaller = solve(&problem, 1.0, [0.0, 0.0], 100_000);
    assert!(
        matches!(smaller, Ok((record, x))
            if record.report.status() == SolveStatus::Converged && x == [1.0, 0.0]),
        "{smaller:?}"
    );
}

/// G7: `x₀ ≤ 0` and `x₀ ≥ 5e-11` have no common point, and the gap is within
/// `projection_tolerance`.
#[test]
fn a_set_empty_by_less_than_the_projection_tolerance_can_converge() {
    let problem = program(
        [1.0, 0.0, 0.0, 1.0],
        [0.0, 0.0],
        [-1.0, -1.0],
        [1.0, 1.0],
        &[1.0, 0.0, -1.0, 0.0],
        &[0.0, -5e-11],
    );
    let result = solve(&problem, 1.0, [0.0, 0.0], 100_000);
    assert!(
        matches!(result, Ok((record, _))
            if record.report.status() == SolveStatus::Converged),
        "{result:?}"
    );
}

/// G8: the bounds fix `x = (1e9, 1e-8)`, so `x₀ + x₁ ≤ 1e9` is broken by
/// `1e-8`, a hundred times the tolerance. The sum rounds to `1e9`.
#[test]
fn rounding_can_hide_a_violation_that_is_small_beside_a_rows_terms() {
    let problem = program(
        [1.0, 0.0, 0.0, 1.0],
        [0.0, 0.0],
        [1e9, 1e-8],
        [1e9, 1e-8],
        &[1.0, 1.0],
        &[1e9],
    );
    let result = solve(&problem, 1.0, [1e9, 1e-8], 100_000);
    assert!(
        matches!(result, Ok((record, x))
            if record.report.status() == SolveStatus::Converged
                && record.max_constraint_violation == 0.0
                && x == [1e9, 1e-8]),
        "{result:?}"
    );
}

/// G9: a projection cut off after one sweep, with a violation of `0`.
#[test]
fn a_projection_cut_off_need_not_show_a_violation() {
    let problem = program(
        [1.0, 0.0, 0.0, 1.0],
        [-2.0, -2.0],
        [-10.0, -10.0],
        [10.0, 10.0],
        &[1.0, 1.0],
        &[1.0],
    );
    let result = solve(&problem, 1.0, [0.0, 0.0], 1);
    assert!(
        matches!(result, Ok((record, _))
            if record.report.status() == SolveStatus::NotConverged
                && record.projection_cap_hits > 0
                && record.max_constraint_violation == 0.0),
        "{result:?}"
    );
}

/// G10: `TrustedByCaller` over finiteness skips the scan of the current iterate
/// too. A `NaN` in it is then found by the loop, under another error.
#[test]
fn trust_skips_the_scan_of_the_current_iterate() {
    let trust =
        TrustedByCaller::caller_assertion(ValidationScope::FINITE, TrustToken::new(80), None);
    let start = [f64::NAN, 0.0];
    let scanned = run(
        &valid(),
        0.5,
        &start,
        ClusterValidationPolicy::ValidateAllInputs,
    );
    assert_eq!(
        scanned.map(|_| ()),
        Err(SolverError::NonFiniteInput(
            InputFault::new(Input::Start, Fault::NotFinite).at_element(0)
        ))
    );
    let trusted = ClusterValidationPolicy::TrustedByCaller(trust);
    let skipped = run(&valid(), 0.5, &start, trusted);
    assert_eq!(skipped.map(|_| ()), Err(SolverError::NumericalDomain));
}
