//! RFC 081 §5, §0.9: `Infeasible` over generated problems, on both constrained
//! kernels and three number types, every claim checked exactly.
//!
//! Two questions. **Is a feasible problem ever claimed empty?** It must not be,
//! and each problem here is built around a point that the exact check confirms.
//! **How much of what is empty is found?** Measured, and printed with
//! `--nocapture`.
//!
//! Each problem is `minimise ½‖x − z‖²`, so a solve is one projection.

mod solve;

use super::System;
use loeres::scalar::Q32;
use loeres::{SolveStatus, SolverError};
use solve::{Answer, Number, Settings, on_cluster, on_device};

/// A seeded generator, so that every run sees the same problems.
struct Draws(u64);

impl Draws {
    fn next(&mut self) -> u64 {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        self.0 >> 24
    }

    /// Uniform in `(0, 1)`.
    fn unit(&mut self) -> f64 {
        (self.next() as f64 + 0.5) / (1_u64 << 40) as f64
    }

    fn between(&mut self, low: f64, high: f64) -> f64 {
        low + (high - low) * self.unit()
    }

    /// A whole number of `2^-6` in `[-limit, limit]`: every type holds it, and
    /// a sum of products of a few of them.
    fn step(&mut self, limit: f64) -> f64 {
        (self.between(-limit, limit) * 64.0).round() / 64.0
    }

    fn steps(&mut self, n: usize, limit: f64) -> Vec<f64> {
        (0..n).map(|_| self.step(limit)).collect()
    }

    /// Standard normal (Box and Muller).
    fn normal(&mut self) -> f64 {
        let (u, v) = (self.unit(), self.unit());
        (-2.0 * u.ln()).sqrt() * (core::f64::consts::TAU * v).cos()
    }

    fn normals(&mut self, n: usize) -> Vec<f64> {
        (0..n).map(|_| self.normal()).collect()
    }
}

/// Rows, bounds `±bound`, and the point to project.
struct Case {
    rows: Vec<Vec<f64>>,
    b: Vec<f64>,
    bound: f64,
    target: Vec<f64>,
    /// Solve with a step per variable (RFC 081 §6).
    each: bool,
}

fn dot(a: &[f64], x: &[f64]) -> f64 {
    a.iter().zip(x).map(|(a, x)| a * x).sum()
}

fn negated(a: &[f64]) -> Vec<f64> {
    a.iter().map(|v| -v).collect()
}

/// The families of feasible problems, each hard in its own way.
const FEASIBLE: [&str; 7] = [
    "random",
    "vertex",
    "equality",
    "equality, large",
    "sliver",
    "cycle",
    "corner",
];

/// A feasible problem and a point that shows it. `large` is the scale of the
/// large rows, which depends on the number type.
fn feasible(family: &str, draws: &mut Draws, large: f64) -> (Case, Vec<f64>) {
    const N: usize = 4;
    let mut point = draws.steps(N, 0.5);
    let target = draws.steps(N, 2.0);
    let (rows, b) = match family {
        "random" => {
            let rows: Vec<Vec<f64>> = (0..3).map(|_| draws.steps(N, 4.0)).collect();
            let b = rows
                .iter()
                .map(|a| dot(a, &point) + draws.step(0.25).abs())
                .collect();
            (rows, b)
        }
        "vertex" => {
            let rows: Vec<Vec<f64>> = (0..4).map(|_| draws.steps(N, 4.0)).collect();
            let b = rows.iter().map(|a| dot(a, &point)).collect();
            (rows, b)
        }
        "equality" | "equality, large" => {
            let scale = if family == "equality" { 1.0 } else { large };
            let a: Vec<f64> = draws.steps(N, 4.0).iter().map(|v| v * scale).collect();
            let value = dot(&a, &point);
            (vec![a.clone(), negated(&a)], vec![value, -value])
        }
        "sliver" => {
            // Nearly opposite, touching: `2^-8` off in some coefficients.
            let a = draws.steps(N, 4.0);
            let other: Vec<f64> = a
                .iter()
                .map(|v| -v + draws.step(1.0).signum() / 256.0)
                .collect();
            let b = vec![dot(&a, &point), dot(&other, &point)];
            (vec![a, other], b)
        }
        "cycle" => {
            // Three rows that sum to zero with offsets that do too: no width.
            let (first, second) = (draws.steps(N, 4.0), draws.steps(N, 4.0));
            let third: Vec<f64> = first.iter().zip(&second).map(|(u, v)| -(u + v)).collect();
            let rows = vec![first, second, third];
            let b = rows.iter().map(|a| dot(a, &point)).collect();
            (rows, b)
        }
        "corner" => {
            // Feasible at the lower corner of the box and nowhere else.
            let a: Vec<f64> = draws
                .steps(N, 4.0)
                .iter()
                .map(|v| v.abs().max(1.0 / 64.0))
                .collect();
            point = vec![-1.0; N];
            let b = vec![dot(&a, &point)];
            (vec![a], b)
        }
        other => unreachable!("no family {other}"),
    };
    (
        Case {
            rows,
            b,
            bound: 1.0,
            target,
            each: false,
        },
        point,
    )
}

