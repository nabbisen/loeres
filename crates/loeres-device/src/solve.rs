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
//! [`solve_constrained`] (RFC 027), which projects with
//! bounded Dykstra sweeps and reports `projection_cap_hits` and the terminal
//! `max_constraint_violation` beside the status.

#[cfg(feature = "owned-arrays")]
#[cfg_attr(docsrs, doc(cfg(feature = "owned-arrays")))]
pub use owned::{BoxWorkspace, solve_box};

#[cfg(feature = "owned-arrays")]
mod constrained;
#[cfg(feature = "owned-arrays")]
#[cfg_attr(docsrs, doc(cfg(feature = "owned-arrays")))]
pub use constrained::{ConstrainedWorkspace, solve_constrained};

#[cfg(feature = "owned-arrays")]
mod proof;
#[cfg(feature = "owned-arrays")]
mod steps;
#[cfg(feature = "owned-arrays")]
mod stopping;

#[cfg(all(test, feature = "owned-arrays"))]
mod tests;

#[cfg(feature = "owned-arrays")]
mod owned {
    use loeres::validation::ValidationScope;
    use loeres::{
        AccumulateScalar, BoxBounds, BoxConfig, BoxOnly, BoxReport, DivisibleScalar, Extent, Fault,
        FiniteScalar, Input, InputFault, MatrixView, MetricScalar, Narrowed, SolveReport,
        SolverError,
    };
    use loeres_backend_static::array::FixedVector;

    use super::steps::{Stride, per_variable};
    use super::stopping::{Judge, Rows};
    use crate::boundary::{require_ordered, require_size, scan_slice, uniform_step};
    use crate::config::TimingMode;
    use crate::workspace::DeviceWorkspace;
    use loeres_backend_static::workspace::WorkspaceFootprint;

    /// Scratch workspace for the box kernel.
    ///
    /// Pure scratch (I2): the solution vector is a separate `&mut x` parameter,
    /// not stored here. Carries the gradient the oracle writes, the point and
    /// gradient at which the test of `converged` tries one variable, and the
    /// step of each variable under [`Step::PerVariable`](loeres::Step). Bound to
    /// the kernel concretely by the shared `N`, so a workspace of the wrong size
    /// for `x` is a compile error. [`WorkspaceFootprint`] reports its size.
    pub struct BoxWorkspace<S, const N: usize> {
        gradient: FixedVector<S, N>,
        trial: FixedVector<S, N>,
        trial_gradient: FixedVector<S, N>,
        /// Written under `Step::PerVariable` only.
        steps: FixedVector<S, N>,
    }

    impl<S: Copy, const N: usize> BoxWorkspace<S, N> {
        /// A workspace whose four buffers hold `value` throughout.
        ///
        /// The value does not matter: the kernel overwrites each buffer before it
        /// reads it (overwrite-on-use). `const`, so a workspace can live in a
        /// `static`.
        #[inline]
        pub const fn filled(value: S) -> Self {
            Self {
                gradient: FixedVector::from_array([value; N]),
                trial: FixedVector::from_array([value; N]),
                trial_gradient: FixedVector::from_array([value; N]),
                steps: FixedVector::from_array([value; N]),
            }
        }
    }

    impl<S, const N: usize> DeviceWorkspace for BoxWorkspace<S, N> {
        #[inline]
        fn reset_for_entry(&mut self) {
            // Nothing to reset: every buffer is written before it is read.
        }
    }

