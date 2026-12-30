//! RFC 078 §3.4: under `ConstantIteration` neither iteration count depends on
//! the data, and every sweep visits every row and coordinate. Sweeps are
//! counted through a constraint matrix that records its reads; the same matrix
//! fails on demand, for §3.5.

use super::{Run, solve_stepped};
use core::cell::Cell;
use loeres::ConstrainedReport;

use super::super::ConstrainedWorkspace;
use crate::config::TimingMode;
use loeres::scalar::Q32;
use loeres::{
    AccumulateScalar, BoxBounds, Dim2, DimensionKind, DivisibleScalar, FiniteScalar,
    LinearInequalities, MatrixAccess, MetricScalar, QuadraticObjective, SolveStatus, SolverError,
};
use loeres_backend_static::array::{FixedMatrix, FixedVector};

/// `A`, counting the elements read, and failing at read `fails_at`.
struct Counted<S, const M: usize, const MN: usize> {
    data: FixedMatrix<S, M, 2, MN>,
    reads: Cell<u32>,
    fails_at: u32,
}

impl<S: loeres::AccumulateScalar, const M: usize, const MN: usize> MatrixAccess
    for Counted<S, M, MN>
{
    type Scalar = S;
    fn dims(&self) -> Dim2 {
        self.data.dims()
    }
    fn dimension_kind(&self) -> DimensionKind {
        self.data.dimension_kind()
    }
    fn get(&self, row: usize, col: usize) -> Result<S, SolverError> {
        self.reads.set(self.reads.get() + 1);
        if self.reads.get() == self.fails_at {
            return Err(SolverError::InternalInvariantViolation);
        }
        self.data.get(row, col)
    }
}

/// `Q = 0`, `c = 0` and a step of one: the solve projects the initial guess.
struct Projection<S, const M: usize, const MN: usize> {
    q: FixedMatrix<S, 2, 2, 4>,
    c: FixedVector<S, 2>,
    lo: FixedVector<S, 2>,
    hi: FixedVector<S, 2>,
    a: Counted<S, M, MN>,
    b: FixedVector<S, M>,
}

impl<S: loeres::AccumulateScalar, const M: usize, const MN: usize> QuadraticObjective
    for Projection<S, M, MN>
{
    type Hessian = FixedMatrix<S, 2, 2, 4>;
    fn hessian(&self) -> &Self::Hessian {
        &self.q
    }
    fn linear_term(&self) -> &[S] {
        self.c.as_slice()
    }
}

impl<S: loeres::AccumulateScalar, const M: usize, const MN: usize> BoxBounds
    for Projection<S, M, MN>
{
    type Inequalities = loeres::HasInequalities;
    fn lower_bounds(&self) -> &[S] {
        self.lo.as_slice()
    }
    fn upper_bounds(&self) -> &[S] {
        self.hi.as_slice()
    }
}

impl<S: loeres::AccumulateScalar, const M: usize, const MN: usize> LinearInequalities
    for Projection<S, M, MN>
{
    type Constraints = Counted<S, M, MN>;
    fn constraint_matrix(&self) -> &Self::Constraints {
        &self.a
    }
    fn constraint_rhs(&self) -> &[S] {
        self.b.as_slice()
    }
}

const ITERATIONS: u32 = 4;

/// The data of one run, already in the scalar.
struct Case<S, const M: usize, const MN: usize> {
    a: [S; MN],
    b: [S; M],
    lo: S,
    hi: S,
    x0: [S; 2],
    zero: S,
    step: S,
    tolerance: S,
}

