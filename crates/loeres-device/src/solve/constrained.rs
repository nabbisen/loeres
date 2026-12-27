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
//! Consumes [`loeres::QuadraticProgram`] directly — S1's blanket-implemented
//! core contract — rather than a separate device-only problem trait. The
//! contract carries no `step_scale`, so it is supplied as its own parameter,
//! not sourced from `problem` (RFC 027 §0.2.1: the adapter from a
//! `QuadraticProgram` to a kernel is this function itself).

use loeres::{
    AccumulateScalar, AsCoreReport, DivisibleScalar, Extent, Fault, FiniteScalar, Input,
    InputFault, MatrixAccess, MetricScalar, Narrowed, QuadraticProgram, SolveReport, SolveStatus,
    SolverError, VectorAccess, VectorAccessMut,
};
use loeres_backend_static::array::FixedVector;
use loeres_backend_static::workspace::WorkspaceFootprint;

use crate::config::TimingMode;
use crate::workspace::{DeviceWorkspace, DeviceWorkspaceDiagnostic};

/// The workspace, and `x` with it, are built for the program's size, or this is
/// a [`SolverError::DimensionMismatch`]; where a size does not fit the
/// payload's `u32`, it is too large. Never truncated.
fn require_built(extent: Extent, required: usize, built: usize) -> Result<(), SolverError> {
    if built == required {
        return Ok(());
    }
    match (u32::try_from(required), u32::try_from(built)) {
        (Ok(expected), Ok(actual)) => Err(SolverError::DimensionMismatch {
            input: Input::Workspace,
            extent,
            expected,
            actual,
        }),
        _ => Err(SolverError::InvalidDimension(InputFault::new(
            Input::Workspace,
            Fault::TooLarge,
        ))),
    }
}

/// An input of `fault`'s kind that breaks a rule.
#[inline]
const fn invalid(input: Input, fault: Fault) -> SolverError {
    SolverError::InvalidInput(InputFault::new(input, fault))
}

/// A value of `input` that is not finite, before the solve.
#[inline]
const fn non_finite(input: Input) -> InputFault {
    InputFault::new(input, Fault::NotFinite)
}

/// The value, or [`SolverError::Overflow`] if it is outside the scalar's range.
#[inline]
fn within<S>(narrowed: Narrowed<S>) -> Result<S, SolverError> {
    match narrowed {
        Narrowed::Within(value) => Ok(value),
        Narrowed::Above | Narrowed::Below => Err(SolverError::Overflow),
    }
}

/// Runtime execution policy for the constrained kernel (RFC 027 §11.3): the
/// outer bound and tolerance mirror [`crate::config::DeviceSolveConfig`]
/// unchanged; `projection_max_sweeps` and `projection_tolerance` are new,
/// bounding and terminating the inner Dykstra loop independently of the outer
/// gradient loop.
#[derive(Copy, Clone, Debug)]
pub struct ConstrainedSolveConfig<S> {
    /// Maximum outer gradient iterations (must be `> 0`).
    pub max_iterations: u32,
    /// The outer criterion is met when one whole outer step (gradient move plus
    /// projection) moves no coordinate by more than this.
    ///
    /// It bounds how far the point moved in the last step, **not** the distance
    /// to the minimizer or the objective gap. A smaller value is a stricter
    /// test, and still no bound: see [`loeres::SolveStatus::Converged`].
    pub tolerance: S,
    /// Execution timing policy for the outer loop.
    pub timing_mode: TimingMode,
    /// Maximum Dykstra sweeps per outer-iteration projection (must be `> 0`).
    ///
    /// **The cap must suit `projection_tolerance`.** Dykstra converges linearly
    /// at a rate set by the angles between constraint normals, so tight
    /// tolerances need far more sweeps than loose ones — on the review-054
    /// regression polytope, roughly 2700 sweeps at `1e-12`. There is no
    /// default: a cap that is too small for the tolerance is not an error, it
    /// is reported as `projection_cap_hits > 0` (RFC 027 §11.3, §11.6). The
    /// violation of a cut-off projection can still be `0`.
    pub projection_max_sweeps: u32,
    /// Inner convergence tolerance. A projection is converged only when, in
    /// the same sweep, the iterate's change, the multipliers' change, **and**
    /// the terminal constraint violation are all within this bound (RFC 027
    /// §0.3.3) — a dual method may not be stopped on the primal iterate alone.
    /// An outer step within `tolerance` reads `Converged` only if the violation is
    /// within it too, and `infeasibility_evidence` is set only if it is not.
    ///
    /// Nothing else is checked against it: it is no bound on the distance to
    /// the exact projection, or to the minimizer.
    pub projection_tolerance: S,
}

