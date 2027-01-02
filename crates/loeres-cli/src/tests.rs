use super::*;
use loeres::{Extent, Fault, Input, InputFault, SolverError};

const UNNAMED: InputFault = InputFault::new(Input::Unspecified, Fault::Rejected);

fn trivial_problem() -> read::Problem {
    read::Problem {
        n: 1,
        m: 0,
        quadratic: vec![2.0],
        linear: vec![-2.0],
        lower: vec![-10.0],
        upper: vec![10.0],
        constraint_matrix: Vec::new(),
        constraint_rhs: Vec::new(),
        initial: vec![0.0],
        initial_is_default: true,
        sugar_objective: None,
    }
}

fn trivial_config() -> read::Config {
    read::Config {
        max_iterations: 5_000,
        tolerance: 1e-10,
        step_scale: None,
        projection_max_sweeps: 100_000,
        projection_tolerance: 1e-10,
    }
}

/// A writer whose every `write` fails exactly as a closed pipe's does
/// (`0.32.1` repair handoff S2), without spawning a real process or racing
/// a real scheduler to close it in time.
struct AlwaysBrokenPipe;

impl Write for AlwaysBrokenPipe {
    fn write(&mut self, _buf: &[u8]) -> io::Result<usize> {
        Err(io::Error::from(io::ErrorKind::BrokenPipe))
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

/// `0.32.1` repair handoff S2: `tests/exit_statuses.rs`'s two closed-pipe
/// arms assert membership in `{0, 5}`, and `0` is `EXIT_SOLVED` -- the
/// outcome in which the pipe never broke at all, so a run that happens to
/// win the race proves nothing. `print_solved` is private, so the
/// deterministic version of this test belongs here, where the `W: Write`
/// seam `0.32.0` slice 6 opened is reachable without adding a third `pub`
/// item to this crate (P1 inverted; the count is two and stays two).
#[test]
fn print_solved_propagates_a_broken_pipe_rather_than_panicking() {
    let problem = trivial_problem();
    let config = trivial_config();
    let solved = match solve::solve(&problem, &config, solve::MaxWork::default()) {
        Outcome::Solved(solved) => *solved,
        Outcome::Refused(refusal) => {
            panic!("expected a solve, got a refusal: {:?}", refusal.error)
        }
    };
    let mut out = AlwaysBrokenPipe;
    let error = print_solved(
        &problem,
        &config,
        solve::MaxWork::default(),
        solved,
        &mut out,
    )
    .expect_err("a writer that always fails must make print_solved return Err, not panic");
    assert_eq!(error.kind(), io::ErrorKind::BrokenPipe);
}

/// Review 185 §3: "prove it at the boundary in both directions -- a value
/// just inside and just outside -- not only at the extremes." Both bounds
/// of `1e-4 ..= 1e6` are checked from each side; the extremes (a reader's
/// own `2.0`, and the subnormal that started this rule) are checked too,
/// but checking only those would not have caught a boundary off by one.
#[test]
fn render_f64_by_magnitude_is_plain_at_and_inside_the_lower_bound() {
    assert_eq!(render_f64_by_magnitude(1e-4), "0.0001");
    let just_inside = 1e-4 * 1.000_000_000_1;
    assert!(just_inside > 1e-4, "test fixture must be above the bound");
    assert!(!render_f64_by_magnitude(just_inside).contains('e'));
}

#[test]
fn render_f64_by_magnitude_is_scientific_just_below_the_lower_bound() {
    let just_below = 1e-4 * 0.999_999_999_9;
    assert!(just_below < 1e-4, "test fixture must be below the bound");
    let rendered = render_f64_by_magnitude(just_below);
    assert!(rendered.contains('e'), "{rendered}");
}

#[test]
fn render_f64_by_magnitude_is_plain_at_and_inside_the_upper_bound() {
    assert_eq!(render_f64_by_magnitude(1e6), "1000000");
    let just_inside = 1e6 * 0.999_999_999_9;
    assert!(just_inside < 1e6, "test fixture must be below the bound");
    assert!(!render_f64_by_magnitude(just_inside).contains('e'));
}

#[test]
fn render_f64_by_magnitude_is_scientific_just_above_the_upper_bound() {
    let just_above = 1e6 * 1.000_000_000_1;
    assert!(just_above > 1e6, "test fixture must be above the bound");
    let rendered = render_f64_by_magnitude(just_above);
    assert!(rendered.contains('e'), "{rendered}");
}

/// The rule is on magnitude, not sign: the same two edges, mirrored.
#[test]
fn render_f64_by_magnitude_boundary_holds_for_negative_values() {
    assert_eq!(render_f64_by_magnitude(-1e-4), "-0.0001");
    let just_below: f64 = -(1e-4 * 0.999_999_999_9);
    assert!(just_below.abs() < 1e-4);
    assert!(render_f64_by_magnitude(just_below).contains('e'));
    assert_eq!(render_f64_by_magnitude(-1e6), "-1000000");
    let just_above: f64 = -(1e6 * 1.000_000_000_1);
    assert!(just_above.abs() > 1e6);
    assert!(render_f64_by_magnitude(just_above).contains('e'));
}

#[test]
fn render_f64_by_magnitude_renders_zero_plainly() {
    assert_eq!(render_f64_by_magnitude(0.0), "0");
}

/// The reader's own `step_scale = 2.0` must come back as `2`, not `2e0`
/// (review 185 §3): the defect this rule replaces.
#[test]
fn render_f64_by_magnitude_shows_an_ordinary_value_as_the_reader_typed_it() {
    assert_eq!(render_f64_by_magnitude(2.0), "2");
}

/// The subnormal that motivated the rule in the first place (RFC 072 §0.5):
/// decimal would run past 400 characters, every one a zero.
#[test]
fn render_f64_by_magnitude_renders_a_subnormal_in_scientific_notation() {
    let rendered = render_f64_by_magnitude(1e-310);
    assert!(rendered.contains('e'), "{rendered}");
    assert!(rendered.len() < 20, "{rendered}");
}

/// RFC 079 §3.8: whatever error reaches the door, the line says more than its
/// code. `SolverError` is `#[non_exhaustive]`, so this list is hand-written.
#[test]
fn every_error_code_is_printed_with_a_sentence() {
    let problem = trivial_problem();
    for error in [
        SolverError::DimensionMismatch {
            input: Input::Unspecified,
            extent: Extent::Length,
            expected: 2,
            actual: 1,
        },
        SolverError::InvalidDimension(UNNAMED),
        SolverError::InvalidInput(UNNAMED),
        SolverError::NonFiniteInput(UNNAMED),
        SolverError::UnsupportedProblemStructure,
        SolverError::SingularMatrix,
        SolverError::IllConditioned,
        SolverError::NumericalDomain,
        SolverError::Overflow,
        SolverError::WorkspaceTooSmall,
        SolverError::Cancelled,
        SolverError::BackendUnavailable,
        SolverError::InternalInvariantViolation,
    ] {
        for step_scale in [None, Some((0.5, solve::STEP_SCALE_FROM_FILE))] {
            let Outcome::Refused(refusal) = solve::refused(error, &problem, step_scale) else {
                panic!("`refused` must refuse");
            };
            let line = refusal_line(&refusal);
            assert!(
                refusal.detail.is_some() || line.contains("a bug in this project"),
                "{error:?}, {step_scale:?}: {line}"
            );
        }
    }
}

/// Review 219 N1: a file under `/proc` reports `0` bytes while holding more
/// than the limit, so a size at or under the limit is never stated.
#[test]
fn a_size_is_stated_only_when_it_is_over_the_limit() {
    let limit = read::MAX_PROBLEM_FILE_BYTES;
    for length in [0, 1, limit] {
        assert_eq!(size_to_report(length), None, "{length}");
    }
    assert_eq!(size_to_report(limit + 1), Some(limit + 1));
}
