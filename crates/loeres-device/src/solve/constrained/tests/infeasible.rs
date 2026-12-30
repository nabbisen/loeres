//! `Infeasible` and what a workspace gives back (RFC 081 §5, §0.9).

use super::*;

/// `min ½‖x − t‖²` over `x0 + x1 ≤ b₀` and `−x0 − x1 ≤ b₁`, on `±10`.
fn band(target: f64, b: [f64; 2]) -> Qp2x2 {
    let mut problem = projection_program([1.0, 1.0, -1.0, -1.0], b, [target, target]);
    problem.lo = FixedVector::from_array([-10.0, -10.0]);
    problem.hi = FixedVector::from_array([10.0, 10.0]);
    problem
}

/// `x0 + x1 ≤ −1` and `x0 + x1 ≥ 1`: no point.
fn empty() -> Qp2x2 {
    band(0.0, [-1.0, -1.0])
}

/// The timing modes this build has.
const MODES: &[TimingMode] = &[
    TimingMode::EarlyExitAllowed,
    #[cfg(feature = "constant-iteration")]
    TimingMode::ConstantIteration,
];

fn run(sweeps: u32, projection_tolerance: f64, timing_mode: TimingMode) -> Run<f64> {
    Run {
        max_iterations: 20,
        tolerance: 1e-9,
        timing_mode,
        projection_max_sweeps: sweeps,
        projection_tolerance,
    }
}

/// `run` with iterations enough to converge to `1e-9` from any step here.
fn long(projection_tolerance: f64, timing_mode: TimingMode) -> Run<f64> {
    Run {
        max_iterations: 200,
        ..run(1_000, projection_tolerance, timing_mode)
    }
}

type Outcome = (
    Result<ConstrainedReport<f64>, SolverError>,
    [f64; 2],
    ConstrainedWorkspace<f64, 2, 2>,
);

fn solve(problem: &Qp2x2, step: f64, config: &Run<f64>) -> Outcome {
    let mut x = FixedVector::from_array([0.25, 0.5]);
    let mut ws = workspace_2x2();
    let report = solve_stepped(problem, step, &mut x, &mut ws, config);
    let x = [x.as_slice()[0], x.as_slice()[1]];
    (report, x, ws)
}

/// The weights of an `Infeasible`, checked: with `a = Aᵀλ` they are two equal
/// weights to rounding, and `φ` is above the tolerance term.
fn assert_proof(weights: Option<&[f64]>, projection_tolerance: f64) {
    let weights = weights.unwrap_or_default();
    assert_eq!(weights.len(), 2, "an infeasible solve keeps its weights");
    let [first, second] = [weights[0], weights[1]];
    assert!(first >= 0.0 && second >= 0.0);
    let column: f64 = first - second;
    let phi = 2.0 * (column * if column >= 0.0 { -10.0 } else { 10.0 }) + first + second;
    assert!(phi > projection_tolerance * (first + second), "{weights:?}");
}

#[test]
fn an_empty_set_is_proved_in_the_first_projection() -> Result<(), SolverError> {
    let config = run(100_000, 1e-10, TimingMode::EarlyExitAllowed);
    let (report, x, ws) = solve(&empty(), 0.5, &config);
    let report = report?;

    assert_eq!(report.status(), SolveStatus::Infeasible);
    assert_eq!(report.termination(), TerminationReason::InfeasibilityProved);
    // No iteration completed: `x` is the start, and its violation is reported.
    assert_eq!(report.iterations_executed(), 0);
    assert_eq!(x, [0.25, 0.5]);
    assert_eq!(report.max_constraint_violation(), 1.75);
    assert_eq!(report.projection_cap_hits(), 0);
    assert_eq!(report.objective_gap_bound(), None);
    assert_proof(ws.infeasibility_weights(), 1e-10);
    assert_eq!(ws.constraint_prices(), None);
    Ok(())
}

