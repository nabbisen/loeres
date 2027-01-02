//! `loeres-cli` — the `loeres` command: read a problem file, solve it, print the
//! answer and every setting used.
//!
//! This library target exists for the binary and for this repository's own checks,
//! which hold the documentation to the strings and defaults the tool really has
//! ([`contract`]). Its published surface is [`run`] and [`contract`]. It is **not
//! a supported library API**, and before `1.0` none of it is promised to stay
//! stable.
//!
//! No other published Loeres crate may depend on this one.

mod cli;
pub mod contract;
mod read;
mod solve;
#[cfg(test)]
mod tests;
mod text;

use std::fs;
use std::io::{self, Read, Write};
use std::path::Path;
use std::process::ExitCode;

use loeres::ConstrainedReport;
use loeres::{
    SolveStatus, TerminationReason, VectorAccess, VectorView, error_code_to_str,
    refusal_vocabulary_case,
};
use loeres_backend_std::DenseVector;

use solve::{MaxWork, Outcome, Refusal, SecondClause, Solved};

/// Run the `loeres` command: read the process arguments, then read and solve
/// the problem file they name, print the answer and every setting used, and
/// return the exit status RFC 064 §3.3 assigns. Arguments that name no solve,
/// as `--help` and `--version`, are answered without one.
pub fn run() -> ExitCode {
    let matches = match cli::parse(std::env::args_os()) {
        Ok(matches) => matches,
        Err(status) => return status,
    };
    let path = matches
        .get_one::<String>(cli::FILE_ARG)
        .expect("required by `cli::command`");
    // `0.32.0` C11: a reader piping into `head` closes stdout mid-write;
    // `println!`/`eprintln!` panic on that (exit `101`, undocumented).
    // `solve_file` writes explicitly and propagates the error instead, so a
    // closed pipe is `EXIT_OPERATIONAL` -- the status this door already uses
    // for every other environmental write/read failure, not a new one.
    let max_work = matches
        .get_one::<u64>(cli::MAX_WORK_ARG)
        .map_or_else(MaxWork::default, |&units| MaxWork { units, given: true });
    let status = solve_file(Path::new(path), max_work).unwrap_or(solve::EXIT_OPERATIONAL);
    ExitCode::from(status as u8)
}

/// The size a refusal of an over-long file states: the file's own, and only when
/// that is over the limit. A file under `/proc` reports `0` while holding more.
fn size_to_report(length: u64) -> Option<u64> {
    (length > read::MAX_PROBLEM_FILE_BYTES).then_some(length)
}

/// The file's text, reading no more than the limit and one byte (RFC 079
/// §3.4): a device file has no end. `Ok(Err(_))` is a file over the limit.
fn read_bounded(path: &Path) -> io::Result<Result<String, read::ReadError>> {
    let file = fs::File::open(path)?;
    let size = file
        .metadata()
        .ok()
        .filter(fs::Metadata::is_file)
        .and_then(|metadata| size_to_report(metadata.len()));
    let mut bytes = Vec::new();
    file.take(read::MAX_PROBLEM_FILE_BYTES + 1)
        .read_to_end(&mut bytes)?;
    if bytes.len() as u64 > read::MAX_PROBLEM_FILE_BYTES {
        return Ok(Err(read::ReadError::FileTooLarge { bytes: size }));
    }
    // The message and the kind `fs::read_to_string` gave.
    String::from_utf8(bytes).map(Ok).map_err(|_| {
        io::Error::new(
            io::ErrorKind::InvalidData,
            "stream did not contain valid UTF-8",
        )
    })
}

