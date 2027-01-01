//! RFC 081 §6's table: the families it was measured on, on the real kernels,
//! with one step `1/U` and with a step per variable. Four variables, 30 problems
//! a family, `f64`, tolerance `1e-10`, 2,000 iterations of 1,000 sweeps.
//!
//! *Solved* is `converged` within `1e-6` of the exact minimum, each variable
//! measured by the width of its box, and no `converged` is farther. The figures
//! are printed with `--nocapture`.
//!
//! The families are the RFC's; the problems drawn are not, so the figures differ
//! from the table's.

use loeres::{ConstrainedConfig, SolveStatus, Step};
use loeres_backend_static::array::FixedVector;
use loeres_backend_std::DenseVector;
use loeres_cluster::{
    ClusterCancellationToken, ClusterExecutionContext, ClusterValidationPolicy,
    ConstrainedWorkspace,
};
use loeres_device::config::TimingMode;
use loeres_device::solve as device;

use super::rows::Rowed;
use super::{Boxed, Draw, Matrix, N, positive_definite, step};
use crate::checks::exact::{DenseQp, exact_optimum};

const PROBLEMS: u64 = 30;
const ITERATIONS: u32 = 2000;
const SWEEPS: u32 = 1000;

/// The families of the table, in its order.
const FAMILIES: [&str; 5] = [
    "well conditioned",
    "units differ",
    "units differ, two rows",
    "coupling 0.99, units apart",
    "curvatures differ",
];

fn pick(draw: &mut Draw, from: [f64; 3]) -> f64 {
    from[(draw.unit() * 3.0) as usize % 3]
}

/// `Q`, `c`, the bounds and the rows of one problem.
fn problem(family: &str, seed: u64) -> DenseQp {
    let mut draw = Draw(seed.wrapping_mul(2_654_435_761).wrapping_add(81));
    let mut q = positive_definite(&mut draw);
    let mut c: Vec<f64> = (0..N).map(|_| 3.0 * draw.gauss()).collect();
    let mut scale = [1.0; N];
    let mut rows = 0;
    match family {
        "well conditioned" => {}
        // The same problem written in other units: `y = s x`.
        "units differ" | "units differ, two rows" => {
            scale = core::array::from_fn(|_| pick(&mut draw, [1e-2, 1.0, 1e2]));
            if family.ends_with("rows") {
                rows = 2;
            }
        }
        // Two pairs, each coupled by 0.99.
        "coupling 0.99, units apart" => {
            let units = [1.0, 1e3, 1.0, 1e-3];
            for i in 0..N {
                for j in 0..N {
                    let r = if i == j {
                        1.0
                    } else if i / 2 == j / 2 {
                        0.99
                    } else {
                        0.0
                    };
                    q[i * N + j] = r * units[i] * units[j];
                }
                c[i] *= units[i];
            }
        }
        // Curvatures 10,000 apart in a box that is not rescaled with them.
        "curvatures differ" => {
            let s: [f64; N] = core::array::from_fn(|_| pick(&mut draw, [0.1, 1.0, 10.0]));
            for i in 0..N {
                for j in 0..N {
                    q[i * N + j] *= s[i] * s[j];
                }
            }
            let centre: [f64; N] = core::array::from_fn(|_| 2.6 * draw.unit() - 1.3);
            for i in 0..N {
                c[i] = -(0..N).map(|j| q[i * N + j] * centre[j]).sum::<f64>();
            }
        }
        other => panic!("no family {other}"),
    }
    let inside: [f64; N] = core::array::from_fn(|_| draw.unit() - 0.5);
    let (mut a, mut b) = (Vec::new(), Vec::new());
    for _ in 0..rows {
        let row: Vec<f64> = (0..N).map(|_| draw.gauss()).collect();
        let at: f64 = row.iter().zip(&inside).map(|(a, x)| a * x).sum();
        b.push(at + 0.3 * draw.unit());
        a.extend(row.iter().zip(&scale).map(|(a, s)| a / s));
    }
    for i in 0..N {
        for j in 0..N {
            q[i * N + j] /= scale[i] * scale[j];
        }
        c[i] /= scale[i];
    }
    DenseQp {
        n: N,
        q,
        c,
        lower: scale.map(|s| -s).to_vec(),
        upper: scale.to_vec(),
        a,
        b,
    }
}

fn config(step: Step<f64>) -> ConstrainedConfig<f64> {
    let mut config = ConstrainedConfig::new(step, 1e-10, 1e-10);
    config.max_iterations = ITERATIONS;
    config.projection_max_sweeps = SWEEPS;
    config
}

/// Whether the solve is `converged`, its point and its iterations.
type Run = (bool, Vec<f64>, u32);

