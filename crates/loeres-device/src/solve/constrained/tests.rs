//! Tests for the RFC 027 constrained projected first-order device kernel.

mod box_correction;
mod claims;
#[cfg(feature = "constant-iteration")]
mod constant_iteration;
mod fixed_point;
mod mismatch;
mod non_finite;
mod tolerance;

use super::{
    ConstrainedProjectedWorkspace, ConstrainedSolveConfig, ConstrainedSolveReport,
    solve_constrained_projected_first_order,
};
use crate::config::{DeviceSolveConfig, TimingMode};
use crate::problem::ProjectedFirstOrderProblem;
use crate::solve::{ProjectedFirstOrderWorkspace, solve_projected_first_order};
use crate::workspace::{DeviceWorkspace, DeviceWorkspaceDiagnostic};
use loeres::{
    BoxBounds, Fault, Input, InputFault, LinearInequalities, QuadraticObjective, QuadraticProgram,
    SolveStatus, SolverError, TerminationReason,
};
use loeres_backend_static::array::{FixedMatrix, FixedVector};
use loeres_backend_static::workspace::WorkspaceFootprint;

// ---------------------------------------------------------------------------
// A 2-variable, 1-constraint quadratic program: Q = I, c = -target, matching
// the RFC 006 fixture's separable-quadratic shape re-expressed as a
// QuadraticProgram (gradient Qx+c = x-target, identical to RFC006's q*(x-t)
// oracle for this Q=I case — the only shape where the two oracles coincide;
// RFC 027 §0.2.5 is explicit that they differ in general).
// ---------------------------------------------------------------------------

struct Qp2x1 {
    q: FixedMatrix<f64, 2, 2, 4>,
    c: FixedVector<f64, 2>,
    lo: FixedVector<f64, 2>,
    hi: FixedVector<f64, 2>,
    a: FixedMatrix<f64, 1, 2, 2>,
    b: FixedVector<f64, 1>,
}

impl QuadraticObjective<f64> for Qp2x1 {
    type Hessian = FixedMatrix<f64, 2, 2, 4>;
    type Linear = FixedVector<f64, 2>;
    fn hessian(&self) -> &Self::Hessian {
        &self.q
    }
    fn linear_term(&self) -> &Self::Linear {
        &self.c
    }
}
impl BoxBounds<f64> for Qp2x1 {
    type Bound = FixedVector<f64, 2>;
    fn lower_bounds(&self) -> &Self::Bound {
        &self.lo
    }
    fn upper_bounds(&self) -> &Self::Bound {
        &self.hi
    }
}
impl LinearInequalities<f64> for Qp2x1 {
    type Constraints = FixedMatrix<f64, 1, 2, 2>;
    type Rhs = FixedVector<f64, 1>;
    fn constraint_matrix(&self) -> &Self::Constraints {
        &self.a
    }
    fn constraint_rhs(&self) -> &Self::Rhs {
        &self.b
    }
}

fn identity_2x2() -> FixedMatrix<f64, 2, 2, 4> {
    FixedMatrix::from_row_major_array([1.0, 0.0, 0.0, 1.0])
}

fn box_only_config(max_iterations: u32, tolerance: f64) -> ConstrainedSolveConfig<f64> {
    ConstrainedSolveConfig {
        max_iterations,
        tolerance,
        timing_mode: TimingMode::EarlyExitAllowed,
        projection_max_sweeps: 5000,
        projection_tolerance: 1e-12,
    }
}

fn workspace_2x1() -> ConstrainedProjectedWorkspace<f64, 2, 1> {
    ConstrainedProjectedWorkspace::new(
        FixedVector::from_array([0.0, 0.0]),
        FixedVector::from_array([0.0, 0.0]),
        FixedVector::from_array([0.0, 0.0]),
        FixedVector::from_array([0.0]),
        FixedVector::from_array([0.0]),
    )
}

// --- RFC 006 problem with the exact same target/box/alpha, for the identity
// comparison. Lives here rather than importing `solve::tests::fixtures`,
// which is private to that sibling module. ---

struct Rfc006Quadratic {
    target: FixedVector<f64, 2>,
    lo: FixedVector<f64, 2>,
    hi: FixedVector<f64, 2>,
    alpha: f64,
}

impl ProjectedFirstOrderProblem<f64, 2> for Rfc006Quadratic {
    type Bounds = FixedVector<f64, 2>;
    fn validate_boundary(&self) -> Result<(), SolverError> {
        Ok(())
    }
    fn lower_bound(&self) -> &Self::Bounds {
        &self.lo
    }
    fn upper_bound(&self) -> &Self::Bounds {
        &self.hi
    }
    fn step_scale(&self) -> f64 {
        self.alpha
    }
    fn gradient_at(
        &self,
        x: &FixedVector<f64, 2>,
        grad: &mut FixedVector<f64, 2>,
    ) -> Result<(), SolverError> {
        for (g, (&xi, &ti)) in grad
            .as_mut_slice()
            .iter_mut()
            .zip(x.as_slice().iter().zip(self.target.as_slice()))
        {
            *g = xi - ti;
        }
        Ok(())
    }
    fn objective_at(&self, x: &FixedVector<f64, 2>) -> Result<f64, SolverError> {
        let mut acc = 0.0;
        for (&xi, &ti) in x.as_slice().iter().zip(self.target.as_slice()) {
            let d = xi - ti;
            acc += 0.5 * d * d;
        }
        Ok(acc)
    }
}

/// RFC 027 handoff S2, written first: with `m >= 1` constraints all inactive
/// at the optimum, the constrained kernel matches RFC 006's result within
/// tolerance. Bitwise equality is observed, never asserted (§0.2.5's warning
/// that the two oracles generally differ in floating point applies whenever
/// Q != I; here Q = I makes the oracles coincide, so bitwise equality is a
/// live possibility worth checking by hand rather than by assertion).
#[test]
fn m_at_least_one_all_inactive_matches_rfc006_within_tolerance() {
    let alpha = 0.5;

    let rfc006 = Rfc006Quadratic {
        target: FixedVector::from_array([0.5_f64, -0.5]),
        lo: FixedVector::from_array([-1.0_f64, -1.0]),
        hi: FixedVector::from_array([1.0_f64, 1.0]),
        alpha,
    };
    let mut x_rfc006 = FixedVector::from_array([0.0_f64, 0.0]);
    let mut ws_rfc006 = ProjectedFirstOrderWorkspace::new(FixedVector::from_array([0.0, 0.0]));
    let cfg_rfc006 = DeviceSolveConfig {
        max_iterations: 500,
        tolerance: 1e-12,
        timing_mode: TimingMode::EarlyExitAllowed,
    };
    solve_projected_first_order(&rfc006, &mut x_rfc006, &mut ws_rfc006, &cfg_rfc006)
        .expect("RFC 006 solve succeeds");

    // Same objective (Q=I, c=-target), same box; one linear inequality that is
    // strictly satisfied at the unconstrained optimum (0.5 + -0.5 = 0 << 10).
    let constrained = Qp2x1 {
        q: identity_2x2(),
        c: FixedVector::from_array([-0.5_f64, 0.5]),
        lo: FixedVector::from_array([-1.0_f64, -1.0]),
        hi: FixedVector::from_array([1.0_f64, 1.0]),
        a: FixedMatrix::from_row_major_array([1.0_f64, 1.0]),
        b: FixedVector::from_array([10.0_f64]),
    };
    let mut x_constrained = FixedVector::from_array([0.0_f64, 0.0]);
    let mut ws_constrained = workspace_2x1();
    let report = solve_constrained_projected_first_order(
        &constrained,
        alpha,
        &mut x_constrained,
        &mut ws_constrained,
        &box_only_config(500, 1e-12),
    )
    .expect("constrained solve succeeds");

    assert_eq!(report.status(), SolveStatus::Converged);
    assert!(
        report.max_constraint_violation() <= 1e-12,
        "returned point violates its own constraints by {}",
        report.max_constraint_violation()
    );
    assert_eq!(report.projection_cap_hits(), 0);
    assert!(report.max_constraint_violation() <= 0.0);

    for (a, b) in x_rfc006.as_slice().iter().zip(x_constrained.as_slice()) {
        assert!(
            (a - b).abs() < 1e-8,
            "RFC 006 x = {:?}, constrained x = {:?}",
            x_rfc006.as_slice(),
            x_constrained.as_slice()
        );
    }
}

