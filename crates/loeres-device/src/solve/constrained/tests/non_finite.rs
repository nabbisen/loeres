//! RFC 077 Amendment 1: a sum that is not finite is never read as satisfied.
//!
//! Four variables, `Q = 0` and `c = 0`, so the candidate is the initial guess,
//! in a box of `±1.6e308`.

use super::super::{
    ConstrainedProjectedWorkspace, ConstrainedSolveConfig, solve_constrained_projected_first_order,
};
use crate::config::TimingMode;
use loeres::{BoxBounds, LinearInequalities, QuadraticObjective, SolveStatus, SolverError};
use loeres_backend_static::array::{FixedMatrix, FixedVector};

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

struct Rows<const M: usize, const MN: usize> {
    q: FixedMatrix<f64, 4, 4, 16>,
    c: FixedVector<f64, 4>,
    lo: FixedVector<f64, 4>,
    hi: FixedVector<f64, 4>,
    a: FixedMatrix<f64, M, 4, MN>,
    b: FixedVector<f64, M>,
}

impl<const M: usize, const MN: usize> QuadraticObjective<f64> for Rows<M, MN> {
    type Hessian = FixedMatrix<f64, 4, 4, 16>;
    type Linear = FixedVector<f64, 4>;
    fn hessian(&self) -> &Self::Hessian {
        &self.q
    }
    fn linear_term(&self) -> &Self::Linear {
        &self.c
    }
}

impl<const M: usize, const MN: usize> BoxBounds<f64> for Rows<M, MN> {
    type Bound = FixedVector<f64, 4>;
    fn lower_bounds(&self) -> &Self::Bound {
        &self.lo
    }
    fn upper_bounds(&self) -> &Self::Bound {
        &self.hi
    }
}

impl<const M: usize, const MN: usize> LinearInequalities<f64> for Rows<M, MN> {
    type Constraints = FixedMatrix<f64, M, 4, MN>;
    type Rhs = FixedVector<f64, M>;
    fn constraint_matrix(&self) -> &Self::Constraints {
        &self.a
    }
    fn constraint_rhs(&self) -> &Self::Rhs {
        &self.b
    }
}

/// The status or the error, and `x` afterwards. `limits` are the outer
/// iterations and the projection sweeps.
fn solve<const M: usize, const MN: usize>(
    a: [f64; MN],
    b: [f64; M],
    x0: [f64; 4],
    limits: (u32, u32),
) -> (Result<SolveStatus, SolverError>, [f64; 4]) {
    let problem = Rows {
        q: FixedMatrix::from_row_major_array([0.0; 16]),
        c: FixedVector::from_array([0.0; 4]),
        lo: FixedVector::from_array([-1.6e308; 4]),
        hi: FixedVector::from_array([1.6e308; 4]),
        a: FixedMatrix::from_row_major_array(a),
        b: FixedVector::from_array(b),
    };
    let mut workspace = ConstrainedProjectedWorkspace::<f64, 4, M>::new(
        FixedVector::from_array([0.0; 4]),
        FixedVector::from_array([0.0; 4]),
        FixedVector::from_array([0.0; 4]),
        FixedVector::from_array([0.0; M]),
        FixedVector::from_array([0.0; M]),
    );
    let config = ConstrainedSolveConfig {
        max_iterations: limits.0,
        tolerance: 1e-10,
        timing_mode: TimingMode::EarlyExitAllowed,
        projection_max_sweeps: limits.1,
        projection_tolerance: 1e-10,
    };
    let mut x = FixedVector::from_array(x0);
    let result =
        solve_constrained_projected_first_order(&problem, 1.0, &mut x, &mut workspace, &config)
            .map(|report| report.status());
    let mut after = [0.0; 4];
    after.copy_from_slice(x.as_slice());
    (result, after)
}

#[test]
fn a_partial_sum_that_overflows_is_not_read_as_satisfied() {
    let (result, x) = solve::<1, 4>(HIDDEN.0, [HIDDEN.1], HIDDEN_X, (4, 100));
    assert_eq!((result, x), (Err(SolverError::Overflow), HIDDEN_X));
}

#[test]
fn a_residual_that_is_not_finite_takes_no_zero_multiplier() {
    let (result, x) = solve::<1, 4>(FAR.0, [FAR.1], FAR_X, (4, 100));
    assert_eq!((result, x), (Err(SolverError::Overflow), FAR_X));
}

/// One sweep of one outer iteration, so that no later residual meets the same
/// sum first.
#[test]
fn a_violation_that_is_not_finite_is_refused() {
    let (result, x) = solve::<5, 20>(MOVED_A, MOVED_B, MOVED_X, (1, 1));
    assert_eq!((result, x), (Err(SolverError::NumericalDomain), MOVED_X));
}