    impl<S, const N: usize> WorkspaceFootprint for BoxWorkspace<S, N> {
        #[inline]
        fn footprint_bytes() -> usize {
            core::mem::size_of::<Self>()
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
        stride: Stride<'_, S>,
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
        for (j, (((&xi, &gi), &loi), &hii)) in x.iter().zip(grad).zip(lo).zip(hi).enumerate() {
            project_one(xi, gi, loi, hii, stride.at(j)?)?;
        }
        let mut max_change = S::zero();
        for (j, (((xi, &gi), &loi), &hii)) in x.iter_mut().zip(grad).zip(lo).zip(hi).enumerate() {
            let (projected, change) = project_one(*xi, gi, loi, hii, stride.at(j)?)?;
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
    /// ([`SolverError::NonFiniteInput`]); what
    /// [`Objective::check_convexity`](loeres::Objective::check_convexity) checks
    /// without scratch, for a quadratic that `c` and `Q` are finite
    /// ([`SolverError::NonFiniteInput`]) and that no diagonal entry of `Q` is
    /// negative ([`SolverError::InvalidInput`]); `lo <= hi`
    /// ([`SolverError::InvalidInput`]); and last
    /// [`BoxBounds::validate`](loeres::BoxBounds::validate), which may assume all
    /// of the above. Thereafter it iterates
    /// `x <- clamp(x - alpha * grad f(x), lo, hi)` until the point passes the
    /// test below, stays where it is, or the iterations run out. `alpha` is the
    /// one step of [`Step::Uniform`](loeres::Step), or under
    /// [`Step::PerVariable`](loeres::Step) each variable's own, made after every
    /// check above and before the first iteration. A step the type cannot hold
    /// is [`SolverError::InvalidInput`], as is an objective that gives none.
    ///
    /// # What `Converged` means
    ///
    /// A test of the returned point, not of the last step (RFC 081 §3). Write
    /// `r` for the gradient at `x`. Every variable `j` has no more than
    /// `config.tolerance` of room inside its bounds against `r_j`, or else:
    ///
    /// - a quadratic's variable with `Q_jj != 0` has `|r_j| <= Q_jj * tolerance`;
    /// - one with `Q_jj = 0` has `r_j = 0`;
    /// - a custom objective's variable, moved by `tolerance` against `r_j`, sees
    ///   the slope no longer point the same way. Where the move leaves the
    ///   computed slope unchanged, no curvature is seen, and only `r_j = 0`
    ///   passes.
    ///
    /// **It is not the distance to the best point.** Each variable is judged
    /// alone, the others held: where variables nearly cancel, each can be right
    /// and the point is not. The slope is judged as the arithmetic computes it,
    /// so a tolerance finer than that ends without converging.
    ///
    /// A quadratic is tested after each step, on the gradient the next step
    /// needs anyway. A custom objective costs a gradient for each variable
    /// tried, up to `n` for a test that passes, so it is tested once a step is
    /// within `tolerance` and at the last iteration; writing
    /// [`Objective::slope_facts`](loeres::Objective::slope_facts) avoids that.
    ///
    /// `NotConverged` is `NoProgress` where `x` no longer changes, and
    /// `IterationCap` otherwise.
    ///
    /// Timing modes (I8): under `EarlyExitAllowed` the kernel returns as soon as
    /// the point passes (`converged_early`) or stays where it is. Under
    /// `ConstantIteration` it always runs the full `max_iterations`, so
    /// `iterations_executed == max_iterations`, and makes the test once, of the
    /// returned point, of every variable.
    ///
    /// Non-convergence is an `Ok` outcome, never a [`SolverError`]; errors are
    /// reserved for invalid configuration, invalid bounds, dimension mismatch,
    /// and oracle failures, those of the test included. After any error `x`
    /// holds the last completed iterate, or the initial guess (RFC 078 §3.5).
    ///
    /// # Work
    ///
    /// A device solve takes no deadline and no work limit: `max_iterations`
    /// bounds it. Of `Q`, each iteration reads at most what two gradients do, the
    /// step's and the sizes of its terms the bound takes, and for a custom
    /// objective calls `gradient_into` at most twice more a variable; the first
    /// iteration takes one gradient more. The rest of its work grows with `n`
    /// alone.
    ///
    /// # Convexity
    ///
    /// **That `Q` is symmetric and positive semidefinite is the caller's promise
    /// on a device**: it checks the diagonal and no more. A `Q` that is neither
    /// can be solved to a result that is no minimum. The cluster solves check
    /// both.
    ///
    /// # A problem with linear inequalities
    ///
    /// It goes to [`solve_constrained`](crate::solve::solve_constrained):
    ///
    /// ```
    /// use loeres_device::config::TimingMode;
    /// use loeres_device::solve::{BoxWorkspace, ConstrainedWorkspace, solve_box, solve_constrained};
    /// use loeres_device::{
    ///     BoxBounds, BoxConfig, ConstrainedConfig, FixedMatrix, FixedVector, HasInequalities,
    ///     LinearInequalities, QuadraticObjective, SolverError, Step,
    /// };
    ///
    /// struct Program {
    ///     q: FixedMatrix<f64, 1, 1, 1>,
    ///     a: FixedMatrix<f64, 1, 1, 1>,
    /// }
    ///
    /// impl QuadraticObjective for Program {
    ///     type Hessian = FixedMatrix<f64, 1, 1, 1>;
    ///     fn hessian(&self) -> &Self::Hessian { &self.q }
    ///     fn linear_term(&self) -> &[f64] { &[-1.0] }
    /// }
    ///
    /// impl BoxBounds for Program {
    ///     type Inequalities = HasInequalities;
    ///     fn lower_bounds(&self) -> &[f64] { &[0.0] }
    ///     fn upper_bounds(&self) -> &[f64] { &[1.0] }
    /// }
    ///
    /// impl LinearInequalities for Program {
    ///     type Constraints = FixedMatrix<f64, 1, 1, 1>;
    ///     fn constraint_matrix(&self) -> &Self::Constraints { &self.a }
    ///     fn constraint_rhs(&self) -> &[f64] { &[0.5] }
    /// }
    ///
    /// fn main() -> Result<(), SolverError> {
    ///     let program = Program {
    ///         q: FixedMatrix::from_row_major_array([1.0]),
    ///         a: FixedMatrix::from_row_major_array([1.0]),
    ///     };
    ///     let mut x = FixedVector::from_array([0.0]);
    ///     let timing = TimingMode::EarlyExitAllowed;
    ///     let mut box_workspace = BoxWorkspace::<f64, 1>::filled(0.0);
    ///     let box_config = BoxConfig::new(Step::Uniform(0.5), 1e-9);
    ///     let mut workspace = ConstrainedWorkspace::<f64, 1, 1>::filled(0.0);
    ///     let config = ConstrainedConfig::new(Step::Uniform(0.5), 1e-9, 1e-9);
    ///
    ///     solve_constrained(&program, &mut x, &mut workspace, &config, timing)?;
    ///     Ok(())
    /// }
    /// ```
    ///
    /// Passed to `solve_box`, which would ignore `A x <= b`, it does not compile:
    ///
    /// ```compile_fail,E0277
    /// use loeres_device::config::TimingMode;
    /// use loeres_device::solve::{BoxWorkspace, ConstrainedWorkspace, solve_box, solve_constrained};
    /// use loeres_device::{
    ///     BoxBounds, BoxConfig, ConstrainedConfig, FixedMatrix, FixedVector, HasInequalities,
    ///     LinearInequalities, QuadraticObjective, SolverError, Step,
    /// };
    ///
    /// struct Program {
    ///     q: FixedMatrix<f64, 1, 1, 1>,
    ///     a: FixedMatrix<f64, 1, 1, 1>,
    /// }
    ///
    /// impl QuadraticObjective for Program {
    ///     type Hessian = FixedMatrix<f64, 1, 1, 1>;
    ///     fn hessian(&self) -> &Self::Hessian { &self.q }
    ///     fn linear_term(&self) -> &[f64] { &[-1.0] }
    /// }
    ///
    /// impl BoxBounds for Program {
    ///     type Inequalities = HasInequalities;
    ///     fn lower_bounds(&self) -> &[f64] { &[0.0] }
    ///     fn upper_bounds(&self) -> &[f64] { &[1.0] }
    /// }
    ///
    /// impl LinearInequalities for Program {
    ///     type Constraints = FixedMatrix<f64, 1, 1, 1>;
    ///     fn constraint_matrix(&self) -> &Self::Constraints { &self.a }
    ///     fn constraint_rhs(&self) -> &[f64] { &[0.5] }
    /// }
    ///
    /// fn main() -> Result<(), SolverError> {
    ///     let program = Program {
    ///         q: FixedMatrix::from_row_major_array([1.0]),
    ///         a: FixedMatrix::from_row_major_array([1.0]),
    ///     };
    ///     let mut x = FixedVector::from_array([0.0]);
    ///     let timing = TimingMode::EarlyExitAllowed;
    ///     let mut box_workspace = BoxWorkspace::<f64, 1>::filled(0.0);
    ///     let box_config = BoxConfig::new(Step::Uniform(0.5), 1e-9);
    ///     let mut workspace = ConstrainedWorkspace::<f64, 1, 1>::filled(0.0);
    ///     let config = ConstrainedConfig::new(Step::Uniform(0.5), 1e-9, 1e-9);
    ///
    ///     solve_box(&program, &mut x, &mut box_workspace, &box_config, timing)?;
    ///     Ok(())
    /// }
    /// ```
    pub fn solve_box<P, S, const N: usize>(
        problem: &P,
        x: &mut FixedVector<S, N>,
        workspace: &mut BoxWorkspace<S, N>,
        config: &BoxConfig<S>,
        timing: TimingMode,
    ) -> Result<BoxReport<S>, SolverError>
    where
        P: BoxBounds<Scalar = S>,
        P::Inequalities: BoxOnly,
        S: FiniteScalar + MetricScalar + DivisibleScalar + AccumulateScalar,
    {
        workspace.reset_for_entry();
        config.validate()?;
        let uniform = uniform_step(config.step)?;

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
        // `Q`'s size, `c` and `Q` finite, the diagonal (RFC 081 §7). With no
        // scratch nothing else is checked, here or at all.
        problem.check_convexity(ValidationScope::EMPTY, &mut [], &mut || true)?;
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

        // A box solve has no rows, and so no prices.
        let none: [S; 0] = [];
        let no_rows = MatrixView::from_row_major(&none, 0, n)?;
        let stride = match uniform {
            Some(step) => Stride::Uniform(step),
            None => {
                let steps = workspace.steps.as_mut_slice();
                per_variable(problem, &no_rows, &mut [], steps)?;
                Stride::PerVariable(workspace.steps.as_slice())
            }
        };

        let mut converged = false;
        // `x` stays where it is, and the test has not passed there.
        let mut stopped_moving = false;
        // The bound at the returned point (RFC 081 §4).
        let mut bound = None;
        let mut last_failed = 0;
        let mut executed: u32 = 0;
        problem.gradient_into(x.as_slice(), workspace.gradient.as_mut_slice())?;
        while executed < max_iterations {
            let change = projected_gradient_step(
                x.as_mut_slice(),
                workspace.gradient.as_slice(),
                problem.lower_bounds(),
                problem.upper_bounds(),
                stride,
            )?;
            executed += 1;
            // The gradient at the new point, for the test and the next step.
            problem.gradient_into(x.as_slice(), workspace.gradient.as_mut_slice())?;
            let last = executed == max_iterations;
            // Constant iteration makes the test once, at the end.
            if constant_iteration && !last {
                continue;
            }
            let judge = Judge {
                objective: problem,
                x: x.as_slice(),
                gradient: workspace.gradient.as_slice(),
                lower: problem.lower_bounds(),
                upper: problem.upper_bounds(),
                tolerance,
                projection_tolerance: S::zero(),
                stopped: last || change.lte_tolerance(tolerance),
                every: constant_iteration,
            };
            let rows = Rows {
                a: &no_rows,
                b: &[],
                prices: &mut [],
            };
            // An assignment, not a set-once flag: when the loop ends `converged`
            // is about the returned point (RFC 029 §5.1).
            converged = judge.variables(
                &rows,
                workspace.trial.as_mut_slice(),
                workspace.trial_gradient.as_mut_slice(),
                &mut last_failed,
            )?;
            // With a `max_objective_gap`, `converged` also needs a bound
            // within it.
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
            stopped_moving = !converged && change.is_zero();
            if returns_early || stopped_moving || last {
                bound = match found {
                    Some(gap) => gap,
                    None => judge.bound(&rows, sizes)?,
                };
            }
            if returns_early {
                let report = BoxReport::new(SolveReport::converged_early(executed));
                return Ok(report.with_objective_gap_bound(bound));
            }
            if stopped_moving {
                break;
            }
        }

        let report = if converged {
            SolveReport::converged_at_cap(max_iterations)
        } else if stopped_moving {
            SolveReport::not_converged_stalled(executed)
        } else {
            SolveReport::not_converged_cap(max_iterations)
        };
        Ok(BoxReport::new(report).with_objective_gap_bound(bound))
    }
}