#[test]
fn box_constraint_active_matches_rfc006_projection() {
    // Target outside the box on both axes, inequality still inactive.
    let alpha = 0.5;

    let rfc006 = Rfc006Quadratic {
        target: FixedVector::from_array([5.0_f64, -5.0]),
        lo: FixedVector::from_array([-1.0_f64, -1.0]),
        hi: FixedVector::from_array([1.0_f64, 1.0]),
        alpha,
    };
    let mut x_rfc006 = FixedVector::from_array([0.0_f64, 0.0]);
    let mut ws_rfc006 = ProjectedFirstOrderWorkspace::new(FixedVector::from_array([0.0, 0.0]));
    let cfg = DeviceSolveConfig {
        max_iterations: 500,
        tolerance: 1e-12,
        timing_mode: TimingMode::EarlyExitAllowed,
    };
    solve_projected_first_order(&rfc006, &mut x_rfc006, &mut ws_rfc006, &cfg)
        .expect("RFC 006 solve succeeds");
    // The box must be active for this to be the comparison it claims to be.
    assert_eq!(x_rfc006.as_slice(), &[1.0, -1.0]);

    let constrained = Qp2x1 {
        q: identity_2x2(),
        c: FixedVector::from_array([-5.0_f64, 5.0]),
        lo: FixedVector::from_array([-1.0_f64, -1.0]),
        hi: FixedVector::from_array([1.0_f64, 1.0]),
        a: FixedMatrix::from_row_major_array([1.0_f64, 1.0]),
        b: FixedVector::from_array([10.0_f64]),
    };
    let mut x_constrained = FixedVector::from_array([0.0_f64, 0.0]);
    let mut ws_constrained = workspace_2x1();
    let report = solve_constrained_projected_first_order(
        &constrained,
        alpha,
        &mut x_constrained,
        &mut ws_constrained,
        &box_only_config(500, 1e-12),
    )
    .expect("constrained solve succeeds");

    assert_eq!(report.status(), SolveStatus::Converged);
    assert!(
        report.max_constraint_violation() <= 1e-12,
        "returned point violates its own constraints by {}",
        report.max_constraint_violation()
    );
    for (a, b) in x_rfc006.as_slice().iter().zip(x_constrained.as_slice()) {
        assert!((a - b).abs() < 1e-8);
    }
}

/// A halfspace that genuinely binds at the optimum: minimize toward `(2,2)`
/// inside a box that would otherwise allow it, cut by `x0 + x1 <= 1`. The
/// unconstrained minimizer of `½‖x−(2,2)‖²` subject to that one halfspace is
/// exactly its Euclidean projection: `(2,2) − max(0,(2+2−1)/2)·(1,1) =
/// (0.5, 0.5)` — confirmed independently by KKT: at `(0.5,0.5)`,
/// `∇f = (−1.5,−1.5)` and the constraint gradient is `(1,1)`, so
/// `∇f + λ·(1,1) = 0` at `λ = 1.5 ≥ 0`, with the constraint exactly active.
/// The box never binds.
#[test]
fn active_linear_constraint_converges_near_the_closed_form_optimum() {
    let problem = Qp2x1 {
        q: identity_2x2(),
        c: FixedVector::from_array([-2.0_f64, -2.0]),
        lo: FixedVector::from_array([-10.0_f64, -10.0]),
        hi: FixedVector::from_array([10.0_f64, 10.0]),
        a: FixedMatrix::from_row_major_array([1.0_f64, 1.0]),
        b: FixedVector::from_array([1.0_f64]),
    };
    let mut x = FixedVector::from_array([0.0_f64, 0.0]);
    let mut ws = workspace_2x1();
    let report = solve_constrained_projected_first_order(
        &problem,
        0.4,
        &mut x,
        &mut ws,
        &box_only_config(2000, 1e-12),
    )
    .expect("solve succeeds");

    assert_eq!(report.status(), SolveStatus::Converged);
    assert!(
        report.max_constraint_violation() <= 1e-12,
        "returned point violates its own constraints by {}",
        report.max_constraint_violation()
    );
    assert!((x.as_slice()[0] - 0.5).abs() < 1e-4, "{:?}", x.as_slice());
    assert!((x.as_slice()[1] - 0.5).abs() < 1e-4, "{:?}", x.as_slice());
    assert!(
        report.max_constraint_violation() <= 1e-9,
        "{}",
        report.max_constraint_violation()
    );
}

// ---------------------------------------------------------------------------
// Validation
// ---------------------------------------------------------------------------

fn valid_problem() -> Qp2x1 {
    Qp2x1 {
        q: identity_2x2(),
        c: FixedVector::from_array([-0.5_f64, 0.5]),
        lo: FixedVector::from_array([-1.0_f64, -1.0]),
        hi: FixedVector::from_array([1.0_f64, 1.0]),
        a: FixedMatrix::from_row_major_array([1.0_f64, 1.0]),
        b: FixedVector::from_array([10.0_f64]),
    }
}

#[test]
fn an_all_zero_constraint_row_is_invalid_input() {
    let mut problem = valid_problem();
    problem.a = FixedMatrix::from_row_major_array([0.0_f64, 0.0]);
    let mut x = FixedVector::from_array([0.0_f64, 0.0]);
    let mut ws = workspace_2x1();
    assert_eq!(
        solve_constrained_projected_first_order(
            &problem,
            0.5,
            &mut x,
            &mut ws,
            &box_only_config(100, 1e-9),
        ),
        Err(SolverError::InvalidInput(
            InputFault::new(Input::ConstraintMatrix, Fault::ZeroRow).at_row(0)
        ))
    );
}

#[test]
fn inverted_box_bounds_are_invalid_input() {
    let mut problem = valid_problem();
    problem.lo = FixedVector::from_array([1.0_f64, -1.0]);
    problem.hi = FixedVector::from_array([-1.0_f64, 1.0]);
    let mut x = FixedVector::from_array([0.0_f64, 0.0]);
    let mut ws = workspace_2x1();
    assert_eq!(
        solve_constrained_projected_first_order(
            &problem,
            0.5,
            &mut x,
            &mut ws,
            &box_only_config(100, 1e-9),
        ),
        Err(SolverError::InvalidInput(
            InputFault::new(Input::LowerBound, Fault::LowerAboveUpper).at_element(0)
        ))
    );
}

#[test]
fn non_finite_box_bound_is_non_finite_input() {
    let mut problem = valid_problem();
    problem.hi = FixedVector::from_array([f64::NAN, 1.0]);
    let mut x = FixedVector::from_array([0.0_f64, 0.0]);
    let mut ws = workspace_2x1();
    assert_eq!(
        solve_constrained_projected_first_order(
            &problem,
            0.5,
            &mut x,
            &mut ws,
            &box_only_config(100, 1e-9),
        ),
        Err(SolverError::NonFiniteInput(
            InputFault::new(Input::UpperBound, Fault::NotFinite).at_element(0)
        ))
    );
}

#[test]
fn non_finite_step_scale_is_non_finite_input() {
    let problem = valid_problem();
    let mut x = FixedVector::from_array([0.0_f64, 0.0]);
    let mut ws = workspace_2x1();
    assert_eq!(
        solve_constrained_projected_first_order(
            &problem,
            f64::NAN,
            &mut x,
            &mut ws,
            &box_only_config(100, 1e-9),
        ),
        Err(SolverError::NonFiniteInput(InputFault::new(
            Input::Step,
            Fault::NotFinite
        )))
    );
}

#[test]
fn non_positive_step_scale_is_invalid_input() {
    let problem = valid_problem();
    let mut x = FixedVector::from_array([0.0_f64, 0.0]);
    let mut ws = workspace_2x1();
    for alpha in [0.0_f64, -0.5] {
        assert_eq!(
            solve_constrained_projected_first_order(
                &problem,
                alpha,
                &mut x,
                &mut ws,
                &box_only_config(100, 1e-9),
            ),
            Err(SolverError::InvalidInput(InputFault::new(
                Input::Step,
                Fault::NotPositive
            ))),
            "alpha = {alpha}"
        );
    }
}

#[test]
fn zero_max_iterations_is_invalid_input() {
    let problem = valid_problem();
    let mut x = FixedVector::from_array([0.0_f64, 0.0]);
    let mut ws = workspace_2x1();
    assert_eq!(
        solve_constrained_projected_first_order(
            &problem,
            0.5,
            &mut x,
            &mut ws,
            &box_only_config(0, 1e-9),
        ),
        Err(SolverError::InvalidInput(InputFault::new(
            Input::MaxIterations,
            Fault::NotPositive
        )))
    );
}

