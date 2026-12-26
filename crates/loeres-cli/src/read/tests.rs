use loeres::{Extent, Fault, Input, InputFault, SolverError};

use super::*;

#[test]
fn a_general_form_problem_with_a_constraint_reads() {
    let source = r#"
        [problem]
        lower = [0.0, 0.0]
        upper = [1.0, 1.0]
        quadratic = [3.0, 1.0, 1.0, 2.0]
        linear = [-1.5, 0.0]
        constraint_matrix = [1.0, 1.0]
        constraint_rhs = [10.0]
    "#;
    let (problem, config) = read(source).expect("RFC 064 §3.1's own example must read");
    assert_eq!(problem.n, 2);
    assert_eq!(problem.m, 1);
    assert_eq!(problem.quadratic, vec![3.0, 1.0, 1.0, 2.0]);
    assert_eq!(problem.linear, vec![-1.5, 0.0]);
    assert!(problem.initial_is_default);
    assert_eq!(problem.initial, vec![0.0, 0.0]);
    assert_eq!(config.max_iterations, DEFAULT_MAX_ITERATIONS);
    assert_eq!(config.tolerance, DEFAULT_TOLERANCE);
    assert_eq!(config.step_scale, None);
}

#[test]
fn no_constraint_keys_means_m_is_zero() {
    let source = r#"
        [problem]
        lower = [0.0]
        upper = [1.0]
        quadratic = [1.0]
        linear = [0.0]
    "#;
    let (problem, _) = read(source).expect("a problem with no constraints must read");
    assert_eq!(problem.m, 0);
    assert!(problem.constraint_matrix.is_empty());
    assert!(problem.constraint_rhs.is_empty());
}

#[test]
fn constraint_matrix_without_constraint_rhs_is_refused() {
    let source = r#"
        [problem]
        lower = [0.0]
        upper = [1.0]
        quadratic = [1.0]
        linear = [0.0]
        constraint_matrix = [1.0]
    "#;
    let error = read(source).expect_err("one of the pair without the other must be refused");
    assert!(matches!(error, ReadError::ConstraintKeysPartial));
    assert_eq!(
        error.as_solver_error(),
        SolverError::InvalidInput(InputFault::new(Input::Unspecified, Fault::Rejected))
    );
}

#[test]
fn the_sugar_form_translates_per_rfc_058_s1() {
    // Q = diag(quadratic_diag), c = -(quadratic_diag ⊙ center).
    let source = r#"
        [problem]
        lower = [-10.0, -10.0]
        upper = [10.0, 10.0]
        quadratic_diag = [2.0, 4.0]
        center = [1.0, -3.0]
    "#;
    let (problem, _) = read(source).expect("the sugar form must read");
    assert_eq!(problem.quadratic, vec![2.0, 0.0, 0.0, 4.0]);
    assert_eq!(problem.linear, vec![-2.0, 12.0]);
    // RFC 072 S2: a clean sugar-form file carries a trace, but both of its
    // findings are empty -- `diagnose` only ever reads this for a refusal,
    // and this file has none.
    let trace = problem.sugar_objective.expect("sugar form sets a trace");
    assert_eq!(trace.center_first_non_finite, None);
    assert!(!trace.derivation_overflowed);
}

#[test]
fn a_general_form_problem_carries_no_sugar_objective_trace() {
    let source = r#"
        [problem]
        lower = [0.0]
        upper = [1.0]
        quadratic = [1.0]
        linear = [0.0]
    "#;
    let (problem, _) = read(source).expect("the general form must read");
    assert!(problem.sugar_objective.is_none());
}

#[test]
fn sugar_form_center_non_finite_is_traced_by_index() {
    // RFC 072 S2 / §3: `center`'s own values are not otherwise kept once
    // `linear` is derived from them -- this is the only record of which
    // index was non-finite in the file as written.
    let source = r#"
        [problem]
        lower = [-1.0, -1.0]
        upper = [1.0, 1.0]
        quadratic_diag = [1.0, 1.0]
        center = [1.0, nan]
    "#;
    let (problem, _) = read(source).expect("a non-finite center still reads");
    let trace = problem.sugar_objective.expect("sugar form sets a trace");
    assert_eq!(trace.center_first_non_finite, Some(1));
    assert!(!trace.derivation_overflowed);
}

#[test]
fn sugar_form_derivation_overflow_is_traced_when_both_factors_are_finite() {
    // RFC 072 §1.2 / §0.4 Amendment 3: the defect this slice exists for --
    // `quadratic_diag` and `center` both finite, their product not.
    let source = r#"
        [problem]
        lower = [-1.0]
        upper = [1.0]
        quadratic_diag = [1e200]
        center = [1e200]
    "#;
    let (problem, _) = read(source).expect("a derivation overflow still reads");
    assert!(problem.linear[0].is_infinite());
    let trace = problem.sugar_objective.expect("sugar form sets a trace");
    assert_eq!(trace.center_first_non_finite, None);
    assert!(trace.derivation_overflowed);
}

