//! RFC 082 §3.5, rule 1: a mismatch names the input, says what the program's
//! size requires as `expected`, and what was given as `actual`. The program's
//! number of variables is the length of its linear term; its number of
//! constraints is the number of rows of its constraint matrix.

use super::solve_stepped;
use super::{box_only_config, workspace_2x1};
use loeres::{
    BoxBounds, Extent, Input, LinearInequalities, MatrixView, QuadraticObjective, SolverError,
    VectorView,
};
use loeres_backend_static::array::FixedVector;

const ZEROS: [f64; 9] = [0.0; 9];
const ONES: [f64; 9] = [1.0; 9];

/// The sizes of each part of a program; the values are all in range.
#[derive(Clone, Copy)]
struct Sizes {
    q: (usize, usize),
    c: usize,
    lo: usize,
    hi: usize,
    a: (usize, usize),
    b: usize,
}

/// Two variables and one constraint, which the 2 × 1 workspace is built for.
const AGREEING: Sizes = Sizes {
    q: (2, 2),
    c: 2,
    lo: 2,
    hi: 2,
    a: (1, 2),
    b: 1,
};

struct Views<'a> {
    q: MatrixView<'a, f64>,
    c: VectorView<'a, f64>,
    lo: VectorView<'a, f64>,
    hi: VectorView<'a, f64>,
    a: MatrixView<'a, f64>,
    b: VectorView<'a, f64>,
}

impl<'a> QuadraticObjective for Views<'a> {
    type Hessian = MatrixView<'a, f64>;
    fn hessian(&self) -> &Self::Hessian {
        &self.q
    }
    fn linear_term(&self) -> &[f64] {
        self.c.as_slice()
    }
}
impl<'a> BoxBounds for Views<'a> {
    type Inequalities = loeres::HasInequalities;
    fn lower_bounds(&self) -> &[f64] {
        self.lo.as_slice()
    }
    fn upper_bounds(&self) -> &[f64] {
        self.hi.as_slice()
    }
}
impl<'a> LinearInequalities for Views<'a> {
    type Constraints = MatrixView<'a, f64>;
    fn constraint_matrix(&self) -> &Self::Constraints {
        &self.a
    }
    fn constraint_rhs(&self) -> &[f64] {
        self.b.as_slice()
    }
}

fn refusal(s: Sizes) -> Option<SolverError> {
    attempt(s).err()
}

fn attempt(s: Sizes) -> Result<(), SolverError> {
    let view =
        |(rows, cols): (usize, usize)| MatrixView::from_row_major(&ONES[..rows * cols], rows, cols);
    let problem = Views {
        q: view(s.q)?,
        c: VectorView::from_slice(&ZEROS[..s.c]),
        lo: VectorView::from_slice(&ZEROS[..s.lo]),
        hi: VectorView::from_slice(&ONES[..s.hi]),
        a: view(s.a)?,
        b: VectorView::from_slice(&ONES[..s.b]),
    };
    let mut x = FixedVector::from_array([0.0, 0.0]);
    let cfg = box_only_config(10, 1e-9);
    solve_stepped(&problem, 0.25, &mut x, &mut workspace_2x1(), &cfg)?;
    Ok(())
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
    assert_eq!(refusal(AGREEING), None);
    for (sizes, expected) in [
        (
            Sizes {
                q: (3, 2),
                ..AGREEING
            },
            mismatch(Input::Hessian, Extent::Rows, 2, 3),
        ),
        (
            Sizes {
                q: (2, 3),
                ..AGREEING
            },
            mismatch(Input::Hessian, Extent::Columns, 2, 3),
        ),
        (
            Sizes { lo: 1, ..AGREEING },
            mismatch(Input::LowerBound, Extent::Length, 2, 1),
        ),
        (
            Sizes { hi: 3, ..AGREEING },
            mismatch(Input::UpperBound, Extent::Length, 2, 3),
        ),
        (
            Sizes {
                a: (1, 3),
                ..AGREEING
            },
            mismatch(Input::ConstraintMatrix, Extent::Columns, 2, 3),
        ),
        (
            Sizes { b: 3, ..AGREEING },
            mismatch(Input::ConstraintRhs, Extent::Length, 1, 3),
        ),
    ] {
        assert_eq!(refusal(sizes), expected);
    }
}

/// `x` and the workspace are built for one `N`, so a program of another size
/// names `x`, the first of the two, as a server does.
#[test]
fn x_and_a_workspace_of_another_size_are_named_with_the_program_s_size() {
    let three_variables = Sizes {
        q: (3, 3),
        c: 3,
        lo: 3,
        hi: 3,
        a: (1, 3),
        b: 1,
    };
    assert_eq!(
        refusal(three_variables),
        mismatch(Input::Start, Extent::Length, 3, 2)
    );
    let two_constraints = Sizes {
        a: (2, 2),
        b: 2,
        ..AGREEING
    };
    assert_eq!(
        refusal(two_constraints),
        mismatch(Input::Workspace, Extent::Constraints, 2, 1)
    );
}
