//! Box/linear-inequality constrained projected first-order device kernel
//! (RFC 027 §11.3–§11.5).
//!
//! Extends the RFC 006 kernel to `lo ≤ x ≤ hi, Ax ≤ b` via a bounded Dykstra
//! projection over `m + 1` sets (RFC 027 Amendment 3, §0.3.1): each halfspace
//! `{aᵢᵀx ≤ bᵢ}` is its own Dykstra set, whose increment is always parallel to
//! `aᵢ` and so is stored as the single scalar `λᵢ` (Hildreth's method *is*
//! Dykstra applied to halfspaces); the box is the one remaining set, solved by
//! exact `clamp` with its own `n`-length increment vector (RFC 027 §11.2;
//! architect review 043 R1: never a bare clamp inside the sweep). There is no
//! polyhedron-level increment vector. `m = 0` is not a case this
//! kernel handles: a device problem with no inequalities uses the RFC 006
//! entrypoint instead (RFC 027 §0.2.4), and `M ≥ 1` is const-asserted.
//!
//! Consumes [`loeres::QuadraticProgram`] directly — the blanket-implemented
//! core contract, the same the cluster solves. The contract carries no step, so
//! it is [`ConstrainedConfig::step`](loeres::ConstrainedConfig), not sourced
//! from `problem` (RFC 027 §0.2.1: the adapter from a `QuadraticProgram` to a
//! kernel is this function itself).

use loeres::validation::ValidationScope;
use loeres::{
    AccumulateScalar, ConstrainedConfig, ConstrainedReport, DivisibleScalar, Extent, Fault,
    FiniteScalar, Input, InputFault, MatrixAccess, MetricScalar, Narrowed, QuadraticProgram,
    SolveReport, SolverError, VectorAccess, VectorAccessMut,
};
use loeres_backend_static::array::FixedVector;
use loeres_backend_static::workspace::WorkspaceFootprint;

use super::stopping::{Judge, Rows};
use crate::boundary::{require_ordered, require_size, scan_slice, uniform_step};
use crate::config::TimingMode;
use crate::workspace::DeviceWorkspace;

/// An input of `fault`'s kind that breaks a rule.
#[inline]
const fn invalid(input: Input, fault: Fault) -> SolverError {
    SolverError::InvalidInput(InputFault::new(input, fault))
}

/// A value of a matrix that is not finite, before the solve.
#[inline]
const fn non_finite_entry(input: Input, row: usize, column: usize) -> SolverError {
    SolverError::NonFiniteInput(InputFault::new(input, Fault::NotFinite).at_entry(row, column))
}

/// One element of a slice whose length the boundary has checked.
#[inline]
fn slot<S: Copy>(values: &[S], index: usize) -> Result<S, SolverError> {
    values
        .get(index)
        .copied()
        .ok_or(SolverError::InternalInvariantViolation)
}

/// The value, or [`SolverError::Overflow`] if it is outside the scalar's range.
#[inline]
fn within<S>(narrowed: Narrowed<S>) -> Result<S, SolverError> {
    match narrowed {
        Narrowed::Within(value) => Ok(value),
        Narrowed::Above | Narrowed::Below => Err(SolverError::Overflow),
    }
}

