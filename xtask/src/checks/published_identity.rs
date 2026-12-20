//! `published-identity` — RFC 066 S1: two SHA-256 digests per published crate
//! (`published_metadata::PUBLISHED_CRATES`), reproducible from a checkout of the
//! tag that published them, recorded in that release's own `CHANGELOG.md` entry.
//!
//! **Not a gate.** `cargo xtask check` never calls `run`. `cargo package` needs the
//! registry to resolve a dependent's internal siblings, and before publication five
//! of the six crates cannot be packaged at all (measured: at an unpublished workspace
//! version, `loeres` alone exits `0`; the other five exit `101`, "candidate versions
//! found which didn't match"). A subcommand that only succeeds after publication
//! cannot be a precondition of publishing it.
//!
//! - **Package SHA-256** — of the `.crate` file itself. Reproducible only with the
//!   cargo version this run names, because `cargo package`'s tar mtime field differs
//!   across cargo versions even when every extracted byte is identical.
//! - **Content SHA-256** — of a manifest of `sha256  path` lines, one per file
//!   extracted from the `.crate`, sorted bytewise **by path**, with the
//!   `<name>-<version>/` root prefix stripped. This is the cross-environment
//!   identity: two cargo versions that disagree on the package digest agree on this
//!   one when the content is actually the same.
//!
//! `--against-registry` (RFC 067 S2) is a second, independent mode on this same
//! subcommand: it reaches no registry resolution and runs no `cargo package`, so
//! it works at any time, including after publication. It closes the one link
//! `--check` cannot -- that the registry's own `cksum` for the workspace version
//! equals the recorded **package** digest, and that the version is not yanked --
//! by shelling out to `curl` against the sparse index. Still not a gate; still
//! never called from `cargo xtask check`, which stays offline (RFC 067 S6).

use super::published_metadata::PUBLISHED_CRATES;
use std::collections::BTreeMap;
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

/// The marker this project's half of the contract is built around: the one
/// `**Published artifact identity.**` block a release's `CHANGELOG.md` entry
/// carries. `pub(crate)` so `doc_currency`'s shape-only assertions (RFC 066 §2.4)
/// parse the same block this module's own `--check` compares against, rather than
/// two independent ideas of what the block is drifting apart.
pub(crate) const PUBLISHED_ARTIFACT_IDENTITY_MARKER: &str = "**Published artifact identity.**";

/// Both anchors for one published crate.
struct Digests {
    package: String,
    content: String,
}

pub fn run(args: &[String]) -> bool {
    if args.iter().any(|arg| arg == "--against-registry") {
        return run_against_registry();
    }
    eprintln!("[published-identity] RFC 066 S1 two-anchor published artifact identity");
    let check = args.iter().any(|arg| arg == "--check");
    let version = match workspace_version() {
        Ok(version) => version,
        Err(error) => {
            eprintln!("  VERSION: {error}");
            eprintln!("[published-identity] FAIL");
            return false;
        }
    };
    let cargo = match cargo_version() {
        Ok(cargo) => cargo,
        Err(error) => {
            eprintln!("  CARGO: {error}");
            eprintln!("[published-identity] FAIL");
            return false;
        }
    };
    eprintln!("  cargo {cargo}, workspace version {version}");

    let mut computed: Vec<(&str, Digests)> = Vec::new();
    let mut packaging_ok = true;
    for &name in PUBLISHED_CRATES {
        match digests_for(name, &version) {
            Ok(digests) => {
                eprintln!(
                    "  {name}: package {} content {}",
                    digests.package, digests.content
                );
                computed.push((name, digests));
            }
            Err(error) => {
                eprintln!(
                    "  {name}: {error} -- this subcommand reproduces a *published* artifact, so \
                     it must run from a checkout of the tag that published it, where every \
                     internal dependency it names already resolves on crates.io"
                );
                packaging_ok = false;
            }
        }
    }
    if !packaging_ok {
        eprintln!("[published-identity] FAIL (packaging)");
        return false;
    }

    let ok = if check {
        check_against_changelog(&version, &computed)
    } else {
        true
    };
    eprintln!("[published-identity] {}", if ok { "PASS" } else { "FAIL" });
    ok
}

