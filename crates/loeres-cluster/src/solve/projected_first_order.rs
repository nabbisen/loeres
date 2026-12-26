//! RFC 016 — the first std-side projected first-order kernel: the typed solve
//! entrypoint and the thin `ClusterJob` adapter.
//!
//! Aligned with RFC 006 semantics over dynamic `DenseVector` storage. The typed
//! entrypoint mutates the iterate in place and returns a
//! [`ProjectedFirstOrderSolveRecord`]; the adapter is a `&self`-safe template
//! that allocates a local iterate and workspace per run (F1). Validation runs
//! here (the first real `ValidateAllInputs` scan path) while
//! `ClusterValidationPolicy::resolve` stays pure.

use loeres::validation::ValidationScope;
use loeres::{
    AccumulateScalar, ContiguousVectorAccess, ContiguousVectorAccessMut, Extent, Fault,
    FiniteScalar, Input, InputFault, MetricScalar, Narrowed, SolveReport, SolverError,
    VectorAccess,
};
use loeres_backend_std::DenseVector;

use crate::batch::{BatchItemOutcome, ClusterSolution};
use crate::fault::{bad_size, invalid, named, non_finite, require_size};
use crate::model::{
    ClusterProjectedFirstOrderProblem, ClusterProjectedFirstOrderWorkspace,
    ProjectedFirstOrderConfig, ProjectedFirstOrderFiniteEvidence, ProjectedFirstOrderSolveRecord,
};
use crate::runtime::ClusterValidationPolicy;
use crate::solve::{ClusterExecutionContext, ClusterJob};
use crate::validation_cache::{
    CacheableProjectedFirstOrderProblem, ProvidedValidationEvidence, ValidationEvidenceCache,
    ValidationEvidenceLookup,
};

/// One coordinate of the step: `clamp(xi − α·gi, loi, hii)`. A non-finite
/// gradient, bound or result is [`SolverError::NumericalDomain`] (F4/C3) —
/// never `Solved` over NaN/Inf, even under `TrustedByCaller`.
///
/// Over a bounded scalar a step past the range is also past the bound on that
/// side, so the bound is its exact projection (RFC 077 §4.2).
fn project_one<S>(xi: S, gi: S, loi: S, hii: S, alpha: S) -> Result<S, SolverError>
where
    S: FiniteScalar + MetricScalar + AccumulateScalar,
{
    if !gi.is_finite() || !loi.is_finite() || !hii.is_finite() {
        return Err(SolverError::NumericalDomain);
    }
    let projected = match S::narrow(S::wide_sub_product(xi.widen(), alpha, gi)) {
        Narrowed::Within(step) => step.clamp(loi, hii),
        Narrowed::Above => hii,
        Narrowed::Below => loi,
    };
    if !projected.is_finite() {
        return Err(SolverError::NumericalDomain);
    }
    Ok(projected)
}

/// One projected gradient step over the whole iterate, returning the largest
/// per-coordinate change `max_i |x_next[i] - x[i]|` (D8).
///
/// There is no buffer to restore `x` from, so a first pass checks every value
/// the step will use before the second writes any coordinate: after an error
/// `x` is as it was (RFC 078 §3.5). The change is a saturating subtraction,
/// which can only overstate it.
fn projected_step_dyn<S>(
    x: &mut DenseVector<S>,
    grad: &DenseVector<S>,
    lo: &DenseVector<S>,
    hi: &DenseVector<S>,
    alpha: S,
    n: usize,
) -> Result<S, SolverError>
where
    S: FiniteScalar + MetricScalar + AccumulateScalar,
{
    let grad_s = grad
        .as_contiguous()
        .ok_or(SolverError::InternalInvariantViolation)?;
    let lo_s = lo
        .as_contiguous()
        .ok_or(SolverError::InternalInvariantViolation)?;
    let hi_s = hi
        .as_contiguous()
        .ok_or(SolverError::InternalInvariantViolation)?;
    let x_s = x
        .as_contiguous_mut()
        .ok_or(SolverError::InternalInvariantViolation)?;
    if grad_s.len() != n || lo_s.len() != n || hi_s.len() != n || x_s.len() != n {
        return Err(SolverError::InternalInvariantViolation);
    }

    for (((&xi, &gi), &loi), &hii) in x_s.iter().zip(grad_s).zip(lo_s).zip(hi_s) {
        project_one(xi, gi, loi, hii, alpha)?;
    }
    let mut max_change = S::zero();
    for (((xi, &gi), &loi), &hii) in x_s.iter_mut().zip(grad_s).zip(lo_s).zip(hi_s) {
        let projected = project_one(*xi, gi, loi, hii, alpha)?;
        let change = projected.sub(*xi).abs();
        *xi = projected;
        max_change = max_change.max(change);
    }
    Ok(max_change)
}

