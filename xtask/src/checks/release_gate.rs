//! RFC 010 developer aggregate and RFC 019 release-candidate orchestration.

use std::env;
use std::path::{Component, Path};
use std::process::Command;

use super::{
    basic, bench_baseline, check_rfcs, conformance, differential, doc_build, doc_currency,
    examples, feature_matrix, link_audit, no_std, panic_audit, public_api, published_metadata,
    review_evidence, size_budget, supply_chain, target_profiles, unsafe_audit, zero_bleed,
};

mod package;

/// The single reviewed remote to which a canonical tag may be published
/// (RFC 021 §7 "authoritative release remote"; retained by RFC 024).
///
/// Changing this value is an architecture-reviewed governance change, not a
/// routine refactor: RFC 021 §7 required ambiguity about the release remote
/// to fail closed, and moving this out of reviewed metadata into a tracked
/// code constant (RFC 024) preserves that only if edits to it get the same
/// review weight as any other release-governance change.
const AUTHORITATIVE_REMOTE: &str = "origin";

pub fn run_developer() -> bool {
    run_developer_named("check")
}

/// Run the complete non-publishing RFC 019 release-candidate gate.
pub fn run_release(args: &[String]) -> bool {
    eprintln!("[release-gate] RFC 019 candidate preconditions");
    let mode = match parse_release_mode(args) {
        Ok(mode) => mode,
        Err(error) => {
            eprintln!("  ARGUMENTS: {error}");
            eprintln!("[release-gate] FAIL (invalid invocation)");
            return false;
        }
    };
    let candidate = match release_preflight(&mode) {
        Ok(candidate) => candidate,
        Err(error) => {
            eprintln!("  {error}");
            eprintln!("[release-gate] FAIL (candidate preconditions not established)");
            return false;
        }
    };

    if !run_candidate_suite(Path::new("."), "source-tree") {
        eprintln!("[release-gate] FAIL (source-tree suite)");
        return false;
    }

    match package::certify(&candidate) {
        Ok(evidence) => {
            eprintln!("[release-gate] evidence: {}", evidence.display());
            eprintln!("[release-gate] PASS (non-publishing candidate evidence)");
            true
        }
        Err(error) => {
            eprintln!("[release-gate] PACKAGE/CLEAN EXTRACTION: {error}");
            eprintln!("[release-gate] FAIL");
            false
        }
    }
}

fn run_candidate_suite(root: &Path, name: &str) -> bool {
    eprintln!("[release-gate:{name}] complete applicable suite");
    let commands: &[(&str, &str, &[&str])] = &[
        (
            "fmt",
            "cargo",
            &["+stable", "fmt", "--all", "--", "--check"],
        ),
        (
            "clippy",
            "cargo",
            &[
                "+stable",
                "clippy",
                "--workspace",
                "--all-features",
                "--all-targets",
                "--",
                "-D",
                "warnings",
            ],
        ),
        (
            "test",
            "cargo",
            &["+stable", "test", "--workspace", "--all-features"],
        ),
        (
            "msrv",
            "cargo",
            &["+1.85.0", "check", "--workspace", "--all-features"],
        ),
        ("architecture", "cargo", &["+stable", "xtask", "check"]),
    ];
    for (label, program, args) in commands {
        if !command_success(root, label, program, args) {
            return false;
        }
    }
    run_mdbook(root, name)
}

fn command_success(root: &Path, label: &str, program: &str, args: &[&str]) -> bool {
    eprintln!("  [{label}] $ {program} {}", args.join(" "));
    match Command::new(program).args(args).current_dir(root).status() {
        Ok(status) if status.success() => true,
        Ok(status) => {
            eprintln!("  [{label}] command exited with {status}");
            false
        }
        Err(error) => {
            eprintln!("  [{label}] cannot run command: {error}");
            false
        }
    }
}

/// Build the book into a gate-owned scratch directory under `target/`.
///
/// The gate used to build to `book.toml`'s default `docs/book/` and then delete
/// it, refusing to run at all if that directory already existed. But
/// `mdbook build docs` is also the documented developer command, so an ordinary
/// local build left output that blocked every later `release-gate` run, and the
/// gate would not clear a directory it had not created. Building to
/// `--dest-dir target/xtask-book/<suite>` removes the collision entirely: the
/// gate never reads, writes, or deletes anything outside `target/`, which it
/// already owns, and a developer's `docs/book/` is simply irrelevant to it
/// (architect review 045 follow-up 3).
///
/// Still `mdbook build`, and still the whole book — only the output path moves,
/// so RFC 019's documentation-build conformance is unchanged. The suite name
/// keeps the source-tree and clean-extraction builds from sharing a directory,
/// and the scratch directory is cleared first so each run proves the book builds
/// from nothing rather than incrementally over a previous result.
fn run_mdbook(root: &Path, suite: &str) -> bool {
    let dest = mdbook_dest_dir(suite);
    let absolute = root.join(&dest);
    if absolute.exists() {
        if let Err(error) = std::fs::remove_dir_all(&absolute) {
            eprintln!(
                "  [mdbook] cannot clear gate-owned {}: {error}",
                absolute.display()
            );
            return false;
        }
    }
    command_success(
        root,
        "mdbook",
        "mdbook",
        &["build", "docs", "--dest-dir", &dest],
    )
}

/// The gate-owned book output path for one suite, relative to the tree root.
///
/// Under `target/`, so it is ignored, disposable, and owned by tooling rather
/// than by the developer. Never `docs/book/`: that path belongs to whoever ran
/// `mdbook build docs` by hand.
fn mdbook_dest_dir(suite: &str) -> String {
    format!("target/xtask-book/{suite}")
}

/// RFC 062 S2: `package::workflow_files_are_required_inputs` is cheap, reads
/// only `.github/workflows`, and has nothing release-specific about it, so a
/// developer running `check` deserves the same answer `release-gate` gives
/// rather than discovering a missing workflow file only at release time.
/// Stays in `release_preflight` too — a release must not depend on anyone
/// having run `check` first — so this is one definition, reached from both.
fn workflow_files_check() -> bool {
    match package::workflow_files_are_required_inputs(Path::new(".github/workflows")) {
        Ok(()) => true,
        Err(error) => {
            eprintln!("  WORKFLOW FILES: {error}");
            false
        }
    }
}

/// RFC 076 R3: this aggregate's own composition -- the smoke suite, then
/// the adversarial pin -- is `conformance::run_check_composition`, not
/// `conformance::run(&[])`. `run`'s suite parsing used to make `[]` and
/// `--suite smoke` both reach the same composed path, which was how
/// `--suite smoke` stopped running only the smoke suite (review 206 N1);
/// calling the composition directly keeps this row's behaviour exactly
/// what it was while letting `run` go back to selecting one suite.
fn conformance_check() -> bool {
    conformance::run_check_composition()
}

