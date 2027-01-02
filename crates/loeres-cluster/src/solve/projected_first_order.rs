//! RFC 016 — the first std-side projected first-order kernel: the typed solve
//! entrypoint and the thin `ClusterJob` adapter.
//!
//! Aligned with RFC 006 semantics over dynamic `DenseVector` storage. The typed
//! entrypoint mutates the iterate in place and returns a
//! [`ClusterRecord`]; the adapter is a `&self`-safe template
//! that allocates a local iterate and workspace per run (F1). Validation runs
//! here (the first real `ValidateAllInputs` scan path) while
//! `ClusterValidationPolicy::resolve` stays pure.

use loeres::validation::ValidationScope;
use loeres::{
    AccumulateScalar, BaseScalar, BoxBounds, BoxConfig, BoxOnly, BoxReport, DivisibleScalar,
    Extent, Fault, FiniteScalar, Input, InputFault, MatrixView, MetricScalar, Narrowed,
    SolveReport, SolverError,
};
use loeres_backend_std::DenseVector;

use crate::batch::{BatchItemOutcome, ClusterSolution, ItemReport};
use crate::convexity::{NEEDS_SCRATCH, check_in_full};
use crate::fault::{bad_size, invalid, require_size, scan_slice};
use crate::model::{BoxWorkspace, ClusterRecord, FiniteEvidence};
use crate::runtime::ClusterValidationPolicy;
use crate::solve::meter::{Halt, Limit, Meter};
use crate::solve::steps::{Stride, per_variable};
use crate::solve::stopping::{Judge, Rows};
use crate::solve::{ClusterExecutionContext, ClusterJob, checked_before_sizing, uniform_step};
use crate::validation_cache::{
    CacheableBoxProblem, CachedValidationEvidence, ProvidedValidationEvidence,
    ValidationEvidenceCache, ValidationEvidenceLookup,
};

/// One coordinate of the step: `clamp(xi − α·gi, loi, hii)`. A non-finite
/// gradient, bound or result is [`SolverError::NumericalDomain`] (F4/C3) —
/// never `Finished` over NaN/Inf, even under `TrustedByCaller`.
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
    x: &mut [S],
    grad: &[S],
    lo: &[S],
    hi: &[S],
    stride: Stride<'_, S>,
    n: usize,
) -> Result<S, SolverError>
where
    S: FiniteScalar + MetricScalar + AccumulateScalar,
{
    if grad.len() != n || lo.len() != n || hi.len() != n || x.len() != n {
        return Err(SolverError::InternalInvariantViolation);
    }

    for (j, (((&xi, &gi), &loi), &hii)) in x.iter().zip(grad).zip(lo).zip(hi).enumerate() {
        project_one(xi, gi, loi, hii, stride.at(j)?)?;
    }
    let mut max_change = S::zero();
    for (j, (((xi, &gi), &loi), &hii)) in x.iter_mut().zip(grad).zip(lo).zip(hi).enumerate() {
        let projected = project_one(*xi, gi, loi, hii, stride.at(j)?)?;
        let change = projected.sub(*xi).abs();
        *xi = projected;
        max_change = max_change.max(change);
    }
    Ok(max_change)
}

#[derive(Copy, Clone, Debug)]
struct ModelFiniteCache {
    available: bool,
    /// What the accepted evidence says was checked, of the two checks a caller
    /// can vouch for.
    covers: ValidationScope,
}

impl ModelFiniteCache {
    /// No evidence accepted.
    const NONE: Self = Self {
        available: false,
        covers: ValidationScope::EMPTY,
    };
}

/// Options for the RFC 015 cached projected-first-order entrypoint.
#[derive(Copy, Clone, Debug, Default)]
pub struct BoxCacheOptions<'a> {
    /// Caller-provided model-owned evidence for this solve.
    pub provided_evidence: Option<&'a ProvidedValidationEvidence>,
    /// Optional reusable cache. A miss is not an error.
    pub cache: Option<&'a ValidationEvidenceCache>,
}

