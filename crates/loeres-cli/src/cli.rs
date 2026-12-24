//! The command line itself (RFC 064 S4).
//!
//! `clap` is used at `default-features = false`, features `std, help,
//! usage, error-context` -- no `derive` -- so the command is built with the
//! builder API. Every *claim* below (`ABOUT`, `FILE_HELP`) is a string this
//! project authors; `clap` contributes structure only (`Usage:`,
//! `Arguments:`, `Options:`), and `doc-currency` must assert our strings,
//! never that structure or a program name taken from a test harness's own
//! `argv[0]` (RFC 064 §9 M1).

use clap::{Arg, Command};

use crate::read::{MAX_PROBLEM_FILE_BYTES, MAX_VARIABLES};

/// The binary a user types. The crate is `loeres-cli`; the command is
/// `loeres` (RFC 064 D-b) -- stated once more, in `README.md`'s install
/// snippet.
pub const BIN_NAME: &str = "loeres";

pub const ABOUT: &str = "Read a quadratic program from a TOML file, solve it, and print the answer and every \
     setting used.";

pub const FILE_ARG: &str = "file";

pub const FILE_HELP: &str =
    "Path to a problem file: a TOML `[problem]` table and an optional `[config]` table.";

/// What is solved (RFC 079 §3.7). `--help`, the book and the README carry
/// this one statement.
pub const PROBLEM_STATEMENT: &str = "\
minimize `½ xᵀQx + cᵀx` subject to `lower ≤ x ≤ upper` and, if given,
`constraint_matrix · x ≤ constraint_rhs`. With `quadratic_diag` and `center`,
minimize `½ Σ quadratic_diag[i] · (x[i] − center[i])²`. `Q` must be symmetric
positive semidefinite, and every bound finite.";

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
         A problem file that solves, with every key:\n\n{EXAMPLE_PROBLEM}\n\n\
         Exit status:\n\
         \x20 0  converged: the point stopped moving and every check passed. This does\n\
         \x20    not prove it is the minimum: on a badly scaled problem the point can\n\
         \x20    stop moving far from the minimum.\n\
         \x20 1  not converged (still moving at max_iterations), or not accepted (the\n\
         \x20    point stopped and a check failed)\n\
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
            Arg::new(FILE_ARG)
                .help(FILE_HELP)
                .value_name("FILE")
                .required(true),
        )
}

#[cfg(test)]
mod tests;
