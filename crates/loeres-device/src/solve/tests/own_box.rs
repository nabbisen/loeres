//! RFC 078 §3.2: the box kernel checks its own box, so a problem whose
//! `validate_boundary` passes everything cannot make it answer.

use core::cell::Cell;

use super::super::solve_projected_first_order;
use super::fixtures::{config, workspace};
use crate::config::TimingMode;
use crate::problem::ProjectedFirstOrderProblem;
use loeres::{Fault, Input, InputFault, SolverError};
use loeres_backend_static::array::FixedVector;

/// Validates nothing, and counts the oracle calls.
struct Unchecked {
    lo: FixedVector<f64, 2>,
    hi: FixedVector<f64, 2>,
    calls: Cell<u32>,
}

impl ProjectedFirstOrderProblem<f64, 2> for Unchecked {
    type Bounds = FixedVector<f64, 2>;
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
        _: &FixedVector<f64, 2>,
        grad: &mut FixedVector<f64, 2>,
    ) -> Result<(), SolverError> {
        self.calls.set(self.calls.get() + 1);
        grad.as_mut_slice().fill(0.0);
        Ok(())
    }
    fn objective_at(&self, _: &FixedVector<f64, 2>) -> Result<f64, SolverError> {
        Ok(0.0)
    }
}

/// The result, the oracle calls and `x` afterwards.
fn solve(lo: [f64; 2], hi: [f64; 2]) -> (Result<(), SolverError>, u32, [f64; 2]) {
    let problem = Unchecked {
        lo: FixedVector::from_array(lo),
        hi: FixedVector::from_array(hi),
        calls: Cell::new(0),
    };
    let mut x = FixedVector::from_array([0.25, 0.25]);
    let cfg = config(10, 1e-9, TimingMode::EarlyExitAllowed);
    let result = solve_projected_first_order(&problem, &mut x, &mut workspace::<2>(), &cfg);
    let mut after = [0.0; 2];
    after.copy_from_slice(x.as_slice());
    (result.map(|_| ()), problem.calls.get(), after)
}

#[test]
fn a_box_with_no_points_is_refused_before_the_oracle() {
    let outcome = solve([-1.0, 5.0], [1.0, -5.0]);
    assert_eq!(
        outcome,
        (
            Err(SolverError::InvalidInput(
                InputFault::new(Input::LowerBound, Fault::LowerAboveUpper).at_element(1)
            )),
            0,
            [0.25, 0.25]
        )
    );
}

#[test]
fn a_bound_that_is_not_finite_is_refused_before_the_oracle() {
    for (lo, hi, input, element) in [
        ([-1.0, f64::NAN], [1.0, 1.0], Input::LowerBound, 1),
        ([-1.0, -1.0], [f64::INFINITY, 1.0], Input::UpperBound, 0),
        ([f64::NEG_INFINITY, -1.0], [1.0, 1.0], Input::LowerBound, 0),
    ] {
        let fault = InputFault::new(input, Fault::NotFinite).at_element(element);
        assert_eq!(
            solve(lo, hi),
            (Err(SolverError::NonFiniteInput(fault)), 0, [0.25, 0.25]),
            "{lo:?} {hi:?}"
        );
    }
}

#[test]
fn a_box_of_one_point_is_allowed() {
    let outcome = solve([0.5, 0.5], [0.5, 0.5]);
    assert_eq!((outcome.0, outcome.2), (Ok(()), [0.5, 0.5]));
}
