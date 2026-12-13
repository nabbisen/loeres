//! `watch-runs` — RFC 059 S5: wait for every push-triggered workflow run
//! against one commit, and exit non-zero unless all of them registered and
//! every conclusion is `success`.
//!
//! Replaces `docs/src/development.md`'s prescribed
//! `gh run watch "$(gh run list --branch main --limit 1 ...)" --exit-status`,
//! which watches only the single most recent run. A push to `main` produced
//! **three** runs (`ci`, `msrv`, `no-std`) when this was written, and **four**
//! since `published-identity.yml` landed in `0.30.2` — the set is derived from
//! the workflow files, not fixed here, which is the next paragraph's point. The
//! three are kept in this sentence because the incident it records happened
//! when there were three: on 2026-11-30 a push produced
//! only two of them — GitHub never created a `ci` run at all — and the
//! prescribed command would have watched whichever of the two was newest and
//! exited zero, reading a missing run as a pass.
//!
//! **Not one of the 20 gates** (RFC 059 §6 non-goals): a release-procedure
//! tool, run by hand after a push, not part of `cargo xtask check`.
//!
//! The expected run set is **derived**, not a parameter: reading each
//! workflow file's own `on.push.branches` (RFC 059 A1.3), so a fourth
//! push-triggered workflow is picked up automatically and a hardcoded count
//! can never drift from what the files actually declare — the same defect
//! in miniature that S1-S3 close elsewhere in this RFC.

use std::path::Path;
use std::thread;
use std::time::{Duration, Instant};

use super::util::command_stdout;

const WORKFLOWS_DIR: &str = ".github/workflows";
const POLL_INTERVAL: Duration = Duration::from_secs(5);
const DEFAULT_REGISTRATION_TIMEOUT: Duration = Duration::from_secs(120);
const DEFAULT_COMPLETION_TIMEOUT: Duration = Duration::from_secs(1200);

/// Env var overrides for both timeouts, in whole seconds. Not a count
/// parameter (RFC 059 S5.1 forbids that) — a wait bound, so the tool can be
/// proven to fail correctly without a real 120-second wait, and so a slower
/// or faster CI than this repository's own need not edit the source to be
/// watched sensibly.
const REGISTRATION_TIMEOUT_ENV: &str = "XTASK_WATCH_RUNS_REGISTRATION_TIMEOUT_SECS";
const COMPLETION_TIMEOUT_ENV: &str = "XTASK_WATCH_RUNS_COMPLETION_TIMEOUT_SECS";

pub fn run(args: &[String]) -> bool {
    let sha = match parse_sha(args) {
        Ok(sha) => sha,
        Err(reason) => {
            eprintln!("[watch-runs] ARGUMENTS: {reason}");
            return false;
        }
    };

    let workflows = match read_workflow_sources(Path::new(WORKFLOWS_DIR)) {
        Ok(workflows) => workflows,
        Err(reason) => {
            eprintln!("[watch-runs] WORKFLOWS: {reason}");
            return false;
        }
    };
    let expected = match expected_push_workflow_names(&workflows) {
        Ok(expected) if !expected.is_empty() => expected,
        Ok(_) => {
            eprintln!(
                "[watch-runs] WORKFLOWS: no workflow in {WORKFLOWS_DIR} triggers on \
                 `push`/`branches:` — nothing to watch, which is itself a finding, not a \
                 vacuous pass"
            );
            return false;
        }
        Err(reason) => {
            eprintln!("[watch-runs] WORKFLOWS: {reason}");
            return false;
        }
    };
    eprintln!(
        "[watch-runs] watching {} for commit {sha}: {}",
        expected.len(),
        expected.join(", ")
    );

    watch(
        &sha,
        &expected,
        registration_timeout(),
        completion_timeout(),
    )
}

