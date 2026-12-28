//! Shared test fixtures for the projected first-order kernel tests.

use crate::config::TimingMode;
use crate::solve::{ProjectedFirstOrderWorkspace, solve_projected_first_order};
use crate::workspace::WorkspaceFor;
use loeres::{
    AccumulateScalar, BoxBounds, BoxConfig, BoxReport, Fault, FiniteScalar, Input, InputFault,
    MetricScalar, NoInequalities, Objective, SolverError, Step,
};
use loeres_backend_static::array::FixedVector;

pub(super) struct Quadratic<const N: usize> {
    pub(super) target: FixedVector<f64, N>,
    pub(super) lo: FixedVector<f64, N>,
    pub(super) hi: FixedVector<f64, N>,
    pub(super) alpha: f64,
}

impl<const N: usize> Objective for Quadratic<N> {
    type Scalar = f64;
    fn variables(&self) -> usize {
        N
    }
    fn gradient_into(&self, x: &[f64], grad: &mut [f64]) -> Result<(), SolverError> {
        for ((g, &xi), &ti) in grad.iter_mut().zip(x).zip(self.target.as_slice()) {
            *g = xi - ti;
        }
        Ok(())
    }
}

impl<const N: usize> BoxBounds for Quadratic<N> {
    type Inequalities = NoInequalities;
    fn lower_bounds(&self) -> &[f64] {
        self.lo.as_slice()
    }
    fn upper_bounds(&self) -> &[f64] {
        self.hi.as_slice()
    }
    fn validate(&self) -> Result<(), SolverError> {
        check_bounds(self.lo.as_slice(), self.hi.as_slice())
    }
}

impl<const N: usize> Stepped for Quadratic<N> {
    fn step(&self) -> f64 {
        self.alpha
    }
}

impl<const N: usize> WorkspaceFor<Quadratic<N>> for Quadratic<N> {
    type Workspace = ProjectedFirstOrderWorkspace<f64, N>;

    fn required_workspace_bytes() -> usize {
        core::mem::size_of::<ProjectedFirstOrderWorkspace<f64, N>>()
    }
}

/// `f(x) = ½ Σᵢ qᵢ (xᵢ − tᵢ)²` over a box, with a per-coordinate curvature.
///
/// [`Quadratic`] hardcodes `q = 1`, which makes every coordinate's gradient the
/// same function of its own residual. Distinct `qᵢ` (and, in the tests that use
/// this, distinct per-coordinate bounds) are what a randomized differential test
/// needs. The constrained minimiser is `clamp(tᵢ, loᵢ, hiᵢ)` for any `qᵢ > 0`.
pub(super) struct ScaledQuadratic<const N: usize> {
    pub(super) q: FixedVector<f64, N>,
    pub(super) target: FixedVector<f64, N>,
    pub(super) lo: FixedVector<f64, N>,
    pub(super) hi: FixedVector<f64, N>,
    pub(super) alpha: f64,
}

impl<const N: usize> Objective for ScaledQuadratic<N> {
    type Scalar = f64;
    fn variables(&self) -> usize {
        N
    }
    fn gradient_into(&self, x: &[f64], grad: &mut [f64]) -> Result<(), SolverError> {
        for (((g, &xi), &ti), &qi) in grad
            .iter_mut()
            .zip(x)
            .zip(self.target.as_slice())
            .zip(self.q.as_slice())
        {
            *g = qi * (xi - ti);
        }
        Ok(())
    }
}

impl<const N: usize> BoxBounds for ScaledQuadratic<N> {
    type Inequalities = NoInequalities;
    fn lower_bounds(&self) -> &[f64] {
        self.lo.as_slice()
    }
    fn upper_bounds(&self) -> &[f64] {
        self.hi.as_slice()
    }
    fn validate(&self) -> Result<(), SolverError> {
        check_bounds(self.lo.as_slice(), self.hi.as_slice())
    }
}

impl<const N: usize> Stepped for ScaledQuadratic<N> {
    fn step(&self) -> f64 {
        self.alpha
    }
}

pub(super) fn quad2() -> Quadratic<2> {
    Quadratic {
        target: FixedVector::from_array([0.5, -0.5]),
        lo: FixedVector::from_array([-1.0, -1.0]),
        hi: FixedVector::from_array([1.0, 1.0]),
        alpha: 0.5,
    }
}

pub(super) fn workspace<const N: usize>() -> ProjectedFirstOrderWorkspace<f64, N> {
    ProjectedFirstOrderWorkspace::new(FixedVector::from_array([0.0; N]))
}

/// How a test runs a solve. The step is the problem's, through [`Stepped`].
#[derive(Copy, Clone)]
pub(super) struct Run<S> {
    pub(super) max_iterations: u32,
    pub(super) tolerance: S,
    pub(super) timing_mode: TimingMode,
}

