//! RFC 078 §3.1: the semidefiniteness check refuses what it cannot judge, and
//! its verdict does not depend on the units `Q` is written in.

use crate::access::{MatrixView, require_positive_semidefinite};
use crate::error::{Fault, Input, InputFault, SolverError};
use crate::scalar::FloatScalar;

const MAX_N: usize = 5;
const CELLS: usize = MAX_N * MAX_N;

/// RFC 081 §7: what the check refuses.
fn not_semidefinite() -> SolverError {
    SolverError::InvalidInput(InputFault::new(
        Input::Matrix,
        Fault::NotPositiveSemidefinite,
    ))
}

/// RFC 081 Amendment 3: the refusal of the diagonal entry at `index`.
fn negative_diagonal(index: usize) -> SolverError {
    let fault = InputFault::new(Input::Matrix, Fault::NotPositiveSemidefinite);
    SolverError::InvalidInput(fault.at_entry(index, index))
}

fn verdict<S: FloatScalar>(q: &[S], n: usize) -> Result<(), SolverError> {
    let view = MatrixView::from_row_major(q, n, n)?;
    require_positive_semidefinite(&view, &mut [S::zero(); CELLS])
}

#[test]
fn a_matrix_whose_row_bound_underflows_is_refused() {
    assert_eq!(
        verdict(&[0.0, 1e-200, 1e-200, 0.0], 2),
        Err(not_semidefinite())
    );
}

#[test]
fn a_non_finite_element_is_refused_as_non_finite() {
    let at = |row, column| {
        let fault = InputFault::new(Input::Matrix, Fault::NotFinite);
        SolverError::NonFiniteInput(fault.at_entry(row, column))
    };
    // The first offending entry, row by row.
    for (q, row, column) in [
        ([f64::INFINITY, 0.0, 0.0, -5.0], 0, 0),
        ([1.0, f64::NEG_INFINITY, f64::NEG_INFINITY, 1.0], 0, 1),
        ([1.0, 0.0, 0.0, f64::NAN], 1, 1),
    ] {
        assert_eq!(verdict(&q, 2), Err(at(row, column)), "{q:?}");
    }
    assert_eq!(verdict(&[f64::NAN], 1), Err(at(0, 0)));
    assert_eq!(verdict(&[f32::INFINITY], 1), Err(at(0, 0)));
}

/// An elimination that would leave the range is a verdict, not `Overflow`.
#[test]
fn a_finite_matrix_is_never_answered_with_overflow() {
    for q in [
        [1e-300, 1e10, 1e10, 1e-300],
        [1e-300, f64::MAX, f64::MAX, 1e-300],
    ] {
        assert_eq!(verdict(&q, 2), Err(not_semidefinite()), "{q:?}");
    }
    let q = [f64::MAX, f64::MAX, f64::MAX, -f64::MAX];
    assert_eq!(verdict(&q, 2), Err(negative_diagonal(1)));
    assert_eq!(verdict(&[f64::MAX; 4], 2), Ok(()));
    assert_eq!(verdict(&[f64::from_bits(1); 4], 2), Ok(()));
}

/// Symmetric matrices with small integer entries, so that every scaling used
/// below is exact. Even draws are `AᵗA`, positive semidefinite of rank `rank`;
/// odd draws have entries of either sign and are mostly indefinite.
struct Draws {
    state: u64,
}

impl Draws {
    fn below(&mut self, bound: u64) -> u64 {
        self.state = self
            .state
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        (self.state >> 33) % bound
    }

    /// A value in `-7..=7`.
    fn entry(&mut self) -> i16 {
        i16::try_from(self.below(15)).map_or(0, |value| value - 7)
    }