fn watch(
    sha: &str,
    expected: &[String],
    registration_timeout: Duration,
    completion_timeout: Duration,
) -> bool {
    // RFC 059 corrections handoff C3: each poll's `runs` is the *complete*
    // current listing for the commit, replacing whatever an earlier poll
    // saw — never merged across polls by workflow name. A merge keyed by
    // name is how an older, already-superseded run could survive: `gh run
    // list` orders newest-first, so a map built by `insert` in iteration
    // order keeps the *oldest* entry for a repeated name. Re-fetching the
    // full listing every time removes that dependence on ordering
    // entirely.
    let registration_deadline = Instant::now() + registration_timeout;
    loop {
        let runs = match list_runs(sha) {
            Ok(runs) => runs,
            Err(reason) => {
                eprintln!("[watch-runs] GH: {reason}");
                return false;
            }
        };
        let missing = missing_registrations(expected, &runs);
        if missing.is_empty() {
            break;
        }
        if Instant::now() >= registration_deadline {
            eprintln!(
                "[watch-runs] FAIL: the following expected workflow(s) never registered \
                 within {}s: {}",
                registration_timeout.as_secs(),
                missing.join(", ")
            );
            return false;
        }
        thread::sleep(POLL_INTERVAL);
    }

    let completion_deadline = Instant::now() + completion_timeout;
    let runs = loop {
        let runs = match list_runs(sha) {
            Ok(runs) => runs,
            Err(reason) => {
                eprintln!("[watch-runs] GH: {reason}");
                return false;
            }
        };
        let incomplete = incomplete_runs(expected, &runs);
        if incomplete.is_empty() {
            break runs;
        }
        if Instant::now() >= completion_deadline {
            eprintln!(
                "[watch-runs] FAIL: timed out after {}s waiting for completion of: {}",
                completion_timeout.as_secs(),
                incomplete.join(", ")
            );
            return false;
        }
        thread::sleep(POLL_INTERVAL);
    };

    // Fail-closed: every run returned for an expected workflow must be
    // `success`, and every expected workflow must have at least one run.
    // Two runs disagreeing (a failure later re-run to success, or the
    // reverse) are both printed, so neither is silently the one reported.
    let mut succeeded = 0;
    for name in expected {
        let conclusions = conclusions_for(name, &runs);
        eprintln!("[watch-runs]   {name}: {}", conclusions.join(", "));
        if workflow_succeeded(name, &runs) {
            succeeded += 1;
        }
    }
    let ok = all_expected_succeeded(expected, &runs);
    eprintln!("[watch-runs] {succeeded}/{} succeeded", expected.len());
    eprintln!("[watch-runs] {}", if ok { "PASS" } else { "FAIL" });
    ok
}

/// Every conclusion string a run named `name` reported, `"none"` for a run
/// still missing a conclusion. Shared by the evidence printing and the
/// verdict so both read the same data the same way.
fn conclusions_for<'a>(name: &str, runs: &'a [RunStatus]) -> Vec<&'a str> {
    runs.iter()
        .filter(|run| run.workflow_name == name)
        .map(|run| run.conclusion.as_deref().unwrap_or("none"))
        .collect()
}

/// RFC 059 corrections handoff C3: `name` succeeded only if it has at least
/// one run **and** every run it has concluded `success` — never just the
/// first, last, or newest-looking one.
fn workflow_succeeded(name: &str, runs: &[RunStatus]) -> bool {
    let conclusions = conclusions_for(name, runs);
    !conclusions.is_empty()
        && conclusions
            .iter()
            .all(|conclusion| *conclusion == "success")
}

fn all_expected_succeeded(expected: &[String], runs: &[RunStatus]) -> bool {
    expected.iter().all(|name| workflow_succeeded(name, runs))
}

fn registration_timeout() -> Duration {
    timeout_from_env(REGISTRATION_TIMEOUT_ENV, DEFAULT_REGISTRATION_TIMEOUT)
}

fn completion_timeout() -> Duration {
    timeout_from_env(COMPLETION_TIMEOUT_ENV, DEFAULT_COMPLETION_TIMEOUT)
}

fn timeout_from_env(var: &str, default: Duration) -> Duration {
    std::env::var(var)
        .ok()
        .and_then(|value| value.parse::<u64>().ok())
        .map(Duration::from_secs)
        .unwrap_or(default)
}

