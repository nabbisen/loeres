//! RFC 077 §4.2 and §4.3, and RFC 081 §0.8: the constrained kernel over `Q32`.
//!
//! One test per refusing row of the §4.2 table. Each uses data that reaches its
//! own site and no earlier one, so that removing that check is what fails it.
//! `Q32<24>` ends at `±128`. The cases are the device kernel's, on the cluster
//! kernel's own copy of each site.

use super::super::ConstrainedWorkspace;
use super::{limits, solve_stepped};
use crate::model::ClusterRecord;
use crate::runtime::{ClusterCancellationToken, ClusterValidationPolicy};
use crate::solve::ClusterExecutionContext;
use loeres::scalar::Q32;
use loeres::validation::{TrustToken, TrustedByCaller, ValidationScope};
use loeres::{
    AccumulateScalar, BoxBounds, ConstrainedReport, Fault, Input, InputFault, LinearInequalities,
    MatrixView, QuadraticObjective, SolveStatus, SolverError, VectorAccess, VectorView,
};
use loeres_backend_std::{DenseMatrix, DenseVector};

struct Program<'a, S: AccumulateScalar> {
    q: DenseMatrix<S>,
    c: DenseVector<S>,
    lo: DenseVector<S>,
    hi: DenseVector<S>,
    a: MatrixView<'a, S>,
    b: VectorView<'a, S>,
}

impl<S: AccumulateScalar> QuadraticObjective for Program<'_, S> {
    type Hessian = DenseMatrix<S>;
    fn hessian(&self) -> &Self::Hessian {
        &self.q
    }
    fn linear_term(&self) -> &[S] {
        self.c.as_slice()
    }
}

impl<S: AccumulateScalar> BoxBounds for Program<'_, S> {
    type Inequalities = loeres::HasInequalities;
    fn lower_bounds(&self) -> &[S] {
        self.lo.as_slice()
    }
    fn upper_bounds(&self) -> &[S] {
        self.hi.as_slice()
    }
}

impl<'a, S: AccumulateScalar> LinearInequalities for Program<'a, S> {
    type Constraints = MatrixView<'a, S>;
    fn constraint_matrix(&self) -> &Self::Constraints {
        &self.a
    }
    fn constraint_rhs(&self) -> &[S] {
        self.b.as_slice()
    }
}

fn q<const F: u32>(value: f64) -> Q32<F> {
    Q32::<F>::from_f64(value).expect("in range")
}

fn dense<const F: u32>(values: &[f64]) -> DenseVector<Q32<F>> {
    DenseVector::from_vec(values.iter().map(|&v| q(v)).collect()).expect("non-empty")
}

fn scan() -> ClusterExecutionContext {
    let token = ClusterCancellationToken::new();
    ClusterExecutionContext::new(token, 0, ClusterValidationPolicy::ValidateAllInputs)
}

/// The problem, and how to run it.
#[derive(Clone, Copy)]
struct Setup<const N: usize, const M: usize, const NN: usize, const MN: usize> {
    q: [f64; NN],
    c: [f64; N],
    lo: f64,
    hi: f64,
    a: [f64; MN],
    b: [f64; M],
    step: f64,
    x0: [f64; N],
    sweeps: u32,
    iterations: u32,
}

/// The result, and `x` afterwards.
fn solve<const F: u32, const N: usize, const M: usize, const NN: usize, const MN: usize>(
    setup: Setup<N, M, NN, MN>,
) -> (
    Result<ClusterRecord<ConstrainedReport<Q32<F>>>, SolverError>,
    [f64; N],
) {
    let a: Vec<Q32<F>> = setup.a.iter().map(|&v| q(v)).collect();
    let b: Vec<Q32<F>> = setup.b.iter().map(|&v| q(v)).collect();
    let problem = Program {
        q: DenseMatrix::from_row_major_vec(N, N, setup.q.map(q::<F>).to_vec()).expect("square"),
        c: dense(&setup.c),
        lo: dense(&[setup.lo; N]),
        hi: dense(&[setup.hi; N]),
        a: MatrixView::from_row_major(&a, M, N).expect("shape"),
        b: VectorView::from_slice(&b),
    };
    let mut workspace = ConstrainedWorkspace::new(N, M).expect("sized");
    let config = limits(
        setup.iterations,
        Q32::from_raw(4),
        setup.sweeps,
        Q32::from_raw(4),
    );
    let mut x = dense(&setup.x0);
    let result = solve_stepped(
        &problem,
        q(setup.step),
        &mut x,
        &mut workspace,
        &config,
        &scan(),
    );
    let mut after = [0.0; N];
    for (out, value) in after.iter_mut().zip((0..N).filter_map(|j| x.get(j).ok())) {
        *out = value.to_f64();
    }
    (result, after)
}

