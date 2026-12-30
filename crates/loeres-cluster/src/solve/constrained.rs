//! RFC 027 S3 — the box/linear-inequality constrained projected first-order
//! cluster kernel and its thin `ClusterJob` adapter.
//!
//! The same algorithm as the device kernel (`loeres-device`'s
//! `solve_constrained`), over runtime-sized storage:
//! bounded Dykstra over `m + 1` sets (RFC 027 Amendment 3, §0.3.1) — each
//! halfspace `{aᵢᵀx ≤ bᵢ}` is its own set whose increment, always parallel to
//! `aᵢ`, is the scalar multiplier `λᵢ`; the box is the one remaining set, exact
//! `clamp` with its own `n`-length increment. There is no polyhedron-level
//! increment vector. Multipliers persist for the whole projection call (§0.3.2),
//! and the projection converges only when the iterate change, the multiplier
//! change and the terminal constraint violation are all within
//! `projection_tolerance` in the same sweep (§0.3.3), and every row it holds is
//! that near its limit, or as near as rounding explains (RFC 081 §0.7). A sweep
//! that changes neither the iterate nor a multiplier is not asked that last:
//! every later one would repeat it (§0.8).
//!
//! Consumes [`loeres::QuadraticProgram`] directly through the RFC 002 access
//! traits, so `A` may be dense or CSR without this module knowing which; every
//! access is the fallible `get`, no contiguous fast path is required or used.
//! `step_scale` is its own parameter, since the contract carries none (§0.2.1).
//!
//! `m = 0` is accepted at runtime — a zero-row `MatrixAccess`, canonically
//! core's `MatrixView` over an empty slice (§0.2.2) — and short-circuits to the
//! single exact box projection with no Dykstra sweep, so it performs precisely
//! the RFC 016 step (§0.2.3). It additionally rejects a `step_scale` at or
//! above `2/L` (RFC 032), which RFC 016 would run.
//!
//! Validation per RFC 012/016: structural checks always run; finite scans of
//! `Q, c, A, b, lo, hi, x₀` are skippable under `TrustedByCaller(FINITE)`;
//! in-loop finiteness is never skippable and maps to
//! [`SolverError::NumericalDomain`].

use loeres::validation::ValidationScope;
use loeres::{
    AccumulateScalar, BaseScalar, ConstrainedConfig, ConstrainedReport, ContiguousVectorAccessMut,
    DivisibleScalar, Extent, Fault, FiniteScalar, Input, InputFault, MatrixAccess, MetricScalar,
    Narrowed, OrderedScalar, QuadraticProgram, SolveReport, SolverError, VectorAccess,
    VectorAccessMut,
};
use loeres_backend_std::DenseVector;

use crate::batch::{BatchItemOutcome, ClusterSolution, ItemReport};
use crate::convexity::{NEEDS_SCRATCH, check_in_full};
use crate::fault::{bad_size, invalid, non_finite, require_size, scan_slice};
use crate::model::{ClusterRecord, FiniteEvidence, try_zeros};
use crate::runtime::ClusterValidationPolicy;
use crate::solve::stopping::{Judge, Rows, poll_cancelled};
use crate::solve::{ClusterExecutionContext, ClusterJob, checked_before_sizing, uniform_step};

/// The value, or [`SolverError::Overflow`] if it is outside the scalar's range.
#[inline]
fn within<S>(narrowed: Narrowed<S>) -> Result<S, SolverError> {
    match narrowed {
        Narrowed::Within(value) => Ok(value),
        Narrowed::Above | Narrowed::Below => Err(SolverError::Overflow),
    }
}

fn slot<S: Copy>(values: &[S], index: usize) -> Result<S, SolverError> {
    values
        .get(index)
        .copied()
        .ok_or(SolverError::InternalInvariantViolation)
}

fn set_slot<S>(values: &mut [S], index: usize, value: S) -> Result<(), SolverError> {
    match values.get_mut(index) {
        Some(target) => {
            *target = value;
            Ok(())
        }
        None => Err(SolverError::InternalInvariantViolation),
    }
}

/// Reusable scratch for the constrained cluster kernel, sized to `(n, m)` and
/// allocated once at construction; the solve loop never allocates.
///
/// Six buffers, matching the device workspace's `4N + 2M`: `gradient`,
/// `outer_previous`, `box_increment` and `trial_gradient` (each `n`), and
/// `multipliers` and `row_norms_sq` (each `m`). `outer_previous` must
/// survive unchanged across every sweep of a projection, so that the change of
/// the step can be measured against it; `gradient`'s role ends once the
/// candidate is formed, so the projection reuses it as the per-sweep "iterate
/// before this sweep" snapshot. After the step, the test of `converged` uses
/// `outer_previous` and `box_increment` as its scratch, and turns the
/// multipliers into prices. `m` may be zero, in which case the two `m`-length
/// buffers are empty.
///
/// The first solve that checks `Q`'s symmetry or semidefiniteness allocates `n²`
/// values more, before its first iteration, and the workspace keeps them. The
/// device has no such check.
#[derive(Clone, Debug)]
pub struct ConstrainedWorkspace<S> {
    gradient: DenseVector<S>,
    outer_previous: DenseVector<S>,
    box_increment: DenseVector<S>,
    multipliers: Vec<S>,
    row_norms_sq: Vec<S>,
    trial_gradient: DenseVector<S>,
    convexity: Vec<S>,
}

