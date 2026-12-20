//! RFC 019 tracked-input packaging and clean-extraction certification.

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use super::{Candidate, TrackedEntry, run_candidate_suite};
use crate::checks::doc_currency::parse_changelog_release_status;

const CHANGELOG_PATH: &str = "CHANGELOG.md";
const WORKFLOWS_DIR: &str = ".github/workflows";

const REQUIRED_FILES: &[&str] = &[
    "Cargo.toml",
    "Cargo.lock",
    "LICENSE",
    "NOTICE",
    // RFC 023 §11.4: the engineering-use terms are a user-facing obligation of
    // the release, not a convenience file.
    "TERMS_OF_USE.md",
    ".github/workflows/ci.yml",
    ".github/workflows/msrv.yml",
    ".github/workflows/release.yml",
    // RFC 057 S1: the Release page's workflow. Absent from an extraction, a
    // release would silently have no page.
    ".github/workflows/release-page.yml",
    // RFC 059 S1: the device-target workflow, whose guarantees RFC 047
    // property F exists to protect. An extraction missing it currently
    // passed release-gate.
    ".github/workflows/no-std.yml",
    // RFC 059 S1 (A1.2): the release page's own generated text directs its
    // reader to this file for publication status (§3 below); the gate must
    // require the file its own page cites.
    "CHANGELOG.md",
    // RFC 068 S2: the workflow that runs `published-identity --against-registry`
    // on an event in this repository. Absent from an extraction, a release
    // would silently have no mechanism firing the comparison at all.
    ".github/workflows/published-identity.yml",
    // RFC 069 §4 item 2: `workflow_files_are_required_inputs` below reads the
    // real `.github/workflows/` directory and fails closed on any `.yml`
    // entry missing here -- unconditionally, with no carve-out for a
    // dispatch-only or measurement-only workflow, which this one is. The
    // implementation handoff's own trap 1 said the opposite ("a measurement
    // is not a release input... safe to leave unlisted"); measured directly
    // against `cargo xtask check` with the file present and this entry
    // absent, real exit `1`, `WORKFLOW FILES: .github/workflows/
    // reproducibility.yml exists in .github/workflows/ but is not in
    // REQUIRED_FILES`. The handoff's premise did not hold; this entry is
    // required by the check that already exists, not by this slice's design.
    ".github/workflows/reproducibility.yml",
    "docs/book.toml",
    "rfcs/README.md",
    "conformance/README.md",
];

pub(super) fn require_release_inputs(entries: &[TrackedEntry]) -> Result<(), String> {
    let paths = entries
        .iter()
        .map(|entry| entry.path.as_str())
        .collect::<BTreeSet<_>>();
    for required in REQUIRED_FILES {
        if !paths.contains(required) {
            return Err(format!(
                "required release input `{required}` is not tracked"
            ));
        }
    }
    // `examples/` joins the families because the clean extraction now runs the
    // RFC 023 examples gate; an extraction missing them would fail there with a
    // per-example finding instead of naming the absent family here.
    for prefix in [
        "crates/",
        "xtask/",
        "docs/",
        "rfcs/",
        "conformance/",
        "examples/",
    ] {
        if !paths.iter().any(|path| path.starts_with(prefix)) {
            return Err(format!("required release input family `{prefix}` is empty"));
        }
    }
    Ok(())
}

/// RFC 059 corrections handoff C1 (Amendment 2 A2.2). The per-entry test on
/// `REQUIRED_FILES` proves the predicate covers every entry it holds, but
/// — as Amendment 2 corrects Amendment 1 for saying the opposite — nothing
/// shaped that way can hold the constant's *membership*: shrinking
/// `REQUIRED_FILES` only shrinks the loop that checks it. The workflow
/// subset has a reality to check it against instead: every file that
/// exists in `.github/workflows/` is a release input, by the same
/// reasoning the `no-std.yml` and `release-page.yml` comments above
/// already give, so this reads the real directory and fails closed if the
/// constant has fallen behind it.
///
/// Direction: filesystem → constant only. The reverse — every
/// `REQUIRED_FILES` workflow entry existing on disk — is already
/// `require_release_inputs`'s job. `.yml` only, matching
/// `watch_runs.rs`'s `read_workflow_sources`; a `.yaml` file would pass
/// through unseen, which is a finding to report, not a case to silently
/// extend here.
pub(super) fn workflow_files_are_required_inputs(workflows_dir: &Path) -> Result<(), String> {
    let entries = fs::read_dir(workflows_dir)
        .map_err(|error| format!("cannot read {}: {error}", workflows_dir.display()))?;
    for entry in entries {
        let entry = entry.map_err(|error| {
            format!(
                "cannot read an entry in {}: {error}",
                workflows_dir.display()
            )
        })?;
        let path = entry.path();
        if path.extension().and_then(|ext| ext.to_str()) != Some("yml") {
            continue;
        }
        let file_name = path
            .file_name()
            .and_then(|name| name.to_str())
            .ok_or_else(|| {
                format!(
                    "non-UTF-8 workflow file name in {}",
                    workflows_dir.display()
                )
            })?;
        let required_path = format!("{WORKFLOWS_DIR}/{file_name}");
        if !REQUIRED_FILES.contains(&required_path.as_str()) {
            return Err(format!(
                "{required_path} exists in {WORKFLOWS_DIR}/ but is not in REQUIRED_FILES — a \
                 workflow absent from an extraction is a release defect"
            ));
        }
    }
    Ok(())
}