fn digests_for(name: &str, version: &str) -> Result<Digests, String> {
    let output = Command::new(env!("CARGO"))
        .args(["package", "-p", name, "--no-verify"])
        .output()
        .map_err(|error| format!("cannot run cargo package: {error}"))?;
    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        let reason = stderr
            .lines()
            .find_map(|line| line.strip_prefix("error: "))
            .unwrap_or("cargo package produced no `error: ` line");
        return Err(format!(
            "cargo package exited with {}: {reason}",
            output.status
        ));
    }
    let archive = Path::new("target/package").join(format!("{name}-{version}.crate"));
    let package = sha256_file(&archive)?;
    let content = content_digest(&archive, name, version)?;
    Ok(Digests { package, content })
}

fn sha256_file(path: &Path) -> Result<String, String> {
    let output = Command::new("sha256sum")
        .arg(path)
        .output()
        .map_err(|error| format!("cannot run sha256sum: {error}"))?;
    if !output.status.success() {
        return Err(format!("sha256sum exited with {}", output.status));
    }
    parse_digest(&String::from_utf8_lossy(&output.stdout))
}

fn sha256_bytes(bytes: &[u8]) -> Result<String, String> {
    let mut child = Command::new("sha256sum")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .map_err(|error| format!("cannot run sha256sum: {error}"))?;
    child
        .stdin
        .take()
        .ok_or_else(|| "sha256sum produced no stdin pipe".to_owned())?
        .write_all(bytes)
        .map_err(|error| format!("cannot write to sha256sum: {error}"))?;
    let output = child
        .wait_with_output()
        .map_err(|error| format!("cannot wait for sha256sum: {error}"))?;
    if !output.status.success() {
        return Err(format!("sha256sum exited with {}", output.status));
    }
    parse_digest(&String::from_utf8_lossy(&output.stdout))
}

fn parse_digest(stdout: &str) -> Result<String, String> {
    let digest = stdout
        .split_whitespace()
        .next()
        .ok_or_else(|| "sha256sum returned no digest".to_owned())?;
    if digest.len() != 64 || !digest.bytes().all(|byte| byte.is_ascii_hexdigit()) {
        return Err(format!("sha256sum returned invalid digest `{digest}`"));
    }
    Ok(digest.to_ascii_lowercase())
}

/// Extract `archive` into its own fresh temporary directory, compute the content
/// digest, and remove the directory before returning -- on every path, including
/// an error partway through, so a failed run does not leave a stale extraction
/// behind for the next one to collide with.
fn content_digest(archive: &Path, name: &str, version: &str) -> Result<String, String> {
    let temp = std::env::temp_dir().join(format!(
        "xtask-published-identity-{name}-{version}-{}",
        std::process::id()
    ));
    let result = (|| {
        fs::create_dir_all(&temp)
            .map_err(|error| format!("cannot create {}: {error}", temp.display()))?;
        extract(archive, &temp)?;
        let root = temp.join(format!("{name}-{version}"));
        let mut files = Vec::new();
        collect_files(&root, Path::new(""), &mut files);
        if files.is_empty() {
            return Err(format!("{} extracted no files", archive.display()));
        }
        let mut lines = sha256_lines(&root, &files)?;
        lines.sort_by(|left, right| left.1.cmp(&right.1));
        let manifest: String = lines
            .into_iter()
            .map(|(digest, path)| format!("{digest}  {path}\n"))
            .collect();
        sha256_bytes(manifest.as_bytes())
    })();
    let _ = fs::remove_dir_all(&temp);
    result
}

fn extract(archive: &Path, dest: &Path) -> Result<(), String> {
    let status = Command::new("tar")
        .arg("xzf")
        .arg(archive)
        .arg("-C")
        .arg(dest)
        .status()
        .map_err(|error| format!("cannot run tar: {error}"))?;
    if !status.success() {
        return Err(format!("tar exited with {status}"));
    }
    Ok(())
}

/// Every regular file under `root`, as a path relative to `root` with `/`
/// separators, in no particular order -- `content_digest` sorts afterward.
fn collect_files(root: &Path, prefix: &Path, out: &mut Vec<String>) {
    let Ok(entries) = fs::read_dir(root) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        let relative = if prefix.as_os_str().is_empty() {
            PathBuf::from(entry.file_name())
        } else {
            prefix.join(entry.file_name())
        };
        if path.is_dir() {
            collect_files(&path, &relative, out);
        } else {
            out.push(relative.to_string_lossy().replace('\\', "/"));
        }
    }
}