impl<S: FiniteScalar + MetricScalar> ConstrainedWorkspace<S> {
    /// Allocate scratch for `variables = n` and `constraints = m`.
    ///
    /// # Errors
    /// [`SolverError::InvalidDimension`] when `variables == 0`, or when either
    /// size is too large to allocate. `constraints` may be zero.
    pub fn new(variables: usize, constraints: usize) -> Result<Self, SolverError> {
        if variables == 0 {
            return Err(bad_size(Input::Variables, Fault::NotPositive));
        }
        let vector = || DenseVector::from_vec(try_zeros(variables)?);
        Ok(Self {
            gradient: vector()?,
            outer_previous: vector()?,
            box_increment: vector()?,
            multipliers: try_zeros(constraints)?,
            row_norms_sq: try_zeros(constraints)?,
            trial_gradient: vector()?,
            convexity: Vec::new(),
        })
    }

    /// The number of variables this workspace was sized for.
    #[must_use]
    pub fn variables(&self) -> usize {
        self.gradient.len()
    }

    /// The number of constraints this workspace was sized for.
    #[must_use]
    pub fn constraints(&self) -> usize {
        self.multipliers.len()
    }

    fn reset_for_entry(&mut self) {
        for vector in [
            &mut self.gradient,
            &mut self.outer_previous,
            &mut self.box_increment,
        ] {
            zero_dense(vector);
        }
        for value in self
            .multipliers
            .iter_mut()
            .chain(self.row_norms_sq.iter_mut())
        {
            *value = S::zero();
        }
    }
}

fn zero_dense<S: FiniteScalar>(vector: &mut DenseVector<S>) {
    // `DenseVector` is always contiguous, so this always runs.
    if let Some(slice) = vector.as_contiguous_mut() {
        for value in slice.iter_mut() {
            *value = S::zero();
        }
    }
}

fn scan_matrix<M>(matrix: &M, input: Input) -> Result<(), SolverError>
where
    M: MatrixAccess,
    M::Scalar: FiniteScalar,
{
    let dims = matrix.dims();
    for row in 0..dims.rows {
        for col in 0..dims.cols {
            if !matrix.get(row, col)?.is_finite() {
                let fault = non_finite(input).at_entry(row, col);
                return Err(SolverError::NonFiniteInput(fault));
            }
        }
    }
    Ok(())
}

/// `max(0, maxᵢ(aᵢᵀx − bᵢ))`. Over `Q32` each row is rounded up, so a violation
/// is not understated there (RFC 077 §4.2). Over `f32` and `f64` the sum is
/// rounded to nearest, which can hide a violation that is small beside the
/// row's terms.
fn max_constraint_violation<P, S>(
    problem: &P,
    x: &DenseVector<S>,
    m: usize,
) -> Result<S, SolverError>
where
    P: QuadraticProgram<Scalar = S>,
    S: FiniteScalar + MetricScalar + AccumulateScalar,
{
    let a = problem.constraint_matrix();
    let b = problem.constraint_rhs();
    let mut worst = S::zero();
    for i in 0..m {
        let mut dot = S::zero().widen();
        for j in 0..x.len() {
            dot = S::wide_add_product(dot, a.get(i, j)?, x.get(j)?);
        }
        match S::narrow_up(S::wide_sub(dot, slot(b, i)?)) {
            Narrowed::Within(violation) => {
                if !violation.is_finite() {
                    return Err(SolverError::NumericalDomain);
                }
                worst = worst.max(violation);
            }
            // Satisfied by more than the range holds.
            Narrowed::Below => {}
            Narrowed::Above => return Err(SolverError::Overflow),
        }
    }
    Ok(worst.max(S::zero()))
}