pub(super) fn certify(candidate: &Candidate) -> Result<PathBuf, String> {
    let source = std::env::current_dir()
        .map_err(|error| format!("cannot determine source directory: {error}"))?
        .canonicalize()
        .map_err(|error| format!("cannot canonicalize source directory: {error}"))?;
    let temp = source.join(".git-exclude/tmp/release-gate");
    let _temp_guard = TempGuard::create(&source, &temp, &candidate.revision)?;
    let extraction = temp.join("extracted");
    fs::create_dir(&extraction)
        .map_err(|error| format!("cannot create clean extraction directory: {error}"))?;

    let evidence = evidence_directory(&source, candidate)?;
    fs::create_dir_all(
        evidence
            .parent()
            .ok_or_else(|| "evidence directory has no parent".to_owned())?,
    )
    .map_err(|error| format!("cannot create evidence parent: {error}"))?;
    fs::create_dir(&evidence).map_err(|error| {
        format!(
            "cannot create fresh evidence directory {}: {error}",
            evidence.display()
        )
    })?;

    let archive_name = format!("loeres-v{}.tar.gz", candidate.version);
    let archive = evidence.join(&archive_name);
    write_evidence(
        candidate,
        &evidence,
        &archive_name,
        None,
        EvidenceStage::SourceSuitePassed,
    )?;

    if !super::git_success(&["diff", "--quiet"])
        || !super::git_success(&["diff", "--cached", "--quiet"])
    {
        return Err(
            "tracked tree changed during the source suite; packaging was not started".to_owned(),
        );
    }

    run_checked(
        &source,
        "git",
        &[
            "archive",
            "--format=tar.gz",
            &format!("--output={}", archive.display()),
            &candidate.revision,
        ],
    )?;

    validate_archive(&source, &archive, &candidate.entries)?;
    let digest = sha256(&source, &archive)?;
    // RFC 028: computed from the archive the gate itself just produced, before
    // clean extraction, so the anchor is bound to the exact bytes that ship —
    // never from a second `git archive` run, which would identify a tree
    // rather than the shipped file.
    let uncompressed_digest = uncompressed_tar_sha256(&source, &archive)?;
    let digests = ArchiveDigests {
        archive: &digest,
        uncompressed: &uncompressed_digest,
    };
    write_content_manifest(candidate, &evidence)?;
    write_evidence(
        candidate,
        &evidence,
        &archive_name,
        Some(&digests),
        EvidenceStage::ArchiveValidated,
    )?;

    run_checked(
        &source,
        "tar",
        &[
            "--extract",
            "--gzip",
            &format!("--file={}", archive.display()),
            &format!("--directory={}", extraction.display()),
        ],
    )?;
    verify_extracted_content(&extraction, &candidate.entries)?;
    write_evidence(
        candidate,
        &evidence,
        &archive_name,
        Some(&digests),
        EvidenceStage::ExtractedContentVerified,
    )?;
    if !run_candidate_suite(&extraction, "clean-extraction") {
        return Err(format!(
            "clean-extraction suite failed; incomplete evidence retained at {}",
            evidence.display()
        ));
    }

    write_evidence(
        candidate,
        &evidence,
        &archive_name,
        Some(&digests),
        EvidenceStage::Complete,
    )?;
    Ok(evidence)
}

fn evidence_directory(source: &Path, candidate: &Candidate) -> Result<PathBuf, String> {
    if candidate.revision.len() != 40
        || !candidate
            .revision
            .bytes()
            .all(|byte| byte.is_ascii_hexdigit())
    {
        return Err(format!(
            "candidate revision `{}` is not a full hexadecimal commit id",
            candidate.revision
        ));
    }
    Ok(source.join(format!(
        ".git-exclude/release-evidence/{}-v{}",
        candidate.revision, candidate.version
    )))
}

fn validate_archive(
    source: &Path,
    archive: &Path,
    expected: &[TrackedEntry],
) -> Result<(), String> {
    let listing = command_output(
        source,
        "tar",
        &[
            "--list",
            "--gzip",
            &format!("--file={}", archive.display()),
            "--quoting-style=literal",
        ],
    )?;
    let paths = listing.lines().collect::<Vec<_>>();
    validate_archive_listing(&paths, expected)?;

    let verbose = command_output(
        source,
        "tar",
        &[
            "--list",
            "--verbose",
            "--gzip",
            &format!("--file={}", archive.display()),
            "--quoting-style=literal",
        ],
    )?;
    let types = verbose.lines().collect::<Vec<_>>();
    validate_archive_types(&types, paths.len())?;
    Ok(())
}

fn validate_archive_types(lines: &[&str], expected_count: usize) -> Result<(), String> {
    if lines.len() != expected_count {
        return Err("archive path/type listing counts disagree".to_owned());
    }
    for line in lines {
        match line.as_bytes().first() {
            Some(b'-' | b'd') => {}
            Some(kind) => {
                return Err(format!(
                    "archive contains unsupported entry type `{}`",
                    char::from(*kind)
                ));
            }
            None => return Err("archive type listing contains an empty record".to_owned()),
        }
    }
    Ok(())
}

fn validate_archive_listing(paths: &[&str], expected: &[TrackedEntry]) -> Result<(), String> {
    let mut files = BTreeSet::new();
    let mut all = BTreeSet::new();
    for raw in paths {
        if raw.is_empty() || raw.bytes().any(|byte| byte.is_ascii_control()) {
            return Err("archive contains an empty/control-character path".to_owned());
        }
        let directory = raw.ends_with('/');
        let value = raw.trim_end_matches('/');
        super::validate_archive_path(value)?;
        if !all.insert(*raw) {
            return Err(format!("archive contains duplicate entry `{raw}`"));
        }
        if !directory && !files.insert(value) {
            return Err(format!("archive contains duplicate file `{value}`"));
        }
    }

    let expected_files = expected
        .iter()
        .map(|entry| entry.path.as_str())
        .collect::<BTreeSet<_>>();
    if files != expected_files {
        let missing = expected_files.difference(&files).next().copied();
        let extra = files.difference(&expected_files).next().copied();
        return Err(format!(
            "archive tracked-file set mismatch (missing: {}, extra: {})",
            missing.unwrap_or("none"),
            extra.unwrap_or("none")
        ));
    }
    Ok(())
}

fn verify_extracted_content(root: &Path, entries: &[TrackedEntry]) -> Result<(), String> {
    for entry in entries {
        let path = root.join(&entry.path);
        let metadata = fs::symlink_metadata(&path)
            .map_err(|error| format!("cannot inspect extracted `{}`: {error}", entry.path))?;
        if !metadata.file_type().is_file() {
            return Err(format!("extracted `{}` is not a regular file", entry.path));
        }
        let object = command_output(root, "git", &["hash-object", "--", &entry.path])?;
        if object != entry.object {
            return Err(format!(
                "extracted content mismatch at `{}` ({} != {})",
                entry.path, object, entry.object
            ));
        }
        verify_executable_mode(&metadata, entry)?;
    }
    Ok(())
}

#[cfg(unix)]
fn verify_executable_mode(metadata: &fs::Metadata, entry: &TrackedEntry) -> Result<(), String> {
    use std::os::unix::fs::PermissionsExt;
    let executable = metadata.permissions().mode() & 0o111 != 0;
    let expected = entry.mode == "100755";
    if executable != expected {
        Err(format!("executable-mode mismatch at `{}`", entry.path))
    } else {
        Ok(())
    }
}

