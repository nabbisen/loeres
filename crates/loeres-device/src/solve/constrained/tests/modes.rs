//! Once a problem is proved infeasible, the two timing modes answer alike, and
//! nothing that `ConstantIteration` goes on to do is an error (RFC 081 §5).

use core::cell::Cell;

use loeres::scalar::Q32;
use loeres::{
    AccumulateScalar, BoxBounds, ConstrainedConfig, ConstrainedReport, Dim2, DimensionKind,
    DivisibleScalar, FiniteScalar, LinearInequalities, MatrixAccess, MetricScalar, Narrowed,
    QuadraticObjective, SolveStatus, SolverError, Step,
};
use loeres_backend_static::array::{FixedMatrix, FixedVector};

use super::super::{ConstrainedWorkspace, max_constraint_violation, solve_constrained};
use crate::config::TimingMode;

/// A matrix that counts what it is asked for, and fails from one request on.
struct Counted<S, const R: usize, const C: usize, const K: usize> {
    entries: FixedMatrix<S, R, C, K>,
    asked: Cell<u32>,
    fails_from: u32,
}

impl<S: FiniteScalar, const R: usize, const C: usize, const K: usize> MatrixAccess
    for Counted<S, R, C, K>
{
    type Scalar = S;
    fn dims(&self) -> Dim2 {
        self.entries.dims()
    }
    fn dimension_kind(&self) -> DimensionKind {
        self.entries.dimension_kind()
    }
    fn get(&self, row: usize, col: usize) -> Result<S, SolverError> {
        if count(&self.asked, self.fails_from) {
            return Err(SolverError::NumericalDomain);
        }
        self.entries.get(row, col)
    }
}

/// Count one request, and say whether it is one that fails.
fn count(asked: &Cell<u32>, fails_from: u32) -> bool {
    let before = asked.get();
    asked.set(before + 1);
    before >= fails_from
}

/// Which request of each kind fails first. A right-hand side that fails is one
/// that reads as infinite, which only an implementation that breaks its contract
/// does.
#[derive(Copy, Clone)]
struct Fails {
    a: u32,
    q: u32,
    gradient: u32,
    b: u32,
}

const NEVER: Fails = Fails {
    a: u32::MAX,
    q: u32::MAX,
    gradient: u32::MAX,
    b: u32::MAX,
};

/// For [`Data::step`]: a step per variable.
const PER_VARIABLE: f64 = 0.0;

/// A problem as numbers: `Q = diag(q)`, one pair of bounds for every variable.
#[derive(Copy, Clone)]
struct Data<const N: usize, const M: usize, const MN: usize> {
    q: f64,
    c: [f64; N],
    lo: f64,
    hi: f64,
    a: [f64; MN],
    b: [f64; M],
    x0: [f64; N],
    /// The one step, or [`PER_VARIABLE`].
    step: f64,
    tolerance: f64,
    max_gap: Option<f64>,
    sweeps: u32,
    iterations: u32,
}

struct Program<S, const N: usize, const M: usize, const NN: usize, const MN: usize> {
    q: Counted<S, N, N, NN>,
    c: FixedVector<S, N>,
    lo: FixedVector<S, N>,
    hi: FixedVector<S, N>,
    a: Counted<S, M, N, MN>,
    b: FixedVector<S, M>,
    gradients: Cell<u32>,
    gradient_fails_from: u32,
    infinite: FixedVector<S, M>,
    rhs_asked: Cell<u32>,
    rhs_fails_from: u32,
    /// What a failing gradient leaves behind.
    spoiled: S,
}

impl<S, const N: usize, const M: usize, const NN: usize, const MN: usize> QuadraticObjective
    for Program<S, N, M, NN, MN>
