//! `conformance` — RFC 013 corpus runner.

use std::fs;
use std::path::{Path, PathBuf};

use difficulty::{DifficultySummary, PathDifficulty};
use loeres::validation::{SymmetryCoverage, TrustToken, TrustedByCaller, ValidationScope};
use loeres::{
    ContiguousVectorAccess, Fault, Input, InputFault, SolveStatus, SolverError, TerminationReason,
    error_code_to_str,
};
use loeres_backend_static::array::FixedVector;
use loeres_backend_std::DenseVector;
use loeres_cluster::{
    CacheableProjectedFirstOrderProblem, CachedValidationEvidence, ClusterCancellationToken,
    ClusterExecutionContext, ClusterProjectedFirstOrderProblem,
    ClusterProjectedFirstOrderWorkspace, ClusterValidationPolicy, ModelIdentity, MutationEpoch,
    ProjectedFirstOrderConfig, ProjectedFirstOrderFiniteEvidence, ProjectedFirstOrderSolveOptions,
    ProvidedValidationEvidence, ScalarFamilyId, ValidationEvidenceCache, ValidationEvidenceKey,
    ValidationProblemClassId, ValidationSolverFamilyId, solve_projected_first_order_dyn,
    solve_projected_first_order_dyn_cached,
};
use loeres_device::config::{DeviceSolveConfig, TimingMode};
use loeres_device::problem::ProjectedFirstOrderProblem;
use loeres_device::solve::{ProjectedFirstOrderWorkspace, solve_projected_first_order};
use serde::Deserialize;

mod constrained;
mod difficulty;
/// RFC 082: what every solve computes, recorded before `0.34.0` renames the
/// calls. Retired by S4.
#[cfg(test)]
mod record;
#[cfg(test)]
mod reference;
mod spec_keys;

const CORPUS: &str = "conformance";

/// RFC 062/063/064/166's checks, which fold into every suite invocation
/// regardless of which suite ran and predate RFC 076 entirely -- shared
/// between the CLI's plain suite selection (`run`) and `check`'s own
/// composition (`run_check_composition`) so neither can drift from the
/// other's set of checks, and so RFC 076's work never has to touch what
/// these assert.
fn extra_findings_ok() -> bool {
    // RFC 062 S3: the specification-vs-corpus key assertion, moved here from
    // `#[cfg(test)]`-only so `[conformance] PASS` covers it.
    let spec_findings = spec_keys::findings();
    for finding in &spec_findings {
        eprintln!("  SPEC/CORPUS: {finding}");
    }
    // RFC 064 I6 item 4, extending RFC 058 S4's binding: the door's
    // `[problem]` grammar asserted against the constrained specification,
    // one-way.
    let door_grammar_findings = spec_keys::door_grammar_findings();
    for finding in &door_grammar_findings {
        eprintln!("  DOOR GRAMMAR: {finding}");
    }
    // RFC 063 S2: RFC 058 A6.5's symmetry-coverage invariant, moved here
    // from `#[cfg(test)]`-only for the same reason.
    let symmetry_findings = symmetry_coverage_mismatches();
    for finding in &symmetry_findings {
        eprintln!("  SYMMETRY: {finding}");
    }
    // Architect review 166 N6: the guard that closes review 165 N1 is itself
    // ungated — nothing but a stranger's own bare `cargo test` ever compiled
    // it. Run that exact invocation here instead.
    let device_guard_findings = device_feature_guard_findings();
    for finding in &device_guard_findings {
        eprintln!("  DEVICE GUARD: {finding}");
    }
    spec_findings.is_empty()
        && door_grammar_findings.is_empty()
        && symmetry_findings.is_empty()
        && device_guard_findings.is_empty()
}

/// `cargo xtask check`'s own composition: the smoke suite, then the
/// adversarial pin, under the two headers R1 added, ending in the qualified
/// verdict Amendment 1 requires. **Not reachable through `--suite`** (RFC
/// 076 R3 / review 206 N1): `--suite smoke` used to run this exact
/// composition too, because `parse_suite` mapped it onto the same path the
/// pin ran on, so there was no way to run the smoke suite alone despite the
/// usage line advertising one. `release_gate::conformance_check` calls this
/// directly instead of going through `run`'s suite parsing.
pub fn run_check_composition() -> bool {
    eprintln!("[conformance] suite: smoke");
    let smoke_ok = run_smoke();
    // Review 205 N1: the smoke block above is announced by the line just
    // printed; without a line of its own here, a reader meets smoke's full
    // closing summary and then 31 more fixtures with no announcement of what
    // they are. One header, symmetric with the one above, closes it -- not
    // the gate line, which Amendment 1 fixes.
    eprintln!("[conformance] suite: adversarial (pinned)");
    let (adversarial_ok, adversarial_findings) = run_adversarial_pinned();
    for finding in &adversarial_findings {
        eprintln!("  ADVERSARIAL PIN: {finding}");
    }
    let ok = smoke_ok && adversarial_ok && extra_findings_ok();
    let clean_pinned_fixture_count = adversarial_findings
        .is_empty()
        .then(adversarial_pinned_fixture_count);
    eprintln!(
        "[conformance] {}",
        conformance_verdict_line(ok, clean_pinned_fixture_count)
    );
    ok
}

/// The CLI entry point: selects and runs exactly one suite, named by
/// `--suite` (or `smoke` by default, matching the usage line's own
/// ordering) -- never the adversarial pin, which only `check`'s own
/// composition (`run_check_composition`, above) runs. A bare `cargo xtask
/// conformance` is therefore the same run as `--suite smoke`: the flag
/// chosen when none is given should not run more than the same flag spelled
/// out would (RFC 076 R3).
pub fn run(args: &[String]) -> bool {
    let Some(suite) = parse_suite(args) else {
        usage();
        return false;
    };
    eprintln!("[conformance] suite: {}", suite.as_str());
    let fixtures_ok = match suite {
        Suite::Smoke => run_smoke(),
        Suite::Extended | Suite::Adversarial => run_constrained_suite(suite),
    };
    let ok = fixtures_ok && extra_findings_ok();
    eprintln!("[conformance] {}", conformance_verdict_line(ok, None));
    ok
}

/// The device guard's source file and function name, named once so the
/// extractor and the error messages that name them cannot drift apart.
const DEVICE_GUARD_SOURCE: &str = "crates/loeres-device/tests/conformance_smoke.rs";
const DEVICE_GUARD_FN: &str = "fn conformance_smoke_requires_owned_arrays";

/// The cluster corpus's own test target -- unlike the device side, cluster
/// has no `owned-arrays`-shaped gap for a guard to close (review 166 §1: its
/// `default = []` crate was never exposed to review 165's N1), so there is no
/// message to extract this from. It is this gate's own fixed invocation, run
/// directly below, and the one `check_conformance_commands_documented`
/// (`doc_currency.rs`) asserts the chapter's cluster line equals.
pub(crate) const CLUSTER_GUARD_COMMAND: &str =
    "cargo test -p loeres-cluster --test conformance_smoke";

/// The command the device guard's own `panic!` message names, read out of
/// `DEVICE_GUARD_SOURCE` rather than duplicated -- the same reasoning
/// `check_sparse_index_url_documented` (`doc_currency.rs`) uses for the
/// sparse-index URL. `doc_currency`'s `check_conformance_commands_documented`
/// calls this too, so the chapter, the message and the command this gate
/// runs are three readings of the same two sources, not three copies.
pub(crate) fn device_guard_command() -> Result<String, String> {
    let source = fs::read_to_string(DEVICE_GUARD_SOURCE)
        .map_err(|error| format!("cannot read {DEVICE_GUARD_SOURCE}: {error}"))?;
    let fn_at = source.find(DEVICE_GUARD_FN).ok_or_else(|| {
        format!("{DEVICE_GUARD_SOURCE} no longer defines `{DEVICE_GUARD_FN}` -- review 165 N1's guard is gone")
    })?;
    let tail = &source[fn_at..];
    let panic_at = tail.find("panic!(").ok_or_else(|| {
        format!("{DEVICE_GUARD_SOURCE}'s `{DEVICE_GUARD_FN}` no longer calls `panic!`")
    })?;
    let close_at = tail[panic_at..].find(");").ok_or_else(|| {
        format!("{DEVICE_GUARD_SOURCE}'s `{DEVICE_GUARD_FN}` panic! call has no closing `);`")
    })?;
    let message_source = &tail[panic_at..panic_at + close_at];
    backtick_span_starting_with(message_source, "cargo test")
        .map(str::to_owned)
        .ok_or_else(|| {
            format!(
                "{DEVICE_GUARD_SOURCE}'s `{DEVICE_GUARD_FN}` message names no \
                 `` `cargo test ...` `` command"
            )
        })
}

/// Architect review 166 N6: `cargo test -p loeres-device --test
/// conformance_smoke` with no feature flag is the only invocation that ever
/// compiles `conformance_smoke_requires_owned_arrays` (review 165 N1's
/// guard) — every workspace-wide build, including this very `conformance`
/// gate's own, unifies `owned-arrays` on. So nothing short of running that
/// exact command proves the guard is still live: restoring the file-level
/// `#![cfg(feature = "owned-arrays")]` review 165 removed, or deleting the
/// guard test, would leave every other gate green.
///
/// Matching the exit status alone is not enough — review 166 measured that a
/// compile failure and a genuine test failure can share the same exit code,
/// so a gate that only checked "non-zero" would be satisfied by a broken
/// build, which is the defect this exists to catch, in miniature.
///
/// The feature-on command is read out of the guard test's own `panic!`
/// message (`device_guard_command`) and actually **run**, rather than
/// compared against a second, hardcoded copy of the same text (review 167
/// N7: a message-match against a copy taken from the same string it is
/// compared to holds by construction, whatever the command says). Running it
/// proves the command *works*, but not that it runs *this corpus* — review
/// 168 R1 measured that swapping in a working-but-wrong command
/// (`cargo test -p loeres --lib`) still passes here. That gap is closed one
/// level up, in `doc_currency`'s `check_conformance_commands_documented`,
/// which ties this function's extracted command (and `CLUSTER_GUARD_COMMAND`
/// below) to `docs/src/verification.md`'s own two fenced lines — not by
/// adding an expected fixture count here, which would be review 165 N3's
/// hardcoded-list defect over again. So a renamed test target fails *this*
/// gate (the hardcoded `DEVICE_GUARD_SOURCE`/`DEVICE_GUARD_FN` path and
/// symbol stop matching); an edited message that still runs *something* does
/// not fail this gate, but does fail `check_conformance_commands_documented`
/// once it no longer equals the chapter's fenced line (review 168 R2). The
/// no-feature invocation and its `101` stay hardcoded: that is the
/// stranger's bare invocation by definition, not something read out of the
/// message.
fn device_feature_guard_findings() -> Vec<String> {
    let mut findings = Vec::new();
    let command = match device_guard_command() {
        Ok(command) => command,
        Err(error) => {
            findings.push(error);
            return findings;
        }
    };

    let (no_feature_status, no_feature_output) =
        run_cargo(&["test", "-p", "loeres-device", "--test", "conformance_smoke"]);
    if no_feature_status != Some(101) {
        findings.push(format!(
            "`cargo test -p loeres-device --test conformance_smoke` (no features) exited {no_feature_status:?}, expected Some(101) -- the no-feature guard is not failing the way it must"
        ));
    }
    if !no_feature_output.contains(&command) {
        findings.push(format!(
            "`cargo test -p loeres-device --test conformance_smoke`'s output does not contain \
             the guard's own command text `{command}`"
        ));
    }

    // Review 167 N7: the no-feature check above compares the guard's real
    // output to a substring read out of that same guard's message, which
    // holds whatever the command says. Running the *extracted* command here,
    // instead of a second hardcoded copy of it, is what gives this gate an
    // independent source: an edited command is the one that runs, so an
    // edited command that cannot run is what makes this fail.
    findings.extend(run_and_assert_corpus_command(&command, "loeres-device"));

    // Review 168 N8/R1: the cluster side has no message to extract a command
    // from, but the chapter's cluster line must equal some invocation this
    // gate actually runs -- so run the one `CLUSTER_GUARD_COMMAND` names.
    findings.extend(run_and_assert_corpus_command(
        CLUSTER_GUARD_COMMAND,
        "loeres-cluster",
    ));

    findings
}

/// `cargo test`'s own "Running" line for `tests/conformance_smoke.rs`,
/// measured for both crates (RFC 068 §11 M2) rather than assumed: the
/// device drift command `cargo test -p loeres-device --lib` instead prints
/// `Running unittests src/lib.rs (...)`, so this string, and not an exit
/// status or a passed count, is what tells a run of the corpus apart from a
/// run of something else that merely also exits `0` with tests passing
/// (architect review 169 R3). It is cargo's own text, not a stable
/// interface (RFC 068 §13): a future cargo changing it fails this loudly,
/// for no defect of ours, and the fix is this one string -- not accepting a
/// second shape, which would reopen the hole.
///
/// It is **not** crate-specific: both `loeres-cluster` and `loeres-device`
/// name their corpus test file `tests/conformance_smoke.rs`, so this line
/// alone cannot tell a run of one crate's corpus from a run of the other's
/// (architect review 170 N3). `corpus_command_findings` below asserts the
/// crate separately, from the command's own `-p` argument.
const CORPUS_TEST_TARGET_LINE: &str = "Running tests/conformance_smoke.rs";

/// Runs `command` (its text split on whitespace, leading `cargo` dropped)
/// and delegates to `corpus_command_findings`, which holds the actual
/// assertions and is kept pure (no subprocess) so it can be unit-tested
/// against a synthetic `status`/`output` without spawning `cargo`.
fn run_and_assert_corpus_command(command: &str, expected_crate: &str) -> Vec<String> {
    let mut args: Vec<&str> = command.split_whitespace().collect();
    if args.first() == Some(&"cargo") {
        args.remove(0);
    }
    let (status, output) = run_cargo(&args);
    corpus_command_findings(command, expected_crate, status, &output)
}

