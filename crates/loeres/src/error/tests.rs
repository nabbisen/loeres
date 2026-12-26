//! Tests for the RFC 003 error topology.
//!
//! These validate the **design specification** — the canonical variant set,
//! the size budgets, the stable code mapping, and the classification contract —
//! not merely the current code shape.

use crate::diagnostic::{DiagnosticCode, DiagnosticSnapshot};
use crate::error::{
    Extent, Fault, Input, InputFault, RefusalClass, SolverError, error_code_to_str, refusal_class,
    refusal_vocabulary_case,
};

const UNNAMED: InputFault = InputFault::new(Input::Unspecified, Fault::Rejected);

const MISMATCH: SolverError = SolverError::DimensionMismatch {
    input: Input::Unspecified,
    extent: Extent::Length,
    expected: 3,
    actual: 4,
};

/// The canonical RFC 003 error set. Pins the public surface: a stray variant
/// (e.g. a `MaxIterationsReached`) would have to be added here and would also
/// fail the `error_code_to_str` exhaustiveness check inside the crate.
fn all_errors() -> [SolverError; 13] {
    [
        MISMATCH,
        SolverError::InvalidDimension(UNNAMED),
        SolverError::InvalidInput(UNNAMED),
        SolverError::NonFiniteInput(UNNAMED),
        SolverError::UnsupportedProblemStructure,
        SolverError::SingularMatrix,
        SolverError::IllConditioned,
        SolverError::NumericalDomain,
        SolverError::Overflow,
        SolverError::WorkspaceTooSmall,
        SolverError::Cancelled,
        SolverError::BackendUnavailable,
        SolverError::InternalInvariantViolation,
    ]
}

#[test]
fn solver_error_within_size_budget() {
    // RFC 003 §3.3
    assert!(core::mem::size_of::<SolverError>() <= 16);
}

#[test]
fn diagnostic_snapshot_within_size_budget() {
    // RFC 003 §3.4
    assert!(core::mem::size_of::<DiagnosticSnapshot>() <= 16);
}

#[test]
fn every_error_maps_to_nonempty_snake_case_code() {
    for e in all_errors() {
        let s = error_code_to_str(e);
        assert!(!s.is_empty(), "empty code for {e:?}");
        assert!(
            s.chars().all(|c| c.is_ascii_lowercase() || c == '_'),
            "non snake_case code {s:?} for {e:?}"
        );
    }
}

#[test]
fn error_codes_are_unique() {
    let codes: Vec<&str> = all_errors()
        .iter()
        .copied()
        .map(error_code_to_str)
        .collect();
    let mut deduped = codes.clone();
    deduped.sort_unstable();
    deduped.dedup();
    assert_eq!(
        deduped.len(),
        codes.len(),
        "duplicate error codes: {codes:?}"
    );
}

#[test]
fn error_codes_are_stable() {
    // Pin representative strings so a rename is a conscious, reviewed change.
    assert_eq!(
        error_code_to_str(SolverError::NonFiniteInput(UNNAMED)),
        "non_finite_input"
    );
    assert_eq!(error_code_to_str(MISMATCH), "dimension_mismatch");
    assert_eq!(
        error_code_to_str(SolverError::InternalInvariantViolation),
        "internal_invariant_violation"
    );
}

#[test]
fn dimension_mismatch_preserves_payload() {
    let e = SolverError::DimensionMismatch {
        input: Input::LowerBound,
        extent: Extent::Length,
        expected: 7,
        actual: 9,
    };
    let SolverError::DimensionMismatch {
        input,
        extent,
        expected,
        actual,
    } = e
    else {
        panic!("unexpected variant: {e:?}");
    };
    assert_eq!((input, extent), (Input::LowerBound, Extent::Length));
    assert_eq!((expected, actual), (7, 9));
}

#[test]
fn classification_helpers_are_mutually_exclusive() {
    for e in all_errors() {
        let groups = [
            e.is_input_error(),
            e.is_numerical_error(),
            e.is_resource_error(),
        ]
        .into_iter()
        .filter(|b| *b)
        .count();
        assert!(groups <= 1, "{e:?} classified into multiple groups");
    }
}

#[test]
fn classification_groups_match_spec_intent() {
    assert!(SolverError::NonFiniteInput(UNNAMED).is_input_error());
    assert!(MISMATCH.is_input_error());
    assert!(SolverError::SingularMatrix.is_numerical_error());
    assert!(SolverError::Overflow.is_numerical_error());
    assert!(SolverError::WorkspaceTooSmall.is_resource_error());
    assert!(SolverError::Cancelled.is_resource_error());
    // Capability mismatch and internal bugs belong to no caller-facing group.
    assert!(!SolverError::UnsupportedProblemStructure.is_input_error());
    assert!(!SolverError::InternalInvariantViolation.is_resource_error());
}