#[cfg(not(unix))]
fn verify_executable_mode(_metadata: &fs::Metadata, _entry: &TrackedEntry) -> Result<(), String> {
    Ok(())
}

fn sha256(root: &Path, archive: &Path) -> Result<String, String> {
    let archive_arg = archive.to_string_lossy();
    let output = command_output(root, "sha256sum", &[archive_arg.as_ref()])?;
    let digest = output
        .split_whitespace()
        .next()
        .ok_or_else(|| "sha256sum returned no digest".to_owned())?;
    if digest.len() != 64 || !digest.bytes().all(|byte| byte.is_ascii_hexdigit()) {
        return Err(format!("sha256sum returned invalid digest `{digest}`"));
    }
    Ok(digest.to_ascii_lowercase())
}

/// The archive SHA-256 (this build's bytes) and the uncompressed tar SHA-256
/// (the cross-environment identity of the source artifact's content and
/// layout — RFC 028) for one produced archive.
struct ArchiveDigests<'a> {
    archive: &'a str,
    uncompressed: &'a str,
}

/// Cross-environment identity of the archive's content and layout (RFC 028).
///
/// `0.21.0`'s archive SHA-256 differed between CI and a local run of the same
/// revision, while the tracked content manifest and the uncompressed tar
/// stream were byte-identical: only gzip output differed by implementation or
/// level. This is the digest that actually reproduces.
///
/// Spawns `gzip -dc <archive>` with its stdout piped directly into a
/// `sha256sum` child's stdin — two processes, no shell string, no path ever
/// interpolated into a command line a shell would parse. Both children must
/// exit successfully: a `gzip` failure (not gzip data, missing tool) is an
/// `Err`, never an empty or partial digest, even though `sha256sum` would
/// otherwise happily hash whatever partial bytes it received before `gzip`
/// gave up.
fn uncompressed_tar_sha256(root: &Path, archive: &Path) -> Result<String, String> {
    let mut gzip = Command::new("gzip")
        .arg("-dc")
        .arg(archive)
        .current_dir(root)
        .stdout(Stdio::piped())
        .spawn()
        .map_err(|error| format!("cannot run gzip: {error}"))?;
    let gzip_stdout = gzip
        .stdout
        .take()
        .ok_or_else(|| "gzip produced no stdout pipe".to_owned())?;

    let sha256sum = Command::new("sha256sum")
        .current_dir(root)
        .stdin(Stdio::from(gzip_stdout))
        .output()
        .map_err(|error| format!("cannot run sha256sum: {error}"))?;
    let gzip_status = gzip
        .wait()
        .map_err(|error| format!("cannot wait for gzip: {error}"))?;

    // `gzip`'s status is checked before trusting anything `sha256sum` produced:
    // a `gzip` failure partway through still leaves `sha256sum` a valid digest
    // of whatever partial (or empty) stream it saw, and that must not be
    // returned as the uncompressed identity.
    if !gzip_status.success() {
        return Err(format!("gzip exited with {gzip_status}"));
    }
    if !sha256sum.status.success() {
        return Err(format!("sha256sum exited with {}", sha256sum.status));
    }

    let stdout = String::from_utf8(sha256sum.stdout)
        .map_err(|_| "sha256sum output is not UTF-8".to_owned())?;
    let digest = stdout
        .split_whitespace()
        .next()
        .ok_or_else(|| "sha256sum returned no digest".to_owned())?;
    if digest.len() != 64 || !digest.bytes().all(|byte| byte.is_ascii_hexdigit()) {
        return Err(format!("sha256sum returned invalid digest `{digest}`"));
    }
    Ok(digest.to_ascii_lowercase())
}

fn write_content_manifest(candidate: &Candidate, evidence: &Path) -> Result<(), String> {
    let mut output = String::from("type\tmode\tgit_object\tpath\n");
    for entry in &candidate.entries {
        output.push_str(&format!(
            "file\t{}\t{}\t{}\n",
            entry.mode, entry.object, entry.path
        ));
    }
    fs::write(evidence.join("TRACKED_CONTENT_MANIFEST.tsv"), output)
        .map_err(|error| format!("cannot write tracked content manifest: {error}"))
}

#[derive(Copy, Clone, Debug, Eq, PartialEq)]
enum EvidenceStage {
    SourceSuitePassed,
    ArchiveValidated,
    ExtractedContentVerified,
    Complete,
}

impl EvidenceStage {
    fn status(self) -> &'static str {
        match self {
            Self::SourceSuitePassed => "INCOMPLETE — SOURCE SUITE PASSED; ARCHIVE PENDING",
            Self::ArchiveValidated => "INCOMPLETE — ARCHIVE VALIDATED; EXTRACTION PENDING",
            Self::ExtractedContentVerified => {
                "INCOMPLETE — EXTRACTED CONTENT VERIFIED; CLEAN SUITE PENDING"
            }
            Self::Complete => "PASS",
        }
    }

    fn archive_result(self) -> &'static str {
        match self {
            Self::SourceSuitePassed => "pending",
            Self::ArchiveValidated | Self::ExtractedContentVerified | Self::Complete => "pass",
        }
    }

    fn extracted_result(self) -> &'static str {
        match self {
            Self::SourceSuitePassed | Self::ArchiveValidated => "pending",
            Self::ExtractedContentVerified | Self::Complete => "pass",
        }
    }

    fn clean_suite_result(self) -> &'static str {
        match self {
            Self::Complete => "pass",
            Self::SourceSuitePassed | Self::ArchiveValidated | Self::ExtractedContentVerified => {
                "pending"
            }
        }
    }
}

struct ToolVersions {
    stable_rustc: String,
    msrv_rustc: String,
    cargo: String,
    mdbook: String,
    git: String,
    tar: String,
    gzip: String,
    sha256sum: String,
    cargo_deny: String,
}

impl ToolVersions {
    fn observe(root: &Path) -> Result<Self, String> {
        Ok(Self {
            stable_rustc: command_output(root, "rustc", &["+stable", "--version", "--verbose"])?,
            msrv_rustc: command_output(root, "rustc", &["+1.85.0", "--version", "--verbose"])?,
            cargo: command_output(root, "cargo", &["+stable", "--version"])?,
            mdbook: command_output(root, "mdbook", &["--version"])?,
            git: command_output(root, "git", &["--version"])?,
            tar: first_line(&command_output(root, "tar", &["--version"])?).to_owned(),
            // RFC 028: `gzip` already runs on every clean extraction (`tar
            // --gzip`) and now also produces the uncompressed-tar identity
            // anchor, so it belongs in the evidence bundle beside `tar`.
            gzip: first_line(&command_output(root, "gzip", &["--version"])?).to_owned(),
            sha256sum: first_line(&command_output(root, "sha256sum", &["--version"])?).to_owned(),
            // RFC 026: the supply-chain gate is enforced, so the tool that
            // runs it belongs in the evidence bundle beside the compiler.
            cargo_deny: command_output(root, "cargo", &["deny", "--version"])?,
        })
    }
}

