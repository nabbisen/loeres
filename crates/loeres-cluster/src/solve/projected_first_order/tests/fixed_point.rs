//! RFC 077 §4.2: the box kernel over `Q32`. Its step is projected, never
//! refused: a step past the range is past the bound on that side.

use super::*;
use crate::runtime::ClusterCancellationToken;
use loeres::VectorAccess;
use loeres::scalar::Q32;

type Q = Q32<24>;

fn q(value: f64) -> Q {
    Q::from_f64(value).expect("in range")
}

/// A problem whose oracle returns the same gradient everywhere.
struct Constant {
    gradient: Q,
    lower: DenseVector<Q>,
    upper: DenseVector<Q>,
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

fn one(value: f64) -> DenseVector<Q> {
    DenseVector::from_vec(vec![q(value)]).expect("non-empty")
}

/// `x` after one step of the box `[-128, 127]`.
fn one_step(x0: f64, gradient: f64, step: f64) -> f64 {
    let problem = Constant {
        gradient: q(gradient),
        lower: one(-128.0),
        upper: one(127.0),
        step: q(step),
    };
    let mut workspace = ClusterProjectedFirstOrderWorkspace::new(1).expect("sized");
    let config = cfg(1, Q::from_raw(1));
    let ctx = ClusterExecutionContext::new(
        ClusterCancellationToken::new(),
        0,
        ClusterValidationPolicy::ValidateAllInputs,
    );
    let mut x = one(x0);
    solve_stepped(&problem, &mut x, &mut workspace, &config, &ctx).expect("a step");
    x.get(0).expect("one coordinate").to_f64()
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
