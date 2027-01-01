//! What `converged` means for the box kernel (RFC 081 §3).

use core::cell::Cell;

use loeres::scalar::Q32;
use loeres::{
    BaseScalar, BoxBounds, Dim2, DimensionKind, MatrixAccess, NoInequalities, Objective,
    QuadraticObjective, SolveStatus, SolverError, TerminationReason,
};
use loeres_backend_static::array::FixedVector;

#[cfg(feature = "constant-iteration")]
use super::fixtures::config;
use super::fixtures::{Run, Stepped, solve_stepped, workspace};
use crate::config::TimingMode;
use crate::solve::BoxWorkspace;

const EARLY: TimingMode = TimingMode::EarlyExitAllowed;

/// What a solve left behind.
struct Outcome<S, const N: usize> {
    status: SolveStatus,
    termination: TerminationReason,
    iterations: u32,
    x: [S; N],
}

fn solve<P, S, const N: usize>(
    problem: &P,
    start: [S; N],
    run: &Run<S>,
) -> Result<Outcome<S, N>, SolverError>
where
    P: Stepped<Scalar = S, Inequalities = NoInequalities>,
    S: loeres::FiniteScalar
        + loeres::MetricScalar
        + loeres::DivisibleScalar
        + loeres::AccumulateScalar,
{
    let mut x = FixedVector::from_array(start);
    let mut scratch = BoxWorkspace::filled(S::zero());
    let report = solve_stepped(problem, &mut x, &mut scratch, run)?;
    let mut after = start;
    after.copy_from_slice(x.as_slice());
    Ok(Outcome {
        status: report.status(),
        termination: report.core().termination(),
        iterations: report.iterations_executed(),
        x: after,
    })
}

fn run<S>(max_iterations: u32, tolerance: S) -> Run<S> {
    Run {
        max_iterations,
        tolerance,
        timing_mode: EARLY,
    }
}

/// A quadratic in two variables over a box.
struct Plane {
    c: [f64; 2],
    hessian: Square<f64>,
    lo: [f64; 2],
    hi: [f64; 2],
    step: f64,
}

/// A 2×2 matrix.
struct Square<S>([S; 4]);

impl<S: BaseScalar> MatrixAccess for Square<S> {
    type Scalar = S;
    fn dims(&self) -> Dim2 {
        Dim2::new(2, 2)
    }
    fn dimension_kind(&self) -> DimensionKind {
        DimensionKind::Static
    }
    fn get(&self, row: usize, col: usize) -> Result<S, SolverError> {
        self.0
            .get(row * 2 + col)
            .copied()
            .ok_or(SolverError::InternalInvariantViolation)
    }
}

fn plane(q: [[f64; 2]; 2], c: [f64; 2], lo: [f64; 2], hi: [f64; 2], step: f64) -> Plane {
    Plane {
        c,
        hessian: Square([q[0][0], q[0][1], q[1][0], q[1][1]]),
        lo,
        hi,
        step,
    }
}

impl QuadraticObjective for Plane {
    type Hessian = Square<f64>;
    fn hessian(&self) -> &Square<f64> {
        &self.hessian
    }
    fn linear_term(&self) -> &[f64] {
        &self.c
    }
}

impl BoxBounds for Plane {
    type Inequalities = NoInequalities;
    fn lower_bounds(&self) -> &[f64] {
        &self.lo
    }
    fn upper_bounds(&self) -> &[f64] {
        &self.hi
    }
}

impl Stepped for Plane {
    fn step(&self) -> f64 {
        self.step
    }
}

/// RFC 081 §1: with `Q = diag(1e6, 1e-6)` the second variable hardly moves, and
/// a small step is not a right answer.
#[test]
fn a_step_that_is_small_for_a_variable_is_not_convergence() -> Result<(), SolverError> {
    let problem = plane(
        [[1e6, 0.0], [0.0, 1e-6]],
        [-5e5, -5e-5],
        [0.0, 0.0],
        [100.0, 100.0],
        1e-6,
    );
    let outcome = solve(&problem, [0.0; 2], &run(10_000, 1e-8))?;
    assert_eq!(outcome.status, SolveStatus::NotConverged);
    assert_eq!(outcome.termination, TerminationReason::IterationCap);
    Ok(())
}