pub(super) fn config(max_iterations: u32, tolerance: f64, timing_mode: TimingMode) -> Run<f64> {
    Run {
        max_iterations,
        tolerance,
        timing_mode,
    }
}

/// A test problem states the step it is solved with; the config holds it.
pub(super) trait Stepped: BoxBounds {
    fn step(&self) -> Self::Scalar;
}

/// The device box kernel, with the problem's step and the test's limits.
pub(super) fn solve_stepped<P, S, const N: usize>(
    problem: &P,
    x: &mut FixedVector<S, N>,
    workspace: &mut ProjectedFirstOrderWorkspace<S, N>,
    run: &Run<S>,
) -> Result<BoxReport<S>, SolverError>
where
    P: Stepped<Scalar = S, Inequalities = NoInequalities>,
    S: FiniteScalar + MetricScalar + AccumulateScalar,
{
    let mut config = BoxConfig::new(Step::Uniform(problem.step()), run.tolerance);
    config.max_iterations = run.max_iterations;
    solve_projected_first_order(problem, x, workspace, &config, run.timing_mode)
}
pub(super) struct Mismatch {
    pub(super) lo: FixedVector<f64, 2>,
    pub(super) hi: FixedVector<f64, 2>,
}

impl Objective for Mismatch {
    type Scalar = f64;
    fn variables(&self) -> usize {
        3
    }
    fn gradient_into(&self, _x: &[f64], grad: &mut [f64]) -> Result<(), SolverError> {
        for g in grad.iter_mut() {
            *g = 0.0;
        }
        Ok(())
    }
}

impl BoxBounds for Mismatch {
    type Inequalities = NoInequalities;
    fn lower_bounds(&self) -> &[f64] {
        self.lo.as_slice()
    }
    fn upper_bounds(&self) -> &[f64] {
        self.hi.as_slice()
    }
}

impl Stepped for Mismatch {
    fn step(&self) -> f64 {
        0.5
    }
}

pub(super) fn quad2_with_alpha(alpha: f64) -> Quadratic<2> {
    Quadratic {
        target: FixedVector::from_array([0.5, -0.5]),
        lo: FixedVector::from_array([-1.0, -1.0]),
        hi: FixedVector::from_array([1.0, 1.0]),
        alpha,
    }
}

pub(super) struct NanGradient {
    pub(super) lo: FixedVector<f64, 2>,
    pub(super) hi: FixedVector<f64, 2>,
}

impl Objective for NanGradient {
    type Scalar = f64;
    fn variables(&self) -> usize {
        2
    }
    fn gradient_into(&self, _x: &[f64], grad: &mut [f64]) -> Result<(), SolverError> {
        for g in grad.iter_mut() {
            *g = f64::NAN;
        }
        Ok(())
    }
}

impl BoxBounds for NanGradient {
    type Inequalities = NoInequalities;
    fn lower_bounds(&self) -> &[f64] {
        self.lo.as_slice()
    }
    fn upper_bounds(&self) -> &[f64] {
        self.hi.as_slice()
    }
}

impl Stepped for NanGradient {
    fn step(&self) -> f64 {
        0.5
    }
}

pub(super) struct LaxNanBounds {
    pub(super) lo: FixedVector<f64, 2>,
    pub(super) hi: FixedVector<f64, 2>,
}

impl Objective for LaxNanBounds {
    type Scalar = f64;
    fn variables(&self) -> usize {
        2
    }
    fn gradient_into(&self, x: &[f64], grad: &mut [f64]) -> Result<(), SolverError> {
        for (g, &xi) in grad.iter_mut().zip(x) {
            *g = xi;
        }
        Ok(())
    }
}

impl BoxBounds for LaxNanBounds {
    type Inequalities = NoInequalities;
    fn lower_bounds(&self) -> &[f64] {
        self.lo.as_slice()
    }
    fn upper_bounds(&self) -> &[f64] {
        self.hi.as_slice()
    }
}

impl Stepped for LaxNanBounds {
    fn step(&self) -> f64 {
        0.5
    }
}

/// A fixture's own look at its box, naming what the kernel would name.
fn check_bounds(lo: &[f64], hi: &[f64]) -> Result<(), SolverError> {
    for (i, (l, h)) in lo.iter().zip(hi).enumerate() {
        for (input, bound) in [(Input::LowerBound, l), (Input::UpperBound, h)] {
            if !bound.is_finite() {
                let fault = InputFault::new(input, Fault::NotFinite).at_element(i);
                return Err(SolverError::NonFiniteInput(fault));
            }
        }
        if l > h {
            let fault = InputFault::new(Input::LowerBound, Fault::LowerAboveUpper).at_element(i);
            return Err(SolverError::InvalidInput(fault));
        }
    }
    Ok(())
}