    fn matrix(&mut self, draw: u32) -> ([i16; CELLS], usize) {
        let n = 2 + usize::try_from(self.below(MAX_N as u64 - 1)).unwrap_or(0);
        let rank = 1 + usize::try_from(self.below(n as u64)).unwrap_or(0);
        let mut factor = [0i16; CELLS];
        for value in &mut factor {
            *value = self.entry();
        }
        let mut q = [0i16; CELLS];
        for i in 0..n {
            for j in i..n {
                let value = if draw % 2 == 0 {
                    (0..rank)
                        .map(|r| factor[r * n + i] * factor[r * n + j])
                        .sum()
                } else {
                    self.entry()
                };
                q[i * n + j] = value;
                q[j * n + i] = value;
            }
        }
        (q, n)
    }
}

macro_rules! units_do_not_matter {
    ($name:ident, $t:ty, $exponents:expr) => {
        #[test]
        fn $name() {
            let mut draws = Draws { state: 0x078 };
            let (mut accepted, mut refused) = (0, 0);
            for draw in 0..2_000 {
                let (integers, n) = draws.matrix(draw);
                let q = integers.map(<$t>::from);
                let q = &q[..n * n];
                let unscaled = verdict(q, n);
                match unscaled {
                    Ok(()) => accepted += 1,
                    Err(_) => refused += 1,
                }
                for exponent in $exponents {
                    let factor: $t = if exponent < 0 { 0.5 } else { 2.0 };
                    let mut scaled = [0.0; CELLS];
                    for (to, &from) in scaled.iter_mut().zip(q) {
                        *to = (0..i32::abs(exponent)).fold(from, |value, _| value * factor);
                    }
                    assert_eq!(
                        verdict(&scaled[..n * n], n),
                        unscaled,
                        "2^{exponent} times {q:?}"
                    );
                }
            }
            // Both verdicts are exercised.
            assert!(accepted > 800 && refused > 800, "{accepted} {refused}");
        }
    };
}

units_do_not_matter!(
    the_verdict_does_not_depend_on_the_units_of_f64,
    f64,
    [500, -500, 1_000, -1_060]
);
units_do_not_matter!(
    the_verdict_does_not_depend_on_the_units_of_f32,
    f32,
    [60, -60, 110, -140]
);

/// RFC 080 G6: the check has a tolerance. This `Q` has the eigenvalue `-2e-8`
/// beside a largest entry of `1`, and passes.
#[test]
fn a_matrix_indefinite_by_less_than_the_tolerance_passes() {
    let q = [1.0, 0.0, 0.0, 0.0, 0.0, 2e-8, 0.0, 2e-8, 0.0];
    assert_eq!(verdict(&q, 3), Ok(()));
}

/// RFC 081 Amendment 3: the tolerance does not cover the diagonal.
#[test]
fn a_diagonal_entry_below_zero_is_refused_however_small() {
    // Far inside the tolerance of a matrix whose largest entry is 1.
    let q = [1.0, 0.0, 0.0, -1e-18];
    assert_eq!(verdict(&q, 2), Err(negative_diagonal(1)));
    assert_eq!(verdict(&q.map(|v| v as f32), 2), Err(negative_diagonal(1)));
    // Judged on the matrix as given: scaled by the units, this entry would
    // round to zero.
    let q = [f64::MAX, 0.0, 0.0, -f64::from_bits(1)];
    assert_eq!(verdict(&q, 2), Err(negative_diagonal(1)));
    // The first such entry.
    let q = [-1.0, 0.0, 0.0, -1.0];
    assert_eq!(verdict(&q, 2), Err(negative_diagonal(0)));
}

#[test]
fn a_negative_zero_on_the_diagonal_is_not_below_zero() {
    assert_eq!(verdict(&[-0.0], 1), Ok(()));
    assert_eq!(verdict(&[1.0, 0.0, 0.0, -0.0], 2), Ok(()));
}

#[test]
fn a_non_finite_element_is_named_before_a_negative_diagonal_entry() {
    let fault = InputFault::new(Input::Matrix, Fault::NotFinite).at_entry(1, 1);
    assert_eq!(
        verdict(&[-1.0, 0.0, 0.0, f64::NAN], 2),
        Err(SolverError::NonFiniteInput(fault))
    );
}
