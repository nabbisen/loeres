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
    SolveReport, SolverError, Step, VectorAccess, VectorAccessMut,
};
use loeres_backend_static::array::FixedVector;
use loeres_backend_static::workspace::WorkspaceFootprint;

use super::proof::{Claim, Due, Held, Schedule, copy_unless};
use super::steps::{Stride, per_variable, weighted};
use super::stopping::{Judge, Rows, value};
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

/// [`within`], and finite: a floating `narrow` is always `Within`.
#[inline]
fn finite_within<S: FiniteScalar>(narrowed: Narrowed<S>) -> Result<S, SolverError> {
    match within(narrowed) {
        Ok(value) if !value.is_finite() => Err(SolverError::Overflow),
        value => value,
    }
}

/// Scratch workspace for the constrained projected first-order kernel.
///
/// `M ≥ 1` is const-asserted (RFC 027 §0.2.4): a device problem with no
/// inequalities is `BoxWorkspace` and the RFC 006 entrypoint,
/// never an `M = 0` instantiation of this type.
///
/// Footprint is `(5N + 3M)·size_of::<S>() + header`: five `N`-length buffers —
/// `gradient`, `outer_previous`, the box increment, `trial_gradient` and the
/// steps of [`Step::PerVariable`] — and three `M`-length ones. `outer_previous` must survive unchanged across every
/// sweep of a projection, so that the change of the step can be measured
/// against it; `gradient`'s role ends once the candidate is formed, so
/// `dykstra_project` reuses it as the per-sweep "iterate before this sweep"
/// snapshot. After the step, the test of `converged` uses `outer_previous` and
/// the box increment as its scratch, and turns the multipliers into prices.
///
/// After a solve it gives back the proof of an `Infeasible`
/// ([`infeasibility_weights`](Self::infeasibility_weights)) or the prices of a
/// `Converged` ([`constraint_prices`](Self::constraint_prices)).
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
    /// Precomputed, boundary-validated `‖aᵢ‖²`, computed once per solve; under
    /// `Step::PerVariable`, `Σⱼ (aᵢⱼ dⱼ) aᵢⱼ` in its place.
    row_norms_sq: FixedVector<S, M>,
    /// The step of each variable, written under `Step::PerVariable` only.
    steps: FixedVector<S, N>,
    /// The gradient at a point the test of `converged` moves one variable to.
    trial_gradient: FixedVector<S, N>,
    /// The multipliers at the last test of the weights; once one has proved the
    /// problem infeasible, the weights of that proof (RFC 081 §5).
    weights: FixedVector<S, M>,
    /// What the last solve left to be read.
    held: Held,
}

impl<S: Copy, const N: usize, const M: usize> ConstrainedWorkspace<S, N, M> {
    /// A workspace whose eight buffers hold `value` throughout.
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
            steps: FixedVector::from_array([value; N]),
            trial_gradient: FixedVector::from_array([value; N]),
            weights: FixedVector::from_array([value; M]),
            held: Held::Nothing,
        }
    }

    /// The weights that proved the last solve `Infeasible`, one `λᵢ ≥ 0` a row,
    /// so that the proof can be checked (RFC 081 §5): with `a = Aᵀλ`,
    /// `Σⱼ min(aⱼ loⱼ, aⱼ hiⱼ) − Σᵢ λᵢ bᵢ` is above
    /// `projection_tolerance · Σᵢ λᵢ`. Only their ratios mean anything.
    ///
    /// `None` after any other outcome, after an error, and before a solve.
    #[must_use]
    pub fn infeasibility_weights(&self) -> Option<&[S]> {
        matches!(self.held, Held::Proof).then(|| self.weights.as_slice())
    }

    /// The prices with which the last solve's point was `Converged`, one
    /// `pᵢ ≥ 0` a row: `∇f(x) + Aᵀp` is what the test judged, and it is zero,
    /// to the tolerance, in a variable strictly inside its bounds.
    ///
    /// **Units:** of the objective per unit of the row. Raising `bᵢ` by a small
    /// `δ` lowers the minimum by about `pᵢ δ`, where the minimum has one set of
    /// prices. A row that is not at its limit has price zero.
    ///
    /// `None` after any other outcome, after an error, and before a solve.
    #[must_use]
    pub fn constraint_prices(&self) -> Option<&[S]> {
        matches!(self.held, Held::Prices).then(|| self.multipliers.as_slice())
    }
}

