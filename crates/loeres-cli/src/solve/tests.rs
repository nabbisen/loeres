use loeres::validation::ValidationScope;
use loeres::{Extent, Fault, Input, InputFault, RefusalClass, SolverError, VectorAccess};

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

/// The one step of a reported solve and where it came from.
fn uniform(solved: &Solved) -> (f64, &'static str) {
    match solved.step {
        StepTaken::Uniform { scale, origin } => (scale, origin),
        StepTaken::PerVariable => panic!("a step per variable"),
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
        sugar_objective: None,
    }
}

/// RFC 081 §7: the tool checks `Q` for symmetry and semidefiniteness itself, and
/// does not ask the kernel to do it again. The kernel records what it ran: the
/// finite scan, and neither of those two.
#[test]
fn the_kernel_does_not_repeat_the_tools_checks() {
    match solve(
        &unconstrained_problem(),
        &default_config(),
        MaxWork::default(),
    ) {
        Outcome::Solved(solved) => assert_eq!(
            solved.record.checked_scope(),
            ValidationScope::PROBLEM_CONFIG.union(ValidationScope::FINITE)
        ),
        Outcome::Refused(refusal) => panic!("refused: {:?}", refusal.error),
    }
}

#[test]
fn an_unconstrained_problem_solves_with_m_zero() {
    // `m = 0` is a problem like any other.
    let problem = unconstrained_problem();
    let config = default_config();
    match solve(&problem, &config, MaxWork::default()) {
        Outcome::Solved(solved) => {
            assert!(reports_success(solved.record.report()));
            assert_eq!(uniform(&solved).1, STEP_SCALE_SUGGESTED);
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
    match solve(&problem, &config, MaxWork::default()) {
        Outcome::Solved(solved) => {
            assert_eq!(uniform(&solved), (0.25, STEP_SCALE_FROM_FILE));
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
    match solve(&problem, &config, MaxWork::default()) {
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

/// RFC 081 §3: the test reads the point. One early projection is cut off (see
/// `tests/exit_statuses.rs`), the point returned passes, and the status is `0`.
#[test]
fn a_projection_cut_off_on_the_way_does_not_refuse_a_point_that_passes() {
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
        sugar_objective: None,
    };
    let config = Config {
        max_iterations: 5_000,
        tolerance: 1e-9,
        step_scale: Some(0.05),
        projection_max_sweeps: 305,
        projection_tolerance: 1e-9,
    };
    match solve(&problem, &config, MaxWork::default()) {
        Outcome::Solved(solved) => {
            assert_eq!(solved.record.report().projection_cap_hits(), 1);
            assert!(reports_success(solved.record.report()));
        }
        Outcome::Refused(refusal) => panic!("expected a solve, got a refusal: {:?}", refusal.error),
    }
}

/// RFC 071 §2.1: an asymmetric `quadratic` is refused, not solved, and the
/// refusal names the detail plus the first offending `(row, col)`.
#[test]
fn an_asymmetric_quadratic_is_refused_naming_the_offending_pair() {
    let problem = Problem {
        n: 2,
        m: 0,
        quadratic: vec![2.0, 1.0, 0.0, 2.0],
        linear: vec![-1.0, -1.0],
        lower: vec![-1.0, -1.0],
        upper: vec![1.0, 1.0],
        constraint_matrix: Vec::new(),
        constraint_rhs: Vec::new(),
        initial: vec![0.0, 0.0],
        initial_is_default: true,
        sugar_objective: None,
    };
    let config = default_config();
    match solve(&problem, &config, MaxWork::default()) {
        Outcome::Refused(refusal) => {
            assert_eq!(refusal.error, SolverError::UnsupportedProblemStructure);
            assert_eq!(exit_status_for_error(refusal.error), EXIT_SCOPE);
            let detail = refusal
                .detail
                .expect("the symmetry refusal must name a detail");
            assert_eq!(detail, ASYMMETRIC_QUADRATIC_DETAIL);
            assert_eq!(
                refusal.second_clause,
                Some(SecondClause::MismatchedPair(0, 1))
            );
        }
        Outcome::Solved(_) => panic!("an asymmetric quadratic must be refused, not solved"),
    }
}

/// RFC 071 §2.1: an indefinite (but symmetric) `quadratic` is refused, and
/// names no index -- the check returns a verdict, not a factor.
#[test]
fn an_indefinite_quadratic_is_refused_naming_no_index() {
    let problem = Problem {
        n: 2,
        m: 0,
        quadratic: vec![1.0, 2.0, 2.0, 1.0],
        linear: vec![0.0, 0.0],
        lower: vec![-1.0, -1.0],
        upper: vec![1.0, 1.0],
        constraint_matrix: Vec::new(),
        constraint_rhs: Vec::new(),
        initial: vec![0.0, 0.0],
        initial_is_default: true,
        sugar_objective: None,
    };
    let config = default_config();
    match solve(&problem, &config, MaxWork::default()) {
        Outcome::Refused(refusal) => {
            assert_eq!(refusal.error, SolverError::UnsupportedProblemStructure);
            assert_eq!(exit_status_for_error(refusal.error), EXIT_SCOPE);
            let detail = refusal
                .detail
                .expect("the semidefiniteness refusal must name a detail");
            assert_eq!(detail, NOT_POSITIVE_SEMIDEFINITE_DETAIL);
            assert_eq!(refusal.second_clause, None);
        }
        Outcome::Solved(_) => panic!("an indefinite quadratic must be refused, not solved"),
    }
}

/// RFC 071 §2.1 via `quadratic_diag`: one negative diagonal entry is the
/// cheapest mistake to make (RFC 071 §1 row 3), and must refuse rather than
/// report that coordinate's maximum as solved.
#[test]
fn a_negative_quadratic_diag_entry_is_refused() {
    let problem = Problem {
        n: 2,
        m: 0,
        // `Q = diag(-1.0, 2.0)`, as `read::read` would build it from
        // `quadratic_diag = [-1.0, 2.0]`.
        quadratic: vec![-1.0, 0.0, 0.0, 2.0],
        linear: vec![0.0, 0.0],
        lower: vec![-1.0, -1.0],
        upper: vec![1.0, 1.0],
        constraint_matrix: Vec::new(),
        constraint_rhs: Vec::new(),
        initial: vec![0.0, 0.0],
        initial_is_default: true,
        sugar_objective: None,
    };
    let config = default_config();
    match solve(&problem, &config, MaxWork::default()) {
        Outcome::Refused(refusal) => {
            assert_eq!(refusal.error, SolverError::UnsupportedProblemStructure);
            assert_eq!(exit_status_for_error(refusal.error), EXIT_SCOPE);
            assert_eq!(refusal.detail, Some(NOT_POSITIVE_SEMIDEFINITE_DETAIL));
        }
        Outcome::Solved(_) => panic!("a negative quadratic_diag entry must be refused"),
    }
}

/// RFC 081 Amendment 3: the semidefiniteness check's tolerance does not cover
/// the diagonal. The tool refuses such a file as it does the rest of the class,
/// not as a value the kernel names.
#[test]
fn a_negative_diagonal_entry_within_the_tolerance_is_refused() {
    let problem = Problem {
        n: 2,
        m: 0,
        quadratic: vec![1.0, 0.0, 0.0, -1e-18],
        linear: vec![-0.5, 0.0],
        lower: vec![0.0, 0.0],
        upper: vec![1.0, 1.0],
        constraint_matrix: Vec::new(),
        constraint_rhs: Vec::new(),
        initial: vec![0.0, 0.0],
        initial_is_default: true,
        sugar_objective: None,
    };
    match solve(&problem, &default_config(), MaxWork::default()) {
        Outcome::Refused(refusal) => {
            assert_eq!(refusal.error, SolverError::UnsupportedProblemStructure);
            assert_eq!(refusal.detail, Some(NOT_POSITIVE_SEMIDEFINITE_DETAIL));
            assert_eq!(refusal.second_clause, None);
        }
        Outcome::Solved(_) => panic!("a negative diagonal entry must be refused"),
    }
}

/// RFC 079 §3.6: finiteness is judged before anything is asked about the
/// values, so a file with a non-finite bound is refused for the bound even
/// when its `Q` is also outside the class.
#[test]
fn an_indefinite_quadratic_with_a_non_finite_bound_is_refused_for_the_bound() {
    let problem = Problem {
        n: 2,
        m: 0,
        quadratic: vec![1.0, 2.0, 2.0, 1.0],
        linear: vec![0.0, 0.0],
        lower: vec![f64::NEG_INFINITY, f64::NEG_INFINITY],
        upper: vec![f64::INFINITY, f64::INFINITY],
        constraint_matrix: Vec::new(),
        constraint_rhs: Vec::new(),
        initial: vec![0.0, 0.0],
        initial_is_default: true,
        sugar_objective: None,
    };
    let config = default_config();
    match solve(&problem, &config, MaxWork::default()) {
        Outcome::Refused(refusal) => {
            assert_eq!(
                refusal.error,
                SolverError::NonFiniteInput(
                    InputFault::new(Input::LowerBound, Fault::NotFinite).at_element(0)
                )
            );
            assert_eq!(exit_status_for_error(refusal.error), EXIT_PRECISION);
            assert_eq!(refusal.detail, Some(NON_FINITE_ENTRY_DETAIL));
            assert_eq!(
                refusal.second_clause,
                Some(SecondClause::NonFiniteEntry {
                    key: "lower",
                    index: Some(0)
                })
            );
        }
        Outcome::Solved(_) => panic!("a non-finite bound must be refused, not solved"),
    }
}

/// RFC 078 §3.1: `require_positive_semidefinite` answers a non-finite `Q` with
/// `NonFiniteInput`. That is not a verdict on the problem's class, so the
/// refusal names the entry and not semidefiniteness.
#[test]
fn a_non_finite_quadratic_entry_is_named_and_not_called_indefinite() {
    for quadratic in [
        vec![f64::INFINITY, 0.0, 0.0, -5.0],
        vec![f64::NAN, 0.0, 0.0, 1.0],
    ] {
        let problem = Problem {
            n: 2,
            m: 0,
            quadratic,
            linear: vec![0.0, 0.0],
            lower: vec![-1.0, -1.0],
            upper: vec![1.0, 1.0],
            constraint_matrix: Vec::new(),
            constraint_rhs: Vec::new(),
            initial: vec![0.0, 0.0],
            initial_is_default: true,
            sugar_objective: None,
        };
        match solve(&problem, &default_config(), MaxWork::default()) {
            Outcome::Refused(refusal) => {
                assert_eq!(
                    refusal.error,
                    SolverError::NonFiniteInput(
                        InputFault::new(Input::Hessian, Fault::NotFinite).at_entry(0, 0)
                    )
                );
                assert_eq!(refusal.detail, Some(NON_FINITE_ENTRY_DETAIL));
            }
            Outcome::Solved(_) => panic!("a non-finite quadratic must be refused"),
        }
    }
}

/// RFC 071 §2.3 / handoff trap 2: singular-but-positive-semidefinite `Q`
/// must still be accepted and solved -- the regression RFC 061's pivot
/// tolerance exists to prevent, and worse than the defect this RFC closes
/// because it would refuse correct work. `Q = [[1,1],[1,1]]`, eigenvalues
/// `2` and `0`: fact 14 / RFC 071 A1.1's discriminator matrix.
#[test]
fn a_singular_but_psd_quadratic_is_accepted_and_solved() {
    let problem = Problem {
        n: 2,
        m: 0,
        quadratic: vec![1.0, 1.0, 1.0, 1.0],
        linear: vec![-1.0, -1.0],
        lower: vec![-1.0, -1.0],
        upper: vec![1.0, 1.0],
        constraint_matrix: Vec::new(),
        constraint_rhs: Vec::new(),
        initial: vec![0.0, 0.0],
        initial_is_default: true,
        sugar_objective: None,
    };
    let config = default_config();
    match solve(&problem, &config, MaxWork::default()) {
        Outcome::Solved(_) => {}
        Outcome::Refused(refusal) => panic!(
            "a singular-but-PSD quadratic must be accepted, got a refusal: {:?}",
            refusal.error
        ),
    }
}

/// RFC 071 handoff trap 1, both paths: an all-zero objective is symmetric
/// and positive semidefinite (every pivot zero), so both new checks accept
/// it, and the behaviour it had before this slice must be unchanged.
#[test]
fn an_all_zero_objective_with_step_scale_still_solves() {
    let mut problem = unconstrained_problem();
    problem.quadratic = vec![0.0];
    problem.linear = vec![-1.0];
    let mut config = default_config();
    config.step_scale = Some(0.1);
    match solve(&problem, &config, MaxWork::default()) {
        Outcome::Solved(_) => {}
        Outcome::Refused(refusal) => panic!(
            "an all-zero objective with an explicit step_scale must still solve, got: {:?}",
            refusal.error
        ),
    }
}

/// RFC 072 §2.1 row 1: crossed bounds, diagnosed from `problem.lower`/
/// `problem.upper` after the kernel's own refusal, naming the first
/// offending pair.
#[test]
fn crossed_bounds_is_refused_naming_the_first_offending_pair() {
    let mut problem = unconstrained_problem();
    problem.lower = vec![1.0];
    problem.upper = vec![0.0];
    let config = default_config();
    match solve(&problem, &config, MaxWork::default()) {
        Outcome::Refused(refusal) => {
            assert_eq!(
                refusal.error,
                SolverError::InvalidInput(
                    InputFault::new(Input::LowerBound, Fault::LowerAboveUpper).at_element(0)
                )
            );
            assert_eq!(exit_status_for_error(refusal.error), EXIT_SCOPE);
            assert_eq!(refusal.detail, Some(CROSSED_BOUNDS_DETAIL));
            assert_eq!(
                refusal.second_clause,
                Some(SecondClause::BoundViolation {
                    index: 0,
                    lower: 1.0,
                    upper: 0.0,
                })
            );
        }
        Outcome::Solved(_) => panic!("crossed bounds must be refused, not solved"),
    }
}

/// RFC 072 §2.1 row 2: `[config].max_iterations = 0`.
#[test]
fn zero_max_iterations_is_refused() {
    let problem = unconstrained_problem();
    let mut config = default_config();
    config.max_iterations = 0;
    match solve(&problem, &config, MaxWork::default()) {
        Outcome::Refused(refusal) => {
            assert_eq!(
                refusal.error,
                SolverError::InvalidInput(InputFault::new(
                    Input::MaxIterations,
                    Fault::NotPositive
                ))
            );
            assert_eq!(refusal.detail, Some(ZERO_MAX_ITERATIONS_DETAIL));
            assert_eq!(refusal.second_clause, None);
        }
        Outcome::Solved(_) => panic!("max_iterations = 0 must be refused, not solved"),
    }
}

/// RFC 072 §2.1 row 3: `[config].tolerance <= 0`, both the zero and the
/// negative case (RFC 072 §1.1's own two files, one condition).
#[test]
fn non_positive_tolerance_is_refused() {
    for tolerance in [0.0, -1.0] {
        let problem = unconstrained_problem();
        let mut config = default_config();
        config.tolerance = tolerance;
        match solve(&problem, &config, MaxWork::default()) {
            Outcome::Refused(refusal) => {
                assert_eq!(
                    refusal.error,
                    SolverError::InvalidInput(InputFault::new(
                        Input::Tolerance,
                        Fault::NotPositive
                    ))
                );
                assert_eq!(refusal.detail, Some(NON_POSITIVE_TOLERANCE_DETAIL));
                assert_eq!(refusal.second_clause, None);
            }
            Outcome::Solved(_) => panic!("tolerance = {tolerance} must be refused, not solved"),
        }
    }
}

/// RFC 072 §2.1 row 4 / §2.2: `[config].step_scale <= 0`, from the file --
/// both the zero and the negative case.
#[test]
fn non_positive_file_step_scale_is_refused() {
    for step_scale in [0.0, -0.5] {
        let problem = unconstrained_problem();
        let mut config = default_config();
        config.step_scale = Some(step_scale);
        match solve(&problem, &config, MaxWork::default()) {
            Outcome::Refused(refusal) => {
                assert_eq!(
                    refusal.error,
                    SolverError::InvalidInput(InputFault::new(Input::Step, Fault::NotPositive))
                );
                assert_eq!(refusal.detail, Some(NON_POSITIVE_STEP_SCALE_DETAIL));
                assert_eq!(refusal.second_clause, None);
            }
            Outcome::Solved(_) => panic!("step_scale = {step_scale} must be refused, not solved"),
        }
    }
}

/// RFC 072 `## 0.3 Amendment 2`: `[config].projection_max_sweeps = 0`,
/// `constrained.rs:109`'s second condition, checked immediately after
/// `max_iterations == 0`.
#[test]
fn zero_projection_max_sweeps_is_refused() {
    let problem = unconstrained_problem();
    let mut config = default_config();
    config.projection_max_sweeps = 0;
    match solve(&problem, &config, MaxWork::default()) {
        Outcome::Refused(refusal) => {
            assert_eq!(
                refusal.error,
                SolverError::InvalidInput(InputFault::new(
                    Input::ProjectionMaxSweeps,
                    Fault::NotPositive
                ))
            );
            assert_eq!(refusal.detail, Some(ZERO_PROJECTION_MAX_SWEEPS_DETAIL));
            assert_eq!(refusal.second_clause, None);
        }
        Outcome::Solved(_) => panic!("projection_max_sweeps = 0 must be refused, not solved"),
    }
}

/// RFC 072 `## 0.3 Amendment 2`: `[config].projection_tolerance <= 0`,
/// `constrained.rs:116`'s second loop element -- both the zero and the
/// negative case, same shape as `non_positive_tolerance_is_refused`.
#[test]
fn non_positive_projection_tolerance_is_refused() {
    for projection_tolerance in [0.0, -1.0] {
        let problem = unconstrained_problem();
        let mut config = default_config();
        config.projection_tolerance = projection_tolerance;
        match solve(&problem, &config, MaxWork::default()) {
            Outcome::Refused(refusal) => {
                assert_eq!(
                    refusal.error,
                    SolverError::InvalidInput(InputFault::new(
                        Input::ProjectionTolerance,
                        Fault::NotPositive
                    ))
                );
                assert_eq!(
                    refusal.detail,
                    Some(NON_POSITIVE_PROJECTION_TOLERANCE_DETAIL)
                );
                assert_eq!(refusal.second_clause, None);
            }
            Outcome::Solved(_) => {
                panic!("projection_tolerance = {projection_tolerance} must be refused, not solved")
            }
        }
    }
}

/// RFC 072 `## 0.3 Amendment 2` / corrections handoff §1-2:
/// `[config].step_scale * largest_diagonal(quadratic) >= 2` (RFC 032),
/// from the file -- named with both raw numbers, not their product.
#[test]
fn divergent_file_step_scale_is_refused_naming_both_numbers() {
    let mut problem = unconstrained_problem();
    problem.quadratic = vec![2.0]; // largest (only) diagonal entry
    let mut config = default_config();
    config.step_scale = Some(2.0); // 2.0 * 2.0 = 4.0 >= 2
    match solve(&problem, &config, MaxWork::default()) {
        Outcome::Refused(refusal) => {
            assert_eq!(
                refusal.error,
                SolverError::InvalidInput(InputFault::new(Input::Step, Fault::StepTooLarge))
            );
            assert_eq!(refusal.detail, Some(DIVERGENT_STEP_SCALE_DETAIL));
            assert_eq!(
                refusal.second_clause,
                Some(SecondClause::DivergentStepScale {
                    step_scale: 2.0,
                    largest_diagonal: 2.0,
                })
            );
        }
        Outcome::Solved(_) => panic!("step_scale = 2.0 against diagonal 2.0 must be refused"),
    }
}

/// The boundary just under RFC 032's bound is not refused by it -- the
/// indeterminate band `2/U <= step < 2/L` is deliberately not rejected
/// (`constrained.rs:690-695`'s own comment), so this is a control, not a
/// claim that this `step_scale` converges well.
#[test]
fn a_file_step_scale_just_under_the_divergence_bound_is_not_refused_by_it() {
    let mut problem = unconstrained_problem();
    problem.quadratic = vec![2.0];
    let mut config = default_config();
    config.step_scale = Some(0.5); // 0.5 * 2.0 = 1.0 < 2
    match solve(&problem, &config, MaxWork::default()) {
        Outcome::Solved(solved) => assert_eq!(uniform(&solved).0, 0.5),
        Outcome::Refused(refusal) => panic!(
            "step_scale = 0.5 against diagonal 2.0 must not be refused as divergent, got: {:?}",
            refusal.error
        ),
    }
}

/// RFC 072 `## 0.3 Amendment 2`: a `constraint_matrix` row of all zeros,
/// `constrained.rs:728`'s `sum_sq <= 0` arm -- named with the row's index.
#[test]
fn an_all_zero_constraint_row_is_refused_naming_its_index() {
    let mut problem = unconstrained_problem();
    problem.constraint_matrix = vec![0.0];
    problem.constraint_rhs = vec![1.0];
    problem.m = 1;
    let config = default_config();
    match solve(&problem, &config, MaxWork::default()) {
        Outcome::Refused(refusal) => {
            assert_eq!(
                refusal.error,
                SolverError::InvalidInput(
                    InputFault::new(Input::ConstraintMatrix, Fault::ZeroRow).at_row(0)
                )
            );
            assert_eq!(refusal.detail, Some(ZERO_CONSTRAINT_ROW_DETAIL));
            assert_eq!(
                refusal.second_clause,
                Some(SecondClause::ZeroConstraintRow(0))
            );
        }
        Outcome::Solved(_) => panic!("an all-zero constraint row must be refused, not solved"),
    }
}

/// RFC 072 §2.2, obligation 2: `suggested_step_scale()` cannot return a
/// non-positive finite value once a `Q` has passed both `require_symmetric`
/// and `require_positive_semidefinite`. `curvature_bounds`'s `lambda_max_
/// upper` is a sum of absolute values (never negative), and the all-zero
/// case (`lambda_max_upper == 0`) is caught separately by `NumericalDomain`
/// before `suggested_step_scale` ever divides by it (RFC 064 D-c) -- so
/// every `Ok` value is `1 / U` for a finite `U > 0`: finite and strictly
/// positive. Pinned across several representative PSD matrices, not only
/// argued in prose, so `diagnose`'s `NON_POSITIVE_STEP_SCALE_DETAIL` arm is
/// reachable only when `step_scale_origin == STEP_SCALE_FROM_FILE`.
///
/// Corrections handoff §6 proof 3: the same loop also pins that
/// `suggested_step_scale()` never trips RFC 032's divergence bound either
/// (`:695`), which is why `DIVERGENT_STEP_SCALE_DETAIL` is reachable only
/// from the same origin gate. The argument: `lambda_max_upper`'s row-sum-
/// of-absolute-values `U` is, for every row `i`, at least `|Q[i][i]|`
/// (one term of that row's own sum); `Q` positive semidefinite makes
/// `Q[i][i] >= 0`, so `|Q[i][i]| == Q[i][i]`. Taking the max over `i`:
/// `U >= L`, the largest diagonal entry. `suggested_step_scale() = 1 / U`,
/// so `suggested_step_scale() * L = L / U <= 1 < 2` -- strictly under RFC
/// 032's bound for every PSD `Q` this branch ever computes one for.
#[test]
fn suggested_step_scale_is_always_positive_when_not_all_zero() {
    for (quadratic, largest_diagonal) in [
        (vec![1.0, 0.0, 0.0, 1.0], 1.0),       // identity
        (vec![1.0, 1.0, 1.0, 1.0], 1.0),       // singular PSD, eigenvalues 2 and 0
        (vec![1e10, 0.0, 0.0, 1e10], 1e10),    // large entries
        (vec![1e-10, 0.0, 0.0, 1e-10], 1e-10), // tiny entries
    ] {
        let problem = Problem {
            n: 2,
            m: 0,
            quadratic,
            linear: vec![0.0, 0.0],
            lower: vec![-1.0, -1.0],
            upper: vec![1.0, 1.0],
            constraint_matrix: Vec::new(),
            constraint_rhs: Vec::new(),
            initial: vec![0.0, 0.0],
            initial_is_default: true,
            sugar_objective: None,
        };
        let config = default_config();
        match solve(&problem, &config, MaxWork::default()) {
            Outcome::Solved(solved) => {
                let (scale, origin) = uniform(&solved);
                assert_eq!(origin, STEP_SCALE_SUGGESTED);
                assert!(scale > 0.0 && scale.is_finite());
                assert!(
                    scale * largest_diagonal < 2.0,
                    "suggested step_scale {scale} against largest diagonal {largest_diagonal} \
                     trips RFC 032's bound",
                );
            }
            Outcome::Refused(refusal) => panic!(
                "expected a suggested step_scale to be computed, got a refusal: {:?}",
                refusal.error
            ),
        }
    }
}

/// RFC 072 `## 0.5 Amendment 4`: `diagnose` must name `NumericalDomain`
/// with no second clause, forced directly at the unit level rather than
/// only through the three files in `exit_statuses.rs` -- the fixture has no
/// constraint row, so no row can be named as too small.
#[test]
fn diagnose_names_numerical_domain_with_no_second_clause() {
    let problem = unconstrained_problem();
    assert_eq!(
        diagnose(SolverError::NumericalDomain, &problem, None),
        (Some(NUMERICAL_DOMAIN_DETAIL), None)
    );
}

/// RFC 072 §2.3 third bullet / handoff trap 4: `diagnose` must return the
/// fallback for any error it does not recognise, so the door keeps
/// printing today's undifferentiated line rather than silently dropping
/// one. Forced directly, at the unit level, with every `SolverError`
/// variant `diagnose` does not special-case -- not reasoned about.
#[test]
fn diagnose_falls_back_to_none_for_every_error_this_project_does_not_recognise() {
    let problem = unconstrained_problem();
    // Review 182 nit 1 tried and declined: `SolverError` is `#[non_exhaustive]`
    // (`crates/loeres/src/error.rs:16`), so from this crate a `match` over it
    // requires a wildcard arm regardless of how many variants are named --
    // a fourteenth variant would fall into that wildcard and compile clean,
    // giving back exactly the hand-kept list this was meant to replace. The
    // nit's "take it if it stays cheap" condition is not met; kept as the
    // hand-written list, unchanged.
    //
    // RFC 072 S2 / `## 0.4 Amendment 3`: `InvalidDimension`, `NonFiniteInput`
    // and `Overflow` moved out of this list -- S2 diagnoses all three now,
    // so asserting `(None, None)` for them here would only be testing that
    // `unconstrained_problem()`'s fixture happens not to trigger any of the
    // three, not that this project fails to recognise the code.
    //
    // Architect review 184 §1-2 / `## 0.5 Amendment 4`: `NumericalDomain`
    // moved out too, for the same reason -- a prior version of this list
    // kept it on the strength of a claim that turned out false (three file
    // shapes reach it; `docs/src/cli.md` and this list both denied it).
    //
    // The handback's own command, run first because it is what review 184
    // quoted as the measurement that would have caught the missing class:
    //
    // ```
    // grep -oE 'return Err\(SolverError::[A-Za-z]+\)' \
    //   crates/loeres-cluster/src/solve/constrained.rs | sort | uniq -c | sort -rn
    // #       9 NumericalDomain   (now diagnosed, above)
    // #       6 InvalidInput      (diagnose_invalid_input)
    // #       4 NonFiniteInput    (diagnose_non_finite_input)
    // #       3 Cancelled         (see below -- a site, but not file-driven)
    // #       1 Overflow         (diagnose_overflow)
    // #       1 InvalidDimension (diagnose_invalid_dimension)
    // ```
    //
    // That command is a literal `return Err(SolverError::X)` match, and it
    // undercounts: `require_len` (`:48-57`) builds `DimensionMismatch` as a
    // struct literal, not a bare `return Err(...)`, and `slot`/`set_slot`
    // (`:59-74`) build `InternalInvariantViolation` through `.ok_or(...)`
    // and a `None` arm, neither of which matches that pattern either. The
    // broader command that does catch them:
    //
    // ```
    // grep -noE 'SolverError::[A-Za-z]+' crates/loeres-cluster/src/solve/constrained.rs
    // ```
    //
    // read by hand against the surrounding code (it also matches doc
    // comments, which name no site) adds exactly two more constructions:
    // `DimensionMismatch` at `:52` (`require_len`) and
    // `InternalInvariantViolation` at `:63` and `:72` (`slot`, `set_slot`).
    // Both are real sites in this door's call path, and neither is
    // file-driven, for the same shape of reason as `Cancelled` below:
    //
    // - `require_len`'s only callers inside the function this door invokes
    //   (`:648-650`) compare `x.len()`, `workspace.variables()` and
    //   `workspace.constraints()` against `n`/`m` from the same `Problem`
    //   -- `solve.rs` builds `x` from `problem.initial` and the workspace
    //   from `shape.variables`/`shape.constraints`, so the two sides can
    //   never disagree; no file content perturbs that construction.
    // - `slot`/`set_slot` index workspace buffers sized to `n`/`m` with
    //   loop variables bounded by the same `n`/`m` -- an internal-invariant
    //   guard, not a check on anything a file states.
    //
    // `SingularMatrix`, `IllConditioned`, `WorkspaceTooSmall` and
    // `BackendUnavailable` have zero occurrences in either command's
    // output -- confirmed by `grep -rn` for each name, not inferred from
    // their absence above.
    //
    // ```
    // grep -oE 'SolverError::[A-Za-z]+' crates/loeres-cli/src/solve.rs \
    //   | sort | uniq -c | sort -rn
    // #       2 UnsupportedProblemStructure  (require_symmetric's asymmetry
    // #                                        arm; the all-zero-objective
    // #                                        intercept -- both handled
    // #                                        before `diagnose` is reached)
    // #       2 NumericalDomain / InvalidInput / Overflow / NonFiniteInput /
    // #         InvalidDimension (each a dispatcher or match arm naming an
    // #         error already returned by a called function -- not a fresh
    // #         construction; `BorrowedProgram::new`/`program.shape()`'s own
    // #         `InvalidInput`/`InvalidDimension` are provably unreachable
    // #         from a file the same way -- `read.rs`'s own `require_len`
    // #         already keeps every array's length consistent before a
    // #         `Problem` exists)
    // ```
    //
    // `Cancelled` has three sites in `constrained.rs` (`:346 :640 :744`)
    // but no file can reach any of them: cancellation fires only through
    // `ClusterCancellationToken::cancel`, a Rust-API call this door's own
    // `solve.rs` never makes -- `grep -rn '\.cancel\(' crates/loeres-cli/`
    // returns 0 hits, so unlike every variant above, its site is not
    // file-driven at all.
    for error in [
        SolverError::DimensionMismatch {
            input: Input::Unspecified,
            extent: Extent::Length,
            expected: 2,
            actual: 1,
        },
        SolverError::UnsupportedProblemStructure,
        SolverError::SingularMatrix,
        SolverError::IllConditioned,
        SolverError::WorkspaceTooSmall,
        SolverError::Cancelled,
        SolverError::BackendUnavailable,
        SolverError::InternalInvariantViolation,
    ] {
        assert_eq!(diagnose(error, &problem, None), (None, None));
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

/// RFC 082 §3.5: the refusal names the input and the place, from the key the
/// file wrote. A matrix is one flat array in the file, a row and a column in
/// the error.
#[test]
fn a_non_finite_number_is_named_by_input_and_place() {
    let entry = |key, index| non_finite_fault(&SecondClause::NonFiniteEntry { key, index }, 2);
    let found = |input| InputFault::new(input, Fault::NotFinite);
    for (key, index, expected) in [
        ("[config].step_scale", None, found(Input::Step)),
        ("[config].tolerance", None, found(Input::Tolerance)),
        (
            "[config].projection_tolerance",
            None,
            found(Input::ProjectionTolerance),
        ),
        ("linear", Some(1), found(Input::LinearTerm).at_element(1)),
        ("center", Some(1), found(Input::LinearTerm).at_element(1)),
        ("quadratic", Some(2), found(Input::Hessian).at_entry(1, 0)),
        (
            "quadratic_diag",
            Some(1),
            found(Input::Hessian).at_entry(1, 1),
        ),
        ("lower", Some(1), found(Input::LowerBound).at_element(1)),
        ("upper", Some(0), found(Input::UpperBound).at_element(0)),
        (
            "constraint_matrix",
            Some(3),
            found(Input::ConstraintMatrix).at_entry(1, 1),
        ),
        (
            "constraint_rhs",
            Some(0),
            found(Input::ConstraintRhs).at_element(0),
        ),
        ("initial", Some(1), found(Input::Start).at_element(1)),
    ] {
        assert_eq!(entry(key, index), expected, "{key}");
    }
}

/// RFC 082 §3.5: what is wrong, and where, comes from the error. This problem
/// breaks four rules at once, and the explanation follows the one the error
/// names, quoting the values at the place it gives.
#[test]
fn the_explanation_follows_the_error_and_its_position() {
    let mut problem = unconstrained_problem();
    problem.n = 2;
    problem.m = 2;
    problem.quadratic = vec![2.0, 0.0, 0.0, 4.0];
    problem.linear = vec![0.0, 0.0];
    problem.lower = vec![2.0, 3.0];
    problem.upper = vec![1.0, 1.0];
    problem.constraint_matrix = vec![0.0, 0.0, 0.0, 0.0];
    problem.constraint_rhs = vec![1.0, 1.0];
    let step = Some((0.5, STEP_SCALE_FROM_FILE));
    let why = |fault| diagnose(SolverError::InvalidInput(fault), &problem, step);

    let crossed = InputFault::new(Input::LowerBound, Fault::LowerAboveUpper).at_element(1);
    assert_eq!(
        why(crossed),
        (
            Some(CROSSED_BOUNDS_DETAIL),
            Some(SecondClause::BoundViolation {
                index: 1,
                lower: 3.0,
                upper: 1.0,
            })
        )
    );
    let zero_row = InputFault::new(Input::ConstraintMatrix, Fault::ZeroRow).at_row(1);
    assert_eq!(
        why(zero_row),
        (
            Some(ZERO_CONSTRAINT_ROW_DETAIL),
            Some(SecondClause::ZeroConstraintRow(1))
        )
    );
    assert_eq!(
        why(InputFault::new(Input::Step, Fault::StepTooLarge)),
        (
            Some(DIVERGENT_STEP_SCALE_DETAIL),
            Some(SecondClause::DivergentStepScale {
                step_scale: 0.5,
                largest_diagonal: 4.0,
            })
        )
    );
    // Nothing the tool knows more about than the error says.
    assert_eq!(
        why(InputFault::new(Input::Unspecified, Fault::Rejected)),
        (None, None)
    );
}

/// RFC 081 §1: `Q = diag(1e6, 1e-6)`, best at `(1, 1)`. One step for both is
/// `1e-6`, which moves the second variable by `1e-12` of its distance a step.
fn units_apart() -> Problem {
    Problem {
        n: 2,
        m: 0,
        quadratic: vec![1e6, 0.0, 0.0, 1e-6],
        linear: vec![-1e6, -1e-6],
        lower: vec![-10.0; 2],
        upper: vec![10.0; 2],
        constraint_matrix: Vec::new(),
        constraint_rhs: Vec::new(),
        initial: vec![0.0; 2],
        initial_is_default: true,
        sugar_objective: None,
    }
}

#[test]
fn a_file_one_step_does_not_converge_is_solved_by_a_step_per_variable() {
    match solve(&units_apart(), &default_config(), MaxWork::default()) {
        Outcome::Solved(solved) => {
            assert!(reports_success(solved.record.report()));
            assert!(matches!(solved.step, StepTaken::PerVariable));
            for j in 0..2 {
                assert!((solved.x.get(j).unwrap() - 1.0).abs() < 1e-9);
            }
        }
        Outcome::Refused(refusal) => panic!("refused: {:?}", refusal.error),
    }
}

#[test]
fn a_step_the_file_states_is_not_replaced() {
    let mut config = default_config();
    config.step_scale = Some(1e-6);
    match solve(&units_apart(), &config, MaxWork::default()) {
        Outcome::Solved(solved) => {
            assert!(!reports_success(solved.record.report()));
            assert_eq!(uniform(&solved), (1e-6, STEP_SCALE_FROM_FILE));
        }
        Outcome::Refused(refusal) => panic!("refused: {:?}", refusal.error),
    }
}

/// With one iteration neither converges: the first is reported.
#[test]
fn a_second_solve_that_does_not_converge_is_not_reported() {
    let mut config = default_config();
    config.max_iterations = 1;
    let mut problem = units_apart();
    // Coupled, so that no step converges in one iteration.
    problem.quadratic = vec![1e6, 0.5, 0.5, 1e-6];
    match solve(&problem, &config, MaxWork::default()) {
        Outcome::Solved(solved) => {
            assert!(!reports_success(solved.record.report()));
            assert_eq!(uniform(&solved).1, STEP_SCALE_SUGGESTED);
        }
        Outcome::Refused(refusal) => panic!("refused: {:?}", refusal.error),
    }
}

/// The second solve refuses: `1 / Q₁₁` is past the end of `f64`. The first
/// answer stands, and the refusal is not shown.
#[test]
fn an_error_of_the_second_solve_is_not_shown() {
    let mut problem = units_apart();
    problem.quadratic = vec![1.0, 0.0, 0.0, 5e-324];
    problem.linear = vec![-1.0, -1e-3];
    let mut config = default_config();
    config.max_iterations = 3;
    match solve(&problem, &config, MaxWork::default()) {
        Outcome::Solved(solved) => {
            assert!(!reports_success(solved.record.report()));
            assert_eq!(uniform(&solved).1, STEP_SCALE_SUGGESTED);
        }
        Outcome::Refused(refusal) => panic!("refused: {:?}", refusal.error),
    }
}