/// One `sha256sum` invocation over every file, run with `root` as the working
/// directory so the printed paths are exactly the relative paths given -- never a
/// caller-supplied absolute path echoed back.
fn sha256_lines(root: &Path, files: &[String]) -> Result<Vec<(String, String)>, String> {
    let output = Command::new("sha256sum")
        .args(files)
        .current_dir(root)
        .output()
        .map_err(|error| format!("cannot run sha256sum: {error}"))?;
    if !output.status.success() {
        return Err(format!("sha256sum exited with {}", output.status));
    }
    let stdout = String::from_utf8_lossy(&output.stdout);
    let mut lines = Vec::new();
    for line in stdout.lines() {
        let (digest, path) = line
            .split_once("  ")
            .ok_or_else(|| format!("malformed sha256sum line: {line}"))?;
        lines.push((digest.to_owned(), path.to_owned()));
    }
    Ok(lines)
}

fn workspace_version() -> Result<String, String> {
    let source = fs::read_to_string("Cargo.toml")
        .map_err(|error| format!("cannot read Cargo.toml: {error}"))?;
    let document = source
        .parse::<toml::Value>()
        .map_err(|error| format!("cannot parse Cargo.toml: {error}"))?;
    document
        .get("workspace")
        .and_then(|workspace| workspace.get("package"))
        .and_then(|package| package.get("version"))
        .and_then(toml::Value::as_str)
        .map(str::to_owned)
        .ok_or_else(|| "missing workspace.package.version".to_owned())
}

fn cargo_version() -> Result<String, String> {
    let output = Command::new(env!("CARGO"))
        .arg("--version")
        .output()
        .map_err(|error| format!("cannot run cargo --version: {error}"))?;
    if !output.status.success() {
        return Err(format!("cargo --version exited with {}", output.status));
    }
    let stdout = String::from_utf8_lossy(&output.stdout);
    stdout
        .split_whitespace()
        .nth(1)
        .map(str::to_owned)
        .ok_or_else(|| "cargo --version printed no version token".to_owned())
}

/// The body of `## [{version}]`'s own section: from its heading line up to (not
/// including) the next `## [` heading, or the end of the document.
pub(crate) fn changelog_version_section(source: &str, version: &str) -> Option<String> {
    let heading_prefix = format!("## [{version}]");
    let lines: Vec<&str> = source.lines().collect();
    let start = lines.iter().position(|line| {
        line.strip_prefix(&heading_prefix)
            .map(|suffix| suffix.is_empty() || suffix.starts_with(char::is_whitespace))
            .unwrap_or(false)
    })?;
    let end = lines[start + 1..]
        .iter()
        .position(|line| line.starts_with("## ["))
        .map(|offset| start + 1 + offset)
        .unwrap_or(lines.len());
    Some(lines[start..end].join("\n"))
}

/// Every `**Published artifact identity.**` block's text within `section`, in the
/// order found -- so a caller counting blocks (RFC 066 §2.4 clause 1: "exactly
/// one") sees every one rather than only the first.
///
/// A block ends at the first blank line *not* immediately followed by a table
/// row: the house style (RFC 066 §7.4's own table) puts one blank line between
/// the lead sentence and the table, so "up to the next blank line" alone would
/// cut the block off before its rows.
///
/// Only a marker occurrence that starts its own line counts as a block
/// (architect review 170 N4). `0.30.2`'s own `CHANGELOG.md` entry quotes the
/// marker mid-sentence inside a code span, to describe the error message a
/// reader used to get; a `find`-only scan counted that quotation as a
/// second block, so the post-release commit of this very release would have
/// failed `doc-currency` on a defect already in the tree -- exactly F23's
/// shape, a mention satisfying a count meant to see only the real thing.
pub(crate) fn published_artifact_identity_blocks(section: &str) -> Vec<&str> {
    let mut blocks = Vec::new();
    let mut offset = 0;
    while let Some(relative) = section[offset..].find(PUBLISHED_ARTIFACT_IDENTITY_MARKER) {
        let marker_start = offset + relative;
        if !marker_starts_a_line(section, marker_start) {
            offset = marker_start + PUBLISHED_ARTIFACT_IDENTITY_MARKER.len();
            continue;
        }
        let start = marker_start + PUBLISHED_ARTIFACT_IDENTITY_MARKER.len();
        let mut search_from = start;
        let end = loop {
            match section[search_from..].find("\n\n") {
                Some(relative_blank) => {
                    let candidate_end = search_from + relative_blank;
                    let after_blank = &section[candidate_end + 2..];
                    if after_blank.trim_start().starts_with('|') {
                        search_from = candidate_end + 2;
                    } else {
                        break candidate_end;
                    }
                }
                None => break section.len(),
            }
        };
        blocks.push(&section[start..end]);
        offset = end;
    }
    blocks
}

