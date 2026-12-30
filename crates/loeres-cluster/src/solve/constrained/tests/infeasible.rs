//! `Infeasible` and what a workspace gives back (RFC 081 §5, §0.9).

use super::*;

/// `min ½‖x − t‖²` over `x0 + x1 ≤ b₀` and `−x0 − x1 ≤ b₁`, on `±10`.
fn band(target: f64, b: [f64; 2]) -> Dense {
    projection(2, &[1.0, 1.0, -1.0, -1.0], &b, &[target, target])
}

/// `x0 + x1 ≤ −1` and `x0 + x1 ≥ 1`: no point.
fn empty() -> Dense {
    band(0.0, [-1.0, -1.0])
}

fn run(sweeps: u32, projection_tolerance: f64) -> ConstrainedConfig<f64> {
    limits(20, 1e-9, sweeps, projection_tolerance)
}

/// `run` with iterations enough to converge to `1e-9` from any step here.
fn long(projection_tolerance: f64) -> ConstrainedConfig<f64> {
    limits(200, 1e-9, 1_000, projection_tolerance)
}

type Outcome = (
    Result<ClusterRecord<ConstrainedReport<f64>>, SolverError>,
    Vec<f64>,
    ConstrainedWorkspace<f64>,
);

fn solve_band(problem: &Dense, step: f64, config: &ConstrainedConfig<f64>) -> Outcome {
    let mut x = dv(&[0.25, 0.5]);
    let mut ws = ConstrainedWorkspace::new(2, 2).unwrap();
    let record = solve_stepped(problem, step, &mut x, &mut ws, config, &scan());
    let x = coords(&x);
    (record, x, ws)
}

/// The weights of an `Infeasible`, checked: with `a = Aᵀλ` they are two equal
/// weights to rounding, and `φ` is above the tolerance term.
fn assert_proof(weights: Option<&[f64]>, projection_tolerance: f64) {
    let weights = weights.expect("an infeasible solve keeps its weights");
    let [first, second] = [weights[0], weights[1]];
    assert!(first >= 0.0 && second >= 0.0);
    let column: f64 = first - second;
    let phi = 2.0 * (column * if column >= 0.0 { -10.0 } else { 10.0 }) + first + second;
    assert!(phi > projection_tolerance * (first + second), "{weights:?}");
}

#[test]
fn an_empty_set_is_proved_in_the_first_projection() {
    let (record, x, ws) = solve_band(&empty(), 0.5, &run(100_000, 1e-10));
    let report = record.unwrap();
    let report = report.report();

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
}

/// Below 64 sweeps the only test is at the last one, and before 32 there are no
/// multipliers to take a growth from. The two here differ by what the start
/// left, so it takes a few sweeps for them to outweigh it.
#[test]
fn a_cap_below_the_first_test_is_tried_at_its_last_sweep() {
    for (cap, proved) in [
        (1, false),
        (2, false),
        (8, true),
        (31, true),
        (32, true),
        (63, true),
    ] {
        let (record, _, ws) = solve_band(&empty(), 0.5, &run(cap, 1e-10));
        let status = record.unwrap().report().status();
        assert_eq!(status == SolveStatus::Infeasible, proved, "cap {cap}");
        if proved {
            assert_proof(ws.infeasibility_weights(), 1e-10);
        }
    }
}

/// `x0 + x1 ≤ 0.5` and `x0 + x1 ≥ 0.5 + 1e-6` (RFC 081 §0.9): empty, and
/// within a tolerance of `1e-4` a point will do.
#[test]
fn a_set_empty_by_less_than_the_tolerance_is_not_infeasible() {
    let problem = band(1.0, [0.5, -0.5 - 1e-6]);
    let (record, _, ws) = solve_band(&problem, 0.5, &long(1e-4));
    assert_eq!(record.unwrap().report().status(), SolveStatus::Converged);
    assert_eq!(ws.infeasibility_weights(), None);

    let (record, _, ws) = solve_band(&problem, 0.5, &long(1e-10));
    assert_eq!(record.unwrap().report().status(), SolveStatus::Infeasible);
    assert_proof(ws.infeasibility_weights(), 1e-10);
}

/// `min ½‖x − (2, 2)‖²` with `x0 + x1 ≤ 2`: the minimum is `(1, 1)`, where
/// `∇f = (−1, −1)`, so the row's price is 1 and the other row's is 0. The
/// minimum is `(2 − δ)²/4` with the row at `2 + δ`, a fall of `δ` to first
/// order.
#[test]
fn the_prices_are_of_the_objective_per_unit_of_the_row() {
    let problem = band(2.0, [2.0, 10.0]);
    // A price does not depend on the step that found it.
    for step in [0.25, 0.5, 1.0] {
        let (record, x, ws) = solve_band(&problem, step, &long(1e-10));
        assert_eq!(record.unwrap().report().status(), SolveStatus::Converged);
        assert!(
            (x[0] - 1.0).abs() < 1e-8 && (x[1] - 1.0).abs() < 1e-8,
            "{x:?}"
        );
        let prices = ws.constraint_prices().expect("converged");
        assert!((prices[0] - 1.0).abs() < 1e-7, "{step} {prices:?}");
        assert_eq!(prices[1], 0.0);
        assert_eq!(ws.infeasibility_weights(), None);
    }
}

#[test]
fn a_workspace_offers_nothing_but_what_the_last_solve_found() {
    let mut ws = ConstrainedWorkspace::new(2, 2).unwrap();
    assert_eq!(ws.infeasibility_weights(), None);
    assert_eq!(ws.constraint_prices(), None);

    let config = run(10_000, 1e-10);
    let feasible = band(2.0, [2.0, 10.0]);
    let mut x = dv(&[0.0, 0.0]);
    solve_stepped(&feasible, 0.5, &mut x, &mut ws, &config, &scan()).unwrap();
    assert!(ws.constraint_prices().is_some() && ws.infeasibility_weights().is_none());

    solve_stepped(&empty(), 0.5, &mut x, &mut ws, &config, &scan()).unwrap();
    assert!(ws.constraint_prices().is_none() && ws.infeasibility_weights().is_some());

    // Not converged.
    let mut one = config;
    one.max_iterations = 1;
    let mut x = dv(&[0.0, 0.0]);
    let record = solve_stepped(&feasible, 0.01, &mut x, &mut ws, &one, &scan()).unwrap();
    assert_eq!(record.report().status(), SolveStatus::NotConverged);
    assert_eq!(ws.constraint_prices(), None);
    assert_eq!(ws.infeasibility_weights(), None);

    // After an error, also one refused before the first iteration.
    let mut x = dv(&[0.0, 0.0]);
    solve_stepped(&empty(), 0.5, &mut x, &mut ws, &config, &scan()).unwrap();
    let cancelled = ClusterCancellationToken::new();
    cancelled.cancel();
    let context =
        ClusterExecutionContext::new(cancelled, 0, ClusterValidationPolicy::ValidateAllInputs);
    assert!(solve_stepped(&empty(), 0.5, &mut x, &mut ws, &config, &context).is_err());
    assert_eq!(ws.constraint_prices(), None);
    assert_eq!(ws.infeasibility_weights(), None);
}
