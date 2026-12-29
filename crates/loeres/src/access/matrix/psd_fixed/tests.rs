use super::require_positive_semidefinite_fixed;
use crate::access::MatrixView;
use crate::error::{Fault, Input, InputFault, SolverError};
use crate::scalar::Q32;

fn verdict<const F: u32>(values: &[f64], n: usize) -> Result<(), SolverError> {
    let data: Vec<Q32<F>> = values
        .iter()
        .map(|&v| Q32::<F>::from_f64(v).unwrap())
        .collect();
    let matrix = MatrixView::from_row_major(&data, n, n).unwrap();
    let mut workspace = vec![0.0; n * n];
    require_positive_semidefinite_fixed(&matrix, &mut workspace)
}

/// RFC 081 §7: what the check refuses.
fn not_semidefinite() -> SolverError {
    SolverError::InvalidInput(InputFault::new(
        Input::Matrix,
        Fault::NotPositiveSemidefinite,
    ))
}

/// RFC 077 F2: the float check accepted both over `Q32<16>`, one because a
/// square rounded to zero and one because a square clamped.
#[test]
fn the_two_indefinite_matrices_of_f2_are_refused() {
    let refused = Err(not_semidefinite());
    assert_eq!(verdict::<16>(&[0.0, 0.003, 0.003, 0.0], 2), refused);
    assert_eq!(verdict::<16>(&[1.0, 200.0, 200.0, 32767.999], 2), refused);
}

#[test]
fn definite_and_singular_matrices_are_accepted() {
    assert_eq!(verdict::<16>(&[1.0, 0.0, 0.0, 1.0], 2), Ok(()));
    assert_eq!(verdict::<16>(&[0.0; 4], 2), Ok(()));
    assert_eq!(verdict::<16>(&[1.0, 1.0, 1.0, 1.0], 2), Ok(()));
    // F5's matrix: rank one, and large for its type.
    assert_eq!(verdict::<24>(&[100.0; 16], 4), Ok(()));
}

/// RFC 081 Amendment 3: the refusal of the diagonal entry at `index`.
fn negative_diagonal(index: usize) -> SolverError {
    let fault = InputFault::new(Input::Matrix, Fault::NotPositiveSemidefinite);
    SolverError::InvalidInput(fault.at_entry(index, index))
}

/// `τ` for a `1×1` matrix is one unit: zero is accepted, `-τ` is not.
#[test]
fn the_shift_is_the_boundary() {
    let unit = 2f64.powi(-16);
    assert_eq!(verdict::<16>(&[0.0], 1), Ok(()));
    assert_eq!(verdict::<16>(&[-unit], 1), Err(negative_diagonal(0)));
}

/// RFC 081 Amendment 3: `τ` does not cover the diagonal. Here it is two units,
/// and the shifted factorization would accept one unit below zero.
#[test]
fn a_diagonal_entry_below_zero_is_refused_however_small() {
    let unit = 2f64.powi(-16);
    assert_eq!(
        verdict::<16>(&[1.0, 0.0, 0.0, -unit], 2),
        Err(negative_diagonal(1))
    );
}

#[test]
fn shape_and_workspace_are_checked() {
    let data = [Q32::<16>::from_raw(0); 6];
    let oblong = MatrixView::from_row_major(&data, 2, 3).unwrap();
    assert_eq!(
        require_positive_semidefinite_fixed(&oblong, &mut [0.0; 9]),
        Err(SolverError::InvalidDimension(InputFault::new(
            Input::Matrix,
            Fault::NotSquare
        )))
    );
    let square = MatrixView::from_row_major(&data[..4], 2, 2).unwrap();
    assert_eq!(
        require_positive_semidefinite_fixed(&square, &mut [0.0; 3]),
        Err(SolverError::WorkspaceTooSmall)
    );
}

fn lcg(seed: u64) -> impl FnMut() -> f64 {
    let mut state = seed;
    move || {
        state = state
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        ((state >> 11) as f64) / ((1u64 << 53) as f64)
    }
}

/// `BᵀB` for a random `rank × n` `B`, scaled to fit `Q32<frac_bits>`.
fn rank_deficient(
    next: &mut impl FnMut() -> f64,
    n: usize,
    rank: usize,
    frac_bits: u32,
) -> Vec<f64> {
    let range = 2f64.powi(31 - frac_bits as i32);
    let scale = (range / (2.0 * n as f64)).sqrt().min(1.0);
    let b: Vec<f64> = (0..rank * n)
        .map(|_| (next() * 2.0 - 1.0) * scale)
        .collect();
    let mut q = vec![0.0; n * n];
    for i in 0..n {
        for j in 0..n {
            q[i * n + j] = (0..rank).map(|r| b[r * n + i] * b[r * n + j]).sum();
        }
    }
    q
}

/// Returns `(semidefinite refused, indefinite accepted, trials)`.
fn differential<const F: u32>(seed: u64) -> (usize, usize, usize) {
    let mut next = lcg(seed);
    let (mut refused, mut accepted, mut trials) = (0, 0, 0);
    for n in [2, 3, 5, 8, 12] {
        let tau = (n as f64) * 2f64.powi(-(F as i32));
        for _ in 0..200 {
            let rank = 1 + (next() * (n - 1) as f64) as usize;
            let semidefinite = rank_deficient(&mut next, n, rank, F);
            if verdict::<F>(&semidefinite, n).is_err() {
                refused += 1;
            }
            // The same bound with the diagonal left alone, so that the
            // factorization decides: since RFC 081 Amendment 3 a shifted entry
            // below zero is refused before it. The first 2×2 minor is negative.
            let mut crossed = semidefinite.clone();
            let off = crossed[0] + crossed[n + 1] + 3.0 * tau;
            crossed[1] = off;
            crossed[n] = off;
            // `λ_min = -3τ` before rounding, which moves it by at most `τ/2`.
            let mut shifted = semidefinite;
            for i in 0..n {
                shifted[i * n + i] -= 3.0 * tau;
            }
            for indefinite in [shifted, crossed] {
                if verdict::<F>(&indefinite, n).is_ok() {
                    accepted += 1;
                }
                trials += 1;
            }
        }
    }
    (refused, accepted, trials)
}

/// RFC 077 §8.3.
#[test]
fn random_rank_deficient_matrices_and_their_indefinite_shifts() {
    for (frac_bits, (refused, accepted, trials)) in [
        (2, differential::<2>(0x077A)),
        (8, differential::<8>(0x077B)),
        (16, differential::<16>(0x077C)),
        (24, differential::<24>(0x077D)),
        (30, differential::<30>(0x077E)),
    ] {
        println!(
            "Q32<{frac_bits}>: {} rank-deficient matrices, {refused} refused; \
             {trials} with λ_min < -2τ, {accepted} accepted",
            trials / 2
        );
        assert_eq!((refused, accepted), (0, 0), "Q32<{frac_bits}>");
    }
}