/// Bounded Dykstra projection `x ← Π_C(x)` for `C = {lo ≤ x ≤ hi} ∩ {Ax ≤ b}`
/// with `m ≥ 1` (RFC 027 §11.2, §11.3, Amendment 3). Resets the box increment
/// and multipliers once per call. Returns whether the sweep cap bound without
/// convergence. See the device kernel's `dykstra_project` for the derivation of
/// each step; `workspace.gradient` is the per-sweep snapshot here as there.
fn dykstra_project<P, S>(
    problem: &P,
    x: &mut DenseVector<S>,
    workspace: &mut ConstrainedWorkspace<S>,
    config: &ConstrainedConfig<S>,
    ctx: &ClusterExecutionContext,
    m: usize,
) -> Result<Projection, SolverError>
where
    P: QuadraticProgram<Scalar = S>,
    S: FiniteScalar + MetricScalar + DivisibleScalar + AccumulateScalar,
{
    let n = x.len();
    zero_dense(&mut workspace.box_increment);
    for value in workspace.multipliers.iter_mut() {
        *value = S::zero();
    }

    let lo = problem.lower_bounds();
    let hi = problem.upper_bounds();
    let a = problem.constraint_matrix();
    let b = problem.constraint_rhs();
    let tolerance = config.projection_tolerance;

    // RFC 034: two scalar snapshots of `max|λ|`, no copy of the multipliers.
    let midpoint_sweep = config.projection_max_sweeps / 2;
    let final_sweep = config.projection_max_sweeps - 1;
    let mut snap = Snapshots {
        midpoint_multiplier: S::zero(),
        midpoint_violation: S::zero(),
        final_multiplier: S::zero(),
        final_violation: S::zero(),
    };

    for sweep in 0..config.projection_max_sweeps {
        if poll_cancelled(ctx, sweep) {
            return Err(SolverError::Cancelled);
        }
        for j in 0..n {
            workspace.gradient.set(j, x.get(j)?)?;
        }

        // One cyclic Hildreth pass over the halfspaces.
        let mut lambda_change = S::zero();
        for i in 0..m {
            let mut dot = S::zero().widen();
            for j in 0..n {
                dot = S::wide_add_product(dot, a.get(i, j)?, x.get(j)?);
            }
            let bi = slot(b, i)?;
            let dot_non_finite =
                matches!(S::narrow(dot), Narrowed::Within(value) if !value.is_finite());
            if dot_non_finite || !bi.is_finite() {
                return Err(SolverError::NumericalDomain);
            }
            let old_lambda = slot(&workspace.multipliers, i)?;
            let residual = match S::narrow(S::wide_sub(dot, bi)) {
                Narrowed::Within(residual) => residual,
                // Satisfied by more than the range holds, with no increment to
                // undo: the projection onto this halfspace is the identity.
                Narrowed::Below if old_lambda.is_zero() => continue,
                Narrowed::Below | Narrowed::Above => return Err(SolverError::Overflow),
            };
            let new_lambda = match residual.checked_div(slot(&workspace.row_norms_sq, i)?) {
                Ok(step) => match S::narrow(S::wide_add(old_lambda.widen(), step)) {
                    Narrowed::Within(sum) => sum.max(S::zero()),
                    Narrowed::Below => S::zero(),
                    Narrowed::Above => return Err(SolverError::Overflow),
                },
                // The quotient is below the range, so `λ + step` is negative and
                // the row takes no multiplier. Only of a finite residual: a
                // sum that reached `-inf` may stand for a positive value
                // (RFC 077 Amendment 1).
                Err(SolverError::Overflow) if residual.is_finite() && residual < S::zero() => {
                    S::zero()
                }
                Err(error) => return Err(error),
            };
            // Both multipliers are non-negative, so their difference fits.
            let diff = new_lambda.sub(old_lambda);
            lambda_change = lambda_change.max(diff.abs());
            for j in 0..n {
                let adjusted = within(S::narrow(S::wide_sub_product(
                    x.get(j)?.widen(),
                    diff,
                    a.get(i, j)?,
                )))?;
                if !adjusted.is_finite() {
                    return Err(SolverError::NumericalDomain);
                }
                x.set(j, adjusted)?;
            }
            set_slot(&mut workspace.multipliers, i, new_lambda)?;
        }

        if sweep == midpoint_sweep {
            snap.midpoint_multiplier = largest_multiplier(&workspace.multipliers);
        }
        if sweep == final_sweep {
            snap.final_multiplier = largest_multiplier(&workspace.multipliers);
        }

        // Box correction: target = x + box_increment(old), exact clamp.
        let mut change = S::zero();
        for j in 0..n {
            let (loj, hij) = (slot(lo, j)?, slot(hi, j)?);
            if !loj.is_finite() || !hij.is_finite() {
                return Err(SolverError::NumericalDomain);
            }
            let target = within(S::narrow(S::wide_add(
                x.get(j)?.widen(),
                workspace.box_increment.get(j)?,
            )))?;
            let projected = target.clamp(loj, hij);
            if !projected.is_finite() {
                return Err(SolverError::NumericalDomain);
            }
            let increment = within(S::narrow(S::wide_sub(target.widen(), projected)))?;
            // Floating `narrow` is always `Within`. A stored infinity would hold
            // the coordinate at its bound for the rest of the projection; an
            // infinite target gives one too (RFC 077 §4.2).
            if !increment.is_finite() {
                return Err(SolverError::Overflow);
            }
            workspace.box_increment.set(j, increment)?;
            x.set(j, projected)?;
            change = change.max(projected.sub(workspace.gradient.get(j)?).abs());
        }

        // RFC 034: the terminal violation at the two snapshot sweeps, after the
        // box step (so it is the violation of the iterate this sweep returns).
        if sweep == midpoint_sweep {
            snap.midpoint_violation = max_constraint_violation(problem, x, m)?;
        }
        if sweep == final_sweep {
            snap.final_violation = max_constraint_violation(problem, x, m)?;
        }

        // A sweep that leaves `x` and every multiplier as it found them would
        // only repeat: no held row can come closer (RFC 081 §0.8).
        let stalled = change.is_zero() && lambda_change.is_zero();
        // The multipliers say which rows are held.
        let rows = Rows {
            a,
            b,
            prices: &mut workspace.multipliers,
        };
        if change.lte_tolerance(tolerance)
            && lambda_change.lte_tolerance(tolerance)
            && max_constraint_violation(problem, x, m)?.lte_tolerance(tolerance)
            && (stalled || rows.held_met(x.as_slice(), tolerance, ctx)?)
        {
            return Ok(Projection {
                capped: false,
                infeasibility_evidence: false,
            });
        }
    }
    Ok(Projection {
        capped: true,
        infeasibility_evidence: has_infeasibility_evidence(config.projection_max_sweeps, snap),
    })
}

/// What one Dykstra projection reports (private; RFC 033, RFC 034).
#[derive(Copy, Clone)]
struct Projection {
    /// The sweep cap bound before the projection converged (RFC 033).
    capped: bool,
    /// RFC 034 Amendment 1 conditions 2–4, all measured over a *capped* projection:
    /// the cap is at least [`MIN_SWEEPS_FOR_DIVERGENCE`]; `max|λ|` at the final
    /// sweep is at least 1.9 times its value at the midpoint sweep; and the
    /// terminal violation is not shrinking between those two sweeps. Together they
    /// say the multipliers are growing without bound while the violation is
    /// stuck — Farkas duality showing itself — rather than a feasible problem still
    /// converging. Only meaningful when `capped`.
    infeasibility_evidence: bool,
}

/// RFC 034 Amendment 1 condition 2: asymptotic divergence cannot be inferred from
/// a handful of sweeps, so a cap below this never sets `infeasibility_evidence`.
const MIN_SWEEPS_FOR_DIVERGENCE: u32 = 64;

/// `max|λ|` over the multipliers.
fn largest_multiplier<S: MetricScalar>(multipliers: &[S]) -> S {
    multipliers
        .iter()
        .fold(S::zero(), |largest, &value| largest.max(value.abs()))
}

