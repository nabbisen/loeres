//! RFC 077 §4.2: the box kernel over `Q32`. Its step is projected, never
//! refused: a step past the range is past the bound on that side.

use super::fixtures::{Run, Stepped, solve_stepped};
use crate::config::TimingMode;
use crate::solve::ProjectedFirstOrderWorkspace;
use loeres::scalar::Q32;
use loeres::{BaseScalar, SolverError};
use loeres::{BoxBounds, NoInequalities, Objective};
use loeres_backend_static::array::FixedVector;

type Q = Q32<24>;

fn q(value: f64) -> Q {
    let built = Q::from_f64(value);
    assert!(built.is_ok(), "{value} is out of range");
    built.unwrap_or(Q::zero())
}

/// A problem whose oracle returns the same gradient everywhere.
struct Constant {
    gradient: Q,
    lower: FixedVector<Q, 1>,
    upper: FixedVector<Q, 1>,
    step: Q,
}

impl Objective for Constant {
    type Scalar = Q;
    fn variables(&self) -> usize {
        1
    }
    fn gradient_into(&self, _: &[Q], grad: &mut [Q]) -> Result<(), SolverError> {
        grad.fill(self.gradient);
        Ok(())
    }
}

impl BoxBounds for Constant {
    type Inequalities = NoInequalities;
    fn lower_bounds(&self) -> &[Q] {
        self.lower.as_slice()
    }
    fn upper_bounds(&self) -> &[Q] {
        self.upper.as_slice()
    }
}

impl Stepped for Constant {
    fn step(&self) -> Q {
        self.step
    }
}

/// `x` after one step of the box `[-128, 127]`.
fn one_step(x0: f64, gradient: f64, step: f64) -> f64 {
    let problem = Constant {
        gradient: q(gradient),
        lower: FixedVector::from_array([q(-128.0)]),
        upper: FixedVector::from_array([q(127.0)]),
        step: q(step),
    };
    let mut workspace = ProjectedFirstOrderWorkspace::new(FixedVector::from_array([Q::zero()]));
    let config = Run {
        max_iterations: 1,
        tolerance: Q::from_raw(1),
        timing_mode: TimingMode::EarlyExitAllowed,
    };
    let mut x = FixedVector::from_array([q(x0)]);
    let report = solve_stepped(&problem, &mut x, &mut workspace, &config);
    assert!(report.is_ok(), "the step was refused: {:?}", report.err());
    x.as_slice()[0].to_f64()
}

/// `α·g` is `-200`, past the range, while the step itself lands at `100`.
#[test]
fn a_step_that_fits_is_exact_when_its_product_does_not() {
    assert_eq!(one_step(-100.0, -100.0, 2.0), 100.0);
}

#[test]
fn a_step_past_the_range_takes_the_bound_on_that_side() {
    assert_eq!(one_step(100.0, -100.0, 1.0), 127.0);
    assert_eq!(one_step(-100.0, 100.0, 1.0), -128.0);
}
