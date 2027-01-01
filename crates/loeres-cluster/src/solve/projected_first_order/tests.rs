use super::*;
use crate::runtime::ClusterValidationPolicy;
use crate::solve::ClusterExecutionContext;
use crate::validation_cache::{
    CacheableBoxProblem, CachedValidationEvidence, ModelIdentity, ProvidedValidationEvidence,
    ValidationEvidenceCache, ValidationEvidenceKey,
};
use crate::{ClusterCancellationToken, ClusterSolveConfig, solve_batch};
use loeres::validation::{TrustToken, TrustedByCaller};
use loeres::{
    BaseScalar, BoxBounds, Extent, Fault, Input, InputFault, NoInequalities, Objective, Step,
    VectorAccess,
};

/// Separable quadratic `f(x) = ½ Σ wᵢ (xᵢ − cᵢ)²`, gradient `wᵢ(xᵢ − cᵢ)`,
/// unconstrained optimum `cᵢ`, box-constrained optimum `clamp(cᵢ, loᵢ, hiᵢ)`.
#[derive(Clone)]
struct Quadratic {
    weights: Vec<f64>,
    centers: Vec<f64>,
    lo: DenseVector<f64>,
    hi: DenseVector<f64>,
    alpha: f64,
}

impl Objective for Quadratic {
    type Scalar = f64;
    fn variables(&self) -> usize {
        self.centers.len()
    }
    fn gradient_into(&self, x: &[f64], grad: &mut [f64]) -> Result<(), SolverError> {
        for ((g, x), (w, c)) in grad
            .iter_mut()
            .zip(x)
            .zip(self.weights.iter().zip(&self.centers))
        {
            *g = w * (x - c);
        }
        Ok(())
    }
    fn per_variable_steps_into(&self, steps: &mut [f64]) -> Result<(), SolverError> {
        for (step, w) in steps.iter_mut().zip(&self.weights) {
            *step = 1.0 / w;
        }
        Ok(())
    }
}

impl BoxBounds for Quadratic {
    type Inequalities = NoInequalities;
    fn lower_bounds(&self) -> &[f64] {
        self.lo.as_slice()
    }
    fn upper_bounds(&self) -> &[f64] {
        self.hi.as_slice()
    }
}

impl Stepped for Quadratic {
    fn step(&self) -> f64 {
        self.alpha
    }
}

fn dv(v: &[f64]) -> DenseVector<f64> {
    DenseVector::from_vec(v.to_vec()).unwrap()
}

fn ctx(policy: ClusterValidationPolicy) -> ClusterExecutionContext {
    ClusterExecutionContext::new(ClusterCancellationToken::new(), 0, policy)
}

fn cfg<S: BaseScalar>(max_iterations: u32, tolerance: S) -> BoxConfig<S> {
    let mut config = BoxConfig::new(Step::Uniform(S::one()), tolerance);
    config.max_iterations = max_iterations;
    config
}

/// A test problem states the step it is solved with; the config holds it.
trait Stepped: BoxBounds {
    fn step(&self) -> Self::Scalar;
}

impl<P: Stepped<Inequalities = NoInequalities>> Stepped for CacheableBoxProblem<P> {
    fn step(&self) -> P::Scalar {
        self.inner().step()
    }
}

/// `config` with the problem's step.
fn stepped<P: Stepped>(problem: &P, config: &BoxConfig<P::Scalar>) -> BoxConfig<P::Scalar> {
    let mut config = *config;
    config.step = Step::Uniform(problem.step());
    config
}

fn solve_stepped<P>(
    problem: &P,
    x: &mut DenseVector<P::Scalar>,
    workspace: &mut BoxWorkspace<P::Scalar>,
    config: &BoxConfig<P::Scalar>,
    context: &ClusterExecutionContext,
) -> Result<ClusterRecord<BoxReport<P::Scalar>>, SolverError>
where
    P: Stepped<Inequalities = NoInequalities>,
    P::Scalar: FiniteScalar + MetricScalar + DivisibleScalar + AccumulateScalar,
{
    let config = stepped(problem, config);
    solve_box(problem, x, workspace, &config, context)
}

