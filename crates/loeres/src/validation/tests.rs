//! Tests for the validation-state vocabulary (RFC 012).

use super::{
    FiniteCoverage, SemidefinitenessCoverage, SymmetryCoverage, TrustKind, TrustToken,
    TrustedByCaller, ValidationCoverage, ValidationScope, ValidationState,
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
fn new_records_nothing_about_symmetry() {
    let c = ValidationCoverage::new(ValidationScope::ALL, FiniteCoverage::Checked);
    assert_eq!(c.symmetry(), None);
    assert!(!c.scope().contains(ValidationScope::SYMMETRY));
}

#[test]
fn with_symmetry_normalizes_the_scope_bit_in_both_directions() {
    let checked = ValidationCoverage::new(ValidationScope::EMPTY, FiniteCoverage::Checked)
        .with_symmetry(SymmetryCoverage::Checked);
    assert_eq!(checked.symmetry(), Some(SymmetryCoverage::Checked));
    assert!(checked.scope().contains(ValidationScope::SYMMETRY));

    // Round-tripping back to NotApplicable clears the bit again — the scope
    // bit and the `symmetry` field can never contradict, the same way `new`
    // holds for `finite`.
    let cleared = checked.with_symmetry(SymmetryCoverage::NotApplicable);
    assert_eq!(cleared.symmetry(), Some(SymmetryCoverage::NotApplicable));
    assert!(!cleared.scope().contains(ValidationScope::SYMMETRY));
    // finite is untouched by with_symmetry.
    assert_eq!(cleared.finite(), FiniteCoverage::Checked);
}

#[test]
fn new_records_no_check_for_semidefiniteness() {
    let c = ValidationCoverage::new(ValidationScope::ALL, FiniteCoverage::Checked);
    assert!(!c.scope().contains(ValidationScope::POSITIVE_SEMIDEFINITE));
    assert_eq!(c.positive_semidefinite(), None);
}

#[test]
fn a_recorded_semidefiniteness_check_sets_its_bit_and_nothing_else() {
    let base = ValidationCoverage::new(ValidationScope::ALL, FiniteCoverage::Checked)
        .with_symmetry(SymmetryCoverage::Checked);
    let checked = base.with_positive_semidefinite(SemidefinitenessCoverage::Checked);
    assert_eq!(
        checked.positive_semidefinite(),
        Some(SemidefinitenessCoverage::Checked)
    );
    assert_eq!(checked.scope(), ValidationScope::ALL);
    assert_eq!(checked.symmetry(), Some(SymmetryCoverage::Checked));

    let by_construction =
        checked.with_positive_semidefinite(SemidefinitenessCoverage::NotApplicable);
    assert_eq!(
        by_construction.positive_semidefinite(),
        Some(SemidefinitenessCoverage::NotApplicable)
    );
    assert_eq!(by_construction.scope(), base.scope());
}

/// Collects `Debug` output without an allocator.
struct Text {
    bytes: [u8; 128],
    len: usize,
}

impl core::fmt::Write for Text {
    fn write_str(&mut self, part: &str) -> core::fmt::Result {
        let end = self.len + part.len();
        let slot = self.bytes.get_mut(self.len..end).ok_or(core::fmt::Error)?;
        slot.copy_from_slice(part.as_bytes());
        self.len = end;
        Ok(())
    }
}

fn printed(scope: ValidationScope, expected: &str) {
    use core::fmt::Write as _;
    let mut text = Text {
        bytes: [0; 128],
        len: 0,
    };
    assert!(write!(text, "{scope:?}").is_ok());
    assert_eq!(text.bytes.get(..text.len), Some(expected.as_bytes()));
}

#[test]
fn a_scope_prints_the_names_of_its_bits() {
    printed(ValidationScope::EMPTY, "ValidationScope(EMPTY)");
    printed(
        ValidationScope::POSITIVE_SEMIDEFINITE,
        "ValidationScope(POSITIVE_SEMIDEFINITE)",
    );
    printed(
        ValidationScope::ALL,
        "ValidationScope(FINITE | PROBLEM_CONFIG | PRELOOP | SYMMETRY | POSITIVE_SEMIDEFINITE)",
    );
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
