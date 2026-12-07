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
    // RFC 064 A1.2: `x1 <= 0` always binds; `x1 - 0.001*x2 <= -0.001` is
    // nearly parallel to it and binds only transiently, while `x2` is still
    // small early in the outer loop, so Dykstra needs many sweeps on one
    // early outer iteration but not on the one that actually terminates the
    // loop. The run below ends feasible (`max_constraint_violation == 0`)
    // with `SolveReport::status() == Converged` -- the case the old rule
    // would have called `0` -- yet `projection_cap_hits == 1` from that one
    // earlier iteration, so A1.2 reports `1`. Found by a grid search over
    // `step_scale`/`projection_max_sweeps`, not derived in closed form;
    // verified directly against `loeres_cli::solve::solve` before being
    // reproduced here through the real binary.
    let path = write_problem(
        "status-1",
        r#"
        [problem]
        lower = [-10.0, -10.0]
        upper = [10.0, 10.0]
        quadratic_diag = [1.0, 1.0]
        center = [0.5, 5.0]
        constraint_matrix = [1.0, 0.0, 1.0, -0.001]
        constraint_rhs = [0.0, -0.001]

        [config]
        max_iterations = 5000
        tolerance = 1e-9
        step_scale = 0.05
        projection_max_sweeps = 305
        projection_tolerance = 1e-9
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