fn model_finite_cache_from_options(
    lookup: ValidationEvidenceLookup,
    options: &BoxCacheOptions<'_>,
) -> Result<ModelFiniteCache, SolverError> {
    if let Some(provided) = options.provided_evidence {
        if provided.key != lookup.key {
            return Err(invalid(Input::ValidationEvidence, Fault::EvidenceMismatch));
        }
        provided.evidence.validate_cacheable(&provided.key)?;
        return Ok(model_finite_cache(Some(provided.evidence), &lookup));
    }

    let cached = options.cache.and_then(|cache| cache.get(&lookup));
    Ok(model_finite_cache(cached, &lookup))
}

/// `evidence` as this solve accepts it: not at all unless it covers what the
/// lookup requires.
fn model_finite_cache(
    evidence: Option<CachedValidationEvidence>,
    lookup: &ValidationEvidenceLookup,
) -> ModelFiniteCache {
    match evidence {
        Some(evidence)
            if evidence
                .model_checked_scope
                .contains(lookup.required_model_scope) =>
        {
            ModelFiniteCache {
                available: true,
                covers: evidence.model_checked_scope.intersect(NEEDS_SCRATCH),
            }
        }
        _ => ModelFiniteCache::NONE,
    }
}

fn solve_box_inner<P>(
    problem: &P,
    x: &mut DenseVector<P::Scalar>,
    workspace: &mut BoxWorkspace<P::Scalar>,
    config: &BoxConfig<P::Scalar>,
    ctx: &ClusterExecutionContext,
    model_finite_cache: ModelFiniteCache,
) -> Result<ClusterRecord<BoxReport<P::Scalar>>, SolverError>
where
    P: BoxBounds,
    P::Inequalities: BoxOnly,
    P::Scalar: FiniteScalar + MetricScalar + DivisibleScalar + AccumulateScalar,
{
    // D7: cheap cancellation exit before any scan.
    if ctx.is_cancelled() {
        return Err(SolverError::Cancelled);
    }

    // D6: numeric config.
    config.validate()?;
    let uniform = uniform_step(config.step)?;
    workspace.reset_for_entry();

    // (a) Structural checks — always run, never skippable (F3/F6).
    let n = problem.variables();
    if n == 0 {
        return Err(bad_size(Input::Variables, Fault::NotPositive));
    }
    // The problem's parts, then `x`, then the workspace (one order on both
    // sides, RFC 082).
    let (lo, hi) = (problem.lower_bounds(), problem.upper_bounds());
    require_size(Input::LowerBound, Extent::Length, n, lo.len())?;
    require_size(Input::UpperBound, Extent::Length, n, hi.len())?;
    require_size(Input::Start, Extent::Length, n, x.len())?;
    require_size(
        Input::Workspace,
        Extent::Variables,
        n,
        workspace.variables(),
    )?;

    // (b) Finite-value scans — policy-governed (C2: the step is config, above).
    let finite_evidence = match ctx.validation_policy() {
        ClusterValidationPolicy::TrustedByCaller(t)
            if t.scope.contains(ValidationScope::FINITE) =>
        {
            FiniteEvidence::Trusted(t)
        }
        // RFC 078 §3.6: only under this policy does a matching RFC 015 hit stand
        // for the model-owned scans. Current x is still scanned below.
        ClusterValidationPolicy::RespectBackendValidationState if model_finite_cache.available => {
            FiniteEvidence::Cached
        }
        _ => FiniteEvidence::Scanned,
    };
    let finite_trusted = matches!(finite_evidence, FiniteEvidence::Trusted(_));
    if !finite_trusted {
        if finite_evidence != FiniteEvidence::Cached {
            scan_slice(lo, Input::LowerBound)?;
            scan_slice(hi, Input::UpperBound)?;
        }
        scan_slice(x.as_slice(), Input::Start)?;
    }
    // (c) What of the convexity check needs no scratch (RFC 081 §7): `Q`'s
    // size, `c` and `Q` finite, the diagonal. A box solve sees `Q` here first,
    // so it is scanned here unless trusted or cached.
    let known = if finite_evidence == FiniteEvidence::Scanned {
        ValidationScope::EMPTY
    } else {
        ValidationScope::FINITE
    };
    // A check told to stop by the deadline ends the solve with no iteration;
    // the checks that read the input once are still made (RFC 083 §3.3).
    let mut halt = Halt::new(ctx);
    let answer = problem.check_convexity(known, &mut [], &mut || halt.go_on());
    halt.answered(answer)?;
    // Structural ordering: classify only finite lo > hi as InvalidInput (C3).
    // Non-finite bounds were caught above under scanning policies; under
    // trust/cache they propagate to the hot-loop candidate check (NumericalDomain).
    for (i, (&l, &h)) in lo.iter().zip(hi).enumerate() {
        if l.is_finite() && h.is_finite() && l > h {
            let fault = InputFault::new(Input::LowerBound, Fault::LowerAboveUpper).at_element(i);
            return Err(SolverError::InvalidInput(fault));
        }
    }

    // (d) Symmetry and semidefiniteness, unless the caller vouched for them: by
    // the policy's scope, or by the cached evidence this solve accepted.
    let cached = match finite_evidence {
        FiniteEvidence::Cached => model_finite_cache.covers,
        _ => ValidationScope::EMPTY,
    };
    let vouched = match ctx.validation_policy() {
        ClusterValidationPolicy::TrustedByCaller(t) => t.scope.intersect(NEEDS_SCRATCH),
        _ => cached,
    };
    let mut checked = ValidationScope::EMPTY;
    if !halt.out_of_time() {
        let scratch = workspace.convexity_mut();
        let answer = check_in_full(problem, n, vouched, scratch, &mut || halt.go_on());
        checked = halt.answered(answer)?.unwrap_or(ValidationScope::EMPTY);
    }

    // The problem's own check (F3), last: it may assume all of the above.
    if !halt.out_of_time() {
        problem.validate()?;
    }

    // checked_scope: PROBLEM_CONFIG always (universal checks ran); FINITE only
    // when finite responsibility was discharged by scans or cached evidence;
    // symmetry and semidefiniteness where checked here or cached. Trust is not
    // recorded as a check. The finite-discharge mode is in finite_evidence.
    let mut checked_scope = ValidationScope::PROBLEM_CONFIG
        .union(checked.intersect(NEEDS_SCRATCH))
        .union(cached);
    if !finite_trusted {
        checked_scope = checked_scope.union(ValidationScope::FINITE);
    }

    if halt.out_of_time() {
        let report = BoxReport::new(Limit::Time.report(0));
        return Ok(ClusterRecord::new(report, checked_scope, finite_evidence));
    }

    // Iteration (C4 single-scratch in-place; C5 counting mirrors RFC 006).
    // A box solve has no rows, and so no prices.
    let none: [P::Scalar; 0] = [];
    let no_rows = MatrixView::from_row_major(&none, 0, n)?;
    // After every refusal a solve with one step makes (RFC 081 §6).
    if uniform.is_none() {
        per_variable(problem, &no_rows, &mut [], workspace.steps_mut())?;
    }
    let tolerance = config.tolerance;
    // `x` stays where it is, and the test has not passed there.
    let mut stopped_moving = false;
    let mut last_failed = 0;
    let mut executed: u32 = 0;
    // The bound at the returned point (RFC 081 §4).
    let mut bound = None;
    // What the loop reads is counted from here (RFC 083).
    let meter = Meter::new(ctx, n, 0);
    while executed < config.max_iterations {
        let poll = ctx.poll_interval();
        if (poll == 0 || executed % poll == 0) && ctx.is_cancelled() {
            return Err(SolverError::Cancelled);
        }
        if !meter.may_start()? {
            break;
        }
        if executed == 0 {
            meter.gradient();
            problem.gradient_into(x.as_slice(), workspace.gradient_mut().as_mut_slice())?;
        }
        let stride = match uniform {
            Some(step) => Stride::Uniform(step),
            None => Stride::PerVariable(workspace.steps()),
        };
        let change = projected_step_dyn(
            x.as_mut_slice(),
            workspace.gradient().as_slice(),
            problem.lower_bounds(),
            problem.upper_bounds(),
            stride,
            n,
        )?;
        executed += 1;
        // The gradient at the new point, for the test and the next step.
        meter.gradient();
        problem.gradient_into(x.as_slice(), workspace.gradient_mut().as_mut_slice())?;
        let last = executed == config.max_iterations;
        let (gradient, trial, trial_gradient) = workspace.test_buffers();
        let judge = Judge {
            objective: problem,
            x: x.as_slice(),
            gradient,
            lower: problem.lower_bounds(),
            upper: problem.upper_bounds(),
            tolerance,
            projection_tolerance: P::Scalar::zero(),
            stopped: last || change.lte_tolerance(tolerance),
            every: false,
            ctx,
            meter: &meter,
        };
        let rows = Rows {
            a: &no_rows,
            b: &[],
            prices: &mut [],
        };
        let mut converged = judge.variables(&rows, trial, trial_gradient, &mut last_failed)?;
        if meter.stopped().is_some() {
            // The test was cut short, and has not passed.
            break;
        }
        // With a `max_objective_gap`, `converged` also needs a bound within it.
        let mut found = None;
        if let Some(most) = config.max_objective_gap {
            if converged {
                let gap = judge.bound(&rows, trial_gradient)?;
                converged = gap.is_some_and(|gap| gap <= most);
                found = Some(gap);
            }
        }
        stopped_moving = !converged && change.is_zero();
        if converged || stopped_moving || last {
            bound = match found {
                Some(gap) => gap,
                None => judge.bound(&rows, trial_gradient)?,
            };
        }
        if converged {
            let report = BoxReport::new(SolveReport::converged_early(executed));
            return Ok(ClusterRecord::new(
                report.with_objective_gap_bound(bound),
                checked_scope,
                finite_evidence,
            ));
        }
        if stopped_moving {
            break;
        }
    }
    // Stopped by a limit: the bound at the point returned.
    if meter.stopped().is_some() && bound.is_none() && executed > 0 {
        let (gradient, _, trial_gradient) = workspace.test_buffers();
        let judge = Judge {
            objective: problem,
            x: x.as_slice(),
            gradient,
            lower: problem.lower_bounds(),
            upper: problem.upper_bounds(),
            tolerance,
            projection_tolerance: P::Scalar::zero(),
            stopped: true,
            every: false,
            ctx,
            meter: &meter,
        };
        let rows = Rows {
            a: &no_rows,
            b: &[],
            prices: &mut [],
        };
        bound = judge.bound(&rows, trial_gradient)?;
    }

    let report = if let Some(limit) = meter.stopped() {
        limit.report(executed)
    } else if stopped_moving {
        SolveReport::not_converged_stalled(executed)
    } else {
        SolveReport::not_converged_cap(config.max_iterations)
    };
    Ok(ClusterRecord::new(
        BoxReport::new(report).with_objective_gap_bound(bound),
        checked_scope,
        finite_evidence,
    ))
}