fn solve_cached_stepped<P>(
    problem: &CacheableBoxProblem<P>,
    x: &mut DenseVector<f64>,
    workspace: &mut BoxWorkspace<f64>,
    config: &BoxConfig<f64>,
    context: &ClusterExecutionContext,
    options: &BoxCacheOptions<'_>,
) -> Result<ClusterRecord<BoxReport<f64>>, SolverError>
where
    P: Stepped<Scalar = f64, Inequalities = NoInequalities>,
{
    let config = stepped(problem, config);
    solve_box_cached(problem, x, workspace, &config, context, options)
}

// RFC 030: a randomized differential test against an exact reference.
//
// The reference is the closed form of the box-constrained separable quadratic,
// `xᵢ* = clamp(cᵢ, loᵢ, hiᵢ)` for any `wᵢ > 0`: no iteration in it, and
// independent of the weights, so it is not a re-expression of the kernel. Every
// fixture in this file uses a fixed dimension and mostly uniform bounds;
// randomized per-coordinate bounds at runtime-varying sizes are what expose a
// kernel that indexes them wrongly or mishandles a length.
#[test]
fn random_separable_quadratics_match_the_exact_box_minimiser() {
    // Deterministic LCG; no dependency.
    let mut state: u64 = 0x9E37_79B9_7F4A_7C15;
    let mut next = move || {
        state = state
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        ((state >> 11) as f64) / ((1u64 << 53) as f64)
    };

    const INSTANCES: usize = 400;
    for instance in 0..INSTANCES {
        // The dimension varies from 1 to 6: the kernel is not const-generic, so a
        // runtime-length defect is exactly what this buys.
        let n = 1 + (next() * 6.0) as usize;
        let weights: Vec<f64> = (0..n).map(|_| 0.2 + next() * 3.0).collect();
        let centers: Vec<f64> = (0..n).map(|_| next() * 8.0 - 4.0).collect();
        let lo: Vec<f64> = (0..n).map(|_| next() * -4.0).collect();
        let hi: Vec<f64> = lo.iter().map(|l| l + next() * 4.0).collect();
        let start: Vec<f64> = (0..n).map(|_| next() * 6.0 - 3.0).collect();
        // `alpha = 1 / max(w)` satisfies the convergence condition
        // `0 < alpha < 2 / max(w)`.
        let alpha = 1.0 / weights.iter().copied().fold(0.0_f64, f64::max);

        let problem = Quadratic {
            weights: weights.clone(),
            centers: centers.clone(),
            lo: dv(&lo),
            hi: dv(&hi),
            alpha,
        };
        let mut x = dv(&start);
        let mut ws = BoxWorkspace::new(n).unwrap();
        let record = solve_stepped(
            &problem,
            &mut x,
            &mut ws,
            &cfg(200_000, 1e-13),
            &ctx(ClusterValidationPolicy::ValidateAllInputs),
        )
        .unwrap();
        assert!(
            record.report().status().is_converged(),
            "instance {instance} (n = {n}): w {weights:?} c {centers:?} lo {lo:?} hi {hi:?}"
        );

        for i in 0..n {
            let xi = x.get(i).unwrap();
            let exact = centers[i].clamp(lo[i], hi[i]);
            let error = (xi - exact).abs();
            assert!(
                error <= 1e-6,
                "instance {instance} (n = {n}) coordinate {i}: kernel {xi}, exact {exact} \
                 (w {weights:?} c {centers:?} lo {lo:?} hi {hi:?})"
            );
            // Feasibility, not only proximity.
            assert!(
                lo[i] <= xi && xi <= hi[i],
                "instance {instance} (n = {n}) coordinate {i}: {xi} outside [{}, {}]",
                lo[i],
                hi[i]
            );
        }
    }
}

