//! A row has one price for every variable, and only while it is at its limit
//! for each (RFC 081 §0.6).

use super::*;
use crate::solve::solve_constrained;

/// `min −x₀ − 0.2x₁` with `x₀ + 0.3x₁ ≤ 0.65005` and `0.1x₀ + x₁ ≤ 0.55` over
/// `[−1, 2]²`, whose minimum is `(0.95, −1)`.
struct TwoRows {
    q: FixedMatrix<f64, 2, 2, 4>,
    c: FixedVector<f64, 2>,
    lo: FixedVector<f64, 2>,
    hi: FixedVector<f64, 2>,
    a: FixedMatrix<f64, 2, 2, 4>,
    b: FixedVector<f64, 2>,
}

impl QuadraticObjective for TwoRows {
    type Hessian = FixedMatrix<f64, 2, 2, 4>;
    fn hessian(&self) -> &Self::Hessian {
        &self.q
    }
    fn linear_term(&self) -> &[f64] {
        self.c.as_slice()
    }
}
impl BoxBounds for TwoRows {
    type Inequalities = loeres::HasInequalities;
    fn lower_bounds(&self) -> &[f64] {
        self.lo.as_slice()
    }
    fn upper_bounds(&self) -> &[f64] {
        self.hi.as_slice()
    }
}
impl LinearInequalities for TwoRows {
    type Constraints = FixedMatrix<f64, 2, 2, 4>;
    fn constraint_matrix(&self) -> &Self::Constraints {
        &self.a
    }
    fn constraint_rhs(&self) -> &[f64] {
        self.b.as_slice()
    }
}

/// At `(0.5, 0.5)` with a step of `1e-6`, the first row is within reach of
/// `x₀`, whose coefficient is `1`, and not of `x₁`, whose is `0.3`. A price
/// counted for one and not the other balances both variables, and no prices do.
#[test]
fn a_row_not_at_its_limit_for_every_variable_has_no_price() -> Result<(), SolverError> {
    let problem = TwoRows {
        q: FixedMatrix::from_row_major_array([0.0; 4]),
        c: FixedVector::from_array([-1.0, -0.2]),
        lo: FixedVector::from_array([-1.0, -1.0]),
        hi: FixedVector::from_array([2.0, 2.0]),
        a: FixedMatrix::from_row_major_array([1.0, 0.3, 0.1, 1.0]),
        b: FixedVector::from_array([0.65005, 0.55]),
    };
    let mut x = FixedVector::from_array([0.5, 0.5]);
    let mut config = ConstrainedConfig::new(Step::Uniform(1e-6), 1e-4, 1e-10);
    config.max_iterations = 200;
    let report = solve_constrained(
        &problem,
        &mut x,
        &mut ConstrainedWorkspace::<f64, 2, 2>::filled(0.0),
        &config,
        TimingMode::EarlyExitAllowed,
    )?;
    assert_ne!(
        report.status(),
        SolveStatus::Converged,
        "{:?}",
        x.as_slice()
    );
    Ok(())
}
