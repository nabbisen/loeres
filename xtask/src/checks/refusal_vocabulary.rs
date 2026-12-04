//! RFC 058 S3: the refusal vocabulary, enumerated once for a human reader,
//! and cross-checked against real refusal paths — not merely against
//! constructed `SolverError` values.
//!
//! **Not a gate, and not a reported command.** `#[cfg(test)]`-only, the same
//! shape as `fixed_point_constrained.rs`.
//!
//! RFC 047 Property D names three cases: a non-converged solve, an
//! out-of-scope file, an unrepresentable precision. RFC 058 §2.2 adds two
//! that are **absent from the design, not unimplemented**: equality rows and
//! free variables. RFC 058 S1 adds two file-level cases: both objective forms
//! present, and an asymmetric `Q`.
//!
//! The error-shaped half of this vocabulary ("an out-of-scope file", "an
//! unrepresentable precision", and S1's two file-level cases) is enumerated
//! exhaustively against `SolverError` inside `loeres` itself
//! (`loeres::refusal_vocabulary_case` — exhaustiveness can only be
//! compiler-enforced from within the defining crate, since `SolverError` is
//! `#[non_exhaustive]` to external crates). This module names the full
//! seven-case vocabulary for a human reader and proves, by actually
//! exercising real refusal paths, that the two S1 cases' "producible" claim
//! holds.

#![cfg(test)]

use loeres::{SolverError, refusal_vocabulary_case};

/// The full vocabulary, named once, for a human reader. The first case names
/// a status (`SolveStatus::NotConverged`), not a `SolverError`, and is not
/// otherwise checked here. The next two ("out-of-scope file",
/// "unrepresentable precision") and the two S1 file-level cases are checked
/// against `loeres::refusal_vocabulary_case`'s exhaustive match. The two
/// "absent from the design" cases name no code path at all — that is the
/// point: there is nothing to refuse because there is nothing to parse.
pub(crate) const VOCABULARY: &[&str] = &[
    "a non-converged solve (SolveStatus::NotConverged, not a SolverError)",
    "an out-of-scope file",
    "an unrepresentable precision",
    "equality rows (absent from the design, not unimplemented)",
    "free variables (absent from the design, not unimplemented)",
    "both objective forms present (RFC 058 S1)",
    "an asymmetric Q (RFC 058 S1/S2)",
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_human_readable_vocabulary_names_exactly_seven_cases() {
        assert_eq!(VOCABULARY.len(), 7);
        for case in [
            "non-converged",
            "out-of-scope",
            "unrepresentable precision",
            "equality rows",
            "free variables",
            "both objective forms",
            "asymmetric",
        ] {
            assert!(
                VOCABULARY.iter().any(|v| v.to_lowercase().contains(case)),
                "no vocabulary entry mentions `{case}`"
            );
        }
    }

    /// RFC 058 S1's "both objective forms present" case is a different shape
    /// from the asymmetric-`Q` case below: it is a *format-level* refusal
    /// (`ConstrainedFixture::validate`'s `Result<(), String>`, proved end to
    /// end by
    /// `conformance::constrained::tests::both_objective_forms_present_is_refused_naming_all_four_keys`),
    /// caught before any problem ever reaches a kernel, so it never produces
    /// a `SolverError` in practice. The asymmetric-`Q` case is a
    /// *kernel-level* refusal: `require_symmetric` is reachable from a
    /// problem that already parsed, so it does produce a real
    /// `SolverError::UnsupportedProblemStructure`. Both are named by the same
    /// vocabulary string in `refusal_vocabulary_case` because they are the
    /// same honest answer — "this problem is outside the class this solver
    /// accepts" — asserted at the layer where each is actually caught.
    ///
    /// RFC 058 S2's real `require_symmetric` refusal, exercised end to end,
    /// resolves to the vocabulary case it claims — not merely a constructed
    /// `SolverError::UnsupportedProblemStructure` value.
    #[test]
    fn an_asymmetric_matrix_refusal_resolves_to_its_claimed_vocabulary_case() {
        let asymmetric = [1.0, 2.0, 0.0, 3.0]; // Q[0][1]=2.0 != Q[1][0]=0.0
        let view = loeres::MatrixView::from_row_major(&asymmetric, 2, 2).unwrap();
        let err = loeres::require_symmetric(&view).unwrap_err();
        assert_eq!(err, SolverError::UnsupportedProblemStructure);
        assert_eq!(
            refusal_vocabulary_case(err),
            "both objective forms present, or an asymmetric Q, or a problem outside this class"
        );
    }
}