/// Scratch workspace for the constrained projected first-order kernel.
///
/// `M ≥ 1` is const-asserted (RFC 027 §0.2.4): a device problem with no
/// inequalities is `BoxWorkspace` and the RFC 006 entrypoint,
/// never an `M = 0` instantiation of this type.
///
/// Footprint is `(4N + 2M)·size_of::<S>() + header`: four `N`-length buffers —
/// `gradient`, `outer_previous`, the box increment and `trial_gradient` — and
/// two `M`-length ones. `outer_previous` must survive unchanged across every
/// sweep of a projection, so that the change of the step can be measured
/// against it; `gradient`'s role ends once the candidate is formed, so
/// `dykstra_project` reuses it as the per-sweep "iterate before this sweep"
/// snapshot. After the step, the test of `converged` uses `outer_previous` and
/// the box increment as its scratch, and turns the multipliers into prices.
pub struct ConstrainedWorkspace<S, const N: usize, const M: usize> {
    /// `∇f(x)` scratch at the top of each outer iteration; reused as the
    /// per-Dykstra-sweep "iterate before this sweep" snapshot once its
    /// gradient role is done for that iteration (see [`dykstra_project`]).
    gradient: FixedVector<S, N>,
    /// The outer iterate before the current outer gradient step, held fixed
    /// for the whole projection.
    outer_previous: FixedVector<S, N>,
    /// Dykstra increment for the box set, persisted across projection sweeps
    /// within one outer iteration and reset to zero at the start of each.
    box_increment: FixedVector<S, N>,
    /// Hildreth multipliers `λᵢ` — the per-halfspace Dykstra increments (each
    /// increment is `λᵢ·aᵢ`, parallel to `aᵢ`, so a scalar suffices; RFC 027
    /// §0.3.1). Reset to zero **once per projection call**, never per sweep:
    /// resetting them per sweep discards the state that makes the scheme
    /// Dykstra (§0.3.2). They do not persist between outer iterations, each of
    /// which projects a fresh candidate.
    multipliers: FixedVector<S, M>,
    /// Precomputed, boundary-validated `‖aᵢ‖²`, computed once per solve.
    row_norms_sq: FixedVector<S, M>,
    /// The gradient at a point the test of `converged` moves one variable to.
    trial_gradient: FixedVector<S, N>,
}

impl<S: Copy, const N: usize, const M: usize> ConstrainedWorkspace<S, N, M> {
    /// A workspace whose six buffers hold `value` throughout.
    ///
    /// The value does not matter: every buffer is overwritten before it is read
    /// (overwrite-on-use, RFC 005 §7). `const`, so a workspace can live in a
    /// `static`.
    #[inline]
    pub const fn filled(value: S) -> Self {
        const {
            assert!(
                M > 0,
                "ConstrainedWorkspace requires M > 0; a device problem with \
                 no inequalities uses `solve_box` (RFC 027 §0.2.4)"
            );
        }
        Self {
            gradient: FixedVector::from_array([value; N]),
            outer_previous: FixedVector::from_array([value; N]),
            box_increment: FixedVector::from_array([value; N]),
            multipliers: FixedVector::from_array([value; M]),
            row_norms_sq: FixedVector::from_array([value; M]),
            trial_gradient: FixedVector::from_array([value; N]),
        }
    }
}

impl<S, const N: usize, const M: usize> DeviceWorkspace for ConstrainedWorkspace<S, N, M> {
    #[inline]
    fn reset_for_entry(&mut self) {
        // Nothing to reset here: every buffer is zeroed, or otherwise
        // overwritten, where it is first used within a solve. `dykstra_project`
        // zeroes the box increment and the multipliers at the start of every
        // call, and boundary validation overwrites `row_norms_sq` before the
        // loop reads it.
    }
}

impl<S, const N: usize, const M: usize> WorkspaceFootprint for ConstrainedWorkspace<S, N, M> {
    #[inline]
    fn footprint_bytes() -> usize {
        core::mem::size_of::<Self>()
    }
}

/// Zero every coordinate of an owned fixed vector, without indexing.
#[inline]
fn zero_in_place<S: FiniteScalar, const K: usize>(v: &mut FixedVector<S, K>) {
    for value in v.as_mut_slice() {
        *value = S::zero();
    }
}

/// Copy `src` into `dst`, without indexing. Same-length `FixedVector`s by
/// construction (shared `K`), so no bounds check is needed.
#[inline]
fn copy_in_place<S: Copy, const K: usize>(dst: &mut FixedVector<S, K>, src: &FixedVector<S, K>) {
    for (d, &s) in dst.as_mut_slice().iter_mut().zip(src.as_slice()) {
        *d = s;
    }
}