#[test]
fn converges_to_unconstrained_optimum() {
    let p = Quadratic {
        weights: vec![1.0, 1.0],
        centers: vec![3.0, -2.0],
        lo: dv(&[-10.0, -10.0]),
        hi: dv(&[10.0, 10.0]),
        alpha: 0.5,
    };
    let mut x = dv(&[0.0, 0.0]);
    let mut ws = BoxWorkspace::new(2).unwrap();
    let rec = solve_stepped(
        &p,
        &mut x,
        &mut ws,
        &cfg(1000, 1e-9),
        &ctx(ClusterValidationPolicy::ValidateAllInputs),
    )
    .unwrap();
    assert!(rec.report().status().is_converged());
    assert!((x.get(0).unwrap() - 3.0).abs() < 1e-6);
    assert!((x.get(1).unwrap() + 2.0).abs() < 1e-6);
    assert_eq!(rec.finite(), FiniteEvidence::Scanned);
    assert!(rec.checked_scope().contains(ValidationScope::FINITE));
}

#[test]
fn projects_to_bound_when_optimum_outside() {
    let p = Quadratic {
        weights: vec![1.0],
        centers: vec![100.0],
        lo: dv(&[-1.0]),
        hi: dv(&[5.0]),
        alpha: 0.5,
    };
    let mut x = dv(&[0.0]);
    let mut ws = BoxWorkspace::new(1).unwrap();
    let rec = solve_stepped(
        &p,
        &mut x,
        &mut ws,
        &cfg(1000, 1e-9),
        &ctx(ClusterValidationPolicy::ValidateAllInputs),
    )
    .unwrap();
    assert!(rec.report().status().is_converged());
    assert!((x.get(0).unwrap() - 5.0).abs() < 1e-6);
}

#[test]
fn not_converged_at_cap_is_solved_status() {
    let p = Quadratic {
        weights: vec![1.0],
        centers: vec![1000.0],
        lo: dv(&[-1.0e6]),
        hi: dv(&[1.0e6]),
        alpha: 0.001,
    };
    let mut x = dv(&[0.0]);
    let mut ws = BoxWorkspace::new(1).unwrap();
    let rec = solve_stepped(
        &p,
        &mut x,
        &mut ws,
        &cfg(2, 1e-12),
        &ctx(ClusterValidationPolicy::ValidateAllInputs),
    )
    .unwrap();
    assert!(!rec.report().status().is_converged());
    assert_eq!(rec.report().iterations_executed(), 2);
}

#[test]
fn first_step_convergence_counts_one() {
    let p = Quadratic {
        weights: vec![1.0],
        centers: vec![2.0],
        lo: dv(&[-10.0]),
        hi: dv(&[10.0]),
        alpha: 0.5,
    };
    let mut x = dv(&[2.0]); // already at optimum
    let mut ws = BoxWorkspace::new(1).unwrap();
    let rec = solve_stepped(
        &p,
        &mut x,
        &mut ws,
        &cfg(1, 1e-9),
        &ctx(ClusterValidationPolicy::ValidateAllInputs),
    )
    .unwrap();
    assert!(rec.report().status().is_converged());
    assert_eq!(rec.report().iterations_executed(), 1); // converged_early(1), not at_cap
}

struct NanGradient {
    lo: DenseVector<f64>,
    hi: DenseVector<f64>,
}
impl Objective for NanGradient {
    type Scalar = f64;
    fn variables(&self) -> usize {
        1
    }
    fn gradient_into(&self, _x: &[f64], grad: &mut [f64]) -> Result<(), SolverError> {
        grad.fill(f64::NAN);
        Ok(())
    }
}

impl BoxBounds for NanGradient {
    type Inequalities = NoInequalities;
    fn lower_bounds(&self) -> &[f64] {
        self.lo.as_slice()
    }
    fn upper_bounds(&self) -> &[f64] {
        self.hi.as_slice()
    }
}