/// Solve a dynamic box/bound-constrained projected first-order problem.
///
/// `x` is the in/out iterate; `workspace` supplies reusable scratch. It takes
/// steps `x <- clamp(x - alpha * grad f(x), lo, hi)`, `alpha` being the one step
/// of [`Step::Uniform`](loeres::Step) or, under
/// [`Step::PerVariable`](loeres::Step), each variable's own, until the point passes the
/// test below, stays where it is, or the iterations run out.
///
/// # What `Converged` means
///
/// A test of the returned point, not of the last step (RFC 081 §3). Write `r`
/// for the gradient at `x`. Every variable `j` has no more than
/// `config.tolerance` of room inside its bounds against `r_j`, or else:
///
/// - a quadratic's variable with `Q_jj != 0` has `|r_j| <= Q_jj * tolerance`;
/// - one with `Q_jj = 0` has `r_j = 0`;
/// - a custom objective's variable, moved by `tolerance` against `r_j`, sees the
///   slope no longer point the same way. Where the move leaves the computed
///   slope unchanged, no curvature is seen, and only `r_j = 0` passes.
///
/// **It is not the distance to the best point.** Each variable is judged alone,
/// the others held: where variables nearly cancel, each can be right and the
/// point is not. The slope is judged as the arithmetic computes it, so a
/// tolerance finer than that ends without converging.
///
/// A quadratic is tested after each step, on the gradient the next step needs
/// anyway. A custom objective costs a gradient for each variable tried, up to
/// `n` for a test that passes, so it is tested once a step is within
/// `tolerance` and at the last iteration; writing
/// [`Objective::slope_facts`](loeres::Objective::slope_facts) avoids that.
/// Cancellation is polled between the variables of a test.
///
/// Converged and not-converged both return `Ok` (the status/error split);
/// `NotConverged` is `NoProgress` where `x` no longer changes, and
/// `IterationCap` otherwise. Fail-safe failures return `Err`. Cancellation returns
/// [`SolverError::Cancelled`], which the RFC 008 executor normalizes to
/// `Cancelled`.
///
/// After any error, cancellation included, `x` holds the last completed
/// iterate, or the initial guess (RFC 078 §3.5).
///
/// # Errors
/// Structural/validation failures and in-loop numerical-domain failures per the
/// RFC 016 §3.7 error mapping.
///
/// Before the first iteration the kernel checks, in this order and as the
/// device one does: cancellation; the configuration
/// ([`BoxConfig::validate`](loeres::BoxConfig::validate)); the sizes, both
/// bounds, then `x`, then the workspace; that the bounds and `x` are finite, as
/// the context's policy governs; what
/// [`Objective::check_convexity`](loeres::Objective::check_convexity) checks
/// without scratch, for a quadratic that `c` and `Q` are finite and that no
/// diagonal entry of `Q` is negative; `lo <= hi`; that `Q` is symmetric and
/// positive semidefinite, which only the cluster solves check; and last
/// [`BoxBounds::validate`](loeres::BoxBounds::validate). The steps of
/// `PerVariable` are made after all of these; a step the type cannot hold is
/// [`SolverError::InvalidInput`], as is an objective that gives none.
///
/// Where the context trusts finite values, or holds cached evidence for them,
/// `c` and `Q` are not scanned: a value of either that is not finite is then
/// [`SolverError::NumericalDomain`], from the loop, and not
/// [`SolverError::NonFiniteInput`].
///
/// # Convexity
///
/// A quadratic's `Q` is checked to be exactly symmetric and, over `f32` and
/// `f64`, positive semidefinite, before the first iteration. The check takes
/// `n²` values, which the workspace allocates at the first solve that needs them
/// and keeps, and `O(n³)` operations. It does not poll for cancellation. Over
/// `Q32` symmetry alone is checked. A custom objective has the check it writes.
///
/// Each check is skipped only where the caller vouches for that one:
/// [`SYMMETRY`](ValidationScope::SYMMETRY) or
/// [`POSITIVE_SEMIDEFINITE`](ValidationScope::POSITIVE_SEMIDEFINITE), in the
/// scope of [`ClusterValidationPolicy::TrustedByCaller`], or, under
/// [`ClusterValidationPolicy::RespectBackendValidationState`], in the scope of
/// the cached evidence [`solve_box_cached`] accepts.
///
/// **Above 4,096 variables the solve starts neither check.** A caller who has
/// not vouched for every check the number type has is refused,
/// [`SolverError::InvalidDimension`] on the variables
/// ([`Fault::TooLargeToCheck`]).
pub fn solve_box<P>(
    problem: &P,
    x: &mut DenseVector<P::Scalar>,
    workspace: &mut BoxWorkspace<P::Scalar>,
    config: &BoxConfig<P::Scalar>,
    ctx: &ClusterExecutionContext,
) -> Result<ClusterRecord<BoxReport<P::Scalar>>, SolverError>
where
    P: BoxBounds,
    P::Inequalities: BoxOnly,
    P::Scalar: FiniteScalar + MetricScalar + DivisibleScalar + AccumulateScalar,
{
    solve_box_inner(problem, x, workspace, config, ctx, ModelFiniteCache::NONE)
}