where
    S: FiniteScalar + MetricScalar + AccumulateScalar,
{
    type Hessian = Counted<S, N, N, NN>;
    fn hessian(&self) -> &Self::Hessian {
        &self.q
    }
    fn linear_term(&self) -> &[S] {
        self.c.as_slice()
    }
    fn quadratic_gradient_into(&self, x: &[S], gradient: &mut [S]) -> Result<(), SolverError> {
        if count(&self.gradients, self.gradient_fails_from) {
            // "Unspecified" after an error: no later step may depend on it.
            gradient.iter_mut().for_each(|slot| *slot = self.spoiled);
            return Err(SolverError::Overflow);
        }
        for (i, (slot, &c)) in gradient.iter_mut().zip(self.c.as_slice()).enumerate() {
            let mut sum = c.widen();
            for (j, &xj) in x.iter().enumerate() {
                sum = S::wide_add_product(sum, self.q.get(i, j)?, xj);
            }
            *slot = match S::narrow(sum) {
                Narrowed::Within(value) => value,
                Narrowed::Above | Narrowed::Below => return Err(SolverError::Overflow),
            };
        }
        Ok(())
    }
}

impl<S, const N: usize, const M: usize, const NN: usize, const MN: usize> BoxBounds
    for Program<S, N, M, NN, MN>
where
    S: FiniteScalar + MetricScalar + AccumulateScalar,
{
    type Inequalities = loeres::HasInequalities;
    fn lower_bounds(&self) -> &[S] {
        self.lo.as_slice()
    }
    fn upper_bounds(&self) -> &[S] {
        self.hi.as_slice()
    }
}

impl<S, const N: usize, const M: usize, const NN: usize, const MN: usize> LinearInequalities
    for Program<S, N, M, NN, MN>
where
    S: FiniteScalar + MetricScalar + AccumulateScalar,
{
    type Constraints = Counted<S, M, N, MN>;
    fn constraint_matrix(&self) -> &Self::Constraints {
        &self.a
    }
    fn constraint_rhs(&self) -> &[S] {
        if count(&self.rhs_asked, self.rhs_fails_from) {
            return self.infinite.as_slice();
        }
        self.b.as_slice()
    }
}

/// Everything a solve answered, and what it asked of the problem.
#[derive(Debug)]
struct Answer<S, const N: usize, const M: usize> {
    result: Result<ConstrainedReport<S>, SolverError>,
    x: [S; N],
    weights: Option<[S; M]>,
    asked: [u32; 4],
}

impl<S: Copy + PartialEq, const N: usize, const M: usize> Answer<S, N, M> {
    fn status(&self) -> Result<SolveStatus, SolverError> {
        match &self.result {
            Ok(report) => Ok(report.status()),
            Err(error) => Err(*error),
        }
    }

    /// The status or the error, the weights and `x`, to the last bit.
    fn says_the_same_as(&self, other: &Self) -> bool {
        self.status() == other.status() && self.weights == other.weights && self.x == other.x
    }
}

fn program<S, const N: usize, const M: usize, const NN: usize, const MN: usize>(
    of: fn(f64) -> S,
    data: &Data<N, M, MN>,
    fails: Fails,
) -> Program<S, N, M, NN, MN>
where
    S: FiniteScalar + MetricScalar + AccumulateScalar,
{
    let mut q = [of(0.0); NN];
    for (at, entry) in q.iter_mut().enumerate() {
        if at % (N + 1) == 0 {
            *entry = of(data.q);
        }
    }
    let counted = |fails_from| (Cell::new(0), fails_from);
    let (q_asked, q_fails) = counted(fails.q);
    let (a_asked, a_fails) = counted(fails.a);
    Program {
        q: Counted {
            entries: FixedMatrix::from_row_major_array(q),
            asked: q_asked,
            fails_from: q_fails,
        },
        c: FixedVector::from_array(data.c.map(of)),
        lo: FixedVector::from_array([of(data.lo); N]),
        hi: FixedVector::from_array([of(data.hi); N]),
        a: Counted {
            entries: FixedMatrix::from_row_major_array(data.a.map(of)),
            asked: a_asked,
            fails_from: a_fails,
        },
        b: FixedVector::from_array(data.b.map(of)),
        gradients: Cell::new(0),
        gradient_fails_from: fails.gradient,
        infinite: FixedVector::from_array([of(f64::INFINITY); M]),
        rhs_asked: Cell::new(0),
        rhs_fails_from: fails.b,
        spoiled: of(f64::INFINITY),
    }
}