impl Stepped for NanGradient {
    fn step(&self) -> f64 {
        0.5
    }
}

#[test]
fn nan_gradient_maps_to_numerical_domain_even_under_trust() {
    let p = NanGradient {
        lo: dv(&[-1.0]),
        hi: dv(&[1.0]),
    };
    let mut x = dv(&[0.0]);
    let mut ws = BoxWorkspace::new(1).unwrap();
    let err = solve_stepped(
        &p,
        &mut x,
        &mut ws,
        &cfg(10, 1e-9),
        &ctx(ClusterValidationPolicy::ValidateAllInputs),
    )
    .unwrap_err();
    assert!(matches!(err, SolverError::NumericalDomain));

    let trust = TrustedByCaller::caller_assertion(ValidationScope::ALL, TrustToken::new(1), None);
    let mut x2 = dv(&[0.0]);
    let mut ws2 = BoxWorkspace::new(1).unwrap();
    let err2 = solve_stepped(
        &p,
        &mut x2,
        &mut ws2,
        &cfg(10, 1e-9),
        &ctx(ClusterValidationPolicy::TrustedByCaller(trust)),
    )
    .unwrap_err();
    assert!(matches!(err2, SolverError::NumericalDomain));
}

#[test]
fn lo_greater_than_hi_is_invalid_input() {
    let p = Quadratic {
        weights: vec![1.0],
        centers: vec![0.0],
        lo: dv(&[5.0]),
        hi: dv(&[-5.0]),
        alpha: 0.5,
    };
    let mut x = dv(&[0.0]);
    let mut ws = BoxWorkspace::new(1).unwrap();
    let err = solve_stepped(
        &p,
        &mut x,
        &mut ws,
        &cfg(10, 1e-9),
        &ctx(ClusterValidationPolicy::ValidateAllInputs),
    )
    .unwrap_err();
    assert_eq!(
        err,
        SolverError::InvalidInput(
            InputFault::new(Input::LowerBound, Fault::LowerAboveUpper).at_element(0)
        )
    );
}

#[test]
fn dimension_mismatch_is_reported() {
    let p = Quadratic {
        weights: vec![1.0, 1.0],
        centers: vec![0.0, 0.0],
        lo: dv(&[-1.0, -1.0]),
        hi: dv(&[1.0, 1.0]),
        alpha: 0.5,
    };
    let mut x = dv(&[0.0]); // dim 1 vs problem dim 2
    let mut ws = BoxWorkspace::new(2).unwrap();
    let err = solve_stepped(
        &p,
        &mut x,
        &mut ws,
        &cfg(10, 1e-9),
        &ctx(ClusterValidationPolicy::ValidateAllInputs),
    )
    .unwrap_err();
    assert_eq!(
        err,
        SolverError::DimensionMismatch {
            input: Input::Start,
            extent: Extent::Length,
            expected: 2,
            actual: 1,
        }
    );
}

#[test]
fn cancellation_before_loop_returns_cancelled() {
    let cancel = ClusterCancellationToken::new();
    cancel.cancel();
    let context =
        ClusterExecutionContext::new(cancel, 0, ClusterValidationPolicy::ValidateAllInputs);
    let p = Quadratic {
        weights: vec![1.0],
        centers: vec![1.0],
        lo: dv(&[-1.0]),
        hi: dv(&[1.0]),
        alpha: 0.5,
    };
    let mut x = dv(&[0.0]);
    let mut ws = BoxWorkspace::new(1).unwrap();
    let err = solve_stepped(&p, &mut x, &mut ws, &cfg(10, 1e-9), &context).unwrap_err();
    assert!(matches!(err, SolverError::Cancelled));
}

