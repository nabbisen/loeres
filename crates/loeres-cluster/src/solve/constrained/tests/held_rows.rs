//! The projection meets the rows it holds (RFC 081 §0.7). Without that, the
//! first two of these stop short of a row by more than `projection_tolerance`,
//! the row has no price, and a right point is not `converged`.

use loeres::{ConstrainedConfig, SolveStatus, SolverError, Step};
use loeres_backend_std::DenseMatrix;

use super::super::{ConstrainedWorkspace, solve_constrained};
use super::{Qp, dv, scan};

/// From the origin, at `tolerance = projection_tolerance = 1e-10` and a step of
/// one over the largest row sum of `Q`, the solve over the box `±2` is
/// `converged` at `best`, the minimum.
fn confirmed(
    q: &[f64],
    c: &[f64],
    a: &[f64],
    b: &[f64],
    largest_row_sum: f64,
    best: &[f64],
) -> Result<(), SolverError> {
    let (n, m) = (c.len(), b.len());
    let problem = Qp {
        q: DenseMatrix::from_row_major_vec(n, n, q.to_vec()).unwrap(),
        c: dv(c),
        lo: dv(&vec![-2.0; n]),
        hi: dv(&vec![2.0; n]),
        a: DenseMatrix::from_row_major_vec(m, n, a.to_vec()).unwrap(),
        b: dv(b),
    };
    let mut x = dv(&vec![0.0; n]);
    let step = Step::Uniform(1.0 / largest_row_sum);
    let config = ConstrainedConfig::new(step, 1e-10, 1e-10);
    let mut workspace = ConstrainedWorkspace::new(n, m)?;
    let record = solve_constrained(&problem, &mut x, &mut workspace, &config, &scan())?;
    let status = record.report().status();
    assert_eq!(status, SolveStatus::Converged, "{:?}", x.as_slice());
    for (x, best) in x.as_slice().iter().zip(best) {
        assert!((x - best).abs() < 1e-8, "{x} for {best}");
    }
    Ok(())
}

/// Some coefficients are near `1e-6`, beside ones near 1.
#[test]
fn coefficients_near_1e_6_beside_ones_near_1() -> Result<(), SolverError> {
    confirmed(
        &[
            1.04, -0.02, 0.1, -0.1, -0.02, 1.01, -0.05, 0.05, 0.1, -0.05, 1.25, -0.25, -0.1, 0.05,
            -0.25, 1.25,
        ],
        &[-0.46399849, -1.29299916, 2.015, -0.02499985],
        &[
            -9e-7, -6e-7, -1.0, 0.4, -0.3, 0.6, 0.5, -3e-7, -7e-7, -3e-7, -0.9, 0.3,
        ],
        &[0.25999886, 0.17000018, 0.26999928],
        1.65,
        &[0.6, 1.0, -0.5, -0.6],
    )
}

/// Two rows about 10% from parallel.
#[test]
fn rows_ten_per_cent_from_parallel() -> Result<(), SolverError> {
    confirmed(
        &[1.09, 0.0, 0.03, 0.0, 1.0, 0.0, 0.03, 0.0, 1.01],
        &[2.7514, -2.5308, 2.3346],
        &[-1.0, 0.7, -0.5, -0.952, 0.809, -0.443],
        &[0.46, 0.451],
        1.12,
        &[0.2, 0.3, -0.9],
    )
}

/// `x₀ + 0.9x₁ + 0.8x₂ = −0.65`, as two rows.
#[test]
fn an_equality_written_as_two_rows() -> Result<(), SolverError> {
    confirmed(
        &[1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0],
        &[-0.9, -0.49, -0.88],
        &[1.0, 0.9, 0.8, -1.0, -0.9, -0.8],
        &[-0.65, 0.65],
        1.0,
        &[-0.2, -0.5, 0.0],
    )
}
