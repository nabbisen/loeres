//! A row has one price for every variable, and only while it is at its limit
//! for each (RFC 081 §0.6).

use loeres::{ConstrainedConfig, SolveStatus, SolverError, Step};
use loeres_backend_std::DenseMatrix;

use super::super::{ConstrainedWorkspace, solve_constrained};
use super::{Qp, dv, scan};

/// `min −x₀ − 0.2x₁` with `x₀ + 0.3x₁ ≤ 0.65005` and `0.1x₀ + x₁ ≤ 0.55` over
/// `[−1, 2]²`, whose minimum is `(0.95, −1)`. At `(0.5, 0.5)` with a step of
/// `1e-6`, the first row is within reach of `x₀`, whose coefficient is `1`, and
/// not of `x₁`, whose is `0.3`. A price counted for one and not the other
/// balances both variables, and no prices do.
#[test]
fn a_row_not_at_its_limit_for_every_variable_has_no_price() -> Result<(), SolverError> {
    let problem = Qp {
        q: DenseMatrix::from_row_major_vec(2, 2, vec![0.0; 4]).unwrap(),
        c: dv(&[-1.0, -0.2]),
        lo: dv(&[-1.0, -1.0]),
        hi: dv(&[2.0, 2.0]),
        a: DenseMatrix::from_row_major_vec(2, 2, vec![1.0, 0.3, 0.1, 1.0]).unwrap(),
        b: dv(&[0.65005, 0.55]),
    };
    let mut x = dv(&[0.5, 0.5]);
    let mut config = ConstrainedConfig::new(Step::Uniform(1e-6), 1e-4, 1e-10);
    config.max_iterations = 200;
    let mut workspace = ConstrainedWorkspace::new(2, 2)?;
    let record = solve_constrained(&problem, &mut x, &mut workspace, &config, &scan())?;
    let status = record.report().status();
    assert_ne!(status, SolveStatus::Converged, "{:?}", x.as_slice());
    Ok(())
}