/// Boundary validation (RFC 027 §11.5), structural and always run, never
/// skippable, in one order with the cluster's (RFC 082): the configuration; the
/// sizes, the program's parts, then `x`, then the workspace; `c`, `Q`, the
/// bounds, `A`, `b` and `x` finite; no diagonal entry of `Q` negative; the
/// step-size test; `lo ≤ hi`; no row of `A` all zero, each norm representable;
/// the problem's own check. Writes the precomputed `‖aᵢ‖²` into
/// `workspace.row_norms_sq` and returns the step.
///
/// `Q` symmetry/positive-semidefiniteness is a caller precondition on a device,
/// never checked here (RFC 027 §11.5, RFC 081 §7). The loop consumes the
/// gradient only through [`QuadraticProgram`]'s own oracle; `c` and `Q` are
/// read here to refuse, by name, a value the caller wrote that is not finite
/// (RFC 082 §3.5).
fn validate_boundary<P, S, const N: usize, const M: usize>(
    problem: &P,
    x: &FixedVector<S, N>,
    config: &ConstrainedConfig<S>,
    workspace: &mut ConstrainedWorkspace<S, N, M>,
) -> Result<S, SolverError>
where
    P: QuadraticProgram<Scalar = S>,
    S: FiniteScalar + MetricScalar + DivisibleScalar + AccumulateScalar,
{
    config.validate()?;
    let step = uniform_step(config.step)?;

    let shape = problem.shape()?;
    require_size(Input::Start, Extent::Length, shape.variables, N)?;
    require_size(Input::Workspace, Extent::Constraints, shape.constraints, M)?;

    scan_slice(problem.linear_term(), Input::LinearTerm)?;
    let q = problem.hessian();
    for i in 0..N {
        for j in 0..N {
            if !q.get(i, j)?.is_finite() {
                return Err(non_finite_entry(Input::Hessian, i, j));
            }
        }
    }
    let lo = problem.lower_bounds();
    let hi = problem.upper_bounds();
    scan_slice(lo, Input::LowerBound)?;
    scan_slice(hi, Input::UpperBound)?;
    let a = problem.constraint_matrix();
    for i in 0..M {
        for j in 0..N {
            if !a.get(i, j)?.is_finite() {
                return Err(non_finite_entry(Input::ConstraintMatrix, i, j));
            }
        }
    }
    scan_slice(problem.constraint_rhs(), Input::ConstraintRhs)?;
    scan_slice(x.as_slice(), Input::Start)?;

    // `Q`'s size and diagonal (RFC 081 §7); `c` and `Q` are scanned above.
    problem.check_convexity(ValidationScope::FINITE, &mut [])?;

    // After the scans: an entry of `Q` that is not finite is not a step too
    // large.
    reject_step_over_two_over_l(problem, step, N)?;
    require_ordered(lo, hi)?;

    for i in 0..M {
        let mut accumulated = S::zero().widen();
        let mut sum_sq = S::zero();
        let mut all_zero = true;
        for j in 0..N {
            let aij = a.get(i, j)?;
            all_zero &= aij.is_zero();
            accumulated = S::wide_add_product(accumulated, aij, aij);
            // A sum of squares only grows, so a partial sum past the range
            // means the norm is past it too.
            sum_sq = within(S::narrow(accumulated))?;
            if !sum_sq.is_finite() {
                return Err(SolverError::Overflow);
            }
        }
        // The all-zero row §13/§0.2.6 requires to be `InvalidInput` — a
        // zero-*row matrix* (m = 0) is a different, valid case this kernel
        // never sees (M >= 1 is const-asserted).
        if all_zero {
            let fault = InputFault::new(Input::ConstraintMatrix, Fault::ZeroRow).at_row(i);
            return Err(SolverError::InvalidInput(fault));
        }
        // A row that is not zero, whose norm rounds to zero, cannot be
        // projected onto (RFC 077 §4.2).
        if sum_sq <= S::zero() {
            return Err(SolverError::NumericalDomain);
        }
        workspace.row_norms_sq.set(i, sum_sq)?;
    }

    problem.validate()?;
    Ok(step)
}