impl<S: FiniteScalar + MetricScalar> ConstrainedSolveConfig<S> {
    /// Validate the *structural* config rules (RFC 005 §6 pattern, extended):
    /// both caps `> 0`, both tolerances finite and non-negative. Whether zero
    /// tolerance is meaningful is a caller concern, not rejected here.
    pub fn validate(&self) -> Result<(), SolverError> {
        if self.max_iterations == 0 {
            return Err(invalid(Input::MaxIterations, Fault::NotPositive));
        }
        if !self.tolerance.is_finite() {
            return Err(SolverError::NonFiniteInput(non_finite(Input::Tolerance)));
        }
        if self.tolerance < S::zero() {
            return Err(invalid(Input::Tolerance, Fault::Negative));
        }
        if self.projection_max_sweeps == 0 {
            return Err(invalid(Input::ProjectionMaxSweeps, Fault::NotPositive));
        }
        if !self.projection_tolerance.is_finite() {
            let fault = non_finite(Input::ProjectionTolerance);
            return Err(SolverError::NonFiniteInput(fault));
        }
        if self.projection_tolerance < S::zero() {
            return Err(invalid(Input::ProjectionTolerance, Fault::Negative));
        }
        Ok(())
    }
}

/// Constrained-kernel solve outcome (RFC 027 §11.3): a thin wrapper over the
/// RFC 014 core [`SolveReport`], carrying the two fields the RFC requires so
/// the kernel never claims exact feasibility it did not verify —
/// `projection_cap_hits` counts outer iterations whose Dykstra projection hit
/// `projection_max_sweeps` without converging; `max_constraint_violation` is
/// `max(0, maxᵢ(aᵢᵀx − bᵢ))` at the returned iterate (box violation is zero by
/// construction, since the box step is exact `clamp` and always the final
/// operation of a completed sweep).
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct ConstrainedSolveReport<S> {
    core: SolveReport,
    projection_cap_hits: u32,
    max_constraint_violation: S,
    infeasibility_evidence: bool,
}

impl<S: Copy> ConstrainedSolveReport<S> {
    /// Wrap a core [`SolveReport`] with the constrained-kernel fields.
    /// `infeasibility_evidence` starts `false`; see
    /// [`with_infeasibility_evidence`](Self::with_infeasibility_evidence).
    #[inline]
    #[must_use]
    pub const fn from_core(
        core: SolveReport,
        projection_cap_hits: u32,
        max_constraint_violation: S,
    ) -> Self {
        Self {
            core,
            projection_cap_hits,
            max_constraint_violation,
            infeasibility_evidence: false,
        }
    }

    /// Set [`infeasibility_evidence`](Self::infeasibility_evidence).
    #[inline]
    #[must_use]
    pub const fn with_infeasibility_evidence(mut self, infeasibility_evidence: bool) -> Self {
        self.infeasibility_evidence = infeasibility_evidence;
        self
    }

    /// The wrapped core report.
    #[inline]
    #[must_use]
    pub const fn core(&self) -> SolveReport {
        self.core
    }

    /// The solve status.
    #[inline]
    #[must_use]
    pub const fn status(&self) -> SolveStatus {
        self.core.status()
    }

    /// The number of outer iterations actually executed.
    #[inline]
    #[must_use]
    pub const fn iterations_executed(&self) -> u32 {
        self.core.iterations_executed()
    }