/// Solve a cacheable `f64` projected first-order problem with RFC 015
/// model-owned validation evidence.
///
/// The carrier is required so the lookup key is derived from the current model
/// identity and mutation epoch. Unwrapped problems continue to use
/// [`solve_box`] and cannot consume cached evidence.
///
/// Evidence stands for a scan only under
/// [`ClusterValidationPolicy::RespectBackendValidationState`] (RFC 078 §3.6);
/// the record then says [`FiniteEvidence::Cached`]. Evidence
/// is what the caller recorded, which Loeres does not verify. Under the other
/// policies the model is scanned whatever evidence is given. Evidence for
/// another model or epoch is [`SolverError::InvalidInput`] under every policy.
///
/// # Errors
/// As [`solve_box`], plus [`SolverError::InvalidInput`]
/// for caller-provided stale/wrong evidence.
pub fn solve_box_cached<P>(
    problem: &CacheableBoxProblem<P>,
    x: &mut DenseVector<f64>,
    workspace: &mut BoxWorkspace<f64>,
    config: &BoxConfig<f64>,
    ctx: &ClusterExecutionContext,
    options: &BoxCacheOptions<'_>,
) -> Result<ClusterRecord<BoxReport<f64>>, SolverError>
where
    P: BoxBounds<Scalar = f64>,
    P::Inequalities: BoxOnly,
{
    let model_cache = if problem.is_cacheable() {
        model_finite_cache_from_options(problem.evidence_lookup(), options)?
    } else if options.provided_evidence.is_some() {
        return Err(invalid(Input::ValidationEvidence, Fault::EvidenceMismatch));
    } else {
        ModelFiniteCache::NONE
    };
    solve_box_inner(problem, x, workspace, config, ctx, model_cache)
}

