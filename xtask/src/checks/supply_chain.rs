//! `supply-chain` — RFC 026 dependency advisory, license, ban, and source gate.
//!
//! Runs `cargo deny --all-features check` over the whole workspace: advisories
//! (RustSec), licenses (allow-list), bans (duplicate versions, wildcards), and
//! sources (crates.io only). Policy lives in the tracked `deny.toml`, not here.
//!
//! Enforced, and enforced *hard*: if `cargo-deny` is not on PATH the gate
//! reports `unavailable` **and fails**. Unlike RFC 022's maintainer-held review
//! corpus, which is legitimately absent from a clean extraction, a missing tool
//! is an environment defect (RFC 026 §11) — the difference is whether the
//! absence is expected by design.
//!
//! Second assertion: each edge crate, built `--no-default-features`, must have
//! an empty external dependency set. `cargo deny check bans` is run against the
//! edge crate's own manifest, and its dependency graph is asserted to contain
//! only path-local workspace crates. This doubles as an independent zero-bleed
//! witness: `zero-bleed` enumerates forbidden *internal* edges, while this says
//! nothing registry-sourced reaches an edge crate at all.

use std::process::Command;

use super::util::cargo_stdout;

/// Crates that must reach zero external dependencies with default features off.
const EDGE_CRATES: &[(&str, &str)] = &[
    ("loeres", "crates/loeres/Cargo.toml"),
    (
        "loeres-backend-static",
        "crates/loeres-backend-static/Cargo.toml",
    ),
    ("loeres-device", "crates/loeres-device/Cargo.toml"),
];

/// RFC 046 S2's canonical pin table and the `case` arm `curl` is actually
/// given both live here (RFC 059 A1.1): a second `const CARGO_DENY_VERSION`
/// would be this RFC's own defect in a new place.
const PINNED_TOOL_ACTION_PATH: &str = ".github/actions/install-pinned-tool/action.yml";

pub fn run() -> bool {
    eprintln!("[supply-chain] RFC 026 advisories, licenses, bans, sources");

    let expected = match pinned_cargo_deny_version() {
        Ok(expected) => expected,
        Err(reason) => {
            eprintln!("  TOOL: cannot determine the version this repository pins: {reason}");
            eprintln!("[supply-chain] FAIL (pin unreadable)");
            return false;
        }
    };

    let version = match tool_gate(cargo_deny_version(), &expected) {
        Ok(version) => version,
        Err(reason) => {
            eprintln!("  TOOL: {reason}");
            eprintln!("[supply-chain] FAIL (tool unavailable)");
            return false;
        }
    };
    eprintln!("  tool: {version} (pinned: {expected}, from {PINNED_TOOL_ACTION_PATH})");

    let mut ok = true;

    eprintln!("  $ cargo deny --all-features check");
    if !deny(&["--all-features", "check"]) {
        eprintln!("  WORKSPACE: `cargo deny --all-features check` failed; see its output above");
        ok = false;
    }

    for (krate, manifest) in EDGE_CRATES {
        eprintln!("  $ cargo deny --manifest-path {manifest} --no-default-features check bans");
        if !deny(&[
            "--manifest-path",
            manifest,
            "--no-default-features",
            "check",
            "bans",
        ]) {
            eprintln!("  EDGE BANS: {krate} failed the bans check with default features off");
            ok = false;
        }
        match external_dependencies(krate) {
            Some(external) if external.is_empty() => {
                eprintln!("  {krate}: zero external dependencies (--no-default-features)");
            }
            Some(external) => {
                for dependency in external {
                    eprintln!(
                        "  EDGE DEPENDENCY: {krate} pulls external crate `{dependency}` with default features off"
                    );
                }
                ok = false;
            }
            None => {
                eprintln!("  EDGE DEPENDENCY: cannot read the dependency tree for {krate}");
                ok = false;
            }
        }
    }

    eprintln!("[supply-chain] {}", if ok { "PASS" } else { "FAIL" });
    ok
}

fn cargo_deny_version() -> Option<String> {
    let output = Command::new("cargo")
        .args(["deny", "--version"])
        .output()
        .ok()?;
    if !output.status.success() {
        return None;
    }
    let version = String::from_utf8_lossy(&output.stdout).trim().to_owned();
    if version.is_empty() {
        None
    } else {
        Some(version)
    }
}

