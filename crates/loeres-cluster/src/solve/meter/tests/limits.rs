//! A solve that reaches a limit is the solve without it, stopped.

use std::time::{Duration, Instant};

use loeres::{SolveStatus, TerminationReason};

use super::cases::{self, Case, Outcome, Settings};
use super::context;

fn unlimited(case: &Case, settings: &Settings) -> (Outcome, u64) {
    let (outcome, watched) = cases::solve(case, settings, &context());
    let outcome = outcome.unwrap_or_else(|e| panic!("{}: {e:?}", case.name));
    (outcome, watched.map_or(0, |(counted, _)| counted))
}

/// The objective at a point within the rows, as near its minimum as a long
/// solve gets.
fn near_minimum(case: &Case) -> Option<f64> {
    let mut settings = case.settings;
    settings.step = loeres::Step::Uniform(0.3);
    settings.max_iterations = 20_000;
    settings.tolerance = 1e-11;
    settings.projection_tolerance = 1e-12;
    settings.sweeps = 100_000;
    settings.max_objective_gap = None;
    let (outcome, _) = unlimited(case, &settings);
    (outcome.status != SolveStatus::Infeasible && case.name != "rows, held and not met")
        .then(|| case.value(&outcome.x()))
}

/// Check one solve a limit stopped against the solve of as many iterations.
fn is_the_solve_stopped(
    case: &Case,
    stopped: &Outcome,
    as_many: &[Outcome],
    minimum: Option<f64>,
    at: u64,
) {
    let name = case.name;
    assert_eq!(stopped.status, SolveStatus::NotConverged, "{name} at {at}");
    let Some(k) = stopped.iterations.checked_sub(1) else {
        // No iteration: the caller's start, and no bound.
        let start: Vec<u64> = case.start.iter().map(|v| v.to_bits()).collect();
        assert_eq!(
            (&stopped.x, stopped.bound),
            (&start, None),
            "{name} at {at}"
        );
        return;
    };
    let reference = &as_many[k as usize];
    assert_eq!(stopped.x, reference.x, "{name} at {at}: x");
    assert_eq!(stopped.violation, reference.violation, "{name} at {at}");
    let Some(bound) = stopped.bound.map(f64::from_bits) else {
        let broken = f64::from_bits(stopped.violation);
        let allowed = case.settings.projection_tolerance;
        assert!(
            broken > allowed,
            "{name} at {at}: no bound, broken by {broken}"
        );
        return;
    };
    if let Some(minimum) = minimum {
        let gap = case.value(&stopped.x()) - minimum;
        assert!(
            gap <= bound + 1e-9,
            "{name} at {at}: gap {gap}, bound {bound}"
        );
    }
}

/// Every work limit from none to all the work: `x` is that of as many
/// iterations, `converged` and `infeasible` only as without the limit, no bound
/// below the true gap, and no error.
#[test]
fn every_work_limit_stops_the_solve_that_would_have_run() {
    for case in cases::all() {
        let (full, total) = unlimited(&case, &case.settings);
        let as_many: Vec<Outcome> = (1..=full.iterations)
            .map(|k| {
                let mut settings = case.settings;
                settings.max_iterations = k;
                unlimited(&case, &settings).0
            })
            .collect();
        let minimum = near_minimum(&case);
        let mut reached = 0;
        let mut seen = std::collections::BTreeSet::new();
        for limit in 0..=total + 1 {
            let limited = context().with_work_limit(limit);
            let (outcome, watched) = cases::solve(&case, &case.settings, &limited);
            let outcome = outcome.unwrap_or_else(|e| panic!("{} at {limit}: {e:?}", case.name));
            let (counted, _) = watched.expect("a loop");
            assert!(outcome.iterations >= reached, "{} at {limit}", case.name);
            reached = outcome.iterations;
            if outcome.termination == TerminationReason::WorkLimit {
                assert!(outcome.iterations <= full.iterations, "{}", case.name);
                assert!(outcome.cap_hits <= full.cap_hits, "{}", case.name);
                is_the_solve_stopped(&case, &outcome, &as_many, minimum, limit);
                let most = limit + case.overrun();
                assert!(counted <= most, "{} at {limit}: {counted}", case.name);
                seen.insert((outcome.iterations, outcome.bound));
            } else {
                // Nothing was stopped: the same solve.
                assert_eq!(outcome, full, "{} at {limit}", case.name);
            }
        }
        println!(
            "{:34} {total} units, {} iterations, {} distinct stops",
            case.name,
            full.iterations,
            seen.len()
        );
    }
}