fn solve_file(path: &Path, max_work: MaxWork) -> io::Result<i32> {
    let source = match read_bounded(path) {
        Ok(Ok(source)) => source,
        Ok(Err(too_large)) => return print_read_refusal(&too_large),
        Err(error) => {
            writeln!(
                io::stderr(),
                "loeres: cannot read {}: {}",
                text::escaped(&path.display().to_string()),
                text::escaped(&error.to_string())
            )?;
            // RFC 064 §3.3's "decided by" column for status `2` names "the
            // argument parser"; its meaning column names "the command line
            // itself was wrong" -- a path that does not exist is exactly
            // that, the commonest mistake a stranger makes, and must not
            // be grouped with the tool's own faults (architect review 152
            // §8). Every other read error (permissions, I/O) is
            // environmental and stays `5`.
            return Ok(if error.kind() == std::io::ErrorKind::NotFound {
                solve::EXIT_FILE_NOT_FOUND
            } else {
                solve::EXIT_OPERATIONAL
            });
        }
    };

    let (problem, config) = match read::read(&source) {
        Ok(parsed) => parsed,
        Err(error) => return print_read_refusal(&error),
    };

    match solve::solve(&problem, &config, max_work) {
        Outcome::Refused(refusal) => {
            print_refusal(&refusal)?;
            Ok(solve::exit_status_for_error(refusal.error))
        }
        Outcome::Solved(solved) => print_solved(
            &problem,
            &config,
            max_work,
            *solved,
            &mut io::stdout().lock(),
        ),
    }
}

/// A refusal of the file itself, and its exit status.
fn print_read_refusal(error: &read::ReadError) -> io::Result<i32> {
    // `ReadError::detail` is never absent, so the class phrase would only
    // repeat what the detail already says more precisely (architect review
    // 153 §5, M1).
    writeln!(io::stderr(), "loeres: refused: {}", error.detail())?;
    Ok(solve::exit_status_for_error(error.as_solver_error()))
}

fn print_refusal(refusal: &Refusal) -> io::Result<()> {
    writeln!(io::stderr().lock(), "{}", refusal_line(refusal))
}

/// The one line a refusal prints.
fn refusal_line(refusal: &Refusal) -> String {
    match refusal.detail {
        // The door's own detail names the file's actual problem; the class
        // phrase beside it can be true of the class while false of this
        // file, as it was for an all-zero objective under
        // `UnsupportedProblemStructure` (architect review 153 §5, M1).
        //
        // RFC 071 §2.1 / RFC 072 §2.1: a runtime value is not part of
        // `detail` -- a `&'static str` cannot hold one -- so it is appended
        // here, as a second clause, only when `refusal.second_clause` is
        // `Some`.
        Some(detail) => match refusal.second_clause {
            Some(SecondClause::MismatchedPair(row, col)) => format!(
                "loeres: refused: {detail}: `quadratic[{row}][{col}]` != \
                 `quadratic[{col}][{row}]`"
            ),
            Some(SecondClause::BoundViolation {
                index,
                lower,
                upper,
            }) => format!(
                "loeres: refused: {detail}: `lower[{index}]` = {lower} > `upper[{index}]` = \
                 {upper}"
            ),
            Some(SecondClause::DivergentStepScale {
                step_scale,
                largest_diagonal,
            }) => format!(
                "loeres: refused: {detail}: `step_scale` = {}, `quadratic`'s largest diagonal \
                 entry = {}",
                render_f64_by_magnitude(step_scale),
                render_f64_by_magnitude(largest_diagonal)
            ),
            Some(SecondClause::ZeroConstraintRow(index)) => {
                format!("loeres: refused: {detail}: `constraint_matrix` row {index} is all zero")
            }
            Some(SecondClause::NonFiniteEntry {
                key,
                index: Some(i),
            }) => format!("loeres: refused: {detail}: `{key}[{i}]` is not a finite number"),
            Some(SecondClause::NonFiniteEntry { key, index: None }) => {
                format!("loeres: refused: {detail}: `{key}` is not a finite number")
            }
            Some(SecondClause::CurvatureRowOverflow(index)) => {
                format!("loeres: refused: {detail}: `quadratic` row {index}")
            }
            Some(SecondClause::SuggestedStepOverflow(curvature_bound)) => format!(
                "loeres: refused: {detail}: the curvature bound is {}",
                render_f64_by_magnitude(curvature_bound)
            ),
            Some(
                SecondClause::ConstraintRowOverflow(index)
                | SecondClause::ConstraintRowUnderflow(index),
            ) => {
                format!("loeres: refused: {detail}: `constraint_matrix` row {index}")
            }
            None => format!("loeres: refused: {detail}"),
        },
        // No door-side detail: name the error code rather than repeat the
        // class phrase already in the parenthetical (architect review 152
        // §4, N2), and say that having nothing more is this project's fault
        // (RFC 079 §3.8).
        None => format!(
            "loeres: refused ({}): {}; {}, at {}/issues",
            refusal_vocabulary_case(refusal.error),
            error_code_to_str(refusal.error),
            solve::UNEXPLAINED_ERROR_DETAIL,
            env!("CARGO_PKG_REPOSITORY"),
        ),
    }
}