/// True when the `PUBLISHED_ARTIFACT_IDENTITY_MARKER` occurrence starting at
/// byte `marker_start` of `section` begins its own line (only whitespace, if
/// anything, precedes it on that line) -- as `paragraph_states_newest_published`
/// (`doc_currency.rs`) reads its own lead as a prefix rather than searching
/// for it as a substring anywhere in the text.
fn marker_starts_a_line(section: &str, marker_start: usize) -> bool {
    let line_start = section[..marker_start]
        .rfind('\n')
        .map(|index| index + 1)
        .unwrap_or(0);
    section[line_start..marker_start].trim().is_empty()
}

/// Every well-formed `| \`name\` | \`package\` | \`content\` |` row in a block, in
/// the order found. Malformed rows (wrong cell count, no backticks) are silently
/// skipped here -- a caller that must notice a malformed row (shape assertion 3)
/// does so over the block's raw text, not over this already-filtered list.
pub(crate) fn published_artifact_identity_rows(block: &str) -> Vec<(String, String, String)> {
    let mut rows = Vec::new();
    for line in block.lines() {
        let trimmed = line.trim();
        let Some(inner) = trimmed.strip_prefix('|').and_then(|s| s.strip_suffix('|')) else {
            continue;
        };
        let cells: Vec<&str> = inner.split('|').map(str::trim).collect();
        if cells.len() != 3 {
            continue;
        }
        let Some(name) = cells[0].strip_prefix('`').and_then(|s| s.strip_suffix('`')) else {
            continue;
        };
        let Some(package) = cells[1].strip_prefix('`').and_then(|s| s.strip_suffix('`')) else {
            continue;
        };
        let Some(content) = cells[2].strip_prefix('`').and_then(|s| s.strip_suffix('`')) else {
            continue;
        };
        rows.push((name.to_owned(), package.to_owned(), content.to_owned()));
    }
    rows
}

/// Whether `block` states a cargo version: the literal `cargo ` followed by a
/// `N.N.N`-shaped token (RFC 066 §2.3: "the cargo version that produced the
/// package digests, named in the block").
pub(crate) fn block_names_a_cargo_version(block: &str) -> bool {
    let mut rest = block;
    while let Some(start) = rest.find("cargo ") {
        let after = &rest[start + "cargo ".len()..];
        let token = after.split_whitespace().next().unwrap_or("");
        let token = token.trim_end_matches(|c: char| !c.is_ascii_digit());
        let parts: Vec<&str> = token.split('.').collect();
        if parts.len() == 3
            && parts
                .iter()
                .all(|part| !part.is_empty() && part.bytes().all(|b| b.is_ascii_digit()))
        {
            return true;
        }
        rest = after;
    }
    false
}

/// The recorded digests for `version`'s release entry, by crate name. Shared by
/// `--check` (which recomputes both digests from the tag and compares) and
/// `--against-registry` (which compares the package digest alone against the
/// registry's own `cksum`) -- one parse of the block, not two independent ones.
fn recorded_digests(version: &str) -> Result<BTreeMap<String, (String, String)>, String> {
    let source = fs::read_to_string("CHANGELOG.md")
        .map_err(|error| format!("cannot read CHANGELOG.md: {error}"))?;
    let section = changelog_version_section(&source, version)
        .ok_or_else(|| format!("CHANGELOG.md has no `## [{version}]` heading"))?;
    let blocks = published_artifact_identity_blocks(&section);
    let block = blocks.first().ok_or_else(|| {
        format!(
            "`## [{version}]`'s entry carries no `{PUBLISHED_ARTIFACT_IDENTITY_MARKER}` block to \
             compare against"
        )
    })?;
    Ok(published_artifact_identity_rows(block)
        .into_iter()
        .map(|(name, package, content)| (name, (package, content)))
        .collect())
}

