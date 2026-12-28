//! One order of checks (RFC 082, `0.34.0` S3a handoff §5): a problem broken in
//! two places is given to both sides, and both must name the same one.
//!
//! The programs are written once, over borrowed slices, and solved by both
//! crates.

use loeres_backend_static::array::FixedVector;
use loeres_backend_std::DenseVector;
use loeres_cluster::{
    BoxWorkspace, ClusterCancellationToken, ClusterExecutionContext, ClusterValidationPolicy,
    ConstrainedWorkspace,
};
use loeres_device::config::TimingMode;
use loeres_device::solve as device;
use loeres_device::{
    BoxBounds, BoxConfig, ConstrainedConfig, HasInequalities, LinearInequalities, NoInequalities,
    QuadraticObjective, SolverError, Step,
};

use loeres::{Fault, Input, InputFault, MatrixView};

/// Everything a solve is given, as plain data that a test breaks.
#[derive(Clone)]
pub(super) struct Case {
    /// `Q`, two by two, row-major.
    pub(super) q: Vec<f64>,
    pub(super) c: Vec<f64>,
    pub(super) lower: Vec<f64>,
    pub(super) upper: Vec<f64>,
    /// `A`, `rows` by two, row-major.
    pub(super) a: Vec<f64>,
    pub(super) b: Vec<f64>,
    pub(super) x: Vec<f64>,
    /// The constraint count the workspace is built for.
    pub(super) workspace_rows: usize,
    pub(super) step: f64,
    pub(super) max_iterations: u32,
    pub(super) sweeps: u32,
    pub(super) tolerance: f64,
    pub(super) projection_tolerance: f64,
    /// Whether the problem's own `validate` refuses.
    pub(super) veto: bool,
}

impl Case {
    /// A case both sides solve.
    pub(super) fn valid() -> Self {
        Self {
            q: vec![2.0, 0.0, 0.0, 2.0],
            c: vec![-1.0, -1.0],
            lower: vec![0.0, 0.0],
            upper: vec![1.0, 1.0],
            a: vec![1.0, 1.0],
            b: vec![1.0],
            x: vec![0.0, 0.0],
            workspace_rows: 1,
            step: 0.25,
            max_iterations: 100,
            sweeps: 100,
            tolerance: 1e-9,
            projection_tolerance: 1e-9,
            veto: false,
        }
    }

    fn box_config(&self) -> BoxConfig<f64> {
        let mut config = BoxConfig::new(Step::Uniform(self.step), self.tolerance);
        config.max_iterations = self.max_iterations;
        config
    }

    fn constrained_config(&self) -> ConstrainedConfig<f64> {
        let step = Step::Uniform(self.step);
        let mut config = ConstrainedConfig::new(step, self.tolerance, self.projection_tolerance);
        config.max_iterations = self.max_iterations;
        config.projection_max_sweeps = self.sweeps;
        config
    }

    fn program(&self) -> Result<Program<'_>, SolverError> {
        Ok(Program {
            quadratic: self.quadratic()?,
            a: MatrixView::from_row_major(&self.a, self.a.len() / 2, 2)?,
            b: &self.b,
        })
    }

    fn quadratic(&self) -> Result<Quadratic<'_>, SolverError> {
        Ok(Quadratic {
            q: MatrixView::from_row_major(&self.q, 2, 2)?,
            c: &self.c,
            lower: &self.lower,
            upper: &self.upper,
            veto: self.veto,
        })
    }
}

/// `½ xᵀQx + cᵀx`, the bounds and the problem's own check.
struct Quadratic<'a> {
    q: MatrixView<'a, f64>,
    c: &'a [f64],
    lower: &'a [f64],
    upper: &'a [f64],
    veto: bool,
}

impl Quadratic<'_> {
    fn own_check(&self) -> Result<(), SolverError> {
        if self.veto {
            let fault = InputFault::new(Input::Unspecified, Fault::Rejected);
            return Err(SolverError::InvalidInput(fault));
        }
        Ok(())
    }
}

/// A quadratic in a box.
struct Boxed<'a>(Quadratic<'a>);

impl<'a> QuadraticObjective for Boxed<'a> {
    type Hessian = MatrixView<'a, f64>;
    fn hessian(&self) -> &Self::Hessian {
        &self.0.q
    }
    fn linear_term(&self) -> &[f64] {
        self.0.c
    }
}