/// Below 64 sweeps the only test is at the last one, and before 32 there are no
/// multipliers to take a growth from. The two here differ by what the start
/// left, so it takes a few sweeps for them to outweigh it.
#[test]
fn a_cap_below_the_first_test_is_tried_at_its_last_sweep() -> Result<(), SolverError> {
    for (cap, proved) in [
        (1, false),
        (2, false),
        (8, true),
        (31, true),
        (32, true),
        (63, true),
    ] {
        let config = run(cap, 1e-10, TimingMode::EarlyExitAllowed);
        let (report, _, ws) = solve(&empty(), 0.5, &config);
        let status = report?.status();
        assert_eq!(status == SolveStatus::Infeasible, proved, "cap {cap}");
        if proved {
            assert_proof(ws.infeasibility_weights(), 1e-10);
        }
    }
    Ok(())
}

#[test]
#[cfg(feature = "constant-iteration")]
fn constant_iteration_runs_it_all_and_keeps_the_first_proof() -> Result<(), SolverError> {
    let early = run(300, 1e-10, TimingMode::EarlyExitAllowed);
    let (_, _, early_ws) = solve(&empty(), 0.5, &early);
    let config = run(300, 1e-10, TimingMode::ConstantIteration);
    let (report, _, ws) = solve(&empty(), 0.5, &config);
    let report = report?;

    assert_eq!(report.status(), SolveStatus::Infeasible);
    assert_eq!(report.termination(), TerminationReason::InfeasibilityProved);
    assert_eq!(report.iterations_executed(), 20);
    assert_eq!(report.projection_cap_hits(), 20);
    assert_eq!(report.objective_gap_bound(), None);
    assert!(report.max_constraint_violation() > 0.0);
    // The same first proof as the one that ended the early-exit solve.
    assert_eq!(ws.infeasibility_weights(), early_ws.infeasibility_weights());
    Ok(())
}

/// `x0 + x1 ≤ 0.5` and `x0 + x1 ≥ 0.5 + 1e-6` (RFC 081 §0.9): empty, and
/// within a tolerance of `1e-4` a point will do.
#[test]
fn a_set_empty_by_less_than_the_tolerance_is_not_infeasible() -> Result<(), SolverError> {
    let problem = band(1.0, [0.5, -0.5 - 1e-6]);
    for &mode in MODES {
        let (report, _, ws) = solve(&problem, 0.5, &long(1e-4, mode));
        assert_eq!(report?.status(), SolveStatus::Converged, "{mode:?}");
        assert_eq!(ws.infeasibility_weights(), None);

        let (report, _, ws) = solve(&problem, 0.5, &long(1e-10, mode));
        assert_eq!(report?.status(), SolveStatus::Infeasible, "{mode:?}");
        assert_proof(ws.infeasibility_weights(), 1e-10);
    }
    Ok(())
}

/// `min ½‖x − (2, 2)‖²` with `x0 + x1 ≤ 2`: the minimum is `(1, 1)`, where
/// `∇f = (−1, −1)`, so the row's price is 1 and the other row's is 0. The
/// minimum is `(2 − δ)²/4` with the row at `2 + δ`, a fall of `δ` to first
/// order.
#[test]
fn the_prices_are_of_the_objective_per_unit_of_the_row() -> Result<(), SolverError> {
    let problem = band(2.0, [2.0, 10.0]);
    for &mode in MODES {
        // A price does not depend on the step that found it.
        for step in [0.25, 0.5, 1.0] {
            let (report, x, ws) = solve(&problem, step, &long(1e-10, mode));
            assert_eq!(report?.status(), SolveStatus::Converged);
            assert!(
                (x[0] - 1.0).abs() < 1e-8 && (x[1] - 1.0).abs() < 1e-8,
                "{x:?}"
            );
            let prices = ws.constraint_prices().unwrap_or_default();
            assert_eq!(prices.len(), 2, "converged");
            assert!((prices[0] - 1.0).abs() < 1e-7, "{step} {prices:?}");
            assert_eq!(prices[1], 0.0);
            assert_eq!(ws.infeasibility_weights(), None);
        }
    }
    Ok(())
}