impl<S, const N: usize, const M: usize> DeviceWorkspace for ConstrainedWorkspace<S, N, M> {
    #[inline]
    fn reset_for_entry(&mut self) {
        // What the last solve left is no longer offered.
        self.held = Held::Nothing;
        // No buffer is reset here: every one is zeroed, or otherwise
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
/// `workspace.row_norms_sq` and returns the one step, or `None` with
/// `workspace.steps` and the weighted row norms written.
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
) -> Result<Option<S>, SolverError>
where
    P: QuadraticProgram<Scalar = S>,
    S: FiniteScalar + MetricScalar + DivisibleScalar + AccumulateScalar,
{
    config.validate()?;
    let uniform = uniform_step(config.step)?;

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
    problem.check_convexity(ValidationScope::FINITE, &mut [], &mut || true)?;

    // After the scans: an entry of `Q` that is not finite is not a step too
    // large.
    // A step per variable is made from the curvature itself.
    if let Some(step) = uniform {
        reject_step_over_two_over_l(problem, step, N)?;
    }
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
    // After every refusal a solve with one step makes, so that none changes
    // its place (RFC 081 §6).
    if uniform.is_none() {
        let norms = workspace.row_norms_sq.as_mut_slice();
        per_variable(problem, a, norms, workspace.steps.as_mut_slice())?;
    }
    Ok(uniform)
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

/// What one Dykstra projection reports (private; RFC 033, RFC 081 §5).
#[derive(Copy, Clone)]
struct Projection<S> {
    /// The sweep cap bound before the projection converged (RFC 033).
    capped: bool,
    /// Set once weights have proved the problem infeasible, in this projection
    /// or in one before it: the violation of the `x` then returned, the last
    /// iterate completed before the proof.
    proof: Option<S>,
}

/// Whether a point that did not pass the test will not be moved by a further
/// step, so that the solve ends `NotConverged` with `NoProgress` (RFC 081 §3):
/// `x` did not change at all, or the step was within `tolerance` and a row is
/// still broken or the projection was cut off by its cap.
fn no_progress(unchanged: bool, small_step: bool, feasible: bool, capped: bool) -> bool {
    unchanged || (small_step && (!feasible || capped))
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
/// At sweeps 64, 128, 256 and so on, and at the last, the multipliers and their
/// growth since the previous test are tried as a proof that no point meets the
/// rows (RFC 081 §5, [`Claim`]). Under `EarlyExitAllowed` the first proof ends
/// the projection; under `ConstantIteration` nothing ends, and the first proof
/// is kept. `proof` is that of an earlier projection, and what returns is that
/// of the first.
///
/// Once one is found, what this computes is no part of the answer: nothing that
/// fails from then on is an error ([`unless_proved`]), and every read is still
/// made.
///
/// Converged only when, in the same sweep, `maxⱼ|Δxⱼ|`, `maxᵢ|Δλᵢ|` **and** the
/// terminal constraint violation are all within `projection_tolerance`
/// (§0.3.3), and every row with `λᵢ > 0` is that near its limit, or as near as
/// rounding explains (RFC 081 §0.7). That last is taken as met where the sweep
/// changed neither `x` nor a multiplier: every later sweep would repeat it
/// (§0.8). The violation pass is evaluated only in a sweep where the first two
/// already hold, and the rows held only where it passes and something changed.
/// Reports whether the sweep cap bound without that happening, and whether a
/// proof has been found.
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
    mut proof: Option<S>,
) -> Result<Projection<S>, SolverError>
where
    P: QuadraticProgram<Scalar = S>,
    S: FiniteScalar + MetricScalar + DivisibleScalar + AccumulateScalar,
{
    let per_variable = matches!(config.step, Step::PerVariable);
    zero_in_place(&mut workspace.box_increment);
    zero_in_place(&mut workspace.multipliers);
    // Held from an earlier projection, or from a sweep of this one.
    let mut proved = proof.is_some();
    // Nothing is remembered yet, unless a proof is being kept.
    for kept in workspace.weights.as_mut_slice() {
        *kept = if proved { *kept } else { S::zero() };
    }

    let lo = problem.lower_bounds();
    let hi = problem.upper_bounds();
    let a = problem.constraint_matrix();
    let b = problem.constraint_rhs();

    let mut cap_hit = true;
    let final_sweep = config.projection_max_sweeps - 1;
    let mut schedule = Schedule::new(config.projection_max_sweeps);
    let claim = Claim {
        a,
        b,
        lower: lo,
        upper: hi,
        tolerance: config.projection_tolerance,
    };

    for sweep in 0..config.projection_max_sweeps {
        // `workspace.gradient` now holds x-before-this-sweep (see doc above).
        copy_in_place(&mut workspace.gradient, x);

        // --- one cyclic Hildreth pass over the halfspaces ---
        // Whether any multiplier changed at all, and whether every change is
        // within the tolerance, by what it moves the row's value.
        let mut lambda_moved = S::zero();
        let mut multipliers_settled = true;
        for i in 0..M {
            let mut dot = S::zero().widen();
            for j in 0..N {
                let aij = unless_proved(proved, a.get(i, j), S::zero())?;
                dot = S::wide_add_product(dot, aij, x.get(j)?);
            }
            let bi = slot(b, i)?;
            if !bi.is_finite() {
                unless_proved(proved, Err(SolverError::NumericalDomain), ())?;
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
                Narrowed::Below | Narrowed::Above => {
                    unless_proved(proved, Err(SolverError::Overflow), None)?
                }
            };
            let norm_sq = workspace.row_norms_sq.get(i)?;
            let new_lambda = match residual {
                None => S::zero(),
                Some(residual) => unless_proved(
                    proved,
                    raised_multiplier(old_lambda, residual, norm_sq),
                    S::zero(),
                )?,
            };
            // Both multipliers are non-negative, so their difference fits.
            let diff = new_lambda.sub(old_lambda);
            let moved = diff.abs();
            lambda_moved = lambda_moved.max(moved);
            // With a step per variable, `norm_sq` is what a unit of the
            // multiplier moves the row's value by (RFC 081 §0.10).
            let measured = if per_variable {
                let by = S::wide_add_product(S::zero().widen(), moved, norm_sq);
                value(S::narrow_up(by))
            } else {
                Some(moved)
            };
            multipliers_settled &= measured
                .is_some_and(|measured| measured.lte_tolerance(config.projection_tolerance));
            for j in 0..N {
                let aij = unless_proved(proved, a.get(i, j), S::zero())?;
                let xj = x.get(j)?;
                let along = if per_variable {
                    let along = weighted(aij, workspace.steps.get(j)?).ok_or(SolverError::Overflow);
                    unless_proved(proved, along, S::zero())?
                } else {
                    aij
                };
                let adjusted =
                    finite_within(S::narrow(S::wide_sub_product(xj.widen(), diff, along)));
                x.set(j, unless_proved(proved, adjusted, S::zero())?)?;
            }
            workspace.multipliers.set(i, new_lambda)?;
        }

        // --- box correction: target = x + box_increment(old), exact clamp ---
        let mut change = S::zero();
        for j in 0..N {
            let loj = slot(lo, j)?;
            let hij = slot(hi, j)?;
            let old_box_increment = workspace.box_increment.get(j)?;
            let target_j = within(S::narrow(S::wide_add(x.get(j)?.widen(), old_box_increment)));
            let target_j = unless_proved(proved, target_j, S::zero())?;
            let projected_j = target_j.clamp(loj, hij);
            // Floating `narrow` is always `Within`. A stored infinity would hold
            // the coordinate at its bound for the rest of the projection; an
            // infinite target gives one too (RFC 077 §4.2).
            let increment = finite_within(S::narrow(S::wide_sub(target_j.widen(), projected_j)));
            let increment = unless_proved(proved, increment, S::zero())?;
            workspace.box_increment.set(j, increment)?;
            x.set(j, projected_j)?;

            let previous_iterate_j = workspace.gradient.get(j)?;
            let delta = projected_j.sub(previous_iterate_j).abs();
            change = change.max(delta);
        }

        // Before the test of the sweep: a proof ends the solve (RFC 081 §5).
        let multipliers = workspace.multipliers.as_slice();
        match schedule.due(sweep + 1) {
            Due::Nothing => {}
            Due::Remember => {
                copy_unless(multipliers, workspace.weights.as_mut_slice(), proved);
            }
            Due::Test => {
                let kept = workspace.weights.as_mut_slice();
                let proves = unless_proved(proved, claim.test(multipliers, kept, proved), proved)?;
                if proves && !proved {
                    // The answer is settled here, while an error is still one:
                    // `x` is to be the last completed iterate.
                    proof = Some(max_constraint_violation(
                        problem,
                        &workspace.outer_previous,
                    )?);
                    proved = true;
                }
                if proved && !every_sweep {
                    return Ok(Projection {
                        capped: false,
                        proof,
                    });
                }
            }
        }

        let tolerance = config.projection_tolerance;
        // A sweep that leaves `x` and every multiplier as it found them would
        // only repeat: no held row can come closer (RFC 081 §0.8).
        let stalled = change.is_zero() & lambda_moved.is_zero();
        // The multipliers say which rows are held.
        let rows = Rows {
            a,
            b,
            prices: workspace.multipliers.as_mut_slice(),
        };
        if every_sweep {
            // `&`, not `&&`: the work must not depend on what each part finds.
            if sweep == final_sweep {
                let held = rows.held_met(x.as_slice(), tolerance, true);
                let held = unless_proved(proved, held, false)?;
                let feasible = max_constraint_violation(problem, x)
                    .map(|violation| violation.lte_tolerance(tolerance));
                let feasible = unless_proved(proved, feasible, false)?;
                let met = change.lte_tolerance(tolerance)
                    & multipliers_settled
                    & feasible
                    & (held | stalled);
                cap_hit = !met;
            }
        } else if change.lte_tolerance(tolerance)
            && multipliers_settled
            && max_constraint_violation(problem, x)?.lte_tolerance(tolerance)
            && (stalled || rows.held_met(x.as_slice(), tolerance, false)?)
        {
            cap_hit = false;
            break;
        }
    }

    Ok(Projection {
        capped: cap_hit,
        proof,
    })
}

/// `step`, or `instead` where it failed and a proof is already held.
///
/// From then on a solve under `ConstantIteration` runs only to take its time:
/// nothing it computes is part of the answer, so nothing that fails is an error
/// (RFC 081 §5), and it goes on to what comes next.
#[inline]
fn unless_proved<T>(
    proved: bool,
    step: Result<T, SolverError>,
    instead: T,
) -> Result<T, SolverError> {
    match step {
        Err(_) if proved => Ok(instead),
        step => step,
    }
}

/// The multiplier of a row after its step, `max(0, λ + residual / ‖a‖²)`.
fn raised_multiplier<S>(old: S, residual: S, norm_sq: S) -> Result<S, SolverError>
where
    S: FiniteScalar + MetricScalar + DivisibleScalar + AccumulateScalar,
{
    // RFC 027 §11.2: `x − aᵢ·max(0,(aᵢᵀx − bᵢ)/‖aᵢ‖²)` — the shift is
    // `+residual / norm_sq` (∂g/∂λᵢ = residual; the stationary shift solves
    // `residual − Δλᵢ·‖aᵢ‖² = 0`), not `−residual`.
    match residual.checked_div(norm_sq) {
        Ok(step) => match S::narrow(S::wide_add(old.widen(), step)) {
            Narrowed::Within(sum) => Ok(sum.max(S::zero())),
            Narrowed::Below => Ok(S::zero()),
            Narrowed::Above => Err(SolverError::Overflow),
        },
        // The quotient is below the range, so `λ + step` is negative and the row
        // takes no multiplier. Only of a finite residual: a sum that reached
        // `-inf` may stand for a positive value (RFC 077 Amendment 1).
        Err(SolverError::Overflow) if residual.is_finite() && residual < S::zero() => Ok(S::zero()),
        Err(error) => Err(error),
    }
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
    // A row that does not fit is refused once every row is read, so that the
    // reads do not depend on it: after a proof it is not an error.
    let mut worst = S::zero();
    // Over a floating type a row can only be not finite; over fixed point, only
    // not fit.
    let (mut not_finite, mut too_large) = (false, false);
    for i in 0..m {
        let mut dot = S::zero().widen();
        for j in 0..N {
            dot = S::wide_add_product(dot, a.get(i, j)?, x.get(j)?);
        }
        match S::narrow_up(S::wide_sub(dot, slot(b, i)?)) {
            Narrowed::Within(violation) if violation.is_finite() => worst = worst.max(violation),
            Narrowed::Within(_) => not_finite = true,
            // Satisfied by more than the range holds.
            Narrowed::Below => {}
            Narrowed::Above => too_large = true,
        }
    }
    if not_finite {
        Err(SolverError::NumericalDomain)
    } else if too_large {
        Err(SolverError::Overflow)
    } else {
        Ok(worst.max(S::zero()))
    }
}

/// Replace `x` by the candidate `xⱼ − dⱼ·∂f/∂xⱼ`, coordinate by
/// coordinate. A candidate that does not fit is refused, not clamped:
/// projecting a clamped point gives a different projection (RFC 077 §4.2).
fn form_candidate<S, const N: usize>(
    x: &mut FixedVector<S, N>,
    gradient: &FixedVector<S, N>,
    stride: Stride<'_, S>,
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
            stride.at(j)?,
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
/// The step is `config.step`, since [`QuadraticProgram`] carries no execution
/// parameter (RFC 027 §0.2.1): `α` below, or a step per variable. Validation runs before the loop, in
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
///   and, where the test fails, refined. It is one price for every variable,
///   and it is zero unless the row's slack is at most
///   `projection_tolerance + tolerance * |a_ij|` for every `a_ij` that is not
///   zero: a row that close to its limit counts as at it.
///   [`ConstrainedWorkspace::constraint_prices`] gives the prices back.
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
/// # A step per variable
///
/// Under [`Step::PerVariable`](loeres::Step) each variable takes a step `d_j` of
/// its own, made once, before the first iteration, and after every check above.
/// The candidate is `x_j − d_j · g_j`, and the projection is onto `C` in the
/// distance `Σ (x_j − y_j)² / d_j`: a row moves variable `j` by `d_j a_ij`, and
/// its norm is `Σ_j d_j a_ij²`. A multiplier counts as settled by how far its
/// change moves the row, and is itself the price. The test of `converged` and
/// the proof of `infeasible` are the same.
///
/// A step, or a weighted norm of a row, that the type cannot hold is
/// [`SolverError::InvalidInput`], as is an objective that gives no steps, and
/// `x` is not written. The limits are those of `Step::PerVariable`'s rustdoc;
/// over fixed point a row is met only to about `Σ_j a_ij² d_j` units of the
/// type.
///
/// # What `Infeasible` means
///
/// **No point within the bounds meets every row within
/// `config.projection_tolerance`**, and the workspace holds the weights that
/// prove it ([`ConstrainedWorkspace::infeasibility_weights`]). Inside a
/// projection, at sweeps 64, 128, 256 and so on and at the last, the
/// multipliers and their growth are tried as weights `λ`: with `a = Aᵀλ`, the
/// proof is that `Σⱼ min(aⱼ loⱼ, aⱼ hiⱼ) − Σᵢ λᵢ bᵢ` exceeds
/// `projection_tolerance · Σᵢ λᵢ` and, beyond that, what rounding can have put
/// into it (RFC 081 §5). A weight or a sum that does not fit proves nothing.
///
/// The report is then `InfeasibilityProved`. `x` is the last completed iterate,
/// **not a solution**; `max_constraint_violation` is that of `x`; there is no
/// `objective_gap_bound`; and `iterations_executed` counts completed
/// iterations, so it can be zero.
///
/// **It is not complete.** What is not proved reads `NotConverged`, with a
/// positive violation:
///
/// - It fails as the contradiction nears the tolerance, or the rounding of the
///   scalar.
/// - The allowance for rounding grows with the width of the box, so **bounds far
///   wider than the values, such as `±1e9` for "no bound", hide small
///   contradictions**. Give real bounds.
/// - The multipliers grow at every sweep, and an empty set can also end in
///   [`SolverError::Overflow`] or [`SolverError::NumericalDomain`]. Over `Q32`
///   a set empty by a very wide margin can leave the type's range before the
///   first test, at sweep 64; a `projection_max_sweeps` below that tries the
///   weights at its last sweep. Over `f32` and `f64`, only at extreme
///   magnitudes.
///
/// A set that is empty by less than the tolerance can read `Converged`.
///
/// # Timing modes
///
/// Under `EarlyExitAllowed` the kernel returns as soon as the point passes or a
/// proof is found, and each projection stops as soon as it has converged. Under `ConstantIteration`
/// it runs exactly `max_iterations` outer iterations of exactly
/// `projection_max_sweeps` sweeps each (RFC 078 §3.4), and then tests the
/// returned point once: every row and variable, and all 16 passes of the
/// refinement. A proof ends nothing there: every sweep still tries the weights
/// it would have, and the first proof found is kept and reported at the end.
/// **The claim is this and no more:** neither iteration count depends on the
/// data, and every sweep visits every row and coordinate. It is not a
/// constant-time claim, and an error still returns at once.
///
/// **A solve that `EarlyExitAllowed` reports `Infeasible` gets the same status,
/// weights and `x` here.** What runs after the proof is no part of the answer,
/// so nothing it meets is an error: not a value that leaves the range, and not a
/// matrix or an objective that fails. Where one of those two does fail, the rest
/// of the computation it failed in is left out. The converse does not hold:
/// where early exit gives up with no proof, this mode runs on, and may find one.
///
/// **This mode can end in an error where early exit converged.** It runs the
/// iterations after the one at which the point passed, and a value in them can
/// leave the range: the gradient step from a solution on a bound, say.
///
/// **With [`Step::PerVariable`](loeres::Step) the two modes can disagree between
/// `Converged` and `NotConverged`,** mostly over fixed point: this mode tests
/// only the last point, and that point can move after early exit would have
/// stopped. Neither answer is wrong. In one test over `Q32<16>`, of 8 variables
/// in units `1e2` apart with tolerances of 16 steps of the type, 10 of 30
/// problems converged with early exit and not here; with one step for all none
/// differed. A larger `projection_tolerance` leaves fewer.
///
/// **The cost:** every solve in that mode runs
/// `max_iterations × projection_max_sweeps` sweeps. The longest possible run is
/// the same as before `0.33.0`; every run is now that long. Results may differ
/// from `EarlyExitAllowed` by more than rounding, and by more than
/// `projection_tolerance`: early exit stops as soon as its changes are within
/// the tolerance, which does not bound the distance left to the projection. A
/// projection that met its criterion and then left it is reported as capped.
///
/// # Work
///
/// A device solve takes no deadline and no work limit: its configuration bounds
/// it. Count a gradient as `n·n + 10` entries of `Q` or `A` read, and a reading
/// of the rows from end to end as `m·(n + 8) + n + 10`. Then each iteration of
/// the loop does at most two gradients' work, the step's and the sizes of its
/// terms the bound takes, and `4 × projection_max_sweeps + 128` readings of the
/// rows; the first takes one gradient more. The checks before the first
/// iteration are not counted.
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
/// - **Not every empty set is proved empty.** See below.
/// - The projection is inexact by design. Dykstra converges linearly at a rate
///   set by the angles between constraint normals; nearly parallel constraints
///   can make the inner cap bind routinely.
///   [`ConstrainedConfig::new`](loeres::ConstrainedConfig::new) sets
///   `projection_max_sweeps` to 100,000; the cap must suit
///   `projection_tolerance`.
/// - **`Converged` is no proof of a minimum.** It tests each variable alone,
///   and rows to within `projection_tolerance`.
/// - One step for all, [`Step::Uniform`](loeres::Step), is bounded, not chosen
///   for you (RFC 032). For symmetric positive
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
    let uniform = validate_boundary(problem, x, config, workspace)?;

    let tolerance = config.tolerance;
    let max_iterations = config.max_iterations;
    let constant_iteration = runs_every_step(timing);

    let mut converged = false;
    // The step is within `tolerance` and no further step can help: the test has
    // not passed and `x` stays, or a row stays broken, or the projection is cut
    // off (RFC 081 §3).
    let mut stopped_moving = false;
    // What the *final* outer iteration's projection reported. Assigned every
    // iteration: `capped` must describe the returned iterate.
    let mut last_projection = Projection {
        capped: false,
        proof: None,
    };
    let mut projection_cap_hits: u32 = 0;
    let mut executed: u32 = 0;
    let mut last_failed = 0;
    // The bound at the returned point (RFC 081 §4).
    let mut bound = None;
    problem.gradient_into(x.as_slice(), workspace.gradient.as_mut_slice())?;
    while executed < max_iterations {
        copy_in_place(&mut workspace.outer_previous, x);
        let proof = last_projection.proof;
        let stride = match uniform {
            Some(step) => Stride::Uniform(step),
            None => Stride::PerVariable(workspace.steps.as_slice()),
        };
        let candidate = form_candidate(x, &workspace.gradient, stride);
        let projection = unless_proved(proof.is_some(), candidate, ()).and_then(|()| {
            dykstra_project(problem, x, workspace, config, constant_iteration, proof)
        });
        last_projection = match projection {
            Ok(projection) => projection,
            Err(error) => {
                copy_in_place(x, &workspace.outer_previous);
                return Err(error);
            }
        };
        let proved = last_projection.proof.is_some();
        if proved {
            // The iteration does not count for `x`, which stays the last one
            // completed before the proof. Constant iteration runs on from
            // there, and drops what it finds.
            copy_in_place(x, &workspace.outer_previous);
            if !constant_iteration {
                break;
            }
        }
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
        let gradient = problem.gradient_into(x.as_slice(), workspace.gradient.as_mut_slice());
        unless_proved(proved, gradient, ())?;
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
        let verdict = passes(
            &judge,
            &mut rows,
            uniform,
            Scratch {
                // Free until the next step copies `x` into it.
                trial: workspace.outer_previous.as_mut_slice(),
                trial_gradient: workspace.trial_gradient.as_mut_slice(),
                slopes: workspace.box_increment.as_mut_slice(),
                // Free after the projection, unless it holds a proof.
                first_prices: workspace.weights.as_mut_slice(),
            },
            &mut last_failed,
            proved,
        );
        let failed = Verdict {
            passed: false,
            by_projection_prices: false,
        };
        let verdict = unless_proved(proved, verdict, failed)?;
        // An assignment, not a set-once flag: when the loop ends `converged` is
        // about the returned point (RFC 029 §5.1).
        converged = verdict.passed;
        // With a `max_objective_gap`, `converged` also needs a bound within
        // it.
        let sizes = workspace.trial_gradient.as_mut_slice();
        let mut found = None;
        if let Some(most) = config.max_objective_gap {
            if converged || constant_iteration {
                let gap = unless_proved(proved, judge.bound(&rows, sizes), None)?;
                converged &= gap.is_some_and(|gap| gap <= most);
                found = Some(gap);
            }
        }
        let returns_early = converged && !constant_iteration;
        // Under constant iteration the pass over the rows is made whatever the
        // step and the test say.
        if constant_iteration || (!converged && small_step) {
            let violation = max_constraint_violation(problem, x);
            let violation = unless_proved(proved, violation, S::zero())?;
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
                None => unless_proved(proved, judge.bound(&rows, sizes), None)?,
            };
        }
        if constant_iteration {
            // The refinement is made whatever the first test finds, so the
            // prices that passed are put back.
            let hold = proved || !verdict.by_projection_prices;
            let prices = workspace.multipliers.as_mut_slice();
            copy_unless(workspace.weights.as_slice(), prices, hold);
        }
        if returns_early {
            let violation = max_constraint_violation(problem, x)?;
            workspace.held = Held::Prices;
            let core = SolveReport::converged_early(executed);
            return Ok(ConstrainedReport::new(core, projection_cap_hits, violation)
                .with_objective_gap_bound(bound));
        }
        if stopped_moving {
            break;
        }
    }

    if let Some(violation) = last_projection.proof {
        // `executed`: those completed before the proof under early exit, else all.
        workspace.held = Held::Proof;
        let core = SolveReport::infeasible(executed);
        return Ok(ConstrainedReport::new(core, projection_cap_hits, violation));
    }
    let violation = max_constraint_violation(problem, x)?;
    if converged {
        workspace.held = Held::Prices;
    }
    let core = if converged {
        SolveReport::converged_at_cap(max_iterations)
    } else if stopped_moving {
        SolveReport::not_converged_stalled(executed)
    } else {
        SolveReport::not_converged_cap(max_iterations)
    };
    Ok(
        ConstrainedReport::new(core, projection_cap_hits, violation)
            .with_objective_gap_bound(bound),
    )
}

/// What the test of `converged` found.
struct Verdict {
    passed: bool,
    /// It passed with the prices of the projection, before any refinement.
    by_projection_prices: bool,
}

/// The buffers the test of `converged` writes in.
struct Scratch<'a, S> {
    trial: &'a mut [S],
    trial_gradient: &'a mut [S],
    slopes: &'a mut [S],
    /// Under constant iteration, the projection's prices, kept while they are
    /// refined; not written while it holds a proof.
    first_prices: &'a mut [S],
}