/// Of the two, a limit the solve does not reach changes nothing.
#[test]
fn a_limit_far_away_changes_nothing() {
    let far = Instant::now() + Duration::from_secs(3600);
    for case in cases::all() {
        let (full, total) = unlimited(&case, &case.settings);
        for limited in [
            context().with_deadline(far),
            context().with_work_limit(u64::MAX),
            context().with_deadline(far).with_work_limit(total + 1),
        ] {
            let (outcome, _) = cases::solve(&case, &case.settings, &limited);
            assert_eq!(outcome, Ok(full.clone()), "{}", case.name);
        }
    }
}

#[test]
fn a_deadline_already_passed_lets_no_iteration_start() {
    for case in cases::all() {
        let limited = context().with_deadline(Instant::now());
        let (outcome, _) = cases::solve(&case, &case.settings, &limited);
        let outcome = outcome.unwrap_or_else(|e| panic!("{}: {e:?}", case.name));
        let start: Vec<u64> = case.start.iter().map(|v| v.to_bits()).collect();
        assert_eq!(outcome.termination, TerminationReason::TimeLimit);
        assert_eq!(
            (outcome.iterations, outcome.x, outcome.bound),
            (0, start, None),
            "{}",
            case.name
        );
    }
}

/// A deadline that passes while a solve runs stops it at a point the solve
/// would have passed through.
#[test]
fn a_deadline_that_passes_stops_a_running_solve() {
    let cases = cases::all();
    for name in [
        "box",
        "custom, stopped at once",
        "rows, refined at every iteration",
    ] {
        let case = cases.iter().find(|c| c.name == name).expect("a case");
        let mut settings = case.settings;
        // Nothing converges at this tolerance, and the step moves nothing far.
        settings.step = loeres::Step::Uniform(1e-9);
        settings.tolerance = 1e-12;
        settings.max_iterations = u32::MAX;
        let limited = context().with_deadline(Instant::now() + Duration::from_millis(30));
        let (outcome, _) = cases::solve(case, &settings, &limited);
        let outcome = outcome.unwrap_or_else(|e| panic!("{name}: {e:?}"));
        assert_eq!(outcome.termination, TerminationReason::TimeLimit, "{name}");
        assert!(outcome.iterations > 0, "{name}");
        settings.max_iterations = outcome.iterations;
        assert_eq!(unlimited(case, &settings).0.x, outcome.x, "{name}");
    }
}

/// With `max_objective_gap` zero no point is `converged`, and a solve runs on
/// past points that pass the test and still move. Stopped there, its bound is
/// that of the solve that ends there: also where the stop is inside a
/// projection, which has overwritten the prices and the gradient.
#[test]
fn the_bound_of_a_stopped_solve_is_from_the_prices_of_its_last_test() {
    let cases = cases::all();
    let case = cases
        .iter()
        .find(|c| c.name == "rows, converging")
        .expect("a case");
    let mut settings = case.settings;
    let passes_at = unlimited(case, &settings).0.iterations;
    settings.max_objective_gap = Some(0.0);
    settings.max_iterations = passes_at + 6;
    let (full, total) = unlimited(case, &settings);
    assert_eq!(full.status, SolveStatus::NotConverged);
    assert!(full.iterations > passes_at + 2, "{passes_at}: {full:?}");
    let mut compared = std::collections::BTreeSet::new();
    for limit in 0..=total {
        let limited = context().with_work_limit(limit);
        let (outcome, _) = cases::solve(case, &settings, &limited);
        let outcome = outcome.expect("no error");
        let k = outcome.iterations;
        if outcome.termination != TerminationReason::WorkLimit || k < passes_at {
            continue;
        }
        let mut as_many = settings;
        as_many.max_iterations = k;
        let reference = unlimited(case, &as_many).0;
        assert_eq!(
            (outcome.x, outcome.bound),
            (reference.x, reference.bound),
            "at {limit}, after {k}"
        );
        compared.insert(k);
    }
    assert!(compared.len() > 2, "{compared:?}");
}