/// The report, the reads and `x`, after at most `iterations` iterations.
fn solve_failing_at<S, const M: usize, const MN: usize>(
    case: Case<S, M, MN>,
    iterations: u32,
    sweeps: u32,
    timing_mode: TimingMode,
    fails_at: u32,
) -> (
    Result<ConstrainedReport<S>, SolverError>,
    u32,
    FixedVector<S, 2>,
)
where
    S: FiniteScalar + MetricScalar + DivisibleScalar + AccumulateScalar,
{
    let zero = case.zero;
    let problem = Projection {
        q: FixedMatrix::from_row_major_array([zero; 4]),
        c: FixedVector::from_array([zero; 2]),
        lo: FixedVector::from_array([case.lo; 2]),
        hi: FixedVector::from_array([case.hi; 2]),
        a: Counted {
            data: FixedMatrix::from_row_major_array(case.a),
            reads: Cell::new(0),
            fails_at,
        },
        b: FixedVector::from_array(case.b),
    };
    let mut workspace = ConstrainedWorkspace::<S, 2, M>::filled(zero);
    let config = Run {
        max_iterations: iterations,
        tolerance: case.tolerance,
        timing_mode,
        projection_max_sweeps: sweeps,
        projection_tolerance: case.tolerance,
    };
    let mut x = FixedVector::from_array(case.x0);
    let result = solve_stepped(&problem, case.step, &mut x, &mut workspace, &config);
    (result, problem.a.reads.get(), x)
}

/// [`solve_failing_at`] with every iteration and no failure.
fn solve<S, const M: usize, const MN: usize>(
    case: Case<S, M, MN>,
    sweeps: u32,
    timing_mode: TimingMode,
) -> (
    Result<ConstrainedReport<S>, SolverError>,
    u32,
    FixedVector<S, 2>,
)
where
    S: FiniteScalar + MetricScalar + DivisibleScalar + AccumulateScalar,
{
    solve_failing_at(case, ITERATIONS, sweeps, timing_mode, u32::MAX)
}

/// The sweeps of one projection of `sweeps` at which the weights are tested
/// for a proof of `infeasible`: 64, 128 and so on below the last, and the last.
fn tests_of_weights(sweeps: u32) -> u32 {
    let powers = core::iter::successors(Some(64_u32), |at| at.checked_mul(2));
    powers
        .take_while(|&at| at < sweeps)
        .fold(1, |count, _| count + 1)
}

/// The reads of a solve that runs every sweep over `rows` rows: each sweep
/// reads each row for its sum and again for its update, each projection reads
/// `A` for the violation at its final sweep and once more for the rows it holds,
/// and twice at each test of the weights (the multipliers, then their growth),
/// and the solve reads it twice at the boundary, for finiteness and then for the row norms, once for the violation
/// that says whether it stopped, and once for the reported one.
///
/// The test of `converged`, made once, reads `A` 54 times over: twice for the
/// prices, once for the violation, twice for the two tests of the variables,
/// once for the slopes the refinement starts from, and three times in each of
/// its 16 passes, for a row's slack, its quotient and the slopes it moves. The
/// bound, made once, reads it three times more: for the violation, by column for
/// the slopes and by row for the slacks.
fn every_sweep(rows: u32, sweeps: u32) -> u32 {
    let matrix = rows * 2;
    let projection = sweeps * 2 * matrix + 2 * matrix + tests_of_weights(sweeps) * 2 * matrix;
    ITERATIONS * projection + 4 * matrix + 54 * matrix + 3 * matrix
}

/// `x ≤ 0` in both coordinates: one sweep finds the projection.
fn orthogonal() -> Case<f64, 2, 4> {
    rows([1.0, 0.0, 0.0, 1.0])
}

/// Two rows at a sharp angle, both active at the projection: Dykstra needs many
/// sweeps.
fn wedge() -> Case<f64, 2, 4> {
    rows([1.0, 1.0, 1.0, 0.5])
}

fn rows(a: [f64; 4]) -> Case<f64, 2, 4> {
    Case {
        a,
        b: [0.0, 0.0],
        lo: -10.0,
        hi: 10.0,
        x0: [2.0, 1.5],
        zero: 0.0,
        step: 1.0,
        tolerance: 1e-9,
    }
}

#[test]
fn the_reads_do_not_depend_on_how_fast_the_projection_converges() {
    let early = TimingMode::EarlyExitAllowed;
    let (_, fast, _) = solve(orthogonal(), 300, early);
    let (_, slow, _) = solve(wedge(), 300, early);
    assert!(
        fast < slow,
        "the two converge at different speeds: {fast} {slow}"
    );

    let constant = TimingMode::ConstantIteration;
    let (first, fast, x_fast) = solve(orthogonal(), 300, constant);
    let (second, slow, x_slow) = solve(wedge(), 300, constant);
    assert_eq!((fast, slow), (every_sweep(2, 300), every_sweep(2, 300)));
    for (report, x) in [(first, x_fast), (second, x_slow)] {
        let report = report.map(|r| (r.status(), r.projection_cap_hits()));
        assert_eq!(
            report,
            Ok((SolveStatus::Converged, 0)),
            "{:?}",
            x.as_slice()
        );
    }
}