/// RFC 081 §3, *what this does not say*: each variable alone is right and the
/// point is not. The minimum is `(3, −3)`; at `(0, 0)` each slope is `3e-12`,
/// within `Q_jj · tolerance`, because the two variables nearly cancel.
#[test]
fn convergence_is_judged_one_variable_at_a_time() -> Result<(), SolverError> {
    let near = 0.999_999_999_999;
    let problem = plane(
        [[1.0, near], [near, 1.0]],
        [-3e-12, 3e-12],
        [-5.0, -5.0],
        [5.0, 5.0],
        0.5,
    );
    let outcome = solve(&problem, [0.0; 2], &run(10, 1e-8))?;
    assert_eq!(outcome.status, SolveStatus::Converged);
    assert_eq!(outcome.iterations, 1);
    assert!(outcome.x.iter().all(|x| x.abs() < 1e-8), "{:?}", outcome.x);
    Ok(())
}

type Q = Q32<16>;

fn raw(value: i32) -> Q {
    Q::from_raw(value)
}

/// `f = ½ q x² + c x` on `[0, 1]`, in steps of `2^-16`.
struct Line {
    q: One,
    c: [Q; 1],
    step: Q,
}

struct One(Q);

impl MatrixAccess for One {
    type Scalar = Q;
    fn dims(&self) -> Dim2 {
        Dim2::new(1, 1)
    }
    fn dimension_kind(&self) -> DimensionKind {
        DimensionKind::Static
    }
    fn get(&self, _: usize, _: usize) -> Result<Q, SolverError> {
        Ok(self.0)
    }
}

impl QuadraticObjective for Line {
    type Hessian = One;
    fn hessian(&self) -> &One {
        &self.q
    }
    fn linear_term(&self) -> &[Q] {
        &self.c
    }
}

const LOWER: [Q; 1] = [Q::from_raw(0)];
const UPPER: [Q; 1] = [Q::from_raw(1 << 16)];

impl BoxBounds for Line {
    type Inequalities = NoInequalities;
    fn lower_bounds(&self) -> &[Q] {
        &LOWER
    }
    fn upper_bounds(&self) -> &[Q] {
        &UPPER
    }
}

impl Stepped for Line {
    fn step(&self) -> Q {
        self.step
    }
}

/// The same function as a custom objective, which says only its gradient.
struct Opaque(Line);

impl Objective for Opaque {
    type Scalar = Q;
    fn variables(&self) -> usize {
        1
    }
    fn gradient_into(&self, x: &[Q], grad: &mut [Q]) -> Result<(), SolverError> {
        self.0.quadratic_gradient_into(x, grad)
    }
}

impl BoxBounds for Opaque {
    type Inequalities = NoInequalities;
    fn lower_bounds(&self) -> &[Q] {
        &LOWER
    }
    fn upper_bounds(&self) -> &[Q] {
        &UPPER
    }
}

impl Stepped for Opaque {
    fn step(&self) -> Q {
        self.0.step
    }
}

/// Amendment 5: a cost of a few steps and no curvature, at the wrong end of the
/// box. The step rounds to nothing, so `x` stays at 0, and the minimum is 1.
/// A variable without curvature and without a price is excused nothing.
#[test]
fn a_small_cost_without_curvature_is_not_converged_at_the_wrong_end() -> Result<(), SolverError> {
    for k in 2..=8 {
        let line = || Line {
            q: One(raw(0)),
            c: [raw(-k)],
            step: raw(1 << 8),
        };
        let quadratic = solve(&line(), [raw(0)], &run(100, raw(16)))?;
        let custom = solve(&Opaque(line()), [raw(0)], &run(100, raw(16)))?;
        for outcome in [quadratic, custom] {
            assert_eq!(outcome.x, [raw(0)], "k = {k}");
            assert_eq!(outcome.status, SolveStatus::NotConverged, "k = {k}");
            assert_eq!(outcome.termination, TerminationReason::NoProgress);
            assert_eq!(outcome.iterations, 1, "it stops when x stays");
        }
    }
    Ok(())
}

/// Amendment 5: curvature `0.001` and the minimum at `0.5`. The computed slope is
/// within a few steps of zero over a fifth of the box, so an allowance of a
/// fixed number of steps would confirm a point `0.12` away.
#[test]
fn a_small_curvature_is_not_converged_far_from_its_minimum() -> Result<(), SolverError> {
    let line = || Line {
        q: One(raw(66)),
        c: [raw(-33)],
        step: raw(10 << 16),
    };
    let quadratic = solve(&line(), [raw(0)], &run(2000, raw(16)))?;
    let custom = solve(&Opaque(line()), [raw(0)], &run(2000, raw(16)))?;
    for outcome in [quadratic, custom] {
        let away = (outcome.x[0].to_f64() - 0.5).abs();
        assert!(
            outcome.status == SolveStatus::NotConverged || away <= 0.01,
            "converged {away} away"
        );
    }
    Ok(())
}