#[test]
fn trusted_finite_records_trusted_evidence() {
    let p = Quadratic {
        weights: vec![1.0],
        centers: vec![2.0],
        lo: dv(&[-10.0]),
        hi: dv(&[10.0]),
        alpha: 0.5,
    };
    let trust =
        TrustedByCaller::caller_assertion(ValidationScope::ALL, TrustToken::new(7), Some("t"));
    let mut x = dv(&[0.0]);
    let mut ws = BoxWorkspace::new(1).unwrap();
    let rec = solve_stepped(
        &p,
        &mut x,
        &mut ws,
        &cfg(1000, 1e-9),
        &ctx(ClusterValidationPolicy::TrustedByCaller(trust)),
    )
    .unwrap();
    assert!(matches!(rec.finite(), FiniteEvidence::Trusted(_)));
    // FINITE was trusted away, not scanned: checked_scope must not claim it.
    assert!(!rec.checked_scope().contains(ValidationScope::FINITE));
}

/// RFC 080 G10: trust skips the scan of the current iterate too. A `NaN` in it
/// is then found by the loop, under another error.
#[test]
fn trust_skips_the_scan_of_the_current_iterate() {
    let p = Quadratic {
        weights: vec![1.0],
        centers: vec![2.0],
        lo: dv(&[-10.0]),
        hi: dv(&[10.0]),
        alpha: 0.5,
    };
    let trust =
        TrustedByCaller::caller_assertion(ValidationScope::FINITE, TrustToken::new(80), None);
    let solve = |policy| {
        let mut x = dv(&[f64::NAN]);
        let mut workspace = BoxWorkspace::new(1)?;
        solve_stepped(&p, &mut x, &mut workspace, &cfg(1000, 1e-9), &ctx(policy)).map(|_| ())
    };
    assert_eq!(
        solve(ClusterValidationPolicy::ValidateAllInputs),
        Err(SolverError::NonFiniteInput(
            InputFault::new(Input::Start, Fault::NotFinite).at_element(0)
        ))
    );
    assert_eq!(
        solve(ClusterValidationPolicy::TrustedByCaller(trust)),
        Err(SolverError::NumericalDomain)
    );
}

fn cache_evidence(scope: ValidationScope) -> CachedValidationEvidence {
    CachedValidationEvidence {
        model_checked_scope: scope,
        finite: FiniteEvidence::Scanned,
    }
}

fn cacheable_quadratic() -> CacheableBoxProblem<Quadratic> {
    CacheableBoxProblem::new(Quadratic {
        weights: vec![1.0],
        centers: vec![1.0],
        lo: dv(&[-10.0]),
        hi: dv(&[10.0]),
        alpha: 0.5,
    })
    .unwrap()
}

#[test]
fn cached_matching_evidence_solves_like_validate_all_inputs() {
    let p = cacheable_quadratic();
    let mut cache = ValidationEvidenceCache::new();
    cache
        .insert(p.evidence_key(), cache_evidence(ValidationScope::FINITE))
        .unwrap();

    let mut x = dv(&[0.0]);
    let mut ws = BoxWorkspace::new(1).unwrap();
    let rec = solve_cached_stepped(
        &p,
        &mut x,
        &mut ws,
        &cfg(1000, 1e-9),
        &ctx(ClusterValidationPolicy::RespectBackendValidationState),
        &BoxCacheOptions {
            provided_evidence: None,
            cache: Some(&cache),
        },
    )
    .unwrap();
    assert!(rec.report().status().is_converged());
    assert!(rec.checked_scope().contains(ValidationScope::FINITE));
    assert_eq!(rec.finite(), FiniteEvidence::Cached);
    assert!((x.get(0).unwrap() - 1.0).abs() < 1e-6);
}

#[test]
fn cached_miss_scans_and_succeeds() {
    let p = cacheable_quadratic();
    let cache = ValidationEvidenceCache::new();
    let mut x = dv(&[0.0]);
    let mut ws = BoxWorkspace::new(1).unwrap();
    let rec = solve_cached_stepped(
        &p,
        &mut x,
        &mut ws,
        &cfg(1000, 1e-9),
        &ctx(ClusterValidationPolicy::RespectBackendValidationState),
        &BoxCacheOptions {
            provided_evidence: None,
            cache: Some(&cache),
        },
    )
    .unwrap();
    assert!(rec.report().status().is_converged());
}