#[test]
fn both_objective_forms_present_is_refused_as_unsupported_structure() {
    let source = r#"
        [problem]
        lower = [0.0]
        upper = [1.0]
        quadratic = [1.0]
        linear = [0.0]
        quadratic_diag = [1.0]
        center = [0.0]
    "#;
    let error = read(source).expect_err("both forms together must be refused");
    assert!(matches!(error, ReadError::BothObjectiveForms));
    assert_eq!(
        error.as_solver_error(),
        SolverError::UnsupportedProblemStructure
    );
}

#[test]
fn neither_objective_form_present_is_refused_as_unsupported_structure() {
    let source = r#"
        [problem]
        lower = [0.0]
        upper = [1.0]
    "#;
    let error = read(source).expect_err("neither form must be refused");
    assert!(matches!(error, ReadError::NeitherObjectiveForm));
    assert_eq!(
        error.as_solver_error(),
        SolverError::UnsupportedProblemStructure
    );
}

#[test]
fn an_unknown_problem_key_is_refused_naming_it() {
    let source = r#"
        [problem]
        lower = [0.0]
        upper = [1.0]
        quadratic = [1.0]
        linear = [0.0]
        typo_key = [1.0]
    "#;
    let error = read(source).expect_err("an unknown key must be refused");
    assert!(matches!(error, ReadError::UnknownProblemKey(ref key) if key == "typo_key"));
    assert!(error.detail().contains("typo_key"));
    assert_eq!(
        error.as_solver_error(),
        SolverError::InvalidInput(InputFault::new(Input::Unspecified, Fault::Rejected))
    );
}

#[test]
fn an_unknown_top_level_key_is_refused_naming_it() {
    let source = r#"
        [problem]
        lower = [0.0]
        upper = [1.0]
        quadratic = [1.0]
        linear = [0.0]

        [solver]
        name = "fast"
    "#;
    let error = read(source).expect_err("an unknown top-level table must be refused");
    assert!(matches!(error, ReadError::UnknownTopLevelKey(ref key) if key == "solver"));
}

#[test]
fn a_conformance_fixture_is_recognised_and_named() {
    let source = r#"
        fixture_id = "qp-linear-2d-001"

        [problem]
        lower = [0.0]
        upper = [1.0]
        quadratic = [1.0]
        linear = [0.0]
    "#;
    let error =
        read(source).expect_err("a fixture file must be recognised, not parsed as a problem");
    assert!(matches!(error, ReadError::ConformanceFixture("fixture_id")));
    assert!(error.detail().contains("fixture_id"));
}

#[test]
fn a_missing_problem_table_is_refused() {
    let source = "[config]\nmax_iterations = 10\n";
    let error = read(source).expect_err("no [problem] table must be refused");
    assert!(matches!(error, ReadError::MissingProblemTable));
}

#[test]
fn mismatched_lower_and_upper_lengths_carry_both_numbers() {
    let source = r#"
        [problem]
        lower = [0.0, 0.0]
        upper = [1.0]
        quadratic = [1.0, 0.0, 0.0, 1.0]
        linear = [0.0, 0.0]
    "#;
    let error = read(source).expect_err("disagreeing lengths must be refused");
    let ReadError::Dimension { key, actual, needs } = error else {
        panic!("expected a Dimension error, got {error:?}");
    };
    assert_eq!(key, "upper");
    assert_eq!((actual, needs), (1, Needs::PerVariable { n: 2 }));
    assert_eq!(
        error.as_solver_error(),
        SolverError::DimensionMismatch {
            input: Input::UpperBound,
            extent: Extent::Length,
            expected: 2,
            actual: 1,
        }
    );
}

#[test]
fn an_explicit_initial_overrides_the_default_clamp() {
    let source = r#"
        [problem]
        lower = [0.0]
        upper = [1.0]
        quadratic = [1.0]
        linear = [0.0]
        initial = [0.75]
    "#;
    let (problem, _) = read(source).expect("an explicit initial must read");
    assert!(!problem.initial_is_default);
    assert_eq!(problem.initial, vec![0.75]);
}

#[test]
fn the_default_initial_clamps_zero_into_a_strictly_positive_box() {
    let source = r#"
        [problem]
        lower = [5.0]
        upper = [10.0]
        quadratic = [1.0]
        linear = [0.0]
    "#;
    let (problem, _) = read(source).expect("a box excluding zero must still read");
    assert!(problem.initial_is_default);
    assert_eq!(problem.initial, vec![5.0]);
}

