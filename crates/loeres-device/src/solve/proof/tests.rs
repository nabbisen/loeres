use loeres::scalar::Q32;
use loeres::{AccumulateScalar, MatrixView, Narrowed};

use super::*;

fn proves<S: Scalar>(
    a: &[S],
    b: &[S],
    lower: &[S],
    upper: &[S],
    weights: &[S],
    tolerance: S,
) -> bool {
    let a = MatrixView::from_row_major(a, b.len(), lower.len()).unwrap();
    let claim = Claim {
        a: &a,
        b,
        lower,
        upper,
        tolerance,
    };
    claim.proves(|i| Ok(weights[i])).unwrap()
}

/// `x ≤ −1` and `x ≥ 1`, on `±10`.
fn opposite_rows<S: Scalar>(of: impl Fn(f64) -> S) {
    let a = [of(1.0), of(-1.0)];
    let b = [of(-1.0), of(-1.0)];
    let (lower, upper) = ([of(-10.0)], [of(10.0)]);
    let tolerance = of(0.001);
    let both = [of(1.0), of(1.0)];
    assert!(proves(&a, &b, &lower, &upper, &both, tolerance));
    // One row alone says nothing: it has points within the bounds.
    let one = [of(1.0), of(0.0)];
    assert!(!proves(&a, &b, &lower, &upper, &one, tolerance));
}

#[test]
fn opposite_rows_are_proved_over_each_type() {
    opposite_rows(|v| v);
    opposite_rows(|v| v as f32);
    opposite_rows(|v| Q32::<16>::from_f64(v).unwrap());
}

#[test]
fn a_column_that_underflows_claims_nothing() {
    // Feasible: the row says `x ≤ −1e100`, and the bounds are `±1e300`.
    let (a, b) = ([1e-200], [-1e-100]);
    let (lower, upper) = ([-1e300], [1e300]);
    let weight = 1e-150;
    // What the case is about: `a_j` computes as zero, and `φ` as `1e-250`.
    assert_eq!(a[0] * weight, 0.0);
    assert!(-(weight * b[0]) > 0.0);
    assert!(!proves(&a, &b, &lower, &upper, &[weight], 0.0));

    let (a, b) = ([1e-30_f32], [-1e-20_f32]);
    let (lower, upper) = ([-1e30_f32], [1e30_f32]);
    assert_eq!(a[0] * 1e-20_f32, 0.0);
    assert!(!proves(&a, &b, &lower, &upper, &[1e-20], 0.0));
}

#[test]
fn a_contradiction_within_the_tolerance_is_not_claimed() {
    // `x ≤ 0.5` and `x ≥ 0.5 + 1e-6` (RFC 081 §0.9).
    let (a, b) = ([1.0, -1.0], [0.5, -0.5 - 1e-6]);
    let (lower, upper) = ([-1.0], [1.0]);
    assert!(proves(&a, &b, &lower, &upper, &[1.0, 1.0], 1e-10));
    assert!(!proves(&a, &b, &lower, &upper, &[1.0, 1.0], 1e-4));
}

#[test]
fn a_set_that_touches_the_box_is_not_claimed() {
    let a = [-1.0, -1.0];
    let (lower, upper) = ([-1.0, -1.0], [1.0, 1.0]);
    // `x0 + x1 ≥ 2` holds at the corner `(1, 1)` alone; `≥ 2.5` nowhere.
    assert!(!proves(&a, &[-2.0], &lower, &upper, &[1.0], 0.0));
    assert!(proves(&a, &[-2.5], &lower, &upper, &[1.0], 0.0));
}

#[test]
fn a_weight_that_is_no_weight_claims_nothing() {
    let (a, b) = ([1.0, -1.0], [-1.0, -1.0]);
    let (lower, upper) = ([-10.0], [10.0]);
    for bad in [-1.0, f64::NAN, f64::INFINITY] {
        assert!(!proves(&a, &b, &lower, &upper, &[1.0, bad], 0.0));
    }
    // `φ` leaves the range: not a proof, and not an error.
    let huge = [f64::MAX, f64::MAX];
    assert!(!proves(&a, &b, &lower, &upper, &huge, 0.0));
}

#[test]
fn what_does_not_fit_a_fixed_point_type_claims_nothing() {
    // `Q32<28>` holds values below 8.
    let of = |v: f64| Q32::<28>::from_f64(v).unwrap();
    let a = [of(1.0), of(-1.0)];
    let b = [of(-4.0), of(-4.0)];
    let (lower, upper) = ([of(-7.0)], [of(7.0)]);
    let zero = of(0.0);
    // `φ = 8 λ`.
    assert!(proves(&a, &b, &lower, &upper, &[of(0.5), of(0.5)], zero));
    assert!(!proves(&a, &b, &lower, &upper, &[of(1.0), of(1.0)], zero));
}

