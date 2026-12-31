//! RFC 077 §4.2 and §4.3, and RFC 081 §0.8: the constrained kernel over `Q32`.
//!
//! One test per refusing row of the §4.2 table. Each uses data that reaches its
//! own site and no earlier one, so that removing that check is what fails it.
//! `Q32<24>` ends at `±128`.

use super::super::ConstrainedWorkspace;
use super::{Run, solve_stepped};
use crate::config::TimingMode;
use loeres::ConstrainedReport;
use loeres::scalar::Q32;
use loeres::{
    BaseScalar, BoxBounds, Fault, Input, InputFault, LinearInequalities, QuadraticObjective,
    SolveStatus, SolverError,
};
use loeres_backend_static::array::{FixedMatrix, FixedVector};

struct Program<const F: u32, const N: usize, const M: usize, const NN: usize, const MN: usize> {
    q: FixedMatrix<Q32<F>, N, N, NN>,
    c: FixedVector<Q32<F>, N>,
    lo: FixedVector<Q32<F>, N>,
    hi: FixedVector<Q32<F>, N>,
    a: FixedMatrix<Q32<F>, M, N, MN>,
    b: FixedVector<Q32<F>, M>,
}

impl<const F: u32, const N: usize, const M: usize, const NN: usize, const MN: usize>
    QuadraticObjective for Program<F, N, M, NN, MN>
{
    type Hessian = FixedMatrix<Q32<F>, N, N, NN>;
    fn hessian(&self) -> &Self::Hessian {
        &self.q
    }
    fn linear_term(&self) -> &[Q32<F>] {
        self.c.as_slice()
    }
}

impl<const F: u32, const N: usize, const M: usize, const NN: usize, const MN: usize> BoxBounds
    for Program<F, N, M, NN, MN>
{
    type Inequalities = loeres::HasInequalities;
    fn lower_bounds(&self) -> &[Q32<F>] {
        self.lo.as_slice()
    }
    fn upper_bounds(&self) -> &[Q32<F>] {
        self.hi.as_slice()
    }
}

impl<const F: u32, const N: usize, const M: usize, const NN: usize, const MN: usize>
    LinearInequalities for Program<F, N, M, NN, MN>
{
    type Constraints = FixedMatrix<Q32<F>, M, N, MN>;
    fn constraint_matrix(&self) -> &Self::Constraints {
        &self.a
    }
    fn constraint_rhs(&self) -> &[Q32<F>] {
        self.b.as_slice()
    }
}

fn q<const F: u32>(value: f64) -> Q32<F> {
    let built = Q32::<F>::from_f64(value);
    assert!(built.is_ok(), "{value} is out of range");
    built.unwrap_or(Q32::zero())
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
) -> (Result<ConstrainedReport<Q32<F>>, SolverError>, [f64; N]) {
    solve_timed(setup, TimingMode::EarlyExitAllowed)
}

fn solve_timed<const F: u32, const N: usize, const M: usize, const NN: usize, const MN: usize>(
    setup: Setup<N, M, NN, MN>,
    timing_mode: TimingMode,
) -> (Result<ConstrainedReport<Q32<F>>, SolverError>, [f64; N]) {
    let problem = Program::<F, N, M, NN, MN> {
        q: FixedMatrix::from_row_major_array(setup.q.map(q)),
        c: FixedVector::from_array(setup.c.map(q)),
        lo: FixedVector::from_array([q(setup.lo); N]),
        hi: FixedVector::from_array([q(setup.hi); N]),
        a: FixedMatrix::from_row_major_array(setup.a.map(q)),
        b: FixedVector::from_array(setup.b.map(q)),
    };
    let mut workspace = ConstrainedWorkspace::<Q32<F>, N, M>::filled(Q32::zero());
    let config = Run {
        max_iterations: setup.iterations,
        tolerance: Q32::from_raw(4),
        timing_mode,
        projection_max_sweeps: setup.sweeps,
        projection_tolerance: Q32::from_raw(4),
    };
    let mut x = FixedVector::from_array(setup.x0.map(q::<F>));
    let result = solve_stepped(&problem, q(setup.step), &mut x, &mut workspace, &config);
    let mut after = [0.0; N];
    for (out, value) in after.iter_mut().zip(x.as_slice()) {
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
fn a_row_satisfied_past_the_range_is_skipped() -> Result<(), SolverError> {
    let (result, x) = solve::<24, 2, 1, 4, 2>(Setup {
        x0: [-20.0, -20.0],
        ..TWO
    });
    let report = result?;
    assert_eq!(report.status(), SolveStatus::Converged);
    assert_eq!(report.max_constraint_violation(), Q32::zero());
    assert_eq!(x, [-20.0, -20.0]);
    Ok(())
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
    assert_eq!(result?.status(), SolveStatus::Converged);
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
    assert_eq!(result?.status(), SolveStatus::Converged);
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
        result.map(|report| report.status()),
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
fn f1_stays_at_the_optimum_it_starts_at() -> Result<(), SolverError> {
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
    assert_eq!(result?.status(), SolveStatus::Converged);
    assert_eq!(x, [1.0; 4]);
    Ok(())
}

/// `x ≥ 2` over `x ∈ [0, 1]` has no point. The multiplier grows by `1` a
/// sweep, so over `Q32<24>`, which ends at `±128`, it is proved empty at the
/// first test, and a solve that goes on all the same leaves the range.
#[test]
fn an_empty_set_is_proved_before_its_multiplier_leaves_the_range() {
    let empty = Setup {
        lo: 0.0,
        hi: 1.0,
        a: [-1.0],
        b: [-2.0],
        step: 1.0,
        sweeps: 1_000,
        iterations: 4,
        ..ONE
    };
    let (proved, _) = solve::<24, 1, 1, 1, 1>(empty);
    assert_eq!(
        proved.map(|report| report.status()),
        Ok(SolveStatus::Infeasible)
    );
    // A cap below the first test tries the multipliers at its last sweep.
    let (capped, _) = solve::<24, 1, 1, 1, 1>(Setup {
        sweeps: 50,
        ..empty
    });
    assert_eq!(
        capped.map(|report| report.status()),
        Ok(SolveStatus::Infeasible)
    );
    // Constant iteration runs on past the range, and the proof stands.
    #[cfg(feature = "constant-iteration")]
    {
        let (early, x) = solve::<24, 1, 1, 1, 1>(empty);
        let (constant, at) = solve_timed::<24, 1, 1, 1, 1>(empty, TimingMode::ConstantIteration);
        assert_eq!(
            constant.map(|report| report.status()),
            early.map(|report| report.status())
        );
        assert_eq!(at, x);
    }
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
    let modes = [
        TimingMode::EarlyExitAllowed,
        #[cfg(feature = "constant-iteration")]
        TimingMode::ConstantIteration,
    ];
    for mode in modes {
        let (result, x) = solve_timed::<16, 2, 1, 4, 2>(STALLED, mode);
        assert_eq!(
            result.map(|report| report.projection_cap_hits()),
            Ok(0),
            "{mode:?}"
        );
        assert_eq!(x, [-4000.0 * STEP, 1.0], "{mode:?}");
    }
}