fn check_against_changelog(version: &str, computed: &[(&str, Digests)]) -> bool {
    let recorded = match recorded_digests(version) {
        Ok(recorded) => recorded,
        Err(error) => {
            eprintln!("  CHECK: {error}");
            return false;
        }
    };
    let mut ok = true;
    for (name, digests) in computed {
        match recorded.get(*name) {
            Some((recorded_package, recorded_content)) => {
                if recorded_package != &digests.package {
                    eprintln!(
                        "  CHECK: {name} package SHA-256 mismatch: recorded {recorded_package}, \
                         computed {}",
                        digests.package
                    );
                    ok = false;
                }
                if recorded_content != &digests.content {
                    eprintln!(
                        "  CHECK: {name} content SHA-256 mismatch: recorded {recorded_content}, \
                         computed {}",
                        digests.content
                    );
                    ok = false;
                }
            }
            None => {
                eprintln!("  CHECK: `## [{version}]`'s block names no row for {name}");
                ok = false;
            }
        }
    }
    ok
}

/// The sparse-index URL layout crates.io uses for a package's metadata, for a
/// name of four characters or more: `<base>/<a>/<b>/<name>`, where `<a>` is the
/// name's first two characters and `<b>` its next two. RFC 067 S2.1: measured,
/// six of six names in `PUBLISHED_CRATES` resolve this way (`lo/er/loeres`,
/// `lo/er/loeres-cli`, ...). crates.io also defines shorter-name layouts
/// (`1/<name>`, `2/<name>`, `3/<c>/<name>`) that no name in this workspace
/// reaches -- not implemented here; `index_url` asserts the precondition
/// rather than silently mis-routing a future shorter name.
const SPARSE_INDEX_BASE: &str = "https://index.crates.io";

/// RFC 068 S1: the reader's own form of the **package** digest, reproducible
/// from a downloaded `.crate` with no clone of this repository, no `xtask`
/// and no tag. Asserted against the chapter's fence by
/// `doc_currency::check_identity_reader_commands_documented`, following the
/// sparse-index precedent `check_sparse_index_url_documented` set: this
/// constant is the source, the chapter is the asserted copy, never the
/// reverse.
pub(crate) const PACKAGE_SHA256_DOWNLOAD_COMMAND: &str = "sha256sum loeres-X.Y.Z.crate";

/// RFC 068 S1 / RFC 068 §11 M3: the reader's own form of the **content**
/// digest. Measured against a real download before being documented (M3:
/// over the extracted `loeres-cluster-0.30.1`, this pipeline reproduced the
/// recorded content digest on the first attempt, across 60 files).
/// `LC_ALL=C sort` is load-bearing: a locale collation produces a different
/// file order and a digest that looks like a false mismatch in this
/// project's record.
pub(crate) const CONTENT_SHA256_MANIFEST_COMMAND: &str = "tar -xzf loeres-X.Y.Z.crate\ncd loeres-X.Y.Z\nfind . -type f | sed 's|^\\./||' | LC_ALL=C sort \\\n  | while IFS= read -r f; do printf '%s  %s\\n' \"$(sha256sum \"$f\" | cut -d' ' -f1)\" \"$f\"; done \\\n  | sha256sum";

pub(crate) fn index_url(name: &str) -> String {
    assert!(
        name.len() >= 4,
        "index_url only implements the four-character-or-more sparse-index layout; \
         `{name}` is shorter and needs a layout this workspace has never needed"
    );
    let (a, rest) = name.split_at(2);
    let (b, _) = rest.split_at(2);
    format!("{SPARSE_INDEX_BASE}/{a}/{b}/{name}")
}

/// `name`'s sparse-index response, line-delimited JSON, one line per published
/// version. Shelled out to `curl`, never a new HTTP client dependency (RFC 067
/// S2: "No new dependency may be added for it").
fn fetch_index(name: &str) -> Result<String, String> {
    let url = index_url(name);
    let output = Command::new("curl")
        .args(["--fail", "--silent", "--show-error", &url])
        .output()
        .map_err(|error| format!("cannot run curl: {error}"))?;
    if !output.status.success() {
        return Err(format!(
            "curl exited with {} fetching {url}: {}",
            output.status,
            String::from_utf8_lossy(&output.stderr).trim()
        ));
    }
    Ok(String::from_utf8_lossy(&output.stdout).into_owned())
}

