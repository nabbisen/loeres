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
pub(crate) fn published_artifact_identity_blocks(section: &str) -> Vec<&str> {
    let mut blocks = Vec::new();
    let mut offset = 0;
    while let Some(relative) = section[offset..].find(PUBLISHED_ARTIFACT_IDENTITY_MARKER) {
        let start = offset + relative + PUBLISHED_ARTIFACT_IDENTITY_MARKER.len();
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

fn check_against_changelog(version: &str, computed: &[(&str, Digests)]) -> bool {
    let source = match fs::read_to_string("CHANGELOG.md") {
        Ok(source) => source,
        Err(error) => {
            eprintln!("  CHECK: cannot read CHANGELOG.md: {error}");
            return false;
        }
    };
    let Some(section) = changelog_version_section(&source, version) else {
        eprintln!("  CHECK: CHANGELOG.md has no `## [{version}]` heading");
        return false;
    };
    let blocks = published_artifact_identity_blocks(&section);
    let Some(block) = blocks.first() else {
        eprintln!(
            "  CHECK: `## [{version}]`'s entry carries no `{PUBLISHED_ARTIFACT_IDENTITY_MARKER}` \
             block to check against"
        );
        return false;
    };
    let recorded: BTreeMap<String, (String, String)> = published_artifact_identity_rows(block)
        .into_iter()
        .map(|(name, package, content)| (name, (package, content)))
        .collect();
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

#[cfg(test)]
mod tests {
    use super::{
        block_names_a_cargo_version, changelog_version_section, published_artifact_identity_blocks,
        published_artifact_identity_rows,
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
}