#[test]
fn over_fixed_point_the_narrowing_of_a_column_is_allowed_for() {
    // `a = (0.5, 0.5)` with weights of one step: each `a_j λ` is half a step,
    // so a column narrows to a whole one.
    let step = Q32::<16>::from_raw(1);
    let half = Q32::<16>::from_f64(0.5).unwrap();
    let a = [half];
    let b = [Q32::<16>::from_raw(1 << 15)];
    // Feasible: `0.5 x ≤ 0.5` on `[1, 1]`.
    let (lower, upper) = (
        [Q32::<16>::from_raw(1 << 16)],
        [Q32::<16>::from_raw(1 << 16)],
    );
    let zero = Q32::<16>::from_raw(0);
    let column = <Q32<16> as AccumulateScalar>::wide_add_product(
        <Q32<16> as AccumulateScalar>::widen(zero),
        half,
        step,
    );
    assert_eq!(
        <Q32<16> as AccumulateScalar>::narrow(column),
        Narrowed::Within(step)
    );
    assert!(!proves(&a, &b, &lower, &upper, &[step], zero));
}

/// A generator of pseudo-random numbers, the same at every run.
struct Numbers(u64);

impl Numbers {
    /// A number in `(0, 1]` of 20 bits, so that a sum of a few is exact.
    fn short(&mut self) -> f64 {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        ((self.0 >> 44) + 1) as f64 / f64::from(1_u32 << 20)
    }
}

/// `φ` above the tolerance term and nothing else: the test without its
/// allowances, in the same arithmetic.
fn bare(a: &[f64], b: &[f64], lower: &[f64], upper: &[f64], weights: &[f64]) -> bool {
    let n = lower.len();
    let mut phi = 0.0;
    for j in 0..n {
        let mut column = 0.0;
        for (i, &w) in weights.iter().enumerate() {
            column += a[i * n + j] * w;
        }
        phi += column * if column >= 0.0 { lower[j] } else { upper[j] };
    }
    for (&w, &bi) in weights.iter().zip(b) {
        phi -= w * bi;
    }
    phi > 0.0
}

#[test]
fn without_the_rounding_term_feasible_systems_are_claimed_empty() {
    const N: usize = 4;
    const M: usize = 3;
    let mut numbers = Numbers(1);
    let (lower, upper) = ([-1.0; N], [1.0; N]);
    let mut wrong_without = 0;
    for _ in 0..2000 {
        // Rows that the corner `(−1, …, −1)` meets exactly, so each system has
        // a point, and `φ` is exactly zero for every set of weights.
        let mut a = [0.0; M * N];
        let mut b = [0.0; M];
        for i in 0..M {
            for j in 0..N {
                a[i * N + j] = numbers.short();
                b[i] -= a[i * N + j];
            }
        }
        let weights = [
            numbers.short(),
            numbers.short() * 1e3,
            numbers.short() / 3.0,
        ];
        assert!(!proves(&a, &b, &lower, &upper, &weights, 0.0));
        wrong_without += u32::from(bare(&a, &b, &lower, &upper, &weights));
    }
    assert!(wrong_without > 100, "{wrong_without}");
}

#[test]
fn the_sweeps_that_test_are_64_128_256_and_the_last() {
    let run = |cap: u32| {
        let mut schedule = Schedule::new(cap);
        let mut remembered = std::vec::Vec::new();
        let mut tested = std::vec::Vec::new();
        for sweep in 1..=cap {
            match schedule.due(sweep) {
                Due::Test => tested.push(sweep),
                Due::Remember => remembered.push(sweep),
                Due::Nothing => {}
            }
        }
        (remembered, tested)
    };
    assert_eq!(run(20), (vec![], vec![20]));
    assert_eq!(run(32), (vec![], vec![32]));
    assert_eq!(run(48), (vec![32], vec![48]));
    assert_eq!(run(64), (vec![32], vec![64]));
    assert_eq!(run(100), (vec![32], vec![64, 100]));
    assert_eq!(run(600), (vec![32], vec![64, 128, 256, 512, 600]));
}

#[test]
fn the_growth_of_the_multipliers_is_tried_and_the_first_proof_kept() {
    // `x ≤ −1`, `x ≥ 1`, and a third row, `x ≤ 100`, that keeps an old price.
    let data = [1.0, -1.0, 1.0];
    let a = MatrixView::from_row_major(&data, 3, 1).unwrap();
    let claim = Claim {
        a: &a,
        b: &[-1.0, -1.0, 100.0],
        lower: &[-10.0],
        upper: &[10.0],
        tolerance: 1e-10,
    };
    let multipliers = [5.0, 5.0, 1000.0];
    let mut kept = [0.0, 0.0, 1000.0];
    assert!(!claim.proves(|i| Ok(multipliers[i])).unwrap());
    assert!(claim.test(&multipliers, &mut kept, false).unwrap());
    assert_eq!(kept, [5.0, 5.0, 0.0]);

    // A proof already found is left alone, whatever this test finds.
    let others = [7.0, 7.0, 0.0];
    assert!(claim.test(&others, &mut kept, true).unwrap());
    copy_unless(&others, &mut kept, true);
    assert_eq!(kept, [5.0, 5.0, 0.0]);

    // With nothing proved, the multipliers are remembered.
    let none = [1.0, 0.0, 0.0];
    let mut kept = [0.0; 3];
    assert!(!claim.test(&none, &mut kept, false).unwrap());
    assert_eq!(kept, none);
}