/// RFC 032: reject `step_scale ≥ 2/L`, where `L = maxᵢ Qᵢᵢ ≤ λ_max(Q)`.
///
/// `α ≥ 2/L` implies `α ≥ 2/λ_max`, where the gradient step can diverge. A box
/// may hold such a step; it is refused all the same. The band `2/U ≤ α < 2/L`
/// (with `U` the Gershgorin bound) is **not** rejected: neither bound decides it,
/// and refusing it would refuse usable steps.
///
/// Written as `α·L ≥ 2`, which is the same test for `L > 0` without a division,
/// and never fires for `L = 0` (no curvature). It is computed as `2 − α·L ≤ 0`,
/// so neither the product nor the `2` has to fit the scalar: exactly over `Q32`,
/// in rounded arithmetic over `f32` and `f64`. An `O(n)` diagonal scan. The
/// caller has already refused a `Q` that is not finite.
fn reject_step_over_two_over_l<P, S>(
    problem: &P,
    step_scale: S,
    n: usize,
) -> Result<(), SolverError>
where
    P: QuadraticProgram<Scalar = S>,
    S: FiniteScalar + MetricScalar + AccumulateScalar,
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
    Ok(())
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

/// `infeasibility_evidence` for a solve that stopped on `NoProgress` (RFC 034 Amendment 2;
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

/// Whether `mode` runs the full count of both loops.
#[inline]
fn runs_every_step(mode: TimingMode) -> bool {
    match mode {
        TimingMode::EarlyExitAllowed => false,
        #[cfg(feature = "constant-iteration")]
        TimingMode::ConstantIteration => true,
    }
}