    /// How many outer iterations' projection hit `projection_max_sweeps`
    /// without converging. Zero does not by itself prove every projection was
    /// exact — the cap could sit exactly at the convergence point — but a
    /// non-zero count is honest evidence the projection was inexact at least
    /// once.
    #[inline]
    #[must_use]
    pub const fn projection_cap_hits(&self) -> u32 {
        self.projection_cap_hits
    }

    /// `max(0, maxᵢ(aᵢᵀx − bᵢ))` at the returned iterate, as computed; the box
    /// always holds exactly, by construction. Positive means the returned point
    /// is only feasible-approximate. Zero means every linear inequality computes
    /// as met: over `f32` and `f64` the sum is rounded to nearest, which can
    /// hide a violation that is small beside a row's terms.
    #[inline]
    #[must_use]
    pub const fn max_constraint_violation(&self) -> S {
        self.max_constraint_violation
    }

    /// A **heuristic observation** that the polyhedron may be empty (RFC 034
    /// Amendment 2); not a status and not a proof. Set only at an outer step within
    /// `tolerance` whose final projection hit `projection_max_sweeps`, when the cap was at
    /// least 64 sweeps, `max|λ|` at the final sweep was at least 1.9 times its value
    /// at the midpoint sweep, the terminal violation was not shrinking between the
    /// two, and the violation exceeds `projection_tolerance`.
    ///
    /// It is wrong in **both** directions. It misses most weakly infeasible systems
    /// (on random infeasible polytopes it is set for 15% to 45% of them, depending on
    /// the cap, and for about 86% of the strongly infeasible ones at a cap of 3000),
    /// and it can be set on a *feasible* problem whose projection would need far more
    /// than the cap to converge (about `3e-5` of random feasible near-(anti)parallel
    /// trials, `2e-4` of thin slivers). No signal computed inside the cap separates a
    /// feasible wedge that needs `10^7` sweeps from an infeasible system.
    #[inline]
    #[must_use]
    pub const fn infeasibility_evidence(&self) -> bool {
        self.infeasibility_evidence
    }
}

impl<S: Copy> AsCoreReport for ConstrainedSolveReport<S> {
    #[inline]
    fn as_core_report(&self) -> SolveReport {
        self.core
    }
}

/// Scratch workspace for the constrained projected first-order kernel.
///
/// `M ≥ 1` is const-asserted (RFC 027 §0.2.4): a device problem with no
/// inequalities is `ProjectedFirstOrderWorkspace` and the RFC 006 entrypoint,
/// never an `M = 0` instantiation of this type.
///
/// Footprint is `(3N + 2M)·size_of::<S>() + header` (RFC 027 §11.4): three
/// `N`-length buffers — `outer_previous`, the box increment, and `gradient` —
/// and two `M`-length ones. `outer_previous` must survive unchanged across
/// every sweep of a projection so the outer criterion can compare the final
/// projected iterate against it (RFC 006's criterion, kept unchanged), which
/// rules out reusing it or the box increment as scratch; `gradient`'s role
/// ends once the candidate is formed, so `dykstra_project` reuses it as the
/// per-sweep "iterate before this sweep" snapshot.
pub struct ConstrainedProjectedWorkspace<S, const N: usize, const M: usize> {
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
    diagnostic: loeres::DiagnosticSnapshot,
}

impl<S, const N: usize, const M: usize> ConstrainedProjectedWorkspace<S, N, M> {
    /// Build a workspace from five caller-owned scratch buffers. Contents are
    /// irrelevant: every buffer is overwritten before it is read
    /// (overwrite-on-use, RFC 005 §7).
    #[inline]
    pub const fn new(
        gradient: FixedVector<S, N>,
        outer_previous: FixedVector<S, N>,
        box_increment: FixedVector<S, N>,
        multipliers: FixedVector<S, M>,
        row_norms_sq: FixedVector<S, M>,
    ) -> Self {
        const {
            assert!(
                M > 0,
                "ConstrainedProjectedWorkspace requires M > 0; a device problem with \
                 no inequalities uses the RFC 006 entrypoint (RFC 027 §0.2.4)"
            );
        }
        Self {
            gradient,
            outer_previous,
            box_increment,
            multipliers,
            row_norms_sq,
            diagnostic: loeres::DiagnosticSnapshot::EMPTY,
        }
    }
}