/// Asserts `command` exits `0`, with a non-zero `passed` count, that its
/// output actually names the corpus's own test target, **and** that
/// `command` itself names `expected_crate` via `-p`/`--package` -- shared
/// by the device (extracted) and cluster (fixed) invocations so both are
/// held to the same standard, with no count hardcoded for either.
///
/// The third assertion (`CORPUS_TEST_TARGET_LINE`) is RFC 068 S3: a
/// coordinated edit of both the chapter's line and the guard's message to
/// another *working* `loeres-device` command (`cargo test -p loeres-device
/// --lib`) satisfied exit status and passed count alone, running 10 tests
/// and none of the twenty fixtures -- measured in architect review 169 §3.
///
/// The fourth (the crate check) is architect review 170 N3: because both
/// crates' corpora share the filename `tests/conformance_smoke.rs`, the
/// third assertion alone cannot tell them apart. Pointing the *device*
/// site at a command that actually runs `loeres-cluster`'s corpus still
/// printed `CORPUS_TEST_TARGET_LINE` and a non-zero passed count -- the
/// cluster corpus running under the device's own banner, with none of the
/// twenty device fixtures ever executing, and nothing here noticed. The
/// crate check reads the command's own `-p`/`--package` argument rather
/// than searching the command text as a substring, so a crate name that is
/// merely a prefix of another (there is no such pair in this project today,
/// but the check must not assume there never will be) cannot satisfy it.
fn corpus_command_findings(
    command: &str,
    expected_crate: &str,
    status: Option<i32>,
    output: &str,
) -> Vec<String> {
    // Architect review 172 / handoff §11 N7: matched against the stripped
    // text, not `output` as received, so this function holds even when its
    // caller did not already strip -- `run_cargo` does, but this is the
    // function the handoff's own required unit test names, with a raw
    // coloured fixture.
    let output = strip_ansi_escapes(output);
    let output = output.as_str();
    let mut findings = Vec::new();
    let args: Vec<&str> = command.split_whitespace().collect();
    let names_expected_crate = args
        .iter()
        .position(|arg| *arg == "-p" || *arg == "--package")
        .and_then(|index| args.get(index + 1))
        .is_some_and(|crate_name| *crate_name == expected_crate);
    if !names_expected_crate {
        findings.push(format!(
            "`{command}` does not pass `-p {expected_crate}` -- this corpus run is supposed to \
             prove {expected_crate}'s corpus ran, and the command names a different crate or \
             none at all (RFC 068 S3 / architect review 170 N3)"
        ));
    }
    if status != Some(0) {
        findings.push(format!("`{command}` exited {status:?}, expected Some(0)"));
    }
    match passed_count(output) {
        Some(0) | None => findings.push(format!(
            "`{command}` did not report a non-zero passed count: {}",
            output
                .lines()
                .rfind(|line| line.contains("test result:"))
                .unwrap_or("(no `test result:` line found)")
        )),
        Some(_) => {}
    }
    if !output.contains(CORPUS_TEST_TARGET_LINE) {
        findings.push(format!(
            "`{command}` ran something other than the corpus's own test target -- its output \
             names no `{CORPUS_TEST_TARGET_LINE}` line (RFC 068 S3 / architect review 169 R3): {}",
            output
                .lines()
                .find(|line| line.contains("Running"))
                .unwrap_or("(no `Running` line found)")
        ));
    }
    findings
}

/// Runs `cargo <args>` and returns `(real exit code, combined stdout+stderr)`
/// -- `Command::output()`'s own `ExitStatus`, never a shell pipe's `$?`.
///
/// Architect review 172 / handoff §11 (N7): a CI runner colourises a
/// child's output on its own, so the GitHub Actions `ci` run of this exact
/// command printed `` \x1b[1m\x1b[92m     Running\x1b[0m
/// tests/conformance_smoke.rs (...) `` -- the literal
/// `CORPUS_TEST_TARGET_LINE` occurred **zero** times, with an ANSI reset
/// sitting between the two words, and `[conformance] FAIL` on a corpus that
/// had in fact passed 28/28. Two independent lines of defence, per the
/// handoff's own split: `CARGO_TERM_COLOR=never` is set on *this* process's
/// environment, not appended to `args` -- the gate must run the command the
/// chapter documents byte for byte, which `doc-currency` asserts, so an
/// extra flag would make the gate run something undocumented. And the
/// captured output is stripped of ANSI escapes regardless, so a CI runner
/// or a future cargo that colourises anyway (the variable is cargo's own
/// convention, not a guarantee every environment honours) cannot reopen
/// this.
fn run_cargo(args: &[&str]) -> (Option<i32>, String) {
    match std::process::Command::new("cargo")
        .args(args)
        .env("CARGO_TERM_COLOR", "never")
        .output()
    {
        Ok(output) => {
            let mut combined = String::from_utf8_lossy(&output.stdout).into_owned();
            combined.push_str(&String::from_utf8_lossy(&output.stderr));
            (output.status.code(), strip_ansi_escapes(&combined))
        }
        Err(error) => (None, format!("failed to spawn cargo {args:?}: {error}")),
    }
}

/// Strips ANSI CSI escape sequences (`ESC '[' <parameter bytes> <final
/// letter>`) from `text` -- the only shape cargo's own colouriser emits,
/// e.g. `\x1b[1m`, `\x1b[92m`, `\x1b[0m`. Not a general ANSI parser (no
/// OSC/DCS handling): `run_cargo`'s only caller of this function is a
/// `cargo` subprocess, not an arbitrary terminal program.
fn strip_ansi_escapes(text: &str) -> String {
    let mut result = String::with_capacity(text.len());
    let mut chars = text.chars().peekable();
    while let Some(ch) = chars.next() {
        if ch == '\u{1b}' && chars.peek() == Some(&'[') {
            chars.next();
            for next in chars.by_ref() {
                if next.is_ascii_alphabetic() {
                    break;
                }
            }
            continue;
        }
        result.push(ch);
    }
    result
}

/// The first backtick-delimited span in `text` whose contents start with
/// `prefix`, e.g. the `` `cargo test ...` `` command inside a panic message
/// that also carries `` `owned-arrays` `` as an earlier backtick span.
fn backtick_span_starting_with<'a>(text: &'a str, prefix: &str) -> Option<&'a str> {
    let mut rest = text;
    loop {
        let start = rest.find('`')? + 1;
        let after_start = &rest[start..];
        let end = after_start.find('`')?;
        let span = &after_start[..end];
        if span.starts_with(prefix) {
            return Some(span);
        }
        rest = &after_start[end + 1..];
    }
}

/// `N` out of a `cargo test` summary's `"test result: ok. N passed; ..."` (or
/// `FAILED.`) line, the last one in the output -- the final test binary's
/// summary, not an intermediate rebuild message.
fn passed_count(output: &str) -> Option<u32> {
    let line = output.lines().rfind(|line| line.contains("test result:"))?;
    let after = line.split_once("passed")?.0;
    after
        .rsplit(|c: char| !c.is_ascii_digit())
        .find(|token| !token.is_empty())?
        .parse()
        .ok()
}

/// The per-fixture comparison, pulled out as a pure function of its two
/// real inputs (release 0.27.2 I4 / architect review 150 N1) so a test
/// can drive all four `(uses_general_objective_form, symmetry_coverage_of)`
/// combinations on literals. The prior version of `symmetry_coverage_mismatches`
/// inlined this, with two tests that between them proved the scan was
/// not vacuous but never fed it an actual mismatch — a clean result that
/// had not earned itself, which is RFC 063's own subject recurring
/// inside its own S2.
fn symmetry_coverage_mismatch(
    fixture_id: &str,
    uses_general_objective_form: bool,
    actual: Result<SymmetryCoverage, SolverError>,
) -> Option<String> {
    let expected = if uses_general_objective_form {
        SymmetryCoverage::Checked
    } else {
        SymmetryCoverage::NotApplicable
    };
    if actual == Ok(expected) {
        return None;
    }
    Some(format!(
        "{fixture_id}: objective form implies {expected:?}, symmetry_coverage_of returned {actual:?}"
    ))
}

/// RFC 058 A6.5's invariant — every diagonal-sourced fixture
/// symmetry-`NotApplicable`, every general-form one `Checked` — as
/// findings named by fixture rather than a panic, so `run()` (RFC 063 S2)
/// and the `#[cfg(test)]` assertion below check the same real predicate.
/// "It must keep failing by fixture name. A boolean here is a regression
/// even if it is green" (RFC 063 §2.3's own wording for this slice).
fn symmetry_coverage_mismatches() -> Vec<String> {
    let mut findings = Vec::new();
    for suite in ["smoke", "extended", "adversarial"] {
        let fixtures = match load_constrained_fixtures(suite) {
            Ok(fixtures) => fixtures,
            Err(e) => {
                findings.push(format!("{suite}: {e}"));
                continue;
            }
        };
        for fixture in fixtures {
            let actual = constrained::symmetry_coverage_of(&fixture);
            if let Some(finding) = symmetry_coverage_mismatch(
                &fixture.fixture_id,
                fixture.uses_general_objective_form(),
                actual,
            ) {
                findings.push(finding);
            }
        }
    }
    findings
}

fn parse_suite(args: &[String]) -> Option<Suite> {
    match args {
        [] => Some(Suite::Smoke),
        [flag, value] if flag == "--suite" => Suite::parse(value),
        _ => None,
    }
}

fn usage() {
    eprintln!("usage: cargo xtask conformance [--suite smoke|extended|adversarial]");
}

#[derive(Copy, Clone, Debug, Eq, PartialEq)]
enum Suite {
    Smoke,
    Extended,
    Adversarial,
}

impl Suite {
    fn parse(value: &str) -> Option<Self> {
        match value {
            "smoke" => Some(Self::Smoke),
            "extended" => Some(Self::Extended),
            "adversarial" => Some(Self::Adversarial),
            _ => None,
        }
    }

    fn as_str(self) -> &'static str {
        match self {
            Self::Smoke => "smoke",
            Self::Extended => "extended",
            Self::Adversarial => "adversarial",
        }
    }
}

fn run_smoke() -> bool {
    let fixtures = match load_fixtures("smoke") {
        Ok(fixtures) => fixtures,
        Err(e) => {
            eprintln!("  ! {e}");
            return false;
        }
    };
    let mut summary = Summary::default();
    let mut ok = true;
    for fixture in &fixtures {
        eprintln!("  fixture: {}", fixture.fixture_id);
        match run_fixture(fixture) {
            Ok(result) => {
                ok &= result.fixture_passed();
                summary.record(&result);
            }
            Err(e) => {
                eprintln!("    FAIL: {e}");
                ok = false;
                summary.fixtures_total += 1;
                summary.fixtures_failed += 1;
            }
        }
    }
    let constrained = match load_constrained_fixtures("smoke") {
        Ok(fixtures) => fixtures,
        Err(e) => {
            eprintln!("  ! {e}");
            return false;
        }
    };
    for fixture in &constrained {
        eprintln!("  fixture: {}", fixture.fixture_id);
        match run_constrained(fixture) {
            Ok(result) => {
                ok &= result.fixture_passed();
                summary.record(&result);
            }
            Err(e) => {
                eprintln!("    FAIL: {e}");
                ok = false;
                summary.fixtures_total += 1;
                summary.fixtures_failed += 1;
            }
        }
    }
    summary.print();
    ok
}

/// RFC 031: the `extended/` and `adversarial/` suites hold schema-3 fixtures
/// only. They are reported, not enforced: nothing in `cargo xtask check` runs
/// them, and the difficulty figures printed beside each fixture are not a pass
/// criterion.
fn run_constrained_suite(suite: Suite) -> bool {
    let fixtures = match load_constrained_fixtures(suite.as_str()) {
        Ok(fixtures) => fixtures,
        Err(e) => {
            eprintln!("  ! {e}");
            return false;
        }
    };
    let mut summary = Summary::default();
    let mut ok = true;
    for fixture in &fixtures {
        eprintln!("  fixture: {}", fixture.fixture_id);
        match run_constrained(fixture) {
            Ok(result) => {
                // RFC 076 Amendment 2 / R2: identification only, never the
                // verdict -- `--suite adversarial` keeps reporting what the
                // kernels actually did. `ok` below is still computed solely
                // from `result.fixture_passed()`, exactly as `--suite
                // extended` computes it; this suite is the only one that
                // ever calls it, since `ADVERSARIAL_PINNED_FAILURES` has
                // nothing to say about `extended`'s fixtures.
                if suite == Suite::Adversarial {
                    print_adversarial_pin_identification(&fixture.fixture_id, &result);
                }
                ok &= result.fixture_passed();
                summary.record(&result);
            }
            Err(e) => {
                eprintln!("    FAIL: {e}");
                ok = false;
                summary.fixtures_total += 1;
                summary.fixtures_failed += 1;
            }
        }
    }
    summary.print();
    ok
}

