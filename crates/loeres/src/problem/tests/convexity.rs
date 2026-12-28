//! RFC 081 §7: `Objective::check_convexity`, what it refuses and what it says
//! it checked.

use crate::access::MatrixView;
use crate::error::{Extent, Fault, Input, InputFault, SolverError};
use crate::problem::{Objective, QuadraticObjective};
use crate::scalar::{FiniteScalar, MetricScalar};
use crate::validation::ValidationScope;

const EMPTY: ValidationScope = ValidationScope::EMPTY;
const FINITE: ValidationScope = ValidationScope::FINITE;
const SYMMETRY: ValidationScope = ValidationScope::SYMMETRY;
const PSD: ValidationScope = ValidationScope::POSITIVE_SEMIDEFINITE;

struct Program<'a, S: crate::scalar::BaseScalar = f64> {
    q: MatrixView<'a, S>,
    c: &'a [S],
}

impl<'a, S> QuadraticObjective for Program<'a, S>
where
    S: crate::scalar::AccumulateScalar,
{
    type Hessian = MatrixView<'a, S>;
    fn hessian(&self) -> &Self::Hessian {
        &self.q
    }
    fn linear_term(&self) -> &[S] {
        self.c
    }
}

/// The check of `½ xᵀQx + cᵀx`, with `Q` row-major in `q`.
fn check(
    q: &[f64],
    c: &[f64],
    trusted: ValidationScope,
    scratch: &mut [f64],
) -> Result<ValidationScope, SolverError> {
    let n = c.len();
    let q = MatrixView::from_row_major(q, n, n)?;
    Program { q, c }.check_convexity(trusted, scratch)
}

/// The verdict on a 2×2 `Q`, with `c` zero and a scratch of four.
fn two(q: [f64; 4], trusted: ValidationScope) -> Result<ValidationScope, SolverError> {
    check(&q, &[0.0; 2], trusted, &mut [0.0; 4])
}

fn invalid(broke: Fault) -> InputFault {
    InputFault::new(Input::Hessian, broke)
}

const GOOD: [f64; 4] = [2.0, 1.0, 1.0, 2.0];
const ASYMMETRIC: [f64; 4] = [1.0, 0.5, 0.0, 1.0];
const INDEFINITE: [f64; 4] = [1.0, 2.0, 2.0, 1.0];
const SINGULAR: [f64; 4] = [1.0, 1.0, 1.0, 1.0];
const NEGATIVE_DIAGONAL: [f64; 4] = [1.0, 0.0, 0.0, -1.0];

#[test]
fn a_convex_quadratic_is_accepted_and_names_what_was_checked() {
    assert_eq!(two(GOOD, EMPTY), Ok(FINITE | SYMMETRY | PSD));
    assert_eq!(two(SINGULAR, EMPTY), Ok(FINITE | SYMMETRY | PSD));
}

#[test]
fn what_is_trusted_is_not_checked_and_not_reported() {
    assert_eq!(two(GOOD, FINITE), Ok(SYMMETRY | PSD));
    assert_eq!(two(GOOD, SYMMETRY), Ok(FINITE | PSD));
    assert_eq!(two(GOOD, PSD), Ok(FINITE | SYMMETRY));
    assert_eq!(two(GOOD, ValidationScope::ALL), Ok(EMPTY));
    // Each of the two counts for itself.
    assert_eq!(two(ASYMMETRIC, SYMMETRY | PSD), Ok(FINITE));
    assert_eq!(two(INDEFINITE, PSD), Ok(FINITE | SYMMETRY));
}

#[test]
fn an_empty_scratch_stops_before_symmetry() {
    for q in [GOOD, ASYMMETRIC, INDEFINITE] {
        assert_eq!(check(&q, &[0.0; 2], EMPTY, &mut []), Ok(FINITE), "{q:?}");
    }
}

/// A scratch too short to hold `Q` is how a solve asks whether anything is left
/// to check.
#[test]
fn a_short_scratch_asks_for_a_longer_one_only_if_a_check_is_wanted() {
    let short = |trusted| check(&GOOD, &[0.0; 2], trusted, &mut [0.0]);
    for trusted in [EMPTY, FINITE, SYMMETRY, PSD, FINITE | PSD] {
        assert_eq!(
            short(trusted),
            Err(SolverError::WorkspaceTooSmall),
            "{trusted:?}"
        );
    }
    assert_eq!(short(SYMMETRY | PSD), Ok(FINITE));
    assert_eq!(short(ValidationScope::ALL), Ok(EMPTY));
}

#[test]
fn the_shape_is_checked_whatever_is_trusted() -> Result<(), SolverError> {
    let data = [0.0; 6];
    let c = [0.0; 3];
    for (rows, cols, extent) in [(2, 3, Extent::Rows), (3, 2, Extent::Columns)] {
        let p = Program {
            q: MatrixView::from_row_major(&data, rows, cols)?,
            c: &c,
        };
        assert_eq!(
            p.check_convexity(ValidationScope::ALL, &mut []),
            Err(SolverError::DimensionMismatch {
                input: Input::Hessian,
                extent,
                expected: 3,
                actual: 2,
            })
        );
    }
    Ok(())
}