/// `Q = ½I + ½·11ᵀ`: every variable is coupled to every other, so the slope's
/// terms are large beside the slope.
struct Coupled<const N: usize> {
    hessian: CoupledMatrix<N>,
    c: [f32; N],
    lo: [f32; N],
    hi: [f32; N],
}

struct CoupledMatrix<const N: usize>;

impl<const N: usize> MatrixAccess for CoupledMatrix<N> {
    type Scalar = f32;
    fn dims(&self) -> Dim2 {
        Dim2::new(N, N)
    }
    fn dimension_kind(&self) -> DimensionKind {
        DimensionKind::Static
    }
    fn get(&self, row: usize, col: usize) -> Result<f32, SolverError> {
        Ok(if row == col { 1.0 } else { 0.5 })
    }
}

impl<const N: usize> QuadraticObjective for Coupled<N> {
    type Hessian = CoupledMatrix<N>;
    fn hessian(&self) -> &CoupledMatrix<N> {
        &self.hessian
    }
    fn linear_term(&self) -> &[f32] {
        &self.c
    }
}

impl<const N: usize> BoxBounds for Coupled<N> {
    type Inequalities = NoInequalities;
    fn lower_bounds(&self) -> &[f32] {
        &self.lo
    }
    fn upper_bounds(&self) -> &[f32] {
        &self.hi
    }
}

impl<const N: usize> Stepped for Coupled<N> {
    fn step(&self) -> f32 {
        1.0 / (1.0 + 0.5 * (N as f32 - 1.0))
    }
}

/// With its minimum at a point of `[0.5, 1]ᴺ`.
fn coupled<const N: usize>() -> Coupled<N> {
    let mut seed = 7_u64;
    let mut unit = move || {
        seed = seed
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        (seed >> 11) as f64 / (1_u64 << 53) as f64
    };
    let best: [f64; N] = core::array::from_fn(|_| 0.5 + 0.5 * unit());
    let total: f64 = best.iter().sum();
    Coupled {
        hessian: CoupledMatrix,
        c: core::array::from_fn(|i| -((0.5 * best[i] + 0.5 * total) as f32)),
        lo: [-10.0; N],
        hi: [10.0; N],
    }
}

/// How far the farthest variable is from its best value, the others held,
/// computed in `f64` from the stored data.
fn farthest_alone<const N: usize>(problem: &Coupled<N>, x: &[f32; N]) -> f64 {
    let total: f64 = x.iter().map(|&v| f64::from(v)).sum();
    x.iter()
        .zip(&problem.c)
        .map(|(&xj, &cj)| {
            let xj = f64::from(xj);
            let slope = 0.5 * xj + 0.5 * total + f64::from(cj);
            ((xj - slope).clamp(-10.0, 10.0) - xj).abs()
        })
        .fold(0.0, f64::max)
}

/// Amendment 5: over `f32` the rounding of a slope grows with the terms. An
/// allowance that grows with it confirms a point hundreds of tolerances away.
#[test]
fn many_coupled_variables_are_not_converged_far_from_their_best_values() -> Result<(), SolverError>
{
    let problem = coupled::<1000>();
    let tolerance = 1e-6_f32;
    // The point stops moving at iteration 9,417; a rule with 8 units of the
    // terms confirms it at 5,215, 776 tolerances away.
    let outcome = solve(&problem, [0.0; 1000], &run(5_300, tolerance))?;
    let away = farthest_alone(&problem, &outcome.x) / f64::from(tolerance);
    assert!(
        outcome.status == SolveStatus::NotConverged || away <= 8.0,
        "converged {away} tolerances away"
    );
    Ok(())
}

/// A quadratic told only through its gradient, which counts the calls and,
/// as one with a logarithm would, has no value outside the box.
struct Counted {
    target: [f64; 3],
    lo: [f64; 3],
    hi: [f64; 3],
    gradients: Cell<u32>,
}

impl Counted {
    fn new(target: [f64; 3]) -> Self {
        Counted {
            target,
            lo: [0.0; 3],
            hi: [1.0; 3],
            gradients: Cell::new(0),
        }
    }
}

