//! The bound on the objective, and `max_objective_gap`, for the box kernel
//! (RFC 081 §4).

use loeres::{BoxConfig, BoxReport, Fault, Input, InputFault, SolveStatus, SolverError, Step};
use loeres_backend_static::array::FixedVector;

use super::fixtures::{quad2, workspace};
use crate::config::TimingMode;
use crate::solve::solve_box;

/// `quad2` is `½|x − (0.5, −0.5)|²`, whose minimum, zero, is inside its box.
/// From `(−1, 1)`, with the given limits: the report and `f(x) − f*`.
fn solve(
    max_iterations: u32,
    max_objective_gap: Option<f64>,
) -> Result<(BoxReport<f64>, f64), SolverError> {
    let mut x = FixedVector::from_array([-1.0, 1.0]);
    let mut config = BoxConfig::new(Step::Uniform(0.5), 1e-9);
    config.max_iterations = max_iterations;
    config.max_objective_gap = max_objective_gap;
    let report = solve_box(
        &quad2(),
        &mut x,
        &mut workspace(),
        &config,
        TimingMode::EarlyExitAllowed,
    )?;
    let [x0, x1] = [x.as_slice()[0], x.as_slice()[1]];
    Ok((report, 0.5 * ((x0 - 0.5).powi(2) + (x1 + 0.5).powi(2))))
}

/// Converged or not, the bound is at least how far the objective is above its
/// minimum, and it shrinks with that.
#[test]
fn the_bound_is_at_least_the_difference_converged_or_not() -> Result<(), SolverError> {
    let mut last = f64::INFINITY;
    for max_iterations in [1, 3, 8, 100] {
        let (report, difference) = solve(max_iterations, None)?;
        let bound = report.objective_gap_bound();
        assert!(
            bound.is_some_and(|bound| bound >= difference && bound < last),
            "{max_iterations}: {bound:?} for {difference}"
        );
        last = bound.unwrap_or(last);
    }
    assert!(last < 1e-8, "{last}");
    Ok(())
}

/// With `max_objective_gap` set, `Converged` needs a bound within it.
#[test]
fn a_max_objective_gap_holds_converged_to_the_bound() -> Result<(), SolverError> {
    let (without, _) = solve(5_000, None)?;
    let (loose, _) = solve(5_000, Some(1.0))?;
    assert_eq!(without.status(), SolveStatus::Converged);
    assert_eq!(loose.status(), SolveStatus::Converged);
    assert_eq!(loose.iterations_executed(), without.iterations_executed());

    let (tight, difference) = solve(5_000, Some(1e-12))?;
    assert_eq!(tight.status(), SolveStatus::Converged);
    assert!(tight.iterations_executed() > without.iterations_executed());
    assert!(difference <= 1e-12, "{difference}");

    // Too few iterations for the bound, though the point passes the test.
    let (cut_off, _) = solve(without.iterations_executed(), Some(1e-12))?;
    assert_eq!(cut_off.status(), SolveStatus::NotConverged);
    Ok(())
}

#[test]
fn a_max_objective_gap_that_is_negative_or_not_finite_is_named() {
    let named = |fault| InputFault::new(Input::MaxObjectiveGap, fault);
    for (value, expected) in [
        (-1.0, SolverError::InvalidInput(named(Fault::Negative))),
        (
            f64::NAN,
            SolverError::NonFiniteInput(named(Fault::NotFinite)),
        ),
    ] {
        assert_eq!(solve(10, Some(value)).err(), Some(expected));
    }
}