fn solve<S, const N: usize, const M: usize, const NN: usize, const MN: usize>(
    of: fn(f64) -> S,
    data: &Data<N, M, MN>,
    mode: TimingMode,
    fails: Fails,
) -> Answer<S, N, M>
where
    S: FiniteScalar + MetricScalar + DivisibleScalar + AccumulateScalar,
{
    let problem = program::<S, N, M, NN, MN>(of, data, fails);
    let step = if data.step == PER_VARIABLE {
        Step::PerVariable
    } else {
        Step::Uniform(of(data.step))
    };
    let mut config = ConstrainedConfig::new(step, of(data.tolerance), of(1.0 / 16_384.0));
    config.max_iterations = data.iterations;
    config.projection_max_sweeps = data.sweeps;
    config.max_objective_gap = data.max_gap.map(of);
    let mut x = FixedVector::from_array(data.x0.map(of));
    let mut workspace = ConstrainedWorkspace::<S, N, M>::filled(of(0.0));
    let result = solve_constrained(&problem, &mut x, &mut workspace, &config, mode);
    let mut after = [of(0.0); N];
    after.copy_from_slice(x.as_slice());
    let weights = workspace.infeasibility_weights().map(|weights| {
        let mut kept = [of(0.0); M];
        kept.copy_from_slice(weights);
        kept
    });
    Answer {
        result,
        x: after,
        weights,
        asked: [
            problem.a.asked.get(),
            problem.q.asked.get(),
            problem.gradients.get(),
            problem.rhs_asked.get(),
        ],
    }
}

fn q16(value: f64) -> Q32<16> {
    // Within the type, and every value here is far inside it.
    Q32::from_raw((value * 65_536.0) as i32)
}

/// Numbers that are multiples of `1/64`, the same at every run.
struct Draws(u64);

impl Draws {
    fn between(&mut self, low: f64, high: f64) -> f64 {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        let steps = ((high - low) * 64.0) as u64 + 1;
        low + ((self.0 >> 33) % steps) as f64 / 64.0
    }
}

/// Three rows in four variables within `±1` that contradict each other by
/// `margin`.
fn contradiction(draws: &mut Draws, margin: f64) -> Data<4, 3, 12> {
    let mut a = [0.0; 12];
    let mut b = [0.0; 3];
    let point = [0; 4].map(|_| draws.between(-0.5, 0.5));
    let (y, z) = (draws.between(0.25, 2.0), draws.between(0.25, 2.0));
    for j in 0..4 {
        a[j] = draws.between(-2.0, 2.0);
        a[4 + j] = draws.between(-2.0, 2.0);
        a[8 + j] = -(y * a[j] + z * a[4 + j]);
        b[0] += a[j] * point[j];
        b[1] += a[4 + j] * point[j];
    }
    b[2] = -(y * b[0] + z * b[1]) - margin;
    Data {
        q: 1.0,
        c: [0; 4].map(|_| draws.between(-2.0, 2.0)),
        lo: -1.0,
        hi: 1.0,
        a,
        b,
        x0: [0.0; 4],
        step: 0.5,
        tolerance: 1.0 / 1024.0,
        max_gap: None,
        sweeps: 4_096,
        iterations: 2,
    }
}

