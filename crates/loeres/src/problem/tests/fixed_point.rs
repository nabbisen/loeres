//! The oracle and the curvature bounds over `Q32` (RFC 077 §4.2). Each refusal
//! test uses data that reaches its own site and no earlier one.

use crate::access::{MatrixView, VectorView, VectorViewMut};
use crate::error::SolverError;
use crate::problem::{BoxBounds, LinearInequalities, QuadraticObjective, QuadraticProgram};
use crate::scalar::{BaseScalar, Q32};

struct Program<'a, const F: u32> {
    q: MatrixView<'a, Q32<F>>,
    c: VectorView<'a, Q32<F>>,
    empty_a: MatrixView<'a, Q32<F>>,
    empty_b: VectorView<'a, Q32<F>>,
}

impl<'a, const F: u32> QuadraticObjective<Q32<F>> for Program<'a, F> {
    type Hessian = MatrixView<'a, Q32<F>>;
    type Linear = VectorView<'a, Q32<F>>;
    fn hessian(&self) -> &Self::Hessian {
        &self.q
    }
    fn linear_term(&self) -> &Self::Linear {
        &self.c
    }
}

impl<'a, const F: u32> BoxBounds<Q32<F>> for Program<'a, F> {
    type Bound = VectorView<'a, Q32<F>>;
    fn lower_bounds(&self) -> &Self::Bound {
        &self.c
    }
    fn upper_bounds(&self) -> &Self::Bound {
        &self.c
    }
}

impl<'a, const F: u32> LinearInequalities<Q32<F>> for Program<'a, F> {
    type Constraints = MatrixView<'a, Q32<F>>;
    type Rhs = VectorView<'a, Q32<F>>;
    fn constraint_matrix(&self) -> &Self::Constraints {
        &self.empty_a
    }
    fn constraint_rhs(&self) -> &Self::Rhs {
        &self.empty_b
    }
}

fn program<'a, const F: u32>(
    q: &'a [Q32<F>],
    c: &'a [Q32<F>],
) -> Result<Program<'a, F>, SolverError> {
    let n = c.len();
    Ok(Program {
        q: MatrixView::from_row_major(q, n, n)?,
        c: VectorView::from_slice(c),
        empty_a: MatrixView::from_row_major(&[], 0, n)?,
        empty_b: VectorView::from_slice(&[]),
    })
}

fn q<const F: u32>(value: f64) -> Q32<F> {
    let built = Q32::<F>::from_f64(value);
    assert!(built.is_ok(), "{value} is out of range");
    built.unwrap_or(Q32::zero())
}

/// F1's `Q = 100·vvᵀ`, `v = (1,1,-1,-1)`.
fn f1() -> [Q32<24>; 16] {
    let v = [1.0, 1.0, -1.0, -1.0];
    core::array::from_fn(|k| q(100.0 * v[k / 4] * v[k % 4]))
}

/// The partial sums pass 128, the end of `Q32<24>`'s range; the gradient is
/// zero.
#[test]
fn a_gradient_that_fits_is_exact_through_partial_sums_that_do_not() -> Result<(), SolverError> {
    let hessian = f1();
    let linear = [Q32::<24>::zero(); 4];
    let x = [q::<24>(1.0); 4];
    let mut grad = [q::<24>(9.0); 4];
    let result = program(&hessian, &linear)?.gradient_into(
        &VectorView::from_slice(&x),
        &mut VectorViewMut::from_slice_mut(&mut grad),
    );
    assert_eq!(result, Ok(()));
    assert_eq!(grad, [Q32::<24>::zero(); 4]);
    Ok(())
}

#[test]
fn a_gradient_that_does_not_fit_is_refused() -> Result<(), SolverError> {
    let hessian = [q::<24>(100.0)];
    let linear = [q::<24>(100.0)];
    for x in [1.0, -3.0] {
        let x = [q::<24>(x)];
        let mut grad = [Q32::<24>::zero()];
        let result = program(&hessian, &linear)?.gradient_into(
            &VectorView::from_slice(&x),
            &mut VectorViewMut::from_slice_mut(&mut grad),
        );
        assert_eq!(result, Err(SolverError::Overflow));
    }
    Ok(())
}

/// F5: `Q = 100·ones(4)` has `U = 400` in a type that ends at 128.
#[test]
fn a_curvature_bound_that_does_not_fit_is_refused() -> Result<(), SolverError> {
    let hessian = [q::<24>(100.0); 16];
    let linear = [Q32::<24>::zero(); 4];
    let problem = program(&hessian, &linear)?;
    assert_eq!(
        problem.curvature_bounds().err(),
        Some(SolverError::Overflow)
    );
    assert_eq!(problem.suggested_step_scale(), Err(SolverError::Overflow));
    Ok(())
}

/// Negative elements count by magnitude, including the one that has none.
#[test]
fn the_curvature_bound_adds_magnitudes() -> Result<(), SolverError> {
    let hessian = [q::<8>(2.0), q::<8>(-3.0), q::<8>(-3.0), q::<8>(2.0)];
    let linear = [Q32::<8>::zero(); 2];
    let bounds = program(&hessian, &linear)?.curvature_bounds()?;
    assert_eq!(bounds.lambda_max_upper, q::<8>(5.0));
    assert_eq!(bounds.lambda_max_lower, q::<8>(2.0));

    let extreme = [Q32::<8>::from_raw(i32::MIN)];
    let result = program(&extreme, &linear[..1])?.curvature_bounds();
    assert_eq!(result.err(), Some(SolverError::Overflow));
    Ok(())
}

/// `1/1000` is below one step of `Q32<8>`.
#[test]
fn a_suggested_step_that_rounds_to_zero_is_refused() -> Result<(), SolverError> {
    let hessian = [q::<8>(1000.0)];
    let linear = [Q32::<8>::zero()];
    assert_eq!(
        program(&hessian, &linear)?.suggested_step_scale(),
        Err(SolverError::NumericalDomain)
    );
    Ok(())
}