/// `0.32.0` slice 6 / RFC 073 §2-§3: the door's entire printed surface on a
/// solve, computed once and handed to a renderer -- instead of eleven
/// `writeln!` call sites each deciding their own wording, which is how C1
/// happened at one field's scale. Byte-for-byte identical output is the
/// acceptance condition (RFC 073 §6.3); this type changes nothing about
/// what is printed, only where the values live before they are.
///
/// Three of the eleven fields are not plain `key = value` pairs (RFC 073
/// §6.2), and are not flattened to strings here: `infeasibility_weights`
/// is a list or nothing, and says which lines follow; `status` keeps its
/// code, label and causes apart instead of joining them early; `step_scale`
/// and `initial` each keep their provenance clause as a separate value
/// sharing the field, not baked into one string.
struct Report {
    step: solve::StepTaken,
    max_iterations: u32,
    tolerance: f64,
    projection_max_sweeps: u32,
    projection_tolerance: f64,
    max_work: MaxWork,
    initial: Vec<f64>,
    initial_is_default: bool,
    max_constraint_violation: f64,
    /// Present exactly when the run proved the file infeasible: then there is
    /// no solution to print (RFC 081 §9).
    infeasibility_weights: Option<Vec<f64>>,
    x: DenseVector<f64>,
    /// `false` where the work limit came before an iteration completed: then
    /// there is no point to describe.
    reached_a_point: bool,
    iterations_executed: u32,
    status: Status,
}

/// Field 11: the printed status line's parts, kept apart (RFC 073 §6.2) so a
/// renderer can read the numeric code, the label and each failed check
/// individually instead of parsing a joined string back apart.
struct Status {
    code: i32,
    label: StatusLabel,
    /// Every check that failed, at most two. Empty when `label` is
    /// `Converged` -- attributing a cause that did not happen leaves a
    /// stranger raising the wrong one (architect review 152 §3, N1).
    failed_checks: Vec<String>,
    /// Whether a second solve stopped at the work limit.
    second_stopped: bool,
}

/// What the run did (RFC 079 §3.1, §3.3).
#[derive(Clone, Copy)]
enum StatusLabel {
    /// The point passed the test of the kernel (RFC 081 §3).
    Converged,
    /// The iteration cap came before the point passed it.
    NotConverged { max_iterations: u32 },
    /// The work limit came first (RFC 083).
    WorkLimit {
        max_work: u64,
        iterations: u32,
        /// Whether it came inside the first projection.
        projection_unfinished: bool,
    },
    /// The kernel proved that no point meets the constraints (RFC 081 §5).
    Infeasible,
    /// The point stopped moving without passing it.
    NotAccepted {
        iterations: u32,
        /// Whether the file chose the step.
        step_from_file: bool,
    },
}

impl StatusLabel {
    fn as_str(self) -> &'static str {
        match self {
            StatusLabel::Converged => "converged",
            StatusLabel::NotConverged { .. } | StatusLabel::WorkLimit { .. } => "not converged",
            StatusLabel::Infeasible => "infeasible",
            StatusLabel::NotAccepted { .. } => "not accepted",
        }
    }
}

impl Status {
    /// Everything after `status = N (label): `.
    fn explanation(&self) -> String {
        let mut explanation = self.of_the_solve();
        if self.second_stopped {
            explanation.push_str(
                "; a second solve, with a step per variable, stopped at the work limit; \
                 --max-work raises it",
            );
        }
        explanation
    }