/// Run the bounded Dykstra projection `x ← Π_C(x)` where `C = {lo ≤ x ≤ hi}
/// ∩ {Ax ≤ b}` (RFC 027 §11.2, §11.3, Amendment 3), mutating `x` in place.
/// Resets the box increment and the multipliers to zero at the start of every
/// call — each call projects a fresh candidate, and Dykstra's increments are
/// internal to that one projection, not carried between outer iterations.
///
/// Dykstra over `m + 1` sets (§0.3.1): each sweep visits every halfspace once,
/// then the box. For halfspace `i` with `λᵢ` its current increment coefficient
/// (increment `λᵢ·aᵢ`), the Dykstra step is `y = x + λᵢaᵢ`, `x ← Pᵢ(y)`,
/// `λᵢ ← max(0, (aᵢᵀy − bᵢ)/‖aᵢ‖²)`, which simplifies to `λᵢ' = max(0, λᵢ +
/// (aᵢᵀx − bᵢ)/‖aᵢ‖²)` and `x ← x − (λᵢ' − λᵢ)aᵢ`. The box step is the same
/// with its own vector increment. One cyclic pass per sweep is correct in this
/// formulation because each halfspace projection within the pass is exact.
///
/// Converged only when, in the same sweep, `maxⱼ|Δxⱼ|`, `maxᵢ|Δλᵢ|` **and** the
/// terminal constraint violation are all within `projection_tolerance`
/// (§0.3.3), and every row with `λᵢ > 0` is that near its limit, or as near as
/// rounding explains (RFC 081 §0.7). That last is taken as met where the sweep
/// changed neither `x` nor a multiplier: every later sweep would repeat it
/// (§0.8). The violation pass is evaluated only in a sweep where the first two
/// already hold, and the rows held only where it passes and something changed.
/// Reports whether the sweep cap bound without that happening,
/// and whether the multipliers were diverging at the end of a capped run
/// (RFC 034).
///
/// Under `ConstantIteration` (RFC 078 §3.4) every sweep runs and visits every
/// row, the criterion is computed, all of it and over every row whatever its
/// multiplier, at the final sweep only, and the projection is capped when it is
/// not met there.
///
/// `workspace.gradient` is reused here as the "iterate before this sweep"
/// snapshot: its gradient role for this outer iteration is over by the time
/// this function is called (the candidate has already been formed from it),
/// and it is not read again until the next outer iteration's
/// `gradient_into` overwrites it fresh. `outer_previous` is not reused this
/// way because it must survive unchanged across every sweep of this call.
fn dykstra_project<P, S, const N: usize, const M: usize>(
    problem: &P,
    x: &mut FixedVector<S, N>,
    workspace: &mut ConstrainedWorkspace<S, N, M>,
    config: &ConstrainedConfig<S>,
    every_sweep: bool,
) -> Result<Projection, SolverError>
where
    P: QuadraticProgram<Scalar = S>,
    S: FiniteScalar + MetricScalar + DivisibleScalar + AccumulateScalar,
{
    zero_in_place(&mut workspace.box_increment);
    zero_in_place(&mut workspace.multipliers);

    let lo = problem.lower_bounds();
    let hi = problem.upper_bounds();
    let a = problem.constraint_matrix();
    let b = problem.constraint_rhs();

    let mut cap_hit = true;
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
        // `workspace.gradient` now holds x-before-this-sweep (see doc above).
        copy_in_place(&mut workspace.gradient, x);

        // --- one cyclic Hildreth pass over the halfspaces ---
        let mut lambda_change = S::zero();
        for i in 0..M {
            let mut dot = S::zero().widen();
            for j in 0..N {
                dot = S::wide_add_product(dot, a.get(i, j)?, x.get(j)?);
            }
            let bi = slot(b, i)?;
            if !bi.is_finite() {
                return Err(SolverError::NumericalDomain);
            }
            let old_lambda = workspace.multipliers.get(i)?;
            let residual = match S::narrow(S::wide_sub(dot, bi)) {
                Narrowed::Within(residual) => Some(residual),
                // Satisfied by more than the range holds, with no increment to
                // undo: the projection onto this halfspace is the identity.
                // Constant iteration visits the row all the same, and shifts it
                // by zero (RFC 078 §3.4).
                Narrowed::Below if old_lambda.is_zero() => {
                    if !every_sweep {
                        continue;
                    }
                    None
                }
                Narrowed::Below | Narrowed::Above => return Err(SolverError::Overflow),
            };
            let norm_sq = workspace.row_norms_sq.get(i)?;
            // RFC 027 §11.2: `x − aᵢ·max(0,(aᵢᵀx − bᵢ)/‖aᵢ‖²)` — the shift is
            // `+residual / norm_sq` (∂g/∂λᵢ = residual; the stationary shift
            // solves `residual − Δλᵢ·‖aᵢ‖² = 0`), not `−residual`.
            let new_lambda = match residual {
                None => S::zero(),
                Some(residual) => match residual.checked_div(norm_sq) {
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
                },
            };
            // Both multipliers are non-negative, so their difference fits.
            let diff = new_lambda.sub(old_lambda);
            lambda_change = lambda_change.max(diff.abs());
            for j in 0..N {
                let aij = a.get(i, j)?;
                let xj = x.get(j)?;
                let adjusted = within(S::narrow(S::wide_sub_product(xj.widen(), diff, aij)))?;
                if !adjusted.is_finite() {
                    return Err(SolverError::Overflow);
                }
                x.set(j, adjusted)?;
            }
            workspace.multipliers.set(i, new_lambda)?;
        }

        if sweep == midpoint_sweep {
            snap.midpoint_multiplier = largest_multiplier(workspace.multipliers.as_slice());
        }
        if sweep == final_sweep {
            snap.final_multiplier = largest_multiplier(workspace.multipliers.as_slice());
        }

        // --- box correction: target = x + box_increment(old), exact clamp ---
        let mut change = S::zero();
        for j in 0..N {
            let loj = slot(lo, j)?;
            let hij = slot(hi, j)?;
            let old_box_increment = workspace.box_increment.get(j)?;
            let target_j = within(S::narrow(S::wide_add(x.get(j)?.widen(), old_box_increment)))?;
            let projected_j = target_j.clamp(loj, hij);
            let new_box_increment = within(S::narrow(S::wide_sub(target_j.widen(), projected_j)))?;
            // Floating `narrow` is always `Within`. A stored infinity would hold
            // the coordinate at its bound for the rest of the projection; an
            // infinite target gives one too (RFC 077 §4.2).
            if !new_box_increment.is_finite() {
                return Err(SolverError::Overflow);
            }
            workspace.box_increment.set(j, new_box_increment)?;
            x.set(j, projected_j)?;

            let previous_iterate_j = workspace.gradient.get(j)?;
            let delta = projected_j.sub(previous_iterate_j).abs();
            change = change.max(delta);
        }

        // RFC 034: the terminal violation at the two snapshot sweeps, after the
        // box step (so it is the violation of the iterate this sweep returns).
        if sweep == midpoint_sweep {
            snap.midpoint_violation = max_constraint_violation(problem, x)?;
        }
        if sweep == final_sweep {
            snap.final_violation = max_constraint_violation(problem, x)?;
        }

        let tolerance = config.projection_tolerance;
        // A sweep that leaves `x` and every multiplier as it found them would
        // only repeat: no held row can come closer (RFC 081 §0.8).
        let stalled = change.is_zero() & lambda_change.is_zero();
        // The multipliers say which rows are held.
        let rows = Rows {
            a,
            b,
            prices: workspace.multipliers.as_mut_slice(),
        };
        if every_sweep {
            // `&`, not `&&`: the work must not depend on what each part finds.
            if sweep == final_sweep {
                let held = rows.held_met(x.as_slice(), tolerance, true)?;
                let met = change.lte_tolerance(tolerance)
                    & lambda_change.lte_tolerance(tolerance)
                    & snap.final_violation.lte_tolerance(tolerance)
                    & (held | stalled);
                cap_hit = !met;
            }
        } else if change.lte_tolerance(tolerance)
            && lambda_change.lte_tolerance(tolerance)
            && max_constraint_violation(problem, x)?.lte_tolerance(tolerance)
            && (stalled || rows.held_met(x.as_slice(), tolerance, false)?)
        {
            cap_hit = false;
            break;
        }
    }

    Ok(Projection {
        capped: cap_hit,
        infeasibility_evidence: has_infeasibility_evidence(config.projection_max_sweeps, snap),
    })
}

