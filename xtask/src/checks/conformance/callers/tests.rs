use loeres::{Extent, Input, Objective, SolveStatus, ValidationScope};
use loeres_backend_std::{DenseMatrix, DenseVector};
use loeres_cluster::{ClusterCancellationToken, ClusterExecutionContext, ClusterValidationPolicy};
use loeres_device::config::TimingMode;
use loeres_device::solve as device;
use loeres_device::{
    BoxBounds, BoxConfig, ConstrainedConfig, FixedVector, NoInequalities, QuadraticObjective,
    SolverError, Step, WorkspaceFootprint,
};

use super::{Forwarded, Portfolio, Quartic, Wrapped};

// Both device workspaces can live in static memory.
static BOX: device::BoxWorkspace<f64, 2> = device::BoxWorkspace::filled(0.0);
static CONSTRAINED: device::ConstrainedWorkspace<f64, 2, 1> =
    device::ConstrainedWorkspace::filled(0.0);

fn context() -> ClusterExecutionContext {
    ClusterExecutionContext::new(
        ClusterCancellationToken::new(),
        0,
        ClusterValidationPolicy::ValidateAllInputs,
    )
}

fn box_config() -> BoxConfig<f64> {
    BoxConfig::new(Step::Uniform(0.25), 1e-10)
}

fn constrained_config() -> ConstrainedConfig<f64> {
    ConstrainedConfig::new(Step::Uniform(0.25), 1e-10, 1e-12)
}

fn close(a: f64, b: f64) -> bool {
    (a - b).abs() < 1e-6
}

#[test]
fn a_static_holds_a_workspace_of_the_size_it_reports() {
    let _ = (&BOX, &CONSTRAINED);
    assert_eq!(
        <device::BoxWorkspace<f64, 2> as WorkspaceFootprint>::footprint_bytes(),
        size_of_val(&BOX)
    );
    assert_eq!(
        <device::ConstrainedWorkspace<f64, 2, 1> as WorkspaceFootprint>::footprint_bytes(),
        size_of_val(&CONSTRAINED)
    );
}

#[test]
fn one_quadratic_is_solved_by_both_crates() {
    let problem = Portfolio::new();
    let config = constrained_config();

    let mut x = FixedVector::from_array([0.0, 0.0]);
    let mut workspace = device::ConstrainedWorkspace::<f64, 2, 1>::filled(0.0);
    let timing = TimingMode::EarlyExitAllowed;
    let report =
        device::solve_constrained(&problem, &mut x, &mut workspace, &config, timing).unwrap();
    assert_eq!(report.status(), SolveStatus::Converged);

    let mut y = DenseVector::from_vec(vec![0.0, 0.0]).unwrap();
    let mut workspace = loeres_cluster::ConstrainedWorkspace::new(2, 1).unwrap();
    let record =
        loeres_cluster::solve_constrained(&problem, &mut y, &mut workspace, &config, &context())
            .unwrap();
    assert_eq!(record.report().status(), SolveStatus::Converged);

    for (i, &device_x) in x.as_slice().iter().enumerate() {
        assert!(close(device_x, 0.5), "device x[{i}] = {device_x}");
        assert!(close(y.as_slice()[i], 0.5), "cluster x[{i}]");
    }
}

#[test]
fn a_custom_objective_is_solved_by_both_crates() {
    let problem = Quartic {
        target: [3.0, -3.0],
        lower: [-1.0, -1.0],
        upper: [1.0, 1.0],
    };
    let config = box_config();

    let mut x = FixedVector::from_array([0.0, 0.0]);
    let mut workspace = device::BoxWorkspace::filled(0.0);
    let timing = TimingMode::EarlyExitAllowed;
    device::solve_box(&problem, &mut x, &mut workspace, &config, timing).unwrap();

    let mut y = DenseVector::from_vec(vec![0.0, 0.0]).unwrap();
    let mut workspace = loeres_cluster::BoxWorkspace::new(2).unwrap();
    loeres_cluster::solve_box(&problem, &mut y, &mut workspace, &config, &context()).unwrap();

    assert_eq!(x.as_slice(), &[1.0, -1.0]);
    assert_eq!(y.as_slice(), &[1.0, -1.0]);
}

#[test]
fn generic_wrappers_are_problems_too() {
    let config = constrained_config();
    let timing = TimingMode::EarlyExitAllowed;

    let wrapped = Wrapped(Portfolio::new());
    let mut x = FixedVector::from_array([0.0, 0.0]);
    let mut workspace = device::ConstrainedWorkspace::<f64, 2, 1>::filled(0.0);
    let report =
        device::solve_constrained(&wrapped, &mut x, &mut workspace, &config, timing).unwrap();
    assert_eq!(report.status(), SolveStatus::Converged);

    let forwarded = Forwarded(Quartic {
        target: [3.0, -3.0],
        lower: [-1.0, -1.0],
        upper: [1.0, 1.0],
    });
    let mut x = FixedVector::from_array([0.0, 0.0]);
    let mut workspace = device::BoxWorkspace::filled(0.0);
    device::solve_box(&forwarded, &mut x, &mut workspace, &box_config(), timing).unwrap();
    assert_eq!(x.as_slice(), &[1.0, -1.0]);
}