/// One variable and one row, wide box, no objective: the base the cases change.
const ONE: Setup<1, 1, 1, 1> = Setup {
    q: [0.0],
    c: [0.0],
    lo: -128.0,
    hi: 127.0,
    a: [1.0],
    b: [127.0],
    step: 1.0,
    x0: [0.0],
    sweeps: 100,
    iterations: 4,
};

fn error_of<const N: usize, const M: usize, const NN: usize, const MN: usize>(
    setup: Setup<N, M, NN, MN>,
) -> (Option<SolverError>, [f64; N]) {
    let (result, x) = solve::<24, N, M, NN, MN>(setup);
    (result.err(), x)
}

#[test]
fn an_outer_candidate_that_does_not_fit_is_refused() {
    let (error, x) = error_of(Setup {
        c: [-100.0],
        x0: [100.0],
        ..ONE
    });
    assert_eq!((error, x), (Some(SolverError::Overflow), [100.0]));
}

#[test]
fn a_row_norm_that_does_not_fit_is_refused() {
    let (error, _) = error_of(Setup { a: [12.0], ..ONE });
    assert_eq!(error, Some(SolverError::Overflow));
}

/// The candidate would overflow too, so only a refusal at the boundary gives
/// `NumericalDomain`.
#[test]
fn a_row_whose_norm_rounds_to_zero_is_not_called_all_zero() {
    let beyond = Setup {
        a: [1e-4],
        c: [-100.0],
        x0: [100.0],
        ..ONE
    };
    assert_eq!(error_of(beyond).0, Some(SolverError::NumericalDomain));
    let all_zero = Setup { a: [0.0], ..beyond };
    assert_eq!(
        error_of(all_zero).0,
        Some(SolverError::InvalidInput(
            InputFault::new(Input::ConstraintMatrix, Fault::ZeroRow).at_row(0)
        ))
    );
}

/// Two variables and one row `7x₀ + 7x₁ ≤ b`; its norm, `98`, fits.
const TWO: Setup<2, 1, 4, 2> = Setup {
    q: [0.0; 4],
    c: [0.0; 2],
    lo: -128.0,
    hi: 127.0,
    a: [7.0, 7.0],
    b: [0.0],
    step: 1.0,
    x0: [0.0; 2],
    sweeps: 100,
    iterations: 4,
};

/// The candidate is `(20, 20)`, with residual `280`. `x` returns to the initial
/// guess, not the candidate (RFC 077 §4.3).
#[test]
fn a_residual_that_does_not_fit_is_refused_and_x_is_restored() {
    let (error, x) = error_of(Setup {
        c: [1.0, 1.0],
        x0: [21.0, 21.0],
        ..TWO
    });
    assert_eq!((error, x), (Some(SolverError::Overflow), [21.0, 21.0]));
}

/// The same residual the other way, `-280`: the row is satisfied and its
/// increment is zero, so it is skipped.
#[test]
fn a_row_satisfied_past_the_range_is_skipped() {
    let (result, x) = solve::<24, 2, 1, 4, 2>(Setup {
        x0: [-20.0, -20.0],
        ..TWO
    });
    let report = result.expect("nothing to project");
    assert_eq!(report.report().status(), SolveStatus::Converged);
    assert_eq!(report.report().max_constraint_violation(), Q32::from_raw(0));
    assert_eq!(x, [-20.0, -20.0]);
}