/// `max(0, maxᵢ(aᵢᵀx − bᵢ))` at `x` — the terminal constraint violation
/// (RFC 027 §11.3). Box violation is not included: the box step is the last
/// operation of every completed sweep and is exact, so it is zero by
/// construction whenever at least one sweep ran (`M ≥ 1` guarantees the loop
/// body executes at least once, so `dykstra_project` never returns without
/// having run the box step).
///
/// Over `Q32` each row is rounded up, so a violation is not understated there
/// (RFC 077 §4.2). Over `f32` and `f64` the sum is rounded to nearest, which can
/// hide a violation that is small beside the row's terms.
fn max_constraint_violation<P, S, const N: usize>(
    problem: &P,
    x: &FixedVector<S, N>,
) -> Result<S, SolverError>
where
    P: QuadraticProgram<Scalar = S>,
    S: FiniteScalar + MetricScalar + AccumulateScalar,
{
    // `M` does not appear in any parameter type, so it cannot be inferred at
    // the call site; the constraint count is read at runtime from `shape()`
    // instead (already validated equal to `M` at the solve boundary).
    let m = problem.shape()?.constraints;
    let a = problem.constraint_matrix();
    let b = problem.constraint_rhs();
    let mut worst = S::zero();
    for i in 0..m {
        let mut dot = S::zero().widen();
        for j in 0..N {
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

/// Replace `x` by the candidate `x − step_scale·∇f(x)`, coordinate by
/// coordinate. A candidate that does not fit is refused, not clamped:
/// projecting a clamped point gives a different projection (RFC 077 §4.2).
fn form_candidate<S, const N: usize>(
    x: &mut FixedVector<S, N>,
    gradient: &FixedVector<S, N>,
    step_scale: S,
) -> Result<(), SolverError>
where
    S: FiniteScalar + AccumulateScalar,
{
    for j in 0..N {
        let gj = gradient.get(j)?;
        if !gj.is_finite() {
            return Err(SolverError::NumericalDomain);
        }
        let candidate_j = within(S::narrow(S::wide_sub_product(
            x.get(j)?.widen(),
            step_scale,
            gj,
        )))?;
        if !candidate_j.is_finite() {
            return Err(SolverError::Overflow);
        }
        x.set(j, candidate_j)?;
    }
    Ok(())
}

/// Run the box/linear-inequality constrained projected first-order device
/// kernel (RFC 027 §11.3).
///
/// `x` is both the initial guess and, on return, the final projected iterate.
/// The step is `config.step`, `α` below, since [`QuadraticProgram`] carries no
/// execution parameter (RFC 027 §0.2.1). Validation runs before the loop, in
/// this order: the configuration; the sizes, the program's parts, then `x`,
/// then the workspace; `c`, `Q`, the bounds, `A`, `b` and `x` finite; the
/// step-size test; `lo ≤ hi`; the rows of `A`; and last
/// [`BoxBounds::validate`](loeres::BoxBounds::validate). Thereafter each
/// outer iteration computes `∇f(x)`, forms the candidate `x − α·∇f(x)`,
/// and projects it onto `C = {lo ≤ x ≤ hi} ∩ {Ax ≤ b}` via bounded Dykstra
/// sweeps.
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
/// # Timing modes
///
/// Under `EarlyExitAllowed` the kernel returns as soon as the point passes, and
/// each projection stops as soon as it has converged. Under `ConstantIteration`
/// it runs exactly `max_iterations` outer iterations of exactly
/// `projection_max_sweeps` sweeps each (RFC 078 §3.4), and then tests the
/// returned point once: every row and variable, and all 16 passes of the
/// refinement.
/// **The claim is this and no more:** neither iteration count depends on the
/// data, and every sweep visits every row and coordinate. It is not a
/// constant-time claim, and an error still returns at once.
///
/// **The cost:** every solve in that mode runs
/// `max_iterations × projection_max_sweeps` sweeps. The longest possible run is
/// the same as before `0.33.0`; every run is now that long. Results may differ
/// from `EarlyExitAllowed` by more than rounding, and by more than
/// `projection_tolerance`: early exit stops as soon as its changes are within
/// the tolerance, which does not bound the distance left to the projection. A
/// projection that met its criterion and then left it is reported as capped.
///
/// # Errors
///
/// Non-convergence is an `Ok` outcome, never a [`SolverError`]; errors are
/// reserved for invalid configuration, invalid bounds or constraints,
/// dimension mismatch, and oracle/numerical failures.
///
/// A value the caller wrote that is not finite, in the configuration (the step
/// with it), `c`, `Q`, the bounds, `A`, `b` or the initial `x`, is
/// [`SolverError::NonFiniteInput`], found before the first iteration, with the
/// input and place. One that the solve itself produces, such as a gradient that
/// is not finite, is [`SolverError::NumericalDomain`].
///
/// Before the first iteration the kernel checks, in this order and as the
/// cluster one does after cancellation: the configuration; the sizes, those of the
/// program, then `x`, then the workspace; that `c`, `Q`, the bounds, `A`, `b`
/// and `x` are finite; the step size against `Q`'s
/// diagonal; `lo <= hi`; the rows of `A`; and last
/// [`BoxBounds::validate`](loeres::BoxBounds::validate).
///
/// A value that does not fit the scalar is [`SolverError::Overflow`], never a
/// clamped number (RFC 077). After an error `x` holds the last completed outer
/// iterate, or the initial guess, never a candidate awaiting projection.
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
/// - **That `Q` is symmetric and positive semidefinite is the caller's promise
///   on a device**, which refuses a negative diagonal entry and checks no more.
///   The cluster solves check both.
/// - Device and cluster results agree within tolerance, not bitwise (RFC 013).
pub fn solve_constrained<P, S, const N: usize, const M: usize>(
    problem: &P,
    x: &mut FixedVector<S, N>,
    workspace: &mut ConstrainedWorkspace<S, N, M>,
    config: &ConstrainedConfig<S>,
    timing: TimingMode,
) -> Result<ConstrainedReport<S>, SolverError>
where
    P: QuadraticProgram<Scalar = S>,
    S: FiniteScalar + MetricScalar + DivisibleScalar + AccumulateScalar,
{
    workspace.reset_for_entry();
    let step = validate_boundary(problem, x, config, workspace)?;

    let tolerance = config.tolerance;
    let max_iterations = config.max_iterations;
    let constant_iteration = runs_every_step(timing);

    let mut converged = false;
    // The step is within `tolerance` and no further step can help: the test has
    // not passed and `x` stays, or a row stays broken, or the projection is cut
    // off (RFC 081 §3).
    let mut stopped_moving = false;
    // What the *final* outer iteration's projection reported (RFC 033: whether it
    // hit its sweep cap; RFC 034: whether its multipliers were diverging).
    // Assigned every iteration: it must describe the returned iterate.
    let mut last_projection = Projection {
        capped: false,
        infeasibility_evidence: false,
    };
    let mut projection_cap_hits: u32 = 0;
    let mut executed: u32 = 0;
    let mut last_failed = 0;
    // The bound at the returned point (RFC 081 §4).
    let mut bound = None;
    problem.gradient_into(x.as_slice(), workspace.gradient.as_mut_slice())?;
    while executed < max_iterations {
        copy_in_place(&mut workspace.outer_previous, x);
        let projection = form_candidate(x, &workspace.gradient, step)
            .and_then(|()| dykstra_project(problem, x, workspace, config, constant_iteration));
        last_projection = match projection {
            Ok(projection) => projection,
            Err(error) => {
                copy_in_place(x, &workspace.outer_previous);
                return Err(error);
            }
        };
        if last_projection.capped {
            projection_cap_hits += 1;
        }

        executed += 1;
        let mut change = S::zero();
        for j in 0..N {
            let delta = x.get(j)?.sub(workspace.outer_previous.get(j)?).abs();
            change = change.max(delta);
        }
        // The gradient at the new point, for the test and the next step.
        problem.gradient_into(x.as_slice(), workspace.gradient.as_mut_slice())?;
        let last = executed == max_iterations;
        // Constant iteration makes the test once, at the end.
        if constant_iteration && !last {
            continue;
        }
        let small_step = change.lte_tolerance(tolerance);
        let judge = Judge {
            objective: problem,
            x: x.as_slice(),
            gradient: workspace.gradient.as_slice(),
            lower: problem.lower_bounds(),
            upper: problem.upper_bounds(),
            tolerance,
            projection_tolerance: config.projection_tolerance,
            stopped: last || small_step,
            every: constant_iteration,
        };
        let mut rows = Rows {
            a: problem.constraint_matrix(),
            b: problem.constraint_rhs(),
            prices: workspace.multipliers.as_mut_slice(),
        };
        // An assignment, not a set-once flag: when the loop ends `converged` is
        // about the returned point (RFC 029 §5.1).
        converged = passes(
            &judge,
            &mut rows,
            step,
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
            if converged || constant_iteration {
                let gap = judge.bound(&rows, sizes)?;
                converged &= gap.is_some_and(|gap| gap <= most);
                found = Some(gap);
            }
        }
        let returns_early = converged && !constant_iteration;
        // Under constant iteration the pass over the rows is made whatever the
        // step and the test say.
        if constant_iteration || (!converged && small_step) {
            let violation = max_constraint_violation(problem, x)?;
            stopped_moving = !converged
                && small_step
                && no_progress(
                    change.is_zero(),
                    small_step,
                    violation.lte_tolerance(config.projection_tolerance),
                    last_projection.capped,
                );
        }
        if returns_early || stopped_moving || last {
            bound = match found {
                Some(gap) => gap,
                None => judge.bound(&rows, sizes)?,
            };
        }
        if returns_early {
            let violation = max_constraint_violation(problem, x)?;
            let core = SolveReport::converged_early(executed);
            return Ok(ConstrainedReport::new(core, projection_cap_hits, violation)
                .with_objective_gap_bound(bound));
        }
        if stopped_moving {
            break;
        }
    }

    let violation = max_constraint_violation(problem, x)?;
    let feasible = violation.lte_tolerance(config.projection_tolerance);
    let core = if converged {
        SolveReport::converged_at_cap(max_iterations)
    } else if stopped_moving {
        SolveReport::not_converged_stalled(executed)
    } else {
        SolveReport::not_converged_cap(max_iterations)
    };
    // The evidence is observed only where the solve stopped moving.
    let evidence = stopped_moving && infeasibility_evidence_of(feasible, last_projection);
    Ok(ConstrainedReport::new(core, projection_cap_hits, violation)
        .with_objective_gap_bound(bound)
        .with_infeasibility_evidence(evidence))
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
    let met = rows.met(judge.x, judge.projection_tolerance)?;
    if !met && !judge.every {
        return Ok(false);
    }
    let first = judge.variables(rows, trial, trial_gradient, last_failed)?;
    let mut passed = met && first;
    if judge.stopped && (judge.every || !passed) {
        judge.refine(rows, slopes)?;
        let second = judge.variables(rows, trial, trial_gradient, last_failed)?;
        passed |= met && second;
    }
    Ok(passed)
}

#[cfg(test)]
mod tests;