/// The quoted string value of `"key":"..."` in one line of a sparse-index
/// response. A minimal, line-oriented reader rather than a JSON parser: RFC
/// 067 S2 forbids a new dependency, and every field this module reads is a
/// plain quoted string or an unquoted `true`/`false`, which a general parser
/// is not needed for.
fn json_string_field(line: &str, key: &str) -> Option<String> {
    let needle = format!("\"{key}\":\"");
    let start = line.find(&needle)? + needle.len();
    let rest = &line[start..];
    let end = rest.find('"')?;
    Some(rest[..end].to_owned())
}

/// The boolean value of `"key":true` or `"key":false` in one line of a
/// sparse-index response.
fn json_bool_field(line: &str, key: &str) -> Option<bool> {
    let needle = format!("\"{key}\":");
    let start = line.find(&needle)? + needle.len();
    let rest = line[start..].trim_start();
    if rest.starts_with("true") {
        Some(true)
    } else if rest.starts_with("false") {
        Some(false)
    } else {
        None
    }
}

/// The line of `index` whose `"vers"` field equals `version`, if any.
fn select_version_line<'a>(index: &'a str, version: &str) -> Option<&'a str> {
    index
        .lines()
        .find(|line| json_string_field(line, "vers").as_deref() == Some(version))
}

/// RFC 067 S2: closes link 3 of the chain S1's chapter describes -- that the
/// recorded **package** digest equals the registry's own `cksum` for the
/// workspace version, and that the version is not yanked. Not a gate: this is
/// the only function in `xtask` that reaches the network, by design (RFC 067
/// S6: "No network in any gate").
///
/// RFC 068 S2 keys this on the **published** version rather than the
/// **workspace** version. What this compares -- a recorded block against the
/// registry -- depends on neither the tree's version nor the tree's commit,
/// so `workspace_version()` was never the right source; it is only correct
/// for `run`/`--check`, which repackages and therefore needs the tagged
/// commit (that call site is untouched). Deriving the version from
/// `doc_currency::newest_published_version` rather than re-deriving it here
/// keeps one source of truth: that function already fails closed on an
/// unrecognized publication clause (pinned by
/// `newest_published_version_fails_closed_on_an_unrecognized_publication_clause`),
/// and a second copy of that derivation would be a second place for the two
/// ideas of "published" to drift apart.
fn run_against_registry() -> bool {
    eprintln!("[published-identity] RFC 067 S2 against-registry comparison");
    let changelog = match fs::read_to_string("CHANGELOG.md") {
        Ok(changelog) => changelog,
        Err(error) => {
            eprintln!("  VERSION: cannot read CHANGELOG.md: {error}");
            eprintln!("[published-identity] FAIL");
            return false;
        }
    };
    let (newest_published, publication_findings) =
        super::doc_currency::newest_published_version(&changelog);
    let mut ok = true;
    for finding in &publication_findings {
        eprintln!("  VERSION: {finding}");
        ok = false;
    }
    let Some(version) = newest_published else {
        eprintln!("  VERSION: CHANGELOG.md names no published release to compare against");
        eprintln!("[published-identity] FAIL");
        return false;
    };
    let recorded = match recorded_digests(&version) {
        Ok(recorded) => recorded,
        Err(error) => {
            eprintln!("  AGAINST-REGISTRY: {error}");
            eprintln!("[published-identity] FAIL");
            return false;
        }
    };
    for &name in PUBLISHED_CRATES {
        let Some((recorded_package, _)) = recorded.get(name) else {
            eprintln!("  AGAINST-REGISTRY: `## [{version}]`'s block names no row for {name}");
            ok = false;
            continue;
        };
        let index = match fetch_index(name) {
            Ok(index) => index,
            Err(error) => {
                eprintln!("  AGAINST-REGISTRY: {name}: {error}");
                ok = false;
                continue;
            }
        };
        let Some(line) = select_version_line(&index, &version) else {
            eprintln!("  AGAINST-REGISTRY: {name} has no index entry for version {version}");
            ok = false;
            continue;
        };
        let Some(cksum) = json_string_field(line, "cksum") else {
            eprintln!("  AGAINST-REGISTRY: {name}'s index entry for {version} names no cksum");
            ok = false;
            continue;
        };
        let mut crate_ok = true;
        if &cksum != recorded_package {
            eprintln!(
                "  AGAINST-REGISTRY: {name} package SHA-256 mismatch: recorded \
                 {recorded_package}, registry cksum {cksum}"
            );
            crate_ok = false;
        }
        match json_bool_field(line, "yanked") {
            Some(false) => {}
            Some(true) => {
                eprintln!("  AGAINST-REGISTRY: {name} version {version} is yanked");
                crate_ok = false;
            }
            None => {
                eprintln!(
                    "  AGAINST-REGISTRY: {name}'s index entry for {version} names no yanked field"
                );
                crate_ok = false;
            }
        }
        if crate_ok {
            eprintln!(
                "  {name} {version}: registry cksum matches recorded package digest, \
                 yanked=false"
            );
        } else {
            ok = false;
        }
    }
    eprintln!("[published-identity] {}", if ok { "PASS" } else { "FAIL" });
    ok
}

