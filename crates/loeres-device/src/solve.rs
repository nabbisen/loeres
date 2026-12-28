//! Deterministic solve entrypoints.
//!
//! The baseline box/bound-constrained projected first-order device kernel
//! (RFC 006): bounded-iteration, allocation-free, validates inputs before the
//! loop, never panics on expected failure, and reports outcomes in a
//! [`BoxReport`](loeres::BoxReport). Available under the `owned-arrays`
//! feature, since the primal/gradient work vectors are fixed-size owned static
//! arrays.
//!
//! The same loop over a box **and** linear inequalities `Ax <= b` is
//! [`solve_constrained_projected_first_order`] (RFC 027), which projects with
//! bounded Dykstra sweeps and reports `projection_cap_hits` and the terminal
//! `max_constraint_violation` beside the status.

#[cfg(feature = "owned-arrays")]
#[cfg_attr(docsrs, doc(cfg(feature = "owned-arrays")))]
pub use owned::{ProjectedFirstOrderWorkspace, solve_projected_first_order};

#[cfg(feature = "owned-arrays")]
mod constrained;
#[cfg(feature = "owned-arrays")]
#[cfg_attr(docsrs, doc(cfg(feature = "owned-arrays")))]
pub use constrained::{ConstrainedProjectedWorkspace, solve_constrained_projected_first_order};

#[cfg(all(test, feature = "owned-arrays"))]
mod tests;

#[cfg(feature = "owned-arrays")]
mod owned {
    use loeres::{
        AccumulateScalar, BoxBounds, BoxConfig, BoxOnly, BoxReport, DiagnosticSnapshot, Extent,
        Fault, FiniteScalar, Input, InputFault, MetricScalar, Narrowed, SolveReport, SolverError,
    };
    use loeres_backend_static::array::FixedVector;

    use crate::boundary::{require_ordered, require_size, scan_slice, uniform_step};
    use crate::config::TimingMode;
    use crate::workspace::{DeviceWorkspace, DeviceWorkspaceDiagnostic};

    /// Scratch workspace for the projected first-order kernel.
    ///
    /// Pure scratch (I2): the solution vector is a separate `&mut x` parameter,
    /// not stored here. Carries the gradient buffer the oracle writes into. Bound
    /// to the kernel concretely by the shared `N`, so a wrong-sized workspace is
    /// a compile error. Its RFC 005 [`WorkspaceFor`] sizing impl is supplied by
    /// the concrete problem family.
    ///
    /// [`WorkspaceFor`]: crate::workspace::WorkspaceFor
    pub struct ProjectedFirstOrderWorkspace<S, const N: usize> {
        gradient: FixedVector<S, N>,
        diagnostic: DiagnosticSnapshot,
    }

    impl<S, const N: usize> ProjectedFirstOrderWorkspace<S, N> {
        /// Build a workspace from a caller-owned gradient scratch buffer.
        ///
        /// The buffer contents are irrelevant: the kernel overwrites the gradient
        /// each iteration before reading it (overwrite-on-use).
        #[inline]
        pub const fn new(gradient: FixedVector<S, N>) -> Self {
            Self {
                gradient,
                diagnostic: DiagnosticSnapshot::EMPTY,
            }
        }
    }

    impl<S, const N: usize> DeviceWorkspace for ProjectedFirstOrderWorkspace<S, N> {
        #[inline]
        fn reset_for_entry(&mut self) {
            // Overwrite-on-use: the gradient is rewritten by the oracle each
            // iteration, so only the diagnostic needs resetting here.
            self.diagnostic = DiagnosticSnapshot::EMPTY;
        }
    }

    impl<S, const N: usize> DeviceWorkspaceDiagnostic for ProjectedFirstOrderWorkspace<S, N> {
        #[inline]
        fn diagnostic(&self) -> DiagnosticSnapshot {
            self.diagnostic
        }
    }

