//! A number the tool cannot hold as written is refused, not changed: a float
//! that would be read as zero, and an integer that `f64` cannot hold exactly.

use std::process::{Command, Output};

fn run_file(name: &str, contents: &str) -> Output {
    let path = std::env::temp_dir().join(format!(
        "loeres-cli-held-{}-{name}.toml",
        std::process::id()
    ));
    std::fs::write(&path, contents).expect("write the scratch problem file");
    let output = Command::new(env!("CARGO_BIN_EXE_loeres"))
        .arg(&path)
        .output()
        .expect("the real `loeres` binary must run");
    std::fs::remove_file(&path).ok();
    output
}

/// A problem with `extra` appended to `[problem]`, and `config` to `[config]`.
fn problem(objective: &str, config: &str) -> String {
    format!(
        "[problem]\nlower = [0.0, 0.0]\nupper = [100.0, 100.0]\n{objective}\n[config]\n{config}\n"
    )
}

const PLAIN: &str = "quadratic_diag = [1.0, 1.0]\ncenter = [1.0, 50.0]";

fn assert_refused(name: &str, contents: &str, expected: &str) {
    let output = run_file(name, contents);
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert_eq!(output.status.code(), Some(3), "{name}: {stderr}");
    assert!(stderr.contains(expected), "{name}: {stderr}");
    assert!(output.stdout.is_empty(), "{name}");
}

/// The case found: the second variable's weight reads as zero, and the answer
/// for it was `0` where the file asked for `50`.
#[test]
fn a_float_that_would_be_read_as_zero_is_refused() {
    assert_refused(
        "weight",
        &problem("quadratic_diag = [1.0, 1e-400]\ncenter = [1.0, 50.0]", ""),
        "`quadratic_diag[1]`: the number `1e-400` is not zero and is too small to be held; it \
         would be read as `0`",
    );
    assert_refused(
        "negative",
        &problem("quadratic_diag = [1.0, 1.0]\ncenter = [-1e-400, 50.0]", ""),
        "`center[0]`: the number `-1e-400`",
    );
    assert_refused(
        "config",
        &problem(PLAIN, "tolerance = 0.000_1e-400"),
        "`[config].tolerance`: the number `0.000_1e-400`",
    );
}

#[test]
fn an_integer_that_cannot_be_held_exactly_is_refused() {
    assert_refused(
        "integer",
        &problem(
            "quadratic_diag = [1.0, 1.0]\ncenter = [1.0, 9007199254740993]",
            "",
        ),
        "`center[1]`: the integer `9007199254740993` cannot be held exactly; it would be read as \
         `9007199254740992`",
    );
    assert_refused(
        "largest",
        &problem(PLAIN, "step_scale = 9223372036854775807"),
        "`[config].step_scale`: the integer `9223372036854775807`",
    );
}

/// The parser refuses this itself; pinned, since the rule above relies on it.
#[test]
fn a_float_too_large_to_be_held_is_refused_by_the_parser() {
    assert_refused(
        "too-large",
        &problem("quadratic_diag = [1.0, 1e400]\ncenter = [1.0, 50.0]", ""),
        "the file is not valid TOML",
    );
}

#[test]
fn zeros_and_ordinary_numbers_are_accepted() {
    let output = run_file(
        "accepted",
        &problem(
            "quadratic_diag = [1.0, 1]\ncenter = [-0.0, 0e10]\ninitial = [0.0, 1_0.5]\n\
             constraint_matrix = [0x1, +1.5E-3]\nconstraint_rhs = [9007199254740992]",
            "tolerance = 1e-9",
        ),
    );
    assert_eq!(
        output.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
}