fn deny(args: &[&str]) -> bool {
    Command::new("cargo")
        .arg("deny")
        .args(args)
        .status()
        .map(|status| status.success())
        .unwrap_or(false)
}

/// External (registry-sourced) crates in one crate's `--no-default-features`
/// normal dependency graph. A workspace member prints its path in parentheses;
/// a registry crate does not, which is what separates the two.
fn external_dependencies(krate: &str) -> Option<Vec<String>> {
    let tree = cargo_stdout(&[
        "tree",
        "-p",
        krate,
        "--no-default-features",
        "--edges",
        "normal",
        "--prefix",
        "none",
    ])?;
    Some(external_from_tree(&tree))
}

fn external_from_tree(tree: &str) -> Vec<String> {
    let mut external = Vec::new();
    for line in tree.lines() {
        let line = line.trim();
        if line.is_empty() || line.ends_with("(*)") {
            continue;
        }
        if is_path_local(line) {
            continue;
        }
        let name = line.split_whitespace().next().unwrap_or(line).to_owned();
        if !external.contains(&name) {
            external.push(name);
        }
    }
    external
}

/// `cargo tree --prefix none` prints a workspace member as
/// `name v0.0.0 (/abs/path)`, and a registry crate as `name v0.0.0`.
fn is_path_local(line: &str) -> bool {
    line.rsplit_once(" (")
        .is_some_and(|(_, tail)| tail.starts_with('/') && tail.ends_with(')'))
}

/// Turn an observed tool probe into a gate decision against the version this
/// repository actually pins (RFC 059 S2). A failed probe is `unavailable`,
/// and unavailable **fails** — it never degrades to an advisory result the
/// way `size-budget` does, because an absent tool is an environment defect
/// rather than a legitimate absence (RFC 026 §11). A probe that succeeds but
/// names a different version also fails: this checks only the version
/// string `cargo deny --version` self-reports, never the binary's identity
/// — that is verified by hash in CI
/// (`.github/actions/install-pinned-tool/action.yml`), which a local run
/// never reaches, and the message says so rather than implying it.
fn tool_gate(probed: Option<String>, expected: &str) -> Result<String, String> {
    let probed = probed.ok_or_else(|| {
        format!(
            "`cargo deny` is not runnable — unavailable, and unavailable fails this gate. \
             Install it with `cargo install cargo-deny --version {expected} --locked` (CI \
             installs the same version by verified hash, not by version number alone — see \
             .github/actions/install-pinned-tool/action.yml); a missing tool is an environment \
             defect, not a legitimate absence like RFC 022's maintainer-held corpus"
        )
    })?;
    let reported = probed.strip_prefix("cargo-deny ").unwrap_or(&probed).trim();
    if reported != expected {
        return Err(format!(
            "`cargo deny --version` reports `{probed}`, which does not match this \
             repository's pinned version `{expected}` (derived from \
             .github/actions/install-pinned-tool/action.yml). This compares only the version \
             string the local binary self-reports — it does not verify the binary's identity, \
             which CI does by hash. Install `cargo install cargo-deny --version {expected} \
             --locked` to align."
        ));
    }
    Ok(probed)
}

/// RFC 059 A1.1/S2: the pinned version the `case` arm's URL actually gives
/// `curl`, not the comment table's separate copy — pure over the action
/// file's text, so every branch is testable on literals.
pub(crate) fn parse_pinned_cargo_deny_version(action_source: &str) -> Result<String, String> {
    let url_line = action_source
        .lines()
        .map(str::trim)
        .find(|line| line.starts_with("url=") && line.contains("/cargo-deny/"))
        .ok_or_else(|| {
            format!("cannot find cargo-deny's pinned URL in {PINNED_TOOL_ACTION_PATH}")
        })?;
    url_line
        .split("/releases/download/")
        .nth(1)
        .and_then(|rest| rest.split('/').next())
        .map(str::to_owned)
        .ok_or_else(|| format!("cannot parse a version from cargo-deny's pinned URL: {url_line}"))
}

fn pinned_cargo_deny_version() -> Result<String, String> {
    let source = std::fs::read_to_string(PINNED_TOOL_ACTION_PATH)
        .map_err(|error| format!("cannot read {PINNED_TOOL_ACTION_PATH}: {error}"))?;
    parse_pinned_cargo_deny_version(&source)
}