/// The scalar `n`, by repeated addition — `None` if a step fails to increase
/// the accumulator. An accumulation of `one()` is strictly increasing in
/// exact arithmetic, so a step that does not increase it is a clamp: `n` is
/// not representable in `S` (RFC 043 Amendment 2 item 2). Needs only the
/// `PartialOrd` every [`MetricScalar`] already carries through
/// [`OrderedScalar`](loeres::OrderedScalar).
fn build_monotonic<S: MetricScalar>(n: u32) -> Option<S> {
    let mut acc = S::zero();
    for _ in 0..n {
        let next = acc.add(S::one());
        if next <= acc {
            return None;
        }
        acc = next;
    }
    Some(acc)
}

/// RFC 034 Amendment 1's two factors, `1.9` and `0.99`, built by dividing
/// `one()` down rather than by multiplying a large integer up (RFC 043
/// Amendment 2 item 1): `1.9 = one + (one − one/10)`,
/// `0.99 = one − (one/10)/10`. Every intermediate stays within `[0, 2]`,
/// well inside what every documented `FRAC_BITS` represents, unlike the
/// former `scalar_from(19)`/`scalar_from(99)`, which clamped before any
/// arithmetic involving them ran. `None` when `10` itself does not survive
/// [`build_monotonic`] (`Q32<F>` for `F >= 28`) or either division fails —
/// the same "cannot build, so no evidence" outcome an unrepresentable ratio
/// produces in [`has_infeasibility_evidence`] itself.
fn infeasibility_factors<S: MetricScalar + DivisibleScalar>() -> Option<(S, S)> {
    let ten = build_monotonic::<S>(10)?;
    let one = S::one();
    let one_tenth = one.checked_div(ten).ok()?;
    let nineteen_tenths = one.add(one.sub(one_tenth));
    let one_hundredth = one_tenth.checked_div(ten).ok()?;
    let ninety_nine_hundredths = one.sub(one_hundredth);
    Some((nineteen_tenths, ninety_nine_hundredths))
}

/// The snapshots one capped projection takes: `max|λ|` and the terminal violation
/// at the midpoint sweep and at the final sweep.
#[derive(Copy, Clone)]
struct Snapshots<S> {
    midpoint_multiplier: S,
    midpoint_violation: S,
    final_multiplier: S,
    final_violation: S,
}

/// RFC 034 Amendment 1 conditions 2–4 for a capped projection of `sweeps` sweeps.
///
/// **Condition 3, the factor, is 1.9. It was 1.5 in the original RFC 034 and that
/// was unsound; do not "tidy" it either way.** Linear divergence from zero gives a
/// ratio approaching 2 from below (`1.96` to `1.999` at caps 100 to 3000), so 2
/// misses real cases; but a *feasible* projection capped below its convergence time
/// still has multipliers rising, with ratios measured up to `1.89`, so `1.5` fired
/// on feasible problems.
///
/// **The form is division, not cross-multiplication — also not optional (RFC 043
/// Amendment 2).** `10·final ≥ 19·midpoint` is sound over `f64`; over any bounded
/// scalar a saturating `mul` turns `MAX >= MAX` into `true`, the direction that
/// asserts divergence, and the constants `scalar_from(19)`/`scalar_from(99)` used
/// to clamp before any multiplication involving them ran, within `Q32`'s own
/// documented range. Division shrinks where multiplication grows, so
/// [`infeasibility_factors`] builds both factors that way, and the ratio here goes
/// through [`DivisibleScalar::checked_div`] rather than a cross-multiply. An `Err`
/// — `midpoint == 0` (`NumericalDomain`) or an unrepresentable quotient
/// (`Overflow`) — and a factor build that returns `None` both yield `false`: the
/// predicate's contract is to *assert* divergence, and "cannot tell" is not an
/// assertion.
fn has_infeasibility_evidence<S: MetricScalar + DivisibleScalar>(
    sweeps: u32,
    snap: Snapshots<S>,
) -> bool {
    if sweeps < MIN_SWEEPS_FOR_DIVERGENCE {
        return false;
    }
    let Some((factor_3, factor_4)) = infeasibility_factors::<S>() else {
        return false;
    };
    let multipliers_diverging = match snap.final_multiplier.checked_div(snap.midpoint_multiplier) {
        Ok(ratio) => ratio >= factor_3,
        Err(_) => false,
    };
    let violation_not_shrinking = match snap.final_violation.checked_div(snap.midpoint_violation) {
        Ok(ratio) => ratio >= factor_4,
        Err(_) => false,
    };
    multipliers_diverging && violation_not_shrinking
}

/// Whether a point that did not pass the test will not be moved by a further
/// step, so that the solve ends `NotConverged` with `NoProgress` (RFC 081 §3):
/// `x` did not change at all, or the step was within `tolerance` and a row is
/// still broken or the projection was cut off by its cap.
fn no_progress(unchanged: bool, small_step: bool, feasible: bool, capped: bool) -> bool {
    unchanged || (small_step && (!feasible || capped))
}

/// `infeasibility_evidence` for a *stationary* outer step (RFC 034 Amendment 2;
/// the five conditions are Amendment 1 §0.1.2, unchanged): the final projection
/// capped; the cap is at least 64 sweeps; `max|λ|` at the final sweep is ≥ 1.9 ×
/// at the midpoint; the terminal violation is not shrinking between those two
/// sweeps (`≥ 0.99 ×`); **and** the violation exceeds `projection_tolerance`
/// (`!feasible`). The last condition is what excludes every feasible problem whose
/// multipliers are identically zero (a ratio alone reads `0/0` there), and the
/// fourth what excludes a slow feasible problem whose multipliers are still
/// rising; dropping any of them is wrong.
///
/// **A heuristic observation in both directions, not a claim** (hence a field, not
/// a status): it misses most weakly infeasible systems, and it is set on about
/// `3e-5` of random feasible near-(anti)parallel trials and `2e-4` of thin slivers,
/// feasible wedges whose convergence time exceeds the cap.
fn infeasibility_evidence_of(feasible: bool, last: Projection) -> bool {
    !feasible && last.capped && last.infeasibility_evidence
}

