//! `loeres` -- the command-line front door (RFC 064).
//!
//! Reads a TOML problem file, solves it, prints the answer and every
//! setting used, and exits with one of six statuses (RFC 064 §3.3):
//!
//! | status | meaning |
//! |---|---|
//! | `0` | solved, and the convergence claim holds |
//! | `1` | not converged -- a first-class answer, not a failure of the tool |
//! | `2` | usage -- `clap`'s own, inherited rather than set |
//! | `3` | out of scope |
//! | `4` | unrepresentable precision |
//! | `5` | operational |

use std::fs;
use std::path::Path;
use std::process::ExitCode;

use loeres::{VectorAccess, refusal_vocabulary_case};
use loeres_cli::{cli, read, solve};

use solve::Outcome;

fn main() -> ExitCode {
    let matches = cli::command().get_matches();
    let path = matches
        .get_one::<String>(cli::FILE_ARG)
        .expect("required by `cli::command`");
    ExitCode::from(run(Path::new(path)) as u8)
}

fn run(path: &Path) -> i32 {
    let source = match fs::read_to_string(path) {
        Ok(source) => source,
        Err(error) => {
            eprintln!("loeres: cannot read {}: {error}", path.display());
            return solve::EXIT_OPERATIONAL;
        }
    };

    let (problem, config) = match read::read(&source) {
        Ok(parsed) => parsed,
        Err(error) => {
            let solver_error = error.as_solver_error();
            eprintln!(
                "loeres: refused ({}): {}",
                refusal_vocabulary_case(solver_error),
                error.detail()
            );
            return solve::exit_status_for_error(solver_error);
        }
    };

    match solve::solve(&problem, &config) {
        Outcome::Refused(refusal) => {
            let detail = refusal
                .detail
                .map(str::to_owned)
                .unwrap_or_else(|| refusal_vocabulary_case(refusal.error).to_owned());
            eprintln!(
                "loeres: refused ({}): {detail}",
                refusal_vocabulary_case(refusal.error)
            );
            solve::exit_status_for_error(refusal.error)
        }
        Outcome::Solved(solved) => {
            let success = solve::reports_success(&solved.record, config.projection_tolerance);
            print_settings(
                &config,
                &problem,
                solved.step_scale,
                solved.step_scale_origin,
            );
            println!(
                "max_constraint_violation = {:e}",
                solved.record.max_constraint_violation
            );
            println!("x = {}", render(&solved.x));
            println!(
                "iterations_executed = {}",
                solved.record.report.iterations_executed()
            );
            if success {
                println!("status = 0 (solved)");
                solve::EXIT_SOLVED
            } else {
                println!(
                    "status = 1 (not converged): projection_cap_hits = {}; bounded by \
                     `[config].projection_max_sweeps` and `[config].projection_tolerance`",
                    solved.record.projection_cap_hits
                );
                solve::EXIT_NOT_CONVERGED
            }
        }
    }
}

fn print_settings(
    config: &read::Config,
    problem: &read::Problem,
    step_scale: f64,
    step_scale_origin: &str,
) {
    println!("step_scale = {step_scale} (from {step_scale_origin})");
    println!("max_iterations = {}", config.max_iterations);
    println!("tolerance = {:e}", config.tolerance);
    println!("projection_max_sweeps = {}", config.projection_max_sweeps);
    println!("projection_tolerance = {:e}", config.projection_tolerance);
    println!(
        "initial = {} (from {})",
        render_slice(&problem.initial),
        if problem.initial_is_default {
            "the default: clamp(0, lower, upper)"
        } else {
            "the file's `[problem].initial`"
        }
    );
}

fn render_slice(values: &[f64]) -> String {
    let parts: Vec<String> = values.iter().map(|v| format!("{v:.6}")).collect();
    format!("[{}]", parts.join(", "))
}

/// Per-element fallible access, no indexing (RFC 002 vocabulary).
fn render(v: &impl VectorAccess<Scalar = f64>) -> String {
    let mut parts = Vec::with_capacity(v.len());
    for i in 0..v.len() {
        match v.get(i) {
            Ok(value) => parts.push(format!("{value:.6}")),
            Err(error) => parts.push(format!("<{error:?}>")),
        }
    }
    format!("[{}]", parts.join(", "))
}
