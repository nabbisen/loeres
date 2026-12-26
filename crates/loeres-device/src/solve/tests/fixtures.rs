//! Shared test fixtures for the projected first-order kernel tests.

use crate::config::{DeviceSolveConfig, TimingMode};
use crate::problem::ProjectedFirstOrderProblem;
use crate::solve::ProjectedFirstOrderWorkspace;
use crate::workspace::WorkspaceFor;
use loeres::{Fault, Input, InputFault, SolverError};
use loeres_backend_static::array::FixedVector;

pub(super) struct Quadratic<const N: usize> {
    pub(super) target: FixedVector<f64, N>,
    pub(super) lo: FixedVector<f64, N>,
    pub(super) hi: FixedVector<f64, N>,
    pub(super) alpha: f64,
}

impl<const N: usize> ProjectedFirstOrderProblem<f64, N> for Quadratic<N> {
    type Bounds = FixedVector<f64, N>;

    fn validate_boundary(&self) -> Result<(), SolverError> {
        check_bounds(self.lo.as_slice(), self.hi.as_slice())
    }

    fn lower_bound(&self) -> &FixedVector<f64, N> {
        &self.lo
    }

    fn upper_bound(&self) -> &FixedVector<f64, N> {
        &self.hi
    }

    fn step_scale(&self) -> f64 {
        self.alpha
    }

    fn gradient_at(
        &self,
        x: &FixedVector<f64, N>,
        grad: &mut FixedVector<f64, N>,
    ) -> Result<(), SolverError> {
        for ((g, &xi), &ti) in grad
            .as_mut_slice()
            .iter_mut()
            .zip(x.as_slice())
            .zip(self.target.as_slice())
        {
            *g = xi - ti;
        }
        Ok(())
    }

    fn objective_at(&self, x: &FixedVector<f64, N>) -> Result<f64, SolverError> {
        let mut acc = 0.0;
        for (&xi, &ti) in x.as_slice().iter().zip(self.target.as_slice()) {
            let d = xi - ti;
            acc += 0.5 * d * d;
        }
        Ok(acc)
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

impl<const N: usize> ProjectedFirstOrderProblem<f64, N> for ScaledQuadratic<N> {
    type Bounds = FixedVector<f64, N>;

    fn validate_boundary(&self) -> Result<(), SolverError> {
        check_bounds(self.lo.as_slice(), self.hi.as_slice())
    }

    fn lower_bound(&self) -> &FixedVector<f64, N> {
        &self.lo
    }

    fn upper_bound(&self) -> &FixedVector<f64, N> {
        &self.hi
    }

    fn step_scale(&self) -> f64 {
        self.alpha
    }

    fn gradient_at(
        &self,
        x: &FixedVector<f64, N>,
        grad: &mut FixedVector<f64, N>,
    ) -> Result<(), SolverError> {
        for (((g, &xi), &ti), &qi) in grad
            .as_mut_slice()
            .iter_mut()
            .zip(x.as_slice())
            .zip(self.target.as_slice())
            .zip(self.q.as_slice())
        {
            *g = qi * (xi - ti);
        }
        Ok(())
    }

    fn objective_at(&self, x: &FixedVector<f64, N>) -> Result<f64, SolverError> {
        let mut acc = 0.0;
        for ((&xi, &ti), &qi) in x
            .as_slice()
            .iter()
            .zip(self.target.as_slice())
            .zip(self.q.as_slice())
        {
            let d = xi - ti;
            acc += 0.5 * qi * d * d;
        }
        Ok(acc)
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

pub(super) fn config(
    max_iterations: u32,
    tolerance: f64,
    timing_mode: TimingMode,
) -> DeviceSolveConfig<f64> {
    DeviceSolveConfig {
        max_iterations,
        tolerance,
        timing_mode,
    }
}
pub(super) struct Mismatch {
    pub(super) lo: FixedVector<f64, 2>,
    pub(super) hi: FixedVector<f64, 2>,
}

impl ProjectedFirstOrderProblem<f64, 3> for Mismatch {
    type Bounds = FixedVector<f64, 2>;

    fn validate_boundary(&self) -> Result<(), SolverError> {
        Ok(())
    }
    fn lower_bound(&self) -> &FixedVector<f64, 2> {
        &self.lo
    }
    fn upper_bound(&self) -> &FixedVector<f64, 2> {
        &self.hi
    }
    fn step_scale(&self) -> f64 {
        0.5
    }
    fn gradient_at(
        &self,
        _x: &FixedVector<f64, 3>,
        grad: &mut FixedVector<f64, 3>,
    ) -> Result<(), SolverError> {
        for g in grad.as_mut_slice().iter_mut() {
            *g = 0.0;
        }
        Ok(())
    }
    fn objective_at(&self, _x: &FixedVector<f64, 3>) -> Result<f64, SolverError> {
        Ok(0.0)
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

impl ProjectedFirstOrderProblem<f64, 2> for NanGradient {
    type Bounds = FixedVector<f64, 2>;
    fn validate_boundary(&self) -> Result<(), SolverError> {
        Ok(())
    }
    fn lower_bound(&self) -> &FixedVector<f64, 2> {
        &self.lo
    }
    fn upper_bound(&self) -> &FixedVector<f64, 2> {
        &self.hi
    }
    fn step_scale(&self) -> f64 {
        0.5
    }
    fn gradient_at(
        &self,
        _x: &FixedVector<f64, 2>,
        grad: &mut FixedVector<f64, 2>,
    ) -> Result<(), SolverError> {
        for g in grad.as_mut_slice().iter_mut() {
            *g = f64::NAN;
        }
        Ok(())
    }
    fn objective_at(&self, _x: &FixedVector<f64, 2>) -> Result<f64, SolverError> {
        Ok(0.0)
    }
}

pub(super) struct LaxNanBounds {
    pub(super) lo: FixedVector<f64, 2>,
    pub(super) hi: FixedVector<f64, 2>,
}

impl ProjectedFirstOrderProblem<f64, 2> for LaxNanBounds {
    type Bounds = FixedVector<f64, 2>;
    fn validate_boundary(&self) -> Result<(), SolverError> {
        Ok(())
    }
    fn lower_bound(&self) -> &FixedVector<f64, 2> {
        &self.lo
    }
    fn upper_bound(&self) -> &FixedVector<f64, 2> {
        &self.hi
    }
    fn step_scale(&self) -> f64 {
        0.5
    }
    fn gradient_at(
        &self,
        x: &FixedVector<f64, 2>,
        grad: &mut FixedVector<f64, 2>,
    ) -> Result<(), SolverError> {
        for (g, &xi) in grad.as_mut_slice().iter_mut().zip(x.as_slice()) {
            *g = xi;
        }
        Ok(())
    }
    fn objective_at(&self, _x: &FixedVector<f64, 2>) -> Result<f64, SolverError> {
        Ok(0.0)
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
