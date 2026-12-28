//! A matrix with no rows is a matrix (RFC 082 §3.7): an owned `DenseMatrix` or
//! `SparseMatrix` with no constraints solves as the borrowed `MatrixView` does,
//! to the bit.

use loeres_backend_std::{SparseIngestOptions, SparseMatrix};
use loeres_cluster::{
    BoxBounds, ClusterCancellationToken, ClusterExecutionContext, ClusterValidationPolicy,
    ConstrainedConfig, ConstrainedReport, ConstrainedWorkspace, DenseMatrix, DenseVector,
    HasInequalities, LinearInequalities, MatrixAccess, MatrixView, QuadraticObjective, Step,
    solve_constrained,
};

const VARIABLES: usize = 3;

/// A coupled quadratic whose minimum lies outside the box on two sides.
struct Program<A> {
    q: DenseMatrix<f64>,
    a: A,
}

impl<A> QuadraticObjective for Program<A> {
    type Hessian = DenseMatrix<f64>;
    fn hessian(&self) -> &Self::Hessian {
        &self.q
    }
    fn linear_term(&self) -> &[f64] {
        &[-7.0, 0.3, 5.0]
    }
}

impl<A> BoxBounds for Program<A> {
    type Inequalities = HasInequalities;
    fn lower_bounds(&self) -> &[f64] {
        &[-1.0, -1.0, -1.0]
    }
    fn upper_bounds(&self) -> &[f64] {
        &[1.0, 1.0, 1.0]
    }
}

impl<A: MatrixAccess<Scalar = f64>> LinearInequalities for Program<A> {
    type Constraints = A;
    fn constraint_matrix(&self) -> &Self::Constraints {
        &self.a
    }
    fn constraint_rhs(&self) -> &[f64] {
        &[]
    }
}

/// The solution's bits and the whole report.
fn solve<A: MatrixAccess<Scalar = f64>>(a: A) -> (Vec<u64>, ConstrainedReport<f64>) {
    let q = vec![3.0, 0.4, 0.1, 0.4, 2.0, 0.2, 0.1, 0.2, 1.5];
    let problem = Program {
        q: DenseMatrix::from_row_major_vec(VARIABLES, VARIABLES, q).unwrap(),
        a,
    };
    let mut x = DenseVector::from_vec(vec![0.0; VARIABLES]).unwrap();
    let mut workspace = ConstrainedWorkspace::new(VARIABLES, 0).unwrap();
    let context = ClusterExecutionContext::new(
        ClusterCancellationToken::new(),
        0,
        ClusterValidationPolicy::ValidateAllInputs,
    );
    let config = ConstrainedConfig::new(Step::Uniform(0.2), 1e-12, 1e-12);
    let record = solve_constrained(&problem, &mut x, &mut workspace, &config, &context).unwrap();
    let bits = x.as_slice().iter().map(|v| v.to_bits()).collect();
    (bits, *record.report())
}

fn view() -> (Vec<u64>, ConstrainedReport<f64>) {
    solve(MatrixView::from_row_major(&[], 0, VARIABLES).unwrap())
}

#[test]
fn a_dense_matrix_with_no_rows_solves_as_a_view_does() {
    let empty = DenseMatrix::from_row_major_vec(0, VARIABLES, Vec::new()).unwrap();
    assert_eq!(solve(empty), view());
}

#[test]
fn a_sparse_matrix_with_no_rows_solves_as_a_view_does() {
    let empty =
        SparseMatrix::from_triplets(0, VARIABLES, &[], SparseIngestOptions::default()).unwrap();
    assert_eq!(solve(empty), view());
}