#[cfg(test)]
mod tests {
    use super::{external_from_tree, is_path_local, parse_pinned_cargo_deny_version, tool_gate};

    #[test]
    fn an_unavailable_tool_fails_rather_than_being_skipped() {
        let reason = tool_gate(None, "0.20.2").expect_err("an absent tool must not be accepted");
        assert!(reason.contains("unavailable fails this gate"));
        assert_eq!(
            tool_gate(Some("cargo-deny 0.20.2".to_owned()), "0.20.2").unwrap(),
            "cargo-deny 0.20.2"
        );
    }

    #[test]
    fn a_version_mismatch_fails_and_names_both_versions() {
        let reason = tool_gate(Some("cargo-deny 0.9.0".to_owned()), "0.20.2")
            .expect_err("a version mismatch must fail");
        assert!(reason.contains("0.9.0"), "{reason}");
        assert!(reason.contains("0.20.2"), "{reason}");
        assert!(
            reason.contains("does not verify the binary's identity"),
            "the message must not imply local hash verification: {reason}"
        );
    }

    /// RFC 059 §6 mutation proof 4's shape, as a fixture: the `case` arm's
    /// URL is the pin; the comment table deliberately names a *different*
    /// version, proving the derivation reads the arm and not the table
    /// (RFC 059 §0 item 6).
    fn action_yml_fixture(case_arm_version: &str) -> String {
        format!(
            "# | cargo-deny   | cargo-deny-0.9.9-x86_64-unknown-linux-musl.tar.gz | 1 | deadbeef |\n\
             # | mdbook       | mdbook-v0.5.4-x86_64-unknown-linux-musl.tar.gz    | 2 | beadfeed |\n\
             case \"$tool\" in\n\
               cargo-deny)\n\
                 url=\"https://github.com/EmbarkStudios/cargo-deny/releases/download/{case_arm_version}/cargo-deny-{case_arm_version}-x86_64-unknown-linux-musl.tar.gz\"\n\
                 sha256=\"abc\"\n\
                 ;;\n\
               mdbook)\n\
                 url=\"https://github.com/rust-lang/mdBook/releases/download/v0.5.4/mdbook-v0.5.4-x86_64-unknown-linux-musl.tar.gz\"\n\
                 sha256=\"def\"\n\
                 ;;\n\
             esac\n"
        )
    }

    #[test]
    fn pinned_version_is_read_from_the_case_arm_not_the_comment_table() {
        assert_eq!(
            parse_pinned_cargo_deny_version(&action_yml_fixture("0.20.2")).unwrap(),
            "0.20.2"
        );
    }

    #[test]
    fn pinned_version_follows_the_case_arm_when_it_changes() {
        assert_eq!(
            parse_pinned_cargo_deny_version(&action_yml_fixture("0.21.0")).unwrap(),
            "0.21.0"
        );
    }

    #[test]
    fn pinned_version_fails_closed_when_no_cargo_deny_url_is_present() {
        assert!(parse_pinned_cargo_deny_version("no relevant lines here\n").is_err());
    }

    #[test]
    fn workspace_members_are_recognized_as_path_local() {
        assert!(is_path_local(
            "loeres v0.20.3 (/home/user/loeres/crates/loeres)"
        ));
        assert!(!is_path_local("rayon v1.12.0"));
        assert!(!is_path_local("serde v1.0.228 (proc-macro)"));
    }

    #[test]
    fn an_edge_tree_of_only_workspace_members_has_no_external_dependencies() {
        let tree = "loeres-device v0.20.3 (/repo/crates/loeres-device)\n\
                    loeres v0.20.3 (/repo/crates/loeres)\n\
                    loeres-backend-static v0.20.3 (/repo/crates/loeres-backend-static)\n\
                    loeres v0.20.3 (/repo/crates/loeres) (*)\n";
        assert!(external_from_tree(tree).is_empty());
    }

    #[test]
    fn a_registry_dependency_in_an_edge_tree_is_reported_once() {
        let tree = "loeres-device v0.20.3 (/repo/crates/loeres-device)\n\
                    loeres v0.20.3 (/repo/crates/loeres)\n\
                    libm v0.2.15\n\
                    heapless v0.8.0\n\
                    libm v0.2.15 (*)\n";
        assert_eq!(
            external_from_tree(tree),
            vec!["libm".to_owned(), "heapless".to_owned()]
        );
    }
}