#[test]
fn cache_miss_does_not_skip_non_finite_bounds_scan() {
    let p = CacheableBoxProblem::new(Quadratic {
        weights: vec![1.0],
        centers: vec![1.0],
        lo: dv(&[-10.0]),
        hi: dv(&[f64::NAN]),
        alpha: 0.5,
    })
    .unwrap();
    let cache = ValidationEvidenceCache::new();
    let mut x = dv(&[0.0]);
    let mut ws = BoxWorkspace::new(1).unwrap();
    let err = solve_cached_stepped(
        &p,
        &mut x,
        &mut ws,
        &cfg(10, 1e-9),
        &ctx(ClusterValidationPolicy::RespectBackendValidationState),
        &BoxCacheOptions {
            provided_evidence: None,
            cache: Some(&cache),
        },
    )
    .unwrap_err();
    assert_eq!(
        err,
        SolverError::NonFiniteInput(
            InputFault::new(Input::UpperBound, Fault::NotFinite).at_element(0)
        )
    );
}

#[test]
fn insufficient_scope_scans_missing_model_scope_and_succeeds() {
    let p = cacheable_quadratic();
    let provided = ProvidedValidationEvidence {
        key: p.evidence_key(),
        evidence: cache_evidence(ValidationScope::EMPTY),
    };
    let mut x = dv(&[0.0]);
    let mut ws = BoxWorkspace::new(1).unwrap();
    let rec = solve_cached_stepped(
        &p,
        &mut x,
        &mut ws,
        &cfg(1000, 1e-9),
        &ctx(ClusterValidationPolicy::RespectBackendValidationState),
        &BoxCacheOptions {
            provided_evidence: Some(&provided),
            cache: None,
        },
    )
    .unwrap();
    assert!(rec.report().status().is_converged());
}

#[test]
fn insufficient_scope_does_not_skip_non_finite_bounds_scan() {
    let p = CacheableBoxProblem::new(Quadratic {
        weights: vec![1.0],
        centers: vec![1.0],
        lo: dv(&[-10.0]),
        hi: dv(&[f64::NAN]),
        alpha: 0.5,
    })
    .unwrap();
    let provided = ProvidedValidationEvidence {
        key: p.evidence_key(),
        evidence: cache_evidence(ValidationScope::EMPTY),
    };
    let mut x = dv(&[0.0]);
    let mut ws = BoxWorkspace::new(1).unwrap();
    let err = solve_cached_stepped(
        &p,
        &mut x,
        &mut ws,
        &cfg(10, 1e-9),
        &ctx(ClusterValidationPolicy::RespectBackendValidationState),
        &BoxCacheOptions {
            provided_evidence: Some(&provided),
            cache: None,
        },
    )
    .unwrap_err();
    assert_eq!(
        err,
        SolverError::NonFiniteInput(
            InputFault::new(Input::UpperBound, Fault::NotFinite).at_element(0)
        )
    );
}