fn first_line(value: &str) -> &str {
    value.lines().next().unwrap_or(value)
}

fn write_evidence(
    candidate: &Candidate,
    evidence: &Path,
    archive_name: &str,
    digests: Option<&ArchiveDigests<'_>>,
    stage: EvidenceStage,
) -> Result<(), String> {
    let tools = ToolVersions::observe(evidence)?;
    let text = render_evidence(candidate, archive_name, digests, stage, &tools);
    fs::write(evidence.join("EVIDENCE.md"), text)
        .map_err(|error| format!("cannot write evidence record: {error}"))?;
    let changelog = fs::read_to_string(CHANGELOG_PATH)
        .map_err(|error| format!("cannot read {CHANGELOG_PATH}: {error}"))?;
    let notes = render_release_notes(candidate, &changelog, digests, &tools)?;
    fs::write(evidence.join("RELEASE_NOTES.md"), notes)
        .map_err(|error| format!("cannot write release notes: {error}"))
}

/// RFC 056 S1/S4: the version's `CHANGELOG.md` section, from its `## [<version>]`
/// heading line (inclusive) to the line before the next `## [` heading, with the
/// `**Release status:**` marker and the blank line that follows it removed. Calls
/// the existing `parse_changelog_release_status` first (RFC 056 Amendment 1), so a
/// fourth status phrasing fails closed rather than being silently dropped — reused,
/// not reimplemented, the same reasoning RFC 051 and RFC 053 applied to their own
/// shared parsers. Pure over the supplied source, so every case is testable on
/// literals without a file on disk.
fn changelog_release_section(source: &str, version: &str) -> Result<String, String> {
    parse_changelog_release_status(source, version)?;

    let heading_prefix = format!("## [{version}]");
    let lines: Vec<&str> = source.lines().collect();
    let is_heading = |line: &&str| {
        line.strip_prefix(&heading_prefix)
            .map(|suffix| suffix.is_empty() || suffix.starts_with(char::is_whitespace))
            .unwrap_or(false)
    };
    let mut headings = lines
        .iter()
        .enumerate()
        .filter(|(_, line)| is_heading(line));
    let Some((heading_index, heading_line)) = headings.next() else {
        return Err(format!("no `{heading_prefix}` heading in {CHANGELOG_PATH}"));
    };
    if headings.next().is_some() {
        return Err(format!(
            "more than one `{heading_prefix}` heading in {CHANGELOG_PATH}"
        ));
    }

    let after_heading = &lines[heading_index + 1..];
    let status_offset = after_heading
        .iter()
        .position(|line| !line.trim().is_empty())
        .ok_or_else(|| format!("`{heading_prefix}` heading has no release-status line"))?;
    let mut body_start = heading_index + 1 + status_offset + 1;
    if lines
        .get(body_start)
        .is_some_and(|line| line.trim().is_empty())
    {
        body_start += 1;
    }

    let end = lines[body_start..]
        .iter()
        .position(|line| line.starts_with("## ["))
        .map(|offset| body_start + offset)
        .unwrap_or(lines.len());

    let mut section = String::from(*heading_line);
    section.push('\n');
    for line in &lines[body_start..end] {
        section.push('\n');
        section.push_str(line);
    }
    Ok(section.trim_end().to_owned())
}

/// RFC 056 S1: `RELEASE_NOTES.md`, rendered — never typed — from three inputs the
/// gate already holds: the version's `CHANGELOG.md` section with its status line
/// dropped, the RFC 028 anchor block (S3), and the recorded tool versions. Follows
/// `render_evidence`'s shape so every branch is testable on literals, and never
/// reads a tag — `release-gate` runs on every slice, long before any tag exists.
///
/// **No anchor block when `digests` is `None`** (the `SourceSuitePassed` stage,
/// before the archive and its digests exist): a notes file that states a blank
/// hash is worse than one that states none.
fn render_release_notes(
    candidate: &Candidate,
    changelog_source: &str,
    digests: Option<&ArchiveDigests<'_>>,
    tools: &ToolVersions,
) -> Result<String, String> {
    let mut blocks = vec![changelog_release_section(
        changelog_source,
        &candidate.version,
    )?];
    if let Some(digests) = digests {
        blocks.push(format!(
            "## Verifying this release\n\n\
             The identity of this release's source is the SHA-256 of its **uncompressed** tar\n\
             archive (RFC 028):\n\n\
             \u{20}\u{20}\u{20}\u{20}{uncompressed}\n\n\
             Reproduce it from this tag:\n\n\
             \u{20}\u{20}\u{20}\u{20}git archive --format=tar {version} | sha256sum\n\n\
             **GitHub's own \"Source code (zip)\" and \"Source code (tar.gz)\" downloads on this\n\
             page are not that identity.** Gzip output is not byte-reproducible across\n\
             environments — two builds of identical content differ — which is why this\n\
             project anchors the uncompressed tar instead.\n\n\
             This page records distribution, not publication. Whether this version is on\n\
             crates.io is stated in `CHANGELOG.md`.",
            uncompressed = digests.uncompressed,
            version = candidate.version,
        ));
    }
    blocks.push(format!(
        "## Tool versions\n\n\
         ```text\n{stable_rustc}\n{msrv_rustc}\n{cargo}\n{mdbook}\n{git}\n{tar}\n{gzip}\n{sha256sum}\n{cargo_deny}\n```",
        stable_rustc = tools.stable_rustc,
        msrv_rustc = tools.msrv_rustc,
        cargo = tools.cargo,
        mdbook = tools.mdbook,
        git = tools.git,
        tar = tools.tar,
        gzip = tools.gzip,
        sha256sum = tools.sha256sum,
        cargo_deny = tools.cargo_deny,
    ));
    let mut notes = blocks.join("\n\n");
    notes.push('\n');
    Ok(notes)
}

