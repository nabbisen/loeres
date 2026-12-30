//! The projection meets the rows it holds (RFC 081 §0.7). Without that, the
//! first two of these stop short of a row by more than `projection_tolerance`,
//! the row has no price, and a right point is not `converged`.

use super::*;
use crate::solve::solve_constrained;

struct Known<const N: usize, const M: usize, const NN: usize, const MN: usize> {
    q: FixedMatrix<f64, N, N, NN>,
    c: FixedVector<f64, N>,
    lo: FixedVector<f64, N>,
    hi: FixedVector<f64, N>,
    a: FixedMatrix<f64, M, N, MN>,
    b: FixedVector<f64, M>,
}

impl<const N: usize, const M: usize, const NN: usize, const MN: usize> QuadraticObjective
    for Known<N, M, NN, MN>
{
    type Hessian = FixedMatrix<f64, N, N, NN>;
    fn hessian(&self) -> &Self::Hessian {
        &self.q
    }
    fn linear_term(&self) -> &[f64] {
        self.c.as_slice()
    }
}
impl<const N: usize, const M: usize, const NN: usize, const MN: usize> BoxBounds
    for Known<N, M, NN, MN>
{
    type Inequalities = loeres::HasInequalities;
    fn lower_bounds(&self) -> &[f64] {
        self.lo.as_slice()
    }
    fn upper_bounds(&self) -> &[f64] {
        self.hi.as_slice()
    }
}
impl<const N: usize, const M: usize, const NN: usize, const MN: usize> LinearInequalities
    for Known<N, M, NN, MN>
{
    type Constraints = FixedMatrix<f64, M, N, MN>;
    fn constraint_matrix(&self) -> &Self::Constraints {
        &self.a
    }
    fn constraint_rhs(&self) -> &[f64] {
        self.b.as_slice()
    }
}

/// From the origin, at `tolerance = projection_tolerance = 1e-10` and a step of
/// one over the largest row sum of `Q`, the solve is `converged` at `best`, the
/// minimum.
fn confirmed<const N: usize, const M: usize, const NN: usize, const MN: usize>(
    problem: &Known<N, M, NN, MN>,
    largest_row_sum: f64,
    best: [f64; N],
) -> Result<(), SolverError> {
    let mut x = FixedVector::from_array([0.0; N]);
    let step = Step::Uniform(1.0 / largest_row_sum);
    let report = solve_constrained(
        problem,
        &mut x,
        &mut ConstrainedWorkspace::<f64, N, M>::filled(0.0),
        &ConstrainedConfig::new(step, 1e-10, 1e-10),
        TimingMode::EarlyExitAllowed,
    )?;
    assert_eq!(
        report.status(),
        SolveStatus::Converged,
        "{:?}",
        x.as_slice()
    );
    for (x, best) in x.as_slice().iter().zip(best) {
        assert!((x - best).abs() < 1e-8, "{x} for {best}");
    }
    Ok(())
}

/// Some coefficients are near `1e-6`, beside ones near 1.
#[test]
fn coefficients_near_1e_6_beside_ones_near_1() -> Result<(), SolverError> {
    confirmed(
        &Known::<4, 3, 16, 12> {
            q: FixedMatrix::from_row_major_array([
                1.04, -0.02, 0.1, -0.1, -0.02, 1.01, -0.05, 0.05, 0.1, -0.05, 1.25, -0.25, -0.1,
                0.05, -0.25, 1.25,
            ]),
            c: FixedVector::from_array([-0.46399849, -1.29299916, 2.015, -0.02499985]),
            lo: FixedVector::from_array([-2.0; 4]),
            hi: FixedVector::from_array([2.0; 4]),
            a: FixedMatrix::from_row_major_array([
                -9e-7, -6e-7, -1.0, 0.4, -0.3, 0.6, 0.5, -3e-7, -7e-7, -3e-7, -0.9, 0.3,
            ]),
            b: FixedVector::from_array([0.25999886, 0.17000018, 0.26999928]),
        },
        1.65,
        [0.6, 1.0, -0.5, -0.6],
    )
}

/// Two rows about 10% from parallel.
#[test]
fn rows_ten_per_cent_from_parallel() -> Result<(), SolverError> {
    confirmed(
        &Known::<3, 2, 9, 6> {
            q: FixedMatrix::from_row_major_array([1.09, 0.0, 0.03, 0.0, 1.0, 0.0, 0.03, 0.0, 1.01]),
            c: FixedVector::from_array([2.7514, -2.5308, 2.3346]),
            lo: FixedVector::from_array([-2.0; 3]),
            hi: FixedVector::from_array([2.0; 3]),
            a: FixedMatrix::from_row_major_array([-1.0, 0.7, -0.5, -0.952, 0.809, -0.443]),
            b: FixedVector::from_array([0.46, 0.451]),
        },
        1.12,
        [0.2, 0.3, -0.9],
    )
}

/// `x₀ + 0.9x₁ + 0.8x₂ = −0.65`, as two rows.
#[test]
fn an_equality_written_as_two_rows() -> Result<(), SolverError> {
    confirmed(
        &Known::<3, 2, 9, 6> {
            q: FixedMatrix::from_row_major_array([1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0]),
            c: FixedVector::from_array([-0.9, -0.49, -0.88]),
            lo: FixedVector::from_array([-2.0; 3]),
            hi: FixedVector::from_array([2.0; 3]),
            a: FixedMatrix::from_row_major_array([1.0, 0.9, 0.8, -1.0, -0.9, -0.8]),
            b: FixedVector::from_array([-0.65, 0.65]),
        },
        1.0,
        [-0.2, -0.5, 0.0],
    )
}
