//! RFC 027 S3 — the box/linear-inequality constrained projected first-order
//! cluster kernel and its thin `ClusterJob` adapter.
//!
//! The same algorithm as the device kernel (`loeres-device`'s
//! `solve_constrained_projected_first_order`), over runtime-sized storage:
//! bounded Dykstra over `m + 1` sets (RFC 027 Amendment 3, §0.3.1) — each
//! halfspace `{aᵢᵀx ≤ bᵢ}` is its own set whose increment, always parallel to
//! `aᵢ`, is the scalar multiplier `λᵢ`; the box is the one remaining set, exact
//! `clamp` with its own `n`-length increment. There is no polyhedron-level
//! increment vector. Multipliers persist for the whole projection call (§0.3.2),
//! and the projection converges only when the iterate change, the multiplier
//! change and the terminal constraint violation are all within
//! `projection_tolerance` in the same sweep (§0.3.3).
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
    AccumulateScalar, ContiguousVectorAccessMut, DivisibleScalar, Extent, Fault, FiniteScalar,
    Input, InputFault, MatrixAccess, MetricScalar, Narrowed, QuadraticProgram, SolveReport,
    SolverError, VectorAccess, VectorAccessMut,
};
use loeres_backend_std::DenseVector;

use crate::batch::{BatchItemOutcome, ClusterSolution, ConstrainedBatchDetail};
use crate::fault::{bad_size, invalid, non_finite, require_size};
use crate::model::ProjectedFirstOrderFiniteEvidence;
use crate::model::try_zeros;
use crate::runtime::ClusterValidationPolicy;
use crate::solve::{ClusterExecutionContext, ClusterJob};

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

/// Numeric configuration for the constrained cluster kernel, orthogonal to the
/// RFC 008 orchestration config. Mirrors [`crate::ProjectedFirstOrderConfig`]
/// (both tolerances finite and `> 0`) and adds the inner projection bounds.
#[derive(Clone, Copy, Debug)]
pub struct ConstrainedProjectedConfig<S> {
    /// Maximum outer gradient iterations (`> 0`).
    pub max_iterations: u32,
    /// The outer loop stops when one whole outer step (gradient move plus
    /// projection) moves no coordinate by more than this; finite, `> 0`.
    ///
    /// It bounds how far the point moved in the last step, **not** the distance
    /// to the minimizer or the objective gap. A smaller value is a stricter
    /// test, and still no bound: see [`loeres::SolveStatus::Converged`].
    pub tolerance: S,
    /// Maximum Dykstra sweeps per outer-iteration projection (`> 0`).
    ///
    /// **The cap must suit `projection_tolerance`.** Dykstra converges linearly
    /// at a rate set by the angles between constraint normals, so tight
    /// tolerances need far more sweeps than loose ones (roughly 2700 at `1e-12`
    /// on the review-054 polytope). There is no default; a cap that is too small
    /// is not an error, it is reported as `projection_cap_hits > 0`. The
    /// violation of a cut-off projection can still be `0`.
    pub projection_max_sweeps: u32,
    /// Inner convergence tolerance (finite, `> 0`): a projection is converged
    /// only when, in one sweep, the iterate's change, the multipliers' change
    /// and the terminal constraint violation are all within it (§0.3.3). An
    /// outer step within `tolerance` reads `Converged` only if the violation is
    /// within it too, and `infeasibility_evidence` is set only if it is not.
    ///
    /// Nothing else is checked against it: it is no bound on the distance to
    /// the exact projection, or to the minimizer.
    pub projection_tolerance: S,
}