/// A proof found, or none to find, costs the same: an empty set is read as often
/// as a set with a point.
#[test]
fn the_reads_do_not_depend_on_whether_the_set_is_empty() {
    let empty = || Case {
        b: [-1.0, -1.0],
        ..rows([1.0, 1.0, -1.0, -1.0])
    };
    let (report, reads, _) = solve(empty(), 300, TimingMode::ConstantIteration);
    assert_eq!(reads, every_sweep(2, 300));
    assert_eq!(report.map(|r| r.status()), Ok(SolveStatus::Infeasible));
}

/// The criterion is read at the final sweep. With two sweeps the first
/// projection has not met it; the later ones start where it ended, and have.
#[test]
fn a_projection_not_converged_at_its_final_sweep_is_capped() {
    let (result, reads, _) = solve(wedge(), 2, TimingMode::ConstantIteration);
    assert_eq!(reads, every_sweep(2, 2));
    assert_eq!(result.map(|r| r.projection_cap_hits()), Ok(1),);
}

type Q = Q32<24>;

/// One row, `7x₀ + 7x₁ ≤ 0`, at `x = (v, v)`. At `v = -20` the row is satisfied
/// by more than `Q32<24>` holds.
fn one_row(v: i32) -> Case<Q, 1, 2> {
    let q = |value: i32| Q::from_raw(value * (1 << 24));
    Case {
        a: [q(7), q(7)],
        b: [q(0)],
        lo: q(-100),
        hi: q(100),
        x0: [q(v), q(v)],
        zero: q(0),
        step: q(1),
        tolerance: Q::from_raw(4),
    }
}

#[test]
fn a_row_satisfied_past_the_range_is_still_visited() {
    for v in [-1, -20] {
        let (result, reads, x) = solve(one_row(v), 10, TimingMode::ConstantIteration);
        assert_eq!(reads, every_sweep(1, 10), "v = {v}");
        assert_eq!(
            result.map(|r| r.status()),
            Ok(SolveStatus::Converged),
            "v = {v}"
        );
        assert_eq!(x.as_slice(), one_row(v).x0, "v = {v}");
    }
}

/// RFC 078 §3.5: an error at a read of `A`, in a sweep or in the test of
/// `converged`, leaves a completed iterate or the initial guess, never a
/// candidate awaiting projection, in both modes.
#[test]
fn an_error_leaves_a_completed_iterate() {
    for mode in [TimingMode::EarlyExitAllowed, TimingMode::ConstantIteration] {
        let after = |iterations| {
            let (result, reads, x) = solve_failing_at(wedge(), iterations, 300, mode, u32::MAX);
            assert!(result.is_ok());
            (reads, x)
        };
        let (_, first) = after(1);
        let (_, second) = after(2);
        let (reads, third) = after(3);
        let start = FixedVector::from_array(wedge().x0);
        let completed = [&start, &first, &second, &third].map(|x| x.as_slice());
        assert_ne!(completed[1], completed[0]);

        let mut seen = [false; 4];
        // Every seventh read: enough to land in every iteration.
        for fails_at in (1..=reads).step_by(7) {
            let (result, _, x) = solve_failing_at(wedge(), 3, 300, mode, fails_at);
            assert_eq!(
                result.map(|_| ()),
                Err(SolverError::InternalInvariantViolation),
                "{mode:?} {fails_at}"
            );
            let at = completed.iter().position(|&done| done == x.as_slice());
            assert!(at.is_some(), "{mode:?} {fails_at}: {:?}", x.as_slice());
            if let Some(seen) = at.and_then(|at| seen.get_mut(at)) {
                *seen = true;
            }
        }
        assert!(seen[0] && seen[1], "{mode:?}: {seen:?}");
    }
}
