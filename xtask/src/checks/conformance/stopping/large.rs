//! Larger strictly convex problems with rows, whose minimum is known: they
//! still converge.
//!
//! The prices of the rows come from the projection's multipliers, so they are
//! only as exact as `projection_tolerance`. With it equal to `tolerance`, some
//! of these sit within `3e-10` of their minimum and are not `converged`; a
//! tighter one lets every one pass.

use loeres::{
    BoxBounds, ConstrainedConfig, HasInequalities, LinearInequalities, QuadraticObjective,
    SolveStatus, Step,
};
use loeres_backend_std::{DenseMatrix, DenseVector};
use loeres_cluster::{
    ClusterCancellationToken, ClusterExecutionContext, ClusterValidationPolicy,
    ConstrainedWorkspace,
};

use super::Draw;

const N: usize = 300;
const M: usize = 20;

/// `Q` is a diagonal in `[1, 2]` and three rank-one couplings; half the rows
/// are at their limit at the minimum, with a price.
struct Known {
    q: DenseMatrix<f64>,
    c: Vec<f64>,
    a: DenseMatrix<f64>,
    b: Vec<f64>,
    lo: Vec<f64>,
    hi: Vec<f64>,
}

fn known(seed: u64) -> (Known, Vec<f64>) {
    let mut draw = Draw(seed.wrapping_mul(2_654_435_761).wrapping_add(300));
    let scale = (N as f64).sqrt();
    let couplings: Vec<Vec<f64>> = (0..3)
        .map(|_| (0..N).map(|_| draw.gauss() / scale).collect())
        .collect();
    let mut q = vec![0.0; N * N];
    for i in 0..N {
        for j in 0..=i {
            let mut sum: f64 = couplings.iter().map(|v| v[i] * v[j]).sum();
            if i == j {
                sum += 1.0 + draw.unit();
            }
            q[i * N + j] = sum;
            q[j * N + i] = sum;
        }
    }
    let best: Vec<f64> = (0..N).map(|_| 2.0 * draw.unit() - 1.0).collect();
    let a: Vec<f64> = (0..M * N).map(|_| draw.gauss()).collect();
    let price: Vec<f64> = (0..M)
        .map(|i| {
            if i < M / 2 {
                0.5 + 1.5 * draw.unit()
            } else {
                0.0
            }
        })
        .collect();
    let b = (0..M)
        .map(|i| {
            let at: f64 = (0..N).map(|j| a[i * N + j] * best[j]).sum();
            if price[i] > 0.0 { at } else { at + 1.0 }
        })
        .collect();
    // The gradient at the minimum is cancelled by the rows' prices.
    let c = (0..N)
        .map(|j| {
            let gradient: f64 = (0..N).map(|k| q[j * N + k] * best[k]).sum();
            let rows: f64 = (0..M).map(|i| a[i * N + j] * price[i]).sum();
            -gradient - rows
        })
        .collect();
    let matrix = |rows, values| {
        DenseMatrix::from_row_major_vec(rows, N, values).unwrap_or_else(|e| panic!("{e:?}"))
    };
    let problem = Known {
        q: matrix(N, q),
        c,
        a: matrix(M, a),
        b,
        lo: vec![-2.0; N],
        hi: vec![2.0; N],
    };
    (problem, best)
}

impl QuadraticObjective for Known {
    type Hessian = DenseMatrix<f64>;
    fn hessian(&self) -> &DenseMatrix<f64> {
        &self.q
    }
    fn linear_term(&self) -> &[f64] {
        &self.c
    }
}

impl BoxBounds for Known {
    type Inequalities = HasInequalities;
    fn lower_bounds(&self) -> &[f64] {
        &self.lo
    }
    fn upper_bounds(&self) -> &[f64] {
        &self.hi
    }
}

impl LinearInequalities for Known {
    type Constraints = DenseMatrix<f64>;
    fn constraint_matrix(&self) -> &DenseMatrix<f64> {
        &self.a
    }
    fn constraint_rhs(&self) -> &[f64] {
        &self.b
    }
}

/// The status of the solve of `seed`'s problem, and how far from the minimum
/// its point is.
fn solve(seed: u64, projection_tolerance: f64) -> (SolveStatus, f64) {
    let (problem, best) = known(seed);
    // Each row of `Q` sums to less than 5.
    let mut config = ConstrainedConfig::new(Step::Uniform(0.2), 1e-8, projection_tolerance);
    config.max_iterations = 500;
    let mut x = DenseVector::from_vec(vec![0.0; N]).unwrap_or_else(|e| panic!("{e:?}"));
    let mut workspace = ConstrainedWorkspace::new(N, M).unwrap_or_else(|e| panic!("{e:?}"));
    let context = ClusterExecutionContext::new(
        ClusterCancellationToken::new(),
        0,
        ClusterValidationPolicy::ValidateAllInputs,
    );
    let record =
        loeres_cluster::solve_constrained(&problem, &mut x, &mut workspace, &config, &context)
            .unwrap_or_else(|error| panic!("{error:?}"));
    let away = x
        .as_slice()
        .iter()
        .zip(&best)
        .map(|(x, best)| (x - best).abs())
        .fold(0.0, f64::max);
    (record.report().status(), away)
}

#[test]
fn three_hundred_variables_with_rows_still_converge() {
    for seed in 0..5 {
        for (projection_tolerance, every_one) in [(1e-8, false), (1e-11, true)] {
            let (status, away) = solve(seed, projection_tolerance);
            let what = format!("seed {seed}, projection_tolerance {projection_tolerance:e}");
            println!("{what}: {status:?}, {away:e} from the minimum");
            assert!(away <= 1e-6, "{what}: {away}");
            if every_one {
                assert_eq!(status, SolveStatus::Converged, "{what}");
            }
        }
    }
}
