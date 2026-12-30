use super::*;

fn sum(terms: &[(f64, f64, f64)]) -> Exact {
    let mut exact = Exact::default();
    for &(x, y, z) in terms {
        exact.add(x, y, z);
    }
    exact
}

#[test]
fn nothing_is_lost_in_a_sum() {
    // `1e16 + 1 − 1e16` is zero in `f64`, and one here.
    let exact = sum(&[(1e16, 1.0, 1.0), (1.0, 1.0, 1.0), (-1e16, 1.0, 1.0)]);
    assert!(exact.is_positive() && !exact.is_negative());

    // The least and the greatest products, together.
    let tiny = f64::from_bits(1);
    let cancel = sum(&[
        (f64::MAX, f64::MAX, f64::MAX),
        (tiny, tiny, tiny),
        (-f64::MAX, f64::MAX, f64::MAX),
    ]);
    assert!(cancel.is_positive());
    let cancel = sum(&[
        (f64::MAX, f64::MAX, f64::MAX),
        (-tiny, tiny, tiny),
        (-f64::MAX, f64::MAX, f64::MAX),
    ]);
    assert!(cancel.is_negative() && !cancel.is_positive());

    // A product `f64` rounds: `(1 + 2^-52)^2 − 1 − 2^-51 = 2^-104`.
    let next = 1.0 + f64::EPSILON;
    let square = sum(&[
        (next, next, 1.0),
        (-1.0, 1.0, 1.0),
        (-2.0, f64::EPSILON, 1.0),
    ]);
    assert!(square.is_positive());
    let exactly = sum(&[
        (next, next, 1.0),
        (-1.0, 1.0, 1.0),
        (-2.0, f64::EPSILON, 1.0),
        (-f64::EPSILON, f64::EPSILON, 1.0),
    ]);
    assert!(!exactly.is_positive() && !exactly.is_negative());
}

#[test]
fn a_proof_is_above_the_tolerance_term_and_not_merely_at_it() {
    // `x ≤ −1` and `x ≥ 1` on `±10`: `φ = 2` with unit weights.
    let system = System {
        a: &[1.0, -1.0],
        b: &[-1.0, -1.0],
        lower: &[-10.0],
        upper: &[10.0],
    };
    assert!(system.proved_by(&[1.0, 1.0], 0.5));
    assert!(!system.proved_by(&[1.0, 1.0], 1.0));
    assert!(!system.proved_by(&[1.0, 0.0], 0.0));
    assert!(!system.proved_by(&[1.0, -1.0], 0.0));
    assert!(!system.proved_by(&[0.0, 0.0], 0.0));
    assert!(!system.has_point(&[0.0]));
}

#[test]
fn a_point_on_every_row_is_a_point() {
    let system = System {
        a: &[0.1, -0.1],
        b: &[0.1 * 0.5, -0.1 * 0.5],
        lower: &[0.0],
        upper: &[1.0],
    };
    // `0.1 × 0.5` is exact in `f64`, so `0.5` is on both rows.
    assert!(system.has_point(&[0.5]));
    assert!(!system.has_point(&[0.5 + f64::EPSILON]));
    assert!(!system.proved_by(&[1.0, 1.0], 0.0));
}