/// The test of `converged` at a projected point: the rows met, and every
/// variable passing with the projection's prices or, at a stopped point, with
/// prices refined on the rows at their limits.
fn passes<P, S>(
    judge: &Judge<'_, P>,
    rows: &mut Rows<'_, P::Constraints, S>,
    uniform: Option<S>,
    scratch: Scratch<'_, S>,
    last_failed: &mut usize,
    proved: bool,
) -> Result<Verdict, SolverError>
where
    P: QuadraticProgram<Scalar = S>,
    S: FiniteScalar + MetricScalar + DivisibleScalar + AccumulateScalar,
{
    let Scratch {
        trial,
        trial_gradient,
        slopes,
        first_prices,
    } = scratch;
    judge.price_rows(rows, uniform)?;
    if judge.every {
        copy_unless(rows.prices, first_prices, proved);
    }
    let met = rows.met(judge.x, judge.projection_tolerance)?;
    if !met && !judge.every {
        return Ok(Verdict {
            passed: false,
            by_projection_prices: false,
        });
    }
    let first = judge.variables(rows, trial, trial_gradient, last_failed)?;
    let by_projection_prices = met && first;
    let mut passed = by_projection_prices;
    if judge.stopped && (judge.every || !passed) {
        judge.refine(rows, slopes)?;
        let second = judge.variables(rows, trial, trial_gradient, last_failed)?;
        passed |= met && second;
    }
    Ok(Verdict {
        passed,
        by_projection_prices,
    })
}

#[cfg(test)]
mod tests;