impl Objective for Counted {
    type Scalar = f64;
    fn variables(&self) -> usize {
        3
    }
    fn gradient_into(&self, x: &[f64], grad: &mut [f64]) -> Result<(), SolverError> {
        self.gradients.set(self.gradients.get() + 1);
        let bounds = self.lo.iter().zip(&self.hi);
        if x.iter().zip(bounds).any(|(x, (lo, hi))| x < lo || x > hi) {
            return Err(SolverError::NumericalDomain);
        }
        for ((g, &x), &t) in grad.iter_mut().zip(x).zip(&self.target) {
            *g = x - t;
        }
        Ok(())
    }
}

impl BoxBounds for Counted {
    type Inequalities = NoInequalities;
    fn lower_bounds(&self) -> &[f64] {
        &self.lo
    }
    fn upper_bounds(&self) -> &[f64] {
        &self.hi
    }
}

impl Stepped for Counted {
    fn step(&self) -> f64 {
        0.5
    }
}

/// A custom objective is judged only once the point has stopped, with one
/// gradient for each variable that has room to move.
#[test]
fn a_custom_objective_costs_a_gradient_for_each_variable_tried() -> Result<(), SolverError> {
    let problem = Counted::new([0.5, 0.25, 0.75]);
    let outcome = solve(&problem, [0.0; 3], &run(100, 1e-9))?;
    assert_eq!(outcome.status, SolveStatus::Converged);
    // One at the start, one after each step, and three to judge the last.
    assert_eq!(problem.gradients.get(), outcome.iterations + 1 + 3);
    Ok(())
}

/// Under constant iteration the test is made once, at the end, of every
/// variable: the work does not depend on what it finds.
#[cfg(feature = "constant-iteration")]
#[test]
fn constant_iteration_tries_every_variable_once() -> Result<(), SolverError> {
    let mut run = config(40, 1e-9, TimingMode::ConstantIteration);
    for (target, status) in [
        // Inside, on a bound, outside; then every one of them on a bound.
        ([0.5, 1.0, 2.0], SolveStatus::Converged),
        ([-1.0, -1.0, 2.0], SolveStatus::Converged),
    ] {
        let problem = Counted::new(target);
        let outcome = solve(&problem, [0.0; 3], &run)?;
        assert_eq!(outcome.status, status, "{target:?}");
        assert_eq!(problem.gradients.get(), 40 + 1 + 3, "{target:?}");
    }
    // A run that fails does the same work.
    run.max_iterations = 2;
    let problem = Counted::new([0.3, 0.6, 0.9]);
    let outcome = solve(&problem, [0.0; 3], &run)?;
    assert_eq!(outcome.status, SolveStatus::NotConverged);
    assert_eq!(problem.gradients.get(), 2 + 1 + 3);
    Ok(())
}

/// A variable is moved in a copy: `x` is the last iterate, whatever the test
/// does, and an error of the gradient at a moved point is returned.
#[test]
fn a_gradient_error_in_the_test_leaves_the_last_iterate() -> Result<(), SolverError> {
    /// Refuses the second call that is not at the start or an iterate.
    struct Refuses {
        inner: Counted,
        at: u32,
    }
    impl Objective for Refuses {
        type Scalar = f64;
        fn variables(&self) -> usize {
            3
        }
        fn gradient_into(&self, x: &[f64], grad: &mut [f64]) -> Result<(), SolverError> {
            self.inner.gradient_into(x, grad)?;
            if self.inner.gradients.get() == self.at {
                return Err(SolverError::NumericalDomain);
            }
            Ok(())
        }
    }
    impl BoxBounds for Refuses {
        type Inequalities = NoInequalities;
        fn lower_bounds(&self) -> &[f64] {
            &self.inner.lo
        }
        fn upper_bounds(&self) -> &[f64] {
            &self.inner.hi
        }
    }
    impl Stepped for Refuses {
        fn step(&self) -> f64 {
            0.5
        }
    }

    let clean = Counted::new([0.5, 0.25, 0.75]);
    let answer = solve(&clean, [0.0; 3], &run(100, 1e-9))?;
    // The second variable's moved point.
    let problem = Refuses {
        inner: Counted::new([0.5, 0.25, 0.75]),
        at: clean.gradients.get() - 1,
    };
    let mut x = FixedVector::from_array([0.0; 3]);
    let result = solve_stepped(&problem, &mut x, &mut workspace::<3>(), &run(100, 1e-9));
    assert_eq!(result.err(), Some(SolverError::NumericalDomain));
    assert_eq!(x.as_slice(), answer.x);
    Ok(())
}
