//! RFC 058 S4: one grammar, asserted rather than resembled — for each
//! contract, the keys "the specification" defines are exactly the keys its
//! real fixtures use, both directions (RFC 058 §4.4, keyed by contract per
//! Amendment 1.2).
//!
//! The three `*_SPEC` lists below were not written from memory: they are the
//! measured union of every dotted key path [`flatten_keys`] finds across the
//! real corpus, grouped by [`FixtureContract`]. `problem.quadratic` and
//! `problem.linear` (RFC 058 S1's general objective form) entered
//! `CONSTRAINED_SPEC` under RFC 058 Amendment 6, once
//! `conformance/smoke/qp-linear-2d-general-q-001.toml` became the one real
//! fixture exercising them — §4.4 is explicit that a key cannot enter the
//! specification without a fixture of that contract exercising it, and that
//! fixture is why these two now may.

use std::collections::BTreeSet;
use std::fs;

use toml::Value;

use super::{FixtureContract, corpus_root, fixture_contract_of, fixture_paths};

/// The baseline contract's specification (RFC 013). Cache's specification is
/// this plus `execution_mode` and `evidence_state` (RFC 017 §11.4) — see
/// [`cache_spec`].
const BASELINE_SPEC: &[&str] = &[
    "config",
    "config.max_iterations",
    "config.step_scale",
    "config.tolerance",
    "conformance_groups",
    "dimension",
    "expected",
    "expected.error",
    "expected.solution",
    "expected.status",
    "expected.termination",
    "fixture_contract",
    "fixture_id",
    "problem",
    "problem.center",
    "problem.initial",
    "problem.lower",
    "problem.quadratic_diag",
    "problem.upper",
    "problem_class",
    "scalar_family",
    "solver_family",
    "suite",
    "tolerance",
    "tolerance.objective_abs",
    "tolerance.residual_abs",
    "tolerance.solution_abs",
    "tolerance.solution_rel",
    "validation_state",
];

/// The constrained contract's specification (RFC 027 S4 + RFC 058 S1's sugar
/// form and, since Amendment 6, its general form — see the module doc).
const CONSTRAINED_SPEC: &[&str] = &[
    "config",
    "config.max_iterations",
    "config.projection_max_sweeps",
    "config.projection_tolerance",
    "config.step_scale",
    "config.tolerance",
    "conformance_groups",
    "constraints",
    "dimension",
    "expected",
    "expected.error",
    "expected.infeasibility_certificate",
    "expected.infeasibility_evidence",
    "expected.solution",
    "expected.status",
    "expected.termination",
    "expected.violation_max",
    "expected.violation_min",
    "fixture_contract",
    "fixture_id",
    "problem",
    "problem.center",
    "problem.constraint_matrix",
    "problem.constraint_rhs",
    "problem.initial",
    "problem.linear",
    "problem.lower",
    "problem.quadratic",
    "problem.quadratic_diag",
    "problem.upper",
    "problem_class",
    "scalar_family",
    "solver_family",
    "suite",
    "tolerance",
    "tolerance.solution_abs",
    "tolerance.solution_rel",
    "validation_state",
    "variant",
];

fn spec_set(spec: &[&str]) -> BTreeSet<String> {
    spec.iter().map(|s| s.to_string()).collect()
}

/// RFC 017 §11.4: cache is the baseline shape plus `execution_mode` and
/// `evidence_state`.
fn cache_spec() -> BTreeSet<String> {
    let mut set = spec_set(BASELINE_SPEC);
    set.insert("execution_mode".to_string());
    set.insert("evidence_state".to_string());
    set
}

/// Every key path under `value`, dotted, including intermediate table keys
/// (e.g. both `problem` and `problem.center`). Arrays are leaves: their
/// elements carry no key of their own, and nothing in this corpus nests a
/// table inside an array.
fn flatten_keys(value: &Value, prefix: &str, out: &mut BTreeSet<String>) {
    let Value::Table(table) = value else {
        return;
    };
    for (key, child) in table {
        let path = if prefix.is_empty() {
            key.clone()
        } else {
            format!("{prefix}.{key}")
        };
        out.insert(path.clone());
        flatten_keys(child, &path, out);
    }
}