fn render_evidence(
    candidate: &Candidate,
    archive_name: &str,
    digests: Option<&ArchiveDigests<'_>>,
    stage: EvidenceStage,
    tools: &ToolVersions,
) -> String {
    let (digest, uncompressed_digest) = match digests {
        Some(digests) => (digests.archive, digests.uncompressed),
        None => ("pending", "pending"),
    };
    format!(
        "# RFC 019 Release-Gate Evidence\n\n\
         **Status:** {status}  \n\
         **Revision:** `{revision}`  \n\
         **Candidate version:** `{version}`  \n\
         **Candidate identity:** {identity}  \n\
         **Archive:** `{archive_name}`  \n\
         **Archive SHA-256:** `{digest}`  \n\
         **Uncompressed tar SHA-256:** `{uncompressed_digest}`  \n\
         **Tracked regular files:** {tracked_files}  \n\
         **Archive layout/type/file-set/digest validation:** {archive_result}  \n\
         **Extracted Git-object content and executable-mode identity:** {extracted_result}  \n\
         **Publication:** not performed or authorized\n\n\
         The uncompressed tar SHA-256 is the cross-environment identity of this source\n\
         artifact's content and layout. The archive SHA-256 identifies this build's bytes\n\
         and is not expected to reproduce in another environment (RFC 028).\n\n\
         ## Gate results\n\n\
         - Source-tree format, Clippy, tests/doc-tests, Rust 1.85 check, architecture aggregate, and mdBook: pass.\n\
         - Package construction plus path/type/file-set/digest validation: {archive_result}.\n\
         - Extracted Git-object content and executable-mode identity: {extracted_result}.\n\
         - Clean-extraction complete applicable suite: {clean_suite_result}.\n\n\
         ## Tool versions\n\n\
         ```text\n{stable_rustc}\n{msrv_rustc}\n{cargo}\n{mdbook}\n{git}\n{tar}\n{gzip}\n{sha256sum}\n{cargo_deny}\n```\n\n\
         ## Evidence classes\n\n\
         Source-tree and clean-extraction results are separate phases of the same command.\n\
         Target-profile advisory-unavailable/documented-only and size-budget advisory\n\
         classifications remain as printed by `cargo xtask check`; they are not promoted\n\
         to enforced evidence. See `TRACKED_CONTENT_MANIFEST.tsv` for normalized tracked\n\
         file mode/object/path identity.\n",
        status = stage.status(),
        revision = candidate.revision,
        version = candidate.version,
        identity = candidate.reference.label(),
        tracked_files = candidate.entries.len(),
        archive_result = stage.archive_result(),
        extracted_result = stage.extracted_result(),
        clean_suite_result = stage.clean_suite_result(),
        stable_rustc = tools.stable_rustc,
        msrv_rustc = tools.msrv_rustc,
        cargo = tools.cargo,
        mdbook = tools.mdbook,
        git = tools.git,
        tar = tools.tar,
        gzip = tools.gzip,
        sha256sum = tools.sha256sum,
        cargo_deny = tools.cargo_deny,
    )
}

fn run_checked(root: &Path, program: &str, args: &[&str]) -> Result<(), String> {
    eprintln!("  $ {program} {}", args.join(" "));
    let status = Command::new(program)
        .args(args)
        .current_dir(root)
        .status()
        .map_err(|error| format!("cannot run {program}: {error}"))?;
    if status.success() {
        Ok(())
    } else {
        Err(format!("{program} exited with {status}"))
    }
}

fn command_output(root: &Path, program: &str, args: &[&str]) -> Result<String, String> {
    let output = Command::new(program)
        .args(args)
        .current_dir(root)
        .output()
        .map_err(|error| format!("cannot run {program}: {error}"))?;
    if !output.status.success() {
        return Err(format!("{program} exited with {}", output.status));
    }
    String::from_utf8(output.stdout)
        .map(|value| value.trim_end().to_owned())
        .map_err(|_| format!("{program} output is not UTF-8"))
}

struct TempGuard {
    source: PathBuf,
    path: PathBuf,
    marker: String,
}

impl TempGuard {
    fn create(source: &Path, path: &Path, revision: &str) -> Result<Self, String> {
        let expected = source.join(".git-exclude/tmp/release-gate");
        if path != expected {
            return Err("refusing unexpected release-gate temporary path".to_owned());
        }
        fs::create_dir_all(
            path.parent()
                .ok_or_else(|| "temporary path has no parent".to_owned())?,
        )
        .map_err(|error| format!("cannot create temporary parent: {error}"))?;
        fs::create_dir(path).map_err(|error| {
            format!(
                "temporary directory {} must be absent before the gate: {error}",
                path.display()
            )
        })?;
        let marker = format!("loeres-release-gate:{revision}\n");
        fs::write(path.join("OWNED"), &marker)
            .map_err(|error| format!("cannot write temporary ownership marker: {error}"))?;
        Ok(Self {
            source: source.to_owned(),
            path: path.to_owned(),
            marker,
        })
    }
}