/// The status, the weights and `x`, and as many reads of the rows as where
/// there is nothing to prove.
#[test]
fn a_proof_over_fixed_point_is_the_same_in_both_modes() {
    let constant = |data: &Data<4, 3, 12>| {
        solve::<_, 4, 3, 16, 12>(q16, data, TimingMode::ConstantIteration, NEVER)
    };
    // Rows of the same shape that leave room between them.
    let open = constant(&contradiction(&mut Draws(7), -1.0));
    assert!(open.result.is_ok() && open.weights.is_none(), "{open:?}");
    let mut draws = Draws(0x51A7);
    for margin in [0.1, 0.5, 1.0, 3.0, 10.0, 100.0] {
        let (mut proved, mut differ) = (0, 0);
        for _ in 0..100 {
            let data = contradiction(&mut draws, margin);
            let early = solve::<_, 4, 3, 16, 12>(q16, &data, TimingMode::EarlyExitAllowed, NEVER);
            if early.status() != Ok(SolveStatus::Infeasible) {
                continue;
            }
            proved += 1;
            let constant = constant(&data);
            assert_eq!(constant.asked[0], open.asked[0], "margin {margin}");
            let report = constant.result.as_ref().ok();
            let in_full = report.is_some_and(|report| {
                report.iterations_executed() == 2 && report.projection_cap_hits() == 2
            });
            differ += u32::from(!constant.says_the_same_as(&early) || !in_full);
        }
        assert_eq!(differ, 0, "margin {margin}: of {proved} proved");
        assert!(margin < 0.5 || proved >= 90, "margin {margin}: {proved}");
    }
}

/// `x₀ + x₁ ≤ −1` and `x₀ + x₁ ≥ 1` on `±10`, proved in the first projection.
const BAND: Data<2, 2, 4> = Data {
    q: 1.0,
    c: [0.0, 0.0],
    lo: -10.0,
    hi: 10.0,
    a: [1.0, 1.0, -1.0, -1.0],
    b: [-1.0, -1.0],
    x0: [0.25, 0.5],
    step: 0.5,
    tolerance: 1.0 / 1024.0,
    max_gap: None,
    sweeps: 70,
    iterations: 3,
};

/// The same, where `converged` also needs a bound on the objective.
const BOUNDED: Data<2, 2, 4> = Data {
    max_gap: Some(1.0),
    ..BAND
};

/// The same, with a cap too small to prove it until the iterate has come near
/// the middle: the proof is found in a later projection.
const LATE: Data<2, 2, 4> = Data {
    x0: [8.0, 8.0],
    step: 0.25,
    sweeps: 2,
    iterations: 30,
    ..BAND
};

/// Let each thing a solve asks of the problem fail from each request on in turn.
///
/// Where the proof is found in the first projection, both modes have asked for
/// the same things up to it, so both must say the same whatever fails. Where it
/// is found later they have not, the early exit testing each iterate on the
/// way: then constant iteration must end in an error before it holds the proof,
/// and in the early exit's answer from then on.
fn every_request_may_fail<S>(of: fn(f64) -> S, data: &Data<2, 2, 4>, in_the_first: bool)
where
    S: FiniteScalar + MetricScalar + DivisibleScalar + AccumulateScalar + core::fmt::Debug,
{
    let run = |mode, fails| solve::<S, 2, 2, 4, 4>(of, data, mode, fails);
    let early = run(TimingMode::EarlyExitAllowed, NEVER);
    let constant = run(TimingMode::ConstantIteration, NEVER);
    assert_eq!(early.status(), Ok(SolveStatus::Infeasible));
    assert!(constant.says_the_same_as(&early), "{constant:?} {early:?}");

    let set: [fn(u32) -> Fails; 4] = [
        |a| Fails { a, ..NEVER },
        |q| Fails { q, ..NEVER },
        |gradient| Fails { gradient, ..NEVER },
        |b| Fails { b, ..NEVER },
    ];
    for (kind, fails) in set.into_iter().enumerate() {
        let mut held = false;
        for from in 0..=constant.asked[kind] {
            let then = run(TimingMode::ConstantIteration, fails(from));
            if in_the_first {
                let early_then = run(TimingMode::EarlyExitAllowed, fails(from));
                assert!(
                    then.says_the_same_as(&early_then),
                    "kind {kind} from {from}: {then:?} {early_then:?}"
                );
            } else {
                assert!(
                    then.says_the_same_as(&early) || (!held && then.status().is_err()),
                    "kind {kind} from {from}: {then:?} {early:?}"
                );
            }
            held |= then.status() == Ok(SolveStatus::Infeasible);
        }
        assert!(held);
    }
}