#[derive(Default)]
struct CorpusKeys {
    baseline: BTreeSet<String>,
    cache: BTreeSet<String>,
    constrained: BTreeSet<String>,
}

/// The measured union of key paths used by real fixtures, grouped by
/// contract, across all three suites.
fn corpus_keys() -> CorpusKeys {
    let mut keys = CorpusKeys::default();
    for suite in ["smoke", "extended", "adversarial"] {
        for path in fixture_paths(&corpus_root().join(suite)) {
            let src = fs::read_to_string(&path)
                .unwrap_or_else(|e| panic!("cannot read {}: {e}", path.display()));
            let Some(contract) = fixture_contract_of(&src) else {
                continue;
            };
            let value: Value = toml::from_str(&src)
                .unwrap_or_else(|e| panic!("cannot parse {}: {e}", path.display()));
            let mut found = BTreeSet::new();
            flatten_keys(&value, "", &mut found);
            let bucket = match contract {
                FixtureContract::Baseline => &mut keys.baseline,
                FixtureContract::Cache => &mut keys.cache,
                FixtureContract::Constrained => &mut keys.constrained,
            };
            bucket.extend(found);
        }
    }
    keys
}

/// Both-direction mismatches between a specification and the real corpus
/// keys found for one contract, as finding strings rather than a panic —
/// shared by the `#[cfg(test)]` assertions below and by [`findings`], which
/// the `conformance` runtime gate calls (RFC 062 S3).
fn key_set_mismatches(
    contract: &str,
    spec: &BTreeSet<String>,
    corpus: &BTreeSet<String>,
) -> Vec<String> {
    if corpus.is_empty() {
        return vec![format!("{contract}: no fixture found — wrong corpus root?")];
    }
    let mut findings = Vec::new();
    let spec_only: Vec<_> = spec.difference(corpus).collect();
    if !spec_only.is_empty() {
        findings.push(format!(
            "{contract}: the specification defines keys no fixture uses: {spec_only:?}"
        ));
    }
    let corpus_only: Vec<_> = corpus.difference(spec).collect();
    if !corpus_only.is_empty() {
        findings.push(format!(
            "{contract}: fixtures use keys the specification does not define: {corpus_only:?}"
        ));
    }
    findings
}

#[cfg(test)]
fn assert_key_sets_match(contract: &str, spec: &BTreeSet<String>, corpus: &BTreeSet<String>) {
    let findings = key_set_mismatches(contract, spec, corpus);
    assert!(findings.is_empty(), "{}", findings.join("; "));
}

/// RFC 062 S3: the same both-direction, per-contract comparison the
/// `#[cfg(test)]` tests below assert, available to the `conformance`
/// runtime gate so `[conformance] PASS` actually covers what a reader takes
/// it to cover, rather than only `cargo test`. Re-reads the corpus exactly
/// as [`corpus_keys`] always has — RFC 062 §2.3 measured this corpus at
/// 100K, where that cost is not worth sharing with what `conformance`
/// already parsed, and withdrew the refactor rather than asking for it here.
pub(super) fn findings() -> Vec<String> {
    let keys = corpus_keys();
    let mut out = Vec::new();
    out.extend(key_set_mismatches(
        "baseline",
        &spec_set(BASELINE_SPEC),
        &keys.baseline,
    ));
    out.extend(key_set_mismatches("cache", &cache_spec(), &keys.cache));
    out.extend(key_set_mismatches(
        "constrained",
        &spec_set(CONSTRAINED_SPEC),
        &keys.constrained,
    ));
    out
}