impl<S, const N: usize, const M: usize> DeviceWorkspace for ConstrainedProjectedWorkspace<S, N, M> {
    #[inline]
    fn reset_for_entry(&mut self) {
        // Overwrite-on-use: every N/M buffer is reset to zero (or otherwise
        // overwritten) at the point it is first used within a solve, not
        // here — `dykstra_project` zeroes the box increment and multipliers at
        // the start of every call, and boundary validation overwrites `row_norms_sq`
        // before the loop reads it.
        self.diagnostic = loeres::DiagnosticSnapshot::EMPTY;
    }
}

impl<S, const N: usize, const M: usize> DeviceWorkspaceDiagnostic
    for ConstrainedProjectedWorkspace<S, N, M>
{
    #[inline]
    fn diagnostic(&self) -> loeres::DiagnosticSnapshot {
        self.diagnostic
    }
}

impl<S, const N: usize, const M: usize> WorkspaceFootprint
    for ConstrainedProjectedWorkspace<S, N, M>
{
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
/// skippable: shapes agree with `N`/`M`; `c`, `Q`, `A` and `b` are finite; `lo ≤
/// hi`, both finite; no row of `A` is all zero; `step_scale` finite and `> 0`;
/// the config's own structural rules. Writes the precomputed, validated `‖aᵢ‖²`
/// into `workspace.row_norms_sq`.
///
/// `Q` symmetry/positive-semidefiniteness is a caller precondition, never
/// checked (RFC 027 §11.5). The loop consumes the gradient only through
/// [`QuadraticProgram`]'s own oracle; `c` and `Q` are read here to refuse, by
/// name, a value the caller wrote that is not finite (RFC 082 §3.5).
fn validate_boundary<P, S, const N: usize, const M: usize>(
    problem: &P,
    step_scale: S,
    config: &ConstrainedSolveConfig<S>,
    workspace: &mut ConstrainedProjectedWorkspace<S, N, M>,
) -> Result<(), SolverError>
where
    P: QuadraticProgram<S>,
    S: FiniteScalar + MetricScalar + DivisibleScalar + AccumulateScalar,
{
    config.validate()?;

    let shape = problem.shape()?;
    require_built(Extent::Variables, shape.variables, N)?;
    require_built(Extent::Constraints, shape.constraints, M)?;

    if !step_scale.is_finite() {
        return Err(SolverError::NonFiniteInput(non_finite(Input::Step)));
    }
    if step_scale <= S::zero() {
        return Err(invalid(Input::Step, Fault::NotPositive));
    }

    // `c` and `Q` before the step-size test, which reads `Q`: an entry that is
    // not finite is not a step too large.
    let c = problem.linear_term();
    for j in 0..N {
        if !c.get(j)?.is_finite() {
            let fault = non_finite(Input::LinearTerm).at_element(j);
            return Err(SolverError::NonFiniteInput(fault));
        }
    }
    let q = problem.hessian();
    for i in 0..N {
        for j in 0..N {
            if !q.get(i, j)?.is_finite() {
                let fault = non_finite(Input::Hessian).at_entry(i, j);
                return Err(SolverError::NonFiniteInput(fault));
            }
        }
    }
    reject_step_over_two_over_l(problem, step_scale, N)?;

    let lo = problem.lower_bounds();
    let hi = problem.upper_bounds();
    for j in 0..N {
        let loj = lo.get(j)?;
        let hij = hi.get(j)?;
        for (input, value) in [(Input::LowerBound, loj), (Input::UpperBound, hij)] {
            if !value.is_finite() {
                let fault = non_finite(input).at_element(j);
                return Err(SolverError::NonFiniteInput(fault));
            }
        }
        if loj > hij {
            let fault = InputFault::new(Input::LowerBound, Fault::LowerAboveUpper).at_element(j);
            return Err(SolverError::InvalidInput(fault));
        }
    }

    let a = problem.constraint_matrix();
    for i in 0..M {
        let mut accumulated = S::zero().widen();
        let mut sum_sq = S::zero();
        let mut all_zero = true;
        for j in 0..N {
            let aij = a.get(i, j)?;
            if !aij.is_finite() {
                let fault = non_finite(Input::ConstraintMatrix).at_entry(i, j);
                return Err(SolverError::NonFiniteInput(fault));
            }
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

    let b = problem.constraint_rhs();
    for i in 0..M {
        if !b.get(i)?.is_finite() {
            let fault = non_finite(Input::ConstraintRhs).at_element(i);
            return Err(SolverError::NonFiniteInput(fault));
        }
    }

    Ok(())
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
    P: QuadraticProgram<S>,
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
/// (§0.3.3); the violation pass is evaluated only in a sweep where the first
/// two already hold. Reports whether the sweep cap bound without that happening,
/// and whether the multipliers were diverging at the end of a capped run
/// (RFC 034).
///
/// Under `ConstantIteration` (RFC 078 §3.4) every sweep runs and visits every
/// row, the criterion is computed, all of it, at the final sweep only, and the
/// projection is capped when it is not met there.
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
    workspace: &mut ConstrainedProjectedWorkspace<S, N, M>,
    config: &ConstrainedSolveConfig<S>,
) -> Result<Projection, SolverError>
where
    P: QuadraticProgram<S>,
    S: FiniteScalar + MetricScalar + DivisibleScalar + AccumulateScalar,
{
    zero_in_place(&mut workspace.box_increment);
    zero_in_place(&mut workspace.multipliers);

    let lo = problem.lower_bounds();
    let hi = problem.upper_bounds();
    let a = problem.constraint_matrix();
    let b = problem.constraint_rhs();
    let every_sweep = runs_every_step(config.timing_mode);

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
            let bi = b.get(i)?;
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
            let loj = lo.get(j)?;
            let hij = hi.get(j)?;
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
        if every_sweep {
            // `&`, not `&&`: the work must not depend on what each part finds.
            if sweep == final_sweep {
                let met = change.lte_tolerance(tolerance)
                    & lambda_change.lte_tolerance(tolerance)
                    & snap.final_violation.lte_tolerance(tolerance);
                cap_hit = !met;
            }
        } else if change.lte_tolerance(tolerance)
            && lambda_change.lte_tolerance(tolerance)
            && max_constraint_violation(problem, x)?.lte_tolerance(tolerance)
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
    P: QuadraticProgram<S>,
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
/// `step_scale` is supplied directly rather than read from `problem`, since
/// [`QuadraticProgram`] carries no execution parameter (RFC 027 §0.2.1).
/// Validation (`config`, then boundary) runs before the loop; thereafter each
/// outer iteration computes `∇f(x)`, forms the candidate `x − step_scale·∇f(x)`,
/// and projects it onto `C = {lo ≤ x ≤ hi} ∩ {Ax ≤ b}` via bounded Dykstra
/// sweeps, stopping when the outer step's net change is within
/// `config.tolerance` (RFC 006's existing outer criterion, unchanged).
/// `Converged` additionally requires the terminal constraint violation to be
/// within `config.projection_tolerance` (RFC 027 §0.5.1) **and** the final outer
/// iteration's projection must have returned without hitting
/// `projection_max_sweeps` (RFC 033): an outer step within `tolerance` whose iterate
/// is infeasible, or came from a capped projection, is `NotConverged` with
/// `NoProgress`.
/// `projection_cap_hits` still counts every capped projection; only the final one
/// decides the status.
///
/// Under `ConstantIteration` the criterion is evaluated at the **final**
/// iteration, so `converged_at_cap` is a claim about the returned iterate, not
/// about an earlier step (RFC 029 §5.4); with §0.5.1 it requires that step
/// to be within `tolerance` and the violation within `projection_tolerance`.
///
/// Timing modes: under `EarlyExitAllowed` the kernel returns as soon as the
/// outer criterion is met, and each projection stops as soon as it has
/// converged. Under `ConstantIteration` it runs exactly `max_iterations` outer
/// iterations of exactly `projection_max_sweeps` sweeps each (RFC 078 §3.4).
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
/// A value the caller wrote that is not finite, in the configuration,
/// `step_scale`, `c`, `Q`, the bounds, `A`, `b` or the initial `x`, is
/// [`SolverError::NonFiniteInput`], found before the first iteration, with the
/// input and place. One that the solve itself produces, such as a gradient that
/// is not finite, is [`SolverError::NumericalDomain`].
///
/// A value that does not fit the scalar is [`SolverError::Overflow`], never a
/// clamped number (RFC 077). After an error `x` holds the last completed outer
/// iterate, or the initial guess, never a candidate awaiting projection.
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
pub fn solve_constrained_projected_first_order<P, S, const N: usize, const M: usize>(
    problem: &P,
    step_scale: S,
    x: &mut FixedVector<S, N>,
    workspace: &mut ConstrainedProjectedWorkspace<S, N, M>,
    config: &ConstrainedSolveConfig<S>,
) -> Result<ConstrainedSolveReport<S>, SolverError>
where
    P: QuadraticProgram<S>,
    S: FiniteScalar + MetricScalar + DivisibleScalar + AccumulateScalar,
{
    workspace.reset_for_entry();
    validate_boundary(problem, step_scale, config, workspace)?;

    for (j, xi) in x.as_slice().iter().enumerate() {
        if !xi.is_finite() {
            let fault = non_finite(Input::Start).at_element(j);
            return Err(SolverError::NonFiniteInput(fault));
        }
    }

    let tolerance = config.tolerance;
    let max_iterations = config.max_iterations;
    let constant_iteration = runs_every_step(config.timing_mode);

    let mut converged = false;
    // What the *final* outer iteration's projection reported (RFC 033: whether it
    // hit its sweep cap; RFC 034: whether its multipliers were diverging).
    // Assigned every iteration, like `converged`: it must describe the returned
    // iterate, not an earlier one.
    let mut last_projection = Projection {
        capped: false,
        infeasibility_evidence: false,
    };
    let mut projection_cap_hits: u32 = 0;
    let mut executed: u32 = 0;
    while executed < max_iterations {
        copy_in_place(&mut workspace.outer_previous, x);
        problem.gradient_into(x, &mut workspace.gradient)?;
        let projection = form_candidate(x, &workspace.gradient, step_scale)
            .and_then(|()| dykstra_project(problem, x, workspace, config));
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
        // An assignment, not a set-once flag: when the loop ends `converged`
        // is the *last* iteration's result (RFC 029 §5.1).
        converged = change.lte_tolerance(tolerance);
        if converged && !constant_iteration {
            // RFC 027 §0.5.1: a stationary outer step is `Converged` only
            // at a feasible iterate; a capped projection has a fixed point
            // even when the polyhedron is empty. RFC 033: and only when the
            // projection that produced it was not capped, since a capped
            // projection returns a feasible point that need not be *the*
            // projection.
            let violation = max_constraint_violation(problem, x)?;
            let feasible = violation.lte_tolerance(config.projection_tolerance);
            let core = stationary_report(
                feasible,
                last_projection,
                executed,
                SolveReport::converged_early(executed),
            );
            return Ok(
                ConstrainedSolveReport::from_core(core, projection_cap_hits, violation)
                    .with_infeasibility_evidence(infeasibility_evidence_of(
                        feasible,
                        last_projection,
                    )),
            );
        }
    }

    let violation = max_constraint_violation(problem, x)?;
    let feasible = violation.lte_tolerance(config.projection_tolerance);
    let core = if !converged {
        SolveReport::not_converged_cap(max_iterations)
    } else {
        // Stationary at the final iteration; decided exactly as at the early exit.
        stationary_report(
            feasible,
            last_projection,
            max_iterations,
            SolveReport::converged_at_cap(max_iterations),
        )
    };
    // The evidence is observed only at a stationary outer step (Amendment 1 §0.1.5).
    Ok(
        ConstrainedSolveReport::from_core(core, projection_cap_hits, violation)
            .with_infeasibility_evidence(
                converged && infeasibility_evidence_of(feasible, last_projection),
            ),
    )
}

#[cfg(test)]
mod tests;