/// The aggregate's gate table: the one place this project's list of
/// developer gates is written down (0.32.0 slice C /
/// `post-0.31.0-scope/implementation-handoff.md` §4). `run_developer_named`
/// below runs every row in order; `gate_names` lets `doc_currency` assert
/// `docs/src/verification.md`'s table against this same list, rather than
/// against a second hand-maintained copy that could say 21 names while this
/// array said 20 — the defect a second constant plus a comparing test would
/// have reintroduced one level up (P4: the mechanism that is right, not the
/// one that passes). `GateKind` stays private to this module; only the
/// names cross the boundary, the way `published_metadata::PUBLISHED_CRATES`
/// already does for a different table.
type Gate = (&'static str, GateKind, fn() -> bool);

const GATES: &[Gate] = &[
    ("host-check", GateKind::Enforced, basic::run),
    (
        "workflow-files-required",
        GateKind::Enforced,
        workflow_files_check,
    ),
    ("zero-bleed", GateKind::Enforced, zero_bleed::run),
    ("no-std", GateKind::Enforced, no_std::run),
    ("feature-matrix", GateKind::Enforced, feature_matrix::run),
    ("target-profiles", GateKind::Enforced, target_profiles::run),
    ("check-rfcs", GateKind::Enforced, check_rfcs::run),
    ("doc-currency", GateKind::Enforced, doc_currency::run),
    ("review-evidence", GateKind::Enforced, review_evidence::run),
    ("check-public-api", GateKind::Enforced, public_api::run),
    ("panic-audit", GateKind::Enforced, panic_audit::run),
    ("size-budget", GateKind::Advisory, size_budget::run),
    ("unsafe-audit", GateKind::Enforced, unsafe_audit::run),
    ("supply-chain", GateKind::Enforced, supply_chain::run),
    ("examples", GateKind::Enforced, examples::run),
    ("conformance", GateKind::Enforced, conformance_check),
    ("differential", GateKind::Enforced, differential::run),
    ("link-audit", GateKind::Enforced, link_audit::run),
    (
        "published-metadata",
        GateKind::Enforced,
        published_metadata::run,
    ),
    ("doc-build", GateKind::Enforced, doc_build::run),
    ("bench-baseline", GateKind::Enforced, bench_baseline::run),
];

/// `GATES`' own names, in `GATES`' own order — the sequence
/// `docs/src/verification.md`'s table claims to follow (0.32.0 slice C).
pub(crate) fn gate_names() -> Vec<&'static str> {
    GATES.iter().map(|(name, _, _)| *name).collect()
}

fn run_developer_named(name: &str) -> bool {
    eprintln!("[{name}] running RFC 010 aggregate gates");
    // `.map` over `GATES` and `.collect()` into a `Vec` runs every row's
    // `run` unconditionally, in order, before `ok` is computed from the
    // results -- there is no `?`, `all()`, or other short-circuit between
    // a row's call and the next row's, so an earlier FAIL cannot suppress
    // a later gate from running (the property the eager array literal this
    // replaced already had, and must keep).
    let results: Vec<(&str, GateKind, bool)> = GATES
        .iter()
        .map(|(gate, kind, run)| (*gate, *kind, run()))
        .collect();
    let ok = results.iter().all(|(_, _, result)| *result);
    eprintln!("[{name}] summary:");
    for (gate, kind, result) in results {
        eprintln!("  {gate}: {}", kind.status(result));
    }
    eprintln!("[{name}] {}", if ok { "PASS" } else { "FAIL" });
    ok
}

fn release_preflight(mode: &ReleaseMode) -> Result<Candidate, String> {
    let version = workspace_version().map_err(|error| format!("VERSION: {error}"))?;
    require_single_changelog_heading(&version).map_err(|error| format!("CHANGELOG: {error}"))?;
    require_crates_changed_since_previous_tag(&version)
        .map_err(|error| format!("VERSION EVENT: {error}"))?;
    let reference = match mode {
        ReleaseMode::Normal => validate_ci_tag(&version),
        ReleaseMode::IntendedTag(tag) => validate_intended_tag(tag, &version),
    }
    .map_err(|error| format!("TAG: {error}"))?;
    if matches!(
        reference,
        CandidateRef::IntendedTag(_) | CandidateRef::Tag(_)
    ) {
        require_changelog_heading_is_dated(&version)
            .map_err(|error| format!("CHANGELOG: {error}"))?;
    }
    if !git_success(&["diff", "--quiet"]) || !git_success(&["diff", "--cached", "--quiet"]) {
        return Err("CLEANLINESS: staged or unstaged tracked changes exist".to_owned());
    }
    let entries = tracked_manifest().map_err(|error| format!("MANIFEST: {error}"))?;
    package::require_release_inputs(&entries).map_err(|error| format!("MANIFEST: {error}"))?;
    package::workflow_files_are_required_inputs(Path::new(".github/workflows"))
        .map_err(|error| format!("MANIFEST: {error}"))?;
    let revision =
        git_output(&["rev-parse", "HEAD"]).map_err(|error| format!("REVISION: {error}"))?;
    eprintln!("  version: {version}");
    eprintln!("  revision: {revision}");
    eprintln!("  tracked regular files: {}", entries.len());
    eprintln!("  candidate identity: {}", reference.label());
    Ok(Candidate {
        version,
        revision,
        reference,
        entries,
    })
}

/// Git's own hash for the empty tree -- a constant of the object format,
/// not this repository's. Diffing against it is `crates/`'s full content
/// at `HEAD`, which `require_crates_changed_since_previous_tag` uses as
/// the first tag's predecessor (RFC 075 handoff S1's named edge case): a
/// first release has nothing to compare against, and treating that as a
/// silent pass (`None` skipping the diff) would let the one case with no
/// history at all escape the check it exists to run. Diffing the empty
/// tree instead keeps the predicate uniform and asks the same question it
/// always asks: is `crates/` empty right now, relative to its baseline.
const EMPTY_TREE: &str = "4b825dc642cb6eb9a060e54bf8d69288fbee4904";

/// RFC 075 §4.1 / S1's environment hazard, re-verified rather than
/// re-derived: `git tag --list` succeeding with nothing means *this
/// checkout* has no tags, not that no version was ever tagged -- a
/// shallow `actions/checkout` produces exactly this, and
/// `doc_currency::changelog_version_links_need_a_full_checkout` already
/// exists for the identical failure in a different gate (`ci-tag-
/// availability-repair`, R2). This repository has 66 tags measured at
/// RFC 075's own drafting, so an empty listing here is the hazard, not a
/// tagless history.
fn release_gate_needs_a_full_checkout(tags: &str) -> Option<String> {
    if tags.trim().is_empty() {
        Some(
            "`git tag --list` returned no tags in this checkout, which is not the same as no \
             version ever having been tagged -- add `fetch-depth: 0` to `actions/checkout`, as \
             `release.yml`'s own checkout already does"
                .to_owned(),
        )
    } else {
        None
    }
}

/// The newest tag, by `parse_stable_version`'s ordering, strictly below
/// `target` -- never equal, so a candidate's own tag (already pushed, in
/// the CI tag-triggered path) is never mistaken for its own predecessor.
/// Pure and unit-tested directly; `require_crates_changed_since_previous_tag`
/// is the only caller that gives it a real `git tag --list` listing.
fn newest_tag_below(tags: &str, target: (u64, u64, u64)) -> Option<String> {
    tags.lines()
        .filter_map(|line| {
            let tag = line.trim();
            parse_stable_version(tag)
                .ok()
                .map(|triple| (triple, tag.to_owned()))
        })
        .filter(|(triple, _)| *triple < target)
        .max()
        .map(|(_, tag)| tag)
}

/// RFC 075 §4.1, the centerpiece: a candidate tag is refused if `crates/`
/// is byte-for-byte unchanged since its predecessor -- the mechanism
/// behind T1 (`0.33.0-scope/scope-and-decision-points.md` Amendment
/// 1: the crate version moves only when `crates/` moves). **No
/// override**: under §9's absolute decision an escape hatch would exist
/// only to permit the thing this RFC removes.
fn require_crates_changed_since_previous_tag(version: &str) -> Result<(), String> {
    let target = parse_stable_version(version)?;
    let tags = git_output(&["tag", "--list"])?;
    if let Some(reason) = release_gate_needs_a_full_checkout(&tags) {
        return Err(reason);
    }
    let previous = newest_tag_below(&tags, target).unwrap_or_else(|| EMPTY_TREE.to_owned());
    let range = format!("{previous}..HEAD");
    let diff = git_output(&["diff", "--name-only", &range, "--", "crates/"])?;
    if diff.trim().is_empty() {
        return Err(format!(
            "`crates/` is unchanged between `{previous}` and `HEAD`, so `{version}` would be a \
             version event over nothing (RFC 075 §4.1 -- no override)"
        ));
    }
    Ok(())
}

