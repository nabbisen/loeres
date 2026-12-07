//! RFC 064 §4: "a test per status, driven by a real file through the real
//! binary" -- six statuses, six cases, run against the compiled `loeres`
//! binary rather than against `loeres_cli::solve::Outcome` directly.

use std::io::Write;
use std::path::PathBuf;
use std::process::Command;

fn write_problem(name: &str, contents: &str) -> PathBuf {
    let mut path = std::env::temp_dir();
    path.push(format!(
        "loeres-cli-exit-status-test-{name}-{}.toml",
        std::process::id()
    ));
    let mut file = std::fs::File::create(&path).expect("create a scratch problem file");
    file.write_all(contents.as_bytes())
        .expect("write the scratch problem file");
    path
}

fn run(args: &[&str]) -> std::process::ExitStatus {
    Command::new(env!("CARGO_BIN_EXE_loeres"))
        .args(args)
        .output()
        .expect("the real `loeres` binary must run")
        .status
}

#[test]
fn status_0_solved() {
    let path = write_problem(
        "status-0",
        r#"
        [problem]
        lower = [-10.0]
        upper = [10.0]
        quadratic = [2.0]
        linear = [-2.0]
    "#,
    );
    let status = run(&[path.to_str().unwrap()]);
    std::fs::remove_file(&path).ok();
    assert_eq!(status.code(), Some(0));
}

#[test]
fn status_1_not_converged_under_a1_2_even_though_the_report_converged() {
    // RFC 064 A1.2: one active halfspace and a sweep cap of 1 is a case
    // that would have been `0` under "a converged SolveReport is enough"
    // and is `1` under A1.2's rule (projection_cap_hits must be zero too).
    let path = write_problem(
        "status-1",
        r#"
        [problem]
        lower = [-10.0]
        upper = [10.0]
        quadratic = [2.0]
        linear = [-2.0]
        constraint_matrix = [1.0]
        constraint_rhs = [0.25]

        [config]
        projection_max_sweeps = 1
    "#,
    );
    let status = run(&[path.to_str().unwrap()]);
    std::fs::remove_file(&path).ok();
    assert_eq!(status.code(), Some(1));
}

#[test]
fn status_2_usage_is_claps_own() {
    // No FILE argument at all: a usage error before any file is read.
    let status = run(&[]);
    assert_eq!(status.code(), Some(2));
}

#[test]
fn status_3_out_of_scope() {
    let path = write_problem(
        "status-3",
        r#"
        [problem]
        lower = [0.0]
        upper = [1.0]
        quadratic = [1.0]
        linear = [0.0]
        this_key_does_not_exist = [1.0]
    "#,
    );
    let status = run(&[path.to_str().unwrap()]);
    std::fs::remove_file(&path).ok();
    assert_eq!(status.code(), Some(3));
}

#[test]
fn status_4_unrepresentable_precision() {
    // RFC 064 D-c: an all-zero objective has no curvature-derived step.
    let path = write_problem(
        "status-4",
        r#"
        [problem]
        lower = [0.0]
        upper = [1.0]
        quadratic = [0.0]
        linear = [-1.0]
    "#,
    );
    let status = run(&[path.to_str().unwrap()]);
    std::fs::remove_file(&path).ok();
    assert_eq!(status.code(), Some(4));
}

#[test]
fn status_5_operational() {
    // A path that does not exist: an environmental failure, not a claim
    // about the problem's content.
    let mut path = std::env::temp_dir();
    path.push(format!(
        "loeres-cli-exit-status-test-status-5-does-not-exist-{}.toml",
        std::process::id()
    ));
    assert!(!path.exists(), "the probe path must not already exist");
    let status = run(&[path.to_str().unwrap()]);
    assert_eq!(status.code(), Some(5));
}