impl Drop for TempGuard {
    fn drop(&mut self) {
        let expected = self.source.join(".git-exclude/tmp/release-gate");
        let owned = fs::read_to_string(self.path.join("OWNED"));
        let marker_matches = owned
            .as_deref()
            .map(|value| value == self.marker)
            .unwrap_or(false);
        if self.path == expected && marker_matches {
            if let Err(error) = fs::remove_dir_all(&self.path) {
                eprintln!(
                    "[release-gate] warning: cannot remove owned temporary directory {}: {error}",
                    self.path.display()
                );
            }
        } else {
            eprintln!(
                "[release-gate] warning: ownership check failed; retained {}",
                self.path.display()
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{
        ArchiveDigests, EvidenceStage, ToolVersions, changelog_release_section, render_evidence,
        render_release_notes, require_release_inputs, sha256, uncompressed_tar_sha256,
        validate_archive_listing, validate_archive_types, workflow_files_are_required_inputs,
    };
    use crate::checks::release_gate::{Candidate, CandidateRef, TrackedEntry};
    use std::fs;
    use std::io::Write;
    use std::path::{Path, PathBuf};
    use std::process::{Command, Stdio};
    use std::sync::atomic::{AtomicUsize, Ordering};

    fn entry(path: &str) -> TrackedEntry {
        TrackedEntry {
            mode: "100644".to_owned(),
            object: "a".repeat(40),
            path: path.to_owned(),
        }
    }

    fn candidate(reference: CandidateRef) -> Candidate {
        Candidate {
            version: "0.20.1".to_owned(),
            revision: "b".repeat(40),
            reference,
            entries: vec![entry("Cargo.toml")],
        }
    }

    fn tools() -> ToolVersions {
        ToolVersions {
            stable_rustc: "rustc stable".to_owned(),
            msrv_rustc: "rustc 1.85.0".to_owned(),
            cargo: "cargo stable".to_owned(),
            mdbook: "mdbook 0.5.4".to_owned(),
            git: "git version test".to_owned(),
            tar: "tar test".to_owned(),
            gzip: "gzip test".to_owned(),
            sha256sum: "sha256sum test".to_owned(),
            cargo_deny: "cargo-deny test".to_owned(),
        }
    }

    #[test]
    fn archive_listing_requires_exact_tracked_file_set() {
        let expected = [entry("Cargo.toml"), entry("docs/src/index.md")];
        assert!(
            validate_archive_listing(
                &["Cargo.toml", "docs/", "docs/src/", "docs/src/index.md"],
                &expected
            )
            .is_ok()
        );
        assert!(validate_archive_listing(&["Cargo.toml", "docs/src/extra.md"], &expected).is_err());
        assert!(validate_archive_listing(&["Cargo.toml", "Cargo.toml"], &expected).is_err());
    }

    #[test]
    fn archive_types_allow_only_regular_files_and_directories() {
        assert!(validate_archive_types(&["-rw-r--r-- file", "drwxr-xr-x dir/"], 2).is_ok());
        for special in [
            "lrwxrwxrwx symlink",
            "hrw-r--r-- hardlink",
            "prw-r--r-- fifo",
            "crw-r--r-- device",
        ] {
            assert!(validate_archive_types(&[special], 1).is_err());
        }
        assert!(validate_archive_types(&["-rw-r--r-- file"], 2).is_err());
    }

    #[test]
    fn required_release_inputs_cannot_be_satisfied_by_removing_any_single_entry() {
        // RFC 059 S1: the prior test built its fixture from `REQUIRED_FILES`
        // itself, so deleting an entry from the constant also deleted it
        // from the fixture — the assertion could not fail by shrinking its
        // own subject. This shape, generalized from the `EXAMPLE_REGISTRY`
        // precedent (`doc_currency.rs`'s `registry_symmetry_*` tests) to
        // every index, removes exactly one entry at a time and requires
        // `require_release_inputs` to fail, naming it. The constant may
        // still supply the *baseline* fixture; what must not be derived
        // from it is the *expectation*, and the per-entry loop below is
        // that expectation.
        let full_entries = || {
            let mut entries = super::REQUIRED_FILES
                .iter()
                .map(|path| entry(path))
                .collect::<Vec<_>>();
            for path in [
                "crates/loeres/src/lib.rs",
                "xtask/src/main.rs",
                "docs/src/index.md",
                "rfcs/README.md",
                "conformance/README.md",
                "examples/device-box-pfo/Cargo.toml",
            ] {
                if !entries.iter().any(|entry| entry.path == path) {
                    entries.push(entry(path));
                }
            }
            entries
        };

        assert!(
            require_release_inputs(&full_entries()).is_ok(),
            "the full REQUIRED_FILES set, plus one representative per source family, must pass"
        );

        for omitted in super::REQUIRED_FILES {
            let entries: Vec<TrackedEntry> = full_entries()
                .into_iter()
                .filter(|entry| entry.path != *omitted)
                .collect();
            let result = require_release_inputs(&entries);
            assert!(
                result.is_err(),
                "removing `{omitted}` must fail require_release_inputs, not merely shrink a \
                 fixture that already derives from REQUIRED_FILES"
            );
            assert!(
                result.unwrap_err().contains(omitted),
                "the failure for removing `{omitted}` must name it"
            );
        }
    }

    /// A scratch `.github/workflows/`-shaped directory, cleaned up on drop.
    /// RFC 059 corrections handoff C1: `workflow_files_are_required_inputs`
    /// reads a real directory, so its tests need one too, rather than a
    /// synthetic `TrackedEntry` list — the question is "what files actually
    /// exist there", which a fixture built from `REQUIRED_FILES` itself
    /// cannot pose (A2.1's lesson, applied here on purpose).
    struct WorkflowsDirFixture {
        root: PathBuf,
    }

    impl WorkflowsDirFixture {
        fn with_files(names: &[&str]) -> Self {
            static NEXT: AtomicUsize = AtomicUsize::new(0);
            let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(format!(
                "../target/xtask-tests/release-gate-workflows-dir-{}-{}",
                std::process::id(),
                NEXT.fetch_add(1, Ordering::Relaxed)
            ));
            fs::create_dir_all(&root).expect("scratch workflows directory");
            for name in names {
                fs::write(root.join(name), "name: placeholder\non:\n  push:\n")
                    .expect("write scratch workflow file");
            }
            Self { root }
        }
    }

    impl Drop for WorkflowsDirFixture {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.root);
        }
    }

    #[test]
    fn workflow_files_are_required_inputs_accepts_the_real_directory() {
        assert!(
            workflow_files_are_required_inputs(Path::new(
                &(PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../.github/workflows"))
            ))
            .is_ok()
        );
    }

    #[test]
    fn workflow_files_are_required_inputs_fails_closed_on_an_unlisted_workflow_file() {
        let fixture = WorkflowsDirFixture::with_files(&["ci.yml", "scratch-c1-proof.yml"]);
        let result = workflow_files_are_required_inputs(&fixture.root);
        assert!(
            result.is_err(),
            "an unlisted workflow file must fail, not pass silently"
        );
        let error = result.unwrap_err();
        assert!(error.contains("scratch-c1-proof.yml"), "{error}");
    }

    #[test]
    fn workflow_files_are_required_inputs_ignores_non_yml_extensions() {
        let fixture = WorkflowsDirFixture::with_files(&["ci.yml", "notes.txt"]);
        assert!(
            workflow_files_are_required_inputs(&fixture.root).is_ok(),
            "a non-.yml file must not be read as an unlisted workflow"
        );
    }

    fn digests<'a>(archive: &'a str, uncompressed: &'a str) -> ArchiveDigests<'a> {
        ArchiveDigests {
            archive,
            uncompressed,
        }
    }

    #[test]
    fn changelog_section_well_formed_renders_without_the_status_line() {
        let source = "## [0.20.1] — note\n\n\
             **Release status:** unreleased\n\n\
             Body line one.\nBody line two.\n";
        let section = changelog_release_section(source, "0.20.1").expect("well-formed section");
        assert_eq!(
            section, "## [0.20.1] — note\n\nBody line one.\nBody line two.",
            "the heading must be followed by exactly one blank line, then the body verbatim"
        );
    }

    #[test]
    fn changelog_section_stops_before_the_next_heading() {
        let source = "## [0.20.1] — note\n\n\
             **Release status:** unreleased\n\n\
             Current body.\n\n\
             ## [0.20.0] — older subtitle\n\n\
             **Release status:** released\n\n\
             Older body.\n";
        let section = changelog_release_section(source, "0.20.1").expect("section");
        assert!(section.contains("Current body."));
        assert!(!section.contains("older subtitle"), "{section}");
        assert!(!section.contains("Older body."), "{section}");
    }

    #[test]
    fn changelog_section_missing_heading_fails_closed() {
        let source = "## [0.20.0] — note\n\n**Release status:** released\n\nBody.\n";
        assert!(changelog_release_section(source, "0.20.1").is_err());
    }

    #[test]
    fn changelog_section_duplicate_heading_fails_closed() {
        let source = "## [0.20.1] — first\n\n\
             **Release status:** unreleased\n\n\
             First body.\n\n\
             ## [0.20.1] — second\n\n\
             **Release status:** unreleased\n\n\
             Second body.\n";
        assert!(changelog_release_section(source, "0.20.1").is_err());
    }

    #[test]
    fn changelog_section_rejects_a_fourth_status_phrasing() {
        let source = "## [0.20.1] — note\n\n**Release status:** sideways\n\nBody.\n";
        let error = changelog_release_section(source, "0.20.1").unwrap_err();
        assert!(error.contains("not one of"), "{error}");
    }

    #[test]
    fn release_notes_omit_the_anchor_block_when_digests_are_not_yet_known() {
        let source = "## [0.20.1] — note\n\n**Release status:** unreleased\n\nBody.\n";
        let notes = render_release_notes(
            &candidate(CandidateRef::LocalDryRun),
            source,
            None,
            &tools(),
        )
        .expect("notes render");
        assert!(!notes.contains("Verifying this release"), "{notes}");
        assert!(!notes.contains("uncompressed"), "{notes}");
        assert!(notes.contains("Tool versions"));
    }

    #[test]
    fn release_notes_render_the_anchor_block_substituted_from_the_gates_own_digests() {
        let source = "## [0.20.1] — note\n\n\
             **Release status:** released (tagged 2026-01-01, distributed 2026-01-01); \
             not published to crates.io\n\n\
             Body.\n";
        let notes = render_release_notes(
            &candidate(CandidateRef::LocalDryRun),
            source,
            Some(&digests(&"c".repeat(64), &"d".repeat(64))),
            &tools(),
        )
        .expect("notes render");
        assert!(notes.contains("Verifying this release"));
        assert!(notes.contains(&"d".repeat(64)));
        assert!(notes.contains("git archive --format=tar 0.20.1 | sha256sum"));
        assert!(!notes.contains("Release status"), "{notes}");
    }

    /// Repair handoff S1: the page used to state a second digest, of the
    /// gate's own compressed archive, that no reader could compare against
    /// anything -- never attached, and reproducing a different value on
    /// every machine that builds it. Deleted, with this guard so the
    /// deletion does not come back silently (`release_notes_state_no_
    /// unpublished_release_count`'s own doc comment names that failure
    /// mode). The `"c".repeat(64)` fixture value above is `ArchiveDigests.
    /// archive`, still used by `render_evidence` for `EVIDENCE.md` -- this
    /// guard is about the release page only.
    #[test]
    fn release_notes_never_state_a_compressed_archive_digest() {
        let source = "## [0.20.1] — note\n\n\
             **Release status:** released (tagged 2026-01-01, distributed 2026-01-01); \
             not published to crates.io\n\n\
             Body.\n";
        let notes = render_release_notes(
            &candidate(CandidateRef::LocalDryRun),
            source,
            Some(&digests(&"c".repeat(64), &"d".repeat(64))),
            &tools(),
        )
        .expect("notes render");
        assert!(!notes.contains(&"c".repeat(64)), "{notes}");
        assert!(notes.contains(&"d".repeat(64)), "{notes}");
    }

    /// RFC 063 S1: the "N releases ... were distributed and never
    /// published" sentence is deleted, not left to be silently
    /// re-introduced — it was a claim that went false the moment any
    /// later release published, on an immutable page (RFC 063 §1.1). A
    /// deletion with no guard is a deletion that comes back.
    #[test]
    fn release_notes_state_no_unpublished_release_count() {
        let source = "## [0.20.1] — note\n\n\
             **Release status:** released (tagged 2026-01-01, distributed 2026-01-01); \
             not published to crates.io\n\n\
             Body.\n";
        let notes = render_release_notes(
            &candidate(CandidateRef::LocalDryRun),
            source,
            Some(&digests(&"c".repeat(64), &"d".repeat(64))),
            &tools(),
        )
        .expect("notes render");
        assert!(!notes.contains("never published"), "{notes}");
        assert!(!notes.contains("distributed and"), "{notes}");
        assert!(
            notes.contains("records distribution, not publication"),
            "{notes}"
        );
    }

    #[test]
    fn pre_extraction_evidence_keeps_content_and_mode_pending() {
        let text = render_evidence(
            &candidate(CandidateRef::LocalDryRun),
            "loeres-v0.20.1.tar.gz",
            Some(&digests(&"c".repeat(64), &"d".repeat(64))),
            EvidenceStage::ArchiveValidated,
            &tools(),
        );
        assert!(text.contains("ARCHIVE VALIDATED; EXTRACTION PENDING"));
        assert!(text.contains("Archive layout/type/file-set/digest validation:** pass"));
        assert!(
            text.contains("Extracted Git-object content and executable-mode identity:** pending")
        );
        assert!(text.contains("Clean-extraction complete applicable suite: pending"));
    }

    #[test]
    fn post_verification_evidence_promotes_only_extracted_identity() {
        let text = render_evidence(
            &candidate(CandidateRef::LocalDryRun),
            "loeres-v0.20.1.tar.gz",
            Some(&digests(&"c".repeat(64), &"d".repeat(64))),
            EvidenceStage::ExtractedContentVerified,
            &tools(),
        );
        assert!(text.contains("EXTRACTED CONTENT VERIFIED; CLEAN SUITE PENDING"));
        assert!(text.contains("Extracted Git-object content and executable-mode identity:** pass"));
        assert!(text.contains("Clean-extraction complete applicable suite: pending"));
    }

    #[test]
    fn evidence_heading_is_neutral_and_identity_is_candidate_specific() {
        let local = render_evidence(
            &candidate(CandidateRef::LocalDryRun),
            "loeres-v0.20.1.tar.gz",
            None,
            EvidenceStage::SourceSuitePassed,
            &tools(),
        );
        let tagged = render_evidence(
            &candidate(CandidateRef::Tag("0.20.1".to_owned())),
            "loeres-v0.20.1.tar.gz",
            Some(&digests(&"c".repeat(64), &"d".repeat(64))),
            EvidenceStage::Complete,
            &tools(),
        );
        assert!(local.starts_with("# RFC 019 Release-Gate Evidence"));
        assert!(local.contains("local dry run (no tag assertion)"));
        assert!(tagged.starts_with("# RFC 019 Release-Gate Evidence"));
        assert!(tagged.contains("validated tag `0.20.1`"));
        assert!(tagged.contains("**Status:** PASS"));
        assert!(tagged.contains("Clean-extraction complete applicable suite: pass"));
    }

    /// RFC 028 §13: the archive SHA-256 identifies this build's bytes; the
    /// uncompressed tar SHA-256 is the cross-environment identity. Both must
    /// appear, in that order, with the paragraph naming what each means.
    #[test]
    fn rendered_evidence_orders_archive_digest_before_uncompressed_digest() {
        let text = render_evidence(
            &candidate(CandidateRef::LocalDryRun),
            "loeres-v0.20.1.tar.gz",
            Some(&digests(&"c".repeat(64), &"d".repeat(64))),
            EvidenceStage::Complete,
            &tools(),
        );
        let archive_at = text
            .find("**Archive SHA-256:**")
            .expect("archive digest label present");
        let uncompressed_at = text
            .find("**Uncompressed tar SHA-256:**")
            .expect("uncompressed digest label present");
        assert!(
            archive_at < uncompressed_at,
            "Archive SHA-256 must precede Uncompressed tar SHA-256"
        );
        assert!(text.contains(&format!("`{}`", "c".repeat(64))));
        assert!(text.contains(&format!("`{}`", "d".repeat(64))));
        assert!(text.contains(
            "The uncompressed tar SHA-256 is the cross-environment identity of this source\n\
             artifact's content and layout. The archive SHA-256 identifies this build's bytes\n\
             and is not expected to reproduce in another environment (RFC 028)."
        ));
    }

    #[test]
    fn pending_evidence_marks_both_digests_pending() {
        let text = render_evidence(
            &candidate(CandidateRef::LocalDryRun),
            "loeres-v0.20.1.tar.gz",
            None,
            EvidenceStage::SourceSuitePassed,
            &tools(),
        );
        assert!(text.contains("**Archive SHA-256:** `pending`"));
        assert!(text.contains("**Uncompressed tar SHA-256:** `pending`"));
    }

    // -------------------------------------------------------------------
    // RFC 028: uncompressed_tar_sha256
    // -------------------------------------------------------------------

    struct GzipFixture {
        root: PathBuf,
    }

    impl GzipFixture {
        /// Compress `data` at gzip `level` (e.g. `"-1"`, `"-9"`) with `-n` (no
        /// name/mtime, for a deterministic header) and write the result to a
        /// fresh scratch file. Returns the fixture (whose `Drop` cleans up)
        /// and the archive's path.
        fn compress(data: &[u8], level: &str) -> (Self, PathBuf) {
            static NEXT: AtomicUsize = AtomicUsize::new(0);
            let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(format!(
                "../target/xtask-tests/release-gate-gzip-{}-{}",
                std::process::id(),
                NEXT.fetch_add(1, Ordering::Relaxed)
            ));
            fs::create_dir_all(&root).expect("scratch directory");

            let mut gzip = Command::new("gzip")
                .arg(level)
                .arg("-n")
                .arg("-c")
                .stdin(Stdio::piped())
                .stdout(Stdio::piped())
                .spawn()
                .expect("gzip available in test environment");
            gzip.stdin
                .take()
                .expect("gzip stdin pipe")
                .write_all(data)
                .expect("write to gzip stdin");
            let output = gzip.wait_with_output().expect("gzip terminates");
            assert!(output.status.success(), "gzip {level} failed");

            let archive = root.join("archive.gz");
            fs::write(&archive, &output.stdout).expect("write compressed archive");
            (Self { root }, archive)
        }
    }

    impl Drop for GzipFixture {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.root);
        }
    }

