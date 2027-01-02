//! No loop reads more entries of `Q` and `A` than it has counted (RFC 083,
//! Amendment 2): asked at every read, by the matrices of the cases.

use loeres::{SolveStatus, Step, TerminationReason};

use super::cases::{self, Case, Problem, Settings};
use super::context;

#[test]
fn no_loop_reads_more_than_it_has_counted() {
    for case in cases::all() {
        let (outcome, watched) = cases::solve(&case, &case.settings, &context());
        let outcome = outcome.unwrap_or_else(|e| panic!("{}: {e:?}", case.name));
        let (counted, read) = watched.unwrap_or_else(|| panic!("{}: no loop", case.name));
        assert!(
            read > 0 && read <= counted,
            "{}: {read} of {counted}",
            case.name
        );
        println!(
            "{:34} {:3} iterations, {:?}, {:?}: read {read}, counted {counted}",
            case.name, outcome.iterations, outcome.status, outcome.termination
        );
    }
}

/// The cases end in the ways they are named for, so that the parts they are
/// meant to reach are reached.
#[test]
fn the_cases_are_what_they_say() {
    let outcome = |name: &str| {
        let case = cases::all().into_iter().find(|c| c.name == name);
        let case = case.unwrap_or_else(|| panic!("{name}"));
        let (outcome, _) = cases::solve(&case, &case.settings, &context());
        outcome.unwrap_or_else(|e| panic!("{name}: {e:?}"))
    };
    for name in [
        "box, converging",
        "custom, converging",
        "rows, converging",
        "rows, converged by refinement",
    ] {
        assert_eq!(outcome(name).status, SolveStatus::Converged, "{name}");
    }
    let empty = outcome("rows, empty");
    assert_eq!(empty.status, SolveStatus::Infeasible);
    assert!(outcome("rows, a sweep cap of 1").cap_hits > 0);
    let held = outcome("rows, held and not met");
    assert_eq!(held.cap_hits, held.iterations);
    for name in [
        "custom, stopped at once",
        "rows, refined at every iteration",
    ] {
        let stopped = outcome(name);
        let cap = (TerminationReason::IterationCap, 8);
        assert_eq!((stopped.termination, stopped.iterations), cap, "{name}");
    }
}

/// `½‖x‖² − ½(x₀ + x₁)` on `±10`, and one iteration from zero.
fn one_iteration(a: &[f64], b: &[f64], settings: Settings) -> Case {
    let problem = cases::quadratic(&[1.0, 0.0, 0.0, 1.0], &[-0.5, -0.5], 10.0, a, b);
    Case {
        name: "one iteration",
        problem: Problem::Rows(problem),
        start: vec![0.0; 2],
        settings,
    }
}

fn counted(case: &Case) -> u64 {
    let (outcome, watched) = cases::solve(case, &case.settings, &context());
    assert!(outcome.is_ok(), "{outcome:?}");
    watched.expect("a loop").0
}

/// Solves short enough to count by hand, so that each charge of the table is
/// made where its read is. `n = 2` and `m = 1`: a gradient is 14, a reading of
/// the rows 22, the prices on a variable 9.
#[test]
fn the_count_of_a_solve_is_what_the_table_has() {
    let (gradient, rows, column) = (14, 22, 9);
    let settings = Settings {
        step: Step::Uniform(1.0),
        max_iterations: 1,
        ..cases::DEFAULTS
    };
    let row = [1.0, 1.0];

    // A row that never binds, and a step onto the minimizer: one sweep and
    // its violation; the gradient before and after it; `price_rows`, the rows
    // met, each variable's prices; the bound; the violation reported.
    let inactive = one_iteration(&row, &[10.0], settings);
    let test = 3 * rows + 2 * column;
    let bound = 3 * rows + gradient;
    assert_eq!(
        counted(&inactive),
        2 * gradient + 3 * rows + test + bound + rows
    );

    // A row that binds, within a wide tolerance after one sweep: the rows it
    // holds are read too.
    let loose = Settings {
        projection_tolerance: 1.0,
        ..settings
    };
    let held = one_iteration(&row, &[0.5], loose);
    assert_eq!(
        counted(&held),
        2 * gradient + 4 * rows + test + bound + rows
    );

    // A test that fails: one variable, the slopes, 16 passes of 3 readings,
    // and one variable again.
    let short = Settings {
        step: Step::Uniform(0.1),
        ..settings
    };
    let refined = one_iteration(&row, &[10.0], short);
    let test = 3 * rows + column + 2 * column + 16 * 3 * rows + column;
    assert_eq!(
        counted(&refined),
        2 * gradient + 3 * rows + test + bound + rows
    );

    // An empty set proved at the only sweep, by the first weights tried: the
    // gradient, the sweep, the proof, the violation.
    let last = Settings {
        sweeps: 1,
        ..settings
    };
    let empty = one_iteration(&row, &[-30.0], last);
    assert_eq!(counted(&empty), gradient + 2 * rows + rows + rows);
}