#[test]
fn nothing_after_a_proof_is_an_error_over_floating_point() {
    every_request_may_fail(|v| v, &BAND, true);
    every_request_may_fail(|v| v, &BOUNDED, true);
}

#[test]
fn nothing_after_a_proof_is_an_error_over_fixed_point() {
    every_request_may_fail(q16, &BAND, true);
}

#[test]
fn a_proof_in_a_later_projection_stands_too() {
    let early = solve::<f64, 2, 2, 4, 4>(|v| v, &LATE, TimingMode::EarlyExitAllowed, NEVER);
    let completed = early
        .result
        .as_ref()
        .map(|report| report.iterations_executed());
    assert!(completed.is_ok_and(|completed| completed > 0), "{early:?}");
    every_request_may_fail(|v| v, &LATE, false);
}

/// The test of the stopped point is made at the end only under constant
/// iteration. Where the early exit gives up before the proof, constant
/// iteration runs on and may find it: the answers are then not alike.
#[test]
fn constant_iteration_may_prove_what_the_early_exit_left_unconverged() {
    let coarse = Data {
        tolerance: 100.0,
        ..LATE
    };
    let run = |mode| solve::<f64, 2, 2, 4, 4>(|v| v, &coarse, mode, NEVER);
    let early = run(TimingMode::EarlyExitAllowed);
    assert_eq!(early.status(), Ok(SolveStatus::NotConverged), "{early:?}");
    let constant = run(TimingMode::ConstantIteration);
    assert_eq!(
        constant.status(),
        Ok(SolveStatus::Infeasible),
        "{constant:?}"
    );
}

/// `7x ≤ −60` with `x ≥ 10`, from `100`: the candidate is `0`, so the sweeps fit
/// `Q32<24>`, which ends at `±128`, and the violation of the start does not. The
/// early exit ends in that error, and so does constant iteration.
#[test]
fn a_violation_the_report_cannot_hold_is_the_same_error_in_both_modes() {
    let data = Data::<1, 1, 1> {
        q: 1.0,
        c: [0.0],
        lo: 10.0,
        hi: 20.0,
        a: [7.0],
        b: [-60.0],
        x0: [100.0],
        step: 1.0,
        tolerance: 1.0 / 1024.0,
        max_gap: None,
        sweeps: 8,
        iterations: 3,
    };
    let of = |v: f64| Q32::<24>::from_raw((v * 16_777_216.0) as i32);
    let run = |mode| solve::<_, 1, 1, 1, 1>(of, &data, mode, NEVER);
    let early = run(TimingMode::EarlyExitAllowed);
    assert_eq!(early.status(), Err(SolverError::Overflow));
    assert!(run(TimingMode::ConstantIteration).says_the_same_as(&early));
}

/// The last row's violation is read where an earlier one does not fit, so that
/// what is read after a proof does not depend on it.
#[test]
fn the_violation_reads_every_row_before_it_refuses_one() {
    let data = Data::<1, 2, 2> {
        q: 1.0,
        c: [0.0],
        lo: 0.0,
        hi: 100.0,
        a: [2.0, 1.0],
        b: [-100.0, 50.0],
        x0: [20.0],
        step: 1.0,
        tolerance: 1.0 / 1024.0,
        max_gap: None,
        sweeps: 8,
        iterations: 1,
    };
    let of = |v: f64| Q32::<24>::from_raw((v * 16_777_216.0) as i32);
    let problem = program::<_, 1, 2, 1, 2>(of, &data, NEVER);
    let x = FixedVector::from_array([of(20.0)]);
    assert_eq!(
        max_constraint_violation(&problem, &x),
        Err(SolverError::Overflow)
    );
    assert_eq!(problem.a.asked.get(), 2);
}

