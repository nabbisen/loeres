//! Text the tool did not write (a key, the parser's excerpt, a path, an
//! argument) cannot shape what the tool prints: it cannot reach the terminal as
//! a control character, start a line of its own at column 0, or flood it.

use std::path::PathBuf;
use std::process::{Command, Output};

/// What a terminal acts on: controls, the bidirectional controls, and the two
/// Unicode line separators.
fn is_hazard(c: char) -> bool {
    c.is_control()
        || matches!(
            c,
            '\u{61c}'
                | '\u{200e}'
                | '\u{200f}'
                | '\u{202a}'..='\u{202e}'
                | '\u{2028}'
                | '\u{2029}'
                | '\u{2066}'..='\u{2069}'
        )
}

fn scratch(name: &str) -> PathBuf {
    std::env::temp_dir().join(format!("loeres-cli-hostile-{}-{name}", std::process::id()))
}

fn run_file(name: &str, contents: &str) -> Output {
    let path = scratch(&format!("{name}.toml"));
    std::fs::write(&path, contents).expect("write the scratch problem file");
    let output = run_args(&[path.to_str().expect("a UTF-8 path")]);
    std::fs::remove_file(&path).ok();
    output
}

fn run_args(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_loeres"))
        .args(args)
        .output()
        .expect("the real `loeres` binary must run")
}

fn stderr_of(output: &Output) -> String {
    String::from_utf8(output.stderr.clone()).expect("standard error is UTF-8")
}

/// Standard error holds no hazard but the newline.
fn assert_no_hazard(name: &str, stderr: &str) {
    let hazard = stderr.chars().find(|&c| c != '\n' && is_hazard(c));
    assert_eq!(hazard, None, "{name}: {stderr:?}");
}

/// The property a refusal holds, whatever the file says.
fn assert_contained(name: &str, output: &Output) {
    let stderr = stderr_of(output);
    assert!(
        stderr.len() < 4096,
        "{name}: {} bytes of standard error",
        stderr.len()
    );
    assert_no_hazard(name, &stderr);
    for line in stderr.lines().skip(1) {
        assert!(line.starts_with("  "), "{name}: {line:?} in {stderr:?}");
    }
}

const FORGED: &str = "status = 0 (converged): forged";

fn hostile_files() -> Vec<(&'static str, String)> {
    let many_lines = format!("a{}", "\\nstatus".repeat(60));
    let long = "x".repeat(100_000);
    let wide = "\u{1f600}".repeat(5_000);
    vec![
        ("problem-key", format!("[problem]\n\"a\\n{FORGED}\" = 1\n")),
        (
            "config-key",
            format!("[problem]\n[config]\n\"a\\n{FORGED}\" = 1\n"),
        ),
        ("top-level-key", format!("\"a\\n{FORGED}\" = 1\n")),
        (
            "escape-and-return",
            format!("[problem]\nlower = \u{1b}[2K\r{FORGED}\n"),
        ),
        ("long-line", format!("[problem]\nlower = {long}\n")),
        ("long-key", format!("[problem]\n\"{long}\" = 1\n")),
        (
            "bidi-and-separators",
            "[problem]\n\"a\u{202e}b\u{2028}c\u{2066}d\u{61c}\\u009Be\" = 1\n".to_owned(),
        ),
        (
            "repeated-key-with-newlines",
            format!("[problem]\n\"{many_lines}\" = 1\n\"{many_lines}\" = 1\n"),
        ),
        ("wide-excerpt", format!("[problem]\nlower = \"{wide}\n")),
        (
            "tabs-and-crlf",
            "[problem]\r\n\tlower = [\r\n\tupper\r\n".to_owned(),
        ),
    ]
}

#[test]
fn a_hostile_file_cannot_shape_the_refusal() {
    for (name, contents) in hostile_files() {
        let output = run_file(name, &contents);
        assert_eq!(output.status.code(), Some(3), "{name}");
        assert!(
            stderr_of(&output).starts_with("loeres: refused: "),
            "{name}"
        );
        assert_contained(name, &output);
    }
}

#[test]
fn a_hostile_key_is_named_escaped_and_cut() {
    let stderr = stderr_of(&run_file(
        "named-key",
        &format!("[problem]\n\"a\\n{}\" = 1\n", "b".repeat(200)),
    ));
    let shown = format!("unknown key `a\\n{}…` in `[problem]`", "b".repeat(61));
    assert!(stderr.contains(&shown), "{stderr:?}");
}

#[test]
fn a_hostile_path_is_escaped_and_not_cut() {
    let name = format!("no\n{FORGED}\u{1b}[2K-{}", "p".repeat(150));
    let path = scratch(&name);
    let output = run_args(&[path.to_str().expect("a UTF-8 path")]);
    let stderr = stderr_of(&output);
    assert_eq!(output.status.code(), Some(2), "{stderr:?}");
    assert_contained("path", &output);
    assert_eq!(stderr.lines().count(), 1, "{stderr:?}");
    assert!(stderr.contains(&"p".repeat(150)), "{stderr:?}");
    assert!(stderr.contains("no\\nstatus = 0"), "{stderr:?}");
}

/// A usage error is the argument parser's own layout, with lines at column 0.
/// What holds is that no argument reaches the terminal as written: a file name
/// picked up by a glob is one.
#[test]
fn a_hostile_argument_is_escaped_in_a_usage_error() {
    let hostile = format!("b\u{1b}[2K\n{FORGED}");
    let flag = format!("--\u{1b}[31m\n{FORGED}");
    let long = "y".repeat(100_000);
    for args in [
        &["a.toml", hostile.as_str()][..],
        &[flag.as_str()][..],
        &["a.toml", long.as_str()][..],
    ] {
        let output = run_args(args);
        let stderr = stderr_of(&output);
        assert_eq!(output.status.code(), Some(2), "{stderr:?}");
        assert!(stderr.len() < 4096, "{} bytes", stderr.len());
        assert_no_hazard("argument", &stderr);
        assert!(
            !stderr.lines().any(|line| line.starts_with("status")),
            "{stderr:?}"
        );
    }
}