#[test]
fn a_workspace_offers_nothing_but_what_the_last_solve_found() -> Result<(), SolverError> {
    let mut ws = workspace_2x2();
    assert_eq!(ws.infeasibility_weights(), None);
    assert_eq!(ws.constraint_prices(), None);

    let config = run(10_000, 1e-10, TimingMode::EarlyExitAllowed);
    let feasible = band(2.0, [2.0, 10.0]);
    let mut x = FixedVector::from_array([0.0, 0.0]);
    solve_stepped(&feasible, 0.5, &mut x, &mut ws, &config)?;
    assert!(ws.constraint_prices().is_some() && ws.infeasibility_weights().is_none());

    solve_stepped(&empty(), 0.5, &mut x, &mut ws, &config)?;
    assert!(ws.constraint_prices().is_none() && ws.infeasibility_weights().is_some());

    // Not converged.
    let one = Run {
        max_iterations: 1,
        ..config
    };
    let mut x = FixedVector::from_array([0.0, 0.0]);
    let report = solve_stepped(&feasible, 0.01, &mut x, &mut ws, &one)?;
    assert_eq!(report.status(), SolveStatus::NotConverged);
    assert_eq!(ws.constraint_prices(), None);
    assert_eq!(ws.infeasibility_weights(), None);

    // After an error, also one refused before the first iteration.
    let mut x = FixedVector::from_array([0.0, 0.0]);
    solve_stepped(&empty(), 0.5, &mut x, &mut ws, &config)?;
    let mut x = FixedVector::from_array([f64::NAN, 0.0]);
    assert!(solve_stepped(&feasible, 0.5, &mut x, &mut ws, &config).is_err());
    assert_eq!(ws.constraint_prices(), None);
    assert_eq!(ws.infeasibility_weights(), None);
    Ok(())
}

/// Two rows in two variables within `±8`, over any type.
#[cfg(feature = "constant-iteration")]
mod both_modes {
    use super::*;

    struct Pair<S> {
        q: FixedMatrix<S, 2, 2, 4>,
        c: FixedVector<S, 2>,
        lo: FixedVector<S, 2>,
        hi: FixedVector<S, 2>,
        a: FixedMatrix<S, 2, 2, 4>,
        b: FixedVector<S, 2>,
    }

    impl<S: FiniteScalar + MetricScalar + AccumulateScalar> QuadraticObjective for Pair<S> {
        type Hessian = FixedMatrix<S, 2, 2, 4>;
        fn hessian(&self) -> &Self::Hessian {
            &self.q
        }
        fn linear_term(&self) -> &[S] {
            self.c.as_slice()
        }
    }

    impl<S: FiniteScalar + MetricScalar + AccumulateScalar> BoxBounds for Pair<S> {
        type Inequalities = loeres::HasInequalities;
        fn lower_bounds(&self) -> &[S] {
            self.lo.as_slice()
        }
        fn upper_bounds(&self) -> &[S] {
            self.hi.as_slice()
        }
    }

    impl<S: FiniteScalar + MetricScalar + AccumulateScalar> LinearInequalities for Pair<S> {
        type Constraints = FixedMatrix<S, 2, 2, 4>;
        fn constraint_matrix(&self) -> &Self::Constraints {
            &self.a
        }
        fn constraint_rhs(&self) -> &[S] {
            self.b.as_slice()
        }
    }

    /// Numbers that are multiples of `1/64`, so that every type holds them.
    struct Draws(u64);

