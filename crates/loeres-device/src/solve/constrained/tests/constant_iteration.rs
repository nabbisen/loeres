//! RFC 078 §3.4: under `ConstantIteration` neither iteration count depends on
//! the data, and every sweep visits every row and coordinate. Sweeps are
//! counted through a constraint matrix that records its reads; the same matrix
//! fails on demand, for §3.5.

use core::cell::Cell;

use super::super::{
    ConstrainedProjectedWorkspace, ConstrainedSolveConfig, ConstrainedSolveReport,
    solve_constrained_projected_first_order,
};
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

impl<S: loeres::BaseScalar, const M: usize, const MN: usize> MatrixAccess for Counted<S, M, MN> {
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

impl<S: loeres::BaseScalar, const M: usize, const MN: usize> QuadraticObjective<S>
    for Projection<S, M, MN>
{
    type Hessian = FixedMatrix<S, 2, 2, 4>;
    type Linear = FixedVector<S, 2>;
    fn hessian(&self) -> &Self::Hessian {
        &self.q
    }
    fn linear_term(&self) -> &Self::Linear {
        &self.c
    }
}

impl<S: loeres::BaseScalar, const M: usize, const MN: usize> BoxBounds<S> for Projection<S, M, MN> {
    type Bound = FixedVector<S, 2>;
    fn lower_bounds(&self) -> &Self::Bound {
        &self.lo
    }
    fn upper_bounds(&self) -> &Self::Bound {
        &self.hi
    }
}

impl<S: loeres::BaseScalar, const M: usize, const MN: usize> LinearInequalities<S>
    for Projection<S, M, MN>
{
    type Constraints = Counted<S, M, MN>;
    type Rhs = FixedVector<S, M>;
    fn constraint_matrix(&self) -> &Self::Constraints {
        &self.a
    }
    fn constraint_rhs(&self) -> &Self::Rhs {
        &self.b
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
    Result<ConstrainedSolveReport<S>, SolverError>,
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
    let mut workspace = ConstrainedProjectedWorkspace::<S, 2, M>::new(
        FixedVector::from_array([zero; 2]),
        FixedVector::from_array([zero; 2]),
        FixedVector::from_array([zero; 2]),
        FixedVector::from_array([zero; M]),
        FixedVector::from_array([zero; M]),
    );
    let config = ConstrainedSolveConfig {
        max_iterations: iterations,
        tolerance: case.tolerance,
        timing_mode,
        projection_max_sweeps: sweeps,
        projection_tolerance: case.tolerance,
    };
    let mut x = FixedVector::from_array(case.x0);
    let result = solve_constrained_projected_first_order(
        &problem,
        case.step,
        &mut x,
        &mut workspace,
        &config,
    );
    (result, problem.a.reads.get(), x)
}

/// [`solve_failing_at`] with every iteration and no failure.
fn solve<S, const M: usize, const MN: usize>(
    case: Case<S, M, MN>,
    sweeps: u32,
    timing_mode: TimingMode,
) -> (
    Result<ConstrainedSolveReport<S>, SolverError>,
    u32,
    FixedVector<S, 2>,
)
where
    S: FiniteScalar + MetricScalar + DivisibleScalar + AccumulateScalar,
{
    solve_failing_at(case, ITERATIONS, sweeps, timing_mode, u32::MAX)
}

/// The reads of a solve that runs every sweep over `rows` rows: each sweep
/// reads each row for its sum and again for its update, each projection reads
/// `A` for the violation at its midpoint and final sweeps, and the solve reads
/// it at the boundary and for the reported violation.
fn every_sweep(rows: u32, sweeps: u32) -> u32 {
    let matrix = rows * 2;
    ITERATIONS * (sweeps * 2 * matrix + 2 * matrix) + 2 * matrix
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

/// RFC 078 §3.5: an error in the second iteration's sweeps leaves the first
/// iterate, in both modes.
#[test]
fn an_error_after_a_completed_iteration_leaves_that_iterate() {
    for mode in [TimingMode::EarlyExitAllowed, TimingMode::ConstantIteration] {
        let (result, reads, first) = solve_failing_at(wedge(), 1, 300, mode, u32::MAX);
        assert!(result.is_ok());
        assert_ne!(first.as_slice(), wedge().x0);

        // One past the reads of a solve that stops after one iteration.
        let (result, at, x) = solve_failing_at(wedge(), 3, 300, mode, reads + 1);
        assert_eq!(at, reads + 1, "{mode:?}");
        assert_eq!(
            (result.map(|_| ()), x.as_slice()),
            (
                Err(SolverError::InternalInvariantViolation),
                first.as_slice()
            ),
            "{mode:?}"
        );
    }
}
