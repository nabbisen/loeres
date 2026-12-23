use super::{
    Expectation, RunStatus, Watched, parse_run_list_tsv, parse_sha, still_waiting, verdict,
};

fn status(name: &str, status: &str, conclusion: Option<&str>) -> RunStatus {
    RunStatus {
        workflow_name: name.to_owned(),
        status: status.to_owned(),
        conclusion: conclusion.map(str::to_owned),
    }
}

fn done(name: &str, conclusion: &str) -> RunStatus {
    status(name, "completed", Some(conclusion))
}

fn required(name: &str) -> Watched {
    Watched {
        name: name.to_owned(),
        expectation: Expectation::Unfiltered,
    }
}

fn not_required(name: &str) -> Watched {
    Watched {
        name: name.to_owned(),
        expectation: Expectation::PathsUnchanged(vec!["CHANGELOG.md".to_owned()]),
    }
}

fn path_required(name: &str) -> Watched {
    Watched {
        name: name.to_owned(),
        expectation: Expectation::PathsChanged(vec!["CHANGELOG.md".to_owned()]),
    }
}

#[test]
fn parse_sha_accepts_only_a_full_forty_character_hex_sha() {
    assert!(parse_sha(&["a".repeat(40)]).is_ok());
    let error = parse_sha(&["abc1234".to_owned()]).expect_err("a short SHA must be refused");
    assert!(error.contains("40-character"), "{error}");
    assert!(parse_sha(&[]).is_err());
    assert!(
        parse_sha(&["x".repeat(40)]).is_err(),
        "non-hex must be refused"
    );
}

#[test]
fn parse_run_list_tsv_reads_three_fields_and_treats_an_empty_conclusion_as_none() {
    let output = "ci\tcompleted\tsuccess\nmsrv\tin_progress\t\n";
    let runs = parse_run_list_tsv(output).unwrap();
    assert_eq!(
        runs,
        vec![done("ci", "success"), status("msrv", "in_progress", None)]
    );
}

#[test]
fn a_missing_required_workflow_fails_and_the_others_are_still_reported() {
    let watched = [required("ci"), path_required("published-identity")];
    let result = verdict(&watched, &[done("ci", "failure")]);
    assert!(!result.passed);
    assert_eq!(
        result.lines,
        vec![
            "  ci: failure",
            "  published-identity: no run seen (required)",
            "0/2 succeeded",
            "no run seen for required workflow(s): published-identity",
        ]
    );
}

#[test]
fn an_absent_workflow_that_is_not_required_does_not_fail_the_verdict() {
    let watched = [required("ci"), not_required("published-identity")];
    let result = verdict(&watched, &[done("ci", "success")]);
    assert!(result.passed, "{:?}", result.lines);
    assert_eq!(
        result.lines,
        vec![
            "  ci: success",
            "  published-identity: no run (not required)",
            "1/1 succeeded",
        ]
    );
}

#[test]
fn a_run_of_a_workflow_that_is_not_required_must_still_succeed() {
    let watched = [required("ci"), not_required("published-identity")];
    let runs = [done("ci", "success"), done("published-identity", "failure")];
    let result = verdict(&watched, &runs);
    assert!(!result.passed);
    assert!(
        result
            .lines
            .contains(&"  published-identity: failure".to_owned()),
        "{:?}",
        result.lines
    );
}

#[test]
fn nothing_watched_is_not_a_pass() {
    let result = verdict(&[not_required("published-identity")], &[]);
    assert!(!result.passed, "{:?}", result.lines);
}

/// RFC 059 corrections handoff C3, proof 1: two runs of one workflow
/// disagree, and the verdict must be FAIL whichever `gh` lists first.
#[test]
fn two_runs_of_one_workflow_that_disagree_fail_under_either_ordering() {
    let watched = [required("ci")];
    for runs in [
        [done("ci", "success"), done("ci", "failure")],
        [done("ci", "failure"), done("ci", "success")],
    ] {
        assert!(!verdict(&watched, &runs).passed, "{runs:?}");
    }
}

#[test]
fn an_incomplete_run_is_not_a_success_and_is_reported_by_its_status() {
    let result = verdict(&[required("ci")], &[status("ci", "in_progress", None)]);
    assert!(!result.passed);
    assert_eq!(result.lines[0], "  ci: in_progress");
}

#[test]
fn a_run_outside_the_push_workflows_is_printed_but_does_not_decide() {
    let runs = [done("ci", "success"), done("release page", "skipped")];
    let result = verdict(&[required("ci")], &runs);
    assert!(result.passed);
    assert_eq!(
        result.lines[1],
        "  release page: skipped (not a push workflow; not part of the verdict)"
    );
}

#[test]
fn every_absent_workflow_is_waited_for_only_while_registration_is_open() {
    for absent in [required("msrv"), not_required("msrv")] {
        let watched = [required("ci"), absent];
        let runs = [done("ci", "success")];
        assert!(still_waiting(&watched, &runs, true));
        assert!(!still_waiting(&watched, &runs, false));
    }
}

#[test]
fn an_incomplete_run_is_waited_for_after_registration_closes() {
    let watched = [required("ci"), not_required("published-identity")];
    // Missing required `ci` run or not, a registered run still in flight is
    // waited for, so that its conclusion is the one printed.
    let runs = [status("published-identity", "in_progress", None)];
    assert!(still_waiting(&watched, &runs, false));
    let two = [done("ci", "failure"), status("ci", "queued", None)];
    assert!(still_waiting(&watched, &two, false));
}