#[derive(Clone, Debug, Eq, PartialEq)]
enum ReleaseMode {
    Normal,
    IntendedTag(String),
}

fn parse_release_mode(args: &[String]) -> Result<ReleaseMode, String> {
    match args {
        [] => Ok(ReleaseMode::Normal),
        [flag, tag] if flag == "--intended-tag" => {
            parse_stable_version(tag)?;
            Ok(ReleaseMode::IntendedTag(tag.clone()))
        }
        _ => Err("expected no arguments or exactly `--intended-tag MAJOR.MINOR.PATCH`".to_owned()),
    }
}

fn workspace_version() -> Result<String, String> {
    let source = std::fs::read_to_string("Cargo.toml")
        .map_err(|error| format!("cannot read Cargo.toml: {error}"))?;
    let document = source
        .parse::<toml::Value>()
        .map_err(|error| format!("cannot parse Cargo.toml: {error}"))?;
    let version = document
        .get("workspace")
        .and_then(|workspace| workspace.get("package"))
        .and_then(|package| package.get("version"))
        .and_then(toml::Value::as_str)
        .ok_or_else(|| "missing workspace.package.version".to_owned())?;
    parse_stable_version(version)?;
    Ok(version.to_owned())
}

/// Whether `line` is the `## [{expected_version}]` heading itself, not just
/// a line that starts with it -- `## [0.32.1]0` is not this heading, but
/// `## [0.32.1] — unreleased` is, so the character after the prefix must be
/// absent or whitespace.
fn is_changelog_heading_line(line: &str, expected: &str) -> bool {
    line.strip_prefix(expected)
        .map(|suffix| suffix.is_empty() || suffix.starts_with(char::is_whitespace))
        .unwrap_or(false)
}

fn require_single_changelog_heading(version: &str) -> Result<(), String> {
    let source = std::fs::read_to_string("CHANGELOG.md")
        .map_err(|error| format!("cannot read CHANGELOG.md: {error}"))?;
    let expected = format!("## [{version}]");
    let count = source
        .lines()
        .filter(|line| is_changelog_heading_line(line, &expected))
        .count();
    if count == 1 {
        Ok(())
    } else {
        Err(format!(
            "expected exactly one `{expected}` heading, found {count}"
        ))
    }
}

/// The heading's own date field: the text between the `## [{version}]`
/// prefix's `— ` and the next ` — ` (or the line's end, for the
/// still-unreleased shape with no third field) -- `## [V] — unreleased`
/// and `## [V] — 2026-12-20 — Title` both parse to one field here,
/// `"unreleased"` and `"2026-12-20"` respectively, so a *title* containing
/// the word is never inspected (architect review 196 §3, B2).
fn changelog_heading_date_field<'a>(heading: &'a str, expected: &str) -> Option<&'a str> {
    let rest = heading.strip_prefix(expected)?.trim_start();
    let rest = rest.strip_prefix('—')?.trim_start();
    Some(match rest.split_once(" — ") {
        Some((field, _title)) => field,
        None => rest,
    })
}

/// `YYYY-MM-DD`, digits and hyphens only in that shape -- the grammar every
/// dated heading in `CHANGELOG.md` already uses (measured: 63 of 64
/// headings, every one but the in-development entry). Not full calendar
/// validation (no month/day range check): the shape is what the release
/// page would otherwise publish verbatim in the date's place, and
/// `unreleased`, `TBD`, `???` and `soon` all fail it alike, with no special
/// case carved out for any one spelling (architect review 196 §2/§3,
/// B1/B2 -- a check for the single word `unreleased` passed `TBD`, and a
/// check for that word anywhere on the line refused a correctly dated
/// heading whose title happened to use it).
fn is_calendar_date_shaped(field: &str) -> bool {
    let bytes = field.as_bytes();
    bytes.len() == 10
        && bytes[..4].iter().all(u8::is_ascii_digit)
        && bytes[4] == b'-'
        && bytes[5..7].iter().all(u8::is_ascii_digit)
        && bytes[7] == b'-'
        && bytes[8..10].iter().all(u8::is_ascii_digit)
}

/// `0.32.1` repair handoff S1 / E2's structural half: `0.32.0` was tagged
/// while its own heading still read `unreleased` (measured: 1 of 64 tags),
/// because the release page renders from the tagged tree and
/// `require_single_changelog_heading` above only counts headings -- it
/// never reads what one says. During a cycle the heading *correctly* says
/// `unreleased`; an unreleased version's entry should say so. So this fires
/// only once `reference` is known to name a real tag (`IntendedTag` or
/// `Tag`), never for a `LocalDryRun` developer slice, which is why it is a
/// separate call in `release_preflight` rather than added to the function
/// above, whose call site runs before `reference` exists.
fn require_changelog_heading_is_dated(version: &str) -> Result<(), String> {
    let source = std::fs::read_to_string("CHANGELOG.md")
        .map_err(|error| format!("cannot read CHANGELOG.md: {error}"))?;
    let expected = format!("## [{version}]");
    let heading = source
        .lines()
        .find(|line| is_changelog_heading_line(line, &expected))
        .ok_or_else(|| format!("no `{expected}` heading found"))?;
    let dated =
        changelog_heading_date_field(heading, &expected).is_some_and(is_calendar_date_shaped);
    if dated {
        Ok(())
    } else {
        Err(format!(
            "`{expected}` heading's date field is not `YYYY-MM-DD`: {heading:?}"
        ))
    }
}

fn validate_ci_tag(version: &str) -> Result<CandidateRef, String> {
    match (env::var("GITHUB_REF_TYPE"), env::var("GITHUB_REF_NAME")) {
        (Ok(kind), Ok(tag)) if kind == "tag" => {
            parse_stable_version(&tag)?;
            if tag != version {
                return Err(format!("tag `{tag}` does not match version `{version}`"));
            }
            let reference = format!("refs/tags/{tag}^{{commit}}");
            let tag_commit = git_output(&["rev-parse", &reference])?;
            let head = git_output(&["rev-parse", "HEAD"])?;
            if tag_commit != head {
                return Err(format!(
                    "peeled tag {tag_commit} does not equal HEAD {head}"
                ));
            }
            Ok(CandidateRef::Tag(tag))
        }
        (Ok(kind), _) if kind == "tag" => Err("GITHUB_REF_NAME is missing for tag run".to_owned()),
        _ => {
            eprintln!("  tag assertion: not performed (local non-tagged dry run)");
            Ok(CandidateRef::LocalDryRun)
        }
    }
}

fn validate_intended_tag(tag: &str, version: &str) -> Result<CandidateRef, String> {
    if env::var("GITHUB_REF_TYPE").as_deref() == Ok("tag") {
        return Err("--intended-tag is host-only and forbidden in a tag run".to_owned());
    }

    // RFC 024: the preflight no longer depends on one-release conditional
    // metadata. Every RFC 021 §7 property is preserved, sourced from the
    // ordinary apex block and the workspace manifest instead.
    let last_reconciled = doc_currency::ordinary_last_reconciled_release()?;
    validate_intended_binding(tag, version, &last_reconciled)?;

    require_local_tag_absent(tag)?;
    require_remote_tag_absent(AUTHORITATIVE_REMOTE, tag)?;
    Ok(CandidateRef::IntendedTag(tag.to_owned()))
}

fn validate_intended_binding(
    tag: &str,
    version: &str,
    last_reconciled: &str,
) -> Result<(), String> {
    let intended = parse_stable_version(tag)?;
    if tag != version {
        return Err(format!(
            "intended tag `{tag}` does not match workspace version `{version}`"
        ));
    }
    let reconciled = parse_stable_version(last_reconciled).map_err(|error| {
        format!("apex last-reconciled `{last_reconciled}` is not a canonical version: {error}")
    })?;
    if intended <= reconciled {
        return Err(format!(
            "intended tag `{tag}` does not advance past last reconciled release `{last_reconciled}`"
        ));
    }
    Ok(())
}