/// The three categories RFC 076 §2 measured, named once so the pin
/// comparison below and `FixtureResult::print` cannot name one differently
/// from the other. `objective_within_tolerance`, `residual_within_tolerance`,
/// `expected_failure_match` and `m0_identity` are excluded -- RFC 013 §3.6's
/// two honest placeholders among them -- because the real adversarial corpus
/// reports every one of them `not_applicable` (hence `passed()`) today, so
/// they can never appear in `ADVERSARIAL_PINNED_FAILURES` and including them
/// here would only ever compare against an empty possibility.
fn adversarial_pin_categories(result: &FixtureResult) -> [(&'static str, &CategoryResult); 3] {
    [
        ("status_match", &result.status_match),
        (
            "solution_within_tolerance",
            &result.solution_within_tolerance,
        ),
        (
            "feasibility_within_tolerance",
            &result.feasibility_within_tolerance,
        ),
    ]
}

/// RFC 076 Amendment 2 / R2: after `run_constrained(fixture)` has already
/// printed the fixture's own per-category result, name whether each
/// *failing* category is one of `ADVERSARIAL_PINNED_FAILURES` -- identifying
/// the gap `cargo xtask check`'s gate line states, without touching
/// `run_constrained_suite`'s verdict. A passing category has nothing to
/// identify: "pinned" or not is moot for a category that did not fail.
fn print_adversarial_pin_identification(fixture_id: &str, result: &FixtureResult) {
    for line in adversarial_pin_identification_lines(fixture_id, result) {
        eprintln!("    {line}");
    }
}

/// The logic `print_adversarial_pin_identification` prints, separated out so
/// it is testable without capturing `eprintln!` output -- the same split
/// `conformance_verdict_line` uses for the gate line.
fn adversarial_pin_identification_lines(fixture_id: &str, result: &FixtureResult) -> Vec<String> {
    let pinned: std::collections::BTreeSet<(&str, &str)> =
        ADVERSARIAL_PINNED_FAILURES.iter().copied().collect();
    let mut lines = Vec::new();
    for (category, outcome) in adversarial_pin_categories(result) {
        if outcome.passed() {
            continue;
        }
        if pinned.contains(&(fixture_id, category)) {
            lines.push(format!(
                "{category}: pinned expected failure (RFC 076 §4.M)"
            ));
        } else {
            lines.push(format!(
                "{category}: NOT pinned -- a new regression (RFC 076 §4.M)"
            ));
        }
    }
    lines
}

/// The distinct fixture ids `ADVERSARIAL_PINNED_FAILURES` names -- the
/// figure the gate line reports (RFC 076 S2: `PASS (5 pinned expected
/// failures)`), since a reader needs that, not the nine `(fixture,
/// category)` pairs the pin actually holds.
fn adversarial_pinned_fixture_count() -> usize {
    ADVERSARIAL_PINNED_FAILURES
        .iter()
        .map(|(fixture_id, _)| *fixture_id)
        .collect::<std::collections::BTreeSet<_>>()
        .len()
}

/// RFC 076 S1/S2: runs the adversarial suite exactly once -- printing each
/// fixture and the suite summary exactly as `run_constrained_suite` does --
/// and folds `ADVERSARIAL_PINNED_FAILURES` into the result: a failure the pin
/// does not name, or a pinned pair that now passes, both fail. Called only
/// from `run_check_composition`, so explicit `--suite adversarial` goes
/// through `run` to `run_constrained_suite` and stays reported, not enforced,
/// exactly as RFC 031 left it.
fn run_adversarial_pinned() -> (bool, Vec<String>) {
    let fixtures = match load_constrained_fixtures("adversarial") {
        Ok(fixtures) => fixtures,
        Err(e) => return (false, vec![format!("cannot load adversarial corpus: {e}")]),
    };
    let pinned: std::collections::BTreeSet<(&str, &str)> =
        ADVERSARIAL_PINNED_FAILURES.iter().copied().collect();
    let mut actual: std::collections::BTreeSet<(String, &'static str)> =
        std::collections::BTreeSet::new();
    let mut summary = Summary::default();
    let mut load_ok = true;
    for fixture in &fixtures {
        eprintln!("  fixture: {}", fixture.fixture_id);
        match run_constrained(fixture) {
            Ok(result) => {
                for (category, outcome) in adversarial_pin_categories(&result) {
                    if !outcome.passed() {
                        actual.insert((fixture.fixture_id.clone(), category));
                    }
                }
                summary.record(&result);
            }
            Err(e) => {
                eprintln!("    FAIL: {e}");
                load_ok = false;
                summary.fixtures_total += 1;
                summary.fixtures_failed += 1;
            }
        }
    }
    summary.print();
    let mut findings = Vec::new();
    for (fixture_id, category) in &actual {
        if !pinned.contains(&(fixture_id.as_str(), *category)) {
            findings.push(format!(
                "{fixture_id}/{category} fails and is not in the pinned set -- a new regression \
                 (RFC 076 S1)"
            ));
        }
    }
    for &(fixture_id, category) in &pinned {
        if !actual.contains(&(fixture_id.to_owned(), category)) {
            findings.push(format!(
                "{fixture_id}/{category} is pinned as an expected failure and now passes -- good \
                 news: narrow the pinned set deliberately, under review (RFC 076 §4)"
            ));
        }
    }
    (load_ok && findings.is_empty(), findings)
}

/// The qualified-pass form this project already uses -- `review-evidence`
/// prints `PASS (2 near-miss)` today (RFC 022 §11.4). `clean_pinned_count` is
/// `Some` only when the adversarial pin ran on this invocation (the default
/// path) and found no violation; a failing run never names the count, the
/// same precedent `review-evidence`'s own `verdict_line` sets.
fn conformance_verdict_line(ok: bool, clean_pinned_fixture_count: Option<usize>) -> String {
    match (ok, clean_pinned_fixture_count) {
        (true, Some(count)) if count > 0 => format!("PASS ({count} pinned expected failures)"),
        (true, _) => "PASS".to_owned(),
        (false, _) => "FAIL".to_owned(),
    }
}

fn load_fixtures(suite: &str) -> Result<Vec<Fixture>, String> {
    let root = corpus_root().join(suite);
    let paths = fixture_paths(&root);
    if paths.is_empty() {
        return Err(format!("no fixture TOML files found in {}", root.display()));
    }
    let mut fixtures = Vec::new();
    for path in paths {
        let src = fs::read_to_string(&path)
            .map_err(|e| format!("cannot read {}: {e}", path.display()))?;
        // The constrained contract (RFC 027 S4) has its own struct and runner.
        if fixture_contract_of(&src) == Some(FixtureContract::Constrained) {
            continue;
        }
        let fixture: Fixture =
            toml::from_str(&src).map_err(|e| format!("cannot parse {}: {e}", path.display()))?;
        fixture.validate(suite)?;
        fixtures.push(fixture);
    }
    let found = fixtures
        .iter()
        .map(|f| f.fixture_id.as_str())
        .collect::<Vec<_>>();
    for required in REQUIRED_SMOKE {
        if !found.contains(required) {
            return Err(format!("missing required smoke fixture `{required}`"));
        }
    }
    Ok(fixtures)
}

/// The three fixture contracts (RFC 058 A′). `schema_version` used to select
/// one of these by number; the number was a contract selector, not a format
/// generation (RFC 058 Amendment 1).
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq)]
#[serde(rename_all = "snake_case")]
enum FixtureContract {
    Baseline,
    Cache,
    Constrained,
}

impl FixtureContract {
    fn as_str(self) -> &'static str {
        match self {
            Self::Baseline => "baseline",
            Self::Cache => "cache",
            Self::Constrained => "constrained",
        }
    }
}

/// Just enough of a fixture to route it, without committing to either full
/// struct. An unrecognised or missing `fixture_contract` routes to neither
/// loader and is refused when the matching loader's own full deserialization
/// is attempted on it.
#[derive(Deserialize)]
struct FixtureContractPeek {
    fixture_contract: FixtureContract,
}

fn fixture_contract_of(src: &str) -> Option<FixtureContract> {
    toml::from_str::<FixtureContractPeek>(src)
        .ok()
        .map(|peek| peek.fixture_contract)
}

fn load_constrained_fixtures(suite: &str) -> Result<Vec<constrained::ConstrainedFixture>, String> {
    let root = corpus_root().join(suite);
    let mut fixtures = Vec::new();
    for path in fixture_paths(&root) {
        let src = fs::read_to_string(&path)
            .map_err(|e| format!("cannot read {}: {e}", path.display()))?;
        if fixture_contract_of(&src) != Some(FixtureContract::Constrained) {
            continue;
        }
        let fixture: constrained::ConstrainedFixture =
            toml::from_str(&src).map_err(|e| format!("cannot parse {}: {e}", path.display()))?;
        fixture.validate(suite)?;
        fixtures.push(fixture);
    }
    let found = fixtures
        .iter()
        .map(|f| f.fixture_id.as_str())
        .collect::<Vec<_>>();
    let required: &[&str] = match suite {
        "smoke" => REQUIRED_CONSTRAINED,
        "extended" => REQUIRED_EXTENDED,
        "adversarial" => REQUIRED_ADVERSARIAL,
        other => return Err(format!("unknown suite `{other}`")),
    };
    for required in required {
        if !found.contains(required) {
            return Err(format!("missing required {suite} fixture `{required}`"));
        }
    }
    Ok(fixtures)
}

fn run_constrained(fixture: &constrained::ConstrainedFixture) -> Result<FixtureResult, String> {
    let outcome = constrained::run_constrained_fixture(fixture)?;
    let mut result = FixtureResult::new(fixture.fixture_id.clone());
    result.status_match = outcome.status_match;
    result.solution_within_tolerance = outcome.solution_within_tolerance;
    result.expected_failure_match = outcome.expected_failure_match;
    result.feasibility_within_tolerance = outcome.feasibility_within_tolerance;
    result.difficulty = outcome.difficulty;
    result.print();
    Ok(result)
}

fn corpus_root() -> PathBuf {
    let from_cwd = PathBuf::from(CORPUS);
    if from_cwd.exists() {
        return from_cwd;
    }
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("xtask has a workspace parent")
        .join(CORPUS)
}

fn fixture_paths(root: &Path) -> Vec<PathBuf> {
    let mut out = Vec::new();
    let entries = match fs::read_dir(root) {
        Ok(entries) => entries,
        Err(_) => return out,
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.extension().and_then(|e| e.to_str()) == Some("toml") {
            out.push(path);
        }
    }
    out.sort();
    out
}

/// RFC 027 S4 schema-3 fixtures.
/// RFC 031: the fixtures each non-smoke suite must contain, so deleting one is a
/// failure rather than a silently smaller corpus.
const REQUIRED_EXTENDED: &[&str] = &[
    "qp-linear-12d-6-halfspaces-001",
    "qp-linear-4d-4-halfspaces-001",
    "qp-linear-5d-5-box-faces-001",
    "qp-linear-5d-5-diagonal-q-001",
    "qp-linear-5d-5-halfspaces-001",
    "qp-linear-7d-4-halfspaces-001",
];

const REQUIRED_ADVERSARIAL: &[&str] = &[
    "qp-adv-barely-feasible-3d-w1e-5-001",
    "qp-adv-barely-feasible-w1e-2-001",
    "qp-adv-barely-feasible-w1e-4-001",
    "qp-adv-barely-feasible-w1e-6-001",
    "qp-adv-barely-feasible-w1e-6-vertex-001",
    "qp-adv-box-row-after-row-2d-001",
    "qp-adv-box-row-after-row-3d-001",
    "qp-adv-box-row-cut-off-2d-001",
    "qp-adv-box-row-cut-off-3d-001",
    "qp-adv-box-row-cut-off-4d-001",
    "qp-adv-cancelling-cycle-2d-001",
    "qp-adv-cancelling-cycle-3d-001",
    "qp-adv-cancelling-opposite-rows-3d-001",
    "qp-adv-degenerate-box-all-pinned-001",
    "qp-adv-degenerate-box-mid-pinned-001",
    "qp-adv-degenerate-box-pinned-forces-row-001",
    "qp-adv-degenerate-box-two-rows-001",
    "qp-adv-ill-conditioned-3d-k100-001",
    "qp-adv-ill-conditioned-k10-001",
    "qp-adv-ill-conditioned-k100-001",
    "qp-adv-ill-conditioned-k1000-001",
    "qp-adv-parallel-3d-e0p02-001",
    "qp-adv-parallel-angle-e0p001-001",
    "qp-adv-parallel-angle-e0p002-001",
    "qp-adv-parallel-angle-e0p004-001",
    "qp-adv-parallel-angle-e0p005-001",
    "qp-adv-parallel-angle-e0p01-001",
    "qp-adv-parallel-angle-e0p02-001",
    "qp-adv-parallel-angle-e0p05-001",
    "qp-adv-parallel-angle-e0p1-001",
    "qp-adv-parallel-angle-e0p5-001",
];

/// RFC 076 S1: the adversarial suite's known, mathematically expected
/// failures, pinned per `(fixture, category)` rather than per fixture.
/// `qp-adv-parallel-angle-e0p01-001` returns a solution within tolerance of
/// the exact optimum while failing `feasibility_within_tolerance`, so
/// pinning the fixture alone would leave that category free to drift
/// unnoticed. Five fixtures -- the five smallest angles in the
/// nearly-parallel family, a monotone threshold of the geometry's
/// conditioning (RFC 076 §2) -- and nine pairs, because four of the five
/// also fail `solution_within_tolerance`. A new failure outside this set,
/// or one of these nine unexpectedly passing, both fail the check (RFC 076
/// §4): a kernel improvement must narrow this set deliberately, under
/// review, rather than let it drift.
const ADVERSARIAL_PINNED_FAILURES: &[(&str, &str)] = &[
    (
        "qp-adv-parallel-angle-e0p001-001",
        "solution_within_tolerance",
    ),
    (
        "qp-adv-parallel-angle-e0p001-001",
        "feasibility_within_tolerance",
    ),
    (
        "qp-adv-parallel-angle-e0p002-001",
        "solution_within_tolerance",
    ),
    (
        "qp-adv-parallel-angle-e0p002-001",
        "feasibility_within_tolerance",
    ),
    (
        "qp-adv-parallel-angle-e0p004-001",
        "solution_within_tolerance",
    ),
    (
        "qp-adv-parallel-angle-e0p004-001",
        "feasibility_within_tolerance",
    ),
    (
        "qp-adv-parallel-angle-e0p005-001",
        "solution_within_tolerance",
    ),
    (
        "qp-adv-parallel-angle-e0p005-001",
        "feasibility_within_tolerance",
    ),
    (
        "qp-adv-parallel-angle-e0p01-001",
        "feasibility_within_tolerance",
    ),
];