    /// One projected gradient-descent coordinate update.
    ///
    /// Returns the projected value `clamp(xi - alpha * gi, loi, hii)` and the
    /// magnitude of the change `|projected - xi|`. A non-finite gradient or
    /// bound coordinate is `NumericalDomain` (B3); with finite `xi`, `gi`,
    /// `alpha`, and bounds the `clamp`-projected result and change are finite, so
    /// no result-overflow path is reachable.
    ///
    /// Over a bounded scalar a step past the range is also past the bound on that
    /// side, so the bound is its exact projection (RFC 077 §4.2). The change is
    /// a saturating subtraction, which can only overstate it.
    fn project_one<S>(xi: S, gi: S, loi: S, hii: S, alpha: S) -> Result<(S, S), SolverError>
    where
        S: FiniteScalar + MetricScalar + AccumulateScalar,
    {
        // Found by the loop, so it is the computation's, not an input's
        // (RFC 082 §3.5, rule 2).
        if !gi.is_finite() || !loi.is_finite() || !hii.is_finite() {
            return Err(SolverError::NumericalDomain);
        }
        let projected = match S::narrow(S::wide_sub_product(xi.widen(), alpha, gi)) {
            Narrowed::Within(step) => step.clamp(loi, hii),
            Narrowed::Above => hii,
            Narrowed::Below => loi,
        };
        let change = projected.sub(xi).abs();
        Ok((projected, change))
    }

    /// Apply one projected gradient step over the whole iterate, returning the
    /// largest per-coordinate change `max_i |x_next[i] - x[i]|` (I7).
    ///
    /// There is no buffer to restore `x` from, so a first pass checks every
    /// value the step will use before the second writes any coordinate: after
    /// an error `x` is as it was (RFC 078 §3.5). Both passes are the same
    /// computation, so the second cannot fail where the first did not.
    ///
    /// Panic-averse: no indexing, no unwrap. The boundary has checked that all
    /// four slices have one length.
    fn projected_gradient_step<S>(
        x: &mut [S],
        grad: &[S],
        lo: &[S],
        hi: &[S],
        alpha: S,
    ) -> Result<S, SolverError>
    where
        S: FiniteScalar + MetricScalar + AccumulateScalar,
    {
        // Defensive (M1): the problem hands its bounds out afresh at every
        // call. Refuse a shorter slice rather than let `zip` silently skip
        // tail coordinates.
        if lo.len() != x.len() || hi.len() != x.len() {
            return Err(SolverError::InternalInvariantViolation);
        }
        for (((&xi, &gi), &loi), &hii) in x.iter().zip(grad).zip(lo).zip(hi) {
            project_one(xi, gi, loi, hii, alpha)?;
        }
        let mut max_change = S::zero();
        for (((xi, &gi), &loi), &hii) in x.iter_mut().zip(grad).zip(lo).zip(hi) {
            let (projected, change) = project_one(*xi, gi, loi, hii, alpha)?;
            *xi = projected;
            max_change = max_change.max(change);
        }
        Ok(max_change)
    }

