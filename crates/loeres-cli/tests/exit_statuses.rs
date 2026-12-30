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

/// RFC 081 §3: the test reads the point. `x1 <= 0` always binds;
/// `x1 - 0.001*x2 <= -0.001` is nearly parallel to it and binds only early,
/// while `x2` is still small, so one early projection is cut off. The point
/// returned passes, and the status is `0`.
#[test]
fn a_projection_cut_off_on_the_way_does_not_refuse_a_point_that_passes() {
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
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert_eq!(out.status.code(), Some(0), "{stdout}");
    assert!(stdout.contains("status = 0 (converged): "), "{stdout}");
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
        step_scale = 0.25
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
    assert!(!status_line.contains("cut off"), "{stdout}");
}

/// `0.32.0` slice 6 / RFC 073 §6.4's second test: field 11 packs a code, a
/// label and a `; `-joined list of between one and three causes into one
/// line, and a group assertion ("the line contains these substrings")
/// proves nothing about which cause sits where, or whether a cause snuck in
/// or went missing -- the same reason architect review 152 §3 (N1) gave for
/// naming a specific cause rather than any. This fixture is the A1.2
/// fixture above with `max_iterations` cut from `5000` to `5`, so the outer
/// loop fails to stabilize *and* still hits the sweep cap once early on --
/// two of the three causes at once, named and split apart below rather than
/// matched as substrings of the combined line.
#[test]
fn status_1_reaches_two_causes_each_asserted_individually() {
    let path = write_problem(
        "status-1-two-causes",
        r#"
        [problem]
        lower = [-10.0, -10.0]
        upper = [10.0, 10.0]
        quadratic_diag = [1.0, 1.0]
        center = [0.5, 5.0]
        constraint_matrix = [1.0, 0.0, 1.0, -0.001]
        constraint_rhs = [0.0, -0.001]

        [config]
        max_iterations = 5
        tolerance = 1e-9
        step_scale = 0.05
        projection_max_sweeps = 305
        projection_tolerance = 1e-9
    "#,
    );
    let out = output(&[path.to_str().unwrap()]);
    std::fs::remove_file(&path).ok();
    assert_eq!(out.status.code(), Some(1));

    let stdout = String::from_utf8_lossy(&out.stdout);
    let status_line = stdout
        .lines()
        .find(|line| line.starts_with("status ="))
        .expect("the status line must be printed");
    let rest = status_line
        .strip_prefix("status = ")
        .expect("the line itself was matched on this prefix");
    let (code, rest) = rest
        .split_once(" (")
        .expect("the code and the label share one line");
    let (label, causes_joined) = rest
        .split_once("): ")
        .expect("the label and the cause list share one line");
    let causes: Vec<&str> = causes_joined.split("; ").collect();

    // The code and the label, apart from the causes and from each other.
    assert_eq!(code, "1", "{status_line}");
    assert_eq!(label, "not converged", "{status_line}");

    // Each cause on its own, not a substring check against the joined
    // line: the exact count and the exact text of both, in the order the
    // report builds them (the exhausted budget first, the sweep cap
    // second).
    assert_eq!(causes.len(), 2, "{causes:?}");
    assert_eq!(
        causes[0],
        "`[config].max_iterations` = 5 was reached before the point passed the check of each \
         variable"
    );
    assert_eq!(
        causes[1],
        "1 projection was cut off at `[config].projection_max_sweeps` = 305"
    );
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
    // Architect review 185 §3: rendering is chosen by magnitude, not by
    // field, so an ordinary value like `2.0` is shown as the reader typed
    // it -- `2`, not `2e0` -- while an extreme one still renders in
    // scientific notation, proved below.
    assert!(stderr.contains("`step_scale` = 2"), "{stderr}");
    assert!(!stderr.contains("`step_scale` = 2e0"), "{stderr}");
    assert!(stderr.contains("largest diagonal entry = 2"), "{stderr}");
    assert!(!stderr.contains("largest diagonal entry = 2e0"), "{stderr}");
}