#[test]
fn validate_is_called_on_a_quadratic() {
    assert_eq!(Portfolio::new().validate(), Ok(()));
}

/// `Q` of the wrong size for `c`. A box solve sees an objective, and finds out
/// from its convexity check, before the first step.
struct WrongHessian {
    q: DenseMatrix<f64>,
}

impl QuadraticObjective for WrongHessian {
    type Hessian = DenseMatrix<f64>;
    fn hessian(&self) -> &Self::Hessian {
        &self.q
    }
    fn linear_term(&self) -> &[f64] {
        &[1.0, 1.0]
    }
}

impl BoxBounds for WrongHessian {
    type Inequalities = NoInequalities;
    fn lower_bounds(&self) -> &[f64] {
        &[-1.0, -1.0]
    }
    fn upper_bounds(&self) -> &[f64] {
        &[1.0, 1.0]
    }
}

#[test]
fn a_box_solve_names_a_hessian_of_the_wrong_size_and_leaves_x() {
    let problem = WrongHessian {
        q: DenseMatrix::from_row_major_vec(3, 3, vec![0.0; 9]).unwrap(),
    };
    let expected = SolverError::DimensionMismatch {
        input: Input::Hessian,
        extent: Extent::Rows,
        expected: 2,
        actual: 3,
    };
    let config = box_config();

    let mut x = FixedVector::from_array([0.25, -0.25]);
    let mut workspace = device::BoxWorkspace::filled(0.0);
    let timing = TimingMode::EarlyExitAllowed;
    let result = device::solve_box(&problem, &mut x, &mut workspace, &config, timing);
    assert_eq!(result.err(), Some(expected));
    assert_eq!(x.as_slice(), &[0.25, -0.25]);

    let mut y = DenseVector::from_vec(vec![0.25, -0.25]).unwrap();
    let mut workspace = loeres_cluster::BoxWorkspace::new(2).unwrap();
    let result = loeres_cluster::solve_box(&problem, &mut y, &mut workspace, &config, &context());
    assert_eq!(result.err(), Some(expected));
    assert_eq!(y.as_slice(), &[0.25, -0.25]);
}

/// RFC 081 §7: a wrapper that forwards the check keeps it.
#[test]
fn a_wrapper_over_any_objective_forwards_the_convexity_check() {
    let problem = Forwarded(WrongHessian {
        q: DenseMatrix::from_row_major_vec(3, 3, vec![0.0; 9]).unwrap(),
    });
    assert_eq!(
        problem.check_convexity(ValidationScope::EMPTY, &mut [], &mut || true),
        Err(SolverError::DimensionMismatch {
            input: Input::Hessian,
            extent: Extent::Rows,
            expected: 2,
            actual: 3,
        })
    );
}

/// Whatever it takes to write a problem, call a solve, and read all it returns
/// or refuses, under one crate's own path (RFC 082 §3.2). Compiling is the test.
mod exported_by_the_cluster_root {
    #[allow(unused_imports)]
    use loeres_cluster::{
        AsCoreReport, BaseScalar, BoxBounds, BoxReport, ConstrainedReport, CurvatureBounds,
        DenseIngestOptions, DenseMatrix, DenseVector, Dim2, DimensionKind, Extent, Fault,
        FiniteCoverage, InequalityKind, Input, InputFault, IterationReport, MatrixAccess,
        MatrixView, Narrowed, OrderedScalar, Position, ProgramShape, ScalarOf,
        SemidefinitenessCoverage, SolveReport, SolveStatus, SymmetryCoverage, TerminationReason,
        TrustKind, TrustToken, TrustedByCaller, ValidationCoverage, ValidationScope,
        ValidationState,
    };
}

mod exported_by_the_device_root {
    #[allow(unused_imports)]
    use loeres_device::{
        AsCoreReport, BaseScalar, BoxBounds, BoxReport, BoxWorkspace, ConstrainedReport,
        ConstrainedWorkspace, CurvatureBounds, Dim2, DimensionKind, Extent, Fault, InequalityKind,
        Input, InputFault, IterationReport, MatrixAccess, MatrixView, Narrowed, OrderedScalar,
        Position, ProgramShape, ScalarOf, SolveReport, SolveStatus, TerminationReason, TimingMode,
        solve_box, solve_constrained,
    };
}