/// `m = 0`: replace `x` by the single exact box projection of the gradient step,
/// with no sweep — the RFC 016 step (RFC 027 §0.2.3). A step past the range is
/// past the bound on that side.
fn box_step<P, S>(
    problem: &P,
    x: &mut DenseVector<S>,
    gradient: &DenseVector<S>,
    step_scale: S,
) -> Result<(), SolverError>
where
    P: QuadraticProgram<Scalar = S>,
    S: FiniteScalar + MetricScalar + AccumulateScalar,
{
    let (lo, hi) = (problem.lower_bounds(), problem.upper_bounds());
    for j in 0..x.len() {
        let (gj, loj, hij) = (gradient.get(j)?, slot(lo, j)?, slot(hi, j)?);
        if !gj.is_finite() || !loj.is_finite() || !hij.is_finite() {
            return Err(SolverError::NumericalDomain);
        }
        let projected = match S::narrow(S::wide_sub_product(x.get(j)?.widen(), step_scale, gj)) {
            Narrowed::Within(step) => step.clamp(loj, hij),
            Narrowed::Above => hij,
            Narrowed::Below => loj,
        };
        if !projected.is_finite() {
            return Err(SolverError::NumericalDomain);
        }
        x.set(j, projected)?;
    }
    Ok(())
}

/// `m ≥ 1`: replace `x` by the candidate `x − step_scale·∇f(x)`. A candidate
/// that does not fit is refused, not clamped: projecting a clamped point gives a
/// different projection (RFC 077 §4.2).
fn form_candidate<S>(
    x: &mut DenseVector<S>,
    gradient: &DenseVector<S>,
    step_scale: S,
) -> Result<(), SolverError>
where
    S: FiniteScalar + AccumulateScalar,
{
    for j in 0..x.len() {
        let gj = gradient.get(j)?;
        if !gj.is_finite() {
            return Err(SolverError::NumericalDomain);
        }
        let candidate = within(S::narrow(S::wide_sub_product(
            x.get(j)?.widen(),
            step_scale,
            gj,
        )))?;
        if !candidate.is_finite() {
            return Err(SolverError::NumericalDomain);
        }
        x.set(j, candidate)?;
    }
    Ok(())
}