    /// The part that is about the solve reported.
    fn of_the_solve(&self) -> String {
        match self.label {
            StatusLabel::Converged => "no single variable is more than the tolerance from its \
                 best value, the others held; this does not bound the distance to the best point"
                .to_owned(),
            StatusLabel::Infeasible => "no point within your bounds meets the constraints within \
                 `[config].projection_tolerance`"
                .to_owned(),
            StatusLabel::WorkLimit {
                max_work,
                iterations,
                projection_unfinished,
            } => {
                let unfinished = if projection_unfinished {
                    ", the first projection unfinished"
                } else {
                    ""
                };
                format!(
                    "stopped at the work limit, {max_work}, after {iterations} \
                     iteration(s){unfinished}; --max-work raises it"
                )
            }
            StatusLabel::NotConverged { max_iterations } => {
                let mut parts = vec![format!(
                    "`[config].max_iterations` = {max_iterations} was reached before the point \
                     passed the check of each variable"
                )];
                parts.extend(self.failed_checks.iter().cloned());
                parts.join("; ")
            }
            StatusLabel::NotAccepted {
                iterations,
                step_from_file,
            } => {
                let stopped = format!("the point stopped moving after {iterations} iteration(s)");
                if !self.failed_checks.is_empty() {
                    return format!("{stopped}, but {}", self.failed_checks.join("; "));
                }
                let step = if step_from_file {
                    ", and `[config].step_scale` may be too small"
                } else {
                    ""
                };
                format!(
                    "{stopped} without passing the check of each variable; `[config].tolerance` \
                     may be finer than the arithmetic resolves{step}"
                )
            }
        }
    }
}

/// The checks a finished run failed, in the words of the file.
fn failed_checks(report: &ConstrainedReport<f64>, config: &read::Config) -> Vec<String> {
    let mut failed = Vec::new();
    if report.max_constraint_violation() > config.projection_tolerance {
        failed.push(format!(
            "`constraint_matrix · x ≤ constraint_rhs` is violated by {}, more than \
             `[config].projection_tolerance` = {} (raise `[config].projection_tolerance` if it is \
             finer than your values can be computed to; no setting helps if the constraints admit \
             no point)",
            render_f64_by_magnitude(report.max_constraint_violation()),
            render_f64_by_magnitude(config.projection_tolerance)
        ));
    }
    let cut_off = report.projection_cap_hits();
    if cut_off > 0 {
        let projections = if cut_off == 1 {
            "projection was"
        } else {
            "projections were"
        };
        failed.push(format!(
            "{cut_off} {projections} cut off at `[config].projection_max_sweeps` = {}",
            config.projection_max_sweeps
        ));
    }
    failed
}

impl Report {
    fn new(
        problem: &read::Problem,
        config: &read::Config,
        max_work: MaxWork,
        solved: Solved,
    ) -> Self {
        let report = solved.record.report();
        let success = solve::reports_success(report);
        let iterations_executed = report.iterations_executed();
        let status = if success {
            Status {
                code: solve::EXIT_SOLVED,
                label: StatusLabel::Converged,
                failed_checks: Vec::new(),
                second_stopped: false,
            }
        } else if report.status() == SolveStatus::Infeasible {
            Status {
                code: solve::EXIT_NOT_CONVERGED,
                label: StatusLabel::Infeasible,
                failed_checks: Vec::new(),
                second_stopped: false,
            }
        } else if report.termination() == TerminationReason::WorkLimit {
            // The checks a stopped solve fails are those of one not finished:
            // they say nothing of the settings.
            Status {
                code: solve::EXIT_NOT_CONVERGED,
                label: StatusLabel::WorkLimit {
                    max_work: max_work.units,
                    iterations: iterations_executed,
                    projection_unfinished: problem.m > 0 && iterations_executed == 0,
                },
                failed_checks: Vec::new(),
                second_stopped: solved.second_stopped,
            }
        } else {
            // The kernel stops early only once a further step cannot help.
            let label = if report.termination() == TerminationReason::IterationCap {
                StatusLabel::NotConverged {
                    max_iterations: config.max_iterations,
                }
            } else {
                StatusLabel::NotAccepted {
                    iterations: iterations_executed,
                    step_from_file: matches!(
                        solved.step,
                        solve::StepTaken::Uniform { origin, .. }
                            if origin == solve::STEP_SCALE_FROM_FILE
                    ),
                }
            };
            Status {
                code: solve::EXIT_NOT_CONVERGED,
                label,
                failed_checks: failed_checks(report, config),
                second_stopped: solved.second_stopped,
            }
        };
        Report {
            step: solved.step,
            max_iterations: config.max_iterations,
            tolerance: config.tolerance,
            projection_max_sweeps: config.projection_max_sweeps,
            projection_tolerance: config.projection_tolerance,
            max_work,
            reached_a_point: !(report.termination() == TerminationReason::WorkLimit
                && iterations_executed == 0),
            initial: problem.initial.clone(),
            initial_is_default: problem.initial_is_default,
            max_constraint_violation: report.max_constraint_violation(),
            infeasibility_weights: solved.infeasibility_weights,
            x: solved.x,
            iterations_executed,
            status,
        }
    }
}