#[derive(Copy, Clone, Debug, Default)]
struct ModelFiniteCache {
    available: bool,
}

/// Options for the RFC 015 cached projected-first-order entrypoint.
#[derive(Copy, Clone, Debug, Default)]
pub struct ProjectedFirstOrderSolveOptions<'a> {
    /// Caller-provided model-owned evidence for this solve.
    pub provided_evidence: Option<&'a ProvidedValidationEvidence>,
    /// Optional reusable cache. A miss is not an error.
    pub cache: Option<&'a ValidationEvidenceCache>,
}

fn model_finite_cache_from_options(
    lookup: ValidationEvidenceLookup,
    options: &ProjectedFirstOrderSolveOptions<'_>,
) -> Result<ModelFiniteCache, SolverError> {
    if let Some(provided) = options.provided_evidence {
        if provided.key != lookup.key {
            return Err(invalid(Input::ValidationEvidence, Fault::EvidenceMismatch));
        }
        provided.evidence.validate_cacheable(&provided.key)?;
        return Ok(ModelFiniteCache {
            available: provided
                .evidence
                .model_checked_scope
                .contains(lookup.required_model_scope),
        });
    }

    Ok(ModelFiniteCache {
        available: options.cache.and_then(|cache| cache.get(&lookup)).is_some(),
    })
}

