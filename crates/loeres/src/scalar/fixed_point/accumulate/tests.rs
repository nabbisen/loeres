use crate::scalar::{AccumulateScalar, BaseScalar, Narrowed, Q32};

type Q = Q32<16>;

const MAX: Q = Q::from_raw(i32::MAX);
const MIN: Q = Q::from_raw(i32::MIN);

fn units(raw: i32) -> Q {
    Q::from_raw(raw)
}

fn sum(terms: &[(Q, Q)]) -> i128 {
    terms.iter().fold(Q::zero().widen(), |acc, &(a, b)| {
        Q::wide_add_product(acc, a, b)
    })
}

#[test]
fn a_widened_value_narrows_back_to_itself() {
    for value in [MIN, units(-1), Q::zero(), units(1), Q::one(), MAX] {
        assert_eq!(Q::narrow(value.widen()), Narrowed::Within(value));
        assert_eq!(Q::narrow_up(value.widen()), Narrowed::Within(value));
    }
}

/// Every partial sum here is far outside the range; the sum is not.
#[test]
fn a_sum_that_fits_survives_partial_sums_that_do_not() {
    let acc = sum(&[
        (MAX, MAX),
        (MAX, MAX),
        (MAX.neg(), MAX),
        (MAX.neg(), MAX),
        (Q::one(), units(7)),
    ]);
    assert_eq!(Q::narrow(acc), Narrowed::Within(units(7)));
}

#[test]
fn a_value_past_either_end_is_reported_not_clamped() {
    assert_eq!(
        Q::narrow(Q::wide_add(MAX.widen(), units(1))),
        Narrowed::Above
    );
    assert_eq!(
        Q::narrow(Q::wide_sub(MIN.widen(), units(1))),
        Narrowed::Below
    );
    assert_eq!(Q::narrow(sum(&[(MIN, MIN)])), Narrowed::Above);
    assert_eq!(Q::narrow(sum(&[(MIN, MAX)])), Narrowed::Below);
}

/// `MIN` has no negation in `i32`; subtracting it must still be exact.
#[test]
fn subtracting_the_minimum_is_exact() {
    let acc = Q::wide_sub(Q::zero().widen(), MIN);
    assert_eq!(Q::narrow(acc), Narrowed::Above);
    let back = Q::wide_add(acc, MIN);
    assert_eq!(Q::narrow(back), Narrowed::Within(Q::zero()));

    let product = Q::wide_sub_product(Q::zero().widen(), MIN, Q::one());
    assert_eq!(
        Q::narrow(Q::wide_add(product, MIN)),
        Narrowed::Within(Q::zero())
    );
}

#[test]
fn narrow_rounds_to_nearest_with_ties_upward() {
    // `units(1) * units(n)` is `n / 2^16` of a unit.
    let part = |n: i32| sum(&[(units(1), units(n))]);
    let half = 1 << 15;
    assert_eq!(Q::narrow(part(half - 1)), Narrowed::Within(units(0)));
    assert_eq!(Q::narrow(part(half)), Narrowed::Within(units(1)));
    assert_eq!(Q::narrow(part(-half)), Narrowed::Within(units(0)));
    assert_eq!(Q::narrow(part(-half - 1)), Narrowed::Within(units(-1)));
}

#[test]
fn narrow_up_never_understates() {
    let part = |n: i32| sum(&[(units(1), units(n))]);
    assert_eq!(Q::narrow_up(part(1)), Narrowed::Within(units(1)));
    assert_eq!(Q::narrow_up(part(-1)), Narrowed::Within(units(0)));
    assert_eq!(Q::narrow_up(part(0)), Narrowed::Within(units(0)));
}

/// A value that rounds back into range fits; one that rounds out of it does not.
#[test]
fn the_range_is_judged_after_rounding() {
    let just_over = Q::wide_add_product(MAX.widen(), units(1), units(1));
    assert_eq!(Q::narrow(just_over), Narrowed::Within(MAX));
    assert_eq!(Q::narrow_up(just_over), Narrowed::Above);
}

#[test]
fn the_scale_extremes_narrow() {
    let fine = Q32::<30>::from_raw(i32::MIN);
    assert_eq!(Q32::<30>::narrow(fine.widen()), Narrowed::Within(fine));
    let coarse = Q32::<1>::from_raw(i32::MAX);
    assert_eq!(Q32::<1>::narrow(coarse.widen()), Narrowed::Within(coarse));
}