/// The families with no point: the model's (`inf.py`).
#[derive(Clone, Copy)]
enum Empty {
    /// Two rows, and a third that contradicts a sum of them by the margin.
    Contradiction(f64),
    /// Two rows opposite but for `1e-6`, apart by the margin.
    Opposite(f64),
}

fn empty(kind: Empty, n: usize, bound: f64, draws: &mut Draws) -> Case {
    let point: Vec<f64> = (0..n).map(|_| draws.between(-0.5, 0.5)).collect();
    let (rows, b) = match kind {
        Empty::Contradiction(margin) => {
            let (first, second) = (draws.normals(n), draws.normals(n));
            let (y, z) = (draws.between(0.2, 2.0), draws.between(0.2, 2.0));
            let (b1, b2) = (dot(&first, &point), dot(&second, &point));
            let third = first
                .iter()
                .zip(&second)
                .map(|(u, v)| -(y * u + z * v))
                .collect();
            (
                vec![first, second, third],
                vec![b1, b2, -(y * b1 + z * b2) - margin],
            )
        }
        Empty::Opposite(margin) => {
            let a = draws.normals(n);
            let other: Vec<f64> = a.iter().map(|v| -v + 1e-6 * draws.normal()).collect();
            let value = dot(&a, &point);
            (vec![a, other], vec![value, -value - margin])
        }
    };
    Case {
        rows,
        b,
        bound,
        target: (0..n).map(|_| draws.between(-2.0, 2.0)).collect(),
        each: false,
    }
}

/// The problem a solve over `S` is given, in `f64`, and its rounded values.
struct Given {
    a: Vec<f64>,
    b: Vec<f64>,
    lower: Vec<f64>,
    upper: Vec<f64>,
}

fn given<S: Number>(case: &Case) -> Given {
    let held = |v: f64| S::of(v).back();
    let n = case.target.len();
    Given {
        a: case.rows.iter().flatten().map(|&v| held(v)).collect(),
        b: case.b.iter().map(|&v| held(v)).collect(),
        lower: vec![held(-case.bound); n],
        upper: vec![held(case.bound); n],
    }
}

impl Given {
    fn system(&self) -> System<'_> {
        System {
            a: &self.a,
            b: &self.b,
            lower: &self.lower,
            upper: &self.upper,
        }
    }
}

/// Every claim is checked: `true` for a proved `Infeasible`, `false` for any
/// other outcome.
fn claimed<S: Number>(answer: &Answer, given: &Given, settings: &Settings<S>, what: &str) -> bool {
    let (status, weights) = answer.as_ref().unwrap_or_else(|e| panic!("{what}: {e:?}"));
    assert_eq!(
        *status == SolveStatus::Infeasible,
        weights.is_some(),
        "{what}: weights and status disagree"
    );
    if let Some(weights) = weights {
        assert!(
            given
                .system()
                .proved_by(weights, settings.projection_tolerance.back()),
            "{what}: the weights {weights:?} prove nothing"
        );
    }
    weights.is_some()
}