/// A `&self`-safe template adapter erasing a projected first-order solve into a
/// [`ClusterJob`] (F1). Holds only immutable inputs; each `run_boxed` allocates a
/// local iterate clone and a local workspace once, before the loop — no shared
/// mutable state, no per-iteration allocation.
pub struct BoxJob<P, S> {
    problem: P,
    initial: DenseVector<S>,
    config: BoxConfig<S>,
}

impl<P, S> BoxJob<P, S> {
    /// Build a job from the problem, a starting iterate, and the numeric config.
    pub fn new(problem: P, initial: DenseVector<S>, config: BoxConfig<S>) -> Self {
        Self {
            problem,
            initial,
            config,
        }
    }
}

impl<P, S> ClusterJob<S> for BoxJob<P, S>
where
    P: BoxBounds<Scalar = S> + Send + Sync + 'static,
    P::Inequalities: BoxOnly,
    S: FiniteScalar + MetricScalar + DivisibleScalar + AccumulateScalar + Send + Sync + 'static,
{
    fn run_boxed(&self, ctx: &ClusterExecutionContext) -> BatchItemOutcome<S> {
        // What the solve checks first, before this sizes anything from the
        // problem.
        if let Err(error) = checked_before_sizing(ctx, self.config.validate()) {
            return BatchItemOutcome::Failed { error };
        }
        let mut x = self.initial.clone();
        let mut workspace = match BoxWorkspace::new(self.problem.variables()) {
            Ok(w) => w,
            Err(error) => return BatchItemOutcome::Failed { error },
        };
        match solve_box(&self.problem, &mut x, &mut workspace, &self.config, ctx) {
            Ok(record) => BatchItemOutcome::finished(
                ClusterSolution::DenseVector(x),
                ItemReport::Box(*record.report()),
            ),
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
