//! RFC 082 §3.5, rule 1: a mismatch names the input, says what the program's
//! size requires as `expected`, and what was given as `actual`.

use super::*;
use loeres::{Extent, Input};

/// Two variables; the lengths of everything else are the test's.
fn refusal(x: usize, workspace: usize, lo: usize, hi: usize) -> Option<SolverError> {
    let problem = Quadratic {
        weights: vec![1.0, 1.0],
        centers: vec![0.0, 0.0],
        lo: dv(&vec![-1.0; lo]),
        hi: dv(&vec![1.0; hi]),
        alpha: 0.5,
    };
    let mut x = dv(&vec![0.0; x]);
    let mut workspace = ClusterProjectedFirstOrderWorkspace::new(workspace).unwrap();
    let context = ctx(ClusterValidationPolicy::ValidateAllInputs);
    solve_projected_first_order_dyn(&problem, &mut x, &mut workspace, &cfg(10, 1e-9), &context)
        .err()
}

fn mismatch(input: Input, extent: Extent, actual: u32) -> Option<SolverError> {
    Some(SolverError::DimensionMismatch {
        input,
        extent,
        expected: 2,
        actual,
    })
}

#[test]
fn each_part_of_the_wrong_size_is_named_with_the_size_required() {
    assert_eq!(refusal(2, 2, 2, 2), None);
    for (sizes, expected) in [
        ((1, 2, 2, 2), mismatch(Input::Start, Extent::Length, 1)),
        ((3, 2, 2, 2), mismatch(Input::Start, Extent::Length, 3)),
        (
            (2, 3, 2, 2),
            mismatch(Input::Workspace, Extent::Variables, 3),
        ),
        ((2, 2, 1, 2), mismatch(Input::LowerBound, Extent::Length, 1)),
        ((2, 2, 2, 3), mismatch(Input::UpperBound, Extent::Length, 3)),
    ] {
        let (x, workspace, lo, hi) = sizes;
        assert_eq!(refusal(x, workspace, lo, hi), expected, "{sizes:?}");
    }
}