/// No feasible problem is claimed empty, at the least tolerance each type has,
/// where only the rounding term stands between a sum and a claim.
fn no_false_claim<S: Number>(each: bool) {
    const EACH: usize = 150;
    let settings = Settings {
        projection_tolerance: S::least(),
        sweeps: 512,
        iterations: 3,
    };
    let mut claims = Vec::new();
    for (index, family) in FEASIBLE.iter().enumerate() {
        let mut draws = Draws(0xFEA5 + index as u64);
        for case_number in 0..EACH {
            let what = format!("{} {family} {case_number}", S::NAME);
            let (mut case, point) = feasible(family, &mut draws, S::LARGE);
            case.each = each;
            let given = given::<S>(&case);
            assert!(
                given.a.iter().eq(case.rows.iter().flatten()) && given.b == case.b,
                "{what}: the type does not hold the problem"
            );
            assert!(given.system().has_point(&point), "{what}: not feasible");
            let device = on_device(&case, &settings);
            let cluster = on_cluster(&case, &settings);
            for (side, answer) in [("device", device), ("cluster", cluster)] {
                let (status, weights) = answer.unwrap_or_else(|e| panic!("{what} {side}: {e:?}"));
                if status == SolveStatus::Infeasible {
                    claims.push(format!("{what} {side}: {weights:?}"));
                }
            }
        }
    }
    assert!(
        claims.is_empty(),
        "{} feasible problems were claimed empty, the first: {}",
        claims.len(),
        claims[0]
    );
}

#[test]
fn no_feasible_problem_is_claimed_empty_over_f64() {
    no_false_claim::<f64>(false);
}

#[test]
fn no_feasible_problem_is_claimed_empty_over_f32() {
    no_false_claim::<f32>(false);
}

#[test]
fn no_feasible_problem_is_claimed_empty_over_q32() {
    no_false_claim::<Q32<16>>(false);
}

#[test]
fn no_feasible_problem_is_claimed_empty_with_a_step_per_variable_over_f64() {
    no_false_claim::<f64>(true);
}

#[test]
fn no_feasible_problem_is_claimed_empty_with_a_step_per_variable_over_f32() {
    no_false_claim::<f32>(true);
}

#[test]
fn no_feasible_problem_is_claimed_empty_with_a_step_per_variable_over_q32() {
    no_false_claim::<Q32<16>>(true);
}

/// With a step per variable the multipliers are tried as weights as they are
/// with one step, and every claim is checked exactly. The projection is in a
/// skewed measure of distance here, and a little less is found.
#[test]
fn what_is_empty_is_found_and_proved_with_a_step_per_variable() {
    let double = detection::<f64>(true);
    for found in [&double[0], &double[3]] {
        assert_eq!(found.proved, found.of);
    }
    assert!(double[1].proved * 100 >= double[1].of * 95);
    let single = detection::<f32>(true);
    assert_eq!(single[0].proved, single[0].of);
    let fixed = detection::<Q32<16>>(true);
    assert!(fixed[0].proved * 10 >= fixed[0].of * 9);
}

/// The sweep at which a problem is first proved empty, if it is by `16384`:
/// the tests are at 64, 128 and so on, so the least such cap that proves it.
fn proved_at<S: Number>(case: &Case, on_both: bool, tolerance: S, what: &str) -> Option<u32> {
    let given = given::<S>(case);
    let mut sweeps = 64;
    while sweeps <= 16_384 {
        let settings = Settings {
            projection_tolerance: tolerance,
            sweeps,
            iterations: 1,
        };
        let answer = on_cluster(case, &settings);
        let proved = claimed(&answer, &given, &settings, what);
        if on_both {
            let device = on_device(case, &settings);
            assert_eq!(device, answer, "{what}: the kernels differ at {sweeps}");
        }
        if proved {
            return Some(sweeps);
        }
        sweeps *= 2;
    }
    None
}

struct Found {
    proved: usize,
    of: usize,
    median: u32,
    last: u32,
}

/// `of` problems of one family, at one size and one width of bounds.
fn study<S: Number>(kind: Empty, n: usize, bound: f64, of: usize, each: bool) -> Found {
    let mut draws = Draws(0xE3B7);
    let mut at: Vec<u32> = (0..of)
        .filter_map(|number| {
            let mut case = empty(kind, n, bound, &mut draws);
            case.each = each;
            let what = format!("{} n={n} bound={bound:e} {number}", S::NAME);
            proved_at::<S>(&case, n == 4, S::study_tolerance(), &what)
        })
        .collect();
    at.sort_unstable();
    Found {
        proved: at.len(),
        of,
        median: at.get(at.len() / 2).copied().unwrap_or(0),
        last: at.last().copied().unwrap_or(0),
    }
}

