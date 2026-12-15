//! RFC 064 §4: "a test per status, driven by a real file through the real
//! binary" -- run against the compiled `loeres` binary rather than against
//! `loeres_cli::solve::Outcome` directly. Six statuses, and (after architect
//! review 152) more than one case for statuses `1` and `2`, since each has
//! more than one real cause: status `1` from an exhausted iteration budget
//! and from a feasible answer A1.2 still refuses; status `2` from `clap`
//! and from a missing `FILE`.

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
    output(args).status
}

fn output(args: &[&str]) -> std::process::Output {
    Command::new(env!("CARGO_BIN_EXE_loeres"))
        .args(args)
        .output()
        .expect("the real `loeres` binary must run")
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
    let out = output(&[path.to_str().unwrap()]);
    std::fs::remove_file(&path).ok();
    assert_eq!(out.status.code(), Some(1));
    // N1 (architect review 152 §3): attributed to its real cause, the
    // sweep cap, and labelled "converged" rather than "not converged"
    // since the kernel's own status is Converged here.
    let stdout = String::from_utf8_lossy(&out.stdout);
    let status_line = stdout
        .lines()
        .find(|line| line.starts_with("status ="))
        .expect("the status line must be printed");
    assert!(
        status_line.contains("status = 1 (converged, but refused)"),
        "{stdout}"
    );
    assert!(
        status_line.contains("`[config].projection_max_sweeps`"),
        "{stdout}"
    );
}

#[test]
fn status_1_exhausted_iteration_budget_is_not_converged() {
    // Architect review 152 §2 (B1): the one status-1 cause the handoff's
    // "a test per status" did not pin -- an outer loop that exhausts
    // `max_iterations` without ever stabilizing. Before the fix,
    // `reports_success` never read `SolveReport::status()` and this file
    // reported `0` with a wrong answer; `max_iterations = 1` guarantees the
    // outer loop cannot stabilize from the default initial point.
    let path = write_problem(
        "status-1-exhausted",
        r#"
        [problem]
        lower = [0.0]
        upper = [1.0]
        quadratic = [2.0]
        linear = [-1.0]

        [config]
        max_iterations = 1
        tolerance = 1e-14
    "#,
    );
    let out = output(&[path.to_str().unwrap()]);
    std::fs::remove_file(&path).ok();
    assert_eq!(out.status.code(), Some(1));
    // N1: attributed to the exhausted budget, naming `max_iterations` and
    // `tolerance`, not the sweep cap (which was never hit here).
    let stdout = String::from_utf8_lossy(&out.stdout);
    let status_line = stdout
        .lines()
        .find(|line| line.starts_with("status ="))
        .expect("the status line must be printed");
    assert!(
        status_line.contains("status = 1 (not converged)"),
        "{stdout}"
    );
    assert!(status_line.contains("max_iterations"), "{stdout}");
    assert!(!status_line.contains("was reached on"), "{stdout}");
}

#[test]
fn status_2_usage_is_claps_own() {
    // No FILE argument at all: a usage error before any file is read.
    let status = run(&[]);
    assert_eq!(status.code(), Some(2));
}

