//! `--max-work` (RFC 083), through the real binary.

use std::fs;
use std::path::PathBuf;
use std::process::{Command, Output};

fn write_problem(name: &str, contents: &str) -> PathBuf {
    let path = std::env::temp_dir().join(format!(
        "loeres-cli-work-limit-test-{name}-{}.toml",
        std::process::id()
    ));
    fs::write(&path, contents).expect("write the scratch problem file");
    path
}

fn run(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_loeres"))
        .args(args)
        .output()
        .expect("the real `loeres` binary must run")
}

/// Run on `contents` with `options` before the file: the status and what was
/// printed.
fn solve(name: &str, contents: &str, options: &[&str]) -> (i32, String) {
    let path = write_problem(name, contents);
    let mut args = options.to_vec();
    args.push(path.to_str().expect("a UTF-8 path"));
    let output = run(&args);
    fs::remove_file(&path).ok();
    let status = output.status.code().expect("an exit status");
    let stdout = String::from_utf8(output.stdout).expect("UTF-8 output");
    (status, stdout)
}

fn line<'a>(stdout: &'a str, key: &str) -> Option<&'a str> {
    stdout.lines().find(|line| {
        line.strip_prefix(key)
            .is_some_and(|rest| rest.starts_with(" = "))
    })
}

const BOXED: &str = r#"
    [problem]
    lower = [-10.0, -10.0]
    upper = [10.0, 10.0]
    quadratic = [2.0, 0.5, 0.5, 1.0]
    linear = [-2.0, -1.0]
"#;

const ROWS: &str = r#"
    [problem]
    lower = [-10.0, -10.0]
    upper = [10.0, 10.0]
    quadratic = [2.0, 0.5, 0.5, 1.0]
    linear = [-2.0, -1.0]
    constraint_matrix = [1.0, 1.0]
    constraint_rhs = [0.5]
"#;

const SECOND: &str = "a second solve, with a step per variable, stopped at the work limit; \
                      --max-work raises it";

#[test]
fn the_default_work_limit_is_among_the_settings_and_stops_nothing() {
    for contents in [BOXED, ROWS] {
        let (status, stdout) = solve("default", contents, &[]);
        assert_eq!(status, 0, "{stdout}");
        assert_eq!(
            line(&stdout, "max_work"),
            Some("max_work = 100000000000 (default)"),
            "{stdout}"
        );
        // A limit the solve does not reach changes nothing else.
        let (status, given) = solve("given", contents, &["--max-work", "100000000000"]);
        assert_eq!(status, 0, "{given}");
        assert_eq!(
            line(&given, "max_work"),
            Some("max_work = 100000000000 (from --max-work)")
        );
        let rest = |text: &str| {
            text.lines()
                .filter(|l| !l.starts_with("max_work"))
                .map(str::to_owned)
                .collect::<Vec<_>>()
        };
        assert_eq!(rest(&stdout), rest(&given));
    }
}

/// With no iteration completed there is no `x` and no violation to print, and
/// the status says the first projection did not finish.
#[test]
fn a_limit_before_the_first_projection_ends_prints_no_point() {
    let (status, stdout) = solve("unfinished", ROWS, &["--max-work", "1"]);
    assert_eq!(status, 1, "{stdout}");
    assert_eq!(line(&stdout, "x"), None, "{stdout}");
    assert_eq!(line(&stdout, "max_constraint_violation"), None, "{stdout}");
    assert_eq!(
        line(&stdout, "iterations_executed"),
        Some("iterations_executed = 0")
    );
    let expected = format!(
        "status = 1 (not converged): stopped at the work limit, 1, after 0 iteration(s), \
         the first projection unfinished; --max-work raises it; {SECOND}"
    );
    assert_eq!(line(&stdout, "status"), Some(expected.as_str()), "{stdout}");
}

/// A box has no projection: the first iteration completes, and its point is
/// printed.
#[test]
fn a_limit_after_an_iteration_prints_the_point_reached() {
    let (status, stdout) = solve("one", BOXED, &["--max-work", "1"]);
    assert_eq!(status, 1, "{stdout}");
    assert!(line(&stdout, "x").is_some(), "{stdout}");
    assert!(line(&stdout, "max_constraint_violation").is_some());
    let expected = format!(
        "status = 1 (not converged): stopped at the work limit, 1, after 1 iteration(s); \
         --max-work raises it; {SECOND}"
    );
    assert_eq!(line(&stdout, "status"), Some(expected.as_str()), "{stdout}");
}