#[test]
fn zero_projection_max_sweeps_is_invalid_input() {
    let problem = valid_problem();
    let mut x = FixedVector::from_array([0.0_f64, 0.0]);
    let mut ws = workspace_2x1();
    let mut cfg = box_only_config(100, 1e-9);
    cfg.projection_max_sweeps = 0;
    assert_eq!(
        solve_constrained_projected_first_order(&problem, 0.5, &mut x, &mut ws, &cfg),
        Err(SolverError::InvalidInput(InputFault::new(
            Input::ProjectionMaxSweeps,
            Fault::NotPositive
        )))
    );
}

#[test]
fn a_projection_tolerance_that_is_negative_or_not_finite_is_named() {
    let problem = valid_problem();
    for (value, expected) in [
        (
            -1e-9,
            SolverError::InvalidInput(InputFault::new(Input::ProjectionTolerance, Fault::Negative)),
        ),
        (
            f64::NAN,
            SolverError::NonFiniteInput(InputFault::new(
                Input::ProjectionTolerance,
                Fault::NotFinite,
            )),
        ),
    ] {
        let mut x = FixedVector::from_array([0.0_f64, 0.0]);
        let mut cfg = box_only_config(100, 1e-9);
        cfg.projection_tolerance = value;
        assert_eq!(
            solve_constrained_projected_first_order(
                &problem,
                0.5,
                &mut x,
                &mut workspace_2x1(),
                &cfg
            ),
            Err(expected)
        );
    }
}

/// The refusal of `problem`, solved from `[x0, x0]`.
fn refusal_2x1(problem: &Qp2x1, step_scale: f64, x0: f64) -> SolverError {
    let mut x = FixedVector::from_array([x0, x0]);
    solve_constrained_projected_first_order(
        problem,
        step_scale,
        &mut x,
        &mut workspace_2x1(),
        &box_only_config(100, 1e-9),
    )
    .expect_err("this problem is refused")
}

// RFC 082 §3.5: a value the caller wrote that is not finite is
// `NonFiniteInput`, found before the loop and named, as on a server. `c` and
// `Q` are judged before the step size, which is read from `Q`.

#[test]
fn a_non_finite_linear_term_is_named_before_the_loop() {
    let mut problem = valid_problem();
    problem.c = FixedVector::from_array([0.0, f64::NAN]);
    let expected = SolverError::NonFiniteInput(
        InputFault::new(Input::LinearTerm, Fault::NotFinite).at_element(1),
    );
    assert_eq!(refusal_2x1(&problem, 0.5, 1.0), expected);
    assert_eq!(refusal_2x1(&problem, 3.0, 1.0), expected);
}

#[test]
fn a_non_finite_hessian_entry_is_named_before_the_loop() {
    for (q, row, column) in [
        ([1.0, f64::INFINITY, 0.0, 1.0], 0, 1),
        // On the diagonal, where the step-size test reads it.
        ([1.0, 0.0, 0.0, f64::INFINITY], 1, 1),
    ] {
        let mut problem = valid_problem();
        problem.q = FixedMatrix::from_row_major_array(q);
        assert_eq!(
            refusal_2x1(&problem, 0.5, 1.0),
            SolverError::NonFiniteInput(
                InputFault::new(Input::Hessian, Fault::NotFinite).at_entry(row, column)
            )
        );
    }
}

#[test]
fn a_non_finite_right_hand_side_is_named_before_the_loop() {
    let problem = qp_1x2([1.0, f64::NAN]);
    assert_eq!(
        solve_1x2(&problem, &box_only_config(100, 1e-9)).map(|report| report.status()),
        Err(SolverError::NonFiniteInput(
            InputFault::new(Input::ConstraintRhs, Fault::NotFinite).at_element(1)
        ))
    );
}

/// RFC 082 §3.5, rule 2: a value the solve itself produces is
/// `NumericalDomain`. Every number here is finite, and `Qx` is not.
#[test]
fn a_value_the_loop_finds_not_finite_is_numerical_domain() {
    let mut problem = valid_problem();
    problem.q = FixedMatrix::from_row_major_array([1.0, 1.0e308, 1.0e308, 1.0]);
    assert_eq!(
        refusal_2x1(&problem, 0.5, 10.0),
        SolverError::NumericalDomain
    );
}

#[test]
fn non_finite_initial_iterate_is_non_finite_input() {
    let problem = valid_problem();
    let mut x = FixedVector::from_array([f64::NAN, 0.0]);
    let mut ws = workspace_2x1();
    assert_eq!(
        solve_constrained_projected_first_order(
            &problem,
            0.5,
            &mut x,
            &mut ws,
            &box_only_config(100, 1e-9),
        ),
        Err(SolverError::NonFiniteInput(
            InputFault::new(Input::Start, Fault::NotFinite).at_element(0)
        ))
    );
}

// ---------------------------------------------------------------------------
// Infeasibility: never a `SolverError` (RFC 027 §11.6). Under RFC 027
// Amendment 3 (§0.3.4) an infeasible polyhedron needs no special handling: it
// runs to `projection_max_sweeps` and reports its true violation with
// `projection_cap_hits > 0`. An earlier version of this kernel instead settled
// this exact case at a stable, falsely-`Converged` point; that was the
// two-set/one-pass defect corrected by §0.3.1–§0.3.3, not a property of the
// geometry, and this test must not be reshaped to avoid exactly-cancelling
// constraints.
// ---------------------------------------------------------------------------

struct Qp1x2 {
    q: FixedMatrix<f64, 1, 1, 1>,
    c: FixedVector<f64, 1>,
    lo: FixedVector<f64, 1>,
    hi: FixedVector<f64, 1>,
    a: FixedMatrix<f64, 2, 1, 2>,
    b: FixedVector<f64, 2>,
}

impl QuadraticObjective<f64> for Qp1x2 {
    type Hessian = FixedMatrix<f64, 1, 1, 1>;
    type Linear = FixedVector<f64, 1>;
    fn hessian(&self) -> &Self::Hessian {
        &self.q
    }
    fn linear_term(&self) -> &Self::Linear {
        &self.c
    }
}
impl BoxBounds<f64> for Qp1x2 {
    type Bound = FixedVector<f64, 1>;
    fn lower_bounds(&self) -> &Self::Bound {
        &self.lo
    }
    fn upper_bounds(&self) -> &Self::Bound {
        &self.hi
    }
}
impl LinearInequalities<f64> for Qp1x2 {
    type Constraints = FixedMatrix<f64, 2, 1, 2>;
    type Rhs = FixedVector<f64, 2>;
    fn constraint_matrix(&self) -> &Self::Constraints {
        &self.a
    }
    fn constraint_rhs(&self) -> &Self::Rhs {
        &self.b
    }
}

/// `min ½x² s.t. x ≤ b₀ and −x ≤ b₁`, box `[−100, 100]`.
fn qp_1x2(b: [f64; 2]) -> Qp1x2 {
    Qp1x2 {
        q: FixedMatrix::from_row_major_array([1.0]),
        c: FixedVector::from_array([0.0_f64]),
        lo: FixedVector::from_array([-100.0_f64]),
        hi: FixedVector::from_array([100.0_f64]),
        a: FixedMatrix::from_row_major_array([1.0_f64, -1.0]),
        b: FixedVector::from_array(b),
    }
}

fn solve_1x2(
    problem: &Qp1x2,
    config: &ConstrainedSolveConfig<f64>,
) -> Result<ConstrainedSolveReport<f64>, SolverError> {
    let mut x = FixedVector::from_array([0.0_f64]);
    let mut ws = ConstrainedProjectedWorkspace::new(
        FixedVector::from_array([0.0]),
        FixedVector::from_array([0.0]),
        FixedVector::from_array([0.0]),
        FixedVector::from_array([0.0, 0.0]),
        FixedVector::from_array([0.0, 0.0]),
    );
    solve_constrained_projected_first_order(problem, 0.5, &mut x, &mut ws, config)
}

#[test]
fn an_infeasible_polyhedron_hits_the_cap_and_reports_its_true_violation() {
    // x <= -1 and x >= 1 (via -x <= -1) cannot both hold: infeasible.
    let report = solve_1x2(&qp_1x2([-1.0, -1.0]), &box_only_config(200, 1e-12))
        .expect("infeasibility is a status, not an error");

    assert!(report.projection_cap_hits() > 0);
    assert!(report.max_constraint_violation() > 0.0);
    assert!((report.max_constraint_violation() - 2.0).abs() < 1e-9);
}