fn require_local_tag_absent(tag: &str) -> Result<(), String> {
    let reference = format!("refs/tags/{tag}");
    let status = Command::new("git")
        .args(["show-ref", "--verify", "--quiet", &reference])
        .status()
        .map_err(|error| format!("cannot query local tag `{tag}`: {error}"))?;
    classify_local_tag_status(tag, status.code())
        .map_err(|error| format!("{error} (query status {status})"))
}

fn classify_local_tag_status(tag: &str, code: Option<i32>) -> Result<(), String> {
    match code {
        Some(1) => Ok(()),
        Some(0) => Err(format!("local tag `{tag}` already exists")),
        _ => Err(format!("local tag query for `{tag}` failed")),
    }
}

fn require_remote_tag_absent(remote: &str, tag: &str) -> Result<(), String> {
    let urls = git_output(&["remote", "get-url", "--push", "--all", remote])?;
    validate_remote_push_urls(remote, &urls)?;

    let direct = format!("refs/tags/{tag}");
    let peeled = format!("{direct}^{{}}");
    let output = Command::new("git")
        .args(["ls-remote", "--tags", remote, &direct, &peeled])
        .output()
        .map_err(|error| format!("cannot query authoritative remote `{remote}`: {error}"))?;
    if !output.status.success() {
        return Err(format!(
            "authoritative remote `{remote}` tag query failed with {}",
            output.status
        ));
    }
    let listing = std::str::from_utf8(&output.stdout)
        .map_err(|_| "authoritative remote tag query was not UTF-8".to_owned())?;
    validate_remote_tag_listing(tag, listing)
}

fn validate_remote_push_urls(remote: &str, urls: &str) -> Result<(), String> {
    let configured = urls.lines().filter(|line| !line.trim().is_empty()).count();
    if configured == 1 {
        Ok(())
    } else {
        Err(format!(
            "authoritative remote `{remote}` must have exactly one push URL, found {configured}"
        ))
    }
}

fn validate_remote_tag_listing(tag: &str, listing: &str) -> Result<(), String> {
    if listing.trim().is_empty() {
        return Ok(());
    }
    let direct = format!("refs/tags/{tag}");
    let peeled = format!("{direct}^{{}}");
    let mut found = Vec::new();
    for line in listing.lines() {
        let fields = line.split_whitespace().collect::<Vec<_>>();
        if fields.len() != 2
            || fields[0].len() != 40
            || !fields[0].bytes().all(|byte| byte.is_ascii_hexdigit())
            || (fields[1] != direct && fields[1] != peeled)
        {
            return Err(format!("ambiguous remote tag response `{line}`"));
        }
        if found.iter().any(|reference| reference == &fields[1]) {
            return Err(format!("duplicate remote tag response for `{}`", fields[1]));
        }
        found.push(fields[1]);
    }
    Err(format!(
        "authoritative remote already contains {} for `{tag}`",
        found.join(" and ")
    ))
}

#[derive(Debug)]
struct Candidate {
    version: String,
    revision: String,
    reference: CandidateRef,
    entries: Vec<TrackedEntry>,
}

#[derive(Clone, Debug)]
enum CandidateRef {
    LocalDryRun,
    IntendedTag(String),
    Tag(String),
}

impl CandidateRef {
    fn label(&self) -> String {
        match self {
            Self::LocalDryRun => "local dry run (no tag assertion)".to_owned(),
            Self::IntendedTag(tag) => {
                format!("validated unused intended tag `{tag}` targeting HEAD (tag not created)")
            }
            Self::Tag(tag) => format!("validated tag `{tag}`"),
        }
    }
}

fn parse_stable_version(value: &str) -> Result<(u64, u64, u64), String> {
    let parts = value.split('.').collect::<Vec<_>>();
    if parts.len() != 3 {
        return Err(format!("`{value}` is not stable MAJOR.MINOR.PATCH"));
    }
    let parse = |part: &str| -> Result<u64, String> {
        if part.is_empty()
            || !part.bytes().all(|byte| byte.is_ascii_digit())
            || (part.len() > 1 && part.starts_with('0'))
        {
            return Err(format!("`{value}` is not stable MAJOR.MINOR.PATCH"));
        }
        part.parse::<u64>()
            .map_err(|_| format!("`{value}` contains an overflowing component"))
    };
    Ok((parse(parts[0])?, parse(parts[1])?, parse(parts[2])?))
}

#[derive(Debug, Eq, PartialEq)]
pub(super) struct TrackedEntry {
    pub(super) mode: String,
    pub(super) object: String,
    pub(super) path: String,
}

fn tracked_manifest() -> Result<Vec<TrackedEntry>, String> {
    let output = Command::new("git")
        .args(["ls-tree", "-rz", "--full-tree", "HEAD"])
        .output()
        .map_err(|error| format!("cannot run git ls-tree: {error}"))?;
    if !output.status.success() {
        return Err("git ls-tree failed".to_owned());
    }
    parse_tracked_manifest(&output.stdout)
}

fn parse_tracked_manifest(output: &[u8]) -> Result<Vec<TrackedEntry>, String> {
    let mut entries = Vec::new();
    for raw in output
        .split(|byte| *byte == 0)
        .filter(|entry| !entry.is_empty())
    {
        let record = std::str::from_utf8(raw)
            .map_err(|_| "tracked path or metadata is not UTF-8".to_owned())?;
        let (metadata, path) = record
            .split_once('\t')
            .ok_or_else(|| format!("malformed git ls-tree record `{record}`"))?;
        let fields = metadata.split_whitespace().collect::<Vec<_>>();
        if fields.len() != 3 || fields[1] != "blob" {
            return Err(format!("unsupported tracked entry `{record}`"));
        }
        if fields[0] != "100644" && fields[0] != "100755" {
            return Err(format!(
                "non-regular tracked mode `{}` at `{path}`",
                fields[0]
            ));
        }
        validate_archive_path(path)?;
        entries.push(TrackedEntry {
            mode: fields[0].to_owned(),
            object: fields[2].to_owned(),
            path: path.to_owned(),
        });
    }
    entries.sort_by(|left, right| left.path.cmp(&right.path));
    if entries.windows(2).any(|pair| pair[0].path == pair[1].path) {
        return Err("duplicate tracked path".to_owned());
    }
    Ok(entries)
}

fn validate_archive_path(value: &str) -> Result<(), String> {
    let path = Path::new(value);
    if value.contains('\\') || path.is_absolute() {
        return Err(format!("unsafe archive path `{value}`"));
    }
    if path
        .components()
        .any(|component| !matches!(component, Component::Normal(_)))
    {
        return Err(format!("unsafe archive path `{value}`"));
    }
    let forbidden = [".git", ".git-exclude", "target", "docs/book"];
    if forbidden
        .iter()
        .any(|prefix| path == Path::new(prefix) || path.starts_with(prefix))
        || value.ends_with(".tar.gz")
    {
        return Err(format!("excluded archive path `{value}`"));
    }
    Ok(())
}

fn git_success(args: &[&str]) -> bool {
    Command::new("git")
        .args(args)
        .status()
        .map(|status| status.success())
        .unwrap_or(false)
}

pub(crate) fn git_output(args: &[&str]) -> Result<String, String> {
    let output = Command::new("git")
        .args(args)
        .output()
        .map_err(|error| format!("cannot run git {}: {error}", args.join(" ")))?;
    if !output.status.success() {
        return Err(format!("git {} failed", args.join(" ")));
    }
    Ok(String::from_utf8_lossy(&output.stdout).trim().to_owned())
}

#[derive(Copy, Clone)]
enum GateKind {
    Enforced,
    Advisory,
}

