//! RFC 082 §3.5, rule 1: a mismatch names the input, says what the program's
//! size requires as `expected`, and what was given as `actual`.

use super::fixtures::{Stepped, config, solve_stepped, workspace};
use crate::config::TimingMode;
use loeres::{BoxBounds, Extent, Input, NoInequalities, Objective, SolverError};
use loeres_backend_static::array::FixedVector;

/// Two variables, with bounds of whatever length the test gives.
struct Borrowed<'a> {
    lo: &'a [f64],
    hi: &'a [f64],
}

impl<'a> Objective for Borrowed<'a> {
    type Scalar = f64;
    fn variables(&self) -> usize {
        2
    }
    fn gradient_into(&self, _x: &[f64], _grad: &mut [f64]) -> Result<(), SolverError> {
        Ok(())
    }
}

impl<'a> BoxBounds for Borrowed<'a> {
    type Inequalities = NoInequalities;
    fn lower_bounds(&self) -> &[f64] {
        self.lo
    }
    fn upper_bounds(&self) -> &[f64] {
        self.hi
    }
}

impl<'a> Stepped for Borrowed<'a> {
    fn step(&self) -> f64 {
        0.5
    }
}

fn refusal(lo: &[f64], hi: &[f64]) -> Option<SolverError> {
    let problem = Borrowed { lo, hi };
    let mut x = FixedVector::from_array([0.0, 0.0]);
    let cfg = config(10, 1e-9, TimingMode::EarlyExitAllowed);
    solve_stepped(&problem, &mut x, &mut workspace::<2>(), &cfg).err()
}

fn length(input: Input, actual: u32) -> Option<SolverError> {
    Some(SolverError::DimensionMismatch {
        input,
        extent: Extent::Length,
        expected: 2,
        actual,
    })
}

#[test]
fn each_bound_of_the_wrong_length_is_named_with_the_size_required() {
    let (lo, hi) = ([-1.0, -1.0, -1.0], [1.0, 1.0, 1.0]);
    assert_eq!(refusal(&lo[..2], &hi[..2]), None);
    assert_eq!(refusal(&lo[..1], &hi[..2]), length(Input::LowerBound, 1));
    assert_eq!(refusal(&lo[..3], &hi[..2]), length(Input::LowerBound, 3));
    assert_eq!(refusal(&lo[..2], &hi[..1]), length(Input::UpperBound, 1));
    assert_eq!(refusal(&lo[..2], &hi[..3]), length(Input::UpperBound, 3));
}