/// Two rows on one variable: `a₁x ≤ b₁`, `a₂x ≤ b₂`.
const PAIR: Setup<1, 2, 1, 2> = Setup {
    q: [0.0],
    c: [0.0],
    lo: -128.0,
    hi: 127.0,
    a: [1.0, 1.0],
    b: [0.0, 0.0],
    step: 1.0,
    x0: [0.0],
    sweeps: 10,
    iterations: 4,
};

/// Row one takes a multiplier, row two then moves `x` to `-40`, where row one's
/// residual is `-220`: below the range with an increment to undo.
#[test]
fn a_residual_below_the_range_with_a_multiplier_is_refused() {
    let (error, x) = error_of(Setup {
        a: [4.0, 1.0],
        b: [60.0, -40.0],
        x0: [40.0],
        ..PAIR
    });
    assert_eq!((error, x), (Some(SolverError::Overflow), [40.0]));
}

/// RFC 077 Amendment 1. `min ½‖x − (½,½)‖²` on `[-1,1]²` under
/// `0.01·x₀ + 0.01·x₁ ≤ b`. Over `Q32<16>` the residual at `b = 100` fits and
/// its quotient by the row norm does not.
const SMALL_ROW: Setup<2, 1, 4, 2> = Setup {
    q: [1.0, 0.0, 0.0, 1.0],
    c: [-0.5, -0.5],
    lo: -1.0,
    hi: 1.0,
    a: [0.01, 0.01],
    b: [100.0],
    step: 1.0,
    x0: [0.0; 2],
    sweeps: 100,
    iterations: 4,
};

#[test]
fn a_row_satisfied_by_a_wide_margin_takes_no_multiplier() -> Result<(), SolverError> {
    let (result, x) = solve::<16, 2, 1, 4, 2>(SMALL_ROW);
    assert_eq!(result?.report().status(), SolveStatus::Converged);
    assert_eq!(x, [0.5, 0.5]);
    Ok(())
}

/// The same quotient with the other sign: the row is violated, and is refused.
#[test]
fn a_violated_row_whose_quotient_does_not_fit_is_refused() {
    let (result, x) = solve::<16, 2, 1, 4, 2>(Setup {
        b: [-100.0],
        ..SMALL_ROW
    });
    assert_eq!((result.err(), x), (Some(SolverError::Overflow), [0.0; 2]));
}

/// The same rule with a multiplier. `0.01·x ≤ 1` takes one, `x ≤ -1000` then
/// moves `x` so far inside the first row that its quotient no longer fits.
#[test]
fn a_row_left_far_behind_gives_up_its_multiplier() -> Result<(), SolverError> {
    let (result, x) = solve::<16, 1, 2, 1, 2>(Setup {
        q: [1.0],
        c: [-200.0],
        lo: -2000.0,
        hi: 2000.0,
        a: [0.01, 1.0],
        b: [1.0, -1000.0],
        ..PAIR
    });
    assert_eq!(result?.report().status(), SolveStatus::Converged);
    assert_eq!(x, [-1000.0]);
    Ok(())
}

/// `x ≤ -50` and `x ≥ 50`: the second multiplier is `100`, and the first then
/// needs `150`.
#[test]
fn a_multiplier_that_does_not_fit_is_refused() {
    let (error, _) = error_of(Setup {
        a: [1.0, -1.0],
        b: [-50.0, -50.0],
        ..PAIR
    });
    assert_eq!(error, Some(SolverError::Overflow));
}

/// Projecting `(100, -100)` onto `x₀ + x₁ ≤ -60` moves `x₁` to `-130`.
#[test]
fn a_point_shift_that_does_not_fit_is_refused() {
    let (error, x) = error_of(Setup {
        a: [1.0, 1.0],
        b: [-60.0],
        x0: [100.0, -100.0],
        ..TWO
    });
    assert_eq!((error, x), (Some(SolverError::Overflow), [100.0, -100.0]));
}