// RFC 027 Amendment 5 (§0.5.1): `Converged` means feasible. The capped
// projection map has a fixed point even when the polyhedron is empty, so the
// outer step stops moving; that is `NotConverged`/`NoProgress`, never `Converged`,
// and the violation and cap hits stay reported unchanged. RFC 034 Amendment 2 adds
// the heuristic `infeasibility_evidence` field beside them; there is no
// `Infeasible` status.
#[test]
fn an_infeasible_polyhedron_is_not_converged_and_sets_the_evidence_field() {
    let report = solve_1x2(&qp_1x2([-1.0, -1.0]), &box_only_config(200, 1e-12)).unwrap();

    assert_eq!(report.status(), SolveStatus::NotConverged);
    assert!(report.infeasibility_evidence());
    assert_eq!(report.core().termination(), TerminationReason::NoProgress);
    assert!(report.projection_cap_hits() > 0);
    assert!((report.max_constraint_violation() - 2.0).abs() < 1e-9);
}

#[test]
fn a_feasible_control_still_reports_converged() {
    // x <= 1 and -x <= 1: the same shape, feasible, optimum x = 0.
    let report = solve_1x2(&qp_1x2([1.0, 1.0]), &box_only_config(200, 1e-12)).unwrap();

    assert_eq!(report.status(), SolveStatus::Converged);
    assert_eq!(
        report.core().termination(),
        TerminationReason::ConvergenceCriterion
    );
    assert_eq!(report.projection_cap_hits(), 0);
    assert_eq!(report.max_constraint_violation(), 0.0);
}

/// The `ConstantIteration` return is a separate path from the early exit
/// (§0.5.1 governs both): it must not report `converged_at_cap` for an
/// infeasible polyhedron either.
#[test]
#[cfg(feature = "constant-iteration")]
fn constant_iteration_does_not_report_converged_on_an_infeasible_polyhedron() {
    let cfg = ConstrainedSolveConfig {
        timing_mode: TimingMode::ConstantIteration,
        ..box_only_config(50, 1e-12)
    };
    let report = solve_1x2(&qp_1x2([-1.0, -1.0]), &cfg).unwrap();
    assert_eq!(report.iterations_executed(), 50);
    assert_eq!(report.status(), SolveStatus::NotConverged);
    assert_eq!(report.core().termination(), TerminationReason::NoProgress);
    assert!(report.infeasibility_evidence());

    let control = solve_1x2(&qp_1x2([1.0, 1.0]), &cfg).unwrap();
    assert_eq!(control.status(), SolveStatus::Converged);
    assert_eq!(
        control.core().termination(),
        TerminationReason::IterationCap
    );
}

// ---------------------------------------------------------------------------
// Workspace
// ---------------------------------------------------------------------------

#[test]
fn footprint_is_size_of_self() {
    assert_eq!(
        <ConstrainedProjectedWorkspace<f64, 4, 3> as WorkspaceFootprint>::footprint_bytes(),
        core::mem::size_of::<ConstrainedProjectedWorkspace<f64, 4, 3>>()
    );
}

/// RFC 027 §11.4 stands: `(3N + 2M)·size_of::<S>() + header`, where the header
/// is the `DiagnosticSnapshot` (16 bytes).
#[test]
fn footprint_is_three_n_plus_two_m_scalars_plus_the_header() {
    assert_eq!(
        core::mem::size_of::<ConstrainedProjectedWorkspace<f64, 2, 1>>(),
        (3 * 2 + 2) * 8 + 16
    );
    assert_eq!(
        core::mem::size_of::<ConstrainedProjectedWorkspace<f64, 3, 3>>(),
        (3 * 3 + 2 * 3) * 8 + 16
    );
    assert_eq!(
        core::mem::size_of::<ConstrainedProjectedWorkspace<f64, 2, 1>>(),
        80
    );
    assert_eq!(
        core::mem::size_of::<ConstrainedProjectedWorkspace<f64, 3, 3>>(),
        136
    );
}

#[test]
fn reset_for_entry_clears_the_diagnostic() {
    let mut ws = workspace_2x1();
    ws.reset_for_entry();
    assert_eq!(ws.diagnostic(), loeres::DiagnosticSnapshot::EMPTY);
}

#[test]
#[cfg(feature = "constant-iteration")]
fn constant_iteration_runs_the_full_cap_when_the_feature_is_enabled() {
    {
        let problem = valid_problem();
        let mut x = FixedVector::from_array([0.0_f64, 0.0]);
        let mut ws = workspace_2x1();
        let cfg = ConstrainedSolveConfig {
            max_iterations: 50,
            tolerance: 1e-12,
            timing_mode: TimingMode::ConstantIteration,
            projection_max_sweeps: 5000,
            projection_tolerance: 1e-12,
        };
        let report = solve_constrained_projected_first_order(&problem, 0.5, &mut x, &mut ws, &cfg)
            .expect("solve succeeds");
        assert_eq!(report.iterations_executed(), 50);
        assert_eq!(report.core().termination(), TerminationReason::IterationCap);
    }
}

// RFC 029: under `ConstantIteration` the criterion is evaluated at the *final*
// iteration, so `converged_at_cap` is a claim about the returned iterate. An
// earlier sticky flag, set the first time an outer step fell within tolerance
// and never cleared, reported `Converged` for a run that diverged afterwards.
//
// RFC 032 re-based the divergent cases below. They used a diagonal `Q` with a
// step at or above `2/λ_max` (`Q = I`, step 2.1), and a step at or above `2/L`
// is now rejected up front as `InvalidInput` — for a diagonal `Q`, `L = λ_max`,
// so *every* divergent step is provably divergent and rejected. A divergent run
// can still be accepted where the bounds cannot decide it, so these cases use a
// non-diagonal `Q` whose step lies in the indeterminate band `2/U ≤ α < 2/L`:
// same eigenvalue factors (`0.5` and `−1.1`), rotated by 45 degrees.
#[cfg(feature = "constant-iteration")]
fn constant_iteration_qp(q: [f64; 4], c: [f64; 2]) -> Qp2x1 {
    Qp2x1 {
        q: FixedMatrix::from_row_major_array(q),
        c: FixedVector::from_array(c),
        lo: FixedVector::from_array([-1e6, -1e6]),
        hi: FixedVector::from_array([1e6, 1e6]),
        // x0 <= 1e9: slack throughout, so only stationarity is in question.
        a: FixedMatrix::from_row_major_array([1.0, 0.0]),
        b: FixedVector::from_array([1e9]),
    }
}

/// `Q = [[1.3, 0.8], [0.8, 1.3]]` has eigenvalues `2.1` (along `(1, 1)`) and
/// `0.5` (along `(1, −1)`), so with step `1` the iteration `x ← x − Qx` scales
/// those modes by `−1.1` (divergent) and `0.5`. `L = 1.3` and `U = 2.1`, so the
/// step `1` lies in the band `[2/U, 2/L) = [0.952, 1.538)`: accepted, no claim.
#[cfg(feature = "constant-iteration")]
const BAND_Q: [f64; 4] = [1.3, 0.8, 0.8, 1.3];

#[cfg(feature = "constant-iteration")]
fn solve_constant_iteration(
    problem: &Qp2x1,
    step_scale: f64,
    start: [f64; 2],
) -> (ConstrainedSolveReport<f64>, [f64; 2]) {
    let mut x = FixedVector::from_array(start);
    let mut ws = workspace_2x1();
    let cfg = ConstrainedSolveConfig {
        max_iterations: 400,
        tolerance: 1e-12,
        timing_mode: TimingMode::ConstantIteration,
        projection_max_sweeps: 5000,
        projection_tolerance: 1e-12,
    };
    let report =
        solve_constrained_projected_first_order(problem, step_scale, &mut x, &mut ws, &cfg)
            .expect("solve succeeds");
    (report, [x.as_slice()[0], x.as_slice()[1]])
}

/// The largest coordinate change of each step of `x ← x − αQx`, computed here
/// with no kernel, so a test can state where the criterion holds along a run.
#[cfg(feature = "constant-iteration")]
fn step_changes(q: [f64; 4], alpha: f64, start: [f64; 2], steps: usize) -> Vec<f64> {
    let mut x = start;
    let mut changes = Vec::with_capacity(steps);
    for _ in 0..steps {
        let g = [q[0] * x[0] + q[1] * x[1], q[2] * x[0] + q[3] * x[1]];
        let next = [x[0] - alpha * g[0], x[1] - alpha * g[1]];
        changes.push((next[0] - x[0]).abs().max((next[1] - x[1]).abs()));
        x = next;
    }
    changes
}