impl GateKind {
    fn status(self, ok: bool) -> &'static str {
        match (self, ok) {
            (Self::Enforced, true) => "pass",
            (Self::Enforced, false) => "FAIL",
            (Self::Advisory, true) => "advisory baseline reported",
            (Self::Advisory, false) => "FAIL",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{
        EMPTY_TREE, ReleaseMode, changelog_heading_date_field, classify_local_tag_status,
        git_output, is_calendar_date_shaped, is_changelog_heading_line, mdbook_dest_dir,
        newest_tag_below, parse_release_mode, parse_stable_version, parse_tracked_manifest,
        release_gate_needs_a_full_checkout, require_crates_changed_since_previous_tag,
        validate_archive_path, validate_intended_binding, validate_remote_push_urls,
        validate_remote_tag_listing,
    };

    /// The source of one file, up to (not including) its own `#[cfg(test)]`
    /// module — every file in this tree puts that module last, so this is
    /// "the non-test source" without needing a real Rust parser.
    fn non_test_source(path: &str) -> String {
        let full = std::fs::read_to_string(path)
            .unwrap_or_else(|error| panic!("cannot read {path}: {error}"));
        match full.split_once("#[cfg(test)]") {
            Some((before, _)) => before.to_owned(),
            None => full,
        }
    }

    /// RFC 062 S2 proof 2: `workflow_files_are_required_inputs` is reachable
    /// from both `check` (via `workflow_files_check`) and `release-gate`
    /// (via `release_preflight`), from one definition — asserted by
    /// non-test call-site count, the method architect review 145 used to
    /// verify RFC 060 S2 structurally rather than from a report.
    #[test]
    fn workflow_files_are_required_inputs_is_called_from_both_check_and_release_gate() {
        let manifest_dir = env!("CARGO_MANIFEST_DIR");
        let combined = non_test_source(&format!("{manifest_dir}/src/checks/release_gate.rs"))
            + &non_test_source(&format!(
                "{manifest_dir}/src/checks/release_gate/package.rs"
            ));
        let total = combined
            .matches("workflow_files_are_required_inputs(")
            .count();
        let definitions = combined
            .matches("fn workflow_files_are_required_inputs(")
            .count();
        assert_eq!(
            definitions, 1,
            "expected exactly one definition of workflow_files_are_required_inputs"
        );
        let call_sites = total - definitions;
        assert_eq!(
            call_sites, 2,
            "workflow_files_are_required_inputs must be called from exactly two non-test \
             sites (check's path and release-gate's path), found {call_sites}"
        );
    }

    #[test]
    fn newest_tag_below_skips_malformed_tags_and_everything_not_strictly_lower() {
        let tags = "v0.1.0\nrelease\n0.30.2\n0.32.1\n0.32.2\n0.33.0\n";
        assert_eq!(
            newest_tag_below(tags, (0, 33, 0)),
            Some("0.32.2".to_owned())
        );
    }

    #[test]
    fn newest_tag_below_never_returns_the_target_itself() {
        let tags = "0.32.2\n0.33.0\n";
        assert_eq!(
            newest_tag_below(tags, (0, 33, 0)),
            Some("0.32.2".to_owned())
        );
        assert_eq!(newest_tag_below(tags, (0, 32, 2)), None);
    }

    #[test]
    fn newest_tag_below_is_none_for_the_first_tag_in_the_repository() {
        // RFC 075 handoff S1's named edge case: no tag precedes the very
        // first one. `require_crates_changed_since_previous_tag` falls
        // back to `EMPTY_TREE` rather than skip the diff on `None`.
        assert_eq!(newest_tag_below("0.1.0\n", (0, 1, 0)), None);
    }

    #[test]
    fn empty_tree_is_gits_well_known_hash_not_a_placeholder() {
        assert_eq!(EMPTY_TREE.len(), 40);
        assert!(EMPTY_TREE.bytes().all(|byte| byte.is_ascii_hexdigit()));
    }

    #[test]
    fn release_gate_needs_a_full_checkout_fires_only_on_an_empty_listing() {
        assert!(release_gate_needs_a_full_checkout("").is_some());
        assert!(release_gate_needs_a_full_checkout("   \n").is_some());
        assert!(release_gate_needs_a_full_checkout("0.32.2\n").is_none());
    }

    /// RFC 075 handoff S7 item 3, against the real repository rather than
    /// a synthetic one -- and derived dynamically, not pinned to today's
    /// state, which this cycle's own work happens to leave `crates/`
    /// unchanged since `0.32.2` (exactly the §8.1 case: §4.1 does not
    /// govern the cut that ships it). A hardcoded "refuses" expectation
    /// would start failing the moment any future commit touches
    /// `crates/`; this instead recomputes the same fact by calling `git`
    /// directly and asserts the real function agrees with that
    /// independently-derived ground truth, whichever way it falls.
    #[test]
    fn require_crates_changed_since_previous_tag_agrees_with_a_real_git_diff_against_head() {
        let version = "0.99999.0"; // above every real tag.
        let tags = git_output(&["tag", "--list"]).expect("git tag --list");
        // A tagless checkout is a fault of the checkout, not of the
        // repository: fail on it by name, before anything that would blame
        // the latter. A failure, never a skip.
        if let Some(reason) = release_gate_needs_a_full_checkout(&tags) {
            panic!("{reason}");
        }
        let newest = newest_tag_below(&tags, parse_stable_version(version).unwrap())
            .expect("this repository has at least one real tag below 0.99999.0");
        let range = format!("{newest}..HEAD");
        let diff = git_output(&["diff", "--name-only", &range, "--", "crates/"])
            .expect("git diff against the real newest tag");
        let result = require_crates_changed_since_previous_tag(version);
        if diff.trim().is_empty() {
            assert!(
                result.is_err(),
                "crates/ is unchanged against {newest}, so the real function must refuse"
            );
        } else {
            assert!(
                result.is_ok(),
                "crates/ changed against {newest} ({diff:?}), so the real function must accept: \
                 {result:?}"
            );
        }
    }

    #[test]
    fn the_book_is_built_under_target_never_into_the_developer_path() {
        // The collision architect review 045 follow-up 3 removes: a local
        // `mdbook build docs` must not be able to block the gate.
        for suite in ["source-tree", "clean-extraction"] {
            let dest = mdbook_dest_dir(suite);
            assert!(dest.starts_with("target/"), "{dest}");
            assert!(!dest.contains("docs/book"), "{dest}");
            assert!(dest.ends_with(suite), "{dest}");
        }
        // The two suites must not share one output directory.
        assert_ne!(
            mdbook_dest_dir("source-tree"),
            mdbook_dest_dir("clean-extraction")
        );
    }

    /// Architect review 196 §4 (B3): `is_changelog_heading_line`'s own doc
    /// comment makes a falsifiable claim about `## [0.32.1]0` -- a doc
    /// comment is a claim, not a measurement, so it is asserted here rather
    /// than only read.
    #[test]
    fn changelog_heading_line_requires_the_character_after_the_bracket_to_be_absent_or_whitespace()
    {
        let expected = "## [0.32.1]";
        assert!(is_changelog_heading_line(
            "## [0.32.1] — unreleased",
            expected
        ));
        assert!(is_changelog_heading_line("## [0.32.1]", expected));
        assert!(
            !is_changelog_heading_line("## [0.32.1]0", expected),
            "the doc comment's own documented counter-example"
        );
        assert!(!is_changelog_heading_line(
            "## [0.32.10] — unreleased",
            expected
        ));
    }

    /// Architect review 196 §3 (B2): the date field stops at the next
    /// ` — `, so a title using the word `unreleased` is never inspected --
    /// the heading from `0.32.1`'s own B2 reproduction is used verbatim.
    #[test]
    fn changelog_heading_date_field_stops_before_the_title_never_inside_it() {
        let expected = "## [0.32.1]";
        assert_eq!(
            changelog_heading_date_field("## [0.32.1] — unreleased", expected),
            Some("unreleased")
        );
        assert_eq!(
            changelog_heading_date_field("## [0.32.1] — TBD", expected),
            Some("TBD")
        );
        assert_eq!(
            changelog_heading_date_field(
                "## [0.32.1] — 2026-12-20 — One report, and the promises the book stopped \
                 making",
                expected
            ),
            Some("2026-12-20")
        );
        assert_eq!(
            changelog_heading_date_field(
                "## [0.32.1] — 2026-12-21 — Removing unreleased surface",
                expected
            ),
            Some("2026-12-21"),
            "the title's own use of the word must not reach the date field"
        );
    }

    #[test]
    fn is_calendar_date_shaped_requires_exactly_the_yyyy_mm_dd_grammar() {
        assert!(is_calendar_date_shaped("2026-12-20"));
        for not_a_date in [
            "unreleased",
            "TBD",
            "???",
            "soon",
            "",
            "2026-12-2",
            "2026-1-20",
            "26-12-20",
            "2026/12/20",
            "2026-12-20 ",
            " 2026-12-20",
        ] {
            assert!(!is_calendar_date_shaped(not_a_date), "{not_a_date:?}");
        }
    }

    /// Architect review 196 §8 item 2, the four required cases together:
    /// the exact decision `require_changelog_heading_is_dated` makes, which
    /// is this composition over whatever `changelog_heading_date_field`
    /// returns.
    #[test]
    fn the_dated_heading_predicate_covers_b1_and_b2_together() {
        let expected = "## [0.32.1]";
        let dated = |heading: &str| {
            changelog_heading_date_field(heading, expected).is_some_and(is_calendar_date_shaped)
        };
        assert!(!dated("## [0.32.1] — unreleased"), "B1's original defect");
        assert!(
            !dated("## [0.32.1] — TBD"),
            "B1: a placeholder, not `unreleased` itself"
        );
        assert!(dated(
            "## [0.32.1] — 2026-12-20 — A normal, correctly dated heading"
        ));
        assert!(
            dated("## [0.32.1] — 2026-12-21 — Removing unreleased surface"),
            "B2: a correctly dated heading whose title contains the word"
        );
    }

    #[test]
    fn canonical_tags_are_stable_unprefixed_semver() {
        assert_eq!(parse_stable_version("0.20.1"), Ok((0, 20, 1)));
        assert_eq!(parse_stable_version("1.0.0"), Ok((1, 0, 0)));
        for invalid in ["v0.20.1", "0.20", "release-0.20.1", "01.0.0", "1.0.0-rc.1"] {
            assert!(
                parse_stable_version(invalid).is_err(),
                "accepted `{invalid}`"
            );
        }
    }

    #[test]
    fn intended_tag_cli_is_exact_and_host_oriented() {
        assert_eq!(parse_release_mode(&[]), Ok(ReleaseMode::Normal));
        assert_eq!(
            parse_release_mode(&["--intended-tag".to_owned(), "0.20.2".to_owned()]),
            Ok(ReleaseMode::IntendedTag("0.20.2".to_owned()))
        );
        for invalid in [
            vec!["--intended-tag".to_owned()],
            vec!["--intended-tag".to_owned(), "v0.20.2".to_owned()],
            vec![
                "--intended-tag".to_owned(),
                "0.20.2".to_owned(),
                "extra".to_owned(),
            ],
            vec!["--unknown".to_owned(), "0.20.2".to_owned()],
        ] {
            assert!(parse_release_mode(&invalid).is_err());
        }
    }

    #[test]
    fn intended_tag_remote_query_fails_closed() {
        assert!(validate_remote_tag_listing("0.20.2", "").is_ok());
        for listing in [
            "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa\trefs/tags/0.20.2\n",
            "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa\trefs/tags/0.20.2\n\
             bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb\trefs/tags/0.20.2^{}\n",
            "not-a-hash\trefs/tags/0.20.2\n",
            "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa\trefs/tags/other\n",
            "ambiguous output\n",
        ] {
            assert!(validate_remote_tag_listing("0.20.2", listing).is_err());
        }
    }

    #[test]
    fn intended_tag_binding_and_local_collision_are_fail_closed() {
        // Tag must equal the workspace version and advance past last released.
        assert!(validate_intended_binding("0.20.3", "0.20.3", "0.20.2").is_ok());
        assert!(validate_intended_binding("0.20.3", "0.20.2", "0.20.2").is_err());
        assert!(validate_intended_binding("0.20.2", "0.20.3", "0.20.2").is_err());
        // Never re-release or regress past what already shipped.
        assert!(validate_intended_binding("0.20.2", "0.20.2", "0.20.2").is_err());
        assert!(validate_intended_binding("0.20.1", "0.20.1", "0.20.2").is_err());
        assert!(validate_intended_binding("0.20.3", "0.20.3", "not-a-version").is_err());

        assert!(classify_local_tag_status("0.20.2", Some(1)).is_ok());
        assert!(classify_local_tag_status("0.20.2", Some(0)).is_err());
        assert!(classify_local_tag_status("0.20.2", Some(2)).is_err());
        assert!(classify_local_tag_status("0.20.2", None).is_err());
    }

    #[test]
    fn authoritative_remote_requires_exactly_one_push_url() {
        assert!(validate_remote_push_urls("origin", "git@example/repo.git\n").is_ok());
        assert!(validate_remote_push_urls("origin", "").is_err());
        assert!(
            validate_remote_push_urls(
                "origin",
                "git@example/repo.git\nssh://mirror.example/repo.git\n"
            )
            .is_err()
        );
    }

    #[test]
    fn tracked_manifest_accepts_only_regular_unique_safe_paths() {
        let input = b"100755 blob bbbb\tscripts/check.sh\0\
                      100644 blob aaaa\tCargo.toml\0";
        let entries = parse_tracked_manifest(input).unwrap();
        assert_eq!(entries[0].path, "Cargo.toml");
        assert_eq!(entries[1].path, "scripts/check.sh");

        assert!(parse_tracked_manifest(b"120000 blob aaaa\tlink\0").is_err());
        assert!(
            parse_tracked_manifest(
                b"100644 blob aaaa\tCargo.toml\0\
              100644 blob bbbb\tCargo.toml\0"
            )
            .is_err()
        );
    }

    #[test]
    fn archive_paths_reject_escape_and_excluded_content() {
        for invalid in [
            "/absolute",
            "../escape",
            "docs/../escape",
            "windows\\path",
            ".git/config",
            ".git-exclude/review.md",
            "target/debug/file",
            "docs/book/index.html",
            "loeres-v0.20.0.tar.gz",
        ] {
            assert!(
                validate_archive_path(invalid).is_err(),
                "accepted `{invalid}`"
            );
        }
        assert!(validate_archive_path("crates/loeres/src/lib.rs").is_ok());
    }

    #[test]
    fn release_workflow_and_its_pinned_tool_table_match_what_was_reviewed() {
        let workflow = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../.github/workflows/release.yml");
        let source = std::fs::read_to_string(workflow).unwrap();
        assert!(source.contains("tags: [\"[0-9]+.[0-9]+.[0-9]+\"]"));
        assert!(!source.contains("tags: [\"v*\"]"));

        // RFC 046: both pinned tools install via the local composite action,
        // keyed by its `tool` input, rather than `cargo install --version
        // ... --locked`. That line's own identity pin lives in
        // `.github/actions/install-pinned-tool/action.yml`'s hash table, not
        // in this workflow file.
        assert_eq!(
            source
                .matches("uses: ./.github/actions/install-pinned-tool")
                .count(),
            2,
            "expected one call site for mdbook and one for cargo-deny"
        );
        assert!(source.contains("tool: mdbook"));
        assert!(source.contains("tool: cargo-deny"));
        assert!(!source.contains("cargo +stable install mdbook"));
        assert!(!source.contains("cargo +stable install cargo-deny"));

        // RFC 046 follow-up (review 109 F2): the path string above is pinned,
        // but nothing yet asserted that the file it names exists, or that it
        // still holds the two hashes this project actually reviewed. Both
        // hashes are RFC 046 §3.2's own table; each appears twice inside
        // `action.yml` by design — once in its human-readable comment table,
        // once in the `case` arm that actually runs — so an exact count of 2
        // also catches the two copies in that one file drifting apart.
        let action = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../.github/actions/install-pinned-tool/action.yml");
        let action_source = std::fs::read_to_string(&action)
            .unwrap_or_else(|e| panic!("install-pinned-tool/action.yml must exist: {e}"));
        for hash in [
            "9f12ed4c49936e09b48bf862b595cde2fe64fcbd9d74dfacac6131ca824c8d5f",
            "5222beabd3e37dc5be0d18ff99b79058469354db5c220153a1b92db5ba12be89",
        ] {
            assert_eq!(
                action_source.matches(hash).count(),
                2,
                "pinned hash `{hash}` must occur exactly twice in action.yml \
                 (the table comment and the case arm) — the operative pin table \
                 has drifted from what RFC 046 §3.2 reviewed"
            );
        }

        // RFC 046 follow-up E (review 111 F5): follow-up D asserted that the
        // bare version string `contains`-matched somewhere in each claiming
        // file, which two of those files satisfy regardless of what the
        // real claim says — `development.md`'s own `cargo publish
        // --dry-run` failure example quotes unrelated `loeres` versions
        // including `0.20.2`, and `supply_chain.rs`'s own `tool_gate` test
        // fixtures hard-code the string `"cargo-deny 0.20.2"` twice. A bare
        // version is not the claim; the whole sentence or command a human
        // actually reads is, so that is what gets matched here, verbatim.
        // `action.yml`'s assertion below holds the whole pinned **URL** —
        // the `case` arm's copy, the one `curl` is actually given — not the
        // bare version, so editing the `case` arm alone (leaving the
        // comment table's copy of the version untouched) cannot pass by
        // accident. The *table's* own copy is a separate predicate, just
        // below, because the two copies are held for different reasons and
        // neither one's assertion covers the other's.
        assert!(
            action_source.contains(
                "https://github.com/EmbarkStudios/cargo-deny/releases/download/0.20.2/\
                 cargo-deny-0.20.2-x86_64-unknown-linux-musl.tar.gz"
            ),
            "action.yml must still pin cargo-deny's exact release URL"
        );
        assert!(
            action_source.contains(
                "https://github.com/rust-lang/mdBook/releases/download/v0.5.4/\
                 mdbook-v0.5.4-x86_64-unknown-linux-musl.tar.gz"
            ),
            "action.yml must still pin mdbook's exact release URL"
        );

        // RFC 046 follow-up F (review 112 F7): `action.yml:9-16` nominates
        // its own comment table as the source of truth over the upstream
        // `.sha256` sidecar — "that sidecar is ... not the source of truth
        // here — this table is." C held the table's hash column at
        // exact-count-2; the table's other two columns (the asset name and
        // the byte count) were held by nothing, so the table could be
        // edited to misname which asset was reviewed, or lie about its
        // size, without failing anything — the case arm above would still
        // be correct and this test would still pass. This is a row
        // predicate, not a bare presence check: locate each tool's one
        // table row by its line prefix (never by column padding, which the
        // next realignment would break, not a defect), require exactly one
        // such row before reading it — `find(...).unwrap()` would silently
        // check only the first of two — and require that row to carry all
        // three reviewed cells. Every literal below is this handoff's own,
        // never derived from the file it checks.
        //
        // `action.yml:14-15` and `:25` restate parts of this table in
        // explanatory prose (the tag-form/asset-name-form contrast, and the
        // nested-path example). Those stay deliberately unasserted: holding
        // prose verbatim would fail the next person who improves the
        // explanation, for improving it rather than for getting the table
        // wrong.
        for (tool, asset, bytes, hash) in [
            (
                "cargo-deny",
                "cargo-deny-0.20.2-x86_64-unknown-linux-musl.tar.gz",
                "4936832",
                "9f12ed4c49936e09b48bf862b595cde2fe64fcbd9d74dfacac6131ca824c8d5f",
            ),
            (
                "mdbook",
                "mdbook-v0.5.4-x86_64-unknown-linux-musl.tar.gz",
                "4944048",
                "5222beabd3e37dc5be0d18ff99b79058469354db5c220153a1b92db5ba12be89",
            ),
        ] {
            let prefix = format!("# | {tool}");
            let rows: Vec<&str> = action_source
                .lines()
                .map(str::trim)
                .filter(|line| line.starts_with(&prefix))
                .collect();
            assert_eq!(
                rows.len(),
                1,
                "action.yml's pin table must carry exactly one row for {tool}"
            );
            let row = rows[0];
            assert!(
                row.contains(asset),
                "action.yml's pin table row for {tool} must still carry the reviewed \
                 asset name {asset}"
            );
            assert!(
                row.contains(bytes),
                "action.yml's pin table row for {tool} must still carry the reviewed \
                 byte count {bytes}"
            );
            assert!(
                row.contains(hash),
                "action.yml's pin table row for {tool} must still carry the reviewed \
                 hash {hash}"
            );
        }

        // RFC 059 S2 (A1.1): rebased onto the version the `case` arm's URL
        // above actually derives, rather than a fourth place naming
        // `0.20.2` by its own separate literal — so a future pin bump is
        // one edit here plus whatever the derivation reads, not a fourth
        // site to remember.
        let pinned_version = super::supply_chain::parse_pinned_cargo_deny_version(&action_source)
            .expect("action.yml must still hold a readable cargo-deny pin");

        let development_md = std::fs::read_to_string(
            std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../docs/src/development.md"),
        )
        .unwrap_or_else(|e| panic!("docs/src/development.md must exist: {e}"));
        assert!(
            development_md.contains(&format!(
                "cargo install cargo-deny --version {pinned_version} --locked"
            )),
            "docs/src/development.md's local-install command must still name the pinned \
             version {pinned_version}"
        );
        assert!(
            development_md.contains(&format!("pinned `{pinned_version}` release binary")),
            "docs/src/development.md's CI-installs-by-hash sentence must still name the \
             pinned version {pinned_version}"
        );
        // RFC 059 S4 (A1.4): a presence predicate with a presence message —
        // this names only that the sentence is in the file, never that
        // anyone complied with it. A gate cannot check that a human
        // published from a tag; it can check that the procedure still says
        // to.
        assert!(
            development_md
                .contains("Publish from the tag, in a detached worktree, never from `main`"),
            "docs/src/development.md must still name publishing from the tag in a detached \
             worktree"
        );

        // RFC 059 corrections handoff C2: `tool_gate` is pure in
        // `(probed, expected)` and its tests need not name the repository's
        // real pinned version at all — the removed assertion pinned how
        // many times a version string happened to appear in this file's
        // test fixtures, which fails on a legitimately added fixture and
        // protects nothing. Deleted rather than repointed; the read that
        // only fed it is deleted too.

        let recovery_roadmap_md = std::fs::read_to_string(
            std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("../docs/src/recovery-roadmap.md"),
        )
        .unwrap_or_else(|e| panic!("docs/src/recovery-roadmap.md must exist: {e}"));
        assert!(
            recovery_roadmap_md.contains("mdBook is pinned to 0.5.4"),
            "docs/src/recovery-roadmap.md must still name mdBook's pinned version as 0.5.4"
        );

        // Every workflow, not only this one: `no-std.yml` carried
        // `actions/checkout@v4` — a mutable tag, not a commit — for as long
        // as this assertion read `release.yml` alone and nothing looked
        // anywhere else.
        let mut release_action_count = 0;
        let mut release_page_action_count = 0;
        for workflow in [
            "ci.yml",
            "msrv.yml",
            "no-std.yml",
            "release.yml",
            "release-page.yml",
        ] {
            let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("../.github/workflows")
                .join(workflow);
            let text = std::fs::read_to_string(&path)
                .unwrap_or_else(|e| panic!(".github/workflows/{workflow} must exist: {e}"));
            for line in text.lines().map(str::trim) {
                // `ci.yml`, `msrv.yml` and `no-std.yml` write a step as
                // `- uses: ...` on one line, where `release.yml` puts `uses:`
                // on its own. Reading only the second form is why two
                // unpinned references in `no-std.yml` went unseen.
                let line = line.strip_prefix("- ").unwrap_or(line);
                let Some(reference) = line.strip_prefix("uses: ") else {
                    continue;
                };
                // A local action (this repository's own tree, at this revision)
                // is pinned by being part of the gated commit itself; the
                // SHA-pin discipline below is for a *third-party* action, whose
                // tracked history this repository does not own.
                if reference.starts_with("./") {
                    continue;
                }
                match workflow {
                    "release.yml" => release_action_count += 1,
                    "release-page.yml" => release_page_action_count += 1,
                    _ => {}
                }
                let revision = reference
                    .split_once('@')
                    .map(|(_, value)| value.split_whitespace().next().unwrap_or(""))
                    .unwrap_or("");
                assert_eq!(
                    revision.len(),
                    40,
                    "action is not pinned in {workflow}: `{line}`"
                );
                assert!(
                    revision.bytes().all(|byte| byte.is_ascii_hexdigit()),
                    "action is not pinned in {workflow}: `{line}`"
                );
            }
        }
        // actions/checkout, two dtolnay/rust-toolchain installs and
        // actions/upload-artifact. RFC 057 S1 moved actions/download-artifact
        // out of this workflow: 5 becoming 4 is what proves the job moved
        // rather than being copied.
        assert_eq!(release_action_count, 4);
        // The download is `release-page.yml`'s only external action.
        assert_eq!(release_page_action_count, 1);
        let gate = source.find("cargo +stable xtask release-gate").unwrap();
        let upload = source.find("actions/upload-artifact@").unwrap();
        assert!(
            upload > gate,
            "evidence upload must follow the successful gate"
        );
        assert!(source.contains("include-hidden-files: true"));
        assert!(!source.contains("cargo publish"));
        assert!(!source.contains("softprops/action-gh-release"));

        // The workflow-level grant, and then three negatives: RFC 057 S1
        // keeps this workflow to one job, so its run conclusion is the gate's
        // verdict and nothing else. The job-scoped assertions that used to
        // follow moved, changed, to
        // `the_release_page_workflow_is_reachable_only_from_a_successful_tagged_gate`.
        // Substring checks, not a parsed structure, because no YAML-parsing
        // crate is a workspace dependency and this test already reads the
        // file as a string for everything above.
        assert!(
            source.contains("permissions:\n  contents: read"),
            "workflow-level `permissions:` must stay `contents: read` — RFC 056 §3.2's second \
             job exists precisely so the twenty-gate job never gains write access; moving the \
             write grant up to this level would silently undo that split"
        );
        // Each of the three is a way the page could come back into the gated
        // workflow and make an action RFC 021 §7 excludes from `D_release`
        // able to falsify the conclusion §11 clause 6 reads.
        assert!(
            !source.contains("github-release"),
            "RFC 057 S1: the Release page must not live in `release.yml` — it belongs to \
             `.github/workflows/release-page.yml`, triggered by this workflow's completion"
        );
        assert!(
            !source.contains(": write"),
            "RFC 057 S1: `release.yml` must grant write access nowhere, at any level and in no \
             form — neither `contents: write` nor `permissions: write-all`, which grants it \
             without naming it. The twenty-gate workflow reads the tree and writes nothing \
             outward (RFC 056 §3.2, made structural by RFC 057 S1)"
        );
        assert!(
            !source.contains("gh release"),
            "RFC 057 S1: `release.yml` must not post a Release — a failed page would redden \
             the run whose conclusion is the gate's verdict"
        );
    }

    /// RFC 057 S1/S2. Six preconditions, none of which any gate held when
    /// `0.25.1`'s page failed on a job whose text every assertion passed
    /// (RFC 057 §2.3): the trigger's two halves, the two clauses of the
    /// condition that now carries what `needs:` carried, the `GH_REPO` the
    /// job cannot work without, and the absence of a checkout beside
    /// `contents: write`.
    ///
    /// This asserts declared text, not runnability, which no mechanism
    /// available to a gate can assert (RFC 057 §6). It closes the one
    /// instance and names the class; **a reader must not take it as proof
    /// that the job runs.**
    #[test]
    fn the_release_page_workflow_is_reachable_only_from_a_successful_tagged_gate() {
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../.github/workflows");
        let gate = std::fs::read_to_string(dir.join("release.yml")).unwrap();
        let page = std::fs::read_to_string(dir.join("release-page.yml"))
            .unwrap_or_else(|e| panic!(".github/workflows/release-page.yml must exist: {e}"));

        // `workflow_run` matches the triggering workflow's `name:`, not its
        // filename, and a rename on either side posts no page ever again
        // while failing nothing. Both halves, held together.
        assert!(
            gate.starts_with("name: release\n"),
            "`release.yml` must keep `name: release` — `release-page.yml`'s `workflow_run` \
             trigger names it, and a rename would silently stop every future Release page"
        );
        assert!(
            page.contains("workflows: [\"release\"]"),
            "`release-page.yml` must trigger on the workflow named `release`"
        );
        assert!(
            page.contains("types: [completed]"),
            "`release-page.yml` must trigger on the gate run's completion"
        );

        // Exactly one job, so every assertion below is anchored by
        // construction and no decoy job can satisfy them from elsewhere in
        // the file (architect review 137 F1).
        let jobs = page
            .split_once("\njobs:\n")
            .expect("release-page.yml must declare a `jobs:` block")
            .1;
        let job_keys: Vec<&str> = jobs
            .lines()
            .filter(|line| line.starts_with("  ") && !line.starts_with("   "))
            .filter(|line| !line.trim_start().starts_with('#'))
            .filter(|line| line.trim_end().ends_with(':'))
            .collect();
        assert_eq!(
            job_keys,
            vec!["  github-release:"],
            "release-page.yml must declare exactly one job"
        );

        for clause in [
            "github.event.workflow_run.event == 'push'",
            "github.event.workflow_run.conclusion == 'success'",
        ] {
            assert!(
                jobs.contains(clause),
                "the page job must guard on `{clause}` — the two together are the whole of \
                 what `needs: release-gate` and the tag guard used to carry, and either one \
                 missing admits a Release for a dispatched or failed gate run (RFC 057 A1.2)"
            );
        }
        assert!(
            jobs.contains("GH_REPO: ${{ github.repository }}"),
            "the page job must set `GH_REPO` — it never checks the repository out, so `gh` has \
             no remote to resolve and every `gh release` call fails with `fatal: not a git \
             repository`, which is how `0.25.1`'s page failed (RFC 057 §2.3)"
        );
        assert!(
            jobs.contains("actions: read"),
            "the page job must declare `actions: read` — reading the gate run's artifact is a \
             cross-run download (RFC 057 A1.1)"
        );
        assert!(
            jobs.contains("contents: write"),
            "the page job must declare its own `contents: write` — the grant belongs to this \
             job, never to a workflow that runs gates"
        );
        assert!(
            !jobs.contains("actions/checkout"),
            "the page job must not check the repository out — the write-scoped job holds the \
             rendered notes file and never the source tree (RFC 057 §4.2)"
        );
        assert!(
            !page.contains("continue-on-error"),
            "RFC 057 §5: `continue-on-error` would buy a green run by making a failed page \
             silent, and silence is what this release cycle removed"
        );
    }
}