#[test]
fn rfc_072_s2_divergent_step_scale_renders_extreme_values_in_scientific_notation() {
    // Architect review 184 §4: the same check as the test above, but with
    // both second-clause values at the far ends of `f64`'s range --
    // `largest_diagonal = 1e308` (near the top) and `step_scale = 1e-300`
    // (a tiny but ordinary-magnitude float, not subnormal, chosen so the
    // product `1e8` still clears RFC 032's `>= 2` bound). Printed in `{}`
    // either number would be a line of mostly zeros; printed in `{:e}` both
    // stay on one readable line.
    let path = write_problem(
        "rfc072-s2-divergent-step-scale-extreme",
        r#"
        [problem]
        lower = [-1.0, -1.0]
        upper = [1.0, 1.0]
        quadratic = [1e308, 0.0, 0.0, 1e308]
        linear = [0.0, 0.0]

        [config]
        step_scale = 1e-300
    "#,
    );
    let out = output(&[path.to_str().unwrap()]);
    std::fs::remove_file(&path).ok();
    assert_eq!(out.status.code(), Some(3));
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(stderr.contains("`step_scale` = 1e-300"), "{stderr}");
    assert!(
        stderr.contains("largest diagonal entry = 1e308"),
        "{stderr}"
    );
    assert!(!stderr.contains("0000000000"), "{stderr}");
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

// Architect review 184 §1, §3: this comment used to claim that no file
// reaches the fallback any more, and that claim was false -- `quadratic =
// [1e308]` with `lower = [-5.0]`, `upper = [5.0]`, `initial = [5.0]` reached
// it, because `NumericalDomain` has nine sites in `constrained.rs` (the
// command below prints it first, with a count of `9`) and nothing diagnosed
// it yet. `## 0.5 Amendment 4` closed that gap (`NUMERICAL_DOMAIN_DETAIL`,
// `solve.rs`'s `diagnose_numerical_domain`), so the test below is restored
// rather than left retired, and now asserts the real detail instead of the
// fallback it used to exercise.
//
// The command, re-run rather than re-read off the two files' line order:
//
// ```
// grep -oE 'return Err\(SolverError::[A-Za-z]+\)' \
//   crates/loeres-cluster/src/solve/constrained.rs | sort | uniq -c | sort -rn
// #       9 NumericalDomain
// #       6 InvalidInput
// #       4 NonFiniteInput
// #       3 Cancelled
// #       1 Overflow
// #       1 InvalidDimension
// ```
//
// `InvalidInput`, `InvalidDimension`, `NonFiniteInput`, `Overflow` and
// `NumericalDomain` are therefore the five codes a file can drive this
// door's kernel to, and S1/S2/`## 0.5 Amendment 4` diagnose all five.
// `Cancelled` has three sites in the same file but no file can reach any of
// them: cancellation fires only through `ClusterCancellationToken::cancel`,
// a Rust-API call this door's own `solve.rs` never makes (`grep -rn
// '\.cancel\(' crates/loeres-cli/` returns `0`), so unlike the other five
// its site is not file-driven at all -- no TOML content could reach it,
// which is why no file is listed to prove the negative.
//
// The command above is a literal `return Err(...)` match and undercounts:
// `require_len` builds `DimensionMismatch` as a struct literal (`:52`), and
// `slot`/`set_slot` build `InternalInvariantViolation` through `.ok_or`/a
// `None` arm (`:63`, `:72`) -- neither matches that pattern. Both are real
// sites, confirmed by the broader `grep -noE 'SolverError::[A-Za-z]+'`
// (read by hand against the surrounding code; it also matches doc comments,
// which name no site), and neither is file-driven, for `Cancelled`'s own
// reason: `require_len`'s callers here compare lengths `solve.rs` already
// guarantees equal before calling in, and `slot`/`set_slot` index buffers
// with loop variables already bounded by the same lengths. Full detail and
// counts are in `solve/tests.rs`'s own corrected comment, next to
// `diagnose_falls_back_to_none_for_every_error_this_project_does_not_
// recognise`, where the fallback's coverage for the genuinely unreachable
// variants now lives. `SingularMatrix`, `IllConditioned`,
// `WorkspaceTooSmall`, `BackendUnavailable` have zero occurrences in either
// file's command output -- confirmed, not inferred from an absence above.

#[test]
fn a_no_detail_refusal_still_names_the_class_and_error_code() {
    // The file review 184 §1 found: every value finite, and so is
    // `suggested_step_scale`'s own curvature bound -- what overflows is
    // `λ_max`'s estimate *during* the solve, `NumericalDomain`'s own
    // surface, not any of the four S1/S2 already diagnosed.
    let path = write_problem(
        "amendment4-numerical-domain",
        r#"
        [problem]
        lower = [-5.0]
        upper = [5.0]
        quadratic = [1e308]
        linear = [0.0]
        initial = [5.0]
    "#,
    );
    let out = output(&[path.to_str().unwrap()]);
    std::fs::remove_file(&path).ok();
    assert_eq!(out.status.code(), Some(4));
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(
        stderr.contains("a value computed during the solve is not"),
        "{stderr}"
    );
    assert!(!stderr.contains("refused ("), "{stderr}");
}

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
    // Architect review 184 §5 (nit): the second clause used to restate its
    // own sentence to deliver one integer (`` `quadratic` row 0's sum of
    // absolute values overflows ``); it now carries only what the detail
    // string cannot -- the index.
    assert!(stderr.trim_end().ends_with("`quadratic` row 0"), "{stderr}");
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
    // Architect review 184 §4: `1e-310` is subnormal; printed with `{}` it
    // is a run of over 300 zeros. Rendered with `{:e}` instead, the line
    // stays short and the mantissa is readable.
    assert!(stderr.contains("curvature bound is"), "{stderr}");
    assert!(!stderr.contains("0000000000"), "{stderr}");
    assert!(stderr.lines().all(|line| line.len() < 300), "{stderr}");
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
    // Architect review 184 §5 (nit): same trim as the curvature-row case
    // above -- the index is all the second clause needs to carry.
    assert!(
        stderr.trim_end().ends_with("`constraint_matrix` row 0"),
        "{stderr}"
    );
}

#[test]
fn rfc_072_amendment4_numerical_domain_from_a_wide_box_with_a_large_linear_term() {
    // Architect review 184 §1's second file shape: every value finite,
    // `lower`/`upper` at `±1e308`, a large `linear` term and a large
    // `initial` -- a different route to the same nine in-loop guards than
    // the restored fallback test above.
    let path = write_problem(
        "amendment4-numerical-domain-wide-box",
        r#"
        [problem]
        lower = [-1e308, -1e308]
        upper = [1e308, 1e308]
        quadratic = [2.0, 0.0, 0.0, 2.0]
        linear = [-1e308, -1e308]
        initial = [1e308, 1e308]
    "#,
    );
    let out = output(&[path.to_str().unwrap()]);
    std::fs::remove_file(&path).ok();
    assert_eq!(out.status.code(), Some(4));
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(
        stderr.contains("a value computed during the solve is not"),
        "{stderr}"
    );
}

#[test]
fn rfc_072_amendment4_numerical_domain_from_the_sugar_form() {
    // Architect review 184 §1's third file shape, and the one that matters
    // most: the sugar form reaches the same fifth class too, not only the
    // general form -- `quadratic_diag`/`center` are both finite and so is
    // their derived `linear`, but the solve's own iteration still
    // overflows on `initial = [1e200]` against `quadratic_diag = [1e308]`.
    let path = write_problem(
        "amendment4-numerical-domain-sugar-form",
        r#"
        [problem]
        lower = [-1e308]
        upper = [1e308]
        quadratic_diag = [1e308]
        center = [1.0]
        initial = [1e200]
    "#,
    );
    let out = output(&[path.to_str().unwrap()]);
    std::fs::remove_file(&path).ok();
    assert_eq!(out.status.code(), Some(4));
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(
        stderr.contains("a value computed during the solve is not"),
        "{stderr}"
    );
}