const REQUIRED_CONSTRAINED: &[&str] = &[
    "qp-linear-2d-single-active-001",
    "qp-linear-2d-vertex-001",
    "qp-linear-2d-three-halfspaces-001",
    "qp-linear-2d-review-054-001",
    "qp-linear-3d-single-001",
    "qp-linear-3d-vertex-001",
    "qp-linear-3d-symmetric-001",
    "qp-linear-2d-infeasible-001",
    "qp-linear-2d-zero-row-001",
    "qp-linear-2d-trust-skip-001",
    "qp-linear-2d-hot-loop-nan-001",
    "qp-linear-2d-general-q-001",
    "qp-linear-2d-psd-singular-discriminator-001",
    "qp-linear-2d-psd-singular-tolerance-001",
    "qp-linear-2d-psd-singular-negative-pivot-001",
];

const REQUIRED_SMOKE: &[&str] = &[
    "pfo-box-zero-coordinate-001",
    "pfo-box-converged-001",
    "pfo-box-not-converged-001",
    "pfo-box-invalid-bound-001",
    "pfo-cache-match-001",
    "pfo-cache-miss-valid-001",
    "pfo-cache-insufficient-scope-valid-001",
    "pfo-cache-stale-epoch-001",
    "pfo-cache-wrong-identity-001",
    "pfo-cache-current-iterate-nonfinite-001",
    "pfo-cache-hot-loop-numerical-domain-001",
    "pfo-cache-reject-trusted-evidence-001",
    "pfo-cache-reject-sentinel-identity-001",
];

#[derive(Clone, Debug, Deserialize)]
struct Fixture {
    fixture_contract: FixtureContract,
    fixture_id: String,
    suite: String,
    #[serde(default)]
    execution_mode: Option<String>,
    problem_class: String,
    solver_family: String,
    dimension: usize,
    scalar_family: String,
    validation_state: String,
    #[serde(default)]
    evidence_state: Option<String>,
    conformance_groups: Vec<String>,
    config: FixtureConfig,
    problem: FixtureProblem,
    expected: FixtureExpected,
    tolerance: FixtureTolerance,
    #[serde(default)]
    evidence: Option<FixtureEvidence>,
}

impl Fixture {
    fn validate(&self, suite: &str) -> Result<(), String> {
        expect_str(&self.suite, suite, &self.fixture_id, "suite")?;
        expect_str(
            &self.problem_class,
            "box_quadratic_diagonal",
            &self.fixture_id,
            "problem_class",
        )?;
        expect_str(
            &self.solver_family,
            "projected_first_order",
            &self.fixture_id,
            "solver_family",
        )?;
        expect_eq(self.dimension, 2, &self.fixture_id, "dimension")?;
        expect_str(
            &self.scalar_family,
            "float",
            &self.fixture_id,
            "scalar_family",
        )?;
        match self.fixture_contract {
            FixtureContract::Baseline => self.validate_v1()?,
            FixtureContract::Cache => self.validate_v2()?,
            FixtureContract::Constrained => {
                return Err(format!(
                    "{}: fixture_contract \"{}\" is handled by the constrained runner, not this one",
                    self.fixture_id,
                    FixtureContract::Constrained.as_str()
                ));
            }
        }
        if self.config.max_iterations == 0 {
            return Err(format!("{}: max_iterations must be > 0", self.fixture_id));
        }
        if !self.config.tolerance.is_finite() || self.config.tolerance <= 0.0 {
            return Err(format!(
                "{}: tolerance must be finite and > 0",
                self.fixture_id
            ));
        }
        if !self.config.step_scale.is_finite() || self.config.step_scale <= 0.0 {
            return Err(format!(
                "{}: step_scale must be finite and > 0",
                self.fixture_id
            ));
        }
        for (name, values) in [
            ("lower", &self.problem.lower),
            ("upper", &self.problem.upper),
            ("initial", &self.problem.initial),
            ("quadratic_diag", &self.problem.quadratic_diag),
            ("center", &self.problem.center),
        ] {
            if values.len() != self.dimension {
                return Err(format!(
                    "{}: {name} length must equal dimension",
                    self.fixture_id
                ));
            }
            if !values.iter().all(|v| v.is_finite()) && !self.non_finite_problem_field_allowed(name)
            {
                return Err(format!("{}: {name} values must be finite", self.fixture_id));
            }
        }
        if self.expected.error == "none" && !self.problem.quadratic_diag.iter().all(|v| *v > 0.0) {
            return Err(format!(
                "{}: quadratic_diag values must be positive for non-error fixtures",
                self.fixture_id
            ));
        }
        if !self.expected.solution.is_empty() && self.expected.solution.len() != self.dimension {
            return Err(format!(
                "{}: expected solution length must equal dimension",
                self.fixture_id
            ));
        }
        if !self.tolerance.solution_abs.is_finite() || self.tolerance.solution_abs < 0.0 {
            return Err(format!(
                "{}: solution_abs must be finite and >= 0",
                self.fixture_id
            ));
        }
        if !self.tolerance.solution_rel.is_finite() || self.tolerance.solution_rel < 0.0 {
            return Err(format!(
                "{}: solution_rel must be finite and >= 0",
                self.fixture_id
            ));
        }
        if self.tolerance.objective_abs.as_deref() != Some("not-applicable") {
            return Err(format!(
                "{}: objective_abs must be \"not-applicable\" for this conformance slice",
                self.fixture_id
            ));
        }
        if self.tolerance.residual_abs.as_deref() != Some("not-applicable") {
            return Err(format!(
                "{}: residual_abs must be \"not-applicable\" for this conformance slice",
                self.fixture_id
            ));
        }
        Ok(())
    }

    fn validate_v1(&self) -> Result<(), String> {
        if self.execution_mode.is_some() || self.evidence_state.is_some() || self.evidence.is_some()
        {
            return Err(format!(
                "{}: fixture_contract \"{}\" must not use execution_mode, evidence_state, or [evidence]",
                self.fixture_id,
                FixtureContract::Baseline.as_str()
            ));
        }
        expect_str(
            &self.validation_state,
            "validate-all-inputs",
            &self.fixture_id,
            "validation_state",
        )?;
        self.require_group("device-reference-smoke")?;
        self.require_group("cluster-reference-smoke")?;
        Ok(())
    }

    fn validate_v2(&self) -> Result<(), String> {
        expect_str(
            &self.validation_state,
            "respect-backend-validation-state",
            &self.fixture_id,
            "validation_state",
        )?;
        let execution_mode = self.execution_mode()?;
        let evidence_state = self.evidence_state()?;
        if self.evidence.is_some() {
            return Err(format!(
                "{}: [evidence] is reserved; derive evidence setup from evidence_state",
                self.fixture_id
            ));
        }
        self.require_group("cluster-reference-smoke")?;
        match execution_mode {
            ExecutionMode::Solve if self.expected.error == "none" => {
                self.require_group("device-reference-smoke")?;
            }
            ExecutionMode::Solve => {
                if self.expected.status != "error" || self.expected.termination != "not-applicable"
                {
                    return Err(format!(
                        "{}: fail-closed solve fixtures must use status = \"error\" and termination = \"not-applicable\"",
                        self.fixture_id
                    ));
                }
            }
            ExecutionMode::CacheInsert => {
                if self.expected.status != "not-applicable"
                    || self.expected.termination != "not-applicable"
                    || !self.expected.solution.is_empty()
                    || self.expected.error == "none"
                {
                    return Err(format!(
                        "{}: cache-insert fixtures must mark status, termination, and solution not-applicable and expect an error",
                        self.fixture_id
                    ));
                }
            }
        }
        if execution_mode == ExecutionMode::CacheInsert && !evidence_state.is_cache_insert() {
            return Err(format!(
                "{}: cache-insert execution_mode contradicts evidence_state",
                self.fixture_id
            ));
        }
        if execution_mode == ExecutionMode::Solve && evidence_state.is_cache_insert() {
            return Err(format!(
                "{}: solve execution_mode contradicts cache-insert evidence_state",
                self.fixture_id
            ));
        }
        Ok(())
    }

    fn require_group(&self, required: &str) -> Result<(), String> {
        if self.conformance_groups.iter().any(|g| g == required) {
            Ok(())
        } else {
            Err(format!(
                "{}: conformance_groups must contain `{required}`",
                self.fixture_id
            ))
        }
    }

    fn execution_mode(&self) -> Result<ExecutionMode, String> {
        let value = self.execution_mode.as_deref().unwrap_or("solve");
        ExecutionMode::parse(value)
            .ok_or_else(|| format!("{}: unknown execution_mode `{value}`", self.fixture_id))
    }

    fn evidence_state(&self) -> Result<EvidenceState, String> {
        let value = self.evidence_state.as_deref().ok_or_else(|| {
            format!(
                "{}: fixture_contract \"{}\" requires evidence_state",
                self.fixture_id,
                FixtureContract::Cache.as_str()
            )
        })?;
        EvidenceState::parse(value)
            .ok_or_else(|| format!("{}: unknown evidence_state `{value}`", self.fixture_id))
    }

    fn non_finite_problem_field_allowed(&self, name: &str) -> bool {
        matches!(
            (self.evidence_state.as_deref(), name),
            (
                Some("cached-validation-current-iterate-nonfinite"),
                "initial"
            ) | (
                Some("cached-validation-hot-loop-numerical-domain"),
                "quadratic_diag"
            )
        )
    }
}

#[derive(Clone, Debug, Deserialize)]
struct FixtureEvidence {}

#[derive(Copy, Clone, Debug, Eq, PartialEq)]
enum ExecutionMode {
    Solve,
    CacheInsert,
}

impl ExecutionMode {
    fn parse(value: &str) -> Option<Self> {
        match value {
            "solve" => Some(Self::Solve),
            "cache-insert" => Some(Self::CacheInsert),
            _ => None,
        }
    }
}

#[derive(Copy, Clone, Debug, Eq, PartialEq)]
enum EvidenceState {
    CachedValidationMatch,
    CachedValidationMiss,
    CachedValidationInsufficientScope,
    CachedValidationStaleEpoch,
    CachedValidationWrongIdentity,
    CachedValidationCurrentIterateNonfinite,
    CachedValidationHotLoopNumericalDomain,
    CacheInsertTrustedEvidence,
    CacheInsertSentinelIdentity,
}

impl EvidenceState {
    fn parse(value: &str) -> Option<Self> {
        match value {
            "cached-validation-match" => Some(Self::CachedValidationMatch),
            "cached-validation-miss" => Some(Self::CachedValidationMiss),
            "cached-validation-insufficient-scope" => Some(Self::CachedValidationInsufficientScope),
            "cached-validation-stale-epoch" => Some(Self::CachedValidationStaleEpoch),
            "cached-validation-wrong-identity" => Some(Self::CachedValidationWrongIdentity),
            "cached-validation-current-iterate-nonfinite" => {
                Some(Self::CachedValidationCurrentIterateNonfinite)
            }
            "cached-validation-hot-loop-numerical-domain" => {
                Some(Self::CachedValidationHotLoopNumericalDomain)
            }
            "cache-insert-trusted-evidence" => Some(Self::CacheInsertTrustedEvidence),
            "cache-insert-sentinel-identity" => Some(Self::CacheInsertSentinelIdentity),
            _ => None,
        }
    }

    fn is_cache_insert(self) -> bool {
        matches!(
            self,
            Self::CacheInsertTrustedEvidence | Self::CacheInsertSentinelIdentity
        )
    }
}

fn expect_eq<T: Eq + std::fmt::Display>(
    actual: T,
    expected: T,
    fixture: &str,
    field: &str,
) -> Result<(), String> {
    if actual == expected {
        Ok(())
    } else {
        Err(format!(
            "{fixture}: expected {field} = {expected}, found {actual}"
        ))
    }
}

fn expect_str(actual: &str, expected: &str, fixture: &str, field: &str) -> Result<(), String> {
    if actual == expected {
        Ok(())
    } else {
        Err(format!(
            "{fixture}: expected {field} = `{expected}`, found `{actual}`"
        ))
    }
}

#[derive(Clone, Debug, Deserialize)]
struct FixtureConfig {
    max_iterations: u32,
    tolerance: f64,
    step_scale: f64,
}

#[derive(Clone, Debug, Deserialize)]
struct FixtureProblem {
    lower: Vec<f64>,
    upper: Vec<f64>,
    initial: Vec<f64>,
    quadratic_diag: Vec<f64>,
    center: Vec<f64>,
}

#[derive(Clone, Debug, Deserialize)]
struct FixtureExpected {
    status: String,
    termination: String,
    solution: Vec<f64>,
    error: String,
}

#[derive(Clone, Debug, Deserialize)]
struct FixtureTolerance {
    solution_abs: f64,
    solution_rel: f64,
    objective_abs: Option<String>,
    residual_abs: Option<String>,
}

