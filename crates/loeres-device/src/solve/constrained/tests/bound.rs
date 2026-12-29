//! The bound on the objective with rows (RFC 081 §4).

use super::*;
use crate::solve::solve_constrained;

/// `½|x|² − 2x₀ − 2x₁` with `x₀ + x₁ ≤ b`: with `b = 1` the minimum is
/// `−1.75`, at `(0.5, 0.5)`.
fn program(b: f64) -> Qp2x1 {
    Qp2x1 {
        q: identity_2x2(),
        c: FixedVector::from_array([-2.0, -2.0]),
        lo: FixedVector::from_array([-10.0, -10.0]),
        hi: FixedVector::from_array([10.0, 10.0]),
        a: FixedMatrix::from_row_major_array([1.0, 1.0]),
        b: FixedVector::from_array([b]),
    }
}

/// The report and `f(x) − f*` of the program with `b = 1`.
fn solve(
    b: f64,
    max_iterations: u32,
    max_objective_gap: Option<f64>,
) -> Result<(ConstrainedReport<f64>, f64), SolverError> {
    let mut x = FixedVector::from_array([0.0, 0.0]);
    let mut config = ConstrainedConfig::new(Step::Uniform(0.4), 1e-9, 1e-9);
    config.max_iterations = max_iterations;
    config.max_objective_gap = max_objective_gap;
    let report = solve_constrained(
        &program(b),
        &mut x,
        &mut workspace_2x1(),
        &config,
        TimingMode::EarlyExitAllowed,
    )?;
    let [x0, x1] = [x.as_slice()[0], x.as_slice()[1]];
    Ok((report, 0.5 * (x0 * x0 + x1 * x1) - 2.0 * (x0 + x1) + 1.75))
}

#[test]
fn the_bound_counts_the_price_of_a_row_at_its_limit() -> Result<(), SolverError> {
    for max_iterations in [1, 4, 2000] {
        let (report, difference) = solve(1.0, max_iterations, None)?;
        let bound = report.objective_gap_bound();
        assert!(
            bound.is_some_and(|bound| bound >= difference),
            "{max_iterations}: {bound:?} for {difference}"
        );
    }
    // At the minimum the slopes and the row's price cancel.
    let (report, _) = solve(1.0, 2000, None)?;
    let bound = report.objective_gap_bound();
    assert!(bound.is_some_and(|bound| bound < 1e-6), "{bound:?}");
    Ok(())
}

/// No point of the box meets `x₀ + x₁ ≤ −30`.
#[test]
fn a_broken_row_gives_no_bound() -> Result<(), SolverError> {
    let (report, _) = solve(-30.0, 50, None)?;
    assert!(report.max_constraint_violation() > 1.0);
    assert_eq!(report.objective_gap_bound(), None);
    Ok(())
}

#[test]
fn a_max_objective_gap_holds_converged_to_the_bound_with_rows() -> Result<(), SolverError> {
    let (loose, _) = solve(1.0, 2000, Some(1.0))?;
    assert_eq!(loose.status(), SolveStatus::Converged);
    assert!(loose.objective_gap_bound().is_some_and(|gap| gap <= 1.0));

    let (never, _) = solve(1.0, 2000, Some(0.0))?;
    assert_eq!(never.status(), SolveStatus::NotConverged);
    assert_eq!(never.termination(), TerminationReason::NoProgress);
    assert!(never.objective_gap_bound().is_some_and(|gap| gap > 0.0));
    Ok(())
}