#[test]
fn status_2_missing_file_is_this_binarys_own() {
    // Architect review 152 §8: a `FILE` that does not exist is the
    // commonest mistake a stranger makes with this tool, and must not be
    // grouped with `EXIT_OPERATIONAL`'s environmental failures.
    let mut path = std::env::temp_dir();
    path.push(format!(
        "loeres-cli-exit-status-test-status-2-does-not-exist-{}.toml",
        std::process::id()
    ));
    assert!(!path.exists(), "the probe path must not already exist");
    let status = run(&[path.to_str().unwrap()]);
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
fn rfc_071_symmetric_indefinite_q_is_refused() {
    // RFC 071 §1 row 1: `Q = [[1,2],[2,1]]`, eigenvalues 3 and -1 -- the
    // file the defect measurement built from, which the release binary
    // before this slice reported `status = 0 (solved)` for.
    let path = write_problem(
        "rfc071-row1",
        r#"
        [problem]
        lower = [-1.0, -1.0]
        upper = [1.0, 1.0]
        quadratic = [1.0, 2.0, 2.0, 1.0]
        linear = [0.0, 0.0]
    "#,
    );
    let out = output(&[path.to_str().unwrap()]);
    std::fs::remove_file(&path).ok();
    assert_eq!(out.status.code(), Some(3));
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(stderr.contains("is not positive semidefinite"), "{stderr}");
}

#[test]
fn rfc_071_the_same_symmetric_indefinite_q_with_a_different_initial_is_also_refused() {
    // RFC 071 §1 row 2: the same file, differing only in `initial` -- the
    // row that proved the defect needed no numerical argument, since the
    // old door answered this one differently (a unit lower) and called it
    // solved too.
    let path = write_problem(
        "rfc071-row2",
        r#"
        [problem]
        lower = [-1.0, -1.0]
        upper = [1.0, 1.0]
        quadratic = [1.0, 2.0, 2.0, 1.0]
        linear = [0.0, 0.0]
        initial = [0.9, -0.9]
    "#,
    );
    let out = output(&[path.to_str().unwrap()]);
    std::fs::remove_file(&path).ok();
    assert_eq!(out.status.code(), Some(3));
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(stderr.contains("is not positive semidefinite"), "{stderr}");
}

#[test]
fn rfc_071_a_negative_quadratic_diag_entry_is_refused() {
    // RFC 071 §1 row 3: one minus sign in the sugar form -- the cheapest
    // mistake to make, and the point it reports as solved today is that
    // coordinate's maximum.
    let path = write_problem(
        "rfc071-row3",
        r#"
        [problem]
        lower = [-1.0, -1.0]
        upper = [1.0, 1.0]
        quadratic_diag = [-1.0, 2.0]
        center = [0.0, 0.0]
    "#,
    );
    let out = output(&[path.to_str().unwrap()]);
    std::fs::remove_file(&path).ok();
    assert_eq!(out.status.code(), Some(3));
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(stderr.contains("is not positive semidefinite"), "{stderr}");
}

#[test]
fn rfc_071_an_asymmetric_q_is_refused_naming_the_offending_pair() {
    // RFC 071 §1 row 4: a transposition typo, the case RFC 058 S2's own
    // rationale predicted -- a confident converged answer to a different
    // problem than the file states.
    let path = write_problem(
        "rfc071-row4",
        r#"
        [problem]
        lower = [-1.0, -1.0]
        upper = [1.0, 1.0]
        quadratic = [2.0, 1.0, 0.0, 2.0]
        linear = [-1.0, -1.0]
    "#,
    );
    let out = output(&[path.to_str().unwrap()]);
    std::fs::remove_file(&path).ok();
    assert_eq!(out.status.code(), Some(3));
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(stderr.contains("is not symmetric"), "{stderr}");
    assert!(
        stderr.contains("quadratic[0][1]") && stderr.contains("quadratic[1][0]"),
        "{stderr}"
    );
}

#[test]
fn rfc_071_a_singular_but_psd_q_is_accepted_and_solved() {
    // RFC 071 §0.1 Amendment 1 / A1.1: half the proof and the half that
    // was missing from the RFC's own first draft -- a door file (not a
    // corpus fixture) carrying `Q = [[1,1],[1,1]]`, singular and positive
    // semidefinite (fact 14 / the corpus's own discriminator matrix).
    let path = write_problem(
        "rfc071-accept",
        r#"
        [problem]
        lower = [-1.0, -1.0]
        upper = [1.0, 1.0]
        quadratic = [1.0, 1.0, 1.0, 1.0]
        linear = [-1.0, -1.0]
    "#,
    );
    let out = output(&[path.to_str().unwrap()]);
    std::fs::remove_file(&path).ok();
    assert_eq!(
        out.status.code(),
        Some(0),
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn rfc_072_crossed_bounds_is_refused_naming_the_pair() {
    // RFC 072 §1.1 row 1: `lower = [1,1]`, `upper = [-1,-1]` -- the file the
    // defect measurement built from, which the `0.31.0` binary refused as
    // the byte-identical undifferentiated line.
    let path = write_problem(
        "rfc072-row1",
        r#"
        [problem]
        lower = [1.0, 1.0]
        upper = [-1.0, -1.0]
        quadratic = [1.0, 0.0, 0.0, 1.0]
        linear = [0.0, 0.0]
    "#,
    );
    let out = output(&[path.to_str().unwrap()]);
    std::fs::remove_file(&path).ok();
    assert_eq!(out.status.code(), Some(3));
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(stderr.contains("is greater than"), "{stderr}");
    assert!(stderr.contains("`lower[0]` = 1"), "{stderr}");
    assert!(stderr.contains("`upper[0]` = -1"), "{stderr}");
}

#[test]
fn rfc_072_zero_max_iterations_is_refused() {
    // RFC 072 §1.1 row 2.
    let path = write_problem(
        "rfc072-row2",
        r#"
        [problem]
        lower = [-1.0]
        upper = [1.0]
        quadratic = [1.0]
        linear = [0.0]

        [config]
        max_iterations = 0
    "#,
    );
    let out = output(&[path.to_str().unwrap()]);
    std::fs::remove_file(&path).ok();
    assert_eq!(out.status.code(), Some(3));
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(stderr.contains("max_iterations"), "{stderr}");
    assert!(stderr.contains("`0`"), "{stderr}");
}

#[test]
fn rfc_072_zero_tolerance_is_refused() {
    // RFC 072 §1.1 row 3.
    let path = write_problem(
        "rfc072-row3",
        r#"
        [problem]
        lower = [-1.0]
        upper = [1.0]
        quadratic = [1.0]
        linear = [0.0]

        [config]
        tolerance = 0.0
    "#,
    );
    let out = output(&[path.to_str().unwrap()]);
    std::fs::remove_file(&path).ok();
    assert_eq!(out.status.code(), Some(3));
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(stderr.contains("tolerance"), "{stderr}");
    assert!(stderr.contains("not positive"), "{stderr}");
}

#[test]
fn rfc_072_negative_tolerance_is_refused() {
    // RFC 072 §1.1 row 4 -- the same condition as row 3, same line.
    let path = write_problem(
        "rfc072-row4",
        r#"
        [problem]
        lower = [-1.0]
        upper = [1.0]
        quadratic = [1.0]
        linear = [0.0]

        [config]
        tolerance = -1.0
    "#,
    );
    let out = output(&[path.to_str().unwrap()]);
    std::fs::remove_file(&path).ok();
    assert_eq!(out.status.code(), Some(3));
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(stderr.contains("tolerance"), "{stderr}");
    assert!(stderr.contains("not positive"), "{stderr}");
}

#[test]
fn rfc_072_zero_step_scale_is_refused() {
    // RFC 072 §1.1 row 5.
    let path = write_problem(
        "rfc072-row5",
        r#"
        [problem]
        lower = [-1.0]
        upper = [1.0]
        quadratic = [1.0]
        linear = [0.0]

        [config]
        step_scale = 0.0
    "#,
    );
    let out = output(&[path.to_str().unwrap()]);
    std::fs::remove_file(&path).ok();
    assert_eq!(out.status.code(), Some(3));
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(stderr.contains("step_scale"), "{stderr}");
    assert!(stderr.contains("not positive"), "{stderr}");
}

#[test]
fn rfc_072_negative_step_scale_is_refused() {
    // RFC 072 §1.1 row 6 -- the same condition as row 5, same line.
    let path = write_problem(
        "rfc072-row6",
        r#"
        [problem]
        lower = [-1.0]
        upper = [1.0]
        quadratic = [1.0]
        linear = [0.0]

        [config]
        step_scale = -0.5
    "#,
    );
    let out = output(&[path.to_str().unwrap()]);
    std::fs::remove_file(&path).ok();
    assert_eq!(out.status.code(), Some(3));
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(stderr.contains("step_scale"), "{stderr}");
    assert!(stderr.contains("not positive"), "{stderr}");
}

#[test]
fn rfc_072_zero_projection_max_sweeps_is_refused() {
    // RFC 072 `## 0.3 Amendment 2`, `constrained.rs:109`'s second half.
    let path = write_problem(
        "rfc072-amendment2-projection-max-sweeps",
        r#"
        [problem]
        lower = [-1.0]
        upper = [1.0]
        quadratic = [1.0]
        linear = [0.0]

        [config]
        projection_max_sweeps = 0
    "#,
    );
    let out = output(&[path.to_str().unwrap()]);
    std::fs::remove_file(&path).ok();
    assert_eq!(out.status.code(), Some(3));
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(stderr.contains("projection_max_sweeps"), "{stderr}");
    assert!(stderr.contains("`0`"), "{stderr}");
}

#[test]
fn rfc_072_zero_projection_tolerance_is_refused() {
    // RFC 072 `## 0.3 Amendment 2`, `constrained.rs:116`'s second element.
    let path = write_problem(
        "rfc072-amendment2-projection-tolerance-zero",
        r#"
        [problem]
        lower = [-1.0]
        upper = [1.0]
        quadratic = [1.0]
        linear = [0.0]

        [config]
        projection_tolerance = 0.0
    "#,
    );
    let out = output(&[path.to_str().unwrap()]);
    std::fs::remove_file(&path).ok();
    assert_eq!(out.status.code(), Some(3));
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(stderr.contains("projection_tolerance"), "{stderr}");
    assert!(stderr.contains("not positive"), "{stderr}");
}

#[test]
fn rfc_072_negative_projection_tolerance_is_refused() {
    // The same condition as the zero case, same line.
    let path = write_problem(
        "rfc072-amendment2-projection-tolerance-negative",
        r#"
        [problem]
        lower = [-1.0]
        upper = [1.0]
        quadratic = [1.0]
        linear = [0.0]

        [config]
        projection_tolerance = -1.0
    "#,
    );
    let out = output(&[path.to_str().unwrap()]);
    std::fs::remove_file(&path).ok();
    assert_eq!(out.status.code(), Some(3));
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(stderr.contains("projection_tolerance"), "{stderr}");
    assert!(stderr.contains("not positive"), "{stderr}");
}

#[test]
fn rfc_072_divergent_step_scale_is_refused_naming_both_numbers() {
    // RFC 072 `## 0.3 Amendment 2`, `constrained.rs:695`, RFC 032's bound:
    // `step_scale * largest_diagonal >= 2`. `2.0 * 2.0 = 4.0 >= 2`.
    let path = write_problem(
        "rfc072-amendment2-divergent-step-scale",
        r#"
        [problem]
        lower = [-1.0, -1.0]
        upper = [1.0, 1.0]
        quadratic = [2.0, 0.0, 0.0, 2.0]
        linear = [0.0, 0.0]

        [config]
        step_scale = 2.0
    "#,
    );
    let out = output(&[path.to_str().unwrap()]);
    std::fs::remove_file(&path).ok();
    assert_eq!(out.status.code(), Some(3));
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(
        stderr.contains("divided by the largest diagonal"),
        "{stderr}"
    );
    assert!(stderr.contains("`step_scale` = 2"), "{stderr}");
    assert!(stderr.contains("largest diagonal entry = 2"), "{stderr}");
}

#[test]
fn rfc_072_an_all_zero_constraint_row_is_refused_naming_its_index() {
    // RFC 072 `## 0.3 Amendment 2`, `constrained.rs:728`'s `sum_sq <= 0` arm.
    let path = write_problem(
        "rfc072-amendment2-zero-constraint-row",
        r#"
        [problem]
        lower = [-1.0, -1.0]
        upper = [1.0, 1.0]
        quadratic = [1.0, 0.0, 0.0, 1.0]
        linear = [0.0, 0.0]
        constraint_matrix = [0.0, 0.0]
        constraint_rhs = [1.0]
    "#,
    );
    let out = output(&[path.to_str().unwrap()]);
    std::fs::remove_file(&path).ok();
    assert_eq!(out.status.code(), Some(3));
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(stderr.contains("constraint_matrix"), "{stderr}");
    assert!(stderr.contains("is all zeros"), "{stderr}");
    assert!(stderr.contains("row 0 is all zero"), "{stderr}");
}

#[test]
fn rfc_072_all_zero_objective_string_is_still_the_all_zero_string() {
    // RFC 072 §2.3 second bullet: the all-zero objective's own message
    // (pre-existing, RFC 064 D-c) must not lose or change its text now
    // that it is asserted by the same gate as the new strings (§0.2
    // defect 2 / handoff §4).
    let path = write_problem(
        "rfc072-all-zero",
        r#"
        [problem]
        lower = [-1.0]
        upper = [1.0]
        quadratic = [0.0]
        linear = [-1.0]
    "#,
    );
    let out = output(&[path.to_str().unwrap()]);
    std::fs::remove_file(&path).ok();
    assert_eq!(out.status.code(), Some(3));
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(
        stderr.contains("this objective has no curvature"),
        "{stderr}"
    );
}

#[test]
fn a_door_detail_refusal_prints_the_detail_alone() {
    // Architect review 153 §5 (M1): `refusal_vocabulary_case`'s class
    // phrase for `UnsupportedProblemStructure` is a three-way catch-all,
    // two-thirds false of an all-zero objective specifically -- the door's
    // own detail must stand alone, not sit beside it.
    let path = write_problem(
        "m1-door-detail",
        r#"
        [problem]
        lower = [-10.0]
        upper = [10.0]
        quadratic = [0.0]
        linear = [-1.0]
    "#,
    );
    let out = output(&[path.to_str().unwrap()]);
    std::fs::remove_file(&path).ok();
    assert_eq!(out.status.code(), Some(3));
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(
        stderr.starts_with("loeres: refused: "),
        "expected a bare `refused:` prefix, got: {stderr}"
    );
    assert!(stderr.contains("no curvature"), "{stderr}");
    assert!(!stderr.contains("refused ("), "{stderr}");
}

// Architect review 153 §5 (M1)'s no-detail fallback (review 152 N2) moved
// here twice already: first from crossed bounds (RFC 072 S1 diagnosed that),
// then to `non_finite_input` via `linear = [inf]` (RFC 072 S2 diagnoses that
// too, now). RFC 072 `## 0.4 Amendment 3`'s S2 handoff trap 3 asks the same
// question a third time, and this project's own measurement (every
// `constrained.rs` and `solve.rs` call site, enumerated for obligation 5)
// answers it: no file reaches the fallback any more. `InvalidInput`,
// `InvalidDimension`, `NonFiniteInput` and `Overflow` are the only codes a
// file can ever drive this door's kernel to, and S1/S2 diagnose all four;
// `DimensionMismatch`, `UnsupportedProblemStructure`, `SingularMatrix`,
// `IllConditioned`, `NumericalDomain`, `WorkspaceTooSmall`, `Cancelled`,
// `BackendUnavailable` and `InternalInvariantViolation` are each either
// handled before `diagnose` is ever reached (`UnsupportedProblemStructure`)
// or never raised by this door's own call path at all (the other eight --
// `grep`, not reasoning: no site in `constrained.rs` or `solve.rs` returns
// any of them). The fallback itself still exists and is still tested --
// `diagnose_falls_back_to_none_for_every_error_this_slice_does_not_recognise`,
// in `solve/tests.rs` -- just no longer from a file, which is RFC 072 §6
// obligation 4's own claim restated one level down.

#[test]
fn status_4_unrepresentable_precision() {
    // RFC 064's `NonFiniteInput` -> `Precision`: an all-zero objective
    // moved to status `3` (architect review 152 §5, N3), so this case must
    // be a refusal the kernel itself still classifies as precision.
    let path = write_problem(
        "status-4",
        r#"
        [problem]
        lower = [0.0]
        upper = [1.0]
        quadratic = [1.0]
        linear = [inf]
    "#,
    );
    let status = run(&[path.to_str().unwrap()]);
    std::fs::remove_file(&path).ok();
    assert_eq!(status.code(), Some(4));
}

#[test]
fn status_5_operational() {
    // A directory, not a file: a genuine environmental read failure, not a
    // claim about the problem's content and not the missing-file case
    // (architect review 152 §8), which is now status `2` of its own.
    let mut path = std::env::temp_dir();
    path.push(format!(
        "loeres-cli-exit-status-test-status-5-directory-{}",
        std::process::id()
    ));
    std::fs::create_dir(&path).expect("create a scratch directory");
    let status = run(&[path.to_str().unwrap()]);
    std::fs::remove_dir(&path).ok();
    assert_eq!(status.code(), Some(5));
}

#[test]
fn version_prints_the_installed_version_and_exits_0() {
    // `0.30.0` slice 1: `--version` was previously `clap`'s own usage error,
    // exit `2`. `cli::BIN_NAME` is not reachable here -- `cli` is private
    // (0.29.0 item A) and `contract` re-exports nothing for convenience
    // (RFC 066 §4 forbids widening it beyond `DOOR_EXIT_TRAITS`) -- so the
    // binary name is written literally, the same way `CARGO_BIN_EXE_loeres`
    // already hard-codes it for every test in this file.
    let out = output(&["--version"]);
    assert_eq!(out.status.code(), Some(0));
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert_eq!(
        stdout.as_ref(),
        format!("loeres {}\n", env!("CARGO_PKG_VERSION"))
    );
}

#[test]
fn rfc_072_s2_non_finite_linear_is_refused_naming_it() {
    // RFC 072 `## 0.4 Amendment 3` §2.1 row *a non-finite value in the
    // file*, general form: `linear` is the file's own key here, not
    // derived, so the kernel's own vocabulary is also the file's.
    let path = write_problem(
        "rfc072-s2-non-finite-linear",
        r#"
        [problem]
        lower = [0.0]
        upper = [1.0]
        quadratic = [1.0]
        linear = [inf]
    "#,
    );
    let out = output(&[path.to_str().unwrap()]);
    std::fs::remove_file(&path).ok();
    assert_eq!(out.status.code(), Some(4));
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(
        stderr.contains("solves only problems whose data is finite"),
        "{stderr}"
    );
    assert!(
        stderr.contains("`linear[0]` is not a finite number"),
        "{stderr}"
    );
}

#[test]
fn rfc_072_s2_non_finite_config_step_scale_is_refused_naming_it() {
    // RFC 072 `## 0.4 Amendment 3`: the kernel's own `step_scale`
    // finiteness check (obligation 5's measurement), reachable only when
    // the file supplies `step_scale` itself -- `suggested_step_scale` is
    // pinned always-finite by `suggested_step_scale_is_always_positive_
    // when_not_all_zero`.
    let path = write_problem(
        "rfc072-s2-non-finite-step-scale",
        r#"
        [problem]
        lower = [-1.0]
        upper = [1.0]
        quadratic = [1.0]
        linear = [0.0]

        [config]
        step_scale = nan
    "#,
    );
    let out = output(&[path.to_str().unwrap()]);
    std::fs::remove_file(&path).ok();
    assert_eq!(out.status.code(), Some(4));
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(
        stderr.contains("`[config].step_scale` is not a finite number"),
        "{stderr}"
    );
}

#[test]
fn rfc_072_s2_sugar_form_center_non_finite_is_named_center_not_linear() {
    // RFC 072 §3: "a reader who wrote `quadratic_diag` must not be told
    // about `linear`." `center[0] = nan` makes `linear[0]` non-finite too
    // (`-(diag * nan) = nan`), so this proves `diagnose` names the key the
    // file actually has, not the one the kernel reads.
    let path = write_problem(
        "rfc072-s2-sugar-center-non-finite",
        r#"
        [problem]
        lower = [-1.0]
        upper = [1.0]
        quadratic_diag = [1.0]
        center = [nan]
    "#,
    );
    let out = output(&[path.to_str().unwrap()]);
    std::fs::remove_file(&path).ok();
    assert_eq!(out.status.code(), Some(4));
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(
        stderr.contains("`center[0]` is not a finite number"),
        "{stderr}"
    );
    assert!(!stderr.contains("linear"), "{stderr}");
}

#[test]
fn rfc_072_s2_sugar_form_quadratic_diag_non_finite_is_named_quadratic_diag() {
    // Same rule, the other factor: `quadratic_diag[0] = nan` also makes
    // `linear[0]` non-finite, and must still be named `quadratic_diag`, not
    // `quadratic` or `linear`. No `step_scale` in `[config]`, so this
    // reaches `suggested_step_scale`'s own `curvature_bounds` call first.
    let path = write_problem(
        "rfc072-s2-sugar-quadratic-diag-non-finite",
        r#"
        [problem]
        lower = [-1.0]
        upper = [1.0]
        quadratic_diag = [nan]
        center = [1.0]
    "#,
    );
    let out = output(&[path.to_str().unwrap()]);
    std::fs::remove_file(&path).ok();
    assert_eq!(out.status.code(), Some(4));
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(
        stderr.contains("`quadratic_diag[0]` is not a finite number"),
        "{stderr}"
    );
    assert!(!stderr.contains("`linear"), "{stderr}");
    assert!(!stderr.contains("`quadratic["), "{stderr}");
}

#[test]
fn rfc_072_s2_sugar_derivation_overflow_names_the_derivation_not_an_array() {
    // RFC 072 §1.2 / `## 0.4 Amendment 3`: the strongest single item in
    // this RFC, and the reason S2 was authorized -- every value in this
    // file is finite (`1e200` is finite), but `c = -(quadratic_diag ⊙
    // center)` overflows. The `0.31.0` baseline for this exact file is
    // `non_finite_input` with no detail at all (RFC 072 §1.2); this proves
    // the replacement names the derivation instead.
    let path = write_problem(
        "rfc072-s2-sugar-derivation-overflow",
        r#"
        [problem]
        lower = [-1.0]
        upper = [1.0]
        quadratic_diag = [1e200]
        center = [1e200]
    "#,
    );
    let out = output(&[path.to_str().unwrap()]);
    std::fs::remove_file(&path).ok();
    assert_eq!(out.status.code(), Some(4));
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(
        stderr.contains("every value in this file is finite"),
        "{stderr}"
    );
    assert!(
        stderr.contains("c = -(quadratic_diag \u{2299} center)"),
        "{stderr}"
    );
    assert!(stderr.contains("overflowed"), "{stderr}");
}

#[test]
fn rfc_072_s2_zero_variables_is_refused() {
    // RFC 072 §2.1 row *zero variables*: `n == 0`, the only
    // `InvalidDimension` this door's own reader can produce.
    let path = write_problem(
        "rfc072-s2-zero-variables",
        r#"
        [problem]
        lower = []
        upper = []
        quadratic = []
        linear = []
    "#,
    );
    let out = output(&[path.to_str().unwrap()]);
    std::fs::remove_file(&path).ok();
    assert_eq!(out.status.code(), Some(3));
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(
        stderr.contains("describes zero variables, so there is nothing to solve"),
        "{stderr}"
    );
}

#[test]
fn rfc_072_s2_curvature_row_overflow_names_the_row() {
    // RFC 072 `## 0.4 Amendment 3` origin (i): `quadratic`'s own row-sum
    // overflow, reached only when `step_scale` is absent -- the file RFC
    // 072 §1.3 measured for this origin at architect review 183.
    let path = write_problem(
        "rfc072-s2-curvature-row-overflow",
        r#"
        [problem]
        lower = [-1.0, -1.0]
        upper = [1.0, 1.0]
        quadratic = [1e308, 1e308, 1e308, 1e308]
        linear = [0.0, 0.0]
    "#,
    );
    let out = output(&[path.to_str().unwrap()]);
    std::fs::remove_file(&path).ok();
    assert_eq!(out.status.code(), Some(4));
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(
        stderr.contains("curvature bound this door derives from `quadratic` is not"),
        "{stderr}"
    );
    assert!(stderr.contains("`quadratic` row 0's sum"), "{stderr}");
}

#[test]
fn rfc_072_s2_suggested_step_overflow_names_the_curvature_bound() {
    // RFC 072 `## 0.4 Amendment 3` origin (ii): the suggested step's
    // reciprocal overflows -- `quadratic = [1e-310]` with no `step_scale`
    // in `[config]`. The control case right below proves this is the
    // *suggested* path and not the curvature itself: the same file, with
    // `step_scale` supplied, solves.
    let path = write_problem(
        "rfc072-s2-suggested-step-overflow",
        r#"
        [problem]
        lower = [-1.0]
        upper = [1.0]
        quadratic = [1e-310]
        linear = [0.0]
    "#,
    );
    let out = output(&[path.to_str().unwrap()]);
    std::fs::remove_file(&path).ok();
    assert_eq!(out.status.code(), Some(4));
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(stderr.contains("step this door would suggest"), "{stderr}");
    assert!(stderr.contains("curvature bound is"), "{stderr}");
}

#[test]
fn rfc_072_s2_suggested_step_overflow_control_with_step_scale_solves() {
    // The same `quadratic = [1e-310]` file as the test above, with
    // `step_scale` supplied: `suggested_step_scale` never runs, so this
    // origin cannot be reached, and the file solves -- proving the
    // refusal above is about the *suggestion*, not the curvature.
    let path = write_problem(
        "rfc072-s2-suggested-step-overflow-control",
        r#"
        [problem]
        lower = [-1.0]
        upper = [1.0]
        quadratic = [1e-310]
        linear = [0.0]

        [config]
        step_scale = 0.5
    "#,
    );
    let out = output(&[path.to_str().unwrap()]);
    std::fs::remove_file(&path).ok();
    assert_eq!(out.status.code(), Some(0));
}

#[test]
fn rfc_072_s2_constraint_row_overflow_names_the_row() {
    // RFC 072 `## 0.4 Amendment 3` origin (iii): a `constraint_matrix`
    // row's squared norm overflows, reached at the final kernel call
    // regardless of `step_scale`'s origin (no `[config]` here either).
    // Row 0 is `[1e308, 1e308]` (overflows); row 1, `[1.0, 0.0]`, does not.
    let path = write_problem(
        "rfc072-s2-constraint-row-overflow",
        r#"
        [problem]
        lower = [-1.0, -1.0]
        upper = [1.0, 1.0]
        quadratic = [1.0, 0.0, 0.0, 1.0]
        linear = [0.0, 0.0]
        constraint_matrix = [1e308, 1e308, 1.0, 0.0]
        constraint_rhs = [1.0, 1.0]
    "#,
    );
    let out = output(&[path.to_str().unwrap()]);
    std::fs::remove_file(&path).ok();
    assert_eq!(out.status.code(), Some(4));
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(
        stderr.contains("squared norm of one `constraint_matrix` row is not"),
        "{stderr}"
    );
    assert!(
        stderr.contains("`constraint_matrix` row 0's squared norm"),
        "{stderr}"
    );
}