/// Solve a dynamic box/linear-inequality constrained projected first-order
/// problem (RFC 027 §11.3).
///
/// `x` is the in/out iterate. Converged and not-converged both return `Ok`;
/// fail-safe failures return `Err`; cancellation returns
/// [`SolverError::Cancelled`]. An infeasible polyhedron is not special-cased: it
/// runs each projection to `projection_max_sweeps` and reports its true
/// violation with `projection_cap_hits > 0`.
///
/// # What `Converged` means
///
/// A test of the returned point, not of the last step (RFC 081 §3). No row is
/// broken by more than `config.projection_tolerance`, and every variable `j`
/// passes the test [`solve_box`](crate::solve::solve_box) describes, on
/// `r_j = g_j + Σ a_ij λ_i` in place of the gradient `g_j`:
///
/// - `λ_i >= 0` is a price for row `i`, taken from the projection's multipliers
///   and, where the test fails, refined. A row is in the sum for variable `j`
///   only while its slack is at most
///   `projection_tolerance + tolerance * |a_ij|`: a row that close to its
///   limit counts as at it.
/// - A variable with `Q_jj = 0` that has a price also passes where `r_j` is
///   zero to the rounding of that balance, 8 units of `|c_j|` and 64 of
///   `Σ |a_ij| λ_i`. Rounding excuses nothing else.
///
/// **It is not the distance to the best point.** Each variable is judged alone,
/// the others held: where variables nearly cancel, each can be right and the
/// point is not. The slope is judged as the arithmetic computes it, so a
/// tolerance finer than that ends without converging.
///
/// The point is tested, however its projection ended: one cut off at
/// `projection_max_sweeps` can pass. `projection_cap_hits` counts every one.
///
/// `NotConverged` is `NoProgress` where a further step cannot help: `x` no
/// longer changes, or a step within `tolerance` leaves a row broken or its
/// projection cut off. It is `IterationCap` otherwise.
///
/// The test reads `A` a few times over, and refining the prices about 50 times
/// more; refining is tried only once a step is within `tolerance`, and at the
/// last iteration.
///
/// The test polls cancellation between variables and between passes.
///
/// # Errors
/// Structural/validation failures per RFC 016 §3.7, plus
/// [`SolverError::InvalidInput`] for an all-zero constraint row and
/// [`SolverError::Overflow`] for a constraint row whose squared norm overflows;
/// in-loop non-finite values map to [`SolverError::NumericalDomain`].
///
/// Before the first iteration the kernel checks, in this order and as the
/// device one does: cancellation; the configuration; the sizes, those of the
/// program, then `x`, then the workspace; that `c`, `Q`, the bounds, `A`, `b`
/// and `x` are finite, as the context's policy
/// governs; that no diagonal entry of `Q` is negative; the step size against
/// `Q`'s diagonal; `lo <= hi`; the rows of `A`; that `Q` is symmetric and
/// positive semidefinite, which only the cluster solves check; and last
/// [`BoxBounds::validate`](loeres::BoxBounds::validate).
///
/// `Q` is checked to be exactly symmetric and, over `f32` and `f64`, positive
/// semidefinite, on the terms of [`solve_box`](crate::solve::solve_box)'s
/// *Convexity*: what it costs, how to vouch for it, and the limit of 4,096
/// variables above which a caller who has not vouched is refused
/// ([`Fault::TooLargeToCheck`]).
///
/// A value that does not fit the scalar is [`SolverError::Overflow`], never a
/// clamped number (RFC 077), and a non-zero row whose squared norm rounds to
/// zero is [`SolverError::NumericalDomain`]. After any error, cancellation
/// included, `x` holds the last completed outer iterate, or the initial guess,
/// never a candidate awaiting projection (RFC 078 §3.5).
///
/// # What this does not claim (RFC 027 §11.6)
///
/// - LP is expressible (`Q = 0`), without a convergence guarantee. A variable
///   without curvature passes only at a bound, with no slope, or with a price
///   that balances its slope. The projection's sweep cap can bind, or, for a
///   wide box and a small step scale, the outer iteration cap can, with
///   **zero** `projection_cap_hits` in that case; scale the step to the
///   problem's extent to clear it (RFC 039).
/// - Infeasibility is not detected as a status. A set with no point that meets
///   every row within `projection_tolerance` is reported as `NotConverged`, with
///   a positive violation that does not shrink as `projection_max_sweeps` is
///   raised. One that is empty by less than that can read `Converged`. It can
///   also end in [`SolverError::Overflow`] or [`SolverError::NumericalDomain`]:
///   the multipliers grow at every sweep and can leave the scalar's range, over
///   `Q32` at a large enough cap, over `f32` and `f64` only at extreme
///   magnitudes. The report's `infeasibility_evidence` is a heuristic hint, wrong in
///   both directions (RFC 034 Amendment 2): see its documentation for the measured
///   rates and the reason.
/// - The projection is inexact by design. Dykstra converges linearly at a rate
///   set by the angles between constraint normals; nearly parallel constraints
///   can make the inner cap bind routinely.
///   [`ConstrainedConfig::new`](loeres::ConstrainedConfig::new) sets
///   `projection_max_sweeps` to 100,000; the cap must suit
///   `projection_tolerance`.
/// - **`Converged` is no proof of a minimum.** It tests each variable alone,
///   and rows to within `projection_tolerance`.
/// - The step is bounded, not chosen for you (RFC 032). For symmetric positive
///   semidefinite `Q`: `step_scale ≥ 2/L` (`L = maxᵢ Qᵢᵢ ≤ λ_max`) can diverge
///   and is rejected as [`SolverError::InvalidInput`], also where a bound would
///   have held it; `step_scale < 2/U` (`U = maxᵢ Σⱼ|Qᵢⱼ| ≥ λ_max`) converges
///   with an exact projection, which this one is not, so no convergence claim is
///   made; the band `2/U ≤ step_scale < 2/L` is accepted. See
///   `QuadraticObjective::curvature_bounds` and `suggested_step_scale`. No numeric
///   convergence rate is claimed.
/// - Over `f32` and `f64` the violation is computed in rounded arithmetic, which
///   can hide one that is small beside a row's terms. Over `Q32` each row is
///   rounded up.
/// - Over `Q32`, `Q`'s semidefiniteness is not checked; nor is what the caller
///   vouched for. A `Q` that is not positive semidefinite can then be solved to
///   a result that is no minimum.
/// - Device and cluster results agree within tolerance, not bitwise (RFC 013).
pub fn solve_constrained<P>(
    problem: &P,
    x: &mut DenseVector<P::Scalar>,
    workspace: &mut ConstrainedWorkspace<P::Scalar>,
    config: &ConstrainedConfig<P::Scalar>,
    ctx: &ClusterExecutionContext,
) -> Result<ClusterRecord<ConstrainedReport<P::Scalar>>, SolverError>
where
    P: QuadraticProgram,
    P::Scalar: FiniteScalar + MetricScalar + DivisibleScalar + AccumulateScalar,
{
    if ctx.is_cancelled() {
        return Err(SolverError::Cancelled);
    }
    config.validate()?;
    let step_scale = uniform_step(config.step)?;
    workspace.reset_for_entry();

    // (a) Structural checks — always run, never skippable.
    let shape = problem.shape()?;
    let (n, m) = (shape.variables, shape.constraints);
    require_size(Input::Start, Extent::Length, n, x.len())?;
    require_size(
        Input::Workspace,
        Extent::Variables,
        n,
        workspace.variables(),
    )?;
    require_size(
        Input::Workspace,
        Extent::Constraints,
        m,
        workspace.constraints(),
    )?;

    // (b) Finite scans — policy-governed.
    let finite_evidence = match ctx.validation_policy() {
        ClusterValidationPolicy::TrustedByCaller(t)
            if t.scope.contains(ValidationScope::FINITE) =>
        {
            FiniteEvidence::Trusted(t)
        }
        _ => FiniteEvidence::Scanned,
    };
    let finite_trusted = matches!(finite_evidence, FiniteEvidence::Trusted(_));
    if !finite_trusted {
        scan_slice(problem.linear_term(), Input::LinearTerm)?;
        scan_matrix(problem.hessian(), Input::Hessian)?;
        scan_slice(problem.lower_bounds(), Input::LowerBound)?;
        scan_slice(problem.upper_bounds(), Input::UpperBound)?;
        if m > 0 {
            scan_matrix(problem.constraint_matrix(), Input::ConstraintMatrix)?;
            scan_slice(problem.constraint_rhs(), Input::ConstraintRhs)?;
        }
        scan_slice(x.as_slice(), Input::Start)?;
    }

    // What of the convexity check needs no scratch (RFC 081 §7). `c` and `Q`
    // are scanned above or trusted, so neither is read twice.
    problem.check_convexity(ValidationScope::FINITE, &mut [])?;

    // RFC 032: a step at or above 2/L, with L = max diag(Q) <= lambda_max, is
    // one that can diverge. The indeterminate band 2/U <= step < 2/L is NOT
    // rejected. The test is `step * L >= 2` (the same test for L > 0, no division;
    // never true for L = 0), computed as `2 − step·L ≤ 0`, so neither the product
    // nor the 2 has to fit the scalar: exactly over Q32, in rounded arithmetic
    // over f32 and f64. An O(n) scan; a NaN diagonal under trust makes the
    // comparison false and is left to the hot loop, as before this rule.
    {
        let hessian = problem.hessian();
        let mut largest_diagonal = P::Scalar::zero();
        for j in 0..n {
            largest_diagonal = largest_diagonal.max(hessian.get(j, j)?);
        }
        let two = P::Scalar::wide_add(P::Scalar::one().widen(), P::Scalar::one());
        let divergent = match P::Scalar::narrow_up(P::Scalar::wide_sub_product(
            two,
            step_scale,
            largest_diagonal,
        )) {
            Narrowed::Within(room) => room <= P::Scalar::zero(),
            Narrowed::Below => true,
            Narrowed::Above => false,
        };
        if divergent {
            return Err(invalid(Input::Step, Fault::StepTooLarge));
        }
    }

    // Structural: only a *finite* lo > hi is InvalidInput; non-finite bounds
    // under trust reach the hot-loop check (NumericalDomain).
    {
        let (lo, hi) = (problem.lower_bounds(), problem.upper_bounds());
        for j in 0..n {
            let (l, h) = (slot(lo, j)?, slot(hi, j)?);
            if l.is_finite() && h.is_finite() && l > h {
                let fault =
                    InputFault::new(Input::LowerBound, Fault::LowerAboveUpper).at_element(j);
                return Err(SolverError::InvalidInput(fault));
            }
        }
    }

    // Row norms: validated `> 0` and finite, overflow → Overflow; an all-zero
    // row is InvalidInput (a zero-*row matrix*, m = 0, is valid and skips this).
    {
        let a = problem.constraint_matrix();
        for i in 0..m {
            let mut accumulated = P::Scalar::zero().widen();
            let mut all_zero = true;
            for j in 0..n {
                let aij = a.get(i, j)?;
                all_zero &= aij.is_zero();
                accumulated = P::Scalar::wide_add_product(accumulated, aij, aij);
            }
            let sum_sq = within(P::Scalar::narrow(accumulated))?;
            if sum_sq.is_nan() {
                return Err(SolverError::NumericalDomain);
            }
            if sum_sq.is_infinite() {
                return Err(SolverError::Overflow);
            }
            if all_zero {
                let fault = InputFault::new(Input::ConstraintMatrix, Fault::ZeroRow).at_row(i);
                return Err(SolverError::InvalidInput(fault));
            }
            // A row that is not zero, whose norm rounds to zero, cannot be
            // projected onto (RFC 077 §4.2).
            if sum_sq <= P::Scalar::zero() {
                return Err(SolverError::NumericalDomain);
            }
            set_slot(&mut workspace.row_norms_sq, i, sum_sq)?;
        }
    }

    // Symmetry and semidefiniteness, unless the caller vouched for them.
    let vouched = match ctx.validation_policy() {
        ClusterValidationPolicy::TrustedByCaller(t) => t.scope.intersect(NEEDS_SCRATCH),
        _ => ValidationScope::EMPTY,
    };
    let checked = check_in_full(problem, n, vouched, &mut workspace.convexity)?;

    // The problem's own check, last: it may assume all of the above.
    problem.validate()?;

    // Trust is not recorded as a check.
    let mut checked_scope = ValidationScope::PROBLEM_CONFIG.union(checked.intersect(NEEDS_SCRATCH));
    if !finite_trusted {
        checked_scope = checked_scope.union(ValidationScope::FINITE);
    }

    let tolerance = config.tolerance;
    let mut projection_cap_hits: u32 = 0;
    let mut executed: u32 = 0;
    let mut converged = false;
    // The step is within `tolerance` and no further step can help: the test has
    // not passed and `x` stays, or a row stays broken, or the projection is cut
    // off (RFC 081 §3).
    let mut stopped_moving = false;
    // What the final iteration's projection reported (RFC 033: capped; RFC 034:
    // multipliers diverging). `m = 0` has no inner projection, so it never caps.
    let mut last_projection = Projection {
        capped: false,
        infeasibility_evidence: false,
    };
    let mut last_failed = 0;
    // The bound at the returned point (RFC 081 §4).
    let mut bound = None;
    while executed < config.max_iterations {
        if poll_cancelled(ctx, executed) {
            return Err(SolverError::Cancelled);
        }
        if executed == 0 {
            problem.gradient_into(x.as_slice(), workspace.gradient.as_mut_slice())?;
        }
        for j in 0..n {
            workspace.outer_previous.set(j, x.get(j)?)?;
        }
        let stepped = if m == 0 {
            box_step(problem, x, &workspace.gradient, step_scale)
        } else {
            form_candidate(x, &workspace.gradient, step_scale)
                .and_then(|()| dykstra_project(problem, x, workspace, config, ctx, m))
                .map(|projection| {
                    last_projection = projection;
                    if projection.capped {
                        projection_cap_hits += 1;
                    }
                })
        };
        if let Err(error) = stepped {
            // RFC 078 §3.5: after any error, cancellation included.
            for j in 0..n {
                x.set(j, workspace.outer_previous.get(j)?)?;
            }
            return Err(error);
        }

        executed += 1;
        let mut change = P::Scalar::zero();
        for j in 0..n {
            change = change.max(x.get(j)?.sub(workspace.outer_previous.get(j)?).abs());
        }
        // The gradient at the new point, for the test and the next step.
        problem.gradient_into(x.as_slice(), workspace.gradient.as_mut_slice())?;
        let small_step = change.lte_tolerance(tolerance);
        let last = executed == config.max_iterations;
        let judge = Judge {
            objective: problem,
            x: x.as_slice(),
            gradient: workspace.gradient.as_slice(),
            lower: problem.lower_bounds(),
            upper: problem.upper_bounds(),
            tolerance,
            projection_tolerance: config.projection_tolerance,
            stopped: last || small_step,
            every: false,
            ctx,
        };
        let mut rows = Rows {
            a: problem.constraint_matrix(),
            b: problem.constraint_rhs(),
            prices: workspace.multipliers.as_mut_slice(),
        };
        converged = passes(
            &judge,
            &mut rows,
            step_scale,
            // Free until the next step copies `x` into it.
            workspace.outer_previous.as_mut_slice(),
            workspace.trial_gradient.as_mut_slice(),
            workspace.box_increment.as_mut_slice(),
            &mut last_failed,
        )?;
        // With a `max_objective_gap`, `converged` also needs a bound within
        // it.
        let sizes = workspace.trial_gradient.as_mut_slice();
        let mut found = None;
        if let Some(most) = config.max_objective_gap {
            if converged {
                let gap = judge.bound(&rows, sizes)?;
                converged = gap.is_some_and(|gap| gap <= most);
                found = Some(gap);
            }
        }
        if !converged && small_step {
            let violation = max_constraint_violation(problem, x, m)?;
            stopped_moving = no_progress(
                change.is_zero(),
                small_step,
                violation.lte_tolerance(config.projection_tolerance),
                last_projection.capped,
            );
        }
        if converged || stopped_moving || last {
            bound = match found {
                Some(gap) => gap,
                None => judge.bound(&rows, sizes)?,
            };
        }
        if converged || stopped_moving {
            break;
        }
    }

    let violation = max_constraint_violation(problem, x, m)?;
    let feasible = violation.lte_tolerance(config.projection_tolerance);
    let core = if converged {
        SolveReport::converged_early(executed)
    } else if stopped_moving {
        SolveReport::not_converged_stalled(executed)
    } else {
        SolveReport::not_converged_cap(config.max_iterations)
    };
    // The evidence is observed only where the solve stopped moving.
    let evidence = stopped_moving && infeasibility_evidence_of(feasible, last_projection);
    let report = ConstrainedReport::new(core, projection_cap_hits, violation)
        .with_objective_gap_bound(bound)
        .with_infeasibility_evidence(evidence);
    Ok(ClusterRecord::new(report, checked_scope, finite_evidence))
}

