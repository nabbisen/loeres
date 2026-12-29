//! The price of a row is its projection multiplier in the objective's units
//! (RFC 081 §3). Tested on the projection itself: the refinement would repair
//! a wrong scale, and hide it from a solve.

use loeres::{ConstrainedConfig, SolverError, Step};
use loeres_backend_static::array::{FixedMatrix, FixedVector};

use super::super::dykstra_project;
use super::{Qp2x1, workspace_2x1};
use crate::solve::stopping::{Judge, Rows};

/// `min −2x₀ − x₁` with `x₀ + x₁ ≤ 1.5` over `[0, 1]²` is solved at `(1, ½)`,
/// where the row's price is 1: it cancels the slope of `x₁`, the variable
/// inside its bounds.
#[test]
fn at_a_solved_linear_program_the_price_cancels_the_free_slope() -> Result<(), SolverError> {
    let problem = Qp2x1 {
        q: FixedMatrix::from_row_major_array([0.0; 4]),
        c: FixedVector::from_array([-2.0, -1.0]),
        lo: FixedVector::from_array([0.0, 0.0]),
        hi: FixedVector::from_array([1.0, 1.0]),
        a: FixedMatrix::from_row_major_array([1.0, 1.0]),
        b: FixedVector::from_array([1.5]),
    };
    let gradient = [-2.0, -1.0];
    for step in [0.25, 1.0, 8.0] {
        // One step from the solution, then the projection back.
        let mut x = FixedVector::from_array([1.0 + 2.0 * step, 0.5 + step]);
        let mut workspace = workspace_2x1();
        workspace.row_norms_sq = FixedVector::from_array([2.0]);
        let config = ConstrainedConfig::new(Step::Uniform(step), 1e-12, 1e-12);
        dykstra_project(&problem, &mut x, &mut workspace, &config, false)?;

        let judge = Judge {
            objective: &problem,
            x: x.as_slice(),
            gradient: &gradient,
            lower: &[0.0, 0.0],
            upper: &[1.0, 1.0],
            tolerance: 1e-9,
            projection_tolerance: 1e-9,
            stopped: false,
            every: false,
        };
        let mut rows = Rows {
            a: &problem.a,
            b: &[1.5],
            prices: workspace.multipliers.as_mut_slice(),
            slacks: workspace.slacks.as_mut_slice(),
        };
        judge.price_rows(&mut rows, step)?;
        let price = rows.prices[0];
        assert!((price - 1.0).abs() < 1e-9, "step {step}: price {price}");
    }
    Ok(())
}