#[test]
fn provided_wrong_identity_or_stale_epoch_is_invalid_input() {
    let p = cacheable_quadratic();
    let wrong_identity = ProvidedValidationEvidence {
        key: ValidationEvidenceKey {
            model_identity: ModelIdentity::NON_CACHEABLE,
            ..p.evidence_key()
        },
        evidence: cache_evidence(ValidationScope::FINITE),
    };
    let mut x = dv(&[0.0]);
    let mut ws = BoxWorkspace::new(1).unwrap();
    let err = solve_cached_stepped(
        &p,
        &mut x,
        &mut ws,
        &cfg(10, 1e-9),
        &ctx(ClusterValidationPolicy::RespectBackendValidationState),
        &BoxCacheOptions {
            provided_evidence: Some(&wrong_identity),
            cache: None,
        },
    )
    .unwrap_err();
    assert_eq!(
        err,
        SolverError::InvalidInput(InputFault::new(
            Input::ValidationEvidence,
            Fault::EvidenceMismatch
        ))
    );

    let mut p_stale = cacheable_quadratic();
    let old_key = p_stale.evidence_key();
    p_stale.mutate(|_| Ok(())).unwrap();
    let stale_epoch = ProvidedValidationEvidence {
        key: old_key,
        evidence: cache_evidence(ValidationScope::FINITE),
    };
    let mut x2 = dv(&[0.0]);
    let mut ws2 = BoxWorkspace::new(1).unwrap();
    let err2 = solve_cached_stepped(
        &p_stale,
        &mut x2,
        &mut ws2,
        &cfg(10, 1e-9),
        &ctx(ClusterValidationPolicy::RespectBackendValidationState),
        &BoxCacheOptions {
            provided_evidence: Some(&stale_epoch),
            cache: None,
        },
    )
    .unwrap_err();
    assert_eq!(
        err2,
        SolverError::InvalidInput(InputFault::new(
            Input::ValidationEvidence,
            Fault::EvidenceMismatch
        ))
    );
}

#[test]
fn cached_evidence_does_not_skip_current_iterate_scan() {
    let p = cacheable_quadratic();
    let provided = ProvidedValidationEvidence {
        key: p.evidence_key(),
        evidence: cache_evidence(ValidationScope::FINITE),
    };
    let mut x = dv(&[f64::NAN]);
    let mut ws = BoxWorkspace::new(1).unwrap();
    let err = solve_cached_stepped(
        &p,
        &mut x,
        &mut ws,
        &cfg(10, 1e-9),
        &ctx(ClusterValidationPolicy::RespectBackendValidationState),
        &BoxCacheOptions {
            provided_evidence: Some(&provided),
            cache: None,
        },
    )
    .unwrap_err();
    assert_eq!(
        err,
        SolverError::NonFiniteInput(InputFault::new(Input::Start, Fault::NotFinite).at_element(0))
    );
}

#[test]
fn cached_evidence_does_not_suppress_hot_loop_numerical_domain() {
    let p = CacheableBoxProblem::new(NanGradient {
        lo: dv(&[-1.0]),
        hi: dv(&[1.0]),
    })
    .unwrap();
    let provided = ProvidedValidationEvidence {
        key: p.evidence_key(),
        evidence: cache_evidence(ValidationScope::FINITE),
    };
    let mut x = dv(&[0.0]);
    let mut ws = BoxWorkspace::new(1).unwrap();
    let err = solve_cached_stepped(
        &p,
        &mut x,
        &mut ws,
        &cfg(10, 1e-9),
        &ctx(ClusterValidationPolicy::RespectBackendValidationState),
        &BoxCacheOptions {
            provided_evidence: Some(&provided),
            cache: None,
        },
    )
    .unwrap_err();
    assert!(matches!(err, SolverError::NumericalDomain));
}

mod after_error;
mod cached_policy;
mod error_mapping;
mod fixed_point;
mod mismatch;
mod orchestration;
mod tolerance;

/// The carrier of a cached solve passes the objective's steps on (RFC 081 §6).
#[test]
fn a_cached_solve_takes_a_step_per_variable() {
    let problem = cacheable_quadratic();
    let mut x = dv(&[0.0]);
    let mut workspace = BoxWorkspace::new(1).unwrap();
    let mut config = BoxConfig::new(Step::PerVariable, 1e-9);
    config.max_iterations = 2;
    let context = ClusterExecutionContext::new(
        ClusterCancellationToken::new(),
        0,
        ClusterValidationPolicy::ValidateAllInputs,
    );
    let options = BoxCacheOptions::default();
    let record = solve_box_cached(
        &problem,
        &mut x,
        &mut workspace,
        &config,
        &context,
        &options,
    );
    let status = record.unwrap().report().status();
    assert_eq!(status, loeres::SolveStatus::Converged);
    assert_eq!(x.as_slice(), [1.0]);
}
