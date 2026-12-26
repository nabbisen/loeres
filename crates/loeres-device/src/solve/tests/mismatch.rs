//! RFC 082 §3.5, rule 1: a mismatch names the input, says what the program's
//! size requires as `expected`, and what was given as `actual`.

use super::super::solve_projected_first_order;
use super::fixtures::{config, workspace};
use crate::config::TimingMode;
use crate::problem::ProjectedFirstOrderProblem;
use loeres::{Extent, Input, SolverError, VectorView};
use loeres_backend_static::array::FixedVector;

/// Two variables, with bounds of whatever length the test gives.
struct Borrowed<'a> {
    lo: VectorView<'a, f64>,
    hi: VectorView<'a, f64>,
}

impl<'a> ProjectedFirstOrderProblem<f64, 2> for Borrowed<'a> {
    type Bounds = VectorView<'a, f64>;

    fn validate_boundary(&self) -> Result<(), SolverError> {
        Ok(())
    }
    fn lower_bound(&self) -> &Self::Bounds {
        &self.lo
    }
    fn upper_bound(&self) -> &Self::Bounds {
        &self.hi
    }
    fn step_scale(&self) -> f64 {
        0.5
    }
    fn gradient_at(
        &self,
        _x: &FixedVector<f64, 2>,
        _grad: &mut FixedVector<f64, 2>,
    ) -> Result<(), SolverError> {
        Ok(())
    }
    fn objective_at(&self, _x: &FixedVector<f64, 2>) -> Result<f64, SolverError> {
        Ok(0.0)
    }
}

fn refusal(lo: &[f64], hi: &[f64]) -> Option<SolverError> {
    let problem = Borrowed {
        lo: VectorView::from_slice(lo),
        hi: VectorView::from_slice(hi),
    };
    let mut x = FixedVector::from_array([0.0, 0.0]);
    let cfg = config(10, 1e-9, TimingMode::EarlyExitAllowed);
    solve_projected_first_order(&problem, &mut x, &mut workspace::<2>(), &cfg).err()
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
