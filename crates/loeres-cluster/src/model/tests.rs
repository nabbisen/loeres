use super::*;
use loeres::{Fault, Input, InputFault};

#[test]
fn workspace_rejects_zero_dimension() {
    assert_eq!(
        ClusterProjectedFirstOrderWorkspace::<f64>::new(0).err(),
        Some(SolverError::InvalidDimension(InputFault::new(
            Input::Variables,
            Fault::NotPositive
        )))
    );
}

#[test]
fn workspace_sizes_to_dimension() {
    let ws = ClusterProjectedFirstOrderWorkspace::<f64>::new(3).unwrap();
    assert_eq!(ws.dimension(), 3);
}

#[test]
fn workspace_reset_preserves_dimension() {
    let mut ws = ClusterProjectedFirstOrderWorkspace::<f64>::new(2).unwrap();
    ws.reset_for_entry();
    assert_eq!(ws.dimension(), 2);
}

// ---------------------------------------------------------------------------
// RFC 027 S1: the core quadratic-program contract over the **dynamic** backend.
//
// Imports `loeres` and `loeres-backend-std` only. The static-backend counterpart
// lives in `loeres-device`; neither side imports the other.
// ---------------------------------------------------------------------------

mod quadratic_program_contract {
    use loeres::{
        BoxBounds, Fault, HasInequalities, Input, InputFault, LinearInequalities, MatrixView,
        Objective, QuadraticObjective, QuadraticProgram, SolverError,
    };
    use loeres_backend_std::{DenseMatrix, DenseVector};

    /// `n = 2`, `m = 1`, runtime-dimensioned heap storage.
    struct DynamicProgram {
        q: DenseMatrix<f64>,
        c: DenseVector<f64>,
        lo: DenseVector<f64>,
        hi: DenseVector<f64>,
        a: DenseMatrix<f64>,
        b: DenseVector<f64>,
    }

    impl QuadraticObjective for DynamicProgram {
        type Hessian = DenseMatrix<f64>;
        fn hessian(&self) -> &Self::Hessian {
            &self.q
        }
        fn linear_term(&self) -> &[f64] {
            self.c.as_slice()
        }
    }

    impl BoxBounds for DynamicProgram {
        type Inequalities = HasInequalities;
        fn lower_bounds(&self) -> &[f64] {
            self.lo.as_slice()
        }
        fn upper_bounds(&self) -> &[f64] {
            self.hi.as_slice()
        }
    }

    impl LinearInequalities for DynamicProgram {
        type Constraints = DenseMatrix<f64>;
        fn constraint_matrix(&self) -> &Self::Constraints {
            &self.a
        }
        fn constraint_rhs(&self) -> &[f64] {
            self.b.as_slice()
        }
    }

    fn dynamic_program() -> Result<DynamicProgram, SolverError> {
        Ok(DynamicProgram {
            q: DenseMatrix::from_row_major_vec(2, 2, vec![2.0, 1.0, 1.0, 3.0])?,
            c: DenseVector::from_vec(vec![-1.0, 4.0])?,
            lo: DenseVector::from_vec(vec![-5.0, -5.0])?,
            hi: DenseVector::from_vec(vec![5.0, 5.0])?,
            a: DenseMatrix::from_row_major_vec(1, 2, vec![1.0, 1.0])?,
            b: DenseVector::from_vec(vec![1.0])?,
        })
    }

    fn assert_quadratic_program<T: QuadraticProgram>(_: &T) {}

    #[test]
    fn a_dynamic_backend_satisfies_the_contract() -> Result<(), SolverError> {
        let p = dynamic_program()?;
        assert_quadratic_program(&p);
        let shape = p.shape()?;
        assert_eq!((shape.variables, shape.constraints), (2, 1));
        Ok(())
    }

    #[test]
    fn the_oracle_writes_into_dense_storage() -> Result<(), SolverError> {
        let p = dynamic_program()?;
        let x = DenseVector::from_vec(vec![0.5, -2.0])?;
        let mut grad = DenseVector::from_vec(vec![f64::NAN; 2])?;
        p.gradient_into(x.as_slice(), grad.as_mut_slice())?;
        assert_eq!(grad.as_slice(), [-2.0, -1.5]);
        Ok(())
    }

    /// `DenseMatrix` rejects a zero-row shape at construction, so it cannot
    /// represent `m = 0`. This pins that fact rather than letting it be
    /// rediscovered in RFC 027 S3.
    #[test]
    fn a_dense_matrix_cannot_hold_zero_constraints() {
        assert_eq!(
            DenseMatrix::<f64>::from_row_major_vec(0, 2, Vec::new()).err(),
            Some(SolverError::InvalidDimension(InputFault::new(
                Input::Matrix,
                Fault::NotPositive
            )))
        );
    }

    /// The contract still expresses `m = 0` over a dynamic backend: the
    /// constraint storage is a separate associated type, so the core borrowed
    /// view over an empty slice serves.
    struct UnconstrainedDynamicProgram {
        inner: DynamicProgram,
        a: MatrixView<'static, f64>,
    }

    impl QuadraticObjective for UnconstrainedDynamicProgram {
        type Hessian = DenseMatrix<f64>;
        fn hessian(&self) -> &Self::Hessian {
            &self.inner.q
        }
        fn linear_term(&self) -> &[f64] {
            self.inner.c.as_slice()
        }
    }

    impl BoxBounds for UnconstrainedDynamicProgram {
        type Inequalities = HasInequalities;
        fn lower_bounds(&self) -> &[f64] {
            self.inner.lo.as_slice()
        }
        fn upper_bounds(&self) -> &[f64] {
            self.inner.hi.as_slice()
        }
    }

    impl LinearInequalities for UnconstrainedDynamicProgram {
        type Constraints = MatrixView<'static, f64>;
        fn constraint_matrix(&self) -> &Self::Constraints {
            &self.a
        }
        fn constraint_rhs(&self) -> &[f64] {
            &[]
        }
    }

    #[test]
    fn a_dynamic_program_without_inequalities_expresses_m_equals_zero() -> Result<(), SolverError> {
        const EMPTY: &[f64] = &[];
        let p = UnconstrainedDynamicProgram {
            inner: dynamic_program()?,
            a: MatrixView::from_row_major(EMPTY, 0, 2)?,
        };
        assert_quadratic_program(&p);
        let shape = p.shape()?;
        assert_eq!((shape.variables, shape.constraints), (2, 0));
        Ok(())
    }
}

#[test]
fn a_workspace_too_large_to_allocate_is_an_error_not_a_panic() {
    for dimension in [usize::MAX / 2, usize::MAX] {
        assert_eq!(
            ClusterProjectedFirstOrderWorkspace::<f64>::new(dimension).err(),
            Some(SolverError::InvalidDimension(InputFault::new(
                Input::Workspace,
                Fault::TooLarge
            )))
        );
    }
}