#[test]
fn config_keys_are_all_optional_and_individually_overridable() {
    let source = r#"
        [problem]
        lower = [0.0]
        upper = [1.0]
        quadratic = [1.0]
        linear = [0.0]

        [config]
        max_iterations = 10
    "#;
    let (_, config) = read(source).expect("a partial [config] must read");
    assert_eq!(config.max_iterations, 10);
    assert_eq!(config.tolerance, DEFAULT_TOLERANCE);
    assert_eq!(config.projection_max_sweeps, DEFAULT_PROJECTION_MAX_SWEEPS);
    assert_eq!(config.projection_tolerance, DEFAULT_PROJECTION_TOLERANCE);
}

#[test]
fn an_unknown_config_key_is_refused_naming_it() {
    let source = r#"
        [problem]
        lower = [0.0]
        upper = [1.0]
        quadratic = [1.0]
        linear = [0.0]

        [config]
        maximum_iterations = 10
    "#;
    let error = read(source).expect_err("an unknown [config] key must be refused");
    assert!(matches!(error, ReadError::UnknownConfigKey(ref key) if key == "maximum_iterations"));
}

#[test]
fn malformed_toml_is_refused_not_panicked() {
    let error = read("this is not [ valid toml").expect_err("malformed syntax must be refused");
    assert!(matches!(error, ReadError::Toml(_)));
    assert_eq!(
        error.as_solver_error(),
        SolverError::InvalidInput(InputFault::new(Input::Unspecified, Fault::Rejected))
    );
}

#[test]
fn problem_keys_and_config_keys_are_disjoint_and_nonempty() {
    // So a key moved between tables by a typo is still caught as "unknown"
    // in its new table rather than silently accepted there too.
    assert_eq!(PROBLEM_KEYS.len(), 9);
    assert_eq!(CONFIG_KEYS.len(), 5);
    for key in PROBLEM_KEYS {
        assert!(
            !CONFIG_KEYS.contains(key),
            "{key} is in both tables' key lists"
        );
    }
}

/// What a refusal says of `source`, or "" if it reads.
fn refusal(source: &str) -> String {
    read(source).err().map_or_else(String::new, |e| e.detail())
}

#[test]
fn every_numeric_key_refuses_a_number_it_cannot_hold() {
    for literal in ["1e-400", "9007199254740993"] {
        for key in PROBLEM_KEYS {
            let element = refusal(&format!("[problem]\n{key} = [0.0, {literal}]\n"));
            assert!(element.starts_with(&format!("`{key}[1]`: ")), "{element:?}");
            let scalar = refusal(&format!("[problem]\n{key} = {literal}\n"));
            assert!(scalar.starts_with(&format!("`{key}`: ")), "{scalar:?}");
        }
        for key in CONFIG_KEYS {
            // A complete problem: a count is read after the problem is built.
            let shown = refusal(&format!(
                "[problem]\nlower = [0.0]\nupper = [1.0]\nquadratic = [1.0]\nlinear = [0.0]\n\
                 [config]\n{key} = {literal}\n"
            ));
            // A count has its own rule, which refuses both literals already.
            let name = if key.ends_with("tolerance") || *key == "step_scale" {
                format!("`[config].{key}`: ")
            } else {
                format!("`{key}`: must be a whole number")
            };
            assert!(shown.starts_with(&name), "{shown:?}");
        }
    }
}

#[test]
fn a_table_written_any_way_is_checked() {
    for source in [
        "problem = { lower = [1e-400] }",
        "problem.lower = [1e-400]",
        "[problem]\nlower = [\n  # a comment\n  1e-400,\n]",
    ] {
        let shown = refusal(source);
        assert!(
            shown.starts_with("`lower[0]`: the number `1e-400`"),
            "{shown:?}"
        );
    }
}

#[test]
fn a_long_literal_is_cut() {
    let literal = format!("0.{}1", "0".repeat(400));
    let shown = refusal(&format!("[problem]\nlower = [{literal}]\n"));
    assert!(
        shown.contains(&format!("`0.{}…`", "0".repeat(62))),
        "{shown:?}"
    );
}

#[test]
fn a_wrong_length_names_the_part_of_the_problem_its_key_describes() {
    for (key, input) in [
        ("lower", Input::LowerBound),
        ("upper", Input::UpperBound),
        ("quadratic", Input::Hessian),
        ("quadratic_diag", Input::Hessian),
        ("linear", Input::LinearTerm),
        ("center", Input::LinearTerm),
        ("constraint_matrix", Input::ConstraintMatrix),
        ("constraint_rhs", Input::ConstraintRhs),
        ("initial", Input::Start),
    ] {
        let error = ReadError::Dimension {
            key,
            actual: 3,
            needs: Needs::PerVariable { n: 2 },
        };
        assert_eq!(
            error.as_solver_error(),
            SolverError::DimensionMismatch {
                input,
                extent: Extent::Length,
                expected: 2,
                actual: 3,
            },
            "{key}"
        );
    }
}