#[cfg(test)]
mod tests {
    use super::{
        block_names_a_cargo_version, changelog_version_section, index_url, json_bool_field,
        json_string_field, published_artifact_identity_blocks, published_artifact_identity_rows,
        select_version_line,
    };

    const SOURCE: &str = "\
## [0.2.0] \u{2014} later

**Release status:** released

text

## [0.1.0] \u{2014} first

**Release status:** released

**Published artifact identity.** Packaged with cargo 1.100.1.

| crate | package SHA-256 | content SHA-256 |
| --- | --- | --- |
| `loeres` | `aa` | `bb` |
| `loeres-cli` | `cc` | `dd` |

Trailing prose, not part of the block.
";

    #[test]
    fn version_section_stops_at_the_next_heading_and_excludes_it() {
        let section = changelog_version_section(SOURCE, "0.1.0").expect("section present");
        assert!(section.contains("Published artifact identity"));
        assert!(!section.contains("later"));
    }

    #[test]
    fn version_section_is_none_for_an_absent_version() {
        assert!(changelog_version_section(SOURCE, "9.9.9").is_none());
    }

    #[test]
    fn the_block_survives_the_blank_line_before_its_own_table() {
        // The trap this module's own extraction had to be fixed for: a naive
        // "up to the next blank line" cuts the block off before its rows,
        // because the house style puts one blank line between the lead
        // sentence and the table (RFC 066 §7.4's own table does this too).
        let section = changelog_version_section(SOURCE, "0.1.0").expect("section present");
        let blocks = published_artifact_identity_blocks(&section);
        assert_eq!(blocks.len(), 1, "{blocks:?}");
        assert!(blocks[0].contains("| `loeres-cli` |"), "{:?}", blocks[0]);
        assert!(
            !blocks[0].contains("Trailing prose"),
            "block ran past its own end: {:?}",
            blocks[0]
        );
    }

    #[test]
    fn rows_are_parsed_in_order_with_backticks_stripped() {
        let rows = published_artifact_identity_rows(
            "| `loeres` | `aa` | `bb` |\n| `loeres-cli` | `cc` | `dd` |\n",
        );
        assert_eq!(
            rows,
            vec![
                ("loeres".to_owned(), "aa".to_owned(), "bb".to_owned()),
                ("loeres-cli".to_owned(), "cc".to_owned(), "dd".to_owned()),
            ]
        );
    }

    #[test]
    fn a_malformed_row_is_skipped_not_misread() {
        let rows = published_artifact_identity_rows("| `loeres` | `aa` |\nnot a row at all\n");
        assert!(rows.is_empty(), "{rows:?}");
    }

    #[test]
    fn a_cargo_version_is_found_after_the_word_cargo() {
        assert!(block_names_a_cargo_version("packaged with cargo 1.100.1."));
        assert!(block_names_a_cargo_version(
            "cargo 1.85.0, workspace version 0.30.0"
        ));
    }

    #[test]
    fn no_cargo_version_is_found_without_one() {
        assert!(!block_names_a_cargo_version(
            "packaged with a recent cargo release."
        ));
        assert!(!block_names_a_cargo_version("cargo is a build tool"));
    }