impl<S: FiniteScalar + MetricScalar> ConstrainedProjectedConfig<S> {
    /// Validate the numeric configuration.
    ///
    /// # Errors
    /// [`SolverError::InvalidInput`] for a zero cap or a non-positive tolerance;
    /// [`SolverError::NonFiniteInput`] for a non-finite tolerance.
    pub fn validate(&self) -> Result<(), SolverError> {
        if self.max_iterations == 0 {
            return Err(invalid(Input::MaxIterations, Fault::NotPositive));
        }
        if self.projection_max_sweeps == 0 {
            return Err(invalid(Input::ProjectionMaxSweeps, Fault::NotPositive));
        }
        for (input, tolerance) in [
            (Input::Tolerance, self.tolerance),
            (Input::ProjectionTolerance, self.projection_tolerance),
        ] {
            if !tolerance.is_finite() {
                return Err(SolverError::NonFiniteInput(non_finite(input)));
            }
            if tolerance <= S::zero() {
                return Err(invalid(input, Fault::NotPositive));
            }
        }
        Ok(())
    }
}

/// Reusable scratch for the constrained cluster kernel, sized to `(n, m)` and
/// allocated once at construction; the solve loop never allocates.
///
/// Five buffers, matching the device workspace's `3N + 2M` (RFC 027 §11.4):
/// `gradient`, `outer_previous` and `box_increment` (each `n`), and
/// `multipliers` and `row_norms_sq` (each `m`). `outer_previous` must survive
/// unchanged across every sweep of a projection so the outer criterion can
/// compare the final iterate against it (RFC 016's criterion, unchanged);
/// `gradient`'s role ends once the candidate is formed, so the projection
/// reuses it as the per-sweep "iterate before this sweep" snapshot. `m` may be
/// zero, in which case the two `m`-length buffers are empty.
#[derive(Clone, Debug)]
pub struct ClusterConstrainedWorkspace<S> {
    gradient: DenseVector<S>,
    outer_previous: DenseVector<S>,
    box_increment: DenseVector<S>,
    multipliers: Vec<S>,
    row_norms_sq: Vec<S>,
}