fn on_cluster(qp: &DenseQp, step: Step<f64>) -> Run {
    let rowed = rowed(qp);
    let mut x = DenseVector::from_vec(vec![0.0; N]).unwrap_or_else(|e| panic!("{e:?}"));
    let mut workspace =
        ConstrainedWorkspace::new(N, qp.b.len()).unwrap_or_else(|e| panic!("{e:?}"));
    let context = ClusterExecutionContext::new(
        ClusterCancellationToken::new(),
        0,
        ClusterValidationPolicy::ValidateAllInputs,
    );
    let record =
        loeres_cluster::solve_constrained(&rowed, &mut x, &mut workspace, &config(step), &context)
            .unwrap_or_else(|error| panic!("{error:?}"));
    let report = record.report();
    (
        report.status() == SolveStatus::Converged,
        x.as_slice().to_vec(),
        report.iterations_executed(),
    )
}

/// The device has no constrained solve of no rows: its box solve stands in.
fn on_device(qp: &DenseQp, step: Step<f64>) -> Run {
    let mut x = FixedVector::from_array([0.0; N]);
    let timing = TimingMode::EarlyExitAllowed;
    let (status, iterations) = if qp.b.is_empty() {
        let boxed = Boxed::<f64>::of(qp);
        let mut workspace = device::BoxWorkspace::filled(0.0);
        let mut config = loeres::BoxConfig::new(step, 1e-10);
        config.max_iterations = ITERATIONS;
        let report = device::solve_box(&boxed, &mut x, &mut workspace, &config, timing)
            .unwrap_or_else(|error| panic!("{error:?}"));
        (report.status(), report.iterations_executed())
    } else {
        let mut workspace = device::ConstrainedWorkspace::<f64, N, 2>::filled(0.0);
        let report =
            device::solve_constrained(&rowed(qp), &mut x, &mut workspace, &config(step), timing)
                .unwrap_or_else(|error| panic!("{error:?}"));
        (report.status(), report.iterations_executed())
    };
    (
        status == SolveStatus::Converged,
        x.as_slice().to_vec(),
        iterations,
    )
}

fn rowed(qp: &DenseQp) -> Rowed<f64> {
    Rowed {
        boxed: Boxed::of(qp),
        a: Matrix {
            rows: qp.b.len(),
            columns: N,
            values: qp.a.clone(),
        },
        b: qp.b.clone(),
    }
}

/// Solved problems and the median of their iterations.
struct Figure {
    solved: usize,
    median: u32,
}

fn figure(runs: &[Run], problems: &[(DenseQp, Vec<f64>)], what: &str) -> Figure {
    let mut iterations: Vec<u32> = Vec::new();
    for (number, ((converged, x, taken), (qp, best))) in runs.iter().zip(problems).enumerate() {
        if !converged {
            continue;
        }
        let away = x
            .iter()
            .zip(best)
            .zip(qp.lower.iter().zip(&qp.upper))
            .map(|((x, best), (lo, hi))| (x - best).abs() / (hi - lo))
            .fold(0.0, f64::max);
        assert!(away <= 1e-6, "{what} {number}: converged {away} away");
        iterations.push(*taken);
    }
    iterations.sort_unstable();
    Figure {
        solved: iterations.len(),
        median: iterations.get(iterations.len() / 2).copied().unwrap_or(0),
    }
}

/// One problem solved on one side.
type Solve = fn(&DenseQp, Step<f64>) -> Run;

#[test]
fn a_step_per_variable_solves_what_one_step_does_not() {
    for family in FAMILIES {
        let problems: Vec<(DenseQp, Vec<f64>)> = (0..PROBLEMS)
            .map(|seed| {
                let qp = problem(family, seed);
                let best = exact_optimum(&qp).unwrap_or_else(|| panic!("{family} {seed}"));
                (qp, best)
            })
            .collect();
        let sides: [(&str, Solve); 2] = [("device", on_device), ("cluster", on_cluster)];
        for (side, solve) in sides {
            let one: Vec<Run> = problems
                .iter()
                .map(|(qp, _)| solve(qp, Step::Uniform(step(qp))))
                .collect();
            let each: Vec<Run> = problems
                .iter()
                .map(|(qp, _)| solve(qp, Step::PerVariable))
                .collect();
            let one = figure(&one, &problems, &format!("{family} {side} one step"));
            let each = figure(&each, &problems, &format!("{family} {side} per variable"));
            println!(
                "{side:>7} {family:<27} one step {:>2}, {:>4} | per variable {:>2}, {:>4}",
                one.solved, one.median, each.solved, each.median
            );
            assert!(
                each.solved >= one.solved,
                "{family} {side}: {} under {}",
                each.solved,
                one.solved
            );
        }
    }
}