    #[test]
    fn index_url_matches_the_measured_sparse_index_layout() {
        // RFC 067 S2.1, measured: lo/er/loeres and lo/er/loeres-cli.
        assert_eq!(index_url("loeres"), "https://index.crates.io/lo/er/loeres");
        assert_eq!(
            index_url("loeres-cli"),
            "https://index.crates.io/lo/er/loeres-cli"
        );
    }

    #[test]
    #[should_panic(expected = "needs a layout this workspace has never needed")]
    fn index_url_refuses_a_name_shorter_than_four_characters() {
        // The precondition RFC 067 S2.1 requires: a future crate name this
        // short must fail loudly rather than silently mis-route into the
        // four-character layout.
        index_url("abc");
    }

    #[test]
    fn every_published_crate_name_is_long_enough_for_the_implemented_layout() {
        for &name in super::PUBLISHED_CRATES {
            assert!(name.len() >= 4, "{name} is shorter than 4 characters");
        }
    }

    #[test]
    fn json_string_field_reads_a_quoted_value() {
        let line = r#"{"name":"loeres","vers":"0.30.0","cksum":"aa11","yanked":false}"#;
        assert_eq!(json_string_field(line, "vers"), Some("0.30.0".to_owned()));
        assert_eq!(json_string_field(line, "cksum"), Some("aa11".to_owned()));
        assert_eq!(json_string_field(line, "absent"), None);
    }

    #[test]
    fn json_bool_field_reads_true_and_false() {
        assert_eq!(
            json_bool_field(r#"{"yanked":false}"#, "yanked"),
            Some(false)
        );
        assert_eq!(json_bool_field(r#"{"yanked":true}"#, "yanked"), Some(true));
        assert_eq!(json_bool_field(r#"{"yanked":true}"#, "absent"), None);
    }

    #[test]
    fn select_version_line_finds_the_matching_vers() {
        let index =
            "{\"vers\":\"0.29.1\",\"cksum\":\"one\"}\n{\"vers\":\"0.30.0\",\"cksum\":\"two\"}\n";
        let line = select_version_line(index, "0.30.0").expect("line present");
        assert_eq!(json_string_field(line, "cksum"), Some("two".to_owned()));
    }

    #[test]
    fn select_version_line_is_none_for_an_absent_version() {
        let index = "{\"vers\":\"0.29.1\",\"cksum\":\"one\"}\n";
        assert!(select_version_line(index, "9.9.9").is_none());
    }

    /// Architect review 170 N4: `0.30.2`'s own `CHANGELOG.md` entry quotes
    /// the marker mid-sentence inside a code span, to describe the error
    /// message a reader used to get. A `find`-only scan counted that
    /// quotation as a second block; only a marker that starts its own
    /// line counts now, so the quoted mention is skipped and the one real
    /// block is still found.
    #[test]
    fn published_artifact_identity_blocks_skips_a_mid_line_quoted_mention() {
        let section = "Some prose quoting \
            `` `## [0.30.2]`'s entry carries no `**Published artifact identity.**` block to \
            compare against ``, which is just an error message, not a block.\n\n\
            **Published artifact identity.** The real block.\n\n\
            | crate | package SHA-256 | content SHA-256 |\n\
            | --- | --- | --- |\n\
            | `loeres` | `aa` | `bb` |\n";
        let blocks = published_artifact_identity_blocks(section);
        assert_eq!(blocks.len(), 1, "{blocks:?}");
        assert!(blocks[0].contains("The real block."), "{blocks:?}");
    }

    #[test]
    fn published_artifact_identity_blocks_still_counts_two_real_blocks() {
        let section = "**Published artifact identity.** First.\n\n\
            | crate | package SHA-256 | content SHA-256 |\n\
            | --- | --- | --- |\n\
            | `loeres` | `aa` | `bb` |\n\n\
            **Published artifact identity.** Second.\n\n\
            | crate | package SHA-256 | content SHA-256 |\n\
            | --- | --- | --- |\n\
            | `loeres` | `cc` | `dd` |\n";
        let blocks = published_artifact_identity_blocks(section);
        assert_eq!(blocks.len(), 2, "{blocks:?}");
    }

    #[test]
    fn published_artifact_identity_blocks_finds_none_in_prose_only_mentions() {
        let section = "This paragraph only quotes \
            `**Published artifact identity.**` inside a code span, never as \
            its own line, so it names no block at all.\n";
        assert!(published_artifact_identity_blocks(section).is_empty());
    }
}
