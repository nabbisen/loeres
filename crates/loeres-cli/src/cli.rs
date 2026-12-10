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

/// The binary a user types. The crate is `loeres-cli`; the command is
/// `loeres` (RFC 064 D-b) -- stated once more, in `README.md`'s install
/// snippet.
pub const BIN_NAME: &str = "loeres";

pub const ABOUT: &str = "Read a quadratic program from a TOML file, solve it, and print the answer and every \
     setting used.";

pub const FILE_ARG: &str = "file";

pub const FILE_HELP: &str =
    "Path to a problem file: a TOML `[problem]` table and an optional `[config]` table.";

/// Build the command. Never calls `.bin_name(...)`: the usage line's program
/// name must come from `argv[0]` at run time, not from a name baked in here
/// (RFC 064 §9 M1).
#[must_use]
pub fn command() -> Command {
    Command::new(BIN_NAME)
        .about(ABOUT)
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