impl<S: FiniteScalar + MetricScalar> ClusterConstrainedWorkspace<S> {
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

/// Typed solve outcome: the terminal report, honest validation evidence (as
/// [`crate::ProjectedFirstOrderSolveRecord`]), and the two fields RFC 027
/// §11.3 requires so the kernel never claims feasibility it did not verify.
///
/// `#[non_exhaustive]` (RFC 034 Amendment 3): outside this crate the record is
/// read, never constructed by struct literal or destructured without `..`, so a
/// future field is not a source break again. Every field is still public.
#[derive(Clone, Copy, Debug)]
#[non_exhaustive]
pub struct ConstrainedSolveRecord<S> {
    /// Terminal report (RFC 014).
    pub report: SolveReport,
    /// Outer iterations whose Dykstra projection hit `projection_max_sweeps`
    /// without converging.
    pub projection_cap_hits: u32,
    /// `max(0, maxᵢ(aᵢᵀx − bᵢ))` at the returned iterate (zero when `m = 0`;
    /// box violation is zero by construction). Over `f32` and `f64` it is
    /// computed in rounded arithmetic, so `0` can hide a violation that is small
    /// beside a row's terms.
    pub max_constraint_violation: S,
    /// A **heuristic observation** that the polyhedron may be empty (RFC 034
    /// Amendment 2); not a status and not a proof. Set only at an outer step within
    /// `tolerance` whose final projection hit `projection_max_sweeps`, when the cap was at
    /// least 64 sweeps, `max|λ|` at the final sweep was at least 1.9 times its value
    /// at the midpoint sweep, the terminal violation was not shrinking between the
    /// two, and the violation exceeds `projection_tolerance`.
    ///
    /// It is wrong in **both** directions. It misses most weakly infeasible systems
    /// (on random infeasible polytopes it is set for 15% to 45% of them, depending
    /// on the cap, and for about 86% of the strongly infeasible ones at a cap of
    /// 3000), and it can be set on a *feasible* problem whose projection would need
    /// far more than the cap to converge (about `3e-5` of random feasible
    /// near-(anti)parallel trials, `2e-4` of thin slivers). No signal computed inside
    /// the cap separates a feasible wedge that needs `10^7` sweeps from an infeasible
    /// system. The batch seam carries this too, via
    /// [`BatchItemOutcome::constrained_detail`](crate::BatchItemOutcome::constrained_detail)
    /// (RFC 042), unweakened.
    pub infeasibility_evidence: bool,
    /// Structural/finite scopes verified directly.
    pub checked_scope: ValidationScope,
    /// How the finite invariant was discharged.
    pub finite: ProjectedFirstOrderFiniteEvidence,
}

fn scan_vector<V>(vector: &V, input: Input) -> Result<(), SolverError>
where
    V: VectorAccess,
    V::Scalar: FiniteScalar,
{
    for index in 0..vector.len() {
        if !vector.get(index)?.is_finite() {
            let fault = non_finite(input).at_element(index);
            return Err(SolverError::NonFiniteInput(fault));
        }
    }
    Ok(())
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

fn poll_cancelled(ctx: &ClusterExecutionContext, index: u32) -> bool {
    let poll = ctx.poll_interval();
    (poll == 0 || index % poll == 0) && ctx.is_cancelled()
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
    P: QuadraticProgram<S>,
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
        match S::narrow_up(S::wide_sub(dot, b.get(i)?)) {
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
    workspace: &mut ClusterConstrainedWorkspace<S>,
    config: &ConstrainedProjectedConfig<S>,
    ctx: &ClusterExecutionContext,
    m: usize,
) -> Result<Projection, SolverError>
where
    P: QuadraticProgram<S>,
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
            let bi = b.get(i)?;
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
            let (loj, hij) = (lo.get(j)?, hi.get(j)?);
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

        if change.lte_tolerance(tolerance)
            && lambda_change.lte_tolerance(tolerance)
            && max_constraint_violation(problem, x, m)?.lte_tolerance(tolerance)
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

/// The report for a *stationary* outer step, which is where RFC 027 §0.5.1 and
/// RFC 033 decide the status: **`converged`** when the iterate is feasible and the
/// final projection was not cut off by its cap, otherwise `NotConverged` with
/// `NoProgress`. RFC 034 Amendment 2: the status is *never* `Infeasible` — there is
/// no such status — and it does not depend on the evidence below.
fn stationary_report(
    feasible: bool,
    last: Projection,
    executed: u32,
    converged: SolveReport,
) -> SolveReport {
    if feasible && !last.capped {
        converged
    } else {
        SolveReport::not_converged_stalled(executed)
    }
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
    P: QuadraticProgram<S>,
    S: FiniteScalar + MetricScalar + AccumulateScalar,
{
    let (lo, hi) = (problem.lower_bounds(), problem.upper_bounds());
    for j in 0..x.len() {
        let (gj, loj, hij) = (gradient.get(j)?, lo.get(j)?, hi.get(j)?);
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
/// violation with `projection_cap_hits > 0`. `Converged` requires three things
/// together: the violation, as computed, is within `projection_tolerance`
/// (RFC 027 §0.5.1), the outer step is within `tolerance`, and the final outer
/// iteration's projection returned without hitting `projection_max_sweeps`
/// (RFC 033). An outer step within `tolerance` that fails the first or the third
/// reports `NotConverged` with `NoProgress`. `projection_cap_hits` still counts every
/// capped projection; only the final one decides the status.
///
/// # Errors
/// Structural/validation failures per RFC 016 §3.7, plus
/// [`SolverError::InvalidInput`] for an all-zero constraint row and
/// [`SolverError::Overflow`] for a constraint row whose squared norm overflows;
/// in-loop non-finite values map to [`SolverError::NumericalDomain`].
///
/// A value that does not fit the scalar is [`SolverError::Overflow`], never a
/// clamped number (RFC 077), and a non-zero row whose squared norm rounds to
/// zero is [`SolverError::NumericalDomain`]. After any error, cancellation
/// included, `x` holds the last completed outer iterate, or the initial guess,
/// never a candidate awaiting projection (RFC 078 §3.5).
///
/// # What this does not claim (RFC 027 §11.6)
///
/// - LP is expressible (`Q = 0`), without a convergence guarantee. A converged
///   result need not be optimal: it says the last step moved no coordinate by
///   more than `tolerance`, which a small `step_scale · |c|` meets far from the
///   optimum (RFC 039 measured none sub-optimal at a tolerance of `1e-10`).
///   The projection's sweep cap can bind, or, for a wide box and a small step
///   scale, the outer iteration cap can, with **zero** `projection_cap_hits` in
///   that case; scale the step to the problem's extent to clear it (RFC 039).
/// - Infeasibility is not detected as a status. A set with no point that meets
///   every row within `projection_tolerance` is reported as `NotConverged`, with
///   a positive violation that does not shrink as `projection_max_sweeps` is
///   raised. One that is empty by less than that can read `Converged`. It can
///   also end in [`SolverError::Overflow`] or [`SolverError::NumericalDomain`]:
///   the multipliers grow at every sweep and can leave the scalar's range, over
///   `Q32` at a large enough cap, over `f32` and `f64` only at extreme
///   magnitudes. The record's `infeasibility_evidence` is a heuristic hint, wrong in
///   both directions (RFC 034 Amendment 2): see its documentation for the measured
///   rates and the reason.
/// - The projection is inexact by design. Dykstra converges linearly at a rate
///   set by the angles between constraint normals; nearly parallel constraints
///   can make the inner cap bind routinely. `projection_max_sweeps` has no
///   default and must suit `projection_tolerance`.
/// - **`Converged` is no proof of a minimum.** A projection stops on how little
///   one sweep moved, so it can meet its test far from the true projection.
/// - The step is bounded, not chosen for you (RFC 032). For symmetric positive
///   semidefinite `Q`: `step_scale ≥ 2/L` (`L = maxᵢ Qᵢᵢ ≤ λ_max`) can diverge
///   and is rejected as [`SolverError::InvalidInput`], also where a bound would
///   have held it; `step_scale < 2/U` (`U = maxᵢ Σⱼ|Qᵢⱼ| ≥ λ_max`) converges
///   with an exact projection, which this one is not, so no convergence claim is
///   made; the band `2/U ≤ step_scale < 2/L` is accepted. See
///   `QuadraticProgram::curvature_bounds` and `suggested_step_scale`. No numeric
///   convergence rate is claimed.
/// - Over `f32` and `f64` the violation is computed in rounded arithmetic, which
///   can hide one that is small beside a row's terms. Over `Q32` each row is
///   rounded up.
/// - `Q` symmetric positive semidefinite is a caller precondition, not verified.
/// - Device and cluster results agree within tolerance, not bitwise (RFC 013).
pub fn solve_constrained_projected_first_order_dyn<P, S>(
    problem: &P,
    step_scale: S,
    x: &mut DenseVector<S>,
    workspace: &mut ClusterConstrainedWorkspace<S>,
    config: &ConstrainedProjectedConfig<S>,
    ctx: &ClusterExecutionContext,
) -> Result<ConstrainedSolveRecord<S>, SolverError>
where
    P: QuadraticProgram<S>,
    S: FiniteScalar + MetricScalar + DivisibleScalar + AccumulateScalar,
{
    if ctx.is_cancelled() {
        return Err(SolverError::Cancelled);
    }
    config.validate()?;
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
    if !step_scale.is_finite() {
        return Err(SolverError::NonFiniteInput(non_finite(Input::Step)));
    }
    if step_scale <= S::zero() {
        return Err(invalid(Input::Step, Fault::NotPositive));
    }

    // (b) Finite scans — policy-governed.
    let finite_evidence = match ctx.validation_policy() {
        ClusterValidationPolicy::TrustedByCaller(t)
            if t.scope.contains(ValidationScope::FINITE) =>
        {
            ProjectedFirstOrderFiniteEvidence::Trusted(t)
        }
        _ => ProjectedFirstOrderFiniteEvidence::Scanned,
    };
    let finite_trusted = matches!(
        finite_evidence,
        ProjectedFirstOrderFiniteEvidence::Trusted(_)
    );
    if !finite_trusted {
        scan_vector(problem.linear_term(), Input::LinearTerm)?;
        scan_matrix(problem.hessian(), Input::Hessian)?;
        scan_vector(problem.lower_bounds(), Input::LowerBound)?;
        scan_vector(problem.upper_bounds(), Input::UpperBound)?;
        if m > 0 {
            scan_matrix(problem.constraint_matrix(), Input::ConstraintMatrix)?;
            scan_vector(problem.constraint_rhs(), Input::ConstraintRhs)?;
        }
        scan_vector(x, Input::Start)?;
    }

    // RFC 032: a step at or above 2/L, with L = max diag(Q) <= lambda_max, is
    // one that can diverge. The indeterminate band 2/U <= step < 2/L is NOT
    // rejected. The test is `step * L >= 2` (the same test for L > 0, no division;
    // never true for L = 0), computed as `2 − step·L ≤ 0`, so neither the product
    // nor the 2 has to fit the scalar: exactly over Q32, in rounded arithmetic
    // over f32 and f64. An O(n) scan; a NaN diagonal under trust makes the
    // comparison false and is left to the hot loop, as before this rule.
    {
        let hessian = problem.hessian();
        let mut largest_diagonal = S::zero();
        for j in 0..n {
            largest_diagonal = largest_diagonal.max(hessian.get(j, j)?);
        }
        let two = S::wide_add(S::one().widen(), S::one());
        let divergent = match S::narrow_up(S::wide_sub_product(two, step_scale, largest_diagonal)) {
            Narrowed::Within(room) => room <= S::zero(),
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
            let (l, h) = (lo.get(j)?, hi.get(j)?);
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
            let mut accumulated = S::zero().widen();
            let mut all_zero = true;
            for j in 0..n {
                let aij = a.get(i, j)?;
                all_zero &= aij.is_zero();
                accumulated = S::wide_add_product(accumulated, aij, aij);
            }
            let sum_sq = within(S::narrow(accumulated))?;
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
            if sum_sq <= S::zero() {
                return Err(SolverError::NumericalDomain);
            }
            set_slot(&mut workspace.row_norms_sq, i, sum_sq)?;
        }
    }

    let checked_scope = if finite_trusted {
        ValidationScope::PROBLEM_CONFIG
    } else {
        ValidationScope::PROBLEM_CONFIG.union(ValidationScope::FINITE)
    };

    let mut projection_cap_hits: u32 = 0;
    let mut executed: u32 = 0;
    while executed < config.max_iterations {
        if poll_cancelled(ctx, executed) {
            return Err(SolverError::Cancelled);
        }
        for j in 0..n {
            workspace.outer_previous.set(j, x.get(j)?)?;
        }
        problem.gradient_into(x, &mut workspace.gradient)?;

        // What *this* iteration's projection reported (RFC 033: capped; RFC 034:
        // multipliers diverging); read only at the early exit, where this is the
        // final iteration. `m = 0` has no inner projection, so it never caps.
        let mut last_projection = Projection {
            capped: false,
            infeasibility_evidence: false,
        };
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
        let mut change = S::zero();
        for j in 0..n {
            change = change.max(x.get(j)?.sub(workspace.outer_previous.get(j)?).abs());
        }
        if change.lte_tolerance(config.tolerance) {
            // RFC 027 §0.5.1: a stationary outer step is `Converged` only at a
            // feasible iterate; a capped projection has a fixed point even when
            // the polyhedron is empty. RFC 033: and only when the projection that
            // produced it was not capped, since a capped projection returns a
            // feasible point that need not be *the* projection.
            let violation = max_constraint_violation(problem, x, m)?;
            let feasible = violation.lte_tolerance(config.projection_tolerance);
            let report = stationary_report(
                feasible,
                last_projection,
                executed,
                SolveReport::converged_early(executed),
            );
            return Ok(ConstrainedSolveRecord {
                report,
                projection_cap_hits,
                max_constraint_violation: violation,
                infeasibility_evidence: infeasibility_evidence_of(feasible, last_projection),
                checked_scope,
                finite: finite_evidence,
            });
        }
    }
    Ok(ConstrainedSolveRecord {
        report: SolveReport::not_converged_cap(config.max_iterations),
        projection_cap_hits,
        max_constraint_violation: max_constraint_violation(problem, x, m)?,
        // Not stationary: nothing about the projection's dual is claimed
        // (Amendment 1 §0.1.5).
        infeasibility_evidence: false,
        checked_scope,
        finite: finite_evidence,
    })
}

/// A `&self`-safe template adapter erasing a constrained solve into a
/// [`ClusterJob`], as [`crate::ClusterProjectedFirstOrderJob`] does: it holds
/// only immutable inputs, and each `run_boxed` allocates a local iterate clone
/// and workspace once, before the loop.
///
/// The erased [`BatchItemOutcome`] carries `projection_cap_hits`,
/// `max_constraint_violation` and `infeasibility_evidence` too, via
/// [`BatchItemOutcome::constrained_detail`] (RFC 042) — `None` when the
/// problem had no linear inequalities. Callers who need the typed solution
/// directly, rather than the erased [`ClusterSolution`], still use
/// [`solve_constrained_projected_first_order_dyn`].
pub struct ClusterConstrainedJob<P, S> {
    problem: P,
    step_scale: S,
    initial: DenseVector<S>,
    config: ConstrainedProjectedConfig<S>,
}

impl<P, S> ClusterConstrainedJob<P, S> {
    /// Build a job from the problem, its step scale, a starting iterate, and the
    /// numeric config.
    pub fn new(
        problem: P,
        step_scale: S,
        initial: DenseVector<S>,
        config: ConstrainedProjectedConfig<S>,
    ) -> Self {
        Self {
            problem,
            step_scale,
            initial,
            config,
        }
    }
}

impl<P, S> ClusterJob<S> for ClusterConstrainedJob<P, S>
where
    P: QuadraticProgram<S> + Send + Sync + 'static,
    S: FiniteScalar + MetricScalar + DivisibleScalar + AccumulateScalar + Send + Sync + 'static,
{
    fn run_boxed(&self, ctx: &ClusterExecutionContext) -> BatchItemOutcome<S> {
        let mut x = self.initial.clone();
        let shape = match self.problem.shape() {
            Ok(shape) => shape,
            Err(error) => return BatchItemOutcome::Failed { error },
        };
        let mut workspace =
            match ClusterConstrainedWorkspace::new(shape.variables, shape.constraints) {
                Ok(w) => w,
                Err(error) => return BatchItemOutcome::Failed { error },
            };
        match solve_constrained_projected_first_order_dyn(
            &self.problem,
            self.step_scale,
            &mut x,
            &mut workspace,
            &self.config,
            ctx,
        ) {
            Ok(record) => BatchItemOutcome::Solved {
                solution: ClusterSolution::DenseVector(x),
                report: record.report,
                // `shape.constraints` is the row count `m`: zero means the
                // problem had no linear inequalities at all, distinct from
                // having some that were all satisfied (RFC 042 §2.1).
                constrained: (shape.constraints > 0).then_some(ConstrainedBatchDetail {
                    projection_cap_hits: record.projection_cap_hits,
                    max_constraint_violation: record.max_constraint_violation,
                    infeasibility_evidence: record.infeasibility_evidence,
                }),
            },
            Err(error) => BatchItemOutcome::Failed { error },
        }
    }
}

#[cfg(test)]
mod tests;
