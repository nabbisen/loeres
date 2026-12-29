//! RFC 081 §7: a device refuses a negative diagonal entry of `Q` and checks no
//! more. Symmetry and semidefiniteness are the caller's promise there.

use crate::config::TimingMode;
use crate::solve::{BoxWorkspace, ConstrainedWorkspace, solve_box, solve_constrained};
use loeres::{
    BoxBounds, BoxConfig, ConstrainedConfig, HasInequalities, LinearInequalities,
    QuadraticObjective, Step,
};
use loeres::{Fault, Input, InputFault, SolverError};
use loeres_backend_static::array::{FixedMatrix, FixedVector};

/// `½ xᵀQx` over `[0, 1]²`, with the one row `x₀ + x₁ <= 1`.
struct Program {
    q: FixedMatrix<f64, 2, 2, 4>,
    c: [f64; 2],
    a: FixedMatrix<f64, 1, 2, 2>,
}

impl QuadraticObjective for Program {
    type Hessian = FixedMatrix<f64, 2, 2, 4>;
    fn hessian(&self) -> &Self::Hessian {
        &self.q
    }
    fn linear_term(&self) -> &[f64] {
        &self.c
    }
}

impl BoxBounds for Program {
    type Inequalities = HasInequalities;
    fn lower_bounds(&self) -> &[f64] {
        &[0.0, 0.0]
    }
    fn upper_bounds(&self) -> &[f64] {
        &[1.0, 1.0]
    }
}

impl LinearInequalities for Program {
    type Constraints = FixedMatrix<f64, 1, 2, 2>;
    fn constraint_matrix(&self) -> &Self::Constraints {
        &self.a
    }
    fn constraint_rhs(&self) -> &[f64] {
        &[1.0]
    }
}

/// The same `Q` and `c` in a box alone.
struct Boxed(Program);

impl QuadraticObjective for Boxed {
    type Hessian = FixedMatrix<f64, 2, 2, 4>;
    fn hessian(&self) -> &Self::Hessian {
        &self.0.q
    }
    fn linear_term(&self) -> &[f64] {
        &self.0.c
    }
}

impl BoxBounds for Boxed {
    type Inequalities = loeres::NoInequalities;
    fn lower_bounds(&self) -> &[f64] {
        &[0.0, 0.0]
    }
    fn upper_bounds(&self) -> &[f64] {
        &[1.0, 1.0]
    }
}

fn program(q: [f64; 4], c: [f64; 2]) -> Program {
    Program {
        q: FixedMatrix::from_row_major_array(q),
        c,
        a: FixedMatrix::from_row_major_array([1.0, 1.0]),
    }
}

fn boxed(q: [f64; 4], c: [f64; 2]) -> Result<(), SolverError> {
    let mut x = FixedVector::from_array([0.0, 0.0]);
    let mut workspace = BoxWorkspace::<f64, 2>::filled(0.0);
    let config = BoxConfig::new(Step::Uniform(0.25), 1e-9);
    let problem = Boxed(program(q, c));
    let timing = TimingMode::EarlyExitAllowed;
    solve_box(&problem, &mut x, &mut workspace, &config, timing).map(|_| ())
}

fn constrained(q: [f64; 4], c: [f64; 2]) -> Result<(), SolverError> {
    let mut x = FixedVector::from_array([0.0, 0.0]);
    let mut workspace = ConstrainedWorkspace::<f64, 2, 1>::filled(0.0);
    let config = ConstrainedConfig::new(Step::Uniform(0.25), 1e-9, 1e-9);
    let problem = program(q, c);
    let timing = TimingMode::EarlyExitAllowed;
    solve_constrained(&problem, &mut x, &mut workspace, &config, timing).map(|_| ())
}

#[test]
fn a_concave_objective_is_refused_before_the_first_step() {
    let q = [1.0, 0.0, 0.0, -1.0];
    let fault = InputFault::new(Input::Hessian, Fault::Negative).at_entry(1, 1);
    let refused = Err(SolverError::InvalidInput(fault));
    assert_eq!(boxed(q, [0.0, 0.0]), refused);
    assert_eq!(constrained(q, [0.0, 0.0]), refused);
}

#[test]
fn symmetry_and_semidefiniteness_are_the_callers_promise_on_a_device() {
    for q in [
        [1.0, 1.0, 0.0, 1.0], // not symmetric
        [1.0, 2.0, 2.0, 1.0], // indefinite
    ] {
        assert_eq!(boxed(q, [0.0, 0.0]), Ok(()), "{q:?}");
        assert_eq!(constrained(q, [0.0, 0.0]), Ok(()), "{q:?}");
    }
}

#[test]
fn a_box_solve_reads_c_and_q_before_its_first_step() {
    let q = [1.0, 0.0, 0.0, 1.0];
    let nan = f64::NAN;
    assert!(matches!(
        boxed(q, [0.0, nan]),
        Err(SolverError::NonFiniteInput(_))
    ));
    assert!(matches!(
        boxed([1.0, nan, 0.0, 1.0], [0.0, 0.0]),
        Err(SolverError::NonFiniteInput(_))
    ));
}