/// The old divergent configuration is now rejected before the loop.
#[test]
#[cfg(feature = "constant-iteration")]
fn the_pre_rfc_032_divergent_configurations_are_now_rejected_up_front() {
    for (q, step) in [([1.0, 0.0, 0.0, 1.0], 2.1), ([0.5, 0.0, 0.0, 2.1], 1.0)] {
        let problem = constant_iteration_qp(q, [0.0, 0.0]);
        let mut x = FixedVector::from_array([1e-13, 0.0]);
        let mut ws = workspace_2x1();
        let cfg = ConstrainedSolveConfig {
            max_iterations: 400,
            tolerance: 1e-12,
            timing_mode: TimingMode::ConstantIteration,
            projection_max_sweeps: 5000,
            projection_tolerance: 1e-12,
        };
        assert_eq!(
            solve_constrained_projected_first_order(&problem, step, &mut x, &mut ws, &cfg)
                .map(|_| ()),
            Err(SolverError::InvalidInput(InputFault::new(
                Input::Step,
                Fault::StepTooLarge
            )))
        );
    }
}

/// `x ← −1.1·x` along `(1, 1)` diverges. Iteration 1's change is far within
/// `tolerance = 1e-12`, but the run keeps going and the returned iterate is
/// nowhere near stationary.
#[test]
#[cfg(feature = "constant-iteration")]
fn constant_iteration_does_not_report_converged_for_a_run_that_diverges_after_a_small_first_step() {
    let start = [1e-13, 1e-13];
    assert!(step_changes(BAND_Q, 1.0, start, 1)[0] <= 1e-12);
    let (report, x) =
        solve_constant_iteration(&constant_iteration_qp(BAND_Q, [0.0, 0.0]), 1.0, start);

    assert_eq!(report.iterations_executed(), 400);
    // The iterate really moved: it is nowhere near the start (about 3606).
    assert!(x[0].abs() > 1e3 && x[1].abs() > 1e3, "final x = {x:?}");
    assert_eq!(report.max_constraint_violation(), 0.0);
    assert_eq!(report.status(), SolveStatus::NotConverged);
    assert_eq!(report.core().termination(), TerminationReason::IterationCap);
}

/// The regression guard for over-correcting: a run that really converges, and
/// keeps iterating at the fixed point to the cap, is still `Converged`.
#[test]
#[cfg(feature = "constant-iteration")]
fn constant_iteration_still_reports_converged_for_a_genuinely_converged_run() {
    let (report, x) = solve_constant_iteration(
        &constant_iteration_qp([1.0, 0.0, 0.0, 1.0], [-1.0, -1.0]),
        0.5,
        [0.0, 0.0],
    );

    assert_eq!(report.iterations_executed(), 400);
    assert!((x[0] - 1.0).abs() < 1e-9, "final x0 = {}", x[0]);
    assert_eq!(report.status(), SolveStatus::Converged);
    assert_eq!(report.core().termination(), TerminationReason::IterationCap);
}

/// Review 059 F2: the tests above diverge after a small *first* step, so a
/// narrowing to "distrust only the first iteration" would satisfy them. Here the
/// `0.5` mode (along `(1, −1)`) starts at 1 and the divergent `−1.1` mode (along
/// `(1, 1)`) at `1e-15`. The largest coordinate change dips below `tolerance`
/// near iteration 40 and rises above it again near iteration 65, so the
/// criterion holds mid-run and fails at the end. Violation `0` shows the
/// Amendment 5 gate is not what decides the outcome.
#[test]
#[cfg(feature = "constant-iteration")]
fn constant_iteration_does_not_report_converged_for_a_run_that_dips_within_tolerance_mid_run() {
    let s = core::f64::consts::FRAC_1_SQRT_2;
    let start = [(1.0 + 1e-15) * s, (-1.0 + 1e-15) * s];

    // The premise, computed with no kernel: the criterion holds at some
    // iteration and fails again later, and fails at the last one.
    let changes = step_changes(BAND_Q, 1.0, start, 400);
    let dip = changes.iter().position(|&c| c <= 1e-12).expect("dips");
    assert!(dip > 20 && changes[dip..].iter().any(|&c| c > 1e-12));
    assert!(changes[399] > 1e-12);

    let (report, x) =
        solve_constant_iteration(&constant_iteration_qp(BAND_Q, [0.0, 0.0]), 1.0, start);

    assert_eq!(report.iterations_executed(), 400);
    // The divergent mode grew by `1.1^400` from its (rounded) initial size of
    // about 1e-15, to about 36; the stable mode collapsed.
    let (unstable, stable) = ((x[0] + x[1]) * s, (x[0] - x[1]) * s);
    let expected = (start[0] + start[1]) * s * 1.1_f64.powi(400);
    // Not to more than a few percent: rotating the modes couples them, so
    // round-off of about 1e-16 per step while the stable mode is still of order one
    // seeds the divergent mode as much as its own initial 1e-15 does.
    assert!(
        (unstable - expected).abs() < 0.1 * expected,
        "unstable mode = {unstable}, expected about {expected}"
    );
    assert!(unstable > 30.0);
    assert!(stable.abs() < 1e-9, "stable mode = {stable}");
    assert_eq!(report.max_constraint_violation(), 0.0);
    assert_eq!(report.status(), SolveStatus::NotConverged);
    assert_eq!(report.core().termination(), TerminationReason::IterationCap);
}

// ---------------------------------------------------------------------------
// RFC 033: `Converged` requires the FINAL outer iteration's projection to have
// returned without hitting `projection_max_sweeps`. Same problem as the cluster
// tests: rows (1, 0) and (1, 0.2), b = (1, 1.2), target (3, 1.2), step 0.5,
// started at (−60, 60); the exact optimum is the vertex (1, 1).
// ---------------------------------------------------------------------------

fn nearly_parallel_config(
    sweeps: u32,
    timing_mode: TimingMode,
    iterations: u32,
) -> ConstrainedSolveConfig<f64> {
    ConstrainedSolveConfig {
        max_iterations: iterations,
        tolerance: 1e-12,
        timing_mode,
        projection_max_sweeps: sweeps,
        projection_tolerance: 1e-10,
    }
}

fn nearly_parallel(
    config: &ConstrainedSolveConfig<f64>,
) -> (ConstrainedSolveReport<f64>, [f64; 2]) {
    let problem = projection_program([1.0, 0.0, 1.0, 0.2], [1.0, 1.2], [3.0, 1.2]);
    let mut x = FixedVector::from_array([-60.0, 60.0]);
    let mut ws = workspace_2x2();
    let report = solve_constrained_projected_first_order(&problem, 0.5, &mut x, &mut ws, config)
        .expect("solve succeeds");
    (report, [x.as_slice()[0], x.as_slice()[1]])
}

#[test]
fn a_capped_final_projection_is_not_converged() {
    let (report, _) = nearly_parallel(&nearly_parallel_config(
        400,
        TimingMode::EarlyExitAllowed,
        5000,
    ));
    assert_eq!(report.status(), SolveStatus::NotConverged);
    assert_eq!(report.core().termination(), TerminationReason::NoProgress);
    assert!(report.projection_cap_hits() > 0);
    assert!(report.max_constraint_violation() <= 1e-10);
}

/// An early iteration capped, the final one did not: still `Converged`. Gating on
/// `projection_cap_hits > 0` would downgrade it.
#[test]
fn an_early_capped_projection_does_not_stop_a_clean_final_one_being_converged() {
    let (report, x) = nearly_parallel(&nearly_parallel_config(
        500,
        TimingMode::EarlyExitAllowed,
        5000,
    ));
    assert!(
        report.projection_cap_hits() >= 1,
        "no early iteration capped"
    );
    assert_eq!(report.status(), SolveStatus::Converged);
    assert_eq!(
        report.core().termination(),
        TerminationReason::ConvergenceCriterion
    );
    assert!(
        (x[0] - 1.0).abs() < 1e-6 && (x[1] - 1.0).abs() < 1e-6,
        "{x:?}"
    );
}

#[test]
fn an_uncapped_solve_is_unchanged() {
    let (report, _) = nearly_parallel(&nearly_parallel_config(
        100_000,
        TimingMode::EarlyExitAllowed,
        5000,
    ));
    assert_eq!(report.projection_cap_hits(), 0);
    assert_eq!(report.status(), SolveStatus::Converged);
}

/// The `ConstantIteration` return is a separate path from the early exit, and it
/// is the *final* iteration's projection that counts there too.
#[test]
#[cfg(feature = "constant-iteration")]
fn constant_iteration_applies_the_rule_to_the_final_projection() {
    // Capped throughout: the final projection capped.
    let (capped, _) = nearly_parallel(&nearly_parallel_config(
        400,
        TimingMode::ConstantIteration,
        30,
    ));
    assert_eq!(capped.iterations_executed(), 30);
    assert_eq!(capped.status(), SolveStatus::NotConverged);
    assert_eq!(capped.core().termination(), TerminationReason::NoProgress);

    // An early iteration capped, the final one did not: `Converged`, with
    // `IterationCap` because the mode runs the full count.
    let (early, _) = nearly_parallel(&nearly_parallel_config(
        500,
        TimingMode::ConstantIteration,
        30,
    ));
    assert!(early.projection_cap_hits() >= 1);
    assert_eq!(early.status(), SolveStatus::Converged);
    assert_eq!(early.core().termination(), TerminationReason::IterationCap);
}

