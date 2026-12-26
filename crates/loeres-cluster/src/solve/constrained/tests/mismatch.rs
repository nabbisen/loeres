//! RFC 082 §3.5, rule 1: a mismatch names the input, says what the program's
//! size requires as `expected`, and what was given as `actual`. The program's
//! number of variables is the length of its linear term; its number of
//! constraints is the number of rows of its constraint matrix.

use super::super::{ClusterConstrainedWorkspace, solve_constrained_projected_first_order_dyn};
use super::{Dense, cfg, dv, scan, valid};
use loeres::{Extent, Input, SolverError};
use loeres_backend_std::DenseMatrix;

fn matrix(rows: usize, cols: usize) -> DenseMatrix<f64> {
    DenseMatrix::from_row_major_vec(rows, cols, vec![1.0; rows * cols]).unwrap()
}

/// `valid()` has two variables and one constraint.
fn refusal(
    problem: &Dense,
    start: usize,
    (variables, constraints): (usize, usize),
) -> Option<SolverError> {
    let mut x = dv(&vec![0.0; start]);
    let mut workspace = ClusterConstrainedWorkspace::new(variables, constraints).unwrap();
    solve_constrained_projected_first_order_dyn(
        problem,
        0.5,
        &mut x,
        &mut workspace,
        &cfg(1e-12, 100),
        &scan(),
    )
    .err()
}

fn mismatch(input: Input, extent: Extent, expected: u32, actual: u32) -> Option<SolverError> {
    Some(SolverError::DimensionMismatch {
        input,
        extent,
        expected,
        actual,
    })
}

#[test]
fn a_part_that_disagrees_with_the_program_is_named_with_the_size_required() {
    assert_eq!(refusal(&valid(), 2, (2, 1)), None);
    type Change = fn(&mut Dense);
    let cases: [(Change, Option<SolverError>); 6] = [
        (
            |p| p.q = matrix(3, 2),
            mismatch(Input::Hessian, Extent::Rows, 2, 3),
        ),
        (
            |p| p.q = matrix(2, 3),
            mismatch(Input::Hessian, Extent::Columns, 2, 3),
        ),
        (
            |p| p.lo = dv(&[0.0]),
            mismatch(Input::LowerBound, Extent::Length, 2, 1),
        ),
        (
            |p| p.hi = dv(&[1.0; 3]),
            mismatch(Input::UpperBound, Extent::Length, 2, 3),
        ),
        (
            |p| p.a = matrix(1, 3),
            mismatch(Input::ConstraintMatrix, Extent::Columns, 2, 3),
        ),
        (
            |p| p.b = dv(&[1.0; 3]),
            mismatch(Input::ConstraintRhs, Extent::Length, 1, 3),
        ),
    ];
    for (change, expected) in cases {
        let mut problem = valid();
        change(&mut problem);
        assert_eq!(refusal(&problem, 2, (2, 1)), expected);
    }
}

#[test]
fn a_start_or_workspace_of_another_size_is_named_with_the_program_s_size() {
    let problem = valid();
    assert_eq!(
        refusal(&problem, 3, (2, 1)),
        mismatch(Input::Start, Extent::Length, 2, 3)
    );
    assert_eq!(
        refusal(&problem, 2, (3, 1)),
        mismatch(Input::Workspace, Extent::Variables, 2, 3)
    );
    assert_eq!(
        refusal(&problem, 2, (2, 2)),
        mismatch(Input::Workspace, Extent::Constraints, 1, 2)
    );
}
