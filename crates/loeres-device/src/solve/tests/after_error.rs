//! RFC 078 §3.5: after any error `x` is the last completed iterate, or the
//! initial guess. The box kernel has no buffer to restore from, so a step
//! checks every value it will use before it writes any coordinate.

use core::cell::Cell;

use super::fixtures::{Stepped, config, solve_stepped, workspace};
use crate::config::TimingMode;
use loeres::{BoxBounds, NoInequalities, Objective, SolverError};
use loeres_backend_static::array::FixedVector;

/// Gradient `(1, 1)` until call `bad`, then `(1, NaN)`.
struct Failing {
    lo: [f64; 2],
    hi: [f64; 2],
    calls: Cell<u32>,
    bad: u32,
}

impl Objective for Failing {
    type Scalar = f64;
    fn variables(&self) -> usize {
        2
    }
    fn gradient_into(&self, _: &[f64], grad: &mut [f64]) -> Result<(), SolverError> {
        self.calls.set(self.calls.get() + 1);
        let second = if self.calls.get() >= self.bad {
            f64::NAN
        } else {
            1.0
        };
        grad.copy_from_slice(&[1.0, second]);
        Ok(())
    }
}

impl BoxBounds for Failing {
    type Inequalities = NoInequalities;
    fn lower_bounds(&self) -> &[f64] {
        &self.lo
    }
    fn upper_bounds(&self) -> &[f64] {
        &self.hi
    }
}

impl Stepped for Failing {
    fn step(&self) -> f64 {
        0.5
    }
}

#[test]
fn a_step_that_fails_writes_no_coordinate() {
    for (bad, completed) in [(1, [0.0, 0.0]), (3, [-1.0, -1.0])] {
        let problem = Failing {
            lo: [-10.0, -10.0],
            hi: [10.0, 10.0],
            calls: Cell::new(0),
            bad,
        };
        let mut x = FixedVector::from_array([0.0, 0.0]);
        let cfg = config(10, 1e-9, TimingMode::EarlyExitAllowed);
        let result = solve_stepped(&problem, &mut x, &mut workspace::<2>(), &cfg);
        assert_eq!(
            (result.map(|_| ()), x.as_slice()),
            (Err(SolverError::NumericalDomain), &completed[..]),
            "bad call = {bad}"
        );
    }
}