// ---------------------------------------------------------------------------
// RFC 034: `Infeasible` only when the final projection capped, its multipliers
// diverged AND the terminal violation exceeds `projection_tolerance`.
// ---------------------------------------------------------------------------

/// The false-positive shape RFC 034 found: a feasible problem whose rows never
/// bind, so every multiplier is identically zero. One sweep cannot clamp the far
/// target into the box, so the projection caps; only the positive-violation
/// condition keeps it `NotConverged`.
#[test]
fn a_feasible_problem_whose_rows_are_never_active_sets_no_evidence() {
    let problem = projection_program([1.0, 1.0, -1.0, 0.0], [1e9, 1e9], [50.0, 50.0]);
    let mut x = FixedVector::from_array([0.0, 0.0]);
    let mut ws = workspace_2x2();
    let report = solve_constrained_projected_first_order(
        &problem,
        1.0,
        &mut x,
        &mut ws,
        &config_2x2(1e-10, 1),
    )
    .unwrap();
    assert!(report.projection_cap_hits() > 0);
    assert_eq!(report.max_constraint_violation(), 0.0);
    assert_eq!(report.status(), SolveStatus::NotConverged);
    assert!(!report.infeasibility_evidence());
}

/// RFC 031's nearly-parallel FEASIBLE family (ε = 0.001): the projection caps and
/// the kernel reports `NotConverged`, never `Infeasible`.
#[test]
fn a_nearly_parallel_feasible_projection_that_caps_sets_no_evidence() {
    let eps = 0.001;
    let problem = projection_program([1.0, 0.0, 1.0, eps], [1.0, 1.0 + eps], [3.0, 1.0 + eps]);
    let mut x = FixedVector::from_array([0.0, 0.0]);
    let mut ws = workspace_2x2();
    let report = solve_constrained_projected_first_order(
        &problem,
        1.0,
        &mut x,
        &mut ws,
        &config_2x2(1e-10, 100_000),
    )
    .unwrap();
    assert!(report.projection_cap_hits() > 0);
    assert_eq!(report.status(), SolveStatus::NotConverged);
    assert!(!report.infeasibility_evidence());
}

/// Amendment 1 condition 2: a cap below 64 sweeps never sets the evidence, even on
/// a system that is infeasible by a wide margin, while at 64 it does. The status
/// is `NotConverged` either way.
#[test]
fn a_cap_below_sixty_four_sweeps_never_sets_the_evidence() {
    let solve_at = |sweeps: u32| {
        let cfg = ConstrainedSolveConfig {
            projection_max_sweeps: sweeps,
            ..box_only_config(200, 1e-12)
        };
        solve_1x2(&qp_1x2([-1.0, -1.0]), &cfg).unwrap()
    };
    assert_eq!(solve_at(63).status(), SolveStatus::NotConverged);
    assert_eq!(solve_at(64).status(), SolveStatus::NotConverged);
    assert!(!solve_at(63).infeasibility_evidence());
    assert!(solve_at(64).infeasibility_evidence());
}

/// A feasible wedge of half-angle `1e-3` (rows `(1,0)` and `(1,ε)`) whose projection
/// is cut off at caps from 64 to 1000 with a positive violation: multipliers
/// rising, violation not yet zero, and still `NotConverged`.
#[test]
fn a_feasible_wedge_cut_off_early_sets_no_evidence() {
    let eps = 0.001;
    for sweeps in [64, 100, 300, 1000] {
        let problem = projection_program([1.0, 0.0, 1.0, eps], [1.0, 1.0 + eps], [3.0, 1.0 + eps]);
        let mut x = FixedVector::from_array([0.0, 0.0]);
        let mut ws = workspace_2x2();
        let report = solve_constrained_projected_first_order(
            &problem,
            1.0,
            &mut x,
            &mut ws,
            &config_2x2(1e-10, sweeps),
        )
        .unwrap();
        assert!(report.projection_cap_hits() > 0, "cap {sweeps}");
        assert_eq!(report.status(), SolveStatus::NotConverged, "cap {sweeps}");
        assert!(!report.infeasibility_evidence(), "cap {sweeps}");
    }
}

// ---------------------------------------------------------------------------
// RFC 034 Amendment 1: the decision logic in isolation, at each condition's
// boundary. These are unit tests of the pure functions the kernels call, so a
// mutation of any single condition is caught here whatever the geometry.
// ---------------------------------------------------------------------------

mod amendment_1 {
    use super::super::{
        Projection, Snapshots, SolveReport, has_infeasibility_evidence, infeasibility_evidence_of,
        stationary_report,
    };

    fn snap(
        mid_multiplier: f64,
        final_multiplier: f64,
        mid_violation: f64,
        final_violation: f64,
    ) -> Snapshots<f64> {
        Snapshots {
            midpoint_multiplier: mid_multiplier,
            midpoint_violation: mid_violation,
            final_multiplier,
            final_violation,
        }
    }

    #[test]
    fn the_cap_must_be_at_least_sixty_four_sweeps() {
        let diverging = snap(10.0, 20.0, 1.0, 1.0);
        assert!(!has_infeasibility_evidence(63, diverging));
        assert!(has_infeasibility_evidence(64, diverging));
    }

    /// The factor is 1.9, not the superseded 1.5 and not 2: a final multiplier of
    /// 1.89 times the midpoint is not divergence, 1.9 times is, and exactly 2 is.
    #[test]
    fn the_multiplier_factor_is_one_point_nine() {
        assert!(!has_infeasibility_evidence(
            100,
            snap(100.0, 189.0, 1.0, 1.0)
        ));
        assert!(!has_infeasibility_evidence(
            100,
            snap(100.0, 150.0, 1.0, 1.0)
        ));
        assert!(has_infeasibility_evidence(
            100,
            snap(100.0, 190.0, 1.0, 1.0)
        ));
        assert!(has_infeasibility_evidence(
            100,
            snap(100.0, 200.0, 1.0, 1.0)
        ));
    }

    /// The violation must not be shrinking: 0.99 times the midpoint violation or
    /// more passes, 0.98 does not, and a growing violation passes.
    #[test]
    fn the_violation_must_not_be_shrinking() {
        assert!(has_infeasibility_evidence(100, snap(10.0, 20.0, 1.0, 0.99)));
        assert!(!has_infeasibility_evidence(
            100,
            snap(10.0, 20.0, 1.0, 0.98)
        ));
        assert!(has_infeasibility_evidence(100, snap(10.0, 20.0, 1.0, 1.5)));
    }

    /// Multipliers identically zero (no row ever active): under the old
    /// cross-multiplied form `0 ≥ 1.9 × 0` held, so this read as "evidence" at
    /// the condition level and relied on the outer `!feasible` gate (tested
    /// generically in `the_field_needs_every_condition`, elsewhere in this
    /// module) to rescue a feasible problem from the field. The division form
    /// (RFC 043 Amendment 2) needs no rescue for this case: `final/midpoint` is `0/0`, a
    /// `NumericalDomain` error from `checked_div`, and an `Err` yields `false`
    /// directly — no multipliers means no divergence evidence, not "evidence
    /// pending a feasibility check".
    #[test]
    fn zero_multipliers_report_no_evidence_via_the_zero_denominator_guard() {
        assert!(!has_infeasibility_evidence(100, snap(0.0, 0.0, 0.0, 0.0)));
    }

    #[test]
    fn the_field_needs_every_condition() {
        let p = |capped, infeasibility_evidence| Projection {
            capped,
            infeasibility_evidence,
        };
        // the projection did not cap: no field, however the multipliers looked
        assert!(!infeasibility_evidence_of(false, p(false, true)));
        // capped, no divergence evidence: no field
        assert!(!infeasibility_evidence_of(false, p(true, false)));
        // feasible: no field
        assert!(!infeasibility_evidence_of(true, p(true, true)));
        // infeasible, capped, evidence: the field
        assert!(infeasibility_evidence_of(false, p(true, true)));
    }