fn detection<S: Number>(each: bool) -> Vec<Found> {
    let kinds = [
        ("contradiction 1e-1", Empty::Contradiction(1e-1), 100),
        ("contradiction 1e-4", Empty::Contradiction(1e-4), 100),
        ("contradiction 1e-8", Empty::Contradiction(1e-8), 60),
        ("opposite, 1e-2", Empty::Opposite(1e-2), 60),
    ];
    kinds
        .iter()
        .map(|&(name, kind, of)| {
            let found = study::<S>(kind, 4, 1.0, of, each);
            println!(
                "  {:>3} {name:<20} proved {:>3} of {:>3}, sweeps median {} max {}",
                S::NAME,
                found.proved,
                found.of,
                found.median,
                found.last
            );
            found
        })
        .collect()
}

/// What is found of what is empty, within `±1`. The `f64` figures that RFC 081
/// §5 states are held; the other types' are printed.
#[test]
fn what_is_empty_is_found_and_proved() {
    let double = detection::<f64>(false);
    for found in [&double[0], &double[1], &double[3]] {
        assert_eq!(found.proved, found.of);
    }
    let single = detection::<f32>(false);
    assert_eq!(single[0].proved, single[0].of);
    let fixed = detection::<Q32<16>>(false);
    assert!(fixed[0].proved * 10 >= fixed[0].of * 9);
}

/// Wide margins over `Q32<16>`, at the default sweep cap, where the limit is
/// range: a set is proved at the first test, or something that grows with the
/// sweeps leaves the range before it. A cap below the first test then proves it.
#[test]
fn over_q32_a_wide_margin_is_proved_or_overflows() {
    const OF: usize = 100;
    for (margin, at_least) in [(10.0, OF), (100.0, OF), (1000.0, 80)] {
        let mut draws = Draws(0xE3B7);
        let (mut proved, mut overflowed) = (0, 0);
        for number in 0..OF {
            let what = format!("q32 margin {margin} {number}");
            let case = empty(Empty::Contradiction(margin), 4, 1.0, &mut draws);
            let given = given::<Q32<16>>(&case);
            let run = |sweeps| {
                let settings = Settings {
                    projection_tolerance: Q32::<16>::study_tolerance(),
                    sweeps,
                    iterations: 1,
                };
                let answer = on_cluster(&case, &settings);
                assert_eq!(on_device(&case, &settings), answer, "{what} at {sweeps}");
                (answer, settings)
            };
            let (answer, settings) = run(100_000);
            if answer == Err(SolverError::Overflow) {
                overflowed += 1;
                let (lower, settings) = run(16);
                assert!(claimed(&lower, &given, &settings, &what), "{what}: cap 16");
            } else {
                assert!(claimed(&answer, &given, &settings, &what), "{what}");
                proved += 1;
            }
        }
        println!("  q32 contradiction {margin:<8} proved {proved:>3}, overflow {overflowed:>3}");
        assert_eq!(proved + overflowed, OF, "margin {margin}");
        assert!(proved >= at_least, "margin {margin}: {proved}");
    }
}

/// The proof is of the bounds: as they widen past the problem's values, small
/// contradictions are lost. Printed, and held only where nothing is lost.
#[test]
fn bounds_far_wider_than_the_values_hide_small_contradictions() {
    for (n, of) in [(4, 30), (20, 10)] {
        for bound in [1e3, 1e6, 1e9] {
            for margin in [1e-1, 1e-4] {
                let found = study::<f64>(Empty::Contradiction(margin), n, bound, of, false);
                println!(
                    "  n={n:>2} bounds ±{bound:e} contradiction {margin:e}: proved {} of {}",
                    found.proved, found.of
                );
                if margin == 1e-1 || bound == 1e3 {
                    assert_eq!(
                        found.proved, found.of,
                        "n={n} bound={bound} margin={margin}"
                    );
                }
            }
        }
    }
}
