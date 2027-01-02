use loeres::scalar::Q32;
use loeres::{AccumulateScalar, MatrixView, Narrowed};

use super::*;
use crate::runtime::{ClusterCancellationToken, ClusterValidationPolicy};
use crate::solve::ClusterExecutionContext;

/// A context with no deadline and no work limit.
fn unlimited() -> ClusterExecutionContext {
    ClusterExecutionContext::new(
        ClusterCancellationToken::new(),
        0,
        ClusterValidationPolicy::ValidateAllInputs,
    )
}

fn proves<S: Scalar>(
    a: &[S],
    b: &[S],
    lower: &[S],
    upper: &[S],
    weights: &[S],
    tolerance: S,
) -> bool {
    let a = MatrixView::from_row_major(a, b.len(), lower.len()).unwrap();
    let context = unlimited();
    let meter = Meter::new(&context, lower.len(), b.len());
    let claim = Claim {
        a: &a,
        b,
        lower,
        upper,
        tolerance,
        meter: &meter,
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

/// `Q32<28>` holds values from `−8` to just below `8`.
fn q28(value: f64) -> Q32<28> {
    Q32::<28>::from_f64(value).unwrap()
}

/// `x ≤ −4` and `x ≥ 4` on `±7`: with equal weights `λ`, `a = 0` and `φ = 8λ`.
/// Sums over `Q32` are exact, so neither `φ` nor the margin need fit.
#[test]
fn a_phi_beyond_the_type_proves() {
    let a = [q28(1.0), q28(-1.0)];
    let b = [q28(-4.0), q28(-4.0)];
    let (lower, upper) = ([q28(-7.0)], [q28(7.0)]);
    let weights = |w: f64| [q28(w), q28(w)];
    let claimed =
        |w: f64, tolerance: f64| proves(&a, &b, &lower, &upper, &weights(w), q28(tolerance));
    // `φ = 4` fits, `8` and `40` do not.
    assert!(claimed(0.5, 0.0));
    assert!(claimed(1.0, 0.0));
    assert!(claimed(5.0, 0.0));
    // The margin, `tolerance · 2λ`, is taken off where neither fits: `40 − 39`,
    // then `40 − 40` and `40 − 70`.
    assert!(claimed(5.0, 3.9));
    assert!(!claimed(5.0, 4.0));
    assert!(!claimed(5.0, 7.0));
}

/// The same rows met by every `x` in `±4`: `φ = −8λ`, below the type.
#[test]
fn a_phi_below_the_type_claims_nothing() {
    let a = [q28(1.0), q28(-1.0)];
    let b = [q28(4.0), q28(4.0)];
    let (lower, upper) = ([q28(-7.0)], [q28(7.0)]);
    let weights = [q28(5.0), q28(5.0)];
    assert!(!proves(&a, &b, &lower, &upper, &weights, q28(0.0)));
}

/// `4x ≤ −4` twice on `[0, 1]` has no point, and `aⱼ = 8` does not fit at
/// weights of `1`.
#[test]
fn a_column_that_does_not_fit_claims_nothing() {
    let a = [q28(4.0), q28(4.0)];
    let b = [q28(-4.0), q28(-4.0)];
    let (lower, upper) = ([q28(0.0)], [q28(1.0)]);
    let claimed = |w: f64| {
        let weights = [q28(w), q28(w)];
        proves(&a, &b, &lower, &upper, &weights, q28(0.0))
    };
    assert!(claimed(0.5));
    assert!(!claimed(1.0));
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
        let mut remembered = Vec::new();
        let mut tested = Vec::new();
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
fn the_growth_of_the_multipliers_is_tried_and_kept_where_it_proves() {
    // `x ≤ −1`, `x ≥ 1`, and a third row, `x ≤ 100`, that keeps an old price.
    let data = [1.0, -1.0, 1.0];
    let a = MatrixView::from_row_major(&data, 3, 1).unwrap();
    let context = unlimited();
    let meter = Meter::new(&context, 1, 3);
    let claim = Claim {
        a: &a,
        b: &[-1.0, -1.0, 100.0],
        lower: &[-10.0],
        upper: &[10.0],
        tolerance: 1e-10,
        meter: &meter,
    };
    let multipliers = [5.0, 5.0, 1000.0];
    let mut kept = [0.0, 0.0, 1000.0];
    assert!(!claim.proves(|i| Ok(multipliers[i])).unwrap());
    assert!(claim.test(&multipliers, &mut kept).unwrap());
    assert_eq!(kept, [5.0, 5.0, 0.0]);

    // With nothing proved, the multipliers are remembered.
    let none = [1.0, 0.0, 0.0];
    let mut kept = [0.0; 3];
    assert!(!claim.test(&none, &mut kept).unwrap());
    assert_eq!(kept, none);
}

/// Raw values of every size, the ends of the type among them.
struct Raw(u64);

impl Raw {
    fn next(&mut self) -> u64 {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        self.0 >> 24
    }

    /// Of at most `bits` bits, and either sign.
    fn signed(&mut self, bits: u64) -> i32 {
        match self.next() % 16 {
            0 => i32::MIN,
            1 => i32::MAX,
            _ => {
                let span = 1_i64 << bits;
                let drawn = (self.next() % (2 * span as u64)) as i64 - span;
                drawn.clamp(i64::from(i32::MIN), i64::from(i32::MAX)) as i32
            }
        }
    }
}

/// `proves`, and what exact integers say it should answer, over one system of
/// `Q32<F>`. A third of the systems are built around a point, so that they are
/// feasible.
fn against_integers<const F: u32>(seed: u64, runs: u32) -> [u32; 3] {
    let mut draw = Raw(seed);
    // Claimed; feasible by construction; claimed with a `φ` beyond the type.
    let mut counts = [0_u32; 3];
    let q = Q32::<F>::from_raw;
    for run in 0..runs {
        let n = 1 + (draw.next() % 3) as usize;
        let m = 1 + (draw.next() % 3) as usize;
        let (a_bits, w_bits, bound_bits) = (draw.next() % 32, draw.next() % 32, draw.next() % 32);
        let a: Vec<i32> = (0..m * n).map(|_| draw.signed(a_bits)).collect();
        let weights: Vec<i32> = (0..m)
            .map(|_| draw.signed(w_bits).saturating_abs())
            .collect();
        let tolerance = (draw.next() % 4) as i32;
        let (mut lower, mut upper) = (vec![0; n], vec![0; n]);
        for j in 0..n {
            let (u, v) = (draw.signed(bound_bits), draw.signed(bound_bits));
            (lower[j], upper[j]) = (u.min(v), u.max(v));
        }
        let mut b: Vec<i32> = (0..m).map(|_| draw.signed(bound_bits)).collect();
        // A point at corners of the box, and each row met there as closely as
        // the type allows, where the right-hand side is in range.
        let mut feasible = run % 3 == 0;
        if feasible {
            let point: Vec<i32> = (0..n)
                .map(|j| [lower[j], upper[j]][(draw.next() % 2) as usize])
                .collect();
            for i in 0..m {
                let at: i128 = (0..n)
                    .map(|j| i128::from(a[i * n + j]) * i128::from(point[j]))
                    .sum();
                let above = (at + (1_i128 << F) - 1) >> F;
                match i32::try_from(above) {
                    Ok(value) => b[i] = value,
                    Err(_) if above < 0 => b[i] = i32::MIN,
                    Err(_) => feasible = false,
                }
            }
        }

        // At the scale of a raw product, everything is a whole number.
        let mut fits = true;
        let mut phi = 0_i128;
        for j in 0..n {
            let sum: i128 = (0..m)
                .map(|i| i128::from(a[i * n + j]) * i128::from(weights[i]))
                .sum();
            let column = i32::try_from((sum + (1_i128 << (F - 1))) >> F);
            fits &= column.is_ok();
            let column = column.unwrap_or(0);
            let least = if column >= 0 { lower[j] } else { upper[j] };
            phi += i128::from(column) * i128::from(least);
            // One step of the column, over the bound farthest from zero.
            phi -= i128::from(lower[j]).abs().max(i128::from(upper[j]).abs());
        }
        for i in 0..m {
            phi -= i128::from(weights[i]) * (i128::from(b[i]) + i128::from(tolerance));
        }
        let expected = fits && phi > 0;

        let of = |values: &[i32]| values.iter().map(|&v| q(v)).collect::<Vec<Q32<F>>>();
        let got = proves(
            &of(&a),
            &of(&b),
            &of(&lower),
            &of(&upper),
            &of(&weights),
            q(tolerance),
        );
        assert_eq!(got, expected, "F={F} run {run}: {a:?} {b:?} {weights:?}");
        assert!(!(feasible && got), "F={F} run {run}: a feasible system");
        counts[0] += u32::from(got);
        counts[1] += u32::from(feasible);
        counts[2] += u32::from(got && (phi >> F) > i128::from(i32::MAX));
    }
    counts
}

/// Random systems over the whole of a fixed-point type: what is claimed is what
/// exact integers claim, `φ` in the type or far beyond it.
#[test]
fn over_fixed_point_a_claim_is_what_exact_integers_claim() {
    for counts in [
        against_integers::<1>(1, 40_000),
        against_integers::<16>(2, 40_000),
        against_integers::<28>(3, 40_000),
        against_integers::<30>(4, 40_000),
    ] {
        assert!(
            counts.iter().all(|&count| count > 100),
            "claimed, feasible, beyond the type: {counts:?}"
        );
    }
}