    /// The status never depends on the evidence and is never `Infeasible` (there is
    /// no such status): feasible and exact converges, everything else at a stationary
    /// step is `NotConverged` with `NoProgress`.
    #[test]
    fn the_status_at_a_stationary_step_does_not_depend_on_the_evidence() {
        let converged = SolveReport::converged_early(5);
        let stalled = SolveReport::not_converged_stalled(5);
        let p = |capped, infeasibility_evidence| Projection {
            capped,
            infeasibility_evidence,
        };
        assert_eq!(
            stationary_report(true, p(false, false), 5, converged),
            converged
        );
        assert_eq!(
            stationary_report(true, p(true, true), 5, converged),
            stalled
        );
        assert_eq!(
            stationary_report(false, p(true, true), 5, converged),
            stalled
        );
        assert_eq!(
            stationary_report(false, p(true, false), 5, converged),
            stalled
        );
        assert_eq!(
            stationary_report(false, p(false, false), 5, converged),
            stalled
        );
    }
}

// ---------------------------------------------------------------------------
// RFC 032: a step at or above 2/L is rejected; the band [2/U, 2/L) is not.
//
// Q = [[4, 1], [1, 3]]: L = 4 (largest diagonal), U = 5 (largest absolute row
// sum), λ_max = (7 + √5)/2 = 4.618. So a step below 2/U = 0.4 provably
// converges, a step at or above 2/L = 0.5 provably diverges, and the band
// [0.4, 0.5) is indeterminate — it contains steps that converge (0.42) and steps
// that do not (0.45 > 2/λ_max = 0.433).
// ---------------------------------------------------------------------------

fn band_qp(q: [f64; 4]) -> Qp2x1 {
    Qp2x1 {
        q: FixedMatrix::from_row_major_array(q),
        c: FixedVector::from_array([-1.0, -1.0]),
        lo: FixedVector::from_array([-10.0, -10.0]),
        hi: FixedVector::from_array([10.0, 10.0]),
        a: FixedMatrix::from_row_major_array([1.0, 0.0]),
        b: FixedVector::from_array([1e9]),
    }
}

fn solve_with_step(
    problem: &Qp2x1,
    step: f64,
    max_iterations: u32,
) -> Result<ConstrainedSolveReport<f64>, SolverError> {
    let mut x = FixedVector::from_array([0.0, 0.0]);
    let mut ws = workspace_2x1();
    solve_constrained_projected_first_order(
        problem,
        step,
        &mut x,
        &mut ws,
        &box_only_config(max_iterations, 1e-10),
    )
}

const BAND: [f64; 4] = [4.0, 1.0, 1.0, 3.0];

#[test]
fn a_step_at_exactly_two_over_l_is_rejected() {
    let problem = band_qp(BAND);
    // 2/L = 2/4 = 0.5 exactly.
    assert_eq!(
        solve_with_step(&problem, 0.5, 100).map(|_| ()),
        Err(SolverError::InvalidInput(InputFault::new(
            Input::Step,
            Fault::StepTooLarge
        )))
    );
    assert_eq!(
        solve_with_step(&problem, 0.75, 100).map(|_| ()),
        Err(SolverError::InvalidInput(InputFault::new(
            Input::Step,
            Fault::StepTooLarge
        )))
    );
}

#[test]
fn a_step_just_below_two_over_u_is_accepted_and_converges() {
    let problem = band_qp(BAND);
    // 2/U = 0.4.
    let report = solve_with_step(&problem, 0.399, 5000).unwrap();
    assert_eq!(report.status(), SolveStatus::Converged);
    assert_eq!(report.max_constraint_violation(), 0.0);
}

/// The regression guard against over-rejection: the indeterminate band is
/// accepted. A rule that rejected everything outside `(0, 2/U)` would refuse the
/// usable step 0.42 below and is wrong.
#[test]
fn the_indeterminate_band_is_accepted_without_a_claim() {
    let problem = band_qp(BAND);
    // Inside the band and convergent (0.42 < 2/λ_max = 0.433): accepted and solved.
    let usable = solve_with_step(&problem, 0.42, 5000).unwrap();
    assert_eq!(usable.status(), SolveStatus::Converged);
    // Inside the band and divergent (0.45 > 0.433): accepted, no claim made. It
    // does not converge, but it is not rejected by validation.
    let unusable = solve_with_step(&problem, 0.45, 200).unwrap();
    assert_eq!(unusable.status(), SolveStatus::NotConverged);
}

#[test]
fn the_suggested_step_is_accepted_and_converges() {
    let problem = band_qp(BAND);
    let step = problem.suggested_step_scale().unwrap();
    assert_eq!(step, 0.2);
    let report = solve_with_step(&problem, step, 5000).unwrap();
    assert_eq!(report.status(), SolveStatus::Converged);
}

/// `L = 0` (no curvature) has no `2/L`: the rule never fires.
#[test]
fn a_zero_q_is_never_rejected_by_the_step_rule() {
    let mut problem = band_qp([0.0; 4]);
    problem.c = FixedVector::from_array([0.0, 0.0]);
    let report = solve_with_step(&problem, 1e6, 100).unwrap();
    assert_eq!(report.status(), SolveStatus::Converged);
}

// ---------------------------------------------------------------------------
// m >= 2 (RFC 027 Amendment 3, §0.3; review 054). With M = 1 a single Hildreth
// pass is exact and the two-set/one-pass defect cannot appear, which is why
// every test above passed against it. These use M = 2.
// ---------------------------------------------------------------------------

struct Qp2x2 {
    q: FixedMatrix<f64, 2, 2, 4>,
    c: FixedVector<f64, 2>,
    lo: FixedVector<f64, 2>,
    hi: FixedVector<f64, 2>,
    a: FixedMatrix<f64, 2, 2, 4>,
    b: FixedVector<f64, 2>,
}

impl QuadraticObjective<f64> for Qp2x2 {
    type Hessian = FixedMatrix<f64, 2, 2, 4>;
    type Linear = FixedVector<f64, 2>;
    fn hessian(&self) -> &Self::Hessian {
        &self.q
    }
    fn linear_term(&self) -> &Self::Linear {
        &self.c
    }
}
impl BoxBounds<f64> for Qp2x2 {
    type Bound = FixedVector<f64, 2>;
    fn lower_bounds(&self) -> &Self::Bound {
        &self.lo
    }
    fn upper_bounds(&self) -> &Self::Bound {
        &self.hi
    }
}
impl LinearInequalities<f64> for Qp2x2 {
    type Constraints = FixedMatrix<f64, 2, 2, 4>;
    type Rhs = FixedVector<f64, 2>;
    fn constraint_matrix(&self) -> &Self::Constraints {
        &self.a
    }
    fn constraint_rhs(&self) -> &Self::Rhs {
        &self.b
    }
}

/// `min ½‖x − t‖²` (`Q = I`, `c = −t`) over `[−10,10]²` and `Ax ≤ b`.
fn projection_program(a: [f64; 4], b: [f64; 2], t: [f64; 2]) -> Qp2x2 {
    Qp2x2 {
        q: identity_2x2(),
        c: FixedVector::from_array([-t[0], -t[1]]),
        lo: FixedVector::from_array([-10.0, -10.0]),
        hi: FixedVector::from_array([10.0, 10.0]),
        a: FixedMatrix::from_row_major_array(a),
        b: FixedVector::from_array(b),
    }
}

fn workspace_2x2() -> ConstrainedProjectedWorkspace<f64, 2, 2> {
    ConstrainedProjectedWorkspace::new(
        FixedVector::from_array([0.0, 0.0]),
        FixedVector::from_array([0.0, 0.0]),
        FixedVector::from_array([0.0, 0.0]),
        FixedVector::from_array([0.0, 0.0]),
        FixedVector::from_array([0.0, 0.0]),
    )
}

fn config_2x2(projection_tolerance: f64, sweeps: u32) -> ConstrainedSolveConfig<f64> {
    ConstrainedSolveConfig {
        max_iterations: 5000,
        tolerance: 1e-12,
        timing_mode: TimingMode::EarlyExitAllowed,
        projection_max_sweeps: sweeps,
        projection_tolerance,
    }
}

/// The review-054 regression case, exact `A`, `b`, `t` and expected value. The
/// defective two-set kernel returned `(5.345268, −0.168013)`, `Converged`,
/// `projection_cap_hits 0`, violation `7.170922`.
#[test]
fn review_054_regression_two_constraints_converge_to_the_exact_projection() {
    let problem = projection_program(
        [1.6, -1.3082, -0.0457, 0.9197],
        [1.6013, -0.3988],
        [5.3481, 4.7872],
    );
    let mut x = FixedVector::from_array([0.0_f64, 0.0]);
    let mut ws = workspace_2x2();
    let report = solve_constrained_projected_first_order(
        &problem,
        1.0,
        &mut x,
        &mut ws,
        &config_2x2(1e-14, 5000),
    )
    .expect("solve succeeds");

    assert_eq!(report.status(), SolveStatus::Converged);
    assert_eq!(report.projection_cap_hits(), 0);
    assert!(report.max_constraint_violation() <= 1e-14);
    assert!(
        (x.as_slice()[0] - 0.673643).abs() < 1e-6 && (x.as_slice()[1] + 0.400146).abs() < 1e-6,
        "x = {:?}",
        x.as_slice()
    );
}

