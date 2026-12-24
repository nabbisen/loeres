//! RFC 078 §3.5: after any error, cancellation included, `x` is the last
//! completed iterate or the initial guess.

use std::cell::Cell;

use super::super::{
    ClusterConstrainedWorkspace, ConstrainedProjectedConfig,
    solve_constrained_projected_first_order_dyn,
};
use super::{Qp, dv, identity, scan};
use crate::ClusterCancellationToken;
use crate::runtime::ClusterValidationPolicy;
use crate::solve::ClusterExecutionContext;
use loeres::{
    Dim2, DimensionKind, MatrixAccess, MatrixView, SolverError, VectorAccess, VectorView,
};
use loeres_backend_std::{DenseMatrix, DenseVector};

/// `A`, which counts its reads and, at read `at`, cancels or fails.
struct Tripwire {
    a: DenseMatrix<f64>,
    reads: Cell<u32>,
    at: u32,
    cancel: Option<ClusterCancellationToken>,
}

impl MatrixAccess for Tripwire {
    type Scalar = f64;
    fn dims(&self) -> Dim2 {
        self.a.dims()
    }
    fn dimension_kind(&self) -> DimensionKind {
        self.a.dimension_kind()
    }
    fn get(&self, row: usize, col: usize) -> Result<f64, SolverError> {
        self.reads.set(self.reads.get() + 1);
        if self.reads.get() == self.at {
            match &self.cancel {
                Some(token) => token.cancel(),
                None => return Err(SolverError::InternalInvariantViolation),
            }
        }
        self.a.get(row, col)
    }
}

/// The result, the reads and `x`. Two rows at a sharp angle, `x` starting far
/// from them and pulled past their corner, so that each projection takes many
/// sweeps.
fn solve(iterations: u32, at: u32, cancel: bool) -> (Result<(), SolverError>, u32, Vec<f64>) {
    let token = ClusterCancellationToken::new();
    let problem = Qp {
        q: identity(2),
        c: dv(&[-2.0, -1.5]),
        lo: dv(&[-10.0, -10.0]),
        hi: dv(&[10.0, 10.0]),
        a: Tripwire {
            a: DenseMatrix::from_row_major_vec(2, 2, vec![1.0, 1.0, 1.0, 0.5]).unwrap(),
            reads: Cell::new(0),
            at,
            cancel: cancel.then(|| token.clone()),
        },
        b: dv(&[0.0, 0.0]),
    };
    let config = ConstrainedProjectedConfig {
        max_iterations: iterations,
        tolerance: 1e-9,
        projection_max_sweeps: 1_000,
        projection_tolerance: 1e-9,
    };
    let ctx = ClusterExecutionContext::new(token, 0, ClusterValidationPolicy::ValidateAllInputs);
    let mut x: DenseVector<f64> = dv(&[-5.0, -5.0]);
    let mut workspace = ClusterConstrainedWorkspace::new(2, 2).unwrap();
    let result = solve_constrained_projected_first_order_dyn(
        &problem,
        1.0,
        &mut x,
        &mut workspace,
        &config,
        &ctx,
    );
    let after = (0..2).map(|i| x.get(i).unwrap()).collect();
    (result.map(|_| ()), problem.a.reads.get(), after)
}

/// The first iterate, and a read inside the second iteration's sweeps.
fn first_iterate_and_a_read_after_it() -> (Vec<f64>, u32) {
    let (result, reads, first) = solve(1, u32::MAX, false);
    assert_eq!(result, Ok(()));
    assert_ne!(first, [-5.0, -5.0]);
    // One past the reads of a solve that stops there.
    (first, reads + 1)
}

#[test]
fn a_cancellation_raised_during_a_sweep_leaves_the_last_completed_iterate() {
    let (first, at) = first_iterate_and_a_read_after_it();
    let (result, reads, x) = solve(3, at, true);
    assert!(reads >= at);
    assert_eq!((result, x), (Err(SolverError::Cancelled), first));
}

#[test]
fn an_error_raised_during_a_sweep_leaves_the_last_completed_iterate() {
    let (first, at) = first_iterate_and_a_read_after_it();
    let (result, reads, x) = solve(3, at, false);
    assert_eq!(reads, at);
    assert_eq!(
        (result, x),
        (Err(SolverError::InternalInvariantViolation), first)
    );
}

/// `m = 0`: the step writes the first coordinate before the second one's
/// gradient overflows. `Q` is not symmetric, which the kernel does not check.
#[test]
fn an_unconstrained_step_that_fails_leaves_the_initial_guess() {
    let problem = Qp {
        q: DenseMatrix::from_row_major_vec(2, 2, vec![1.0, 0.0, 1e308, 1.0]).unwrap(),
        c: dv(&[0.0, 0.0]),
        lo: dv(&[-20.0, -20.0]),
        hi: dv(&[20.0, 20.0]),
        a: MatrixView::from_row_major(&[], 0, 2).unwrap(),
        b: VectorView::from_slice(&[]),
    };
    let config = ConstrainedProjectedConfig {
        max_iterations: 3,
        tolerance: 1e-9,
        projection_max_sweeps: 10,
        projection_tolerance: 1e-9,
    };
    let mut x = dv(&[10.0, 0.0]);
    let mut workspace = ClusterConstrainedWorkspace::new(2, 0).unwrap();
    let result = solve_constrained_projected_first_order_dyn(
        &problem,
        0.5,
        &mut x,
        &mut workspace,
        &config,
        &scan(),
    );
    assert_eq!(result.map(|_| ()), Err(SolverError::NumericalDomain));
    assert_eq!((x.get(0), x.get(1)), (Ok(10.0), Ok(0.0)));
}