#[test]
fn a_value_that_is_not_finite_is_named_c_first() {
    let at = |fault: InputFault| Err(SolverError::NonFiniteInput(fault));
    let nan_q = [1.0, f64::NAN, 0.0, 1.0];
    assert_eq!(
        check(&nan_q, &[0.0; 2], EMPTY, &mut []),
        at(invalid(Fault::NotFinite).at_entry(0, 1))
    );
    assert_eq!(
        check(&nan_q, &[0.0, f64::INFINITY], EMPTY, &mut []),
        at(InputFault::new(Input::LinearTerm, Fault::NotFinite).at_element(1))
    );
}

#[test]
fn a_negative_diagonal_entry_is_refused_under_any_trust() {
    let refused = Err(SolverError::InvalidInput(
        invalid(Fault::Negative).at_entry(1, 1),
    ));
    for trusted in [EMPTY, ValidationScope::ALL] {
        assert_eq!(two(NEGATIVE_DIAGONAL, trusted), refused, "{trusted:?}");
        assert_eq!(
            check(&NEGATIVE_DIAGONAL, &[0.0; 2], trusted, &mut []),
            refused
        );
    }
    let one = check(&[-1.0], &[0.0], EMPTY, &mut []);
    assert_eq!(
        one,
        Err(SolverError::InvalidInput(
            invalid(Fault::Negative).at_entry(0, 0)
        ))
    );
}

#[test]
fn an_asymmetric_matrix_is_named_at_its_entry() {
    let refused = invalid(Fault::NotSymmetric).at_entry(0, 1);
    for trusted in [EMPTY, FINITE, PSD] {
        assert_eq!(
            two(ASYMMETRIC, trusted),
            Err(SolverError::InvalidInput(refused)),
            "{trusted:?}"
        );
    }
}

#[test]
fn an_indefinite_matrix_is_refused() {
    let refused = SolverError::InvalidInput(invalid(Fault::NotPositiveSemidefinite));
    for trusted in [EMPTY, FINITE, SYMMETRY] {
        assert_eq!(two(INDEFINITE, trusted), Err(refused), "{trusted:?}");
    }
}

/// Where the finite values are trusted and are not finite, nothing is judged:
/// the loop reports the value, as before.
#[test]
fn a_trusted_value_that_is_not_finite_is_not_judged() {
    for q in [
        [1.0, f64::NAN, f64::NAN, 1.0],
        [1.0, f64::NAN, 0.0, 1.0],
        [f64::NAN, 0.0, 0.0, 1.0],
        [1.0, 0.0, 0.0, f64::INFINITY],
        [1.0, f64::INFINITY, f64::INFINITY, 1.0],
        [f64::NEG_INFINITY, 0.0, 0.0, 1.0],
    ] {
        assert_eq!(two(q, FINITE), Ok(EMPTY), "{q:?}");
        assert_eq!(check(&q, &[0.0; 2], FINITE, &mut []), Ok(EMPTY), "{q:?}");
    }
}

/// An objective that does not write the method is not checked, whatever the
/// scratch.
#[test]
fn a_custom_objective_checks_nothing() {
    struct Custom;
    impl Objective for Custom {
        type Scalar = f64;
        fn variables(&self) -> usize {
            3
        }
        fn gradient_into(&self, _: &[f64], _: &mut [f64]) -> Result<(), SolverError> {
            Ok(())
        }
    }
    for scratch in [&mut [] as &mut [f64], &mut [0.0], &mut [0.0; 9]] {
        assert_eq!(Custom.check_convexity(EMPTY, scratch), Ok(EMPTY));
    }
}

/// `f32` has both checks.
#[test]
fn single_precision_has_both_checks() {
    fn has<S: MetricScalar + FiniteScalar>() -> bool {
        S::semidefinite_check::<MatrixView<'_, S>>().is_some()
    }
    assert!(has::<f32>());
    assert!(has::<f64>());
}

/// Fixed point has no check for semidefiniteness, and does not claim one.
#[cfg(feature = "fixed-point-hooks")]
#[test]
fn fixed_point_checks_symmetry_and_not_semidefiniteness() -> Result<(), SolverError> {
    use crate::scalar::Q32;
    type Q = Q32<16>;
    let q = |values: [i32; 4]| values.map(|v| Q::from_raw(v * (1 << 16)));
    let zero = [Q::from_raw(0); 2];
    let verdict = |values: [i32; 4], trusted, scratch: &mut [Q]| -> Result<_, SolverError> {
        let data = q(values);
        let p = Program {
            q: MatrixView::from_row_major(&data, 2, 2)?,
            c: &zero,
        };
        p.check_convexity(trusted, scratch)
    };
    let mut four = [Q::from_raw(0); 4];
    assert_eq!(
        verdict([1, 2, 2, 1], EMPTY, &mut four),
        Ok(FINITE | SYMMETRY)
    );
    assert_eq!(
        verdict([1, 1, 0, 1], FINITE, &mut four),
        Err(SolverError::InvalidInput(
            invalid(Fault::NotSymmetric).at_entry(0, 1)
        ))
    );
    assert_eq!(
        verdict([1, 0, 0, -1], EMPTY, &mut four),
        Err(SolverError::InvalidInput(
            invalid(Fault::Negative).at_entry(1, 1)
        ))
    );
    // Symmetry vouched for: nothing is left, and no scratch is asked for.
    let mut one = [Q::from_raw(0)];
    assert_eq!(verdict([1, 2, 2, 1], SYMMETRY, &mut one), Ok(FINITE));
    Ok(())
}