/// `x ≥ 10` against the box `[-1, 1]`: the box increment grows by `9` a sweep,
/// while the multiplier grows by little more than `1`.
#[test]
fn a_box_target_that_does_not_fit_is_refused() {
    let (error, _) = error_of(Setup {
        a: [-8.0],
        b: [-80.0],
        lo: -1.0,
        hi: 1.0,
        sweeps: 30,
        ..ONE
    });
    assert_eq!(error, Some(SolverError::Overflow));
}

/// The box `[-100, -90]` clamps `50` to `-90`: an increment of `140`.
#[test]
fn a_box_increment_that_does_not_fit_is_refused() {
    let (error, x) = error_of(Setup {
        b: [100.0],
        lo: -100.0,
        hi: -90.0,
        x0: [50.0],
        ..ONE
    });
    assert_eq!((error, x), (Some(SolverError::Overflow), [50.0]));
}

/// `7x₀ + 7x₁ ≤ 10` over `[0, 20]²`, met at the origin, from `(−20, 20)`: the
/// start meets the row, so the one sweep takes no multiplier, and the box then
/// returns `(0, 20)`, violating it by `130`. The set is not empty, so nothing is
/// proved. One outer iteration, so that no later residual meets the same number
/// first.
#[test]
fn a_violation_that_does_not_fit_is_refused() {
    let (error, _) = error_of(Setup::<2, 1, 4, 2> {
        q: [0.0; 4],
        c: [0.0; 2],
        lo: 0.0,
        hi: 20.0,
        a: [7.0, 7.0],
        b: [10.0],
        step: 1.0,
        x0: [-20.0, 20.0],
        sweeps: 1,
        iterations: 1,
    });
    assert_eq!(error, Some(SolverError::Overflow));
}

/// `−1.125x ≤ −39.6953125` over `[−2.375, 2.5]` is empty by about `37`, and `φ`
/// is past the `32,768` that `Q32<16>` holds at the first test.
#[test]
fn a_clearly_empty_set_is_proved_where_phi_leaves_the_type() {
    let (result, _) = solve::<16, 1, 1, 1, 1>(Setup {
        lo: -2.375,
        hi: 2.5,
        a: [-1.125],
        b: [-39.695_312_5],
        sweeps: 100_000,
        ..ONE
    });
    assert_eq!(
        result.map(|record| record.report().status()),
        Ok(SolveStatus::Infeasible)
    );
}

/// `Q32<30>` ends just below `2`. `α·L` is `2.25`, then `2 − 2⁻³⁰`: only the
/// first is at or above `2`.
#[test]
fn the_divergent_step_test_is_exact_where_two_does_not_fit() {
    let base = Setup {
        lo: -1.0,
        hi: 1.0,
        b: [1.0],
        ..ONE
    };
    let (result, _) = solve::<30, 1, 1, 1, 1>(Setup {
        q: [1.5],
        step: 1.5,
        ..base
    });
    assert_eq!(
        result.err(),
        Some(SolverError::InvalidInput(InputFault::new(
            Input::Step,
            Fault::StepTooLarge
        )))
    );

    let largest = Q32::<30>::from_raw(i32::MAX).to_f64();
    let (result, _) = solve::<30, 1, 1, 1, 1>(Setup {
        q: [largest],
        step: 1.0,
        ..base
    });
    assert!(result.is_ok(), "{:?}", result.err());
}

/// RFC 077 F1. `Q = 100·vvᵀ`, `v = (1,1,-1,-1)`: the start is optimal, with
/// objective zero, and a clamped partial sum used to leave it for another point.
#[test]
fn f1_stays_at_the_optimum_it_starts_at() {
    let v = [1.0, 1.0, -1.0, -1.0];
    let hessian: [f64; 16] = core::array::from_fn(|k| 100.0 * v[k / 4] * v[k % 4]);
    let (result, x) = solve::<24, 4, 1, 16, 4>(Setup {
        q: hessian,
        c: [0.0; 4],
        lo: -1.0,
        hi: 1.0,
        a: [1.0, 0.0, 0.0, 0.0],
        b: [2.0],
        step: 1.0 / 512.0,
        x0: [1.0; 4],
        sweeps: 100,
        iterations: 4,
    });
    assert_eq!(
        result.expect("solves").report().status(),
        SolveStatus::Converged
    );
    assert_eq!(x, [1.0; 4]);
}