/// The test of `converged` at a projected point: the rows met, and every
/// variable passing with the projection's prices or, at a stopped point, with
/// prices refined on the rows at their limits.
fn passes<P, S>(
    judge: &Judge<'_, P>,
    rows: &mut Rows<'_, P::Constraints, S>,
    step: S,
    trial: &mut [S],
    trial_gradient: &mut [S],
    slopes: &mut [S],
    last_failed: &mut usize,
) -> Result<bool, SolverError>
where
    P: QuadraticProgram<Scalar = S>,
    S: FiniteScalar + MetricScalar + DivisibleScalar + AccumulateScalar,
{
    judge.price_rows(rows, step)?;
    if !rows.met(judge.x, judge.projection_tolerance)? {
        return Ok(false);
    }
    if judge.variables(rows, trial, trial_gradient, last_failed)? {
        return Ok(true);
    }
    if !judge.stopped {
        return Ok(false);
    }
    judge.refine(rows, slopes)?;
    judge.variables(rows, trial, trial_gradient, last_failed)
}

/// A `&self`-safe template adapter erasing a constrained solve into a
/// [`ClusterJob`], as [`crate::BoxJob`] does: it holds
/// only immutable inputs, and each `run_boxed` allocates a local iterate clone
/// and workspace once, before the loop.
///
/// The erased [`BatchItemOutcome`] carries the report a direct call returns, as
/// [`ItemReport::Constrained`], for a problem over no rows too. Callers who need
/// the typed solution directly, rather than the erased [`ClusterSolution`],
/// still use [`solve_constrained`].
pub struct ConstrainedJob<P, S> {
    problem: P,
    initial: DenseVector<S>,
    config: ConstrainedConfig<S>,
}