/// A step the file states is the user's own: one solve, and no word of another.
#[test]
fn with_the_file_s_own_step_there_is_no_second_solve_to_stop() {
    let own = format!("{BOXED}\n[config]\nstep_scale = 0.1\n");
    let (status, stdout) = solve("own", &own, &["--max-work", "1"]);
    assert_eq!(status, 1, "{stdout}");
    let expected = "status = 1 (not converged): stopped at the work limit, 1, after 1 \
                    iteration(s); --max-work raises it";
    assert_eq!(line(&stdout, "status"), Some(expected), "{stdout}");
}

/// The count is of reads, so the same file stops at the same place each time.
#[test]
fn a_large_file_stops_at_the_limit_and_says_the_same_twice() {
    const N: usize = 40;
    let list = |values: Vec<String>| values.join(", ");
    let q: Vec<String> = (0..N * N)
        .map(|k| {
            let (i, j) = (k / N, k % N);
            let value = if i == j { "50.0" } else { "1.0" };
            value.to_owned()
        })
        .collect();
    let contents = format!(
        "[problem]\nlower = [{}]\nupper = [{}]\nquadratic = [{}]\nlinear = [{}]\n",
        list(vec!["-10.0".to_owned(); N]),
        list(vec!["10.0".to_owned(); N]),
        list(q),
        list((0..N).map(|i| format!("-{i}.5")).collect()),
    );
    assert!(contents.len() > 8_000, "{}", contents.len());
    let first = solve("large", &contents, &["--max-work", "20000"]);
    let again = solve("large", &contents, &["--max-work", "20000"]);
    assert_eq!(first.0, 1, "{}", first.1);
    assert_eq!(first, again);
    assert!(
        first.1.contains("stopped at the work limit, 20000"),
        "{}",
        first.1
    );
}

#[test]
fn a_limit_that_is_no_whole_number_of_at_least_one_is_a_usage_error() {
    let path = write_problem("usage", BOXED);
    let path_text = path.to_str().expect("a UTF-8 path");
    for options in [
        &["--max-work", "0"][..],
        &["--max-work", "-1"],
        &["--max-work", "1e9"],
        &["--max-work", "many"],
        &["--max-work", ""],
        &["--max-work", "18446744073709551616"],
        &["--max-work", "5", "--max-work", "6"],
    ] {
        let mut args = options.to_vec();
        args.push(path_text);
        let output = run(&args);
        assert_eq!(output.status.code(), Some(2), "{options:?}");
        assert!(output.stdout.is_empty(), "{options:?}");
        assert!(!output.stderr.is_empty(), "{options:?}");
    }
    // The option with nothing after it.
    assert_eq!(run(&["--max-work"]).status.code(), Some(2));
    // It is not a key of the file.
    fs::remove_file(&path).ok();
    let key = format!("{BOXED}\n[config]\nmax_work = 5\n");
    let (status, _) = solve("key", &key, &[]);
    assert_eq!(status, 3, "an unknown key, as any other");
}

#[test]
fn help_says_what_the_limit_counts() {
    let output = run(&["--help"]);
    let help = String::from_utf8_lossy(&output.stdout)
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ");
    for claim in ["--max-work <N>", "100000000000", "each solve", "Q or A"] {
        assert!(help.contains(claim), "`{claim}` is not in --help:\n{help}");
    }
}

/// The second solve runs where the first ends not converged, the work limit
/// included, and has the whole limit: its answer is the one printed.
#[test]
fn the_second_solve_has_the_whole_limit_and_its_answer_is_reported() {
    let apart = r#"
        [problem]
        lower = [-10.0, -10.0]
        upper = [10.0, 10.0]
        quadratic_diag = [1000000.0, 0.000001]
        center = [1.0, 1.0]
    "#;
    let (status, stdout) = solve("apart", apart, &["--max-work", "200"]);
    assert_eq!(status, 0, "{stdout}");
    assert_eq!(
        line(&stdout, "x"),
        Some("x = [1, 1]"),
        "the second solve's point: {stdout}"
    );
    assert!(!stdout.contains("work limit"), "{stdout}");
}
