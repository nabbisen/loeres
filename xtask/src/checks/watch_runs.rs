//! `watch-runs` — RFC 059 S5: wait for the workflow runs a push to `main`
//! owes one commit, print every conclusion, and exit non-zero unless each
//! required workflow registered and every watched run succeeded.
//!
//! Replaces `docs/src/development.md`'s prescribed
//! `gh run watch "$(gh run list --branch main --limit 1 ...)" --exit-status`,
//! which watches only the single most recent run. On 2026-11-30 a push
//! produced `msrv` and `no-std` runs and no `ci` run at all, and that command
//! would have watched whichever run was newest and exited zero, reading a
//! missing run as a pass.
//!
//! The workflows to watch are **derived** from the workflow files, never a
//! parameter or a count, so one added later is picked up (RFC 059 A1.3).
//! A workflow with a `paths` filter is required when the watched commit, diffed
//! against its first parent, changes a listed path. Otherwise it is not
//! required, but a run that registers all the same is watched and must
//! succeed, because an earlier commit of the same push may have matched.
//!
//! **What is not detected:** a multi-commit push in which an earlier commit
//! matched a `paths` filter, the watched commit did not, and GitHub created no
//! run. Only the push knows its whole range, and this tool is given one commit.
//!
//! **Not a gate** (RFC 059 §6 non-goals): a release-procedure tool, run by
//! hand after a push, not part of `cargo xtask check`.

mod triggers;

use std::path::Path;
use std::thread;
use std::time::{Duration, Instant};

use super::util::command_stdout;
use triggers::{Expectation, changed_files, expectation, push_workflows, read_workflow_sources};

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

/// One push workflow, and what this commit makes of it.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Watched {
    name: String,
    expectation: Expectation,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct RunStatus {
    workflow_name: String,
    status: String,
    conclusion: Option<String>,
}

#[derive(Debug, PartialEq, Eq)]
struct Verdict {
    lines: Vec<String>,
    passed: bool,
}

pub fn run(args: &[String]) -> bool {
    let sha = match parse_sha(args) {
        Ok(sha) => sha,
        Err(reason) => {
            eprintln!("[watch-runs] ARGUMENTS: {reason}");
            return false;
        }
    };
    let watched = match watched_workflows(&sha) {
        Ok(watched) => watched,
        Err(reason) => {
            eprintln!("[watch-runs] {reason}");
            return false;
        }
    };
    eprintln!("[watch-runs] watching commit {sha}");
    for workflow in &watched {
        eprintln!(
            "[watch-runs]   {}: {}",
            workflow.name,
            workflow.expectation.describe()
        );
    }
    watch(&sha, &watched, registration_timeout(), completion_timeout())
}

fn watched_workflows(sha: &str) -> Result<Vec<Watched>, String> {
    let workflows = read_workflow_sources(Path::new(WORKFLOWS_DIR))
        .and_then(|sources| push_workflows(&sources))
        .map_err(|reason| format!("WORKFLOWS: {reason}"))?;
    if workflows.is_empty() {
        return Err(format!(
            "WORKFLOWS: no workflow in {WORKFLOWS_DIR} triggers on `push`/`branches:` — \
             nothing to watch, which is itself a finding, not a vacuous pass"
        ));
    }
    let changed = changed_files(sha).map_err(|reason| format!("CHANGED FILES: {reason}"))?;
    Ok(workflows
        .into_iter()
        .map(|workflow| Watched {
            expectation: expectation(&workflow, &changed),
            name: workflow.name,
        })
        .collect())
}

fn watch(
    sha: &str,
    watched: &[Watched],
    registration_timeout: Duration,
    completion_timeout: Duration,
) -> bool {
    let started = Instant::now();
    let mut runs = Vec::new();
    // RFC 059 corrections handoff C3: each poll's listing is the *complete*
    // current one, replacing whatever an earlier poll saw — never merged by
    // workflow name, which is how a superseded run could survive.
    let failure = loop {
        match list_runs(sha) {
            Ok(latest) => runs = latest,
            Err(reason) => break Some(format!("GH: {reason}")),
        }
        let elapsed = started.elapsed();
        if !still_waiting(watched, &runs, elapsed < registration_timeout) {
            break None;
        }
        if elapsed >= registration_timeout + completion_timeout {
            break Some(format!(
                "timed out after {}s with runs still incomplete",
                elapsed.as_secs()
            ));
        }
        thread::sleep(POLL_INTERVAL);
    };

    // Printed on every path out of the loop: a missing run or a timeout must
    // never hide the conclusions of the runs that did register.
    let verdict = verdict(watched, &runs);
    for line in &verdict.lines {
        eprintln!("[watch-runs] {line}");
    }
    if let Some(reason) = &failure {
        eprintln!("[watch-runs] {reason}");
    }
    let passed = verdict.passed && failure.is_none();
    eprintln!("[watch-runs] {}", if passed { "PASS" } else { "FAIL" });
    passed
}

/// Whether to poll again. While registration is open, any push workflow with
/// no run yet is waited for, required or not: one that is not required must
/// still succeed if it appears. Any registered run that is not completed is
/// waited for, however late it registered.
fn still_waiting(watched: &[Watched], runs: &[RunStatus], registration_open: bool) -> bool {
    watched.iter().any(|workflow| {
        let mut mine = runs_of(&workflow.name, runs).peekable();
        if mine.peek().is_none() {
            registration_open
        } else {
            mine.any(|run| run.status != "completed")
        }
    })
}

/// Fail-closed (RFC 059 corrections handoff C3): a workflow succeeded only if
/// it has at least one run **and** every run it has concluded `success`, never
/// just the first, last, or newest-looking one. All of them are printed, so
/// two that disagree are both seen.
fn verdict(watched: &[Watched], runs: &[RunStatus]) -> Verdict {
    let mut lines = Vec::new();
    let mut missing = Vec::new();
    let mut owed = 0;
    let mut succeeded = 0;
    for workflow in watched {
        let mine: Vec<&RunStatus> = runs_of(&workflow.name, runs).collect();
        if mine.is_empty() {
            if workflow.expectation.is_required() {
                owed += 1;
                missing.push(workflow.name.as_str());
                lines.push(format!("  {}: no run seen (required)", workflow.name));
            } else {
                lines.push(format!("  {}: no run (not required)", workflow.name));
            }
            continue;
        }
        owed += 1;
        if mine.iter().all(|run| outcome(run) == "success") {
            succeeded += 1;
        }
        let outcomes: Vec<&str> = mine.iter().map(|run| outcome(run)).collect();
        lines.push(format!("  {}: {}", workflow.name, outcomes.join(", ")));
    }
    for run in runs {
        if !watched.iter().any(|w| w.name == run.workflow_name) {
            lines.push(format!(
                "  {}: {} (not a push workflow; not part of the verdict)",
                run.workflow_name,
                outcome(run)
            ));
        }
    }
    lines.push(format!("{succeeded}/{owed} succeeded"));
    if !missing.is_empty() {
        lines.push(format!(
            "no run seen for required workflow(s): {}",
            missing.join(", ")
        ));
    }
    Verdict {
        lines,
        passed: owed > 0 && succeeded == owed,
    }
}

fn runs_of<'a>(name: &'a str, runs: &'a [RunStatus]) -> impl Iterator<Item = &'a RunStatus> {
    runs.iter().filter(move |run| run.workflow_name == name)
}

/// The conclusion, or the status of a run that has none yet.
fn outcome(run: &RunStatus) -> &str {
    run.conclusion.as_deref().unwrap_or(&run.status)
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

#[cfg(test)]
mod tests;