/// `m = 0`: the box step is the whole iteration, and is projected, not refused.
/// `α·g` is `±200`: the first coordinate still lands at `100`, the other two
/// leave the range and take the bound on that side.
#[test]
fn a_box_step_past_the_range_takes_the_bound_on_that_side() {
    let (result, x) = solve::<24, 3, 0, 9, 0>(Setup {
        q: [0.0; 9],
        c: [-100.0, -100.0, 100.0],
        lo: -128.0,
        hi: 127.0,
        a: [],
        b: [],
        step: 2.0,
        x0: [-100.0, 100.0, -100.0],
        sweeps: 1,
        iterations: 1,
    });
    assert!(result.is_ok(), "{:?}", result.err());
    assert_eq!(x, [100.0, 127.0, -128.0]);
}

/// `m = 0` under trust: the second upper bound is NaN, met after the first
/// coordinate has already stepped. `x` is restored whole (RFC 077 §4.3).
#[test]
fn a_box_step_that_fails_part_way_restores_x() {
    let vector = |values: [f64; 2]| DenseVector::from_vec(values.to_vec()).expect("non-empty");
    let problem = Program {
        q: DenseMatrix::from_row_major_vec(2, 2, vec![0.0; 4]).expect("square"),
        c: vector([-1.0, -1.0]),
        lo: vector([-10.0, -10.0]),
        hi: vector([10.0, f64::NAN]),
        a: MatrixView::from_row_major(&[], 0, 2).expect("shape"),
        b: VectorView::from_slice(&[]),
    };
    let trust =
        TrustedByCaller::caller_assertion(ValidationScope::FINITE, TrustToken::new(77), None);
    let ctx = ClusterExecutionContext::new(
        ClusterCancellationToken::new(),
        0,
        ClusterValidationPolicy::TrustedByCaller(trust),
    );
    let config = limits(1, 1e-9, 1, 1e-9);
    let mut x = vector([2.0, 3.0]);
    let mut workspace = ConstrainedWorkspace::new(2, 0).expect("sized");
    let result = solve_stepped(&problem, 1.0, &mut x, &mut workspace, &config, &ctx);
    assert_eq!(result.err(), Some(SolverError::NumericalDomain));
    assert_eq!((x.get(0), x.get(1)), (Ok(2.0), Ok(3.0)));
}

/// One step of `Q32<16>`.
const STEP: f64 = 1.0 / 65_536.0;

/// The projection of `(0, 1 + 4004 steps)` onto the box `[-2, 1]²` and
/// `4x₀ + 4x₁ ≤ b`. The first sweep takes `λ = 1000` steps, and the box then
/// leaves the row 16 steps short: more than `projection_tolerance` and than 8
/// steps of rounding, and less than `‖a‖² = 32` times one step. So the
/// multiplier's correction is lost, and no later sweep changes anything
/// (RFC 081 §0.8).
const STALLED: Setup<2, 1, 4, 2> = Setup {
    q: [1.0, 0.0, 0.0, 1.0],
    c: [0.0, -(1.0 + 4004.0 * STEP)],
    lo: -2.0,
    hi: 1.0,
    a: [4.0, 4.0],
    b: [246_160.0 * STEP],
    step: 1.0,
    x0: [0.0, 0.0],
    sweeps: 50,
    iterations: 1,
};

#[test]
fn a_sweep_that_changes_nothing_ends_the_projection() {
    let (result, x) = solve::<16, 2, 1, 4, 2>(STALLED);
    let capped = result.map(|record| record.report().projection_cap_hits());
    assert_eq!(capped, Ok(0));
    assert_eq!(x, [-4000.0 * STEP, 1.0]);
}