/// A projection of thousands of sweeps is stopped inside it, and does not run
/// on to its cap.
#[test]
fn a_limit_is_looked_at_inside_a_projection() {
    let cases = cases::all();
    let case = cases
        .iter()
        .find(|c| c.name == "rows, held and not met")
        .expect("a case");
    let mut settings = case.settings;
    settings.projection_tolerance = 1e-12;
    settings.sweeps = 20_000;
    let total = unlimited(case, &settings).1;
    assert!(total > 100 * case.overrun(), "{total}");
    for limit in [0, 100, 1_000, 10_000, total / 2] {
        let limited = context().with_work_limit(limit);
        let (outcome, watched) = cases::solve(case, &settings, &limited);
        let outcome = outcome.expect("no error");
        let (counted, _) = watched.expect("a loop");
        assert_eq!(outcome.termination, TerminationReason::WorkLimit);
        assert!(counted <= limit + case.overrun(), "{limit}: {counted}");
    }
}

/// A small generator, so that every run makes the same problems.
struct Random(u64);

impl Random {
    fn below(&mut self, n: u64) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0 % n
    }

    /// A multiple of a half in `[-2, 2]`: zeros and ties are common.
    fn entry(&mut self) -> f64 {
        f64::from(self.below(9) as u8) / 2.0 - 2.0
    }

    fn pick<T: Copy>(&mut self, from: &[T]) -> T {
        from[self.below(from.len() as u64) as usize]
    }
}

/// `Q = BᵀB`, of any rank, over a box of one width, with up to four rows that
/// may admit no point.
fn random_case(seed: u64) -> Case {
    let mut random = Random(0x9E37_79B9_7F4A_7C15 ^ seed);
    for _ in 0..8 {
        random.below(2);
    }
    let n = 1 + random.below(4) as usize;
    let rank = random.below(n as u64 + 1) as usize;
    let b: Vec<f64> = (0..rank * n).map(|_| random.entry()).collect();
    let mut q = vec![0.0; n * n];
    for i in 0..n {
        for j in 0..n {
            q[i * n + j] = (0..rank).map(|k| b[k * n + i] * b[k * n + j]).sum();
        }
    }
    let c: Vec<f64> = (0..n).map(|_| random.entry()).collect();
    let width = random.pick(&[0.25, 1.0, 10.0]);
    let trace: f64 = (0..n).map(|i| q[i * n + i]).sum();
    let mut settings = cases::DEFAULTS;
    settings.step = loeres::Step::Uniform(if trace > 0.0 { 1.0 / trace } else { 1.0 });
    settings.max_iterations = 1 + random.below(25) as u32;
    settings.tolerance = random.pick(&[1e-2, 1e-6, 1e-10]);
    settings.projection_tolerance = random.pick(&[1e-2, 1e-6, 1e-9]);
    settings.sweeps = random.pick(&[1, 3, 20, 200]);
    settings.max_objective_gap = random.pick(&[None, None, Some(0.0), Some(1e-1)]);
    let kind = random.below(3);
    // A step per variable needs curvature in each, and an objective that says
    // what it is: the custom one does not.
    if kind != 1 && (0..n).all(|i| q[i * n + i] > 0.0) && random.below(4) == 0 {
        settings.step = loeres::Step::PerVariable;
    }
    let problem = match kind {
        0 => cases::Problem::Box(cases::quadratic(&q, &c, width, &[], &[])),
        1 => cases::Problem::Custom(cases::Custom(cases::quadratic(&q, &c, width, &[], &[]))),
        _ => {
            let m = random.below(5) as usize;
            let mut a: Vec<f64> = (0..m * n).map(|_| random.entry()).collect();
            for i in 0..m {
                if a[i * n..(i + 1) * n].iter().all(|&v| v == 0.0) {
                    a[i * n] = 1.0;
                }
            }
            let rhs: Vec<f64> = (0..m).map(|_| random.entry() * width).collect();
            cases::Problem::Rows(cases::quadratic(&q, &c, width, &a, &rhs))
        }
    };
    let start = (0..n).map(|_| random.entry() * width / 2.0).collect();
    Case {
        name: Box::leak(format!("random {seed}").into_boxed_str()),
        problem,
        start,
        settings,
    }
}