/// Two constraints active at the optimum (a vertex). `min ½‖x − (3,1)‖²`
/// subject to `x₀ + x₁ ≤ 1.5` and `x₀ − x₁ ≤ 0.5`. Both active gives
/// `x₀ + x₁ = 1.5`, `x₀ − x₁ = 0.5`, i.e. `x = (1, 0.5)`. KKT: `∇f = x − t =
/// (−2, −0.5)`, and `∇f + λ₁(1,1) + λ₂(1,−1) = 0` gives `λ₁ + λ₂ = 2`,
/// `λ₁ − λ₂ = 0.5`, so `λ = (1.25, 0.75)`, both `≥ 0` with both constraints
/// active, so this is the optimum. The box never binds.
#[test]
fn a_vertex_with_two_active_constraints_is_found_exactly() {
    let problem = projection_program([1.0, 1.0, 1.0, -1.0], [1.5, 0.5], [3.0, 1.0]);
    let mut x = FixedVector::from_array([0.0_f64, 0.0]);
    let mut ws = workspace_2x2();
    let report = solve_constrained_projected_first_order(
        &problem,
        1.0,
        &mut x,
        &mut ws,
        &config_2x2(1e-13, 5000),
    )
    .expect("solve succeeds");

    assert_eq!(report.status(), SolveStatus::Converged);
    assert_eq!(report.projection_cap_hits(), 0);
    assert!(report.max_constraint_violation() <= 1e-13);
    assert!((x.as_slice()[0] - 1.0).abs() < 1e-9, "{:?}", x.as_slice());
    assert!((x.as_slice()[1] - 0.5).abs() < 1e-9, "{:?}", x.as_slice());
}

/// A constraint active early and inactive at the optimum. `min ½‖x‖²`
/// (`Q = I`, `c = 0`, optimum the origin) from `x₀ = (1, 1)` with a small
/// `step_scale = 0.3`, subject to `x₀ + x₁ ≤ 0.2` and `x₀ − x₁ ≤ 5`. The first
/// candidate `(0.7, 0.7)` violates the first row, so it is active and projects
/// to `(0.1, 0.1)`; later candidates `0.7·x` satisfy it, so it goes inactive
/// and the iterate descends to the origin, where `0 ≤ 0.2` strictly. KKT at
/// the origin: `∇f = 0`, all multipliers zero, both rows slack. The second row
/// never binds.
#[test]
fn a_constraint_active_early_and_inactive_at_the_optimum() {
    let problem = Qp2x2 {
        q: identity_2x2(),
        c: FixedVector::from_array([0.0, 0.0]),
        lo: FixedVector::from_array([-10.0, -10.0]),
        hi: FixedVector::from_array([10.0, 10.0]),
        a: FixedMatrix::from_row_major_array([1.0, 1.0, 1.0, -1.0]),
        b: FixedVector::from_array([0.2, 5.0]),
    };
    let mut x = FixedVector::from_array([1.0_f64, 1.0]);
    let mut ws = workspace_2x2();
    let report = solve_constrained_projected_first_order(
        &problem,
        0.3,
        &mut x,
        &mut ws,
        &config_2x2(1e-13, 5000),
    )
    .expect("solve succeeds");

    assert_eq!(report.status(), SolveStatus::Converged);
    assert!(report.max_constraint_violation() <= 1e-13);
    assert!(
        x.as_slice()[0].abs() < 1e-9 && x.as_slice()[1].abs() < 1e-9,
        "{:?}",
        x.as_slice()
    );
}

/// Randomized differential test against an exact reference (review-054 method:
/// M = 1 tests hide formulation errors). For `n = m = 2`, `Q = I`, the exact
/// solution is the Euclidean projection of `t` onto `{Ax ≤ b} ∩ box`, found
/// here by enumerating active sets (none, each single constraint, each pair)
/// and keeping the feasible KKT point with non-negative multipliers. Instances
/// are built feasible by construction (`b = A·x_feas + slack`). The defective
/// kernel returned a wrong projection on ~20% of instances like these.
#[test]
fn random_feasible_two_constraint_polytopes_match_the_exact_projection() {
    // Deterministic LCG; no dependency.
    let mut state: u64 = 0x9E37_79B9_7F4A_7C15;
    let mut next = move || {
        state = state
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        ((state >> 11) as f64) / ((1u64 << 53) as f64)
    };

    let mut checked = 0;
    for _ in 0..300 {
        let a = [
            next() * 4.0 - 2.0,
            next() * 4.0 - 2.0,
            next() * 4.0 - 2.0,
            next() * 4.0 - 2.0,
        ];
        let n0 = (a[0] * a[0] + a[1] * a[1]).sqrt();
        let n1 = (a[2] * a[2] + a[3] * a[3]).sqrt();
        if n0 < 0.3 || n1 < 0.3 {
            continue;
        }
        let feas = [next() * 4.0 - 2.0, next() * 4.0 - 2.0];
        let b = [
            a[0] * feas[0] + a[1] * feas[1] + next() * 0.5,
            a[2] * feas[0] + a[3] * feas[1] + next() * 0.5,
        ];
        let t = [next() * 12.0 - 6.0, next() * 12.0 - 6.0];

        let expected = exact_projection(a, b, t);

        let problem = projection_program(a, b, t);
        let mut x = FixedVector::from_array([0.0_f64, 0.0]);
        let mut ws = workspace_2x2();
        let report = solve_constrained_projected_first_order(
            &problem,
            1.0,
            &mut x,
            &mut ws,
            &config_2x2(1e-13, 200_000),
        )
        .expect("solve succeeds");

        assert_eq!(report.projection_cap_hits(), 0, "a={a:?} b={b:?} t={t:?}");
        assert!(
            report.max_constraint_violation() <= 1e-12,
            "violates its own constraints: a={a:?} b={b:?} t={t:?}"
        );
        assert!(
            (x.as_slice()[0] - expected[0]).abs() < 1e-6
                && (x.as_slice()[1] - expected[1]).abs() < 1e-6,
            "a={a:?} b={b:?} t={t:?}: got {:?}, expected {expected:?}",
            x.as_slice()
        );
        checked += 1;
    }
    assert!(checked > 200, "too few usable instances: {checked}");
}

/// Exact Euclidean projection of `t` onto `{Ax ≤ b} ∩ [−10,10]²` for `2×2 A`,
/// by active-set enumeration over the 2 rows and the 4 box faces.
fn exact_projection(a: [f64; 4], b: [f64; 2], t: [f64; 2]) -> [f64; 2] {
    // Constraints g·x ≤ h.
    let g: [([f64; 2], f64); 6] = [
        ([a[0], a[1]], b[0]),
        ([a[2], a[3]], b[1]),
        ([1.0, 0.0], 10.0),
        ([-1.0, 0.0], 10.0),
        ([0.0, 1.0], 10.0),
        ([0.0, -1.0], 10.0),
    ];
    let feasible = |x: [f64; 2]| g.iter().all(|(n, h)| n[0] * x[0] + n[1] * x[1] <= h + 1e-9);

    if feasible(t) {
        return t;
    }
    for &(n, h) in &g {
        // Single active constraint: project onto its hyperplane.
        let nn = n[0] * n[0] + n[1] * n[1];
        let lam = (n[0] * t[0] + n[1] * t[1] - h) / nn;
        let x = [t[0] - lam * n[0], t[1] - lam * n[1]];
        if lam >= 0.0 && feasible(x) {
            return x;
        }
    }
    for i in 0..6 {
        for j in (i + 1)..6 {
            let (n1, h1) = g[i];
            let (n2, h2) = g[j];
            let det = n1[0] * n2[1] - n1[1] * n2[0];
            if det.abs() < 1e-12 {
                continue;
            }
            // Vertex: both active.
            let x = [
                (h1 * n2[1] - h2 * n1[1]) / det,
                (n1[0] * h2 - n2[0] * h1) / det,
            ];
            // Multipliers: t − x = λ1 n1 + λ2 n2.
            let d = [t[0] - x[0], t[1] - x[1]];
            let l1 = (d[0] * n2[1] - d[1] * n2[0]) / det;
            let l2 = (n1[0] * d[1] - n1[1] * d[0]) / det;
            if l1 >= -1e-12 && l2 >= -1e-12 && feasible(x) {
                return x;
            }
        }
    }
    unreachable!("a feasible instance always has an exact projection");
}