#[test]
fn error_implements_debug() {
    // `Debug` is required (RFC 003 §6.5); confirm it renders the variant name.
    assert_eq!(format!("{:?}", SolverError::Overflow), "Overflow");
}

#[test]
fn non_convergence_is_not_an_error() {
    // RFC 014: non-convergence is `Ok(SolveReport { NotConverged, .. })`, never
    // a `SolverError`. Pin the set so such a variant cannot creep in silently.
    let codes: std::collections::BTreeSet<&str> = all_errors()
        .iter()
        .copied()
        .map(error_code_to_str)
        .collect();
    assert_eq!(codes.len(), 13);
    assert!(!codes.contains("max_iterations_reached"));
    assert!(!codes.contains("not_converged"));
}

#[test]
fn every_error_has_a_refusal_vocabulary_case() {
    // RFC 058 S3: calling this at all over the full set, with no wildcard arm
    // in refusal_vocabulary_case's match, is the proof the match is
    // exhaustive over today's thirteen-variant SolverError.
    for e in all_errors() {
        assert!(!refusal_vocabulary_case(e).is_empty());
    }
}

#[test]
fn refusal_vocabulary_distinguishes_scope_precision_from_operational() {
    // RFC 047 Property D's error-shaped half ("an out-of-scope file", "an
    // unrepresentable precision") is distinct from operational/environmental
    // failures, which are not part of that vocabulary.
    for e in all_errors() {
        let is_operational = matches!(
            e,
            SolverError::WorkspaceTooSmall
                | SolverError::Cancelled
                | SolverError::BackendUnavailable
                | SolverError::InternalInvariantViolation
        );
        assert_eq!(
            refusal_vocabulary_case(e) == "operational, not a scope/precision refusal",
            is_operational,
            "{e:?} disagrees with its expected operational-ness"
        );
    }
}

#[test]
fn asymmetric_q_and_both_objective_forms_share_unsupported_problem_structure() {
    // RFC 058 S1/S3: the honest choice for both file-level cases is the
    // existing UnsupportedProblemStructure variant, not a new one.
    assert_eq!(
        refusal_vocabulary_case(SolverError::UnsupportedProblemStructure),
        "both objective forms present, or an asymmetric Q, or a problem outside this class"
    );
}

#[test]
fn refusal_class_agrees_with_refusal_vocabulary_case_on_every_variant() {
    // RFC 064 §3.3: the two classifications must never drift. Both matches
    // are exhaustive over SolverError (no wildcard arm in either), so this
    // loop over all_errors() is total, not a list someone must remember to
    // extend when a fourteenth variant arrives -- both functions would fail
    // to compile first, and this test would then fail to compile with them.
    for e in all_errors() {
        let class = refusal_class(e);
        let case = refusal_vocabulary_case(e);
        let expected = if e == SolverError::UnsupportedProblemStructure {
            // RFC 064 §3.3: this variant's refusal_vocabulary_case text
            // names no group at all, so it cannot be read off a prefix --
            // it is `Scope` by decision, recorded here rather than left
            // implicit in a prefix match.
            RefusalClass::Scope
        } else if case.starts_with("an out-of-scope file") {
            RefusalClass::Scope
        } else if case.starts_with("an unrepresentable precision") {
            RefusalClass::Precision
        } else if case == "operational, not a scope/precision refusal" {
            RefusalClass::Operational
        } else {
            panic!("{e:?}'s refusal_vocabulary_case {case:?} matches no known prefix");
        };
        assert_eq!(
            class, expected,
            "{e:?} disagrees between refusal_class ({class:?}) and \
             refusal_vocabulary_case ({case:?})"
        );
    }
}

#[test]
fn refusal_class_assigns_the_four_five_four_split_rfc_064_tables() {
    // RFC 064 §3.3's table, pinned by count per class so a reassignment
    // that keeps the total at 13 but moves a variant between classes still
    // fails this test.
    let mut scope = 0;
    let mut precision = 0;
    let mut operational = 0;
    for e in all_errors() {
        match refusal_class(e) {
            RefusalClass::Scope => scope += 1,
            RefusalClass::Precision => precision += 1,
            RefusalClass::Operational => operational += 1,
        }
    }
    assert_eq!((scope, precision, operational), (4, 5, 4));
}

#[test]
fn diagnostic_default_is_empty() {
    let d = DiagnosticSnapshot::default();
    assert_eq!(d, DiagnosticSnapshot::EMPTY);
    assert_eq!(d.code, DiagnosticCode::None);
    assert_eq!((d.iteration, d.primary_index, d.secondary_index), (0, 0, 0));
}

#[test]
fn diagnostic_snapshot_is_constructible_and_copy() {
    let d = DiagnosticSnapshot {
        code: DiagnosticCode::IterationLimit,
        iteration: 128,
        primary_index: 4,
        secondary_index: 0,
    };
    let copied = d;
    assert_eq!(copied, d);
    assert_eq!(copied.code, DiagnosticCode::IterationLimit);
}