/// `2x ≤ 31800` with `x` in `[16000, 17000]`, over `Q32<16>`: proved at sweep
/// 64. The box's correction leaves the type at sweep 328, long before the
/// multiplier does.
#[test]
fn a_box_correction_that_leaves_the_range_after_a_proof_is_no_error() {
    let data = Data::<1, 1, 1> {
        q: 0.0,
        c: [0.0],
        lo: 16_000.0,
        hi: 17_000.0,
        a: [2.0],
        b: [31_800.0],
        x0: [16_000.0],
        step: 1.0,
        tolerance: 1.0 / 1024.0,
        max_gap: None,
        sweeps: 400,
        iterations: 2,
    };
    let run = |mode| solve::<_, 1, 1, 1, 1>(q16, &data, mode, NEVER);
    let early = run(TimingMode::EarlyExitAllowed);
    assert_eq!(early.status(), Ok(SolveStatus::Infeasible), "{early:?}");
    let constant = run(TimingMode::ConstantIteration);
    assert!(constant.says_the_same_as(&early), "{constant:?} {early:?}");
}

/// At `x = 7`, on its bound, the point passes. The next gradient step, to `10`,
/// does not fit `Q32<28>`, which ends at `8`: early exit never takes it.
#[test]
fn constant_iteration_may_end_in_an_error_where_early_exit_converged() {
    let data = Data::<1, 1, 1> {
        q: 0.0,
        c: [-3.0],
        lo: 0.0,
        hi: 7.0,
        a: [1.0],
        b: [7.5],
        x0: [4.0],
        step: 1.0,
        tolerance: 1.0 / 1024.0,
        max_gap: None,
        sweeps: 8,
        iterations: 3,
    };
    let of = |v: f64| Q32::<28>::from_raw((v * 268_435_456.0) as i32);
    let run = |mode| solve::<_, 1, 1, 1, 1>(of, &data, mode, NEVER);
    let early = run(TimingMode::EarlyExitAllowed);
    assert_eq!(early.status(), Ok(SolveStatus::Converged), "{early:?}");
    let constant = run(TimingMode::ConstantIteration);
    assert_eq!(
        constant.status(),
        Err(SolverError::Overflow),
        "{constant:?}"
    );
}

/// The steps are made once, before the loop, in both modes, so a proof and an
/// access that fails are answered with them as with one step.
#[test]
fn with_a_step_per_variable_nothing_after_a_proof_is_an_error() {
    // `Q = 4`: every step is a quarter, and the rows' norms are weighted by it.
    let band = Data {
        q: 4.0,
        step: PER_VARIABLE,
        ..BAND
    };
    every_request_may_fail(|v| v, &band, true);
    every_request_may_fail(q16, &band, true);
}

/// `½·4Σx² − 4Σx` with `x₀ + x₁ ≤ 1`, whose minimum is `(½, ½)`.
#[test]
fn a_step_per_variable_converges_in_both_modes() {
    let data = Data::<2, 1, 2> {
        q: 4.0,
        c: [-4.0, -4.0],
        lo: -10.0,
        hi: 10.0,
        a: [1.0, 1.0],
        b: [1.0],
        x0: [0.0; 2],
        step: PER_VARIABLE,
        tolerance: 1.0 / 1024.0,
        max_gap: None,
        sweeps: 64,
        iterations: 5,
    };
    let run = |mode| solve::<f64, 2, 1, 4, 2>(|v| v, &data, mode, NEVER);
    for mode in [TimingMode::EarlyExitAllowed, TimingMode::ConstantIteration] {
        let answer = run(mode);
        assert_eq!(answer.status(), Ok(SolveStatus::Converged), "{answer:?}");
        assert_eq!(answer.x, [0.5, 0.5], "{answer:?}");
    }
    let constant = run(TimingMode::ConstantIteration);
    let ran = constant.result.map(|report| report.iterations_executed());
    assert_eq!(ran, Ok(5));
}
