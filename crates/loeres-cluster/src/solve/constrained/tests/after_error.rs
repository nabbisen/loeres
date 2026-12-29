//! RFC 078 §3.5: after any error, cancellation included, `x` is the last
//! completed iterate or the initial guess.

use std::cell::Cell;

use super::super::ConstrainedWorkspace;
use super::{Qp, dv, identity, scan};
use super::{limits, solve_stepped};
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
    let config = limits(iterations, 1e-9, 1_000, 1e-9);
    let ctx = ClusterExecutionContext::new(token, 0, ClusterValidationPolicy::ValidateAllInputs);
    let mut x: DenseVector<f64> = dv(&[-5.0, -5.0]);
    let mut workspace = ConstrainedWorkspace::new(2, 2).unwrap();
    let result = solve_stepped(&problem, 1.0, &mut x, &mut workspace, &config, &ctx);
    let after = (0..2).map(|i| x.get(i).unwrap()).collect();
    (result.map(|_| ()), problem.a.reads.get(), after)
}

/// The initial guess and the first three iterates, and the reads of the solve
/// that makes three.
fn completed() -> ([Vec<f64>; 4], u32) {
    let after = |iterations| {
        let (result, reads, x) = solve(iterations, u32::MAX, false);
        assert_eq!(result, Ok(()));
        (reads, x)
    };
    let (_, first) = after(1);
    let (_, second) = after(2);
    let (reads, third) = after(3);
    let start = vec![-5.0, -5.0];
    assert_ne!(first, start);
    ([start, first, second, third], reads)
}

/// A read of `A` is in a sweep or in the test of `converged`. Cancellation from
/// any of them leaves a completed iterate, never a candidate.
#[test]
fn a_cancellation_leaves_a_completed_iterate() {
    let (iterates, reads) = completed();
    let mut cancelled = 0;
    for at in (1..=reads).step_by(7) {
        let (result, _, x) = solve(3, at, true);
        if result == Err(SolverError::Cancelled) {
            cancelled += 1;
        } else {
            // Raised after the last poll.
            assert_eq!(result, Ok(()), "{at}");
        }
        assert!(iterates.contains(&x), "{at}: {x:?}");
    }
    assert!(cancelled > 100, "{cancelled}");
}

#[test]
fn an_error_leaves_a_completed_iterate() {
    let (iterates, reads) = completed();
    let mut at_the_first = 0;
    for at in (1..=reads).step_by(7) {
        let (result, _, x) = solve(3, at, false);
        assert_eq!(result, Err(SolverError::InternalInvariantViolation), "{at}");
        assert!(iterates.contains(&x), "{at}: {x:?}");
        at_the_first += u32::from(x == iterates[1]);
    }
    assert!(at_the_first > 0);
}

/// `m = 0`: the step writes the first coordinate before the second one's
/// gradient, `1e308 + 1e308`, overflows.
#[test]
fn an_unconstrained_step_that_fails_leaves_the_initial_guess() {
    let problem = Qp {
        q: identity(2),
        c: dv(&[0.0, 1e308]),
        lo: dv(&[-f64::MAX, -f64::MAX]),
        hi: dv(&[f64::MAX, f64::MAX]),
        a: MatrixView::from_row_major(&[], 0, 2).unwrap(),
        b: VectorView::from_slice(&[]),
    };
    let config = limits(3, 1e-9, 10, 1e-9);
    let mut x = dv(&[10.0, 1e308]);
    let mut workspace = ConstrainedWorkspace::new(2, 0).unwrap();
    let result = solve_stepped(&problem, 0.5, &mut x, &mut workspace, &config, &scan());
    assert_eq!(result.map(|_| ()), Err(SolverError::NumericalDomain));
    assert_eq!((x.get(0), x.get(1)), (Ok(10.0), Ok(1e308)));
}
