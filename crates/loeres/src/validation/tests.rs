//! Tests for the validation-state vocabulary (RFC 012).

use super::{
    FiniteCoverage, SymmetryCoverage, TrustKind, TrustToken, TrustedByCaller, ValidationCoverage,
    ValidationScope, ValidationState,
};

#[test]
fn scope_bits_are_distinct() {
    assert_ne!(ValidationScope::FINITE, ValidationScope::PROBLEM_CONFIG);
    assert_ne!(ValidationScope::PROBLEM_CONFIG, ValidationScope::PRELOOP);
    assert_ne!(ValidationScope::FINITE, ValidationScope::PRELOOP);
    assert_ne!(ValidationScope::PRELOOP, ValidationScope::SYMMETRY);
    assert_ne!(
        ValidationScope::SYMMETRY,
        ValidationScope::POSITIVE_SEMIDEFINITE
    );
    assert_eq!(ValidationScope::empty(), ValidationScope::EMPTY);
}

#[test]
fn scope_union_intersect_contains() {
    let fc = ValidationScope::FINITE.union(ValidationScope::PROBLEM_CONFIG);
    assert!(fc.contains(ValidationScope::FINITE));
    assert!(fc.contains(ValidationScope::PROBLEM_CONFIG));
    assert!(!fc.contains(ValidationScope::PRELOOP));
    assert_eq!(
        fc.intersect(ValidationScope::FINITE),
        ValidationScope::FINITE
    );
    assert!(!ValidationScope::empty().contains(ValidationScope::FINITE));
    // operator conveniences agree with the named methods
    assert_eq!(
        ValidationScope::FINITE | ValidationScope::PRELOOP,
        ValidationScope::FINITE.union(ValidationScope::PRELOOP)
    );
    assert_eq!(fc & ValidationScope::FINITE, ValidationScope::FINITE);
}

#[test]
fn all_is_release_local_composition() {
    // ALL is composed from the current bits, not assumed to be 0xff.
    // RFC 058 S2 adds SYMMETRY; RFC 061 S3 adds POSITIVE_SEMIDEFINITE.
    assert_eq!(
        ValidationScope::ALL,
        ValidationScope::FINITE
            .union(ValidationScope::PROBLEM_CONFIG)
            .union(ValidationScope::PRELOOP)
            .union(ValidationScope::SYMMETRY)
            .union(ValidationScope::POSITIVE_SEMIDEFINITE)
    );
    assert!(ValidationScope::ALL.contains(ValidationScope::FINITE));
    assert!(ValidationScope::ALL.contains(ValidationScope::PROBLEM_CONFIG));
    assert!(ValidationScope::ALL.contains(ValidationScope::PRELOOP));
    assert!(ValidationScope::ALL.contains(ValidationScope::SYMMETRY));
    assert!(ValidationScope::ALL.contains(ValidationScope::POSITIVE_SEMIDEFINITE));
}

#[test]
fn all_has_exactly_five_live_bits_this_release() {
    // RFC 061 S3's "live-bit-count-as-number" proof: `ALL`'s live bit count
    // is a number, measured, not assumed -- distinct from merely containing
    // each named constant (`all_is_release_local_composition`, above),
    // which would not catch an accidental extra bit.
    let count = (0..u8::BITS)
        .filter(|&bit| ValidationScope::ALL.contains(ValidationScope(1 << bit)))
        .count();
    assert_eq!(count, 5);
}

#[test]
fn finite_coverage_is_distinct() {
    assert_ne!(FiniteCoverage::Checked, FiniteCoverage::NotApplicable);
}

#[test]
fn trust_token_roundtrip() {
    let t = TrustToken::new(42);
    assert_eq!(t.value(), 42);
}

#[test]
fn coverage_records_scope_and_finite() {
    let requested = ValidationScope::PROBLEM_CONFIG.union(ValidationScope::PRELOOP);
    let c = ValidationCoverage::new(requested, FiniteCoverage::Checked);
    assert_eq!(c.scope(), requested.union(ValidationScope::FINITE));
    assert_eq!(c.finite(), FiniteCoverage::Checked);
    let na = ValidationCoverage::new(ValidationScope::PRELOOP, FiniteCoverage::NotApplicable);
    assert_eq!(na.finite(), FiniteCoverage::NotApplicable);
}

#[test]
fn coverage_normalizes_finite_into_scope() {
    // Even a scope without FINITE is normalized to include it, so the scope bit
    // and the `finite` field can never contradict.
    let c = ValidationCoverage::new(ValidationScope::PRELOOP, FiniteCoverage::Checked);
    assert!(c.scope().contains(ValidationScope::FINITE));
    assert!(c.scope().contains(ValidationScope::PRELOOP));
    let na = ValidationCoverage::new(ValidationScope::empty(), FiniteCoverage::NotApplicable);
    assert!(na.scope().contains(ValidationScope::FINITE));
}

#[test]
fn symmetry_coverage_is_distinct() {
    assert_ne!(SymmetryCoverage::Checked, SymmetryCoverage::NotApplicable);
}

#[test]
fn new_defaults_symmetry_to_not_applicable_so_a_caller_who_does_not_ask_sees_no_change() {
    let c = ValidationCoverage::new(ValidationScope::ALL, FiniteCoverage::Checked);
    assert_eq!(c.symmetry(), SymmetryCoverage::NotApplicable);
    assert!(!c.scope().contains(ValidationScope::SYMMETRY));
}

#[test]
fn with_symmetry_normalizes_the_scope_bit_in_both_directions() {
    let checked = ValidationCoverage::new(ValidationScope::EMPTY, FiniteCoverage::Checked)
        .with_symmetry(SymmetryCoverage::Checked);
    assert_eq!(checked.symmetry(), SymmetryCoverage::Checked);
    assert!(checked.scope().contains(ValidationScope::SYMMETRY));

    // Round-tripping back to NotApplicable clears the bit again — the scope
    // bit and the `symmetry` field can never contradict, the same way `new`
    // holds for `finite`.
    let cleared = checked.with_symmetry(SymmetryCoverage::NotApplicable);
    assert_eq!(cleared.symmetry(), SymmetryCoverage::NotApplicable);
    assert!(!cleared.scope().contains(ValidationScope::SYMMETRY));
    // finite is untouched by with_symmetry.
    assert_eq!(cleared.finite(), FiniteCoverage::Checked);
}

#[test]
fn trusted_by_caller_makes_scope_visible() {
    let trust = TrustedByCaller::caller_assertion(
        ValidationScope::FINITE,
        TrustToken::new(7),
        Some("ingest-pipeline-a"),
    );
    assert_eq!(trust.kind, TrustKind::CallerAssertion);
    assert_eq!(trust.scope, ValidationScope::FINITE);
    assert_eq!(trust.token.value(), 7);
    assert_eq!(trust.label, Some("ingest-pipeline-a"));
}

#[test]
fn state_variants() {
    let unval = ValidationState::Unvalidated;
    let val = ValidationState::Validated(ValidationCoverage::new(
        ValidationScope::ALL,
        FiniteCoverage::Checked,
    ));
    let trusted = ValidationState::Trusted(TrustedByCaller::caller_assertion(
        ValidationScope::ALL,
        TrustToken::new(1),
        None,
    ));
    assert_ne!(unval, val);
    assert_ne!(val, trusted);
    match val {
        ValidationState::Validated(c) => assert_eq!(c.finite(), FiniteCoverage::Checked),
        _ => panic!("expected Validated"),
    }
}
