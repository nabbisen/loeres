//! RFC 078 §3.6: recorded evidence stands for a scan only under
//! `RespectBackendValidationState`, and a solve that relied on it says so.

use super::*;
use loeres::{Fault, Input, InputFault};

type Problem = CacheableProjectedFirstOrderProblem<Quadratic>;

fn problem(hi: f64) -> Problem {
    CacheableProjectedFirstOrderProblem::new(Quadratic {
        weights: vec![1.0],
        centers: vec![1.0],
        lo: dv(&[-10.0]),
        hi: dv(&[hi]),
        alpha: 0.5,
    })
    .unwrap()
}

/// Solve with evidence marked `finite`, supplied directly or through a cache.
fn solve(
    problem: &Problem,
    finite: ProjectedFirstOrderFiniteEvidence,
    through_cache: bool,
    policy: ClusterValidationPolicy,
) -> Result<ClusterRecord<BoxReport<f64>>, SolverError> {
    let provided = ProvidedValidationEvidence {
        key: problem.projected_first_order_key(),
        evidence: CachedValidationEvidence {
            model_checked_scope: ValidationScope::FINITE,
            finite,
        },
    };
    let mut cache = ValidationEvidenceCache::new();
    cache.insert(provided.key, provided.evidence)?;
    let options = ProjectedFirstOrderSolveOptions {
        provided_evidence: (!through_cache).then_some(&provided),
        cache: through_cache.then_some(&cache),
    };
    let mut x = dv(&[0.0]);
    let mut workspace = ClusterProjectedFirstOrderWorkspace::new(1).unwrap();
    solve_cached_stepped(
        problem,
        &mut x,
        &mut workspace,
        &cfg(10, 1e-9),
        &ctx(policy),
        &options,
    )
}

/// A trust assertion that does not cover finiteness.
fn trust_of_another_scope() -> ClusterValidationPolicy {
    ClusterValidationPolicy::TrustedByCaller(TrustedByCaller::caller_assertion(
        ValidationScope::PROBLEM_CONFIG,
        TrustToken::new(1),
        None,
    ))
}

#[test]
fn evidence_skips_no_scan_under_the_other_policies() {
    for policy in [
        ClusterValidationPolicy::ValidateAllInputs,
        trust_of_another_scope(),
    ] {
        for through_cache in [true, false] {
            let scanned = ProjectedFirstOrderFiniteEvidence::Scanned;
            assert_eq!(
                solve(&problem(f64::NAN), scanned, through_cache, policy).map(|_| ()),
                Err(SolverError::NonFiniteInput(
                    InputFault::new(Input::UpperBound, Fault::NotFinite).at_element(0)
                )),
                "{policy:?}, through cache = {through_cache}"
            );
            assert_eq!(
                solve(&problem(10.0), scanned, through_cache, policy).map(|r| r.finite()),
                Ok(scanned),
                "{policy:?}, through cache = {through_cache}"
            );
        }
    }
}

/// The skip is real: a bound that is not finite reaches the step.
#[test]
fn a_solve_that_relied_on_evidence_says_cached() {
    let policy = ClusterValidationPolicy::RespectBackendValidationState;
    for finite in [
        ProjectedFirstOrderFiniteEvidence::Scanned,
        ProjectedFirstOrderFiniteEvidence::Cached,
    ] {
        for through_cache in [true, false] {
            let record = solve(&problem(10.0), finite, through_cache, policy);
            assert_eq!(
                record.map(|r| (
                    r.finite(),
                    r.checked_scope().contains(ValidationScope::FINITE)
                )),
                Ok((ProjectedFirstOrderFiniteEvidence::Cached, true)),
                "{finite:?}, through cache = {through_cache}"
            );
            assert_eq!(
                solve(&problem(f64::NAN), finite, through_cache, policy).map(|_| ()),
                Err(SolverError::NumericalDomain),
                "{finite:?}, through cache = {through_cache}"
            );
        }
    }
}

#[test]
fn a_solve_without_evidence_says_scanned() {
    let mut x = dv(&[0.0]);
    let mut workspace = ClusterProjectedFirstOrderWorkspace::new(1).unwrap();
    let record = solve_cached_stepped(
        &problem(10.0),
        &mut x,
        &mut workspace,
        &cfg(10, 1e-9),
        &ctx(ClusterValidationPolicy::RespectBackendValidationState),
        &ProjectedFirstOrderSolveOptions::default(),
    );
    assert_eq!(
        record.map(|r| r.finite()),
        Ok(ProjectedFirstOrderFiniteEvidence::Scanned)
    );
}

#[test]
fn evidence_for_another_model_is_refused_under_every_policy() {
    let other = problem(10.0);
    let provided = ProvidedValidationEvidence {
        key: other.projected_first_order_key(),
        evidence: cache_evidence(ValidationScope::FINITE),
    };
    for policy in [
        ClusterValidationPolicy::ValidateAllInputs,
        ClusterValidationPolicy::RespectBackendValidationState,
        trust_of_another_scope(),
    ] {
        let mut x = dv(&[0.0]);
        let mut workspace = ClusterProjectedFirstOrderWorkspace::new(1).unwrap();
        let record = solve_cached_stepped(
            &problem(10.0),
            &mut x,
            &mut workspace,
            &cfg(10, 1e-9),
            &ctx(policy),
            &ProjectedFirstOrderSolveOptions {
                provided_evidence: Some(&provided),
                cache: None,
            },
        );
        assert_eq!(
            record.map(|_| ()),
            Err(SolverError::InvalidInput(InputFault::new(
                Input::ValidationEvidence,
                Fault::EvidenceMismatch
            ))),
            "{policy:?}"
        );
    }
}