impl<P, S> ConstrainedJob<P, S> {
    /// Build a job from the problem, a starting iterate, and the config.
    pub fn new(problem: P, initial: DenseVector<S>, config: ConstrainedConfig<S>) -> Self {
        Self {
            problem,
            initial,
            config,
        }
    }
}

impl<P, S> ClusterJob<S> for ConstrainedJob<P, S>
where
    P: QuadraticProgram<Scalar = S> + Send + Sync + 'static,
    S: FiniteScalar + MetricScalar + DivisibleScalar + AccumulateScalar + Send + Sync + 'static,
{
    fn run_boxed(&self, ctx: &ClusterExecutionContext) -> BatchItemOutcome<S> {
        // What the solve checks first, before this sizes anything from the
        // problem.
        if let Err(error) = checked_before_sizing(ctx, self.config.validate()) {
            return BatchItemOutcome::Failed { error };
        }
        let mut x = self.initial.clone();
        let shape = match self.problem.shape() {
            Ok(shape) => shape,
            Err(error) => return BatchItemOutcome::Failed { error },
        };
        let mut workspace = match ConstrainedWorkspace::new(shape.variables, shape.constraints) {
            Ok(w) => w,
            Err(error) => return BatchItemOutcome::Failed { error },
        };
        match solve_constrained(&self.problem, &mut x, &mut workspace, &self.config, ctx) {
            Ok(record) => BatchItemOutcome::finished(
                ClusterSolution::DenseVector(x),
                ItemReport::Constrained(*record.report()),
            ),
            Err(error) => BatchItemOutcome::Failed { error },
        }
    }
}

#[cfg(test)]
mod tests;
