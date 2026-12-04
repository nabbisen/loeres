//! RFC 058 S4: one grammar, asserted rather than resembled — for each
//! contract, the keys "the specification" defines are exactly the keys its
//! real fixtures use, both directions (RFC 058 §4.4, keyed by contract per
//! Amendment 1.2).
//!
//! The three `*_SPEC` lists below were not written from memory: they are the
//! measured union of every dotted key path [`flatten_keys`] finds across the
//! real corpus, grouped by [`FixtureContract`]. `quadratic`/`linear` (RFC 058
//! S1's general objective form) are deliberately **absent** from
//! `CONSTRAINED_SPEC` — no fixture in the corpus exercises them today, and
//! §4.4 is explicit that a key cannot enter the specification without one
//! that does. The twin-minimiser proof in `constrained.rs` builds its
//! general-form fixture only in memory for exactly this reason.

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
/// form; the general form is not here — see the module doc).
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
    "problem.lower",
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

fn assert_key_sets_match(contract: &str, spec: &BTreeSet<String>, corpus: &BTreeSet<String>) {
    assert!(
        !corpus.is_empty(),
        "{contract}: no fixture found — wrong corpus root?"
    );
    let spec_only: Vec<_> = spec.difference(corpus).collect();
    let corpus_only: Vec<_> = corpus.difference(spec).collect();
    assert!(
        spec_only.is_empty(),
        "{contract}: the specification defines keys no fixture uses: {spec_only:?}"
    );
    assert!(
        corpus_only.is_empty(),
        "{contract}: fixtures use keys the specification does not define: {corpus_only:?}"
    );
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

    /// RFC 058 §4.4's own example: a key cannot enter the specification
    /// without a fixture of that contract exercising it. `quadratic`/`linear`
    /// are real grammar (RFC 058 S1) but no corpus fixture uses them yet, so
    /// they must be absent from both sides — proving this test would catch a
    /// spec/corpus drift, not just pass vacuously.
    #[test]
    fn the_general_objective_form_keys_are_absent_from_both_spec_and_corpus() {
        let spec = spec_set(CONSTRAINED_SPEC);
        let corpus = corpus_keys().constrained;
        for key in ["problem.quadratic", "problem.linear"] {
            assert!(
                !spec.contains(key),
                "{key} must not be in the specification yet"
            );
            assert!(
                !corpus.contains(key),
                "{key} must not be in the real corpus yet"
            );
        }
    }
}