/// A full 40-character hex commit SHA is required, never accepted short.
/// `gh run list --commit` silently matches zero runs on a short SHA
/// (RFC 059 S5.1 point 4) — a result a naive caller reads as "nothing
/// failed" rather than as "nothing was asked for".
fn parse_sha(args: &[String]) -> Result<String, String> {
    match args {
        [sha] if sha.len() == 40 && sha.bytes().all(|byte| byte.is_ascii_hexdigit()) => {
            Ok(sha.clone())
        }
        [sha] => Err(format!(
            "expected a full 40-character commit SHA, got `{sha}` ({} characters) — a short \
             SHA silently matches no runs in `gh run list --commit`, which would read as \
             success",
            sha.len()
        )),
        _ => Err("expected exactly one argument: the full commit SHA to watch".to_owned()),
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct RunStatus {
    workflow_name: String,
    status: String,
    conclusion: Option<String>,
}

/// Which of `expected` have no run at all in `runs` — distinguished from a
/// run that exists but has not completed, which `incomplete_runs` covers.
fn missing_registrations(expected: &[String], runs: &[RunStatus]) -> Vec<String> {
    expected
        .iter()
        .filter(|name| !runs.iter().any(|run| &run.workflow_name == *name))
        .cloned()
        .collect()
}

/// Which of `expected` have no run yet, or have at least one run whose
/// `status` is not `"completed"`. RFC 059 corrections handoff C3: checking
/// *every* run for the name, not just one, so a workflow with both a
/// finished and an in-flight run is still incomplete.
fn incomplete_runs(expected: &[String], runs: &[RunStatus]) -> Vec<String> {
    expected
        .iter()
        .filter(|name| {
            let matching: Vec<&RunStatus> = runs
                .iter()
                .filter(|run| &run.workflow_name == *name)
                .collect();
            matching.is_empty() || matching.iter().any(|run| run.status != "completed")
        })
        .cloned()
        .collect()
}

/// `gh run list --commit <sha>`, one TSV line per run via `--jq`'s own
/// `@tsv`, rather than parsing JSON in Rust: `xtask` has no JSON dependency,
/// and `gh` already renders exactly the three fields needed.
fn list_runs(sha: &str) -> Result<Vec<RunStatus>, String> {
    let output = command_stdout(
        "gh",
        &[
            "run",
            "list",
            "--commit",
            sha,
            "--json",
            "workflowName,status,conclusion",
            "--jq",
            ".[] | [.workflowName, .status, .conclusion] | @tsv",
        ],
    )
    .ok_or_else(|| {
        "`gh run list` did not run (gh missing, unauthenticated, or failed)".to_owned()
    })?;
    parse_run_list_tsv(&output)
}

fn parse_run_list_tsv(output: &str) -> Result<Vec<RunStatus>, String> {
    let mut runs = Vec::new();
    for line in output.lines() {
        if line.is_empty() {
            continue;
        }
        let mut fields = line.split('\t');
        let (Some(workflow_name), Some(status), Some(conclusion)) =
            (fields.next(), fields.next(), fields.next())
        else {
            return Err(format!("cannot parse `gh run list` output line: `{line}`"));
        };
        runs.push(RunStatus {
            workflow_name: workflow_name.to_owned(),
            status: status.to_owned(),
            conclusion: if conclusion.is_empty() {
                None
            } else {
                Some(conclusion.to_owned())
            },
        });
    }
    Ok(runs)
}

/// RFC 059 A1.3: the expected set is a fact about the workflow files, read
/// from each one's own `on.push.branches`, never a parameter. Pure over
/// `(path, source)` pairs so every branch is testable on literals; fails
/// closed if a file that does trigger on `push`/`branches:` carries no
/// `name:` to report (`gh run list` reports by name, never by filename).
fn expected_push_workflow_names(workflows: &[(String, String)]) -> Result<Vec<String>, String> {
    let mut names = Vec::new();
    for (path, source) in workflows {
        if !triggers_on_push_to_branches(source) {
            continue;
        }
        let name = workflow_name(source)
            .ok_or_else(|| format!("{path} triggers on `push`/`branches:` but has no `name:`"))?;
        names.push(name);
    }
    Ok(names)
}

fn workflow_name(source: &str) -> Option<String> {
    source
        .lines()
        .next()?
        .strip_prefix("name: ")
        .map(|name| name.trim().to_owned())
}

/// Line-based, matching `release_gate.rs`'s own established practice
/// against these same files — brittle the same way, for the same reason:
/// `xtask` has no YAML parser and `toml` is its only format dependency
/// (RFC 059 A1.3). Finds a direct-child `  push:` key under `on:`, then
/// looks for `branches:` nested under it before the next line at or above
/// that indent — which is what separates `ci.yml`'s `push: branches:
/// [main]` from `release.yml`'s `push: tags: [...]`.
fn triggers_on_push_to_branches(source: &str) -> bool {
    let lines: Vec<&str> = source.lines().collect();
    let Some(push_index) = lines.iter().position(|line| line.trim_end() == "  push:") else {
        return false;
    };
    for line in &lines[push_index + 1..] {
        if line.trim().is_empty() {
            continue;
        }
        let indent = line.len() - line.trim_start().len();
        if indent <= 2 {
            break;
        }
        if line.trim_start().starts_with("branches:") {
            return true;
        }
    }
    false
}

fn read_workflow_sources(dir: &Path) -> Result<Vec<(String, String)>, String> {
    let entries = std::fs::read_dir(dir)
        .map_err(|error| format!("cannot read {}: {error}", dir.display()))?;
    let mut workflows = Vec::new();
    for entry in entries {
        let entry = entry.map_err(|error| format!("cannot read a directory entry: {error}"))?;
        let path = entry.path();
        if path.extension().and_then(|ext| ext.to_str()) != Some("yml") {
            continue;
        }
        let source = std::fs::read_to_string(&path)
            .map_err(|error| format!("cannot read {}: {error}", path.display()))?;
        workflows.push((path.display().to_string(), source));
    }
    workflows.sort();
    Ok(workflows)
}

#[cfg(test)]
mod tests {
    use super::{
        RunStatus, all_expected_succeeded, expected_push_workflow_names, incomplete_runs,
        missing_registrations, parse_run_list_tsv, parse_sha, triggers_on_push_to_branches,
        workflow_name,
    };

    fn status(name: &str, status: &str, conclusion: Option<&str>) -> RunStatus {
        RunStatus {
            workflow_name: name.to_owned(),
            status: status.to_owned(),
            conclusion: conclusion.map(str::to_owned),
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
    fn triggers_on_push_to_branches_distinguishes_branches_from_tags() {
        let ci_shaped = "name: ci\non:\n  push:\n    branches: [main]\n  pull_request:\n";
        assert!(triggers_on_push_to_branches(ci_shaped));

        let release_shaped = "name: release\non:\n  push:\n    tags: [\"[0-9]+.[0-9]+.[0-9]+\"]\n  workflow_dispatch:\n";
        assert!(!triggers_on_push_to_branches(release_shaped));

        let workflow_run_shaped =
            "name: release page\non:\n  workflow_run:\n    workflows: [\"release\"]\n";
        assert!(!triggers_on_push_to_branches(workflow_run_shaped));
    }

    #[test]
    fn workflow_name_reads_the_first_lines_name_field() {
        assert_eq!(workflow_name("name: ci\non:\n"), Some("ci".to_owned()));
        assert_eq!(
            workflow_name("name: release page\non:\n"),
            Some("release page".to_owned())
        );
        assert_eq!(workflow_name("on:\n  push:\n"), None);
    }

    #[test]
    fn expected_push_workflow_names_matches_the_real_directory_shape() {
        let workflows = vec![
            (
                "ci.yml".to_owned(),
                "name: ci\non:\n  push:\n    branches: [main]\n  pull_request:\n  workflow_dispatch:\n"
                    .to_owned(),
            ),
            (
                "msrv.yml".to_owned(),
                "name: msrv\non:\n  push:\n    branches: [main]\n  pull_request:\n".to_owned(),
            ),
            (
                "no-std.yml".to_owned(),
                "name: no-std\non:\n  push:\n    branches: [main]\n  pull_request:\n".to_owned(),
            ),
            (
                "release.yml".to_owned(),
                "name: release\non:\n  push:\n    tags: [\"[0-9]+.[0-9]+.[0-9]+\"]\n  workflow_dispatch:\n"
                    .to_owned(),
            ),
            (
                "release-page.yml".to_owned(),
                "name: release page\non:\n  workflow_run:\n    workflows: [\"release\"]\n  workflow_dispatch:\n"
                    .to_owned(),
            ),
        ];
        let expected = expected_push_workflow_names(&workflows).unwrap();
        assert_eq!(
            expected,
            vec!["ci".to_owned(), "msrv".to_owned(), "no-std".to_owned()]
        );
    }

    #[test]
    fn expected_push_workflow_names_fails_closed_without_a_name_field() {
        let workflows = vec![(
            "mystery.yml".to_owned(),
            "on:\n  push:\n    branches: [main]\n".to_owned(),
        )];
        let error = expected_push_workflow_names(&workflows).unwrap_err();
        assert!(error.contains("mystery.yml"), "{error}");
    }

    #[test]
    fn parse_run_list_tsv_reads_three_fields_and_treats_an_empty_conclusion_as_none() {
        let output = "ci\tcompleted\tsuccess\nmsrv\tin_progress\t\n";
        let runs = parse_run_list_tsv(output).unwrap();
        assert_eq!(runs.len(), 2);
        assert_eq!(runs[0].workflow_name, "ci");
        assert_eq!(runs[0].conclusion, Some("success".to_owned()));
        assert_eq!(runs[1].workflow_name, "msrv");
        assert_eq!(runs[1].status, "in_progress");
        assert_eq!(runs[1].conclusion, None);
    }

    #[test]
    fn missing_registrations_names_only_what_has_not_appeared() {
        let expected = vec!["ci".to_owned(), "msrv".to_owned(), "no-std".to_owned()];
        let runs = vec![status("ci", "completed", Some("success"))];
        let missing = missing_registrations(&expected, &runs);
        assert_eq!(missing, vec!["msrv".to_owned(), "no-std".to_owned()]);
    }

    #[test]
    fn incomplete_runs_treats_an_absent_run_as_incomplete_not_as_success() {
        let expected = vec!["ci".to_owned(), "msrv".to_owned()];
        let mut runs = vec![status("ci", "completed", Some("success"))];
        // `msrv` has no entry at all — a zero-run result must not read as done.
        assert_eq!(incomplete_runs(&expected, &runs), vec!["msrv".to_owned()]);

        runs.push(status("msrv", "in_progress", None));
        assert_eq!(incomplete_runs(&expected, &runs), vec!["msrv".to_owned()]);

        runs[1] = status("msrv", "completed", Some("failure"));
        assert!(incomplete_runs(&expected, &runs).is_empty());
    }

    #[test]
    fn incomplete_runs_is_incomplete_when_any_of_several_runs_for_one_name_is_not_completed() {
        let expected = vec!["ci".to_owned()];
        let runs = vec![
            status("ci", "completed", Some("failure")),
            status("ci", "in_progress", None),
        ];
        assert_eq!(incomplete_runs(&expected, &runs), vec!["ci".to_owned()]);
    }

    /// RFC 059 corrections handoff C3, proof 1: two runs of one workflow
    /// disagree — a `success` and a `failure`, both `completed` — and the
    /// verdict must be FAIL regardless of which comes first in the vector
    /// `gh run list` hands back. Checked both ways so ordering cannot be
    /// what makes it pass.
    #[test]
    fn watch_fails_when_two_runs_of_one_workflow_disagree_under_either_ordering() {
        let expected = vec!["ci".to_owned()];
        let success_then_failure = vec![
            status("ci", "completed", Some("success")),
            status("ci", "completed", Some("failure")),
        ];
        assert!(
            !all_expected_succeeded(&expected, &success_then_failure),
            "success-then-failure must not read as a pass"
        );

        let failure_then_success = vec![
            status("ci", "completed", Some("failure")),
            status("ci", "completed", Some("success")),
        ];
        assert!(
            !all_expected_succeeded(&expected, &failure_then_success),
            "failure-then-success must not read as a pass either — ordering must not decide it"
        );
    }

    #[test]
    fn watch_passes_only_when_every_run_for_every_expected_name_is_success() {
        let expected = vec!["ci".to_owned(), "msrv".to_owned()];
        let all_success = vec![
            status("ci", "completed", Some("success")),
            status("msrv", "completed", Some("success")),
        ];
        assert!(all_expected_succeeded(&expected, &all_success));

        let one_missing = vec![status("ci", "completed", Some("success"))];
        assert!(
            !all_expected_succeeded(&expected, &one_missing),
            "an expected workflow with zero runs must not read as a pass"
        );
    }
}