fn solve_projected_first_order_dyn_inner<P, S>(
    problem: &P,
    x: &mut DenseVector<S>,
    workspace: &mut ClusterProjectedFirstOrderWorkspace<S>,
    config: &ProjectedFirstOrderConfig<S>,
    ctx: &ClusterExecutionContext,
    model_finite_cache: ModelFiniteCache,
) -> Result<ProjectedFirstOrderSolveRecord, SolverError>
where
    P: ClusterProjectedFirstOrderProblem<S>,
    S: FiniteScalar + MetricScalar + AccumulateScalar,
{
    // D7: cheap cancellation exit before any scan.
    if ctx.is_cancelled() {
        return Err(SolverError::Cancelled);
    }

    // D6: numeric config.
    config.validate()?;
    workspace.reset_for_entry();

    // (a) Structural checks — always run, never skippable (F3/F6).
    let n = problem.dimension();
    if n == 0 {
        return Err(bad_size(Input::Variables, Fault::NotPositive));
    }
    {
        let (lo, hi) = problem.bounds();
        require_size(Input::Start, Extent::Length, n, x.len())?;
        require_size(
            Input::Workspace,
            Extent::Variables,
            n,
            workspace.dimension(),
        )?;
        require_size(Input::LowerBound, Extent::Length, n, lo.len())?;
        require_size(Input::UpperBound, Extent::Length, n, hi.len())?;
    }
    let alpha = problem.step_scale();
    if !alpha.is_finite() {
        return Err(SolverError::NonFiniteInput(non_finite(Input::Step)));
    }
    if alpha <= S::zero() {
        return Err(invalid(Input::Step, Fault::NotPositive));
    }

    // (b) Finite-value scans — policy-governed (C2: step_scale is structural above).
    let finite_evidence = match ctx.validation_policy() {
        ClusterValidationPolicy::TrustedByCaller(t)
            if t.scope.contains(ValidationScope::FINITE) =>
        {
            ProjectedFirstOrderFiniteEvidence::Trusted(t)
        }
        // RFC 078 §3.6: only under this policy does a matching RFC 015 hit stand
        // for the model-owned scans. Current x is still scanned below.
        ClusterValidationPolicy::RespectBackendValidationState if model_finite_cache.available => {
            ProjectedFirstOrderFiniteEvidence::Cached
        }
        _ => ProjectedFirstOrderFiniteEvidence::Scanned,
    };
    let finite_trusted = matches!(
        finite_evidence,
        ProjectedFirstOrderFiniteEvidence::Trusted(_)
    );
    {
        let (lo, hi) = problem.bounds();
        if !finite_trusted {
            if finite_evidence != ProjectedFirstOrderFiniteEvidence::Cached {
                lo.validate_finite()
                    .map_err(|e| named(e, Input::LowerBound))?;
                hi.validate_finite()
                    .map_err(|e| named(e, Input::UpperBound))?;
            }
            x.validate_finite().map_err(|e| named(e, Input::Start))?;
        }
        // Structural ordering: classify only finite lo > hi as InvalidInput (C3).
        // Non-finite bounds were caught above under scanning policies; under
        // trust/cache they propagate to the hot-loop candidate check (NumericalDomain).
        for i in 0..n {
            let l = lo.get(i)?;
            let h = hi.get(i)?;
            if l.is_finite() && h.is_finite() && l > h {
                let fault =
                    InputFault::new(Input::LowerBound, Fault::LowerAboveUpper).at_element(i);
                return Err(SolverError::InvalidInput(fault));
            }
        }
    }

    // Problem-specific hook (F3), after the universal checks.
    problem.validate_boundary()?;

    // checked_scope: PROBLEM_CONFIG always (universal checks ran); FINITE only
    // when finite responsibility was discharged by scans or cached evidence. The
    // finite-discharge mode is in finite_evidence.
    let checked_scope = if finite_trusted {
        ValidationScope::PROBLEM_CONFIG
    } else {
        ValidationScope::PROBLEM_CONFIG.union(ValidationScope::FINITE)
    };

    // Iteration (C4 single-scratch in-place; C5 counting mirrors RFC 006).
    let mut executed: u32 = 0;
    while executed < config.max_iterations {
        let poll = ctx.poll_interval();
        if (poll == 0 || executed % poll == 0) && ctx.is_cancelled() {
            return Err(SolverError::Cancelled);
        }
        problem.gradient_at(x, workspace.gradient_mut())?;
        let change = {
            let (lo, hi) = problem.bounds();
            projected_step_dyn(x, workspace.gradient(), lo, hi, alpha, n)?
        };
        executed += 1;
        if change.lte_tolerance(config.tolerance) {
            return Ok(ProjectedFirstOrderSolveRecord {
                report: SolveReport::converged_early(executed),
                checked_scope,
                finite: finite_evidence,
            });
        }
    }
    Ok(ProjectedFirstOrderSolveRecord {
        report: SolveReport::not_converged_cap(config.max_iterations),
        checked_scope,
        finite: finite_evidence,
    })
}

/// Solve a dynamic box/bound-constrained projected first-order problem.
///
/// `x` is the in/out iterate; `workspace` supplies reusable gradient scratch.
/// Converged and not-converged both return `Ok` (the status/error split);
/// fail-safe failures return `Err`. Cancellation returns
/// [`SolverError::Cancelled`], which the RFC 008 executor normalizes to
/// `Cancelled`.
///
/// After any error, cancellation included, `x` holds the last completed
/// iterate, or the initial guess (RFC 078 §3.5).
///
/// # Errors
/// Structural/validation failures and in-loop numerical-domain failures per the
/// RFC 016 §3.7 error mapping.
pub fn solve_projected_first_order_dyn<P, S>(
    problem: &P,
    x: &mut DenseVector<S>,
    workspace: &mut ClusterProjectedFirstOrderWorkspace<S>,
    config: &ProjectedFirstOrderConfig<S>,
    ctx: &ClusterExecutionContext,
) -> Result<ProjectedFirstOrderSolveRecord, SolverError>
where
    P: ClusterProjectedFirstOrderProblem<S>,
    S: FiniteScalar + MetricScalar + AccumulateScalar,
{
    solve_projected_first_order_dyn_inner(
        problem,
        x,
        workspace,
        config,
        ctx,
        ModelFiniteCache::default(),
    )
}

