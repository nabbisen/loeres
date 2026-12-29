//! What an objective tells the test of `converged` (RFC 081 §3).

use crate::access::MatrixView;
use crate::error::SolverError;
use crate::problem::{Objective, QuadraticObjective, SlopeFact, SlopeQuery};
use crate::scalar::{AccumulateScalar, BaseScalar};

struct Program<'a, S: BaseScalar> {
    q: MatrixView<'a, S>,
    c: &'a [S],
}

impl<'a, S: AccumulateScalar> QuadraticObjective for Program<'a, S> {
    type Hessian = MatrixView<'a, S>;
    fn hessian(&self) -> &Self::Hessian {
        &self.q
    }
    fn linear_term(&self) -> &[S] {
        self.c
    }
}

#[test]
fn a_quadratic_answers_with_its_diagonal_and_linear_term() -> Result<(), SolverError> {
    let q = [2.0, -1.0, -1.0, 3.0];
    let p = Program {
        q: MatrixView::from_row_major(&q, 2, 2)?,
        c: &[5.0, -7.0],
    };
    assert_eq!(
        p.slope_facts(SlopeQuery::Rate { variable: 1 })?,
        SlopeFact::Quadratic {
            curvature: 3.0,
            linear: -7.0
        }
    );
    // The kernel has the derivative from the gradient.
    let point = [1.0, 1.0];
    assert_eq!(
        p.slope_facts(SlopeQuery::Value {
            variable: 0,
            point: &point
        })?,
        SlopeFact::Unknown
    );
    Ok(())
}

/// `|c_j| + Σ_k |Q_jk x_k|`, whatever the signs.
#[test]
fn the_term_sizes_of_a_quadratic_are_of_the_terms_and_not_of_their_sum() -> Result<(), SolverError>
{
    let q = [2.0, -1.0, -1.0, 3.0];
    let p = Program {
        q: MatrixView::from_row_major(&q, 2, 2)?,
        c: &[5.0, -7.0],
    };
    let mut sizes = [0.0; 2];
    let answer = p.slope_facts(SlopeQuery::TermSizes {
        point: &[-10.0, 100.0],
        sizes: &mut sizes,
    })?;
    assert_eq!(answer, SlopeFact::Written);
    assert_eq!(sizes, [5.0 + 20.0 + 100.0, 7.0 + 10.0 + 300.0]);
    Ok(())
}

#[test]
fn a_custom_objective_knows_nothing() -> Result<(), SolverError> {
    struct Custom;
    impl Objective for Custom {
        type Scalar = f64;
        fn variables(&self) -> usize {
            1
        }
        fn gradient_into(&self, _: &[f64], _: &mut [f64]) -> Result<(), SolverError> {
            Ok(())
        }
    }
    let mut sizes = [0.0];
    for query in [
        SlopeQuery::Rate { variable: 0 },
        SlopeQuery::Value {
            variable: 0,
            point: &[0.0],
        },
        SlopeQuery::TermSizes {
            point: &[0.0],
            sizes: &mut sizes,
        },
    ] {
        assert_eq!(Custom.slope_facts(query)?, SlopeFact::Unknown);
    }
    Ok(())
}

/// A unit is `epsilon` of the magnitude over floating point.
#[test]
fn the_rounding_allowance_of_a_float_grows_with_the_magnitude() {
    assert_eq!(
        <f64 as AccumulateScalar>::rounding_allowance(3.0, 8),
        24.0 * f64::EPSILON
    );
    assert_eq!(
        <f32 as AccumulateScalar>::rounding_allowance(0.5, 64),
        32.0 * f32::EPSILON
    );
    assert_eq!(<f64 as AccumulateScalar>::rounding_allowance(0.0, 8), 0.0);
}

/// A unit is one step over fixed point, whatever the magnitude.
#[cfg(feature = "fixed-point-hooks")]
#[test]
fn the_rounding_allowance_of_fixed_point_is_steps() {
    use crate::scalar::Q32;
    type Q = Q32<16>;
    for magnitude in [0, 1, i32::MAX] {
        let allowance = <Q as AccumulateScalar>::rounding_allowance(Q::from_raw(magnitude), 8);
        assert_eq!(allowance, Q::from_raw(8));
    }
    let past = <Q as AccumulateScalar>::rounding_allowance(Q::from_raw(0), u32::MAX);
    assert_eq!(past, Q::from_raw(i32::MAX));
}
