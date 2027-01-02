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
//! The step is the config's, since the contract carries none (§0.2.1).
//!
//! `m = 0` is accepted at runtime — a zero-row `MatrixAccess`, canonically
//! core's `MatrixView` over an empty slice (§0.2.2) — and short-circuits to the
//! single exact box projection with no Dykstra sweep, so it performs precisely
//! the RFC 016 step (§0.2.3). It additionally rejects one step for all at or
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
    Narrowed, OrderedScalar, QuadraticProgram, SolveReport, SolverError, Step, VectorAccess,
    VectorAccessMut,
};
use loeres_backend_std::DenseVector;

use crate::batch::{BatchItemOutcome, ClusterSolution, ItemReport};
use crate::convexity::{NEEDS_SCRATCH, check_in_full};
use crate::fault::{bad_size, invalid, non_finite, require_size, scan_slice};
use crate::model::{ClusterRecord, FiniteEvidence, try_zeros};
use crate::runtime::ClusterValidationPolicy;
use crate::solve::meter::{Halt, Limit, Meter};
use crate::solve::proof::{Claim, Due, Held, Schedule};
use crate::solve::steps::{Stride, per_variable, weighted};
use crate::solve::stopping::{Judge, Rows, poll_cancelled, value};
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
/// Nine buffers, the device workspace's `5N + 3M` and one of `m` more:
/// `gradient`, `outer_previous`, `box_increment`, `trial_gradient` and the steps
/// of [`Step::PerVariable`] (each `n`), and `multipliers`, `row_norms_sq`,
/// `weights` and, for a solve stopped inside a projection, the prices of the
/// last test (each `m`). `outer_previous` must
/// survive unchanged across every sweep of a projection, so that the change of
/// the step can be measured against it; `gradient`'s role ends once the
/// candidate is formed, so the projection reuses it as the per-sweep "iterate
/// before this sweep" snapshot. After the step, the test of `converged` uses
/// `outer_previous` and `box_increment` as its scratch, and turns the
/// multipliers into prices. `m` may be zero, in which case the four
/// `m`-length buffers are empty.
///
/// After a solve it gives back the proof of an `Infeasible`
/// ([`infeasibility_weights`](Self::infeasibility_weights)) or the prices of a
/// `Converged` ([`constraint_prices`](Self::constraint_prices)).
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
    /// `‖aᵢ‖²`; under `Step::PerVariable`, `Σⱼ (aᵢⱼ dⱼ) aᵢⱼ`.
    row_norms_sq: Vec<S>,
    /// The step of each variable, written under `Step::PerVariable` only.
    steps: Vec<S>,
    trial_gradient: DenseVector<S>,
    convexity: Vec<S>,
    /// The multipliers at the last test of the weights; once one has proved the
    /// problem infeasible, the weights of that proof (RFC 081 §5).
    weights: Vec<S>,
    /// The multipliers as the last test left them, which a projection
    /// overwrites (RFC 083).
    kept_prices: Vec<S>,
    /// What the last solve left to be read.
    held: Held,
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
            steps: try_zeros(variables)?,
            trial_gradient: vector()?,
            convexity: Vec::new(),
            weights: try_zeros(constraints)?,
            kept_prices: try_zeros(constraints)?,
            held: Held::Nothing,
        })
    }

    /// The weights that proved the last solve `Infeasible`, one `λᵢ ≥ 0` a row,
    /// so that the proof can be checked (RFC 081 §5): with `a = Aᵀλ`,
    /// `Σⱼ min(aⱼ loⱼ, aⱼ hiⱼ) − Σᵢ λᵢ bᵢ` is above
    /// `projection_tolerance · Σᵢ λᵢ`. Only their ratios mean anything.
    ///
    /// `None` after any other outcome, after an error, and before a solve.
    #[must_use]
    pub fn infeasibility_weights(&self) -> Option<&[S]> {
        matches!(self.held, Held::Proof).then_some(self.weights.as_slice())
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
        matches!(self.held, Held::Prices).then_some(self.multipliers.as_slice())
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
    meter: &Meter<'_>,
) -> Result<S, SolverError>
where
    P: QuadraticProgram<Scalar = S>,
    S: FiniteScalar + MetricScalar + AccumulateScalar,
{
    meter.rows(1);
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
///
/// A sweep does not start once a limit is reached: the projection then ends,
/// neither capped nor proved, and the meter names the limit.
fn dykstra_project<P, S>(
    problem: &P,
    x: &mut DenseVector<S>,
    workspace: &mut ConstrainedWorkspace<S>,
    config: &ConstrainedConfig<S>,
    ctx: &ClusterExecutionContext,
    m: usize,
    meter: &Meter<'_>,
) -> Result<Projection, SolverError>
where
    P: QuadraticProgram<Scalar = S>,
    S: FiniteScalar + MetricScalar + DivisibleScalar + AccumulateScalar,
{
    let n = x.len();
    let per_variable = matches!(config.step, Step::PerVariable);
    zero_dense(&mut workspace.box_increment);
    for value in workspace
        .multipliers
        .iter_mut()
        .chain(workspace.weights.iter_mut())
    {
        *value = S::zero();
    }

    let lo = problem.lower_bounds();
    let hi = problem.upper_bounds();
    let a = problem.constraint_matrix();
    let b = problem.constraint_rhs();
    let tolerance = config.projection_tolerance;

    let mut schedule = Schedule::new(config.projection_max_sweeps);
    let claim = Claim {
        a,
        b,
        lower: lo,
        upper: hi,
        tolerance,
        meter,
    };

    for sweep in 0..config.projection_max_sweeps {
        if poll_cancelled(ctx, sweep) {
            return Err(SolverError::Cancelled);
        }
        if !meter.may_start()? {
            return Ok(Projection {
                capped: false,
                proved: false,
            });
        }
        // One reading for the rows' values and one to move along them.
        meter.rows(2);
        for j in 0..n {
            workspace.gradient.set(j, x.get(j)?)?;
        }

        // One cyclic Hildreth pass over the halfspaces.
        // Whether any multiplier changed at all, and whether every change is
        // within the tolerance, by what it moves the row's value.
        let mut lambda_moved = S::zero();
        let mut multipliers_settled = true;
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
            let norm_sq = slot(&workspace.row_norms_sq, i)?;
            let new_lambda = match residual.checked_div(norm_sq) {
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
            multipliers_settled &=
                measured.is_some_and(|measured| measured.lte_tolerance(tolerance));
            for j in 0..n {
                let mut along = a.get(i, j)?;
                if per_variable {
                    let step = slot(&workspace.steps, j)?;
                    along = weighted(along, step).ok_or(SolverError::Overflow)?;
                }
                let adjusted = within(S::narrow(S::wide_sub_product(
                    x.get(j)?.widen(),
                    diff,
                    along,
                )))?;
                if !adjusted.is_finite() {
                    return Err(SolverError::NumericalDomain);
                }
                x.set(j, adjusted)?;
            }
            set_slot(&mut workspace.multipliers, i, new_lambda)?;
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

        // Before the test of the sweep: a proof ends the solve (RFC 081 §5).
        match schedule.due(sweep + 1) {
            Due::Nothing => {}
            Due::Remember => workspace.weights.copy_from_slice(&workspace.multipliers),
            Due::Test => {
                if claim.test(&workspace.multipliers, &mut workspace.weights)? {
                    return Ok(Projection {
                        capped: false,
                        proved: true,
                    });
                }
            }
        }

        // A sweep that leaves `x` and every multiplier as it found them would
        // only repeat: no held row can come closer (RFC 081 §0.8).
        let stalled = change.is_zero() && lambda_moved.is_zero();
        // The multipliers say which rows are held.
        let rows = Rows {
            a,
            b,
            prices: &mut workspace.multipliers,
        };
        if change.lte_tolerance(tolerance)
            && multipliers_settled
            && max_constraint_violation(problem, x, m, meter)?.lte_tolerance(tolerance)
            && (stalled || rows.held_met(x.as_slice(), tolerance, ctx, meter)?)
        {
            return Ok(Projection {
                capped: false,
                proved: false,
            });
        }
    }
    Ok(Projection {
        capped: true,
        proved: false,
    })
}

/// What one Dykstra projection reports (private; RFC 033, RFC 081 §5).
#[derive(Copy, Clone)]
struct Projection {
    /// The sweep cap bound before the projection converged (RFC 033).
    capped: bool,
    /// Weights have proved the problem infeasible, and are in the workspace.
    proved: bool,
}

/// Whether a point that did not pass the test will not be moved by a further
/// step, so that the solve ends `NotConverged` with `NoProgress` (RFC 081 §3):
/// `x` did not change at all, or the step was within `tolerance` and a row is
/// still broken or the projection was cut off by its cap.
fn no_progress(unchanged: bool, small_step: bool, feasible: bool, capped: bool) -> bool {
    unchanged || (small_step && (!feasible || capped))
}

/// `m = 0`: replace `x` by the single exact box projection of the gradient step,
/// with no sweep — the RFC 016 step (RFC 027 §0.2.3). A step past the range is
/// past the bound on that side.
fn box_step<P, S>(
    problem: &P,
    x: &mut DenseVector<S>,
    gradient: &DenseVector<S>,
    stride: Stride<'_, S>,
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
        let moved = S::wide_sub_product(x.get(j)?.widen(), stride.at(j)?, gj);
        let projected = match S::narrow(moved) {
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

/// `m ≥ 1`: replace `x` by the candidate `xⱼ − dⱼ·∂f/∂xⱼ`. A candidate
/// that does not fit is refused, not clamped: projecting a clamped point gives a
/// different projection (RFC 077 §4.2).
fn form_candidate<S>(
    x: &mut DenseVector<S>,
    gradient: &DenseVector<S>,
    stride: Stride<'_, S>,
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
            stride.at(j)?,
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
/// `x` is the in/out iterate. Converged, not converged and infeasible all
/// return `Ok`; fail-safe failures return `Err`; cancellation returns
/// [`SolverError::Cancelled`].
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
/// The test polls cancellation between variables and between passes.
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
/// The solve ends at once, as `InfeasibilityProved`. `x` is the last completed
/// iterate, **not a solution**; `max_constraint_violation` is that of `x`;
/// there is no `objective_gap_bound`; and `iterations_executed` counts
/// completed iterations, so it can be zero.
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
/// - **Not every empty set is proved empty.** See above.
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
    // What the last solve left is no longer offered, whatever this one does.
    workspace.held = Held::Nothing;
    if ctx.is_cancelled() {
        return Err(SolverError::Cancelled);
    }
    config.validate()?;
    let uniform = uniform_step(config.step)?;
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
    // A check told to stop by the deadline ends the solve with no iteration;
    // the checks that read the input once are still made (RFC 083 §3.3).
    let mut halt = Halt::new(ctx);
    let answer = problem.check_convexity(ValidationScope::FINITE, &mut [], &mut || halt.go_on());
    halt.answered(answer)?;

    // One step for all is tested against the curvature; a step per variable is
    // made from it.
    //
    // RFC 032: a step at or above 2/L, with L = max diag(Q) <= lambda_max, is
    // one that can diverge. The indeterminate band 2/U <= step < 2/L is NOT
    // rejected. The test is `step * L >= 2` (the same test for L > 0, no division;
    // never true for L = 0), computed as `2 − step·L ≤ 0`, so neither the product
    // nor the 2 has to fit the scalar: exactly over Q32, in rounded arithmetic
    // over f32 and f64. An O(n) scan; a NaN diagonal under trust makes the
    // comparison false and is left to the hot loop, as before this rule.
    if let Some(step_scale) = uniform {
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
    let mut checked = ValidationScope::EMPTY;
    if !halt.out_of_time() {
        let scratch = &mut workspace.convexity;
        let answer = check_in_full(problem, n, vouched, scratch, &mut || halt.go_on());
        checked = halt.answered(answer)?.unwrap_or(ValidationScope::EMPTY);
    }

    if !halt.out_of_time() {
        // The problem's own check, last: it may assume all of the above.
        problem.validate()?;
        // After every refusal a solve with one step makes (RFC 081 §6).
        if uniform.is_none() {
            let a = problem.constraint_matrix();
            let norms = &mut workspace.row_norms_sq;
            per_variable(problem, a, norms, &mut workspace.steps)?;
        }
    }

    // Trust is not recorded as a check.
    let mut checked_scope = ValidationScope::PROBLEM_CONFIG.union(checked.intersect(NEEDS_SCRATCH));
    if !finite_trusted {
        checked_scope = checked_scope.union(ValidationScope::FINITE);
    }

    // What the loop reads is counted from here (RFC 083).
    let meter = Meter::new(ctx, n, m);
    if halt.out_of_time() {
        let violation = max_constraint_violation(problem, x, m, &meter)?;
        let report = ConstrainedReport::new(Limit::Time.report(0), 0, violation);
        return Ok(ClusterRecord::new(report, checked_scope, finite_evidence));
    }

    let tolerance = config.tolerance;
    let mut projection_cap_hits: u32 = 0;
    let mut executed: u32 = 0;
    let mut converged = false;
    // The step is within `tolerance` and no further step can help: the test has
    // not passed and `x` stays, or a row stays broken, or the projection is cut
    // off (RFC 081 §3).
    let mut stopped_moving = false;
    // What the final iteration's projection reported. `m = 0` has no inner
    // projection, so it never caps and never proves.
    let mut last_projection = Projection {
        capped: false,
        proved: false,
    };
    let mut last_failed = 0;
    // The bound at the returned point (RFC 081 §4).
    let mut bound = None;
    while executed < config.max_iterations {
        if poll_cancelled(ctx, executed) {
            return Err(SolverError::Cancelled);
        }
        if !meter.may_start()? {
            break;
        }
        if executed == 0 {
            meter.gradient();
            problem.gradient_into(x.as_slice(), workspace.gradient.as_mut_slice())?;
        }
        for j in 0..n {
            workspace.outer_previous.set(j, x.get(j)?)?;
        }
        let stride = match uniform {
            Some(step) => Stride::Uniform(step),
            None => Stride::PerVariable(&workspace.steps),
        };
        let stepped = if m == 0 {
            box_step(problem, x, &workspace.gradient, stride)
        } else {
            form_candidate(x, &workspace.gradient, stride)
                .and_then(|()| dykstra_project(problem, x, workspace, config, ctx, m, &meter))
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
        if meter.stopped().is_some() {
            // Cut inside the projection: the iteration did not complete. The
            // projection has overwritten the prices of the last test and the
            // gradient, which the bound is made from.
            for j in 0..n {
                x.set(j, workspace.outer_previous.get(j)?)?;
            }
            if executed > 0 {
                workspace
                    .multipliers
                    .copy_from_slice(&workspace.kept_prices);
                meter.gradient();
                problem.gradient_into(x.as_slice(), workspace.gradient.as_mut_slice())?;
            }
            break;
        }
        if last_projection.proved {
            // The iteration did not complete: `x` is the last one that did.
            for j in 0..n {
                x.set(j, workspace.outer_previous.get(j)?)?;
            }
            let violation = max_constraint_violation(problem, x, m, &meter)?;
            workspace.held = Held::Proof;
            let core = SolveReport::infeasible(executed);
            let report = ConstrainedReport::new(core, projection_cap_hits, violation);
            return Ok(ClusterRecord::new(report, checked_scope, finite_evidence));
        }

        executed += 1;
        let mut change = P::Scalar::zero();
        for j in 0..n {
            change = change.max(x.get(j)?.sub(workspace.outer_previous.get(j)?).abs());
        }
        // The gradient at the new point, for the test and the next step.
        meter.gradient();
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
            meter: &meter,
        };
        let mut rows = Rows {
            a: problem.constraint_matrix(),
            b: problem.constraint_rhs(),
            prices: workspace.multipliers.as_mut_slice(),
        };
        converged = passes(
            &judge,
            &mut rows,
            uniform,
            // Free until the next step copies `x` into it.
            workspace.outer_previous.as_mut_slice(),
            workspace.trial_gradient.as_mut_slice(),
            workspace.box_increment.as_mut_slice(),
            &mut last_failed,
        )?;
        if meter.stopped().is_some() {
            // The test was cut short, and has not passed.
            break;
        }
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
            let violation = max_constraint_violation(problem, x, m, &meter)?;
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
        workspace
            .kept_prices
            .copy_from_slice(&workspace.multipliers);
    }

    // Stopped by a limit: the bound at the point returned, from the prices of
    // the last test.
    if meter.stopped().is_some() && bound.is_none() && executed > 0 {
        let judge = Judge {
            objective: problem,
            x: x.as_slice(),
            gradient: workspace.gradient.as_slice(),
            lower: problem.lower_bounds(),
            upper: problem.upper_bounds(),
            tolerance,
            projection_tolerance: config.projection_tolerance,
            stopped: true,
            every: false,
            ctx,
            meter: &meter,
        };
        let rows = Rows {
            a: problem.constraint_matrix(),
            b: problem.constraint_rhs(),
            prices: workspace.multipliers.as_mut_slice(),
        };
        bound = judge.bound(&rows, workspace.trial_gradient.as_mut_slice())?;
    }

    let violation = max_constraint_violation(problem, x, m, &meter)?;
    let core = if converged {
        SolveReport::converged_early(executed)
    } else if let Some(limit) = meter.stopped() {
        // Named only where it stopped something, and with the iterations that
        // completed.
        limit.report(executed)
    } else if stopped_moving {
        SolveReport::not_converged_stalled(executed)
    } else {
        SolveReport::not_converged_cap(config.max_iterations)
    };
    if converged {
        workspace.held = Held::Prices;
    }
    let report = ConstrainedReport::new(core, projection_cap_hits, violation)
        .with_objective_gap_bound(bound);
    Ok(ClusterRecord::new(report, checked_scope, finite_evidence))
}

/// The test of `converged` at a projected point: the rows met, and every
/// variable passing with the projection's prices or, at a stopped point, with
/// prices refined on the rows at their limits.
fn passes<P, S>(
    judge: &Judge<'_, P>,
    rows: &mut Rows<'_, P::Constraints, S>,
    uniform: Option<S>,
    trial: &mut [S],
    trial_gradient: &mut [S],
    slopes: &mut [S],
    last_failed: &mut usize,
) -> Result<bool, SolverError>
where
    P: QuadraticProgram<Scalar = S>,
    S: FiniteScalar + MetricScalar + DivisibleScalar + AccumulateScalar,
{
    judge.price_rows(rows, uniform)?;
    if !rows.met(judge.x, judge.projection_tolerance, judge.meter)? {
        return Ok(false);
    }
    if judge.variables(rows, trial, trial_gradient, last_failed)? {
        return Ok(true);
    }
    // A test cut short has not passed, and nothing more of it is done.
    if !judge.stopped || judge.meter.stopped().is_some() {
        return Ok(false);
    }
    judge.refine(rows, slopes)?;
    if judge.meter.stopped().is_some() {
        return Ok(false);
    }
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