fn run_fixture(fixture: &Fixture) -> Result<FixtureResult, String> {
    let execution_mode = match fixture.fixture_contract {
        FixtureContract::Baseline => ExecutionMode::Solve,
        FixtureContract::Cache => fixture.execution_mode()?,
        FixtureContract::Constrained => {
            return Err("fixture must be validated before running".to_owned());
        }
    };
    let mut result = FixtureResult::new(fixture.fixture_id.clone());
    // Outer iterations per solve path, for RFC 031 difficulty reporting.
    let mut result_paths: Vec<(&'static str, Option<u32>)> = Vec::new();
    match (fixture.fixture_contract, execution_mode) {
        (FixtureContract::Baseline, ExecutionMode::Solve) => {
            let device = run_device(fixture)?;
            let cluster = run_cluster(fixture)?;
            result_paths.push(("device", device.iterations));
            result_paths.push(("cluster", cluster.iterations));
            result.status_match =
                compare_status(fixture, &[("device", &device), ("cluster", &cluster)]);
            result.solution_within_tolerance =
                compare_solution(fixture, &[("device", &device), ("cluster", &cluster)]);
            result.expected_failure_match =
                compare_failure(fixture, &[("device", &device), ("cluster", &cluster)]);
        }
        (FixtureContract::Cache, ExecutionMode::Solve) if fixture.expected.error == "none" => {
            let device = run_device(fixture)?;
            let cluster_validate_all = run_cluster(fixture)?;
            let cluster_cached = run_cluster_cached(fixture)?;
            result_paths.push(("device", device.iterations));
            result_paths.push(("cluster_validate_all", cluster_validate_all.iterations));
            result_paths.push(("cluster_cached", cluster_cached.iterations));
            result.status_match = compare_status(
                fixture,
                &[
                    ("device", &device),
                    ("cluster_validate_all", &cluster_validate_all),
                    ("cluster_cached", &cluster_cached),
                ],
            );
            result.solution_within_tolerance = compare_solution(
                fixture,
                &[
                    ("device", &device),
                    ("cluster_validate_all", &cluster_validate_all),
                    ("cluster_cached", &cluster_cached),
                ],
            );
            result.expected_failure_match = CategoryResult::NotApplicable;
        }
        (FixtureContract::Cache, ExecutionMode::Solve) => {
            let cluster_cached = run_cluster_cached(fixture)?;
            result.expected_failure_match =
                compare_failure(fixture, &[("cluster_cached", &cluster_cached)]);
        }
        (FixtureContract::Cache, ExecutionMode::CacheInsert) => {
            let insertion = run_cache_insert(fixture)?;
            result.expected_failure_match =
                compare_failure(fixture, &[("cache_insert", &insertion)]);
        }
        _ => return Err("unsupported fixture execution combination".to_owned()),
    }
    result.objective_within_tolerance = CategoryResult::NotApplicable;
    result.residual_within_tolerance = CategoryResult::NotApplicable;
    result.m0_identity = constrained::m0_identity(fixture)?;
    result.difficulty = box_only_difficulty(fixture, &result_paths);
    result.print();
    Ok(result)
}

/// Difficulty for a box-only (schema 1/2) fixture: iterations against the cap.
/// The box-only kernels have no inner projection, so cap hits and constraint
/// violation are not reported for them.
fn box_only_difficulty(
    fixture: &Fixture,
    paths: &[(&'static str, Option<u32>)],
) -> Vec<PathDifficulty> {
    paths
        .iter()
        .filter_map(|(path, iterations)| {
            Some(PathDifficulty {
                path,
                iterations: (*iterations)?,
                iteration_cap: fixture.config.max_iterations,
                cap_hits: None,
                violation: None,
                deviation: None,
                infeasibility_evidence: None,
            })
        })
        .collect()
}

#[derive(Debug)]
struct RunOutcome {
    report: Option<(SolveStatus, TerminationReason)>,
    /// Outer iterations executed (RFC 031 difficulty reporting).
    iterations: Option<u32>,
    solution: Option<[f64; 2]>,
    error: Option<SolverError>,
}

fn run_device(fixture: &Fixture) -> Result<RunOutcome, String> {
    let problem = DeviceDiagonalProblem::new(fixture)?;
    let mut x = fixed(&fixture.problem.initial)?;
    let mut workspace = ProjectedFirstOrderWorkspace::new(FixedVector::from_array([0.0, 0.0]));
    let config = DeviceSolveConfig {
        max_iterations: fixture.config.max_iterations,
        tolerance: fixture.config.tolerance,
        timing_mode: TimingMode::EarlyExitAllowed,
    };
    Ok(
        match solve_projected_first_order(&problem, &mut x, &mut workspace, &config) {
            Ok(report) => RunOutcome {
                report: Some((report.status(), report.core().termination())),
                iterations: Some(report.iterations_executed()),
                solution: Some(*array_ref(x.as_slice())?),
                error: None,
            },
            Err(error) => RunOutcome {
                report: None,
                iterations: None,
                solution: None,
                error: Some(error),
            },
        },
    )
}

fn run_cluster(fixture: &Fixture) -> Result<RunOutcome, String> {
    let problem = ClusterDiagonalProblem::new(fixture)?;
    let mut x = dense(&fixture.problem.initial)?;
    let mut workspace = ClusterProjectedFirstOrderWorkspace::new(2)
        .map_err(|e| format!("cluster workspace init failed: {e:?}"))?;
    let config = ProjectedFirstOrderConfig {
        max_iterations: fixture.config.max_iterations,
        tolerance: fixture.config.tolerance,
    };
    let ctx = ClusterExecutionContext::new(
        ClusterCancellationToken::new(),
        0,
        ClusterValidationPolicy::ValidateAllInputs,
    );
    Ok(
        match solve_projected_first_order_dyn(&problem, &mut x, &mut workspace, &config, &ctx) {
            Ok(record) => RunOutcome {
                report: Some((record.report.status(), record.report.termination())),
                iterations: Some(record.report.iterations_executed()),
                solution: Some(*array_ref(
                    x.as_contiguous()
                        .ok_or("cluster solution is not contiguous")?,
                )?),
                error: None,
            },
            Err(error) => RunOutcome {
                report: None,
                iterations: None,
                solution: None,
                error: Some(error),
            },
        },
    )
}

fn run_cluster_cached(fixture: &Fixture) -> Result<RunOutcome, String> {
    let evidence_state = fixture.evidence_state()?;
    let mut problem =
        CacheableProjectedFirstOrderProblem::new(ClusterDiagonalProblem::new(fixture)?)
            .map_err(|e| format!("cacheable problem init failed: {e:?}"))?;
    let mut cache = ValidationEvidenceCache::new();
    let mut provided = None;
    match evidence_state {
        EvidenceState::CachedValidationMatch
        | EvidenceState::CachedValidationCurrentIterateNonfinite
        | EvidenceState::CachedValidationHotLoopNumericalDomain => {
            cache
                .insert(
                    problem.projected_first_order_key(),
                    cache_evidence(ValidationScope::FINITE),
                )
                .map_err(|e| format!("cache insert setup failed: {e:?}"))?;
        }
        EvidenceState::CachedValidationMiss => {}
        EvidenceState::CachedValidationInsufficientScope => {
            cache
                .insert(
                    problem.projected_first_order_key(),
                    cache_evidence(ValidationScope::EMPTY),
                )
                .map_err(|e| format!("cache insert setup failed: {e:?}"))?;
        }
        EvidenceState::CachedValidationWrongIdentity => {
            provided = Some(ProvidedValidationEvidence {
                key: ValidationEvidenceKey {
                    model_identity: ModelIdentity::NON_CACHEABLE,
                    ..problem.projected_first_order_key()
                },
                evidence: cache_evidence(ValidationScope::FINITE),
            });
        }
        EvidenceState::CachedValidationStaleEpoch => {
            let old_key = problem.projected_first_order_key();
            problem
                .mutate(|_| Ok(()))
                .map_err(|e| format!("cacheable problem mutation setup failed: {e:?}"))?;
            provided = Some(ProvidedValidationEvidence {
                key: old_key,
                evidence: cache_evidence(ValidationScope::FINITE),
            });
        }
        EvidenceState::CacheInsertTrustedEvidence | EvidenceState::CacheInsertSentinelIdentity => {
            return Err(format!(
                "{}: evidence_state is not valid for cached solve",
                fixture.fixture_id
            ));
        }
    }

    let mut x = dense(&fixture.problem.initial)?;
    let mut workspace = ClusterProjectedFirstOrderWorkspace::new(2)
        .map_err(|e| format!("cluster workspace init failed: {e:?}"))?;
    let config = ProjectedFirstOrderConfig {
        max_iterations: fixture.config.max_iterations,
        tolerance: fixture.config.tolerance,
    };
    let ctx = ClusterExecutionContext::new(
        ClusterCancellationToken::new(),
        0,
        ClusterValidationPolicy::RespectBackendValidationState,
    );
    let options = ProjectedFirstOrderSolveOptions {
        provided_evidence: provided.as_ref(),
        cache: Some(&cache),
    };
    Ok(
        match solve_projected_first_order_dyn_cached(
            &problem,
            &mut x,
            &mut workspace,
            &config,
            &ctx,
            &options,
        ) {
            Ok(record) => RunOutcome {
                report: Some((record.report.status(), record.report.termination())),
                iterations: Some(record.report.iterations_executed()),
                solution: Some(*array_ref(
                    x.as_contiguous()
                        .ok_or("cluster cached solution is not contiguous")?,
                )?),
                error: None,
            },
            Err(error) => RunOutcome {
                report: None,
                iterations: None,
                solution: None,
                error: Some(error),
            },
        },
    )
}

fn run_cache_insert(fixture: &Fixture) -> Result<RunOutcome, String> {
    let evidence_state = fixture.evidence_state()?;
    let problem = CacheableProjectedFirstOrderProblem::new(ClusterDiagonalProblem::new(fixture)?)
        .map_err(|e| format!("cacheable problem init failed: {e:?}"))?;
    let mut cache = ValidationEvidenceCache::new();
    let (key, evidence) = match evidence_state {
        EvidenceState::CacheInsertTrustedEvidence => {
            let trust = TrustedByCaller::caller_assertion(
                ValidationScope::FINITE,
                TrustToken::new(17),
                Some("rfc017-conformance"),
            );
            (
                problem.projected_first_order_key(),
                CachedValidationEvidence {
                    model_checked_scope: ValidationScope::FINITE,
                    finite: ProjectedFirstOrderFiniteEvidence::Trusted(trust),
                },
            )
        }
        EvidenceState::CacheInsertSentinelIdentity => (
            ValidationEvidenceKey {
                model_identity: ModelIdentity::NON_CACHEABLE,
                mutation_epoch: MutationEpoch::INITIAL,
                solver_family: ValidationSolverFamilyId::ProjectedFirstOrder,
                problem_class: ValidationProblemClassId::BoxBoundFirstOrder,
                scalar_family: ScalarFamilyId::Float64,
            },
            cache_evidence(ValidationScope::FINITE),
        ),
        _ => {
            return Err(format!(
                "{}: evidence_state is not valid for cache-insert",
                fixture.fixture_id
            ));
        }
    };
    Ok(match cache.insert(key, evidence) {
        Ok(()) => RunOutcome {
            report: None,
            iterations: None,
            solution: None,
            error: None,
        },
        Err(error) => RunOutcome {
            report: None,
            iterations: None,
            solution: None,
            error: Some(error),
        },
    })
}

fn cache_evidence(scope: ValidationScope) -> CachedValidationEvidence {
    CachedValidationEvidence {
        model_checked_scope: scope,
        finite: ProjectedFirstOrderFiniteEvidence::Scanned,
    }
}

fn fixed(values: &[f64]) -> Result<FixedVector<f64, 2>, String> {
    Ok(FixedVector::from_array(*array_ref(values)?))
}

fn dense(values: &[f64]) -> Result<DenseVector<f64>, String> {
    DenseVector::from_vec(values.to_vec()).map_err(|e| format!("dense vector failed: {e:?}"))
}

fn array_ref(values: &[f64]) -> Result<&[f64; 2], String> {
    values
        .try_into()
        .map_err(|_| format!("expected 2 values, found {}", values.len()))
}

struct DeviceDiagonalProblem {
    lower: FixedVector<f64, 2>,
    upper: FixedVector<f64, 2>,
    q: [f64; 2],
    center: [f64; 2],
    step_scale: f64,
}

impl DeviceDiagonalProblem {
    fn new(fixture: &Fixture) -> Result<Self, String> {
        Ok(Self {
            lower: fixed(&fixture.problem.lower)?,
            upper: fixed(&fixture.problem.upper)?,
            q: *array_ref(&fixture.problem.quadratic_diag)?,
            center: *array_ref(&fixture.problem.center)?,
            step_scale: fixture.config.step_scale,
        })
    }
}

impl ProjectedFirstOrderProblem<f64, 2> for DeviceDiagonalProblem {
    type Bounds = FixedVector<f64, 2>;

    fn validate_boundary(&self) -> Result<(), SolverError> {
        for (&lo, &hi) in self.lower.as_slice().iter().zip(self.upper.as_slice()) {
            if !lo.is_finite() || !hi.is_finite() {
                let fault = InputFault::new(Input::LowerBound, Fault::NotFinite);
                return Err(SolverError::NonFiniteInput(fault));
            }
            if lo > hi {
                let fault = InputFault::new(Input::LowerBound, Fault::LowerAboveUpper);
                return Err(SolverError::InvalidInput(fault));
            }
        }
        Ok(())
    }

    fn lower_bound(&self) -> &Self::Bounds {
        &self.lower
    }

    fn upper_bound(&self) -> &Self::Bounds {
        &self.upper
    }

    fn step_scale(&self) -> f64 {
        self.step_scale
    }

    fn gradient_at(
        &self,
        x: &FixedVector<f64, 2>,
        grad: &mut FixedVector<f64, 2>,
    ) -> Result<(), SolverError> {
        for i in 0..2 {
            grad.as_mut_slice()[i] = self.q[i] * (x.as_slice()[i] - self.center[i]);
        }
        Ok(())
    }

    fn objective_at(&self, x: &FixedVector<f64, 2>) -> Result<f64, SolverError> {
        Ok(objective(x.as_slice(), &self.q, &self.center))
    }
}

#[derive(Clone)]
struct ClusterDiagonalProblem {
    lower: DenseVector<f64>,
    upper: DenseVector<f64>,
    q: [f64; 2],
    center: [f64; 2],
    step_scale: f64,
}

impl ClusterDiagonalProblem {
    fn new(fixture: &Fixture) -> Result<Self, String> {
        Ok(Self {
            lower: dense(&fixture.problem.lower)?,
            upper: dense(&fixture.problem.upper)?,
            q: *array_ref(&fixture.problem.quadratic_diag)?,
            center: *array_ref(&fixture.problem.center)?,
            step_scale: fixture.config.step_scale,
        })
    }
}

impl ClusterProjectedFirstOrderProblem<f64> for ClusterDiagonalProblem {
    fn dimension(&self) -> usize {
        2
    }

    fn bounds(&self) -> (&DenseVector<f64>, &DenseVector<f64>) {
        (&self.lower, &self.upper)
    }

    fn gradient_at(
        &self,
        x: &DenseVector<f64>,
        grad: &mut DenseVector<f64>,
    ) -> Result<(), SolverError> {
        let x = x
            .as_contiguous()
            .ok_or(SolverError::InternalInvariantViolation)?;
        let grad = loeres::ContiguousVectorAccessMut::as_contiguous_mut(grad)
            .ok_or(SolverError::InternalInvariantViolation)?;
        for i in 0..2 {
            grad[i] = self.q[i] * (x[i] - self.center[i]);
        }
        Ok(())
    }

    fn step_scale(&self) -> f64 {
        self.step_scale
    }
}

fn objective(x: &[f64], q: &[f64; 2], center: &[f64; 2]) -> f64 {
    let mut total = 0.0;
    for i in 0..2 {
        let diff = x[i] - center[i];
        total += 0.5 * q[i] * diff * diff;
    }
    total
}

fn compare_status(fixture: &Fixture, outcomes: &[(&str, &RunOutcome)]) -> CategoryResult {
    if fixture.expected.error != "none" {
        return CategoryResult::NotApplicable;
    }
    let expected_status = match fixture.expected.status.as_str() {
        "converged" => SolveStatus::Converged,
        "not-converged" => SolveStatus::NotConverged,
        other => return CategoryResult::Fail(format!("unknown expected status `{other}`")),
    };
    let expected_term = match fixture.expected.termination.as_str() {
        "convergence-criterion" => TerminationReason::ConvergenceCriterion,
        "iteration-cap" => TerminationReason::IterationCap,
        other => return CategoryResult::Fail(format!("unknown expected termination `{other}`")),
    };
    let expected = (expected_status, expected_term);
    for (name, outcome) in outcomes {
        match outcome.report {
            Some(report) if report == expected => {}
            Some(report) => {
                return CategoryResult::Fail(format!(
                    "{name} status={report:?}, expected=({expected_status:?}, {expected_term:?})"
                ));
            }
            None => {
                return CategoryResult::Fail(format!(
                    "expected {name} report, got error={:?}",
                    outcome.error
                ));
            }
        }
    }
    CategoryResult::Pass
}

fn compare_solution(fixture: &Fixture, outcomes: &[(&str, &RunOutcome)]) -> CategoryResult {
    if fixture.expected.status != "converged" {
        return CategoryResult::NotApplicable;
    }
    let Ok(expected) = array_ref(&fixture.expected.solution) else {
        return CategoryResult::Fail("expected solution must have dimension 2".to_owned());
    };
    let abs = fixture.tolerance.solution_abs;
    let rel = fixture.tolerance.solution_rel;
    let mut reference: Option<(&str, [f64; 2])> = None;
    for (name, outcome) in outcomes {
        let Some(solution) = outcome.solution else {
            return CategoryResult::Fail(format!("missing solution from {name}"));
        };
        for i in 0..2 {
            if !within_tolerance(solution[i], expected[i], abs, rel) {
                return CategoryResult::Fail(format!(
                    "{name} solution[{i}]={} expected={} abs={abs} rel={rel}",
                    solution[i], expected[i]
                ));
            }
        }
        if let Some((reference_name, reference_solution)) = reference {
            for i in 0..2 {
                if !within_tolerance(solution[i], reference_solution[i], abs, rel) {
                    return CategoryResult::Fail(format!(
                        "cross-path solution[{i}] {reference_name}={} {name}={} abs={abs} rel={rel}",
                        reference_solution[i], solution[i]
                    ));
                }
            }
        } else {
            reference = Some((*name, solution));
        }
    }
    CategoryResult::Pass
}

fn within_tolerance(actual: f64, expected: f64, abs: f64, rel: f64) -> bool {
    let diff = (actual - expected).abs();
    diff <= abs.max(rel * expected.abs())
}

fn compare_failure(fixture: &Fixture, outcomes: &[(&str, &RunOutcome)]) -> CategoryResult {
    if fixture.expected.error == "none" {
        return CategoryResult::NotApplicable;
    }
    let expected = match fixture.expected.error.as_str() {
        "invalid-input" => "invalid_input",
        "non-finite-input" => "non_finite_input",
        "numerical-domain" => "numerical_domain",
        other => return CategoryResult::Fail(format!("unknown expected error `{other}`")),
    };
    for (name, outcome) in outcomes {
        match outcome.error {
            Some(error) if error_code_to_str(error) == expected => {}
            Some(error) => {
                return CategoryResult::Fail(format!(
                    "{name} error={error:?}, expected={expected:?}"
                ));
            }
            None => {
                return CategoryResult::Fail(format!(
                    "expected {name} error, got report={:?}",
                    outcome.report
                ));
            }
        }
    }
    CategoryResult::Pass
}

#[derive(Clone, Debug)]
enum CategoryResult {
    Pass,
    Fail(String),
    NotApplicable,
}

impl CategoryResult {
    fn passed(&self) -> bool {
        matches!(self, Self::Pass | Self::NotApplicable)
    }

    fn label(&self) -> &'static str {
        match self {
            Self::Pass => "pass",
            Self::Fail(_) => "FAIL",
            Self::NotApplicable => "not-applicable",
        }
    }

    fn detail(&self) -> Option<&str> {
        match self {
            Self::Fail(detail) => Some(detail),
            _ => None,
        }
    }
}

#[derive(Debug)]
struct FixtureResult {
    fixture_id: String,
    status_match: CategoryResult,
    solution_within_tolerance: CategoryResult,
    expected_failure_match: CategoryResult,
    objective_within_tolerance: CategoryResult,
    residual_within_tolerance: CategoryResult,
    /// RFC 027 S4: constrained `m = 0` is identical to RFC 016 up to the sign
    /// of zero (Amendment 4, §0.4.1).
    m0_identity: CategoryResult,
    /// RFC 027 S4: the constrained kernels' returned point satisfies its own
    /// constraints (feasible fixtures), or reports a non-shrinking violation
    /// with the projection cap hit (infeasible fixtures).
    feasibility_within_tolerance: CategoryResult,
    /// RFC 031 §3.3: reported, never part of `fixture_passed`.
    difficulty: Vec<PathDifficulty>,
}

impl FixtureResult {
    fn new(fixture_id: String) -> Self {
        Self {
            fixture_id,
            status_match: CategoryResult::NotApplicable,
            solution_within_tolerance: CategoryResult::NotApplicable,
            expected_failure_match: CategoryResult::NotApplicable,
            objective_within_tolerance: CategoryResult::NotApplicable,
            residual_within_tolerance: CategoryResult::NotApplicable,
            m0_identity: CategoryResult::NotApplicable,
            feasibility_within_tolerance: CategoryResult::NotApplicable,
            difficulty: Vec::new(),
        }
    }

    fn fixture_passed(&self) -> bool {
        self.status_match.passed()
            && self.solution_within_tolerance.passed()
            && self.expected_failure_match.passed()
            && self.objective_within_tolerance.passed()
            && self.residual_within_tolerance.passed()
            && self.m0_identity.passed()
            && self.feasibility_within_tolerance.passed()
    }

    fn print(&self) {
        eprintln!(
            "    fixture result for {}: {}",
            self.fixture_id,
            if self.fixture_passed() {
                "pass"
            } else {
                "FAIL"
            }
        );
        for (name, result) in [
            ("status_match", &self.status_match),
            ("solution_within_tolerance", &self.solution_within_tolerance),
            ("expected_failure_match", &self.expected_failure_match),
            (
                "objective_within_tolerance",
                &self.objective_within_tolerance,
            ),
            ("residual_within_tolerance", &self.residual_within_tolerance),
            ("m0_identity", &self.m0_identity),
            (
                "feasibility_within_tolerance",
                &self.feasibility_within_tolerance,
            ),
        ] {
            eprintln!("    {name}: {}", result.label());
            if let Some(detail) = result.detail() {
                eprintln!("      {detail}");
            }
        }
        for path in &self.difficulty {
            eprintln!("    difficulty: {}", path.line());
        }
    }
}

#[derive(Default)]
struct Summary {
    fixtures_total: u32,
    fixtures_passed: u32,
    fixtures_failed: u32,
    status_match: CategorySummary,
    solution_within_tolerance: CategorySummary,
    expected_failure_match: CategorySummary,
    objective_within_tolerance: CategorySummary,
    residual_within_tolerance: CategorySummary,
    m0_identity: CategorySummary,
    feasibility_within_tolerance: CategorySummary,
    difficulty: DifficultySummary,
}

impl Summary {
    fn record(&mut self, result: &FixtureResult) {
        self.fixtures_total += 1;
        if result.fixture_passed() {
            self.fixtures_passed += 1;
        } else {
            self.fixtures_failed += 1;
        }
        self.status_match.record(&result.status_match);
        self.solution_within_tolerance
            .record(&result.solution_within_tolerance);
        self.expected_failure_match
            .record(&result.expected_failure_match);
        self.objective_within_tolerance
            .record(&result.objective_within_tolerance);
        self.residual_within_tolerance
            .record(&result.residual_within_tolerance);
        self.m0_identity.record(&result.m0_identity);
        self.feasibility_within_tolerance
            .record(&result.feasibility_within_tolerance);
        self.difficulty.record(&result.difficulty);
    }

    fn print(&self) {
        eprintln!(
            "  fixtures: {} total / {} passed / {} failed",
            self.fixtures_total, self.fixtures_passed, self.fixtures_failed
        );
        self.status_match.print("status_match");
        self.solution_within_tolerance
            .print("solution_within_tolerance");
        self.expected_failure_match.print("expected_failure_match");
        self.objective_within_tolerance
            .print("objective_within_tolerance");
        self.residual_within_tolerance
            .print("residual_within_tolerance");
        self.m0_identity.print("m0_identity");
        self.feasibility_within_tolerance
            .print("feasibility_within_tolerance");
        self.difficulty.print();
    }
}

#[derive(Default)]
struct CategorySummary {
    passed: u32,
    failed: u32,
    not_applicable: u32,
}

impl CategorySummary {
    fn record(&mut self, result: &CategoryResult) {
        match result {
            CategoryResult::Pass => self.passed += 1,
            CategoryResult::Fail(_) => self.failed += 1,
            CategoryResult::NotApplicable => self.not_applicable += 1,
        }
    }

    fn print(&self, name: &str) {
        eprintln!(
            "  {name}: {} passed / {} failed / {} not-applicable",
            self.passed, self.failed, self.not_applicable
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const DEVICE_OK_OUTPUT: &str = "     Running tests/conformance_smoke.rs \
        (target/debug/deps/conformance_smoke-abc123)\n\n\
        test result: ok. 20 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; \
        finished in 0.02s\n";

    const CLUSTER_OK_OUTPUT: &str = "     Running tests/conformance_smoke.rs \
        (target/debug/deps/conformance_smoke-def456)\n\n\
        test result: ok. 28 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; \
        finished in 0.03s\n";

    const LIB_DRIFT_OUTPUT: &str = "     Running unittests src/lib.rs \
        (target/debug/deps/loeres_device-abc123)\n\n\
        test result: ok. 10 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; \
        finished in 0.01s\n";

    /// Architect review 172 / handoff §11 N7's own reproduction: the
    /// literal bytes a GitHub Actions runner printed for this exact
    /// command, colourised on its own with nothing in `.github/workflows/`
    /// requesting it. `\x1b[1m\x1b[92m` bolds and greens "Running",
    /// `\x1b[0m` resets before the path -- so the uncoloured substring
    /// `Running tests/conformance_smoke.rs` occurs zero times in the raw
    /// bytes, which is exactly what made `[conformance] FAIL` on a corpus
    /// that had in fact passed 28/28.
    const COLOURED_DEVICE_OUTPUT: &str = "\x1b[1m\x1b[92m     Running\x1b[0m \
        tests/conformance_smoke.rs (target/debug/deps/conformance_smoke-abc123)\n\n\
        test result: ok. 20 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; \
        finished in 0.02s\n";

    #[test]
    fn strip_ansi_escapes_removes_cargos_own_colour_codes() {
        assert!(
            COLOURED_DEVICE_OUTPUT.contains('\u{1b}'),
            "the fixture must actually carry an escape byte, or this test and the one below \
             prove nothing -- the same trap as a `sed` that silently matches nothing"
        );
        let stripped = strip_ansi_escapes(COLOURED_DEVICE_OUTPUT);
        assert!(!stripped.contains('\u{1b}'), "{stripped:?}");
        assert!(stripped.contains(CORPUS_TEST_TARGET_LINE), "{stripped:?}");
    }

    /// Handoff §11.3 item 3, required verbatim: a sample output that is
    /// coloured, asserting `corpus_command_findings` is silent on it.
    #[test]
    fn corpus_command_findings_is_silent_on_coloured_output() {
        assert!(
            COLOURED_DEVICE_OUTPUT.contains('\u{1b}'),
            "the fixture must actually carry an escape byte, or this test proves nothing -- \
             the same trap as a `sed` that silently matches nothing"
        );
        let findings = corpus_command_findings(
            "cargo test -p loeres-device --features owned-arrays --test conformance_smoke",
            "loeres-device",
            Some(0),
            COLOURED_DEVICE_OUTPUT,
        );
        assert!(findings.is_empty(), "{findings:?}");
    }

    #[test]
    fn corpus_command_findings_is_silent_on_a_real_device_run() {
        let findings = corpus_command_findings(
            "cargo test -p loeres-device --features owned-arrays --test conformance_smoke",
            "loeres-device",
            Some(0),
            DEVICE_OK_OUTPUT,
        );
        assert!(findings.is_empty(), "{findings:?}");
    }

    #[test]
    fn corpus_command_findings_is_silent_on_a_real_cluster_run() {
        let findings = corpus_command_findings(
            "cargo test -p loeres-cluster --test conformance_smoke",
            "loeres-cluster",
            Some(0),
            CLUSTER_OK_OUTPUT,
        );
        assert!(findings.is_empty(), "{findings:?}");
    }

    /// Architect review 169 R3: a working `loeres-device` command that
    /// does not run the corpus (`--lib`, 10 unrelated library tests) must
    /// still fail -- on the test-target line, since the command does name
    /// `-p loeres-device` correctly.
    #[test]
    fn corpus_command_findings_catches_the_lib_drift() {
        let findings = corpus_command_findings(
            "cargo test -p loeres-device --lib",
            "loeres-device",
            Some(0),
            LIB_DRIFT_OUTPUT,
        );
        assert_eq!(findings.len(), 1, "{findings:?}");
        assert!(
            findings[0].contains("names no `Running tests/conformance_smoke.rs` line"),
            "{findings:?}"
        );
    }

    /// Architect review 170 N3: both crates' corpora share the filename
    /// `tests/conformance_smoke.rs`, so a command that genuinely runs
    /// `loeres-cluster`'s own 28-fixture corpus -- real exit `0`, a
    /// non-zero passed count, and the exact `CORPUS_TEST_TARGET_LINE` --
    /// must still fail when it is asked to stand in for `loeres-device`'s
    /// corpus, because it does not name `-p loeres-device`.
    #[test]
    fn corpus_command_findings_catches_cross_crate_drift() {
        let findings = corpus_command_findings(
            "cargo test -p loeres-cluster --test conformance_smoke",
            "loeres-device",
            Some(0),
            CLUSTER_OK_OUTPUT,
        );
        assert_eq!(findings.len(), 1, "{findings:?}");
        assert!(
            findings[0].contains("does not pass `-p loeres-device`"),
            "{findings:?}"
        );
    }

    #[test]
    fn corpus_command_findings_accepts_the_long_form_package_flag() {
        let findings = corpus_command_findings(
            "cargo test --package loeres-device --features owned-arrays --test conformance_smoke",
            "loeres-device",
            Some(0),
            DEVICE_OK_OUTPUT,
        );
        assert!(findings.is_empty(), "{findings:?}");
    }

    #[test]
    fn corpus_command_findings_catches_a_missing_package_flag() {
        let findings = corpus_command_findings(
            "cargo test --test conformance_smoke",
            "loeres-device",
            Some(0),
            DEVICE_OK_OUTPUT,
        );
        assert_eq!(findings.len(), 1, "{findings:?}");
        assert!(
            findings[0].contains("does not pass `-p loeres-device`"),
            "{findings:?}"
        );
    }

    #[test]
    fn corpus_command_findings_catches_a_nonzero_exit() {
        let findings = corpus_command_findings(
            "cargo test -p loeres-device --features owned-arrays --test conformance_smoke",
            "loeres-device",
            Some(101),
            DEVICE_OK_OUTPUT,
        );
        assert_eq!(findings.len(), 1, "{findings:?}");
        assert!(findings[0].contains("exited Some(101)"), "{findings:?}");
    }

    #[test]
    fn corpus_command_findings_catches_a_zero_passed_count() {
        let zero_passed = "     Running tests/conformance_smoke.rs (...)\n\n\
            test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; \
            finished in 0.00s\n";
        let findings = corpus_command_findings(
            "cargo test -p loeres-device --features owned-arrays --test conformance_smoke",
            "loeres-device",
            Some(0),
            zero_passed,
        );
        assert_eq!(findings.len(), 1, "{findings:?}");
        assert!(
            findings[0].contains("did not report a non-zero passed count"),
            "{findings:?}"
        );
    }

    #[test]
    fn smoke_fixtures_parse_and_validate() {
        let fixtures = load_fixtures("smoke").unwrap();
        assert_eq!(fixtures.len(), 13);
    }

    /// RFC 058 A′ proof R2: the partition by count, read from the real corpus
    /// rather than assumed — A′'s churn is nominal, so a fixture that quietly
    /// changed contract would still pass a green suite otherwise.
    #[test]
    fn the_contract_partition_matches_the_real_corpus() {
        let mut counts: std::collections::BTreeMap<&'static str, u32> =
            std::collections::BTreeMap::new();
        for suite in ["smoke", "extended", "adversarial"] {
            for path in fixture_paths(&corpus_root().join(suite)) {
                let src = fs::read_to_string(&path).unwrap();
                let contract = fixture_contract_of(&src).unwrap_or_else(|| {
                    panic!("{}: no recognizable fixture_contract", path.display())
                });
                *counts.entry(contract.as_str()).or_insert(0) += 1;
            }
        }
        assert_eq!(counts.get("baseline").copied().unwrap_or(0), 4);
        assert_eq!(counts.get("cache").copied().unwrap_or(0), 9);
        assert_eq!(counts.get("constrained").copied().unwrap_or(0), 52);
        assert_eq!(counts.values().sum::<u32>(), 65);
    }

    /// RFC 058 S2 proof, freeze item 5 as RFC 058 Amendment 6 restates it:
    /// baseline/cache fixtures are always diagonal-sourced by construction
    /// (no general-form key exists for them), and every constrained fixture
    /// in the corpus is diagonal-sourced **except the general-form fixtures
    /// Amendment 6 and RFC 061 S5/S5.1/Amendment 3 A3.1 authorize** — so the
    /// invariant is that every diagonal-sourced fixture is
    /// symmetry-`NotApplicable`, every general-form fixture is `Checked`,
    /// and the general-form set has exactly the four members those
    /// authorizations license: Amendment 6's correlated-`Q` fixture, RFC
    /// 061's singular-discriminator and singular-tolerance fixtures, and
    /// Amendment 3's singular-negative-pivot fixture (all PSD and singular,
    /// so still non-diagonal by construction — a diagonal `Q` cannot be
    /// rank-deficient off a coordinate axis). Asserting the total alone (65)
    /// would pass even if the wrong fixtures were `Checked`; asserting the
    /// split (61 / 4) is what actually proves S1's translation reached the
    /// corpus for all of them.
    ///
    /// RFC 063 S2: the per-fixture half of this invariant (every fixture's
    /// real `symmetry_coverage_of` against what its objective form
    /// implies) is also held by `symmetry_coverage_mismatches()`, called
    /// from `run()` — so `[conformance] PASS` covers it, not only `cargo
    /// test`. The corpus-shape counts below (4 / 61 / 65) stay test-only;
    /// they pin this corpus's composition, not the invariant itself.
    #[test]
    fn every_fixture_in_the_corpus_has_the_symmetry_coverage_its_objective_form_implies() {
        use loeres::validation::SymmetryCoverage;

        let baseline_and_cache = load_fixtures("smoke").unwrap().len();
        let mut general_form = 0u32;
        let mut diagonal_sourced = 0u32;
        for suite in ["smoke", "extended", "adversarial"] {
            for fixture in load_constrained_fixtures(suite).unwrap() {
                let expected = if fixture.uses_general_objective_form() {
                    general_form += 1;
                    SymmetryCoverage::Checked
                } else {
                    diagonal_sourced += 1;
                    SymmetryCoverage::NotApplicable
                };
                // RFC 058 A6.5: the implication actually checked, per fixture
                // — not merely that the forms were counted (RFC 062 S4). A
                // fixture whose real `symmetry_coverage_of` disagrees with
                // what its own objective form implies fails by name, not as
                // part of a total two fixtures moving in opposite
                // directions could still pass.
                assert_eq!(
                    constrained::symmetry_coverage_of(&fixture),
                    Ok(expected),
                    "{}: objective form implies {expected:?}",
                    fixture.fixture_id
                );
            }
        }
        assert_eq!(
            general_form, 4,
            "RFC 058 Amendment 6, RFC 061 S5/S5.1 and RFC 061 Amendment 3 A3.1 together \
             authorize exactly four general-form fixtures"
        );
        assert_eq!(baseline_and_cache as u32 + diagonal_sourced, 61);
        assert_eq!(
            baseline_and_cache as u32 + diagonal_sourced + general_form,
            65
        );
    }

    /// RFC 063 S2: `symmetry_coverage_mismatches()` is clean over the real
    /// corpus — the same conclusion the panicking test above reaches, now
    /// reachable from `run()`. Guarded against the "examined nothing,
    /// reported zero" failure mode (RFC 063 fact 5/S3 item 5): a clean,
    /// empty result is worth nothing unless fixtures were actually
    /// visited, so this also pins the visited count — to **52**, the
    /// "constrained" contract total this scan actually reaches, not the
    /// 65-fixture whole corpus (release 0.27.2 I7: a prior version of
    /// this comment said 65, three lines above its own `assert_eq!(52,
    /// ...)` and the inline comment explaining why 52 is correct — RFC
    /// 063's own defect class, inside RFC 063's own implementation).
    #[test]
    fn symmetry_coverage_mismatches_is_empty_and_the_scan_was_not_vacuous() {
        let mut visited = 0usize;
        for suite in ["smoke", "extended", "adversarial"] {
            visited += load_constrained_fixtures(suite).unwrap().len();
        }
        // The "constrained" contract total (52), not the 65-fixture whole
        // corpus — `load_constrained_fixtures` never visits the
        // baseline/cache fixtures `load_fixtures` does.
        assert_eq!(visited, 52, "the scan visited an unexpected fixture count");
        let findings = symmetry_coverage_mismatches();
        assert!(findings.is_empty(), "{findings:?}");
    }

    /// Release 0.27.2 I4 / architect review 150 N1: the two tests above
    /// prove the scan is not vacuous, but neither ever feeds it a real
    /// mismatch, so a swallowed branch or an inverted comparison inside
    /// `symmetry_coverage_mismatch` would still read `[conformance] PASS`.
    /// All four `(uses_general_objective_form, symmetry_coverage_of)`
    /// combinations, driven on literals: two agree and produce nothing,
    /// two disagree and must fire, each naming the fixture.
    #[test]
    fn symmetry_coverage_mismatch_fires_on_exactly_the_two_wrong_combinations() {
        assert!(
            symmetry_coverage_mismatch(
                "general-correctly-checked",
                true,
                Ok(SymmetryCoverage::Checked)
            )
            .is_none()
        );
        assert!(
            symmetry_coverage_mismatch(
                "diagonal-correctly-not-applicable",
                false,
                Ok(SymmetryCoverage::NotApplicable)
            )
            .is_none()
        );

        let wrong_not_applicable = symmetry_coverage_mismatch(
            "general-wrongly-not-applicable",
            true,
            Ok(SymmetryCoverage::NotApplicable),
        );
        assert!(wrong_not_applicable.is_some());
        assert!(
            wrong_not_applicable
                .unwrap()
                .contains("general-wrongly-not-applicable"),
            "a finding must name the fixture it is about"
        );

        let wrong_checked = symmetry_coverage_mismatch(
            "diagonal-wrongly-checked",
            false,
            Ok(SymmetryCoverage::Checked),
        );
        assert!(wrong_checked.is_some());
        assert!(
            wrong_checked.unwrap().contains("diagonal-wrongly-checked"),
            "a finding must name the fixture it is about"
        );
    }

    /// RFC 058 A′ proof R1: a fixture declaring `fixture_contract = "cache"`
    /// but carrying constrained-shaped `[problem]` content (`constraint_matrix`,
    /// `constraint_rhs`) and top-level fields (`constraints`, `variant`) must not
    /// be claimed by the constrained runner, and must be refused by the
    /// baseline/cache runner on contract grounds, naming the contract.
    #[test]
    fn a_mis_contracted_fixture_is_refused_on_contract_grounds_not_claimed_elsewhere() {
        let src = r#"
fixture_contract = "cache"
fixture_id = "scratch-r1-contract-mismatch"
suite = "smoke"
problem_class = "box_quadratic_diagonal"
solver_family = "projected_first_order"
dimension = 2
scalar_family = "float"
validation_state = "respect-backend-validation-state"
conformance_groups = ["cluster-reference-smoke"]
constraints = 1
variant = "solve"

[config]
max_iterations = 4
tolerance = 0.000001
step_scale = 1.0

[problem]
lower = [-1.0, -1.0]
upper = [1.0, 1.0]
initial = [0.0, 0.0]
quadratic_diag = [1.0, 1.0]
center = [0.25, -0.5]
constraint_matrix = [1.0, 1.0]
constraint_rhs = [1.0]

[expected]
status = "error"
termination = "not-applicable"
solution = []
error = "invalid-input"

[tolerance]
solution_abs = 0.00001
solution_rel = 0.00001
objective_abs = "not-applicable"
residual_abs = "not-applicable"
"#;
        // Not claimed by the constrained runner: its routing predicate is the
        // declared contract, not the shape of the content.
        assert_ne!(fixture_contract_of(src), Some(FixtureContract::Constrained));
        // Refused by the baseline/cache runner, on contract grounds.
        let fixture: Fixture = toml::from_str(src).unwrap();
        let err = fixture
            .validate("smoke")
            .expect_err("a cache fixture missing evidence_state must be refused");
        assert!(
            err.contains("cache"),
            "refusal does not name the contract: {err}"
        );
    }

    #[test]
    fn constrained_fixtures_parse_validate_and_all_pass() {
        let fixtures = load_constrained_fixtures("smoke").unwrap();
        assert_eq!(fixtures.len(), REQUIRED_CONSTRAINED.len());
        for fixture in &fixtures {
            assert!(
                run_constrained(fixture).unwrap().fixture_passed(),
                "{} failed",
                fixture.fixture_id
            );
        }
    }

    #[test]
    fn a_wrong_expected_solution_fails_a_constrained_fixture() {
        let mut fixture = load_constrained_fixtures("smoke")
            .unwrap()
            .into_iter()
            .find(|f| f.fixture_id == "qp-linear-2d-vertex-001")
            .unwrap();
        fixture.expected_solution_for_test(vec![1.0, 0.75]);
        assert!(!run_constrained(&fixture).unwrap().fixture_passed());
    }

    /// RFC 031: the extended suite is parsed, validated and run by the same
    /// runner, and every fixture in it passes.
    #[test]
    fn the_extended_suite_parses_validates_and_passes() {
        let fixtures = load_constrained_fixtures("extended").unwrap();
        assert_eq!(fixtures.len(), REQUIRED_EXTENDED.len());
        for fixture in &fixtures {
            assert!(
                run_constrained(fixture).unwrap().fixture_passed(),
                "{} failed",
                fixture.fixture_id
            );
        }
    }

    /// RFC 031: the adversarial suite is parsed, validated and **run** by the same
    /// runner. It is not asserted to pass: an adversarial fixture the kernel fails
    /// is a finding for the architect, not something a test hides (RFC 031 §5).
    #[test]
    fn the_adversarial_suite_parses_validates_and_runs() {
        let fixtures = load_constrained_fixtures("adversarial").unwrap();
        assert_eq!(fixtures.len(), REQUIRED_ADVERSARIAL.len());
        // The infeasible fixtures re-run at ten times the sweep cap, which is
        // slow at these caps; `--suite adversarial` runs them.
        for fixture in fixtures.iter().filter(|f| f.variant == "solve") {
            let result = run_constrained(fixture);
            assert!(result.is_ok(), "{}: {result:?}", fixture.fixture_id);
        }
    }

    /// RFC 076 §2/S1: the pin names exactly nine `(fixture, category)` pairs
    /// across exactly five fixtures -- the measured shape, frozen so an edit
    /// to the constant that silently drops or duplicates a pair is caught
    /// here rather than only by a `check` run against the real corpus.
    #[test]
    fn adversarial_pinned_failures_is_nine_pairs_across_five_fixtures() {
        assert_eq!(ADVERSARIAL_PINNED_FAILURES.len(), 9);
        let distinct_pairs: std::collections::BTreeSet<_> =
            ADVERSARIAL_PINNED_FAILURES.iter().copied().collect();
        assert_eq!(
            distinct_pairs.len(),
            9,
            "a duplicate pair would under-report the true pinned count"
        );
        assert_eq!(adversarial_pinned_fixture_count(), 5);
    }

    /// Every pinned category is one `adversarial_pin_categories` actually
    /// reports -- a pair naming a fourth category could never be matched by
    /// either direction of `run_adversarial_pinned`'s comparison and would
    /// silently stop discriminating.
    #[test]
    fn every_pinned_category_name_is_one_adversarial_pin_categories_reports() {
        let reported: std::collections::BTreeSet<&str> = [
            "status_match",
            "solution_within_tolerance",
            "feasibility_within_tolerance",
        ]
        .into_iter()
        .collect();
        for (fixture_id, category) in ADVERSARIAL_PINNED_FAILURES {
            assert!(
                reported.contains(category),
                "{fixture_id}/{category} names a category the pin comparison never sees"
            );
        }
    }

    /// RFC 076 S2: the qualified-pass form, and the precedent it follows --
    /// `review-evidence`'s own `verdict_line` never names its near-miss count
    /// on a failing run either (`verdict_line_on_a_failure_with_a_near_miss_
    /// still_names_only_the_blocking_findings`).
    #[test]
    fn conformance_verdict_line_names_the_count_only_on_a_clean_pass() {
        assert_eq!(
            conformance_verdict_line(true, Some(5)),
            "PASS (5 pinned expected failures)"
        );
        assert_eq!(conformance_verdict_line(true, None), "PASS");
        assert_eq!(conformance_verdict_line(true, Some(0)), "PASS");
        assert_eq!(conformance_verdict_line(false, Some(5)), "FAIL");
        assert_eq!(conformance_verdict_line(false, None), "FAIL");
    }

    /// RFC 076 Amendment 2 / R2: `--suite adversarial` names a failing pinned
    /// category as pinned, in the order `adversarial_pin_categories` reports
    /// it (`status_match`, `solution_within_tolerance`,
    /// `feasibility_within_tolerance`) -- `status_match` passes on every real
    /// pinned fixture, so this exercises the other two.
    #[test]
    fn adversarial_pin_identification_lines_names_pinned_failures() {
        let mut result = FixtureResult::new("qp-adv-parallel-angle-e0p001-001".to_owned());
        result.status_match = CategoryResult::Pass;
        result.solution_within_tolerance = CategoryResult::Fail("x".to_owned());
        result.feasibility_within_tolerance = CategoryResult::Fail("y".to_owned());
        assert_eq!(
            adversarial_pin_identification_lines("qp-adv-parallel-angle-e0p001-001", &result),
            vec![
                "solution_within_tolerance: pinned expected failure (RFC 076 §4.M)".to_owned(),
                "feasibility_within_tolerance: pinned expected failure (RFC 076 §4.M)".to_owned(),
            ]
        );
    }

    /// A failure outside the pinned set is named as a new regression, not as
    /// pinned -- the direction S3's proof 2 exercises against the real
    /// command by removing a pair from the constant.
    #[test]
    fn adversarial_pin_identification_lines_names_an_unpinned_failure_as_a_new_regression() {
        let mut result = FixtureResult::new("qp-adv-parallel-angle-e0p02-001".to_owned());
        result.solution_within_tolerance = CategoryResult::Fail("x".to_owned());
        assert_eq!(
            adversarial_pin_identification_lines("qp-adv-parallel-angle-e0p02-001", &result),
            vec![
                "solution_within_tolerance: NOT pinned -- a new regression (RFC 076 §4.M)"
                    .to_owned()
            ]
        );
    }

    /// A passing or not-applicable category has nothing to identify, pinned
    /// or not, and is silent -- so a clean fixture's successful run (most of
    /// the 26 non-pinned adversarial fixtures) prints nothing extra at all.
    #[test]
    fn adversarial_pin_identification_lines_is_silent_on_a_passing_category() {
        let mut result = FixtureResult::new("qp-adv-ill-conditioned-k10-001".to_owned());
        result.status_match = CategoryResult::Pass;
        result.solution_within_tolerance = CategoryResult::Pass;
        result.feasibility_within_tolerance = CategoryResult::NotApplicable;
        assert_eq!(
            adversarial_pin_identification_lines("qp-adv-ill-conditioned-k10-001", &result),
            Vec::<String>::new()
        );
    }

    /// RFC 031 §3.3: difficulty is reported beside a fixture and is never part of
    /// its verdict. The smoke infeasible fixture hits its projection cap on every
    /// outer iteration and still passes; absurd figures do not change a verdict.
    #[test]
    fn difficulty_is_reported_and_never_decides_the_verdict() {
        let fixture = load_constrained_fixtures("smoke")
            .unwrap()
            .into_iter()
            .find(|f| f.fixture_id == "qp-linear-2d-infeasible-001")
            .unwrap();
        let mut result = run_constrained(&fixture).unwrap();
        assert!(result.fixture_passed());
        assert_eq!(result.difficulty.len(), 2, "device and cluster");
        for path in &result.difficulty {
            assert!(path.cap_hits.is_some_and(|hits| hits > 0), "{path:?}");
            assert!(path.violation.is_some_and(|v| v >= 0.5), "{path:?}");
            assert!(path.iterations > 0 && path.iteration_cap == 5000);
        }
        for path in &mut result.difficulty {
            path.cap_hits = Some(u32::MAX);
            path.violation = Some(f64::MAX);
            path.iterations = u32::MAX;
        }
        assert!(result.fixture_passed());
    }

    /// The zero-coordinate fixture is where raw `to_bits()` would report a
    /// difference the RFC 027 §0.4.1 rule deliberately ignores.
    #[test]
    fn the_zero_coordinate_fixture_passes_m0_identity() {
        let fixtures = load_fixtures("smoke").unwrap();
        let fixture = fixtures
            .iter()
            .find(|f| f.fixture_id == "pfo-box-zero-coordinate-001")
            .unwrap();
        let result = run_fixture(fixture).unwrap();
        assert!(matches!(result.m0_identity, CategoryResult::Pass));
        assert!(result.fixture_passed());
    }

    #[test]
    fn every_solve_fixture_is_checked_for_m0_identity() {
        let fixtures = load_fixtures("smoke").unwrap();
        let mut checked = 0;
        for fixture in &fixtures {
            let result = run_fixture(fixture).unwrap();
            match result.m0_identity {
                CategoryResult::Pass => checked += 1,
                CategoryResult::NotApplicable => {
                    assert_eq!(fixture.execution_mode.as_deref(), Some("cache-insert"));
                }
                CategoryResult::Fail(ref detail) => panic!("{}: {detail}", fixture.fixture_id),
            }
        }
        assert_eq!(checked, 11);
    }

    #[test]
    fn converged_fixture_passes() {
        let fixtures = load_fixtures("smoke").unwrap();
        let fixture = fixtures
            .iter()
            .find(|f| f.fixture_id == "pfo-box-converged-001")
            .unwrap();
        assert!(run_fixture(fixture).unwrap().fixture_passed());
    }

    #[test]
    fn invalid_bound_fixture_compares_structured_error() {
        let fixtures = load_fixtures("smoke").unwrap();
        let fixture = fixtures
            .iter()
            .find(|f| f.fixture_id == "pfo-box-invalid-bound-001")
            .unwrap();
        let result = run_fixture(fixture).unwrap();
        assert!(matches!(
            result.expected_failure_match,
            CategoryResult::Pass
        ));
    }

    #[test]
    fn rfc017_cache_match_fixture_passes() {
        let fixtures = load_fixtures("smoke").unwrap();
        let fixture = fixtures
            .iter()
            .find(|f| f.fixture_id == "pfo-cache-match-001")
            .unwrap();
        assert!(run_fixture(fixture).unwrap().fixture_passed());
    }

    #[test]
    fn rfc017_cache_insert_fixture_checks_structured_error() {
        let fixtures = load_fixtures("smoke").unwrap();
        let fixture = fixtures
            .iter()
            .find(|f| f.fixture_id == "pfo-cache-reject-sentinel-identity-001")
            .unwrap();
        let result = run_fixture(fixture).unwrap();
        assert!(matches!(
            result.expected_failure_match,
            CategoryResult::Pass
        ));
    }

    #[test]
    fn schema_v1_rejects_evidence_state() {
        let mut fixture = inline_fixture(
            r#"
fixture_contract = "baseline"
fixture_id = "schema-v1-evidence"
suite = "smoke"
execution_mode = "solve"
problem_class = "box_quadratic_diagonal"
solver_family = "projected_first_order"
dimension = 2
scalar_family = "float"
validation_state = "validate-all-inputs"
evidence_state = "cached-validation-match"
conformance_groups = ["device-reference-smoke", "cluster-reference-smoke"]
"#,
        );
        fixture.evidence = None;
        assert!(fixture.validate("smoke").is_err());
    }

    #[test]
    fn schema_v2_requires_valid_evidence_state() {
        let fixture = inline_fixture(
            r#"
fixture_contract = "cache"
fixture_id = "schema-v2-missing-evidence"
suite = "smoke"
execution_mode = "solve"
problem_class = "box_quadratic_diagonal"
solver_family = "projected_first_order"
dimension = 2
scalar_family = "float"
validation_state = "respect-backend-validation-state"
conformance_groups = ["cluster-reference-smoke"]
"#,
        );
        assert!(fixture.validate("smoke").is_err());
    }

    #[test]
    fn schema_v2_rejects_execution_mode_contradiction() {
        let fixture = inline_fixture(
            r#"
fixture_contract = "cache"
fixture_id = "schema-v2-contradiction"
suite = "smoke"
execution_mode = "cache-insert"
problem_class = "box_quadratic_diagonal"
solver_family = "projected_first_order"
dimension = 2
scalar_family = "float"
validation_state = "respect-backend-validation-state"
evidence_state = "cached-validation-match"
conformance_groups = ["cluster-reference-smoke"]
"#,
        );
        assert!(fixture.validate("smoke").is_err());
    }

    fn inline_fixture(header: &str) -> Fixture {
        let src = format!(
            r#"{header}

[config]
max_iterations = 4
tolerance = 0.000001
step_scale = 1.0

[problem]
lower = [-1.0, -1.0]
upper = [1.0, 1.0]
initial = [0.0, 0.0]
quadratic_diag = [1.0, 1.0]
center = [0.25, -0.5]

[expected]
status = "error"
termination = "not-applicable"
solution = []
error = "invalid-input"

[tolerance]
solution_abs = 0.00001
solution_rel = 0.00001
objective_abs = "not-applicable"
residual_abs = "not-applicable"
"#
        );
        toml::from_str(&src).unwrap()
    }
}
