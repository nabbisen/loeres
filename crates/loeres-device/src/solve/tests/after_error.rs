//! RFC 078 §3.5: after any error `x` is the last completed iterate, or the
//! initial guess. The box kernel has no buffer to restore from, so a step
//! checks every value it will use before it writes any coordinate.

use core::cell::Cell;

use super::super::solve_projected_first_order;
use super::fixtures::{config, workspace};
use crate::config::TimingMode;
use crate::problem::ProjectedFirstOrderProblem;
use loeres::{
    ContiguousVectorAccess, DimensionKind, Fault, Input, InputFault, SolverError, VectorAccess,
};
use loeres_backend_static::array::FixedVector;

/// Bounds that are, or are not, offered as a slice: the step has a path for
/// each.
struct Bounds {
    values: [f64; 2],
    contiguous: bool,
}

impl VectorAccess for Bounds {
    type Scalar = f64;
    fn len(&self) -> usize {
        2
    }
    fn dimension_kind(&self) -> DimensionKind {
        DimensionKind::Static
    }
    fn get(&self, index: usize) -> Result<f64, SolverError> {
        self.values
            .get(index)
            .copied()
            .ok_or(SolverError::InternalInvariantViolation)
    }
}

impl ContiguousVectorAccess for Bounds {
    fn as_contiguous(&self) -> Option<&[f64]> {
        self.contiguous.then_some(&self.values)
    }
}

/// Gradient `(1, 1)` until call `bad`, then `(1, NaN)`.
struct Failing {
    lo: Bounds,
    hi: Bounds,
    calls: Cell<u32>,
    bad: u32,
}

impl ProjectedFirstOrderProblem<f64, 2> for Failing {
    type Bounds = Bounds;
    fn validate_boundary(&self) -> Result<(), SolverError> {
        Ok(())
    }
    fn lower_bound(&self) -> &Bounds {
        &self.lo
    }
    fn upper_bound(&self) -> &Bounds {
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
        let second = if self.calls.get() >= self.bad {
            f64::NAN
        } else {
            1.0
        };
        grad.as_mut_slice().copy_from_slice(&[1.0, second]);
        Ok(())
    }
    fn objective_at(&self, _: &FixedVector<f64, 2>) -> Result<f64, SolverError> {
        Ok(0.0)
    }
}

#[test]
fn a_step_that_fails_writes_no_coordinate() {
    for contiguous in [true, false] {
        for (bad, completed) in [(1, [0.0, 0.0]), (3, [-1.0, -1.0])] {
            let bounds = |value| Bounds {
                values: [value, value],
                contiguous,
            };
            let problem = Failing {
                lo: bounds(-10.0),
                hi: bounds(10.0),
                calls: Cell::new(0),
                bad,
            };
            let mut x = FixedVector::from_array([0.0, 0.0]);
            let cfg = config(10, 1e-9, TimingMode::EarlyExitAllowed);
            let result = solve_projected_first_order(&problem, &mut x, &mut workspace::<2>(), &cfg);
            assert_eq!(
                (result.map(|_| ()), x.as_slice()),
                (
                    Err(SolverError::NonFiniteInput(InputFault::new(
                        Input::Gradient,
                        Fault::NotFinite
                    ))),
                    &completed[..]
                ),
                "contiguous = {contiguous}, bad call = {bad}"
            );
        }
    }
}