    impl Draws {
        /// A multiple of `1/step` in `[-bound, bound]`.
        fn of(&mut self, bound: i64, step: i64) -> f64 {
            self.0 = self
                .0
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1);
            let span = (2 * bound * step + 1) as u64;
            ((self.0 >> 33) % span) as f64 / step as f64 - bound as f64
        }
    }

    #[derive(Default)]
    struct Tally {
        /// Proved by the early exit.
        proved: u32,
        /// Of those, an error under `ConstantIteration`.
        then_an_error: u32,
        /// Proved only under `ConstantIteration`.
        only_constant: u32,
    }

    /// Where the early exit proves, `ConstantIteration` answers the same with
    /// the same weights, or ends in an error it met afterwards. No feasible
    /// problem is proved empty by it.
    fn compare<S>(of: impl Fn(f64) -> S, least: S) -> Tally
    where
        S: FiniteScalar + MetricScalar + DivisibleScalar + AccumulateScalar + core::fmt::Debug,
    {
        let mut draws = Draws(0x51A7);
        let mut tally = Tally::default();
        for case in 0..600 {
            let feasible = case % 3 == 0;
            let point = [draws.of(2, 4), draws.of(2, 4)];
            let first = [draws.of(4, 8), draws.of(4, 8)];
            let second = match case % 2 {
                0 => [draws.of(4, 8), draws.of(4, 8)],
                _ => [-first[0], -first[1]],
            };
            let at = |a: [f64; 2]| a[0] * point[0] + a[1] * point[1];
            let b = if feasible {
                [at(first), at(second) + [0.0, 0.25][case / 3 % 2]]
            } else if case % 2 == 1 {
                [at(first), -at(first) - [0.0625, 0.25, 1.0][case / 2 % 3]]
            } else {
                [draws.of(40, 4), draws.of(40, 4)]
            };
            let target = [draws.of(3, 4), draws.of(3, 4)];
            let problem = Pair {
                q: FixedMatrix::from_row_major_array([1.0, 0.0, 0.0, 1.0].map(&of)),
                c: FixedVector::from_array([of(-target[0]), of(-target[1])]),
                lo: FixedVector::from_array([of(-8.0), of(-8.0)]),
                hi: FixedVector::from_array([of(8.0), of(8.0)]),
                a: FixedMatrix::from_row_major_array(
                    [first[0], first[1], second[0], second[1]].map(&of),
                ),
                b: FixedVector::from_array(b.map(&of)),
            };
            let cap = [1, 8, 63, 64, 100, 300, 1_000][case % 7];
            let solve = |timing_mode| {
                let mut x = FixedVector::from_array([of(0.25), of(0.5)]);
                let mut ws = ConstrainedWorkspace::<S, 2, 2>::filled(of(0.0));
                let run = Run {
                    max_iterations: 8,
                    tolerance: of(1.0 / 1024.0),
                    timing_mode,
                    projection_max_sweeps: cap,
                    projection_tolerance: least,
                };
                let report = solve_stepped(&problem, of(0.5), &mut x, &mut ws, &run);
                let weights = ws.infeasibility_weights().map(|w| [w[0], w[1]]);
                (report.map(|report| report.status()), weights)
            };
            let early = solve(TimingMode::EarlyExitAllowed);
            let constant = solve(TimingMode::ConstantIteration);
            let proved =
                |status: &Result<SolveStatus, SolverError>| *status == Ok(SolveStatus::Infeasible);
            if feasible {
                assert!(!proved(&early.0) && !proved(&constant.0), "case {case}");
            } else if proved(&early.0) {
                tally.proved += 1;
                if constant.0.is_err() {
                    tally.then_an_error += 1;
                } else {
                    assert_eq!(constant, early, "case {case} cap {cap}");
                }
            } else {
                tally.only_constant += u32::from(proved(&constant.0));
            }
        }
        tally
    }

    #[test]
    fn what_the_early_exit_proves_constant_iteration_proves_with_the_same_weights() {
        let double = compare(|v| v, f64::MIN_POSITIVE);
        let single = compare(|v| v as f32, f32::MIN_POSITIVE);
        let fixed = compare(
            // Multiples of `1/64`: the cast is exact.
            |v| loeres::scalar::Q32::<16>::from_raw((v * 65_536.0) as i32),
            loeres::scalar::Q32::<16>::from_raw(1),
        );
        assert!(double.proved > 100 && single.proved > 100 && fixed.proved > 100);
        assert_eq!((double.then_an_error, single.then_an_error), (0, 0));
    }
}