    /// Run the baseline box/bound-constrained projected first-order kernel.
    ///
    /// `x` is both the initial guess and, on return, the final projected iterate
    /// (I2). The workspace supplies gradient scratch. A problem with linear
    /// inequalities is refused at compile time (see [`BoxOnly`]).
    ///
    /// Before the first oracle call the kernel checks, in this order: the
    /// configuration ([`BoxConfig::validate`]); the sizes, both bounds and `x`
    /// against [`Objective::variables`](loeres::Objective::variables)
    /// ([`SolverError::DimensionMismatch`]); that the bounds and `x` are finite
    /// ([`SolverError::NonFiniteInput`]); `lo <= hi`
    /// ([`SolverError::InvalidInput`]); and last
    /// [`BoxBounds::validate`](loeres::BoxBounds::validate), which may assume all
    /// of the above. Thereafter it iterates
    /// `x <- clamp(x - alpha * grad f(x), lo, hi)` and stops when the largest
    /// coordinate change is within `config.tolerance` (I7).
    ///
    /// Timing modes (I8): under `EarlyExitAllowed` the kernel returns as soon as
    /// the criterion is met (`converged_early`) or at the cap
    /// (`not_converged_cap`). Under `ConstantIteration` it always runs the full
    /// `max_iterations` and reports `converged_at_cap` / `not_converged_cap`, so
    /// `iterations_executed == max_iterations`. The criterion is evaluated at the
    /// **final** iteration, so `converged_at_cap` is a claim about the returned
    /// iterate, not about an earlier step (RFC 029 §5.4).
    ///
    /// Non-convergence is an `Ok` outcome, never a [`SolverError`]; errors are
    /// reserved for invalid configuration, invalid bounds, dimension mismatch,
    /// and oracle failures. After any error `x` holds the last completed
    /// iterate, or the initial guess (RFC 078 §3.5).
    pub fn solve_projected_first_order<P, S, const N: usize>(
        problem: &P,
        x: &mut FixedVector<S, N>,
        workspace: &mut ProjectedFirstOrderWorkspace<S, N>,
        config: &BoxConfig<S>,
        timing: TimingMode,
    ) -> Result<BoxReport<S>, SolverError>
    where
        P: BoxBounds<Scalar = S>,
        P::Inequalities: BoxOnly,
        S: FiniteScalar + MetricScalar + AccumulateScalar,
    {
        workspace.reset_for_entry();
        config.validate()?;
        let alpha = uniform_step(config.step)?;

        // The problem's parts, then `x`. The workspace has `x`'s length by type.
        let n = problem.variables();
        if n == 0 {
            let fault = InputFault::new(Input::Variables, Fault::NotPositive);
            return Err(SolverError::InvalidDimension(fault));
        }
        let lo = problem.lower_bounds();
        let hi = problem.upper_bounds();
        require_size(Input::LowerBound, Extent::Length, n, lo.len())?;
        require_size(Input::UpperBound, Extent::Length, n, hi.len())?;
        require_size(Input::Start, Extent::Length, n, N)?;

        // B3: gradient and bound coordinates are checked per step in
        // `project_one`; with those finite and `alpha` finite, the projected
        // iterate stays finite by induction.
        scan_slice(lo, Input::LowerBound)?;
        scan_slice(hi, Input::UpperBound)?;
        scan_slice(x.as_slice(), Input::Start)?;
        require_ordered(lo, hi)?;
        problem.validate()?;

        let tolerance = config.tolerance;
        let max_iterations = config.max_iterations;
        // In-crate exhaustive match: `TimingMode` is `#[non_exhaustive]` only for
        // downstream crates; here the `constant-iteration` cfg gates the variant.
        let constant_iteration = match timing {
            TimingMode::EarlyExitAllowed => false,
            #[cfg(feature = "constant-iteration")]
            TimingMode::ConstantIteration => true,
        };

        let mut converged = false;
        let mut executed: u32 = 0;
        while executed < max_iterations {
            problem.gradient_into(x.as_slice(), workspace.gradient.as_mut_slice())?;
            let change = projected_gradient_step(
                x.as_mut_slice(),
                workspace.gradient.as_slice(),
                problem.lower_bounds(),
                problem.upper_bounds(),
                alpha,
            )?;
            executed += 1;
            // An assignment, not a set-once flag: when the loop ends `converged`
            // is the *last* iteration's result (RFC 029 §5.1).
            converged = change.lte_tolerance(tolerance);
            if converged && !constant_iteration {
                return Ok(BoxReport::new(SolveReport::converged_early(executed)));
            }
        }

        let report = if converged {
            SolveReport::converged_at_cap(max_iterations)
        } else {
            SolveReport::not_converged_cap(max_iterations)
        };
        Ok(BoxReport::new(report))
    }
}
