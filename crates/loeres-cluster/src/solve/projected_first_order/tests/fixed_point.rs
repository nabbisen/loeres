//! RFC 077 §4.2: the box kernel over `Q32`. Its step is projected, never
//! refused: a step past the range is past the bound on that side.

use super::*;
use crate::runtime::ClusterCancellationToken;
use loeres::scalar::Q32;
use loeres::{VectorAccess, VectorAccessMut};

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

impl ClusterProjectedFirstOrderProblem<Q> for Constant {
    fn dimension(&self) -> usize {
        1
    }
    fn bounds(&self) -> (&DenseVector<Q>, &DenseVector<Q>) {
        (&self.lower, &self.upper)
    }
    fn gradient_at(
        &self,
        _: &DenseVector<Q>,
        grad: &mut DenseVector<Q>,
    ) -> Result<(), SolverError> {
        grad.set(0, self.gradient)
    }
    fn step_scale(&self) -> Q {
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
    let config = ProjectedFirstOrderConfig {
        max_iterations: 1,
        tolerance: Q::from_raw(1),
    };
    let ctx = ClusterExecutionContext::new(
        ClusterCancellationToken::new(),
        0,
        ClusterValidationPolicy::ValidateAllInputs,
    );
    let mut x = one(x0);
    solve_projected_first_order_dyn(&problem, &mut x, &mut workspace, &config, &ctx)
        .expect("a step");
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
