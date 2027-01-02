//! The command line itself (RFC 064 S4).
//!
//! `clap` is used at `default-features = false`, features `std, help,
//! usage, error-context` -- no `derive` -- so the command is built with the
//! builder API. Every *claim* below (`ABOUT`, `FILE_HELP`) is a string this
//! project authors; `clap` contributes structure only (`Usage:`,
//! `Arguments:`, `Options:`), and `doc-currency` must assert our strings,
//! never that structure or a program name taken from a test harness's own
//! `argv[0]` (RFC 064 §9 M1).

use std::ffi::OsString;
use std::io::{self, Write};
use std::process::ExitCode;

use clap::{Arg, ArgMatches, Command};

use crate::read::{MAX_PROBLEM_FILE_BYTES, MAX_VARIABLES};
use crate::solve::EXIT_OPERATIONAL;
use crate::text;

/// The binary a user types. The crate is `loeres-cli`; the command is
/// `loeres` (RFC 064 D-b) -- stated once more, in `README.md`'s install
/// snippet.
pub const BIN_NAME: &str = "loeres";

pub const ABOUT: &str = "Read a quadratic program from a TOML file, solve it, and print the answer and every \
     setting used.";

pub const FILE_ARG: &str = "file";

pub const FILE_HELP: &str =
    "Path to a problem file: a TOML `[problem]` table and an optional `[config]` table.";

pub const MAX_WORK_ARG: &str = "max-work";

/// The work limit where `--max-work` is not given (RFC 083 §3.7).
pub const DEFAULT_MAX_WORK: u64 = 100_000_000_000;

pub const MAX_WORK_HELP: &str =
    "Stop a solve after <N> units of work, a whole number of at least 1 [default: 100000000000]";

/// What the work limit counts, and of what.
pub const WORK_LIMIT: &str = "\
A unit of `--max-work` is about one entry of Q or A read. The limit is for each
solve: a second solve has the whole of it. The same file stops at the same
place on every machine; what a unit counts may change between releases.";

/// What is solved (RFC 079 §3.7). `--help`, the book and the README carry
/// this one statement.
pub const PROBLEM_STATEMENT: &str = "\
minimize `½ xᵀQx + cᵀx` subject to `lower ≤ x ≤ upper` and, if given,
`constraint_matrix · x ≤ constraint_rhs`. With `quadratic_diag` and `center`,
minimize `½ Σ quadratic_diag[i] · (x[i] − center[i])²`. `Q` must be symmetric
positive semidefinite, and every bound finite.";

/// That a second solve can follow, and what it can cost (RFC 081 §6).
pub const SECOND_SOLVE: &str = "\
Without `[config].step_scale`, a file that does not converge with one step is
solved a second time, with a step for each variable, and that answer is printed
only where it converged or proved the file infeasible. Each solve has its own
`max_iterations` and `projection_max_sweeps`, so a run can take as long as two
solves at those limits, and far longer than the first alone where the first
gave up early.";

/// A problem file that solves, with every key of the grammar. It is the
/// file the book's §2 shows and `tests/door_chapter.rs` runs.
///
/// It lives under `src/`: what the binary prints is part of the binary.
pub const EXAMPLE_PROBLEM: &str = include_str!("cli/example-problem.toml");

/// What `--help` adds to `-h`. `clap` does not wrap it here, so its lines
/// are broken by hand.
fn long_help() -> String {
    format!(
        "What is solved:\n\n{PROBLEM_STATEMENT}\n\n\
         A second solve:\n\n{SECOND_SOLVE}\n\n\
         The work limit:\n\n{WORK_LIMIT}\n\n\
         A problem file that solves, with every key:\n\n{EXAMPLE_PROBLEM}\n\n\
         Exit status:\n\
         \x20 0  converged: no single variable is more than the tolerance from its best\n\
         \x20    value, the others held. This does not bound the distance to the best\n\
         \x20    point: where variables nearly cancel, each can be right and the point\n\
         \x20    is not.\n\
         \x20 1  not converged (max_iterations or the work limit came first), or not\n\
         \x20    accepted (the point stopped moving without passing)\n\
         \x20 2  usage: the command line, or no such file\n\
         \x20 3  out of scope: the file asks for something this door does not solve\n\
         \x20 4  unrepresentable precision: a number is not finite, or overflows\n\
         \x20 5  operational: the file could not be read, or the output not written\n\n\
         Limits: {MAX_VARIABLES} variables, and a problem file of {MAX_PROBLEM_FILE_BYTES} bytes."
    )
}

/// Build the command. Never calls `.bin_name(...)`: the usage line's program
/// name must come from `argv[0]` at run time, not from a name baked in here
/// (RFC 064 §9 M1).
#[must_use]
pub fn command() -> Command {
    Command::new(BIN_NAME)
        .about(ABOUT)
        .after_long_help(long_help())
        .version(env!("CARGO_PKG_VERSION"))
        .arg(
            Arg::new(MAX_WORK_ARG)
                .long(MAX_WORK_ARG)
                .value_name("N")
                .value_parser(clap::value_parser!(u64).range(1..))
                .help(MAX_WORK_HELP),
        )
        .arg(
            Arg::new(FILE_ARG)
                .help(FILE_HELP)
                .value_name("FILE")
                .required(true),
        )
}

/// The status of a command line that is itself wrong.
const USAGE_STATUS: u8 = 2;

/// Parse the command line. `Err` is the status to exit with, everything there
/// is to say having been printed.
pub fn parse(args: impl Iterator<Item = OsString>) -> Result<ArgMatches, ExitCode> {
    let mut args: Vec<OsString> = args.collect();
    // The usage line shows the program's name, which the tool did not write.
    if let Some(name) = args.first_mut() {
        *name = text::escaped(&name.to_string_lossy()).into();
    }
    match command().try_get_matches_from(&args) {
        Ok(matches) => Ok(matches),
        Err(error) if error.use_stderr() => Err(usage_error(&args, &error)),
        Err(help_or_version) => Err(show(&help_or_version)),
    }
}

/// `--help` and `--version`. `clap`'s own exit is `0` whether or not the text
/// was written.
fn show(help_or_version: &clap::Error) -> ExitCode {
    let written = help_or_version.print().and_then(|()| io::stdout().flush());
    match written {
        Ok(()) => ExitCode::SUCCESS,
        Err(_) => ExitCode::from(EXIT_OPERATIONAL as u8),
    }
}

/// `clap` quotes an argument as it was given. The same command line with every
/// argument escaped is refused the same way, with nothing in the quotes that
/// can act on a terminal.
fn usage_error(args: &[OsString], original: &clap::Error) -> ExitCode {
    let escaped = args.iter().enumerate().map(|(i, arg)| {
        // The first is the program's name, already escaped and not to be cut.
        let limit = if i == 0 { usize::MAX } else { text::LINE_LIMIT };
        text::clipped(&arg.to_string_lossy(), limit)
    });
    // Nothing is to be done about a failure to report an error.
    let _ = match command().try_get_matches_from(escaped) {
        Err(error) => error.print(),
        // An argument that was not UTF-8 is accepted once it has been made so.
        Ok(_) => writeln!(io::stderr(), "{}", text::quoted(&original.to_string())),
    };
    ExitCode::from(USAGE_STATUS)
}

#[cfg(test)]
mod tests;