fn print_solved<W: Write>(
    problem: &read::Problem,
    config: &read::Config,
    max_work: MaxWork,
    solved: Solved,
    out: &mut W,
) -> io::Result<i32> {
    let report = Report::new(problem, config, max_work, solved);
    print_settings(&report, out)?;
    // An infeasible file has no solution to describe: no violation, no `x`
    // (RFC 081 §9). Nor has a solve stopped before its first iteration.
    if report.infeasibility_weights.is_none() && report.reached_a_point {
        writeln!(
            out,
            "max_constraint_violation = {}",
            render_f64_by_magnitude(report.max_constraint_violation)
        )?;
        writeln!(out, "x = {}", render(&report.x))?;
    }
    writeln!(out, "iterations_executed = {}", report.iterations_executed)?;
    writeln!(
        out,
        "status = {} ({}): {}",
        report.status.code,
        report.status.label.as_str(),
        report.status.explanation()
    )?;
    if let Some(weights) = &report.infeasibility_weights {
        writeln!(
            out,
            "infeasibility_weights = {}",
            render(&VectorView::from_slice(weights))
        )?;
    }
    Ok(report.status.code)
}

fn print_settings<W: Write>(report: &Report, out: &mut W) -> io::Result<()> {
    match report.step {
        solve::StepTaken::Uniform { scale, origin } => writeln!(
            out,
            "step_scale = {} ({origin})",
            render_f64_by_magnitude(scale)
        )?,
        solve::StepTaken::PerVariable => writeln!(out, "{}", solve::STEP_PER_VARIABLE)?,
    }
    writeln!(out, "max_iterations = {}", report.max_iterations)?;
    writeln!(
        out,
        "tolerance = {}",
        render_f64_by_magnitude(report.tolerance)
    )?;
    writeln!(
        out,
        "projection_max_sweeps = {}",
        report.projection_max_sweeps
    )?;
    writeln!(
        out,
        "projection_tolerance = {}",
        render_f64_by_magnitude(report.projection_tolerance)
    )?;
    writeln!(
        out,
        "max_work = {} ({})",
        report.max_work.units,
        if report.max_work.given {
            "from --max-work"
        } else {
            "default"
        }
    )?;
    writeln!(
        out,
        "initial = {} (from {})",
        render(&VectorView::from_slice(&report.initial)),
        if report.initial_is_default {
            "the default: 0, moved inside [lower, upper]"
        } else {
            "the file's `[problem].initial`"
        }
    )
}

/// RFC 072 §2.1, corrected at architect review 185 and generalized to the
/// whole door at `0.32.0` slice 1: an `f64` is rendered by magnitude, not by
/// which field it is or which part of the door prints it. `{}` for `0` and
/// for any magnitude in `1e-4 ..= 1e6` -- a reader's own `2.0` comes back as
/// `2`, not `2e0` -- and `{:e}` outside that range, where a subnormal like
/// `1e-310` would otherwise run past 400 characters of zeros. Used by both
/// a refusal's second clause and the report every successful run prints;
/// there is one such function, not two (slice 1's P1).
fn render_f64_by_magnitude(value: f64) -> String {
    if value == 0.0 || (1e-4..=1e6).contains(&value.abs()) {
        format!("{value}")
    } else {
        format!("{value:e}")
    }
}

/// `x` and `initial`, each number by the one rule above (RFC 079 §3.2).
/// Per-element fallible access, no indexing (RFC 002 vocabulary).
fn render(v: &impl VectorAccess<Scalar = f64>) -> String {
    let mut parts = Vec::with_capacity(v.len());
    for i in 0..v.len() {
        match v.get(i) {
            Ok(value) => parts.push(render_f64_by_magnitude(value)),
            Err(error) => parts.push(format!("<{error:?}>")),
        }
    }
    format!("[{}]", parts.join(", "))
}