    /// Deterministic, non-trivially-compressible bytes, large enough that
    /// `gzip -1` and `gzip -9` produce different compressed output — the
    /// stated precondition this test asserts rather than assumes.
    fn incompressible_bytes(len: usize) -> Vec<u8> {
        let mut data = Vec::with_capacity(len);
        let mut state = 0x2545_F491_4F6C_DD1Du64;
        while data.len() < len {
            state = state.wrapping_mul(6364136223846793005).wrapping_add(1);
            data.extend_from_slice(&state.to_le_bytes());
        }
        data.truncate(len);
        data
    }

    #[test]
    fn uncompressed_digest_matches_across_gzip_levels_while_archive_digests_differ() {
        let data = incompressible_bytes(64 * 1024);
        let (_low_fixture, archive_low) = GzipFixture::compress(&data, "-1");
        let (_high_fixture, archive_high) = GzipFixture::compress(&data, "-9");

        let root = Path::new(".");
        let archive_digest_low = sha256(root, &archive_low).expect("sha256 of gzip -1 output");
        let archive_digest_high = sha256(root, &archive_high).expect("sha256 of gzip -9 output");
        assert_ne!(
            archive_digest_low, archive_digest_high,
            "gzip -1 and gzip -9 must compress this input to different bytes, \
             or this test proves nothing"
        );

        let uncompressed_low =
            uncompressed_tar_sha256(root, &archive_low).expect("uncompressed digest of gzip -1");
        let uncompressed_high =
            uncompressed_tar_sha256(root, &archive_high).expect("uncompressed digest of gzip -9");
        assert_eq!(
            uncompressed_low, uncompressed_high,
            "the same content compressed at two levels must yield the same \
             uncompressed-tar identity"
        );
    }

    #[test]
    fn uncompressed_digest_fails_closed_on_non_gzip_input() {
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(format!(
            "../target/xtask-tests/release-gate-not-gzip-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir_all(&root).expect("scratch directory");
        let plain = root.join("plain.txt");
        fs::write(&plain, b"not a gzip stream at all").expect("write plain file");

        let result = uncompressed_tar_sha256(Path::new("."), &plain);
        assert!(
            result.is_err(),
            "a non-gzip file must fail closed, never return a digest"
        );

        let _ = fs::remove_dir_all(&root);
    }
}