impl BoxBounds for Boxed<'_> {
    type Inequalities = NoInequalities;
    fn lower_bounds(&self) -> &[f64] {
        self.0.lower
    }
    fn upper_bounds(&self) -> &[f64] {
        self.0.upper
    }
    fn validate(&self) -> Result<(), SolverError> {
        self.0.own_check()
    }
}

/// A quadratic in a box with inequalities.
struct Program<'a> {
    quadratic: Quadratic<'a>,
    a: MatrixView<'a, f64>,
    b: &'a [f64],
}

impl<'a> QuadraticObjective for Program<'a> {
    type Hessian = MatrixView<'a, f64>;
    fn hessian(&self) -> &Self::Hessian {
        &self.quadratic.q
    }
    fn linear_term(&self) -> &[f64] {
        self.quadratic.c
    }
}

impl BoxBounds for Program<'_> {
    type Inequalities = HasInequalities;
    fn lower_bounds(&self) -> &[f64] {
        self.quadratic.lower
    }
    fn upper_bounds(&self) -> &[f64] {
        self.quadratic.upper
    }
    fn validate(&self) -> Result<(), SolverError> {
        self.quadratic.own_check()
    }
}

impl<'a> LinearInequalities for Program<'a> {
    type Constraints = MatrixView<'a, f64>;
    fn constraint_matrix(&self) -> &Self::Constraints {
        &self.a
    }
    fn constraint_rhs(&self) -> &[f64] {
        self.b
    }
}

fn fixed<const N: usize>(values: &[f64]) -> FixedVector<f64, N> {
    FixedVector::from_array(core::array::from_fn(|i| values[i]))
}

fn context() -> ClusterExecutionContext {
    ClusterExecutionContext::new(
        ClusterCancellationToken::new(),
        0,
        ClusterValidationPolicy::ValidateAllInputs,
    )
}

fn box_on_device_of<const N: usize>(case: &Case) -> Result<(), SolverError> {
    let problem = Boxed(case.quadratic()?);
    let mut x = fixed::<N>(&case.x);
    let mut workspace = device::BoxWorkspace::<f64, N>::filled(0.0);
    let config = case.box_config();
    let timing = TimingMode::EarlyExitAllowed;
    device::solve_box(&problem, &mut x, &mut workspace, &config, timing).map(|_| ())
}

/// The device's `x` has its length in its type, so each length is its own call.
pub(super) fn box_on_device(case: &Case) -> Result<(), SolverError> {
    match case.x.len() {
        2 => box_on_device_of::<2>(case),
        _ => box_on_device_of::<3>(case),
    }
}

pub(super) fn box_on_cluster(case: &Case) -> Result<(), SolverError> {
    let problem = Boxed(case.quadratic()?);
    let mut x = DenseVector::from_vec(case.x.clone())?;
    let mut workspace = BoxWorkspace::new(2)?;
    let config = case.box_config();
    loeres_cluster::solve_box(&problem, &mut x, &mut workspace, &config, &context()).map(|_| ())
}

fn constrained_on_device_of<const N: usize, const M: usize>(
    case: &Case,
) -> Result<(), SolverError> {
    let problem = case.program()?;
    let mut x = fixed::<N>(&case.x);
    let mut workspace = device::ConstrainedWorkspace::<f64, N, M>::filled(0.0);
    let config = case.constrained_config();
    let timing = TimingMode::EarlyExitAllowed;
    device::solve_constrained(&problem, &mut x, &mut workspace, &config, timing).map(|_| ())
}

pub(super) fn constrained_on_device(case: &Case) -> Result<(), SolverError> {
    match (case.x.len(), case.workspace_rows) {
        (2, 1) => constrained_on_device_of::<2, 1>(case),
        (2, _) => constrained_on_device_of::<2, 2>(case),
        (_, 1) => constrained_on_device_of::<3, 1>(case),
        _ => constrained_on_device_of::<3, 2>(case),
    }
}

pub(super) fn constrained_on_cluster(case: &Case) -> Result<(), SolverError> {
    let problem = case.program()?;
    let mut x = DenseVector::from_vec(case.x.clone())?;
    let mut workspace = ConstrainedWorkspace::new(2, case.workspace_rows)?;
    let config = case.constrained_config();
    loeres_cluster::solve_constrained(&problem, &mut x, &mut workspace, &config, &context())
        .map(|_| ())
}

#[cfg(test)]
mod tests;