/// RFC 064 §2.3/§5, extending this module's RFC 058 S4 binding: the door's
/// `[problem]` grammar (`loeres_cli::contract::PROBLEM_KEYS`) is asserted
/// against this specification, one-way. The door's format is a subset of
/// what RFC 058 specified for the constrained contract's `problem.*` keys;
/// a fixture is not required to be a valid door file, so the reverse
/// direction is deliberately not checked (a fixture may use a
/// `problem.*` key the door does not, e.g. none exist today, but nothing
/// here would forbid one).
fn constrained_problem_keys() -> BTreeSet<&'static str> {
    CONSTRAINED_SPEC
        .iter()
        .filter_map(|key| key.strip_prefix("problem."))
        .filter(|key| !key.contains('.'))
        .collect()
}

pub(super) fn door_grammar_findings() -> Vec<String> {
    let specified = constrained_problem_keys();
    let mut findings = Vec::new();
    for key in loeres_cli::contract::PROBLEM_KEYS {
        if !specified.contains(key) {
            findings.push(format!(
                "door grammar: `[problem].{key}` (loeres_cli::contract::PROBLEM_KEYS) is not in \
                 RFC 058's constrained specification ({CONSTRAINED_SPEC:?})"
            ));
        }
    }
    findings
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_baseline_specification_matches_the_real_corpus_both_directions() {
        assert_key_sets_match(
            "baseline",
            &spec_set(BASELINE_SPEC),
            &corpus_keys().baseline,
        );
    }

    #[test]
    fn the_cache_specification_matches_the_real_corpus_both_directions() {
        assert_key_sets_match("cache", &cache_spec(), &corpus_keys().cache);
    }

    #[test]
    fn the_constrained_specification_matches_the_real_corpus_both_directions() {
        assert_key_sets_match(
            "constrained",
            &spec_set(CONSTRAINED_SPEC),
            &corpus_keys().constrained,
        );
    }

    #[test]
    fn the_doors_problem_grammar_is_a_subset_of_the_constrained_specification() {
        assert!(
            door_grammar_findings().is_empty(),
            "{:?}",
            door_grammar_findings()
        );
    }

    #[test]
    fn the_doors_problem_grammar_has_exactly_the_nine_rfc_064_keys() {
        // RFC 064 §9 M3: zero `[problem]` keys fall outside this set, across
        // all 65 real fixtures.
        assert_eq!(loeres_cli::contract::PROBLEM_KEYS.len(), 9);
        assert_eq!(
            constrained_problem_keys().len(),
            9,
            "the constrained specification's problem.* keys drifted from nine"
        );
    }

    /// A door key that the specification does not name must be caught, not
    /// just a `Vec` that happens to be empty today (`doc_currency.rs`'s own
    /// standing rule: a clean result must be earned by proving the detector
    /// fires on a deliberately bad input).
    #[test]
    fn a_door_key_the_specification_does_not_name_is_caught() {
        let specified = constrained_problem_keys();
        assert!(
            !specified.contains("objective_constant"),
            "this probe key must not already be specified"
        );
        let synthetic: BTreeSet<&str> = ["lower", "objective_constant"].into_iter().collect();
        let findings: Vec<String> = synthetic
            .iter()
            .filter(|key| !specified.contains(**key))
            .map(|key| format!("door grammar: `[problem].{key}` is not specified"))
            .collect();
        assert_eq!(findings.len(), 1);
        assert!(findings[0].contains("objective_constant"));
    }

    /// RFC 058 §4.4's own example, inverted by Amendment 6: a key cannot
    /// enter the specification without a fixture of that contract exercising
    /// it, and `qp-linear-2d-general-q-001.toml` is now that fixture for
    /// `problem.quadratic`/`problem.linear` — so both keys must now be
    /// present on both sides, not absent. Before Amendment 6 this test
    /// asserted the opposite; the name changes with the state, not quietly.
    #[test]
    fn the_general_objective_form_keys_are_present_in_both_spec_and_corpus() {
        let spec = spec_set(CONSTRAINED_SPEC);
        let corpus = corpus_keys().constrained;
        for key in ["problem.quadratic", "problem.linear"] {
            assert!(spec.contains(key), "{key} must be in the specification");
            assert!(corpus.contains(key), "{key} must be in the real corpus");
        }
    }
}
