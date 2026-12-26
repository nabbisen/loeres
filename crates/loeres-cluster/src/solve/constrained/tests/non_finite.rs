//! RFC 077 Amendment 1: a sum that is not finite is never read as satisfied.
//!
//! Four variables, `Q = 0` and `c = 0`, so the candidate is the initial guess,
//! in a box of `±1.6e308`.

use super::super::{
    ClusterConstrainedWorkspace, ConstrainedProjectedConfig,
    solve_constrained_projected_first_order_dyn,
};
use super::{Dense, dv, scan};
use loeres::{Fault, Input, InputFault, SolveStatus, SolverError, VectorAccess};
use loeres_backend_std::DenseMatrix;

/// `x₀+x₁+x₂+x₃ ≤ 0`. Its true value here is `+1e308`; the sum reaches `-inf` at
/// the second term and stays there.
const HIDDEN: ([f64; 4], f64) = ([1.0, 1.0, 1.0, 1.0], 0.0);
const HIDDEN_X: [f64; 4] = [-1.0e308, -1.0e308, 1.5e308, 1.5e308];

/// `x₀ ≤ 1e308` at `x₀ = -1e308`: the sum is finite and the residual is not.
const FAR: ([f64; 4], f64) = ([1.0, 0.0, 0.0, 0.0], 1.0e308);
const FAR_X: [f64; 4] = [-1.0e308, 0.0, 0.0, 0.0];

/// The first row holds at the start. The other four then move `x` to
/// `(-1, -1, 1.5, 1.5)·1e308`, where only the violation reads it again.
const MOVED_A: [f64; 20] = [
    1.0, 1.0, 1.0, 1.0, //
    1.0, 0.0, 0.0, 0.0, //
    0.0, 1.0, 0.0, 0.0, //
    0.0, 0.0, -1.0, 0.0, //
    0.0, 0.0, 0.0, -1.0,
];
const MOVED_B: [f64; 5] = [0.0, -1.0e308, -1.0e308, -1.5e308, -1.5e308];
const MOVED_X: [f64; 4] = [-0.4e308, -0.4e308, 0.4e308, 0.4e308];

/// The status or the error, and `x` afterwards. `limits` are the outer
/// iterations and the projection sweeps.
fn solve(
    a: &[f64],
    b: &[f64],
    x0: &[f64; 4],
    limits: (u32, u32),
) -> (Result<SolveStatus, SolverError>, Vec<f64>) {
    let q = DenseMatrix::from_row_major_vec(4, 4, vec![0.0; 16]);
    let a = DenseMatrix::from_row_major_vec(b.len(), 4, a.to_vec());
    let (Ok(q), Ok(a)) = (q, a) else {
        return (
            Err(SolverError::InvalidDimension(InputFault::new(
                Input::Matrix,
                Fault::Rejected,
            ))),
            Vec::new(),
        );
    };
    let problem = Dense {
        q,
        c: dv(&[0.0; 4]),
        lo: dv(&[-1.6e308; 4]),
        hi: dv(&[1.6e308; 4]),
        a,
        b: dv(b),
    };
    let config = ConstrainedProjectedConfig {
        max_iterations: limits.0,
        tolerance: 1e-10,
        projection_max_sweeps: limits.1,
        projection_tolerance: 1e-10,
    };
    let mut x = dv(x0);
    let result = ClusterConstrainedWorkspace::new(4, b.len()).and_then(|mut workspace| {
        solve_constrained_projected_first_order_dyn(
            &problem,
            1.0,
            &mut x,
            &mut workspace,
            &config,
            &scan(),
        )
    });
    let after = (0..4).filter_map(|j| x.get(j).ok()).collect();
    (result.map(|record| record.report.status()), after)
}

/// Refused before the residual is formed, as it was before Amendment 1.
#[test]
fn a_partial_sum_that_overflows_is_not_read_as_satisfied() {
    let (result, x) = solve(&HIDDEN.0, &[HIDDEN.1], &HIDDEN_X, (4, 100));
    assert_eq!(
        (result, x),
        (Err(SolverError::NumericalDomain), HIDDEN_X.to_vec())
    );
}

#[test]
fn a_residual_that_is_not_finite_takes_no_zero_multiplier() {
    let (result, x) = solve(&FAR.0, &[FAR.1], &FAR_X, (4, 100));
    assert_eq!((result, x), (Err(SolverError::Overflow), FAR_X.to_vec()));
}

/// One sweep of one outer iteration, so that no later residual meets the same
/// sum first.
#[test]
fn a_violation_that_is_not_finite_is_refused() {
    let (result, x) = solve(&MOVED_A, &MOVED_B, &MOVED_X, (1, 1));
    assert_eq!(
        (result, x),
        (Err(SolverError::NumericalDomain), MOVED_X.to_vec())
    );
}
