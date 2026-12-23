//! RFC 077 §4.2: the box kernel over `Q32`. Its step is projected, never
//! refused: a step past the range is past the bound on that side.

use crate::config::{DeviceSolveConfig, TimingMode};
use crate::problem::ProjectedFirstOrderProblem;
use crate::solve::{ProjectedFirstOrderWorkspace, solve_projected_first_order};
use loeres::scalar::Q32;
use loeres::{BaseScalar, SolverError, VectorAccessMut};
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

impl ProjectedFirstOrderProblem<Q, 1> for Constant {
    type Bounds = FixedVector<Q, 1>;
    fn validate_boundary(&self) -> Result<(), SolverError> {
        Ok(())
    }
    fn lower_bound(&self) -> &Self::Bounds {
        &self.lower
    }
    fn upper_bound(&self) -> &Self::Bounds {
        &self.upper
    }
    fn step_scale(&self) -> Q {
        self.step
    }
    fn gradient_at(
        &self,
        _: &FixedVector<Q, 1>,
        grad: &mut FixedVector<Q, 1>,
    ) -> Result<(), SolverError> {
        grad.set(0, self.gradient)
    }
    fn objective_at(&self, _: &FixedVector<Q, 1>) -> Result<Q, SolverError> {
        Ok(Q::zero())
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
    let config = DeviceSolveConfig {
        max_iterations: 1,
        tolerance: Q::from_raw(1),
        timing_mode: TimingMode::EarlyExitAllowed,
    };
    let mut x = FixedVector::from_array([q(x0)]);
    let report = solve_projected_first_order(&problem, &mut x, &mut workspace, &config);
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