#[test]
fn rfc_072_amendment4_the_all_zero_objective_is_still_unsupported_structure_not_numerical_domain() {
    // Handoff §1 / proof obligation 2: `solve.rs:429-434`'s own
    // interception of `NumericalDomain` from `suggested_step_scale` for an
    // all-zero objective must keep returning `UnsupportedProblemStructure`
    // at exit `3` with `ALL_ZERO_OBJECTIVE_DETAIL` -- a later reader adding
    // the fifth class could otherwise collapse the two paths, since both
    // begin as the kernel's own `NumericalDomain`. Same file as
    // `rfc_072_all_zero_objective_string_is_still_the_all_zero_string`
    // above, asserting the exit status this time rather than only the text.
    let path = write_problem(
        "amendment4-all-zero-objective-not-numerical-domain",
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
    assert!(
        !stderr.contains("a value computed during the solve is not"),
        "{stderr}"
    );
}

#[test]
fn c1_report_renders_an_in_band_value_plainly_not_in_scientific_notation() {
    // `0.32.0` slice 1, closing architect review 186's B1: the §2/§3 door
    // fixture is a *solved* run, so it never reaches the not-converged
    // cause string (sites 2-4) and its `tolerance`/`projection_tolerance`
    // default of `1e-10` renders identically under the old `{:e}`-always
    // rule and the new magnitude rule (sites 5-6) -- review 186 proved both
    // facts by reverting those four sites and watching the whole suite
    // stay green. This file is infeasible by construction
    // (`x0 + x1 <= -1` and `-x0 - x1 <= -1` on a `[0,1]^2` box has no
    // solution, the same shape as `.git-exclude/door-probe/files/
    // g-infeasible.toml`, review 186 §2.3's first suggested repair) and
    // sets `tolerance`/`projection_tolerance` to `0.001`, a value `{:e}`
    // would print as `1e-3` and the magnitude rule prints as `0.001` --
    // chosen so sites 2, 4, 5 and 6 are distinguishable in one run, not
    // only sites 1 and 3, which an in-band `max_constraint_violation`
    // already distinguishes on its own.
    let path = write_problem(
        "c1-in-band-config-value",
        r#"
        [problem]
        lower = [0.0, 0.0]
        upper = [1.0, 1.0]
        quadratic = [2.0, 0.0, 0.0, 2.0]
        linear = [-1.0, -1.0]
        constraint_matrix = [1.0, 1.0, -1.0, -1.0]
        constraint_rhs = [-1.0, -1.0]

        [config]
        tolerance = 0.001
        projection_tolerance = 0.001
    "#,
    );
    let out = output(&[path.to_str().unwrap()]);
    std::fs::remove_file(&path).ok();
    assert_eq!(out.status.code(), Some(1));
    let stdout = String::from_utf8_lossy(&out.stdout);
    // Site 5 and site 6: `print_settings`'s standalone lines.
    assert!(stdout.contains("\ntolerance = 0.001\n"), "{stdout}");
    assert!(!stdout.contains("tolerance = 1e-3"), "{stdout}");
    assert!(
        stdout.contains("\nprojection_tolerance = 0.001\n"),
        "{stdout}"
    );
    // Site 1: already pinned by `door_chapter.rs`, reasserted here on a
    // second, independent fixture.
    assert!(
        stdout.contains("max_constraint_violation = 2\n"),
        "{stdout}"
    );
    assert!(
        !stdout.contains("max_constraint_violation = 2e0"),
        "{stdout}"
    );
    // Sites 2 and 3: the failed-check sentence's violation. (`tolerance` is
    // not named under `not accepted`, RFC 079 §3.3.)
    assert!(stdout.contains("is violated by 2, more than"), "{stdout}");
    assert!(!stdout.contains("is violated by 2e0"), "{stdout}");
    // Site 4.
    assert!(
        stdout.contains("`[config].projection_tolerance` = 0.001"),
        "{stdout}"
    );
    assert!(!stdout.contains("= 1e-3"), "{stdout}");
}

#[test]
fn c1_report_renders_an_out_of_band_step_scale_in_scientific_notation() {
    // `0.32.0` slice 1, closing architect review 186's B1, site 7:
    // `step_scale` was printed with a bare `{}` before this slice, so any
    // in-band value (the §2/§3 fixture's `0.25`, or `0.5` above) renders
    // identically whether or not the magnitude rule is applied -- the one
    // site review 186 could not pin by mutating it alone. `1e-7` is
    // outside `1e-4 ..= 1e6`, so the old rule would print the full decimal
    // `0.0000001` and the new one prints `1e-7`.
    let path = write_problem(
        "c1-out-of-band-step-scale",
        r#"
        [problem]
        lower = [-10.0]
        upper = [10.0]
        quadratic = [2.0]
        linear = [-2.0]

        [config]
        step_scale = 1e-7
    "#,
    );
    let out = output(&[path.to_str().unwrap()]);
    std::fs::remove_file(&path).ok();
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(
        stdout.contains("step_scale = 1e-7 (from the file's `[config].step_scale`)"),
        "{stdout}"
    );
    assert!(!stdout.contains("0.0000001"), "{stdout}");
}

#[test]
fn rfc034_amendment2_an_infeasible_system_prints_evidence_of_infeasibility() {
    // `0.32.0` slice 2: the kernel already computes RFC 034 Amendment 2's
    // five-condition discriminant and publishes it as
    // `ConstrainedReport::infeasibility_evidence`; this door used to
    // hold the field and print nothing from it. `x0 + x1 <= -1` and
    // `-x0 - x1 <= -1` on a `[0,1]^2` box has no feasible point, the exact
    // shape the implementation handoff measured through a real build
    // (`.git-exclude/door-probe/files/g-infeasible.toml`).
    let path = write_problem(
        "rfc034-amendment2-infeasible",
        r#"
        [problem]
        lower = [0.0, 0.0]
        upper = [1.0, 1.0]
        quadratic = [2.0, 0.0, 0.0, 2.0]
        linear = [-1.0, -1.0]
        constraint_matrix = [1.0, 1.0, -1.0, -1.0]
        constraint_rhs = [-1.0, -1.0]
    "#,
    );
    let out = output(&[path.to_str().unwrap()]);
    std::fs::remove_file(&path).ok();
    // No status moves: `SolveStatus` has no `Infeasible` variant (RFC 034
    // Amendment 2), and this slice does not add one -- still `1`.
    assert_eq!(out.status.code(), Some(1));
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(
        stdout.contains(
            "evidence of infeasibility: a heuristic sign, not a proof, that this problem may \
             have no feasible point"
        ),
        "{stdout}"
    );
    // The wording constraint, checked rather than trusted: "infeasibility"
    // does not contain "infeasible" as a substring (they diverge at the
    // ninth character), so this also fails if a future edit ever prints
    // the bare word as a claim about the problem.
    assert!(!stdout.contains("infeasible"), "{stdout}");
}

#[test]
fn rfc034_amendment2_an_ordinary_not_converged_run_prints_no_infeasibility_line() {
    // The flag is one-directional: unset means nothing, not "feasible",
    // and the line must not appear at all -- never as "no evidence of
    // infeasibility," which would be read as a claim the flag cannot
    // support. This run exhausts `max_iterations` on a feasible,
    // unconstrained problem, so the discriminant's own preconditions
    // (RFC 034 §0.1.2) are never met.
    let path = write_problem(
        "rfc034-amendment2-not-converged-not-infeasible",
        r#"
        [problem]
        lower = [0.0]
        upper = [1.0]
        quadratic = [2.0]
        linear = [-1.0]

        [config]
        max_iterations = 1
        tolerance = 1e-14
        step_scale = 0.25
    "#,
    );
    let out = output(&[path.to_str().unwrap()]);
    std::fs::remove_file(&path).ok();
    assert_eq!(out.status.code(), Some(1));
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(!stdout.contains("infeasib"), "{stdout}");
}

#[test]
fn rfc034_amendment2_a_solved_run_prints_no_infeasibility_line() {
    let path = write_problem(
        "rfc034-amendment2-solved-not-infeasible",
        r#"
        [problem]
        lower = [-10.0]
        upper = [10.0]
        quadratic = [2.0]
        linear = [-2.0]
    "#,
    );
    let out = output(&[path.to_str().unwrap()]);
    std::fs::remove_file(&path).ok();
    assert_eq!(out.status.code(), Some(0));
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(!stdout.contains("infeasib"), "{stdout}");
}

// `0.32.0` slice 4b / scope-and-decision-points.md §3.7 (C11): before this
// slice, `println!` panicked when its write failed -- exit `101`, a status
// `docs/src/cli.md` §5 does not document, discovered through
// `loeres FILE | head`, about as ordinary a command as exists. The closing
// condition is that a repeated trial exits only inside the documented set,
// never `101`.
//
// `0.32.1` repair handoff S2 removed this file's other arm,
// `c11_closing_the_pipe_before_any_write_exits_inside_the_documented_set`,
// which closed the read end before the child wrote anything and asserted
// the same membership this one does. Its premise -- that nothing is
// written before the close -- is a race between the parent's `close` and
// the child's `exec`/parse/solve that review 191 §3 (B3) measured failing
// 1 of 3 times under a full-workspace run's load, at which point the write
// it meant to break had already succeeded and the arm passed having tested
// nothing. `loeres_cli::tests::print_solved_propagates_a_broken_pipe_
// rather_than_panicking` (`crates/loeres-cli/src/tests.rs`) now covers that
// arm's actual claim -- that a write failing before any output exists
// propagates rather than panics -- deterministically, with a writer that
// always fails rather than a pipe that might not have broken yet.
//
// This arm earns its place beside that unit test rather than being
// subsumed by it: it still spawns the real binary, writes through a real
// `io::stdout().lock()`, and breaks a real OS pipe, which the unit test's
// fabricated `AlwaysBrokenPipe` writer assumes rather than proves. Reading
// one byte first guarantees the child has already written successfully at
// least once, so the break this arm measures lands on a *later* write in
// the eleven-line report, not a race over whether any write happens before
// the close -- measured at architect review 189 §4: 54 of 60 trials broke
// the pipe mid-write even in isolation, and the remaining trials still
// assert membership rather than nothing, because `head`-style buffering
// (measured there: full output read through before closing, roughly a
// fifth of 200 trials) is the only other way this arm's own close can
// resolve.
fn c11_closed_pipe_exit_code() -> i32 {
    use std::io::Read;
    use std::process::Stdio;

    let path =
        std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("src/cli/example-problem.toml");
    let mut child = std::process::Command::new(env!("CARGO_BIN_EXE_loeres"))
        .arg(&path)
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .expect("the real `loeres` binary must spawn");
    {
        let mut stdout = child.stdout.take().expect("stdout was piped");
        let mut one_byte = [0u8; 1];
        let _ = stdout.read(&mut one_byte);
        // `stdout` drops here, closing our read end.
    }
    let status = child.wait().expect("the child must be waitable");
    status.code().expect(
        "no signal: `SIGPIPE` is `SIG_IGN` by default in a Rust binary, so a failed write is \
         an `io::Error`, never a termination signal",
    )
}

#[test]
fn c11_closing_the_pipe_mid_write_exits_inside_the_documented_set() {
    // Architect review 189 §4, N1: reading one byte before closing lands
    // the break mid-write, which is a real scheduler race (measured at
    // review 189 §4: 54 of 60 trials there broke the pipe, not 60 of 60) --
    // on different CI hardware the ratio can shift far enough that "at
    // least one break in N trials" is no longer safe to assert. Membership
    // only, for the same reason the module comment above gives.
    for _ in 0..50 {
        let code = c11_closed_pipe_exit_code();
        assert!(
            code == loeres_cli::contract::EXIT_SOLVED
                || code == loeres_cli::contract::EXIT_OPERATIONAL,
            "exit code {code} is outside the documented set {{0, 5}}"
        );
    }
}

/// RFC 079 §3.8 (U8): since RFC 077 the kernels report `Overflow` during a
/// solve, and the door had no sentence for it.
#[test]
fn rfc_079_an_overflow_during_the_solve_is_not_a_bare_code() {
    let path = write_problem(
        "rfc079-in-solve-overflow",
        r#"
        [problem]
        lower = [-1.5e308, -1.5e308]
        upper = [0.8e308, 1.5e308]
        quadratic = [1.0, 0.0, 0.0, 1.0]
        linear = [-0.8e308, -0.5e308]
        initial = [0.8e308, 0.5e308]
        constraint_matrix = [0.0, -1.0, 1.0, -1.0]
        constraint_rhs = [-1.4e308, -1.3e308]
        [config]
        tolerance = 1e302
        projection_tolerance = 1e302
    "#,
    );
    let out = output(&[path.to_str().unwrap()]);
    std::fs::remove_file(&path).ok();
    assert_eq!(out.status.code(), Some(4));
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(
        stderr.contains("a value computed during the solve is not"),
        "{stderr}"
    );
}

/// The status line of a run of `contents`, and the exit status.
fn status_line(name: &str, contents: &str) -> (Option<i32>, String) {
    let path = write_problem(name, contents);
    let out = output(&[path.to_str().unwrap()]);
    std::fs::remove_file(&path).ok();
    let stdout = String::from_utf8_lossy(&out.stdout);
    let line = stdout
        .lines()
        .find(|line| line.starts_with("status ="))
        .unwrap_or_default();
    (out.status.code(), line.to_owned())
}

/// RFC 081 §3 and §7: `Q = [[1, k], [k, 1]]`, `k` just under 1, minimized at
/// `(3, -3)`. Beside the origin each variable alone is within the tolerance of
/// its best value, so the solve is `converged` there, and the line says that
/// this bounds no distance.
#[test]
fn status_0_says_what_was_tested_and_that_it_bounds_no_distance() {
    let printed = status_line(
        "rfc081-nearly-cancelling",
        r#"
        [problem]
        lower = [-5.0, -5.0]
        upper = [5.0, 5.0]
        quadratic = [1.0, 0.999999999999, 0.999999999999, 1.0]
        linear = [-3e-12, 3e-12]
        [config]
        tolerance = 1e-8
        step_scale = 0.5
    "#,
    );
    assert_eq!(
        printed,
        (
            Some(0),
            "status = 0 (converged): no single variable is more than the tolerance from its best \
             value, the others held; this does not bound the distance to the best point"
                .to_owned()
        )
    );
}

/// RFC 081 §7: a point that stopped with no check to name says why it was not
/// accepted, and names `step_scale` only where the file chose it.
#[test]
fn a_point_that_stopped_without_passing_says_so() {
    let file = |step: &str| {
        format!(
            "[problem]\nlower = [0.0]\nupper = [1.0]\nquadratic_diag = [1.0]\ncenter = [1.0]\n\
             initial = [0.5]\n[config]\nmax_iterations = 10\ntolerance = 1e-300\n{step}"
        )
    };
    let (code, line) = status_line("rfc081-stopped-short", &file("step_scale = 1e-20\n"));
    assert_eq!(code, Some(1));
    assert_eq!(
        line,
        "status = 1 (not accepted): the point stopped moving after 1 iteration(s) without \
         passing the check of each variable; `[config].tolerance` may be finer than the \
         arithmetic resolves, and `[config].step_scale` may be too small"
    );
}

/// RFC 079 §3.3 (U2): an infeasible problem stops after one iteration, so
/// `max_iterations` is not what to raise and is not mentioned.
#[test]
fn rfc_079_a_point_that_stopped_and_failed_a_check_is_not_accepted() {
    let (code, line) = status_line(
        "rfc079-infeasible",
        r#"
        [problem]
        lower = [0.0]
        upper = [1.0]
        quadratic_diag = [1.0]
        center = [0.5]
        constraint_matrix = [1.0]
        constraint_rhs = [-1.0]
    "#,
    );
    assert_eq!(code, Some(1));
    assert!(
        line.starts_with("status = 1 (not accepted): the point stopped moving after "),
        "{line}"
    );
    assert!(line.contains("is violated by 1, more than"), "{line}");
    assert!(
        line.contains("(raise `[config].projection_tolerance` if it is finer than your values"),
        "{line}"
    );
    assert!(line.contains("if the constraints admit no point"), "{line}");
    assert!(!line.contains("max_iterations"), "{line}");
}

/// RFC 079 §3.3: a point that stopped short with its projection cut off names
/// the cut off projection. `x0` is held at its bound, so the one sweep does not
/// finish, and the step moves `x1` by less than the tolerance.
#[test]
fn a_point_that_stopped_with_a_cut_off_projection_names_it() {
    let (code, line) = status_line(
        "rfc081-stalled-cut-off",
        r#"
        [problem]
        lower = [-10.0, -10.0]
        upper = [10.0, 10.0]
        quadratic_diag = [1.0, 1.0]
        center = [50.0, 0.0]
        initial = [10.0, 5.0]
        constraint_matrix = [1.0, 1.0]
        constraint_rhs = [1e9]
        [config]
        tolerance = 1e-12
        step_scale = 1e-13
        projection_tolerance = 1e-13
        projection_max_sweeps = 1
    "#,
    );
    assert_eq!(code, Some(1));
    assert!(
        line.starts_with("status = 1 (not accepted): the point stopped moving after "),
        "{line}"
    );
    assert!(
        line.ends_with("but 1 projection was cut off at `[config].projection_max_sweeps` = 1"),
        "{line}"
    );
}

/// RFC 079 §3.2 (U1): `x` and `initial` follow the one number rule. A small
/// value is not rounded to zero and a large one is not 300 digits.
#[test]
fn rfc_079_x_and_initial_are_printed_in_full() {
    for (name, contents, initial, x) in [
        (
            "rfc079-small",
            "[problem]\nlower = [-1.0]\nupper = [1.0]\nquadratic = [1.0]\nlinear = [-3e-7]\n",
            "initial = [0] ",
            "x = [3e-7]",
        ),
        (
            "rfc079-large",
            "[problem]\nlower = [1e308]\nupper = [1.5e308]\nquadratic = [1.0]\nlinear = [0.0]\n",
            "initial = [1e308] ",
            "x = [1e308]",
        ),
    ] {
        let path = write_problem(name, contents);
        let out = output(&[path.to_str().unwrap()]);
        std::fs::remove_file(&path).ok();
        let stdout = String::from_utf8_lossy(&out.stdout);
        assert!(
            stdout.lines().any(|line| line.starts_with(initial)),
            "{stdout}"
        );
        assert!(stdout.lines().any(|line| line == x), "{stdout}");
    }
}

/// RFC 079 §3.6 (U6): a file with a non-finite entry, which would also be
/// refused for what its values are, is refused for the entry, with status `4`.
#[test]
fn rfc_079_finiteness_is_judged_before_any_test_of_a_value() {
    let cases = [
        // U6: called "not symmetric", since NaN != NaN.
        (
            "quadratic = [1.0, nan, nan, 1.0]\nlinear = [0.0, 0.0]\n\
             lower = [-1.0, -1.0]\nupper = [1.0, 1.0]\n",
            "`quadratic[1]`",
        ),
        // Also asymmetric.
        (
            "quadratic = [1.0, nan, 0.0, 1.0]\nlinear = [0.0, 0.0]\n\
             lower = [-1.0, -1.0]\nupper = [1.0, 1.0]\n",
            "`quadratic[1]`",
        ),
        // Also indefinite.
        (
            "quadratic = [1.0, 2.0, 2.0, 1.0]\nlinear = [0.0, 0.0]\n\
             lower = [-inf, -1.0]\nupper = [1.0, 1.0]\n",
            "`lower[0]`",
        ),
        // Also no curvature.
        (
            "quadratic = [0.0]\nlinear = [1.0]\nlower = [-1.0]\nupper = [inf]\n",
            "`upper[0]`",
        ),
        // Also bounds out of order.
        (
            "quadratic = [1.0]\nlinear = [0.0]\nlower = [1.0]\nupper = [-1.0]\n\
             initial = [nan]\n",
            "`initial[0]`",
        ),
        // Also a count of zero.
        (
            "quadratic = [1.0]\nlinear = [nan]\nlower = [-1.0]\nupper = [1.0]\n\
             [config]\nmax_iterations = 0\n",
            "`linear[0]`",
        ),
    ];
    for (i, (body, named)) in cases.into_iter().enumerate() {
        let path = write_problem(&format!("rfc079-finite-{i}"), &format!("[problem]\n{body}"));
        let out = output(&[path.to_str().unwrap()]);
        std::fs::remove_file(&path).ok();
        let stderr = String::from_utf8_lossy(&out.stderr);
        assert_eq!(out.status.code(), Some(4), "{body}: {stderr}");
        assert!(
            stderr.contains(&format!("{named} is not a finite number")),
            "{body}: {stderr}"
        );
    }
}

/// A sugar-form file of `n` variables, with `center[0]` as written.
fn sugar_problem(n: usize, first_center: &str) -> String {
    let list = |value: &str| vec![value; n].join(", ");
    let mut center = vec!["0"; n];
    center[0] = first_center;
    format!(
        "[problem]\nlower = [{}]\nupper = [{}]\nquadratic_diag = [{}]\ncenter = [{}]\n",
        list("-1"),
        list("1"),
        list("1"),
        center.join(", ")
    )
}

fn refusal_of(name: &str, contents: &str) -> (Option<i32>, String) {
    let path = write_problem(name, contents);
    let out = output(&[path.to_str().unwrap()]);
    std::fs::remove_file(&path).ok();
    (
        out.status.code(),
        String::from_utf8_lossy(&out.stderr).into_owned(),
    )
}

/// RFC 079 §3.4 (U3): `n` is checked before the sugar form builds `n × n`. A
/// NaN entry stops the run at `n = 4096` before anything expensive, and shows
/// that the file got past the limit.
#[test]
fn rfc_079_more_variables_than_the_limit_are_refused() {
    let (code, stderr) = refusal_of("rfc079-n-at", &sugar_problem(4096, "nan"));
    assert_eq!(code, Some(4), "{stderr}");
    assert!(stderr.contains("`center[0]`"), "{stderr}");

    for n in [4097, 50_000] {
        let (code, stderr) = refusal_of("rfc079-n-past", &sugar_problem(n, "nan"));
        assert_eq!(code, Some(3), "{n}: {stderr}");
        assert!(stderr.contains(&format!("{n} variables")), "{stderr}");
        assert!(stderr.contains("at most 4096"), "{stderr}");
        assert!(stderr.contains("`loeres` library"), "{stderr}");
    }
}

/// A file of exactly `bytes`, which solves.
fn padded_problem(bytes: usize) -> String {
    let problem = "[problem]\nlower = [-1]\nupper = [1]\nquadratic = [1]\nlinear = [0]\n#";
    format!("{problem}{}", "x".repeat(bytes - problem.len()))
}

#[test]
fn rfc_079_a_file_over_the_limit_is_refused() {
    const LIMIT: usize = 8_388_608;
    let (code, stderr) = refusal_of("rfc079-file-at", &padded_problem(LIMIT));
    assert_eq!(code, Some(0), "{stderr}");

    let (code, stderr) = refusal_of("rfc079-file-past", &padded_problem(LIMIT + 1));
    assert_eq!(code, Some(3), "{stderr}");
    assert!(stderr.contains("is 8388609 bytes"), "{stderr}");
    assert!(stderr.contains("at most 8388608"), "{stderr}");
    assert!(stderr.contains("`loeres` library"), "{stderr}");
}

/// A device file has no end: the reader stops one byte past the limit.
#[cfg(unix)]
#[test]
fn rfc_079_an_endless_file_is_refused() {
    let out = output(&["/dev/zero"]);
    assert_eq!(out.status.code(), Some(3));
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(stderr.contains("more than 8388608 bytes"), "{stderr}");
}

/// The bounded reader keeps the status of a file that is not text.
#[test]
fn rfc_079_a_file_that_is_not_utf_8_is_still_operational() {
    let mut path = std::env::temp_dir();
    path.push(format!(
        "loeres-cli-rfc079-utf8-{}.toml",
        std::process::id()
    ));
    std::fs::write(&path, [0xff, 0xfe, 0x00]).expect("write a scratch file");
    let out = output(&[path.to_str().unwrap()]);
    std::fs::remove_file(&path).ok();
    assert_eq!(out.status.code(), Some(5));
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(
        stderr.contains("stream did not contain valid UTF-8"),
        "{stderr}"
    );
}

/// RFC 079 §3.5 (U5s): a shape error says where the number it needs comes
/// from, for every length the door checks.
#[test]
fn rfc_079_a_shape_error_says_where_the_number_comes_from() {
    let good = [
        ("lower", "[0, 0]"),
        ("upper", "[1, 1]"),
        ("quadratic", "[1, 0, 0, 1]"),
        ("linear", "[0, 0]"),
        ("constraint_matrix", "[1, 1, 1, 0]"),
        ("constraint_rhs", "[1, 1]"),
        ("initial", "[0, 0]"),
    ];
    let sugar = [
        ("lower", "[0, 0]"),
        ("upper", "[1, 1]"),
        ("quadratic_diag", "[1, 1]"),
        ("center", "[0, 0]"),
    ];
    let n = "n = 2 is the length of `lower`";
    let per_variable = format!("needs 2: one per variable, where {n}");
    let cases = [
        (&good[..], "upper", per_variable.clone()),
        (&good[..], "linear", per_variable.clone()),
        (&good[..], "initial", per_variable.clone()),
        (&sugar[..], "quadratic_diag", per_variable.clone()),
        (&sugar[..], "center", per_variable),
        (&good[..], "quadratic", format!("needs 4: n × n, where {n}")),
        (
            &good[..],
            "constraint_matrix",
            format!("needs 4: m × n, where m = 2 is the length of `constraint_rhs` and {n}"),
        ),
    ];
    for (file, short, needs) in cases {
        let body: String = file
            .iter()
            .map(|(key, value)| {
                let value = if *key == short { "[1]" } else { value };
                format!("{key} = {value}\n")
            })
            .collect();
        let (code, stderr) = refusal_of("rfc079-shape", &format!("[problem]\n{body}"));
        assert_eq!(code, Some(3), "{short}: {stderr}");
        assert_eq!(
            stderr.trim_end(),
            format!("loeres: refused: `{short}` has 1 entry and {needs}"),
            "{short}"
        );
    }
}

/// RFC 079 §3.9 (U10): messages use the file's words, not this code's.
#[test]
fn rfc_079_messages_name_no_rust_identifier() {
    let problem = "[problem]\nlower = [-1]\nupper = [1]\nquadratic = [1]\nlinear = [0]\n";

    let path = write_problem("rfc079-words", problem);
    let out = output(&[path.to_str().unwrap()]);
    std::fs::remove_file(&path).ok();
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(
        stdout.contains(
            "step_scale = 1 (computed from the problem; set `[config].step_scale` to choose your \
             own)\n"
        ),
        "{stdout}"
    );
    assert!(
        stdout.contains("initial = [0] (from the default: 0, moved inside [lower, upper])\n"),
        "{stdout}"
    );

    for count in ["-1", "4294967296", "1.5"] {
        let (code, stderr) = refusal_of(
            "rfc079-count",
            &format!("{problem}[config]\nmax_iterations = {count}\n"),
        );
        assert_eq!(code, Some(3), "{count}: {stderr}");
        assert_eq!(
            stderr.trim_end(),
            "loeres: refused: `max_iterations`: must be a whole number from 1 to 4294967295",
            "{count}"
        );
    }
}

/// The problem file `--help` prints, between its own two headings.
fn example_in_help() -> String {
    let out = output(&["--help"]);
    assert_eq!(out.status.code(), Some(0));
    let help = String::from_utf8_lossy(&out.stdout).into_owned();
    let (_, rest) = help
        .split_once("A problem file that solves, with every key:\n\n")
        .unwrap_or_else(|| panic!("--help prints no example:\n{help}"));
    let (example, _) = rest
        .split_once("\n\nExit status:\n")
        .unwrap_or_else(|| panic!("--help prints no exit statuses:\n{help}"));
    example.to_owned()
}

fn words(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// RFC 079 §3.7 (U4, U9): `--help` is enough to write a file. Its example
/// solves, names every key, and its commented lines are real TOML.
#[test]
fn rfc_079_the_example_in_help_solves_and_names_every_key() {
    let example = example_in_help();
    for key in loeres_cli::contract::PROBLEM_KEYS
        .iter()
        .chain(loeres_cli::contract::CONFIG_KEYS)
    {
        let line = format!("{key} = ");
        let named = example
            .lines()
            .filter(|l| l.strip_prefix("# ").unwrap_or(l).starts_with(&line))
            .count();
        assert_eq!(named, 1, "{key}:\n{example}");
    }

    // The sugar form and the two keys left out: the same file, uncommented.
    let other: String = example
        .lines()
        .filter(|l| !l.starts_with("quadratic = ") && !l.starts_with("linear = "))
        .map(|l| format!("{}\n", l.strip_prefix("# ").unwrap_or(l)))
        .collect();
    for (name, contents) in [("rfc079-help", &example), ("rfc079-help-sugar", &other)] {
        let path = write_problem(name, contents);
        let out = output(&[path.to_str().unwrap()]);
        std::fs::remove_file(&path).ok();
        assert_eq!(
            out.status.code(),
            Some(0),
            "{contents}\n{}",
            String::from_utf8_lossy(&out.stderr)
        );
    }
}

/// RFC 079 §3.7: the README carries the same statement and file, `--help`
/// states what is solved, and `-h` stays short.
#[test]
fn rfc_079_help_and_readme_carry_one_statement_and_one_file() {
    let statement = "minimize `½ xᵀQx + cᵀx` subject to `lower ≤ x ≤ upper` and, if given, \
                     `constraint_matrix · x ≤ constraint_rhs`. With `quadratic_diag` and \
                     `center`, minimize `½ Σ quadratic_diag[i] · (x[i] − center[i])²`. `Q` must \
                     be symmetric positive semidefinite, and every bound finite.";
    let long = String::from_utf8_lossy(&output(&["--help"]).stdout).into_owned();
    let readme = include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/README.md"));
    for (name, text) in [("--help", long.as_str()), ("README.md", readme)] {
        assert!(words(text).contains(&words(statement)), "{name}:\n{text}");
    }
    assert!(
        readme.contains(&format!("```toml\n{}\n```", example_in_help())),
        "the README's file is not the one --help prints"
    );

    let short = String::from_utf8_lossy(&output(&["-h"]).stdout).into_owned();
    assert!(!short.contains("[problem]\n"), "{short}");
    assert!(short.lines().count() < 15, "{short}");
}

/// RFC 081 §7: the line says the cap was reached, not that the point was still
/// moving, which it need not have been.
#[test]
fn a_run_that_reaches_the_cap_is_not_converged() {
    let (code, line) = status_line(
        "rfc079-one-iteration",
        "[problem]\nlower = [-10]\nupper = [10]\nquadratic = [1]\nlinear = [-1]\n\
         [config]\nmax_iterations = 1\nstep_scale = 0.5\n",
    );
    assert_eq!(code, Some(1));
    assert_eq!(
        line,
        "status = 1 (not converged): `[config].max_iterations` = 1 was reached before the point \
         passed the check of each variable"
    );
}

/// The exit status and what was written to standard error.
fn refusal(name: &str, contents: &str) -> (Option<i32>, String) {
    let path = write_problem(name, contents);
    let out = output(&[path.to_str().unwrap()]);
    std::fs::remove_file(&path).ok();
    let stderr = String::from_utf8_lossy(&out.stderr);
    (out.status.code(), stderr.trim_end().to_owned())
}

const TINY_ROW_REFUSAL: &str = "loeres: refused: every value in this file is finite, but one \
    `constraint_matrix` row is so small that the sum of its entries' squares rounds to zero or \
    loses its digits, so the projection cannot use that row; multiply the row and its \
    `constraint_rhs` entry by the same large number, which leaves the constraint as it is: \
    `constraint_matrix` row 0";

/// RFC 080 M1: the sum of squares is `0`. The remedy is a larger row, the
/// opposite of *"scale the problem down"*.
#[test]
fn rfc_080_a_row_whose_squares_round_to_zero_is_named_as_too_small() {
    let (code, stderr) = refusal(
        "rfc080-m1-zero",
        "[problem]\nquadratic = [1.0, 0.0, 0.0, 1.0]\nlinear = [0.0, 0.0]\n\
         lower = [0.0, 0.0]\nupper = [1.0, 1.0]\n\
         constraint_matrix = [1e-200, 0.0]\nconstraint_rhs = [1.0]\n",
    );
    assert_eq!(code, Some(4));
    assert_eq!(stderr, TINY_ROW_REFUSAL);
}

/// RFC 080 M1: the sum of squares is subnormal, and the solve fails on it.
#[test]
fn rfc_080_a_row_whose_squares_lose_their_digits_is_named_as_too_small() {
    let (code, stderr) = refusal(
        "rfc080-m1-subnormal",
        "[problem]\nquadratic = [1.0, 0.0, 0.0, 1.0]\nlinear = [0.0, 0.0]\n\
         lower = [0.0, 0.0]\nupper = [1.0, 1.0]\n\
         constraint_matrix = [1e-160, 0.0]\nconstraint_rhs = [-1.0]\ninitial = [1.0, 1.0]\n",
    );
    assert_eq!(code, Some(4));
    assert_eq!(stderr, TINY_ROW_REFUSAL);
}

/// RFC 080 G5 and M2: a step of `3` over a box that would have held it at the
/// minimum, `1`. It is refused, and the refusal says a step that large *can*
/// diverge, not that this one provably does.
#[test]
fn rfc_080_a_refused_step_is_said_to_be_able_to_diverge() {
    let (code, stderr) = refusal(
        "rfc080-m2",
        "[problem]\nquadratic = [1.0]\nlinear = [-10.0]\nlower = [0.0]\nupper = [1.0]\n\
         [config]\nstep_scale = 3.0\n",
    );
    assert_eq!(code, Some(3));
    assert_eq!(
        stderr,
        "loeres: refused: `[config].step_scale` is at or above `2` divided by the largest \
         diagonal entry of `quadratic` (or `quadratic_diag`). A step that large can diverge, so \
         this door refuses it, even where a bound would have held it (RFC 032); omit the key to \
         let this door compute one from the problem: `step_scale` = 3, `quadratic`'s largest \
         diagonal entry = 1"
    );
}

/// RFC 080 G6: a `Q` indefinite by less than the check's tolerance is solved.
/// The objective is `-2e12` at `(0, 1e10, -1e10)`, and `0` where this stops.
#[test]
fn rfc_080_a_slightly_indefinite_quadratic_is_converged_off_its_minimum() {
    let (code, line) = status_line(
        "rfc080-g6",
        "[problem]\nquadratic = [1.0, 0.0, 0.0, 0.0, 0.0, 2e-8, 0.0, 2e-8, 0.0]\n\
         linear = [0.0, 0.0, 0.0]\nlower = [-1e10, -1e10, -1e10]\nupper = [1e10, 1e10, 1e10]\n",
    );
    assert_eq!(code, Some(0), "{line}");
}

/// RFC 080 G8: the bounds break `x₀ + x₁ ≤ 1e9` by `1e-8`; the sum rounds to
/// `1e9`, so the violation printed is `0` and the status `0`.
#[test]
fn rfc_080_status_0_can_carry_a_violation_that_rounding_hides() {
    let path = write_problem(
        "rfc080-g8",
        "[problem]\nquadratic = [1.0, 0.0, 0.0, 1.0]\nlinear = [0.0, 0.0]\n\
         lower = [1e9, 1e-8]\nupper = [1e9, 1e-8]\n\
         constraint_matrix = [1.0, 1.0]\nconstraint_rhs = [1e9]\n",
    );
    let out = output(&[path.to_str().unwrap()]);
    std::fs::remove_file(&path).ok();
    assert_eq!(out.status.code(), Some(0));
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(
        stdout.contains("max_constraint_violation = 0\n"),
        "{stdout}"
    );
}
