//! The binary (RFC 064). All behaviour lives in the library; this is a shim
//! (0.29.0 item A: the published surface is `loeres_cli::run`, not this
//! file's own former body).

use std::process::ExitCode;

fn main() -> ExitCode {
    loeres_cli::run()
}