/// Solve a cacheable `f64` projected first-order problem with RFC 015
/// model-owned validation evidence.
///
/// The carrier is required so the lookup key is derived from the current model
/// identity and mutation epoch. Unwrapped problems continue to use
/// [`solve_projected_first_order_dyn`] and cannot consume cached evidence.
///
/// Evidence stands for a scan only under
/// [`ClusterValidationPolicy::RespectBackendValidationState`] (RFC 078 §3.6);
/// the record then says [`ProjectedFirstOrderFiniteEvidence::Cached`]. Evidence
/// is what the caller recorded, which Loeres does not verify. Under the other
/// policies the model is scanned whatever evidence is given. Evidence for
/// another model or epoch is [`SolverError::InvalidInput`] under every policy.
///
/// # Errors
/// As [`solve_projected_first_order_dyn`], plus [`SolverError::InvalidInput`]
/// for caller-provided stale/wrong evidence.
pub fn solve_projected_first_order_dyn_cached<P>(
    problem: &CacheableProjectedFirstOrderProblem<P>,
    x: &mut DenseVector<f64>,
    workspace: &mut ClusterProjectedFirstOrderWorkspace<f64>,
    config: &ProjectedFirstOrderConfig<f64>,
    ctx: &ClusterExecutionContext,
    options: &ProjectedFirstOrderSolveOptions<'_>,
) -> Result<ProjectedFirstOrderSolveRecord, SolverError>
where
    P: ClusterProjectedFirstOrderProblem<f64>,
{
    let model_cache = if problem.is_cacheable() {
        model_finite_cache_from_options(problem.projected_first_order_lookup(), options)?
    } else if options.provided_evidence.is_some() {
        return Err(invalid(Input::ValidationEvidence, Fault::EvidenceMismatch));
    } else {
        ModelFiniteCache::default()
    };
    solve_projected_first_order_dyn_inner(problem, x, workspace, config, ctx, model_cache)
}

/// A `&self`-safe template adapter erasing a projected first-order solve into a
/// [`ClusterJob`] (F1). Holds only immutable inputs; each `run_boxed` allocates a
/// local iterate clone and a local workspace once, before the loop — no shared
/// mutable state, no per-iteration allocation.
pub struct ClusterProjectedFirstOrderJob<P, S> {
    problem: P,
    initial: DenseVector<S>,
    config: ProjectedFirstOrderConfig<S>,
}

impl<P, S> ClusterProjectedFirstOrderJob<P, S> {
    /// Build a job from the problem, a starting iterate, and the numeric config.
    pub fn new(problem: P, initial: DenseVector<S>, config: ProjectedFirstOrderConfig<S>) -> Self {
        Self {
            problem,
            initial,
            config,
        }
    }
}

impl<P, S> ClusterJob<S> for ClusterProjectedFirstOrderJob<P, S>
where
    P: ClusterProjectedFirstOrderProblem<S> + Send + Sync + 'static,
    S: FiniteScalar + MetricScalar + AccumulateScalar + Send + Sync + 'static,
{
    fn run_boxed(&self, ctx: &ClusterExecutionContext) -> BatchItemOutcome<S> {
        let mut x = self.initial.clone();
        let mut workspace = match ClusterProjectedFirstOrderWorkspace::new(self.problem.dimension())
        {
            Ok(w) => w,
            Err(error) => return BatchItemOutcome::Failed { error },
        };
        match solve_projected_first_order_dyn(
            &self.problem,
            &mut x,
            &mut workspace,
            &self.config,
            ctx,
        ) {
            Ok(record) => BatchItemOutcome::Solved {
                solution: ClusterSolution::DenseVector(x),
                report: record.report,
                // The box kernel has no polyhedron at all, ever — not merely
                // one with zero rows for this instance — so there is nothing
                // a constrained job would have computed (RFC 042 §2.1).
                constrained: None,
            },
            // Ride the RFC 008 F9 normalization (Failed { Cancelled } -> Cancelled).
            Err(SolverError::Cancelled) => BatchItemOutcome::Failed {
                error: SolverError::Cancelled,
            },
            Err(error) => BatchItemOutcome::Failed { error },
        }
    }
}

#[cfg(test)]
mod tests;