/// The objective at the point of a longer solve, where that one converged.
fn long_solve_value(case: &Case) -> Option<f64> {
    let mut settings = case.settings;
    settings.max_iterations = 3_000;
    settings.tolerance = 1e-10;
    settings.projection_tolerance = 1e-12;
    settings.sweeps = 2_000;
    settings.max_objective_gap = None;
    let (outcome, _) = cases::solve(case, &settings, &context());
    let outcome = outcome.ok()?;
    (outcome.status == SolveStatus::Converged).then(|| case.value(&outcome.x()))
}

/// The same over problems made at random, at many limits each.
#[test]
fn many_work_limits_on_random_problems() {
    let (mut stopped, mut compared_with_a_minimum, mut proved, mut passed) = (0, 0, 0, 0);
    for seed in 0..600 {
        let case = random_case(seed);
        let (full, watched) = cases::solve(&case, &case.settings, &context());
        let full = full.unwrap_or_else(|e| panic!("{}: {e:?}", case.name));
        let total = watched.map_or(0, |(counted, _)| counted);
        proved += u32::from(full.status == SolveStatus::Infeasible);
        passed += u32::from(full.status == SolveStatus::Converged);
        let as_many: Vec<Outcome> = (1..=full.iterations)
            .map(|k| {
                let mut settings = case.settings;
                settings.max_iterations = k;
                unlimited(&case, &settings).0
            })
            .collect();
        let minimum = long_solve_value(&case);
        let mut random = Random(seed + 1);
        let limits: Vec<u64> = [0, 1, total.saturating_sub(1), total]
            .into_iter()
            .chain((0..60).map(|_| random.below(total + 1)))
            .collect();
        for limit in limits {
            let limited = context().with_work_limit(limit);
            let (outcome, watched) = cases::solve(&case, &case.settings, &limited);
            let outcome = outcome.unwrap_or_else(|e| panic!("{} at {limit}: {e:?}", case.name));
            let (counted, _) = watched.expect("a loop");
            if outcome.termination == TerminationReason::WorkLimit {
                assert!(outcome.iterations <= full.iterations, "{}", case.name);
                is_the_solve_stopped(&case, &outcome, &as_many, minimum, limit);
                let most = limit + case.overrun();
                assert!(counted <= most, "{} at {limit}: {counted}", case.name);
                stopped += 1;
                compared_with_a_minimum += u32::from(minimum.is_some() && outcome.bound.is_some());
            } else {
                assert_eq!(outcome, full, "{} at {limit}", case.name);
            }
        }
    }
    println!(
        "{stopped} stopped, {compared_with_a_minimum} bounds against a minimum; \
         {passed} converge and {proved} are proved empty without a limit"
    );
    // The problems reach what the test is about.
    assert!(stopped > 20_000, "{stopped}");
    assert!(compared_with_a_minimum > 5_000, "{compared_with_a_minimum}");
    assert!(passed > 100 && proved > 20, "{passed} {proved}");
}
