use loeres::{RefusalClass, SolverError, VectorAccess};

use super::*;
use crate::read::Config;

fn default_config() -> Config {
    Config {
        max_iterations: 5_000,
        tolerance: 1e-10,
        step_scale: None,
        projection_max_sweeps: 100_000,
        projection_tolerance: 1e-10,
    }
}

/// `minimize x² - 2x` over `[-10, 10]`, no linear inequalities (`m = 0`):
/// unconstrained optimum at `x = 1`.
fn unconstrained_problem() -> Problem {
    Problem {
        n: 1,
        m: 0,
        quadratic: vec![2.0],
        linear: vec![-2.0],
        lower: vec![-10.0],
        upper: vec![10.0],
        constraint_matrix: Vec::new(),
        constraint_rhs: Vec::new(),
        initial: vec![0.0],
        initial_is_default: true,
    }
}

#[test]
fn an_unconstrained_problem_solves_with_m_zero() {
    // The point of BorrowedProgram over DenseMatrix: `m = 0` must not be
    // rejected the way `DenseMatrix::from_row_major_vec(0, ..)` would reject
    // it.
    let problem = unconstrained_problem();
    let config = default_config();
    match solve(&problem, &config) {
        Outcome::Solved(solved) => {
            assert!(reports_success(&solved.record, config.projection_tolerance));
            assert_eq!(solved.step_scale_origin, STEP_SCALE_SUGGESTED);
            assert!((solved.x.get(0).unwrap() - 1.0).abs() < 1e-6);
        }
        Outcome::Refused(refusal) => panic!("expected a solve, got a refusal: {:?}", refusal.error),
    }
}

#[test]
fn a_file_supplied_step_scale_is_reported_with_its_own_origin() {
    let problem = unconstrained_problem();
    let mut config = default_config();
    config.step_scale = Some(0.25);
    match solve(&problem, &config) {
        Outcome::Solved(solved) => {
            assert_eq!(solved.step_scale, 0.25);
            assert_eq!(solved.step_scale_origin, STEP_SCALE_FROM_FILE);
        }
        Outcome::Refused(refusal) => panic!("expected a solve, got a refusal: {:?}", refusal.error),
    }
}

#[test]
fn an_all_zero_objective_is_refused_naming_step_scale() {
    // RFC 064 D-c: a limit on what the door accepts (scope), not a claim
    // that this precision cannot be represented -- architect review 152
    // §5 (N3).
    let mut problem = unconstrained_problem();
    problem.quadratic = vec![0.0];
    problem.linear = vec![-1.0];
    let config = default_config();
    match solve(&problem, &config) {
        Outcome::Refused(refusal) => {
            assert_eq!(refusal.error, SolverError::UnsupportedProblemStructure);
            assert_eq!(loeres::refusal_class(refusal.error), RefusalClass::Scope);
            assert_eq!(exit_status_for_error(refusal.error), EXIT_SCOPE);
            let detail = refusal.detail.expect("D-c must name step_scale");
            assert!(detail.contains("step_scale"), "{detail}");
        }
        Outcome::Solved(_) => panic!("an all-zero objective must be refused, not solved"),
    }
}

#[test]
fn a_tight_projection_cap_reports_status_1_even_though_the_report_converged() {
    // RFC 064 A1.2: a converged SolveReport is not sufficient on its own.
    // `x1 <= 0` always binds; `x1 - 0.001*x2 <= -0.001` is nearly parallel to
    // it and binds only transiently, while `x2` is still small early in the
    // outer loop -- so Dykstra needs many sweeps on one early outer
    // iteration but not on the one that terminates the loop. Found by a
    // grid search over `step_scale`/`projection_max_sweeps` (not derived in
    // closed form): the run ends feasible with `SolveReport::status() ==
    // Converged` -- the asserted precondition that makes this the case the
    // old rule would have called `0` -- yet `projection_cap_hits == 1`, so
    // `reports_success` must say `false`.
    let problem = Problem {
        n: 2,
        m: 2,
        quadratic: vec![1.0, 0.0, 0.0, 1.0],
        linear: vec![-0.5, -5.0],
        lower: vec![-10.0, -10.0],
        upper: vec![10.0, 10.0],
        constraint_matrix: vec![1.0, 0.0, 1.0, -0.001],
        constraint_rhs: vec![0.0, -0.001],
        initial: vec![0.0, 0.0],
        initial_is_default: true,
    };
    let config = Config {
        max_iterations: 5_000,
        tolerance: 1e-9,
        step_scale: Some(0.05),
        projection_max_sweeps: 305,
        projection_tolerance: 1e-9,
    };
    match solve(&problem, &config) {
        Outcome::Solved(solved) => {
            assert_eq!(
                solved.record.report.status(),
                loeres::SolveStatus::Converged,
                "this case must be the one the old rule would have called `0`"
            );
            assert_eq!(solved.record.projection_cap_hits, 1);
            assert!(!reports_success(
                &solved.record,
                config.projection_tolerance
            ));
        }
        Outcome::Refused(refusal) => panic!("expected a solve, got a refusal: {:?}", refusal.error),
    }
}

#[test]
fn exit_status_for_class_is_exhaustive_and_matches_rfc_064_s3() {
    assert_eq!(exit_status_for_class(RefusalClass::Scope), EXIT_SCOPE);
    assert_eq!(
        exit_status_for_class(RefusalClass::Precision),
        EXIT_PRECISION
    );
    assert_eq!(
        exit_status_for_class(RefusalClass::Operational),
        EXIT_OPERATIONAL
    );
    assert_eq!(
        (
            EXIT_SOLVED,
            EXIT_NOT_CONVERGED,
            EXIT_SCOPE,
            EXIT_PRECISION,
            EXIT_OPERATIONAL
        ),
        (0, 1, 3, 4, 5)
    );
}
