//! `doc-currency` — bounded RFC 020 documentation currency assertions.
//!
//! This gate checks stable metadata, lifecycle/index facts, navigation, and a
//! small explicit stale-phrase ledger. It deliberately does not attempt to
//! infer arbitrary prose semantics; human architecture review remains required.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

use loeres::{Extent, Fault, Input, InputFault, RefusalClass, SolverError, refusal_class};
use loeres_cli::contract::{
    ALL_ZERO_OBJECTIVE_DETAIL, ASYMMETRIC_QUADRATIC_DETAIL, CROSSED_BOUNDS_DETAIL,
    DEFAULT_MAX_ITERATIONS, DEFAULT_PROJECTION_MAX_SWEEPS, DEFAULT_PROJECTION_TOLERANCE,
    DEFAULT_TOLERANCE, DERIVED_CONSTRAINT_ROW_OVERFLOW_DETAIL,
    DERIVED_CONSTRAINT_ROW_UNDERFLOW_DETAIL, DERIVED_CURVATURE_OVERFLOW_DETAIL,
    DERIVED_STEP_OVERFLOW_DETAIL, DIVERGENT_STEP_SCALE_DETAIL, DOOR_EXIT_TRAITS,
    EXIT_FILE_NOT_FOUND, EXIT_NOT_CONVERGED, EXIT_OPERATIONAL, EXIT_PRECISION, EXIT_SCOPE,
    EXIT_SOLVED, MAX_PROBLEM_FILE_BYTES, MAX_VARIABLES, NON_FINITE_ENTRY_DETAIL,
    NON_POSITIVE_PROJECTION_TOLERANCE_DETAIL, NON_POSITIVE_STEP_SCALE_DETAIL,
    NON_POSITIVE_TOLERANCE_DETAIL, NOT_POSITIVE_SEMIDEFINITE_DETAIL, NUMERICAL_DOMAIN_DETAIL,
    PROBLEM_STATEMENT, SUGAR_DERIVATION_OVERFLOW_DETAIL, UNEXPLAINED_ERROR_DETAIL,
    ZERO_CONSTRAINT_ROW_DETAIL, ZERO_MAX_ITERATIONS_DETAIL, ZERO_PROJECTION_MAX_SWEEPS_DETAIL,
    ZERO_VARIABLES_DETAIL,
};

use super::check_rfcs::{
    RFC_DIRS, amendment_headings, amendment_ordinal, amendments_named_in_status,
    collect_ordinal_list, is_amendment_heading, leading_u32, mask_code_spans,
};
use super::conformance;
use super::link_audit;
use super::published_identity;
use super::published_metadata::{CLUSTER_SMOKE_FIXTURES, DEVICE_SMOKE_FIXTURES, PUBLISHED_CRATES};
use super::release_gate;

/// RFC 048: the three normative apex specs plus the four current-facing
/// documents that make release-scope claims of their own — a roadmap, a book
/// introduction, the book's specifications index, and the threat model — and
/// previously held none. Each carries the ordinary apex block (RFC 024 §3,
/// RFC 048 §3), byte-identical to the others, so a document making a
/// release-scope claim can no longer go stale without this gate seeing it.
const APEX_DOCS: &[&str] = &[
    "docs/specs/loeres-requirements-v1.md",
    "docs/specs/loeres-external-design-v1.md",
    "docs/specs/loeres-roadmap-milestones-v1.md",
    "ROADMAP.md",
    "docs/src/introduction.md",
    "docs/src/specifications.md",
    "docs/src/threat-model.md",
];

const RFC_FOLDERS: &[&str] = &["proposed", "accepted", "done", "archive"];

const LEGACY_APEX_MARKER: &str = "**RFC 020 shared currency metadata (draft).**";

/// Retired RFC 021 conditional apex marker. RFC 024 §11.3 retires the
/// one-release apparatus and Amendment 2 (§0.6) removes its module outright, so
/// this constant is the single owner of the string: the guard that the retired
/// marker never reappears in a tracked apex document.
const RETIRED_CONDITIONAL_APEX_MARKER: &str =
    "**RFC 021 conditional release-finalization metadata.**";

/// RFC 024 ordinary post-release apex marker.
///
/// The block it introduces records this tree's identity and the release this
/// documentation was last reconciled against — lineage, never release status
/// (Amendment 1 §0.1). Conflating identity and status was blocker B6; RFC 021
/// separated them for one finalization window, and RFC 024 makes the
/// separation the ordinary, permanent form.
const ORDINARY_APEX_MARKER: &str = "**Release currency metadata.**";

/// RFC 069 §4 item 2 handoffs: the dispatch-only cross-machine measurement
/// workflow, read here only for internal consistency (RFC 070 §4 / S1) --
/// this gate never dispatches it and never runs a container (RFC 070 §7.1).
const REPRODUCIBILITY_WORKFLOW_PATH: &str = ".github/workflows/reproducibility.yml";

/// RFC 070 §4 / S1: the exact `rustc` version the pinned reproducibility
/// container reports, re-derived by dispatching `reproducibility.yml` and
/// reading its `ctr-rustc` line (confirmed at commit `540b473`'s run
/// `49180534586`: `rustc 1.100.1 (20ddd0171 2026-11-25)`). Every
/// `rustc`-version literal the workflow names -- host-side or inside the
/// container, code or comment -- must equal this exactly; RFC 069 §4 item 1
/// is answered by *not* pinning `rust-toolchain.toml`, so this constant lives
/// here, not there.
const REPRODUCIBILITY_WORKFLOW_RUSTC_VERSION: &str = "1.100.1";

/// RFC 070 §4 / S1: the pinned build-container image the workflow's `docker
/// run` steps build inside, named by digest -- re-derived by dispatching the
/// workflow and reading its `ctr-image` line, which reads the digest back
/// from the pulled image rather than from the literal used to invoke it
/// (confirmed identical at the same run). Any reference to the `rust` image
/// in the workflow must equal this exactly, and must be a digest, never a
/// tag -- a tag is the form that looks pinned and silently is not
/// (RFC 070 §0.1 Amendment 1).
const REPRODUCIBILITY_WORKFLOW_IMAGE: &str =
    "rust@sha256:6a8589f7477584a6dc4e8a573a3469fd8ce973e6c8124089da5bf37820d1c780";

/// The structural sites RFC 070 §0.1 Amendment 1 measured: each anchor
/// precedes a `rustc`-version literal in `reproducibility.yml`, host-side or
/// inside the container block, code or comment. Scanning by these anchors
/// rather than by a bare version-shaped pattern is deliberate -- the file
/// also carries `v7.0.1` in a pinned-action comment, a version-shaped literal
/// that names an unrelated action's release, not this project's toolchain,
/// and a blind scan would wrongly compare it against the recorded `rustc`
/// version.
const REPRODUCIBILITY_WORKFLOW_VERSION_ANCHORS: &[&str] = &[
    "rustc +",
    "cargo +",
    "toolchain: ",
    "--toolchain ",
    "RUSTUP_TOOLCHAIN=",
];

const STALE_PHRASES: &[&str] = &[
    "current as of v0.13.1",
    "current as of repository release v0.13.1",
    "current v0.13.1",
    "no std-side solver kernel exists yet",
    "release-gate remains an alias",
    "phase 0 skeleton",
    "all solver engines remain in design",
    "workspace is treated as reset-required",
    // RFC 026 made the supply-chain gate enforced; these are the exact
    // phrasings that carried "not configured" from v0.14 until then, kept so
    // the claim cannot return to a current-facing document.
    "cargo audit/deny: n/a",
    "cargo audit/cargo deny: n/a",
    "supply-chain vulnerability/license checks and enforced artifact",
    "dependency vulnerability and license-policy scanning are not enforced",
];

/// RFC 054 S4: the safety-and-compliance vocabulary only, because these terms
/// cannot be anything but a suitability claim — a stated membership rule,
/// written beside the statement it protects, not an incident log (RFC 047
/// §1.1's criticism does not apply: extending this list means editing the
/// same place that defines the scope). Deliberately **not** included:
/// domain words like `robotics` or `energy grid`, which would also catch
/// legitimate prose (RFC 054 §6), and `WCET`, a legitimate engineering term
/// distinct from the unheld claim RFC 054 S2 deletes about it.
const SUITABILITY_CLAIM_TERMS: &[&str] = &[
    "safety-relevant",
    "safety relevant",
    "safety-critical",
    "safety critical",
    "medical iot",
    "medical device",
    "autonomous system",
];

/// RFC 054 S4's claim-making documents. Built from `CRATE_README_PATHS`
/// rather than a second, independently-ordered copy of the same five paths
/// (the reason RFC 051 §8 unified `CRATE_README_PATHS` in the first place),
/// so this is a function rather than a second literal `const` array.
///
/// `TERMS_OF_USE.md`, `docs/src/threat-model.md` and
/// `docs/specs/loeres-reconciliation-traceability-v020.md` are deliberately
/// absent. **This is a rule, not a convenience exemption**: a document whose
/// purpose is to name a standard and disclaim it must be able to name it —
/// `TERMS_OF_USE.md` names IEC 61508, ISO 26262, IEC 62304, EN 50128 and
/// DO-178C in order to say the project has been assessed against none of
/// them, and the reconciliation traceability document's `OQ-012` row records
/// that a safety-critical disclaimer is *missing*, which is the same naming-
/// to-disclaim shape. A fourth exclusion should not be added here for
/// convenience; it should be argued the way these three are.
fn suitability_claim_docs() -> impl Iterator<Item = &'static str> {
    std::iter::once(README_PATH)
        .chain(CRATE_README_PATHS.iter().copied())
        .chain([
            "docs/src/introduction.md",
            "docs/specs/loeres-requirements-v1.md",
            "docs/specs/loeres-external-design-v1.md",
            "docs/specs/loeres-roadmap-milestones-v1.md",
        ])
}

/// Documents that must no longer carry present-tense claims that the RFC 021
/// conditional apparatus is active, pending, or unresolved, now that `0.20.2`
/// has released (RFC 024 Amendment 1; review 036 blocker B1). Historical
/// descriptions of the protocol (framed as past events) are unaffected; only
/// the specific stale markers below are checked.
const CONDITIONAL_CURRENT_DOCS: &[&str] = &[
    "CHANGELOG.md",
    "README.md",
    "ROADMAP.md",
    "docs/src/introduction.md",
    "docs/src/threat-model.md",
    "docs/src/recovery-roadmap.md",
    "docs/src/specifications.md",
    "docs/specs/loeres-reconciliation-traceability-v020.md",
    "docs/specs/loeres-requirements-v1.md",
    "docs/specs/loeres-external-design-v1.md",
    "docs/specs/loeres-roadmap-milestones-v1.md",
    "rfcs/README.md",
    "rfcs/done/019-release-integrity-and-msrv-recovery.md",
    "rfcs/done/020-normative-documentation-authority-and-currency.md",
    "rfcs/done/021-conditional-release-finalization.md",
    "rfcs/handoffs/019-release-integrity-and-msrv-recovery/implementation-handoff.md",
    "rfcs/handoffs/020-normative-documentation-authority-and-currency/implementation-handoff.md",
    "rfcs/handoffs/021-conditional-release-finalization/implementation-handoff.md",
];

const CONDITIONAL_BOUNDARY_MARKERS: &[&str] = &[
    "Before external predicate `P` succeeds",
    "After `P` succeeds",
    "Tracked bytes alone do not establish whether `P` occurred",
    "GitHub release creation, registry publication, and certification remain separately authorized",
];

const CONDITIONAL_STALE_PHRASES: &[&str] = &[
    "The last externally activated repository release is v0.20.0",
    "Package/release readiness remains No-Go pending",
    "The repository remains No-Go for release/readiness claims",
    "Exact clean-tree Q2 evidence and review remain pending",
    "The owner must first make this atomic Q2 tree one clean exact revision",
    "actual release remain unestablished and unauthorized",
    // Extended below (review 036 B1) to match, verbatim, the specific
    // current-facing phrasing found and removed from each document. The
    // check is case-sensitive after whitespace normalization, so entries
    // mirror the deleted text exactly rather than a paraphrase.
    "implementation-complete and conditionally staged",
    "Implemented (conditional finalization for 0.20.2)",
    "Last released repository release: **",
    "do not prove activation",
    "does not prove which RFC 021 predicate branch applies",
    "not proof of which RFC 021 predicate branch applies",
    "RFC 021's conditional Status",
    "conditionally staged in `done/`",
];

#[derive(Clone, Debug, Eq, PartialEq)]
struct ApexCurrency {
    /// The version this tree carries. Bound to `workspace.package.version`.
    release: String,
    /// The repository release this documentation was last reconciled
    /// against (RFC 020 §11.3). Always strictly less than `release`, and
    /// must name a `CHANGELOG.md` record marked released (Amendment 1 §0.1).
    last_reconciled: String,
    normalized_block: String,
}

/// Parse `vX.Y.Z` or `X.Y.Z` into comparable components.
fn parse_version_triple(value: &str) -> Option<(u32, u32, u32)> {
    let trimmed = value.strip_prefix('v').unwrap_or(value);
    let mut parts = trimmed.split('.');
    let major = parts.next()?.parse().ok()?;
    let minor = parts.next()?.parse().ok()?;
    let patch = parts.next()?.parse().ok()?;
    if parts.next().is_some() {
        return None;
    }
    Some((major, minor, patch))
}

/// An `NNN-slug.md` RFC file name's number, or `None` if the name does not
/// match that canonical shape. Mirrors `check_rfcs::valid_rfc_file_name`.
fn numbered_rfc_file(name: &str) -> Option<u32> {
    let stem = name.strip_suffix(".md")?;
    let (number, slug) = stem.split_once('-')?;
    if number.len() != 3 || !number.chars().all(|c| c.is_ascii_digit()) || slug.is_empty() {
        return None;
    }
    number.parse().ok()
}

/// Render an ascending set of RFC numbers as the canonical compact scope
/// string (Amendment 1 §0.2): every maximal run of two or more consecutive
/// numbers collapses to `NNN-NNN`; an isolated number stands alone. There is
/// exactly one rendering per set.
fn render_scope(numbers: &BTreeSet<u32>) -> String {
    let mut parts = Vec::new();
    let mut iter = numbers.iter().copied().peekable();
    while let Some(start) = iter.next() {
        let mut end = start;
        while iter.peek() == Some(&(end + 1)) {
            end = iter.next().expect("peeked value exists");
        }
        if end > start {
            parts.push(format!("{start:03}-{end:03}"));
        } else {
            parts.push(format!("{start:03}"));
        }
    }
    format!("RFCs {}", parts.join(", "))
}

/// The exact set of implemented RFC numbers under `<root>/rfcs/done`,
/// excluding RFC 000 (Amendment 1 §0.2: it governs the RFC directory itself,
/// not product scope), rendered canonically.
///
/// A maximum is not a set: this binds every number actually present, so a
/// withdrawn or accepted-but-not-done RFC below the highest implemented
/// number cannot be certified as implemented (review 036 blocker B2). Any
/// file under `done/` that is not a valid `NNN-slug.md` name fails closed
/// rather than being silently skipped.
fn implemented_scope_at(root: &Path, errors: &mut Vec<String>) -> Option<String> {
    let entries = match fs::read_dir(root.join("rfcs").join("done")) {
        Ok(entries) => entries,
        Err(error) => {
            errors.push(format!("RFC SCOPE: cannot read rfcs/done: {error}"));
            return None;
        }
    };
    let mut numbers = BTreeSet::new();
    for entry in entries.flatten() {
        let name = entry.file_name();
        let Some(name) = name.to_str() else {
            errors.push("RFC SCOPE: rfcs/done contains a non-UTF-8 file name".to_owned());
            return None;
        };
        if name == ".gitkeep" {
            continue;
        }
        let Some(number) = numbered_rfc_file(name) else {
            errors.push(format!(
                "RFC SCOPE: rfcs/done/{name} is not a valid `NNN-slug.md` name"
            ));
            return None;
        };
        if number != 0 {
            numbers.insert(number);
        }
    }
    if numbers.is_empty() {
        errors.push("RFC SCOPE: rfcs/done contains no numbered RFC".to_owned());
        return None;
    }
    Some(render_scope(&numbers))
}

fn implemented_scope(errors: &mut Vec<String>) -> Option<String> {
    implemented_scope_at(Path::new("."), errors)
}

const CHANGELOG_PATH: &str = "CHANGELOG.md";

/// Permitted `**Release status:**` values (developer handoff §4.2), in the
/// order checked. Order does not affect correctness, since each candidate is
/// matched as a whole token, but withdrawn/unreleased are checked first so
/// the more specific multi-word value is never shadowed by a shorter one.
const CHANGELOG_STATUS_VALUES: &[&str] = &["withdrawn candidate", "unreleased", "released"];

/// The `**Release status:**` value recorded immediately under a version's
/// `## [X]` heading in the given `CHANGELOG.md` source.
///
/// Pure function of the supplied source so tests can exercise every required
/// case (missing heading, missing marker, each permitted value) without a
/// real file on disk.
pub(crate) fn parse_changelog_release_status(
    source: &str,
    version: &str,
) -> Result<String, String> {
    let heading_prefix = format!("## [{version}]");
    let lines = source.lines().collect::<Vec<_>>();
    let heading_index = lines.iter().position(|line| {
        line.strip_prefix(&heading_prefix)
            .map(|suffix| suffix.is_empty() || suffix.starts_with(char::is_whitespace))
            .unwrap_or(false)
    });
    let Some(heading_index) = heading_index else {
        return Err(format!("no `{heading_prefix}` heading"));
    };
    let Some(status_line) = lines[heading_index + 1..]
        .iter()
        .find(|line| !line.trim().is_empty())
    else {
        return Err(format!(
            "`{heading_prefix}` heading has no release-status line"
        ));
    };
    let Some(value) = status_line.trim().strip_prefix("**Release status:** ") else {
        return Err(format!(
            "`{heading_prefix}` heading's first line is not a `**Release status:**` marker"
        ));
    };
    for candidate in CHANGELOG_STATUS_VALUES {
        if value == *candidate || value.starts_with(&format!("{candidate} (")) {
            return Ok((*candidate).to_owned());
        }
    }
    Err(format!(
        "`{heading_prefix}` release status `{value}` is not one of {CHANGELOG_STATUS_VALUES:?}"
    ))
}

fn changelog_marks_released(source: &str, version: &str) -> Result<(), String> {
    match parse_changelog_release_status(source, version) {
        Ok(status) if status == "released" => Ok(()),
        Ok(status) => Err(format!(
            "CHANGELOG.md marks `{version}` `{status}`, not `released`"
        )),
        Err(error) => Err(format!("CHANGELOG.md: {error}")),
    }
}

/// The repository release this documentation is currently reconciled against,
/// as recorded by the ordinary apex block.
///
/// Used by the release-candidate preflight so intended-tag validation depends
/// on reviewed normative documentation rather than one-release metadata.
pub(crate) fn ordinary_last_reconciled_release() -> Result<String, String> {
    let path = APEX_DOCS
        .first()
        .ok_or_else(|| "no apex document configured".to_owned())?;
    let source =
        fs::read_to_string(path).map_err(|error| format!("cannot read {path}: {error}"))?;
    let block = extract_currency_block(&source, ORDINARY_APEX_MARKER)?;
    bounded_value(
        &normalize_whitespace(&block),
        "Last reconciled repository release: **",
        "**",
    )
    .ok_or_else(|| format!("{path} has no last-reconciled field"))
}

pub fn run() -> bool {
    eprintln!("[doc-currency] bounded RFC 020 documentation assertions");
    let errors = validate_repository();
    for error in &errors {
        eprintln!("  {error}");
    }
    let ok = errors.is_empty();
    eprintln!("[doc-currency] {}", if ok { "PASS" } else { "FAIL" });
    ok
}

/// RFC 062 S6: `docs/src/documentation-convention.md`'s "What is checked and
/// what is guidance" table (its `Site` column), cross-checked here rather
/// than trusted — a row's citation can rot the same way `:137` did between
/// RFC 060's merge and architect review 145 finding it. `(file, function)`,
/// both the implementer's independent re-measurement against the tree, not
/// a transcription of the row text. A line number is deliberately not part
/// of this: it would be the exact citation style §4 of the same document
/// calls out as rot-prone.
const DOCUMENTATION_CONVENTION_CITATIONS: &[(&str, &str, &str)] = &[
    (
        "README length 100-200 lines",
        "doc_currency.rs",
        "readme_length_findings",
    ),
    (
        "README Quick Start equals the marked example region, byte-for-byte",
        "doc_currency.rs",
        "readme_example_findings",
    ),
    (
        "Marked region under 20 lines",
        "doc_currency.rs",
        "marked_region",
    ),
    (
        "README dependency requirement names the newest published minor",
        "doc_currency.rs",
        "check_readme_requirements",
    ),
    (
        "The release table and the crates.io paragraph agree with CHANGELOG.md and the apex block",
        "doc_currency.rs",
        "check_release_table",
    ),
    (
        "A docs/src/ link resolves inside docs/src/",
        "link_audit.rs",
        "book_boundary_findings",
    ),
    (
        "No stale release phrases or release notes in current-facing docs",
        "doc_currency.rs",
        "stale_phrases_in",
    ),
    (
        "Each example builds, runs, and is dependency-isolated",
        "examples.rs",
        "example_findings",
    ),
    (
        "Captured output in the book matches the run",
        "examples.rs",
        "captured_output_findings",
    ),
    (
        "Every registered captured example has a marked block",
        "examples.rs",
        "captured_blocks",
    ),
    (
        "A citation names a section or symbol, not a line, in a current-facing document",
        "doc_currency.rs",
        "citation_form_findings",
    ),
];

/// RFC 062 S6 proof: this is a **citation-resolves** check, not a
/// prose-matches-behaviour check (RFC 047 anti-goal B) — it only asserts
/// that the named function still exists in the named file, which is what a
/// rename or deletion breaks and what `:137` going stale actually was. A
/// free function of `citations` (rather than reading the module constant
/// directly) so a test can feed it a deliberately broken row without
/// touching the real table.
fn citation_findings(citations: &[(&str, &str, &str)]) -> Vec<String> {
    // `CARGO_MANIFEST_DIR` (compile-time, absolute) rather than a CWD-relative
    // path: `cargo xtask check` runs from the repo root, but `cargo test`
    // does not, and this function is called from both.
    let checks_dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("src/checks");
    let mut findings = Vec::new();
    for (row, file, function) in citations {
        let path = checks_dir.join(file);
        match fs::read_to_string(&path) {
            Ok(source) => {
                if !source.contains(&format!("fn {function}(")) {
                    findings.push(format!(
                        "documentation-convention.md row `{row}`: citation `{file} {function}` does not resolve"
                    ));
                }
            }
            Err(e) => findings.push(format!(
                "documentation-convention.md row `{row}`: cannot read {}: {e}",
                path.display()
            )),
        }
    }
    findings
}

fn check_documentation_convention_citations(errors: &mut Vec<String>) {
    let findings = citation_findings(DOCUMENTATION_CONVENTION_CITATIONS);
    if findings.is_empty() {
        eprintln!(
            "  documentation-convention.md: all {} claim-table citations resolve",
            DOCUMENTATION_CONVENTION_CITATIONS.len()
        );
    }
    errors.extend(findings);
}

/// Whether `path` has `rfcs` immediately followed by `done` among its
/// normal components — `rfcs/done/`, in any form `collect_md` returns it
/// (e.g. prefixed with `./`). RFC 063 Amendment 1 A1.1: this is S3's
/// domain, not an exemption from it — `doc-currency` asserts that
/// *current* documents are current, and a frozen historical record in
/// `rfcs/done/` makes no claim about the present. A table's own rendering
/// claims nothing about now, which is why this scoping does not follow
/// `doc_currency.rs`'s other `done/`-inclusive checks (phase references,
/// which claim something exists *now* and so deliberately do read
/// `done/` — a different axis, per A1.1).
fn is_under_rfcs_done(path: &Path) -> bool {
    let names: Vec<&str> = path
        .components()
        .filter_map(|c| match c {
            std::path::Component::Normal(n) => n.to_str(),
            _ => None,
        })
        .collect();
    names.windows(2).any(|w| w == ["rfcs", "done"])
}

/// One table row's cells, splitting on **unescaped** `|` only (RFC 063
/// facts 5/6: a bar inside a code span still splits a cell — GFM's table
/// extension splits rows into cells before any inline/code-span parsing
/// runs — but a backslash-escaped `\|` does not split, regardless of where
/// it sits). A single optional leading and trailing `|` frame the row per
/// GFM and are stripped before splitting, not counted as cell boundaries
/// themselves. Returns `None` for a line with no `|` at all, so an
/// ordinary horizontal rule (`---`) is never mistaken for a one-cell
/// delimiter row.
fn table_row_cells(line: &str) -> Option<Vec<String>> {
    let trimmed = line.trim();
    if !trimmed.contains('|') {
        return None;
    }
    let mut body = trimmed;
    if let Some(rest) = body.strip_prefix('|') {
        body = rest;
    }
    if let Some(rest) = body.strip_suffix('|') {
        body = rest;
    }
    let mut cells = Vec::new();
    let mut current = String::new();
    let mut backslashes = 0usize;
    for ch in body.chars() {
        if ch == '\\' {
            backslashes += 1;
            current.push(ch);
        } else if ch == '|' && backslashes % 2 == 0 {
            cells.push(std::mem::take(&mut current));
            backslashes = 0;
        } else {
            current.push(ch);
            backslashes = 0;
        }
    }
    cells.push(current);
    Some(cells)
}

/// Whether one delimiter-row cell is well-formed: optional leading and
/// trailing `:`, at least one `-` between them, nothing else.
fn is_delimiter_cell(cell: &str) -> bool {
    let chars: Vec<char> = cell.trim().chars().collect();
    if chars.is_empty() {
        return false;
    }
    let mut lo = 0;
    let mut hi = chars.len();
    if chars[lo] == ':' {
        lo += 1;
    }
    if hi > lo && chars[hi - 1] == ':' {
        hi -= 1;
    }
    lo < hi && chars[lo..hi].iter().all(|&c| c == '-')
}

fn is_delimiter_row(cells: &[String]) -> bool {
    !cells.is_empty() && cells.iter().all(|c| is_delimiter_cell(c))
}

fn is_fence_delimiter(line: &str) -> bool {
    let t = line.trim_start();
    t.starts_with("```") || t.starts_with("~~~")
}

/// RFC 063 S3: every GFM table's rows carry the cell count their header
/// does — mode A (header/delimiter cell count disagree: the whole table
/// renders as a paragraph of literal pipes) and mode B (a body row has a
/// different cell count than its header: the row renders truncated,
/// silently dropping content past the header's column count) are both
/// asserted here, over one pass of the file's lines. Skips fenced code
/// blocks (fact/A2.6: GFM renders no table inside a fence, so an example
/// table *shown* in a fence, as this very check's own test vectors are,
/// must not be flagged). One finding per cause: a bad header is reported
/// once and its body rows are not compared against it at all (a broken
/// header makes every following row "mismatch" by construction, which is
/// not new information — RFC 058 architect review 123 F1 and RFC 063 fact
/// 7/A2.3 both record a check that cascaded one cause into many findings).
fn table_findings_in(path: &Path, source: &str) -> Vec<String> {
    let lines: Vec<&str> = source.lines().collect();
    let mut findings = Vec::new();
    let mut in_fence = false;
    let mut i = 0usize;
    while i < lines.len() {
        let line = lines[i];
        if is_fence_delimiter(line) {
            in_fence = !in_fence;
            i += 1;
            continue;
        }
        if in_fence {
            i += 1;
            continue;
        }
        if i + 1 < lines.len() {
            if let (Some(header_cells), Some(delim_cells)) =
                (table_row_cells(line), table_row_cells(lines[i + 1]))
            {
                if is_delimiter_row(&delim_cells) {
                    if header_cells.len() != delim_cells.len() {
                        findings.push(format!(
                            "{}:{}: table header has {} cell(s), its delimiter row has {} \
                             (mode A, renders no table at all) -- {:?}",
                            path.display(),
                            i + 1,
                            header_cells.len(),
                            delim_cells.len(),
                            line.trim()
                        ));
                        i += 2;
                        continue;
                    }
                    let header_count = header_cells.len();
                    let mut j = i + 2;
                    while j < lines.len() {
                        let body_line = lines[j];
                        if body_line.trim().is_empty() || is_fence_delimiter(body_line) {
                            break;
                        }
                        let Some(body_cells) = table_row_cells(body_line) else {
                            break;
                        };
                        if body_cells.len() != header_count {
                            findings.push(format!(
                                "{}:{}: table row has {} cell(s), its header has {} \
                                 (mode B, renders truncated) -- {:?}",
                                path.display(),
                                j + 1,
                                body_cells.len(),
                                header_count,
                                body_line.trim()
                            ));
                        }
                        j += 1;
                    }
                    i = j;
                    continue;
                }
            }
        }
        i += 1;
    }
    findings
}

/// `root`-parameterized so a test can pass the real repository root
/// (`cargo test`'s working directory is the crate directory, not the repo
/// root `cargo xtask` runs from — a test that scanned `"."` under `cargo
/// test` would walk zero files and pass vacuously, exactly the failure
/// mode RFC 063 §2.3 item 5 exists to rule out).
fn table_cell_findings_under(root: &Path) -> Vec<String> {
    let mut paths = Vec::new();
    link_audit::collect_md(root, &mut paths);
    let mut findings = Vec::new();
    for path in paths {
        if is_under_rfcs_done(&path) {
            continue;
        }
        let Ok(source) = fs::read_to_string(&path) else {
            continue;
        };
        findings.extend(table_findings_in(&path, &source));
    }
    findings
}

fn table_cell_findings() -> Vec<String> {
    table_cell_findings_under(Path::new("."))
}

fn validate_repository() -> Vec<String> {
    let mut errors = Vec::new();
    check_documentation_convention_citations(&mut errors);
    errors.extend(table_cell_findings());
    let expected_release = workspace_release_marker(&mut errors);
    // Derived once and threaded to both callers (RFC 052 corrections §4):
    // `rfcs/done/` is read by `fs::read_dir` exactly once per run, and a
    // malformed file under it is reported once, not once per caller.
    let implemented_scope = implemented_scope(&mut errors);
    let last_reconciled = check_apex_currency(
        expected_release.as_deref(),
        implemented_scope.as_deref(),
        &mut errors,
    );
    // RFC 060 S2: `newest_published_version` is called exactly once per run
    // and threaded to both consumers (the README requirement's clause 1,
    // and the release table's crates.io paragraph clause) — a second call
    // would duplicate `is_published`'s fail-closed findings in the report.
    let newest_published = match read_required(CHANGELOG_PATH, &mut errors) {
        Some(changelog) => {
            let (newest_published, publication_findings) = newest_published_version(&changelog);
            errors.extend(publication_findings);
            newest_published
        }
        None => None,
    };
    check_rfc_index(&mut errors);
    check_root_roadmap(&mut errors);
    check_book_navigation(&mut errors);
    check_release_local_paths(&mut errors);
    check_stale_ledger(&mut errors);
    check_suitability_claims(&mut errors);
    check_conditional_current_prose(&mut errors);
    check_readme_landing(&mut errors);
    check_readme_requirements(newest_published.as_deref(), &mut errors);
    check_import_model_requirements(&mut errors);
    check_release_table(
        last_reconciled.as_deref(),
        implemented_scope.as_deref(),
        newest_published.as_deref(),
        &mut errors,
    );
    check_phase_sequence(&mut errors);
    check_example_guides(&mut errors);
    check_door_contract(&mut errors);
    check_published_artifact_identity(newest_published.as_deref(), &mut errors);
    check_sparse_index_url_documented(&mut errors);
    check_conformance_fixture_counts_documented(&mut errors);
    check_conformance_commands_documented(&mut errors);
    check_identity_reader_commands_documented(&mut errors);
    check_reproducibility_workflow_pins(&mut errors);
    check_roadmap_points_forward(&mut errors);
    check_deferral_register_confirmed_this_cycle(&mut errors);
    check_deferral_register_closure_checks(&mut errors);
    check_verification_chapter_gate_table(&mut errors);
    check_changelog_version_links(&mut errors);
    check_citation_form(&mut errors);
    check_cut_trigger(&mut errors);
    check_amendment_ordinal_citations(&mut errors);
    check_readme_index_table(&mut errors);
    check_semver_clauses_quoted(&mut errors);
    errors
}

/// 0.32.0 slice C / `post-0.31.0-scope/implementation-handoff.md` §4:
/// `docs/src/verification.md`'s "## The gate set" table once claimed
/// `check-public-api` asserted "the public surface matches its recorded
/// shape" — there is no recorded shape — and named 19 of the aggregate's
/// 21 gates. Both were repaired by hand; nothing asserted the repair,
/// which is why it drifted in the first place (property **B**: every
/// claim a user can read is asserted by a gate; property **G** applies
/// that to this project's own documents). This reads the chapter's own
/// gate-name column and compares it against `release_gate::gate_names()`
/// — the runner's one list, not a second hand-maintained copy.
fn check_verification_chapter_gate_table(errors: &mut Vec<String>) {
    let Some(chapter) = read_required(VERIFICATION_CHAPTER_PATH, errors) else {
        return;
    };
    let runner_names = release_gate::gate_names();
    let findings = verification_chapter_gate_table_findings(&chapter, &runner_names);
    if findings.is_empty() {
        eprintln!(
            "  {VERIFICATION_CHAPTER_PATH}: {} gate name(s) agree with the runner's own order",
            runner_names.len()
        );
    }
    errors.extend(findings);
}

/// `docs/src/verification.md`'s "## The gate set" table, gate names only,
/// in table order — the first cell of every row after the header and its
/// `|---|---|---|` separator, backticks stripped. The header and
/// separator rows are excluded by the same rule that selects a real row:
/// every real row's first cell is backtick-wrapped, and neither of those
/// two is, so no heading-row special case is needed. A row whose first
/// cell is not backtick-wrapped is otherwise skipped rather than guessed
/// at — a malformed row should shrink the count compared, not be read as
/// a name that was never written (RFC 063's own lesson: a clean result
/// from a scan that matched the wrong rows is the failure, not a pass).
fn verification_chapter_gate_names(chapter: &str) -> Vec<String> {
    let Some(section) = section_after_heading(chapter, "## The gate set") else {
        return Vec::new();
    };
    let mut names = Vec::new();
    for line in section.lines() {
        let Some(cells) = table_row_cells(line) else {
            continue;
        };
        let Some(first) = cells.first() else { continue };
        if let Some(name) = first
            .trim()
            .strip_prefix('`')
            .and_then(|s| s.strip_suffix('`'))
        {
            names.push(name.to_owned());
        }
    }
    names
}

/// The comparison half of `check_verification_chapter_gate_table`, pulled
/// out for the same reason `stale_scope_directory_finding` above was: unit
/// tests need it without touching the filesystem. Membership is checked
/// **before and independent of** order (both directions, so a row the
/// runner lost and a row the chapter never had are told apart): equal sets
/// in different orders is a defect the slice's own proof requires catching
/// separately from a missing or extra row, so an order mismatch is only
/// reported once the two sets already agree — otherwise a membership
/// finding would always also print a spurious order finding beside it.
fn verification_chapter_gate_table_findings(chapter: &str, runner_names: &[&str]) -> Vec<String> {
    let chapter_names = verification_chapter_gate_names(chapter);
    let chapter_set: BTreeSet<&str> = chapter_names.iter().map(String::as_str).collect();
    let runner_set: BTreeSet<&str> = runner_names.iter().copied().collect();
    let mut findings = Vec::new();
    for name in runner_set.difference(&chapter_set) {
        findings.push(format!(
            "VERIFICATION CHAPTER: {VERIFICATION_CHAPTER_PATH}'s gate table has no row for \
             `{name}`, which `cargo xtask check` runs"
        ));
    }
    for name in chapter_set.difference(&runner_set) {
        findings.push(format!(
            "VERIFICATION CHAPTER: {VERIFICATION_CHAPTER_PATH}'s gate table names `{name}`, \
             which `cargo xtask check` does not run"
        ));
    }
    if findings.is_empty() {
        let chapter_order: Vec<&str> = chapter_names.iter().map(String::as_str).collect();
        if chapter_order != runner_names {
            findings.push(format!(
                "VERIFICATION CHAPTER: {VERIFICATION_CHAPTER_PATH}'s gate table names the same \
                 {} gates `cargo xtask check` runs, but not in the runner's own order",
                chapter_order.len()
            ));
        }
    }
    findings
}

/// RFC 066 §2.4: four shape-only assertions on the newest published version's
/// `**Published artifact identity.**` block. Shape only — it does not verify a
/// digest's *value*, which needs packaging and the registry; `published-identity
/// --check` is where value verification lives (§2.4's own distinction, so this
/// gate is not the class `0.29.0` spent a release removing: an assertion that
/// silently could not check what its name says).
fn check_published_artifact_identity(newest_published: Option<&str>, errors: &mut Vec<String>) {
    let Some(version) = newest_published else {
        return;
    };
    let Some(changelog) = read_required(CHANGELOG_PATH, errors) else {
        return;
    };
    let Some(section) = published_identity::changelog_version_section(&changelog, version) else {
        errors.push(format!(
            "PUBLISHED IDENTITY: {CHANGELOG_PATH} has no `## [{version}]` heading"
        ));
        return;
    };
    let blocks = published_identity::published_artifact_identity_blocks(&section);
    if blocks.len() != 1 {
        errors.push(format!(
            "PUBLISHED IDENTITY: `## [{version}]`'s entry carries {} \
             `{}` blocks, not exactly one",
            blocks.len(),
            published_identity::PUBLISHED_ARTIFACT_IDENTITY_MARKER
        ));
        return;
    }
    let block = blocks[0];
    let rows = published_identity::published_artifact_identity_rows(block);
    let named: BTreeSet<&str> = rows.iter().map(|(name, _, _)| name.as_str()).collect();
    let expected: BTreeSet<&str> = PUBLISHED_CRATES.iter().copied().collect();
    for crate_name in expected.difference(&named) {
        errors.push(format!(
            "PUBLISHED IDENTITY: `## [{version}]`'s block names no row for {crate_name}"
        ));
    }
    for crate_name in named.difference(&expected) {
        errors.push(format!(
            "PUBLISHED IDENTITY: `## [{version}]`'s block names {crate_name}, which is not in \
             PUBLISHED_CRATES"
        ));
    }
    for (name, package, content) in &rows {
        if !is_lowercase_hex64(package) {
            errors.push(format!(
                "PUBLISHED IDENTITY: `## [{version}]`'s block's {name} package digest \
                 `{package}` is not 64 lowercase hex characters"
            ));
        }
        if !is_lowercase_hex64(content) {
            errors.push(format!(
                "PUBLISHED IDENTITY: `## [{version}]`'s block's {name} content digest \
                 `{content}` is not 64 lowercase hex characters"
            ));
        }
    }
    if !published_identity::block_names_a_cargo_version(block) {
        errors.push(format!(
            "PUBLISHED IDENTITY: `## [{version}]`'s block names no cargo version"
        ));
    }
}

fn is_lowercase_hex64(value: &str) -> bool {
    value.len() == 64
        && value
            .bytes()
            .all(|byte| matches!(byte, b'0'..=b'9' | b'a'..=b'f'))
}

/// RFC 067 Amendment 1 A1.1: the reader's one-line convenience command in
/// `docs/src/verification.md` must name the same sparse-index URL
/// `published_identity::index_url` computes for `loeres` -- an offline string
/// comparison between a constant (the function's own output) and a fence,
/// the shape the door chapter already uses. Without this the documented
/// command rots silently the first time crates.io changes the index layout;
/// with it, that change fails here offline and fails S2 loudly at
/// publication (RFC 067 §4).
fn check_sparse_index_url_documented(errors: &mut Vec<String>) {
    let Some(source) = read_required(VERIFICATION_CHAPTER_PATH, errors) else {
        return;
    };
    let expected = published_identity::index_url("loeres");
    for (number, line) in source.lines().enumerate() {
        if line.contains("index.crates.io") {
            if !line.contains(&expected) {
                errors.push(format!(
                    "DOC: {VERIFICATION_CHAPTER_PATH}:{} does not name the sparse-index URL \
                     `{expected}` that published_identity::index_url computes for `loeres`: {}",
                    number + 1,
                    line.trim()
                ));
            }
            return;
        }
    }
    errors.push(format!(
        "DOC: {VERIFICATION_CHAPTER_PATH} names no sparse-index URL for the reader's \
         convenience command (RFC 067 Amendment 1 A1.1)"
    ));
}

/// Architect review 166 N5: the verification chapter's "all `N` for
/// `loeres-cluster`, ... subset of `M` for `loeres-device`" sentence names two
/// numerals that `corpus_drift_findings` (review 165 N3) never taught anyone to
/// read — it ties `CLUSTER_SMOKE_FIXTURES`/`DEVICE_SMOKE_FIXTURES` to the real
/// corpus, but nothing ties the chapter's own prose to those lists. Same shape
/// as `check_sparse_index_url_documented`: a document literal against a
/// computed value, offline. Without this, the first legitimate corpus size
/// change leaves the chapter stating a stale count while every other gate is
/// green.
fn check_conformance_fixture_counts_documented(errors: &mut Vec<String>) {
    let Some(source) = read_required(VERIFICATION_CHAPTER_PATH, errors) else {
        return;
    };
    check_numeral_claim(
        &source,
        "for `loeres-cluster`",
        &format!("all {} for `loeres-cluster`", CLUSTER_SMOKE_FIXTURES.len()),
        errors,
    );
    check_numeral_claim(
        &source,
        "for `loeres-device`",
        &format!(
            "subset of {} for `loeres-device`",
            DEVICE_SMOKE_FIXTURES.len()
        ),
        errors,
    );
}

/// One crate's half of `check_conformance_fixture_counts_documented`: find the
/// line carrying `anchor` (e.g. "for `loeres-cluster`"), and assert it
/// contains `expected` verbatim rather than some other numeral.
fn check_numeral_claim(source: &str, anchor: &str, expected: &str, errors: &mut Vec<String>) {
    for (number, line) in source.lines().enumerate() {
        if line.contains(anchor) {
            if !line.contains(expected) {
                errors.push(format!(
                    "DOC: {VERIFICATION_CHAPTER_PATH}:{} does not state `{expected}`, the real \
                     fixture count from the settled list: {}",
                    number + 1,
                    line.trim()
                ));
            }
            return;
        }
    }
    errors.push(format!(
        "DOC: {VERIFICATION_CHAPTER_PATH} names no fixture-count sentence carrying `{anchor}` \
         (RFC 067 S4 / architect review 166 N5)"
    ));
}

/// Architect review 168 N8/R1: the chapter's own two fenced commands at
/// `docs/src/verification.md:165-167` were asserted by nothing, and the
/// device guard's message could be edited to a command that *works* without
/// running this corpus -- review 168 measured that swapping in
/// `cargo test -p loeres --lib` still left `conformance` at real exit `0`.
/// The fix is not a hardcoded expected count (that would be review 165 N3's
/// defect again, the first time a fixture is added); it is one source of
/// truth across three sites: this asserts the chapter's cluster line equals
/// `conformance::CLUSTER_GUARD_COMMAND`, the fixed invocation
/// `device_feature_guard_findings` itself runs, and the chapter's device line
/// equals `conformance::device_guard_command()`, the command that same gate
/// extracts from the guard's own `panic!` message and also runs. So an edit
/// to either side -- the chapter or the message -- now disagrees with the
/// other, which is what makes it fail (review 168 R2): not because the text
/// is compared to itself, and not only because the edited command fails to
/// run, but because the chapter and the message must still name the same
/// command.
fn check_conformance_commands_documented(errors: &mut Vec<String>) {
    let Some(source) = read_required(VERIFICATION_CHAPTER_PATH, errors) else {
        return;
    };
    check_corpus_command_claim(
        &source,
        "loeres-cluster",
        conformance::CLUSTER_GUARD_COMMAND,
        errors,
    );
    match conformance::device_guard_command() {
        Ok(expected) => check_corpus_command_claim(&source, "loeres-device", &expected, errors),
        Err(error) => errors.push(format!("DOC: {error}")),
    }
}

/// One crate's half of `check_conformance_commands_documented`: find the
/// fenced line naming both "cargo test" and `crate_name`, and assert it
/// equals `expected` exactly rather than some other command.
fn check_corpus_command_claim(
    source: &str,
    crate_name: &str,
    expected: &str,
    errors: &mut Vec<String>,
) {
    for (number, line) in source.lines().enumerate() {
        if line.contains("cargo test") && line.contains(crate_name) {
            if line.trim() != expected {
                errors.push(format!(
                    "DOC: {VERIFICATION_CHAPTER_PATH}:{} does not name `{expected}`, the command \
                     the conformance gate itself runs for {crate_name}: {}",
                    number + 1,
                    line.trim()
                ));
            }
            return;
        }
    }
    errors.push(format!(
        "DOC: {VERIFICATION_CHAPTER_PATH} names no `cargo test` command for {crate_name} \
         (architect review 168 N8)"
    ));
}

/// RFC 068 S1: each of the chapter's two download-reproducible reader
/// commands -- `sha256sum` over the `.crate` and the content-digest manifest
/// pipeline -- is a fenced copy of an `xtask` constant, following the
/// `check_sparse_index_url_documented` precedent one level further: a
/// documented command this project does not assert is the defect RFC 068
/// exists to remove, and it must not reintroduce one slice away from the
/// one it fixed last.
fn check_identity_reader_commands_documented(errors: &mut Vec<String>) {
    let Some(source) = read_required(VERIFICATION_CHAPTER_PATH, errors) else {
        return;
    };
    check_fenced_block_claim(
        &source,
        "sha256sum loeres-",
        published_identity::PACKAGE_SHA256_DOWNLOAD_COMMAND,
        errors,
        "RFC 068 S1, the package digest's download form",
    );
    check_fenced_block_claim(
        &source,
        "tar -xzf loeres-",
        published_identity::CONTENT_SHA256_MANIFEST_COMMAND,
        errors,
        "RFC 068 S1, the content digest's manifest form",
    );
}

/// One reader command's half of `check_identity_reader_commands_documented`:
/// find the fenced (` ``` `-delimited) block whose first line starts with
/// `anchor`, and assert its full text equals `expected` exactly. Unlike
/// `check_corpus_command_claim`, the asserted copy is a whole multi-line
/// block, not one line, because the content-digest pipeline is itself
/// several lines.
fn check_fenced_block_claim(
    source: &str,
    anchor: &str,
    expected: &str,
    errors: &mut Vec<String>,
    context: &str,
) {
    let lines: Vec<&str> = source.lines().collect();
    let mut index = 0;
    while index < lines.len() {
        if lines[index].trim_start().starts_with("```") {
            let fence_line = index;
            let mut end = index + 1;
            while end < lines.len() && !lines[end].trim_start().starts_with("```") {
                end += 1;
            }
            let block = &lines[fence_line + 1..end];
            if block.first().is_some_and(|first| first.starts_with(anchor)) {
                let joined = block.join("\n");
                if joined != expected {
                    errors.push(format!(
                        "DOC: {VERIFICATION_CHAPTER_PATH}:{}-{} fenced block does not match the \
                         reader command this project asserts ({context}): found {joined:?}, \
                         expected {expected:?}",
                        fence_line + 2,
                        end
                    ));
                }
                return;
            }
            index = end + 1;
            continue;
        }
        index += 1;
    }
    errors.push(format!(
        "DOC: {VERIFICATION_CHAPTER_PATH} names no fenced block starting with `{anchor}` \
         ({context})"
    ));
}

/// RFC 070 §4 / S1, implementation handoff 5: `.github/workflows/
/// reproducibility.yml` names the pinned toolchain at eleven sites and the
/// pinned build image at three, and nothing before this related the image
/// digest to a version -- a bump to one site without the others leaves a
/// recipe that looks pinned, passes, and is not (RFC 070 §4's hazard). This
/// asserts agreement between tracked sites only: no container is run and no
/// image is pulled (RFC 070 §7.1), so the guarantee is exactly that no edit
/// leaving the file internally inconsistent can pass, and nothing more.
fn check_reproducibility_workflow_pins(errors: &mut Vec<String>) {
    let Some(source) = read_required(REPRODUCIBILITY_WORKFLOW_PATH, errors) else {
        return;
    };
    let (findings, version_sites, image_sites) = reproducibility_workflow_pin_findings(&source);
    if findings.is_empty() {
        eprintln!(
            "  {REPRODUCIBILITY_WORKFLOW_PATH}: {version_sites} rustc-version site(s) and \
             {image_sites} image-reference site(s) agree with the recorded pins"
        );
    }
    errors.extend(findings);
}

/// `source`-parameterized half of `check_reproducibility_workflow_pins`, so a
/// test can feed it a mutated copy of the real file without touching the
/// tracked one. Returns the findings plus the count of sites each category
/// examined, so a clean result is distinguishable from a scan that examined
/// nothing (handoff-5 §5 proof 2).
fn reproducibility_workflow_pin_findings(source: &str) -> (Vec<String>, usize, usize) {
    let mut errors = Vec::new();
    let mut version_sites = 0usize;
    let mut image_sites = 0usize;
    for (number, line) in source.lines().enumerate() {
        version_sites += check_version_literals_on_line(number, line, &mut errors);
        image_sites += check_image_references_on_line(number, line, &mut errors);
    }
    (errors, version_sites, image_sites)
}

/// One line's share of `reproducibility_workflow_pin_findings`: every
/// occurrence of one of `REPRODUCIBILITY_WORKFLOW_VERSION_ANCHORS` on `line`,
/// each followed by the maximal run of ASCII digits and `.` that is the
/// version literal itself -- extracted whole and compared for exact string
/// equality, never `contains` or a line-count (`grep -c`), so a line naming
/// two sites is counted twice and `1.100.10` (which *contains* `1.100.1`) is
/// correctly reported as a different version rather than silently accepted
/// -- this project has already paid for both of those exact mistakes once.
/// Returns the number of sites examined on this line.
fn check_version_literals_on_line(number: usize, line: &str, errors: &mut Vec<String>) -> usize {
    let mut sites = 0usize;
    for anchor in REPRODUCIBILITY_WORKFLOW_VERSION_ANCHORS {
        let mut start = 0usize;
        while let Some(found) = line[start..].find(anchor) {
            let anchor_start = start + found;
            let value_start = anchor_start + anchor.len();
            let value_end = line[value_start..]
                .find(|c: char| !(c.is_ascii_digit() || c == '.'))
                .map(|offset| value_start + offset)
                .unwrap_or(line.len());
            let literal = &line[value_start..value_end];
            sites += 1;
            if literal != REPRODUCIBILITY_WORKFLOW_RUSTC_VERSION {
                errors.push(format!(
                    "REPRODUCIBILITY WORKFLOW: {REPRODUCIBILITY_WORKFLOW_PATH}:{} names rustc \
                     version `{literal}` after `{anchor}`, not the recorded \
                     `{REPRODUCIBILITY_WORKFLOW_RUSTC_VERSION}`: {}",
                    number + 1,
                    line.trim()
                ));
            }
            start = value_end;
        }
    }
    sites
}

/// Whether the byte at `start` in `line` begins a whole word -- the
/// character immediately before it, if any, is not ASCII alphanumeric. Used
/// by both image-reference scans below so neither ever matches inside an
/// unrelated word such as `trust`.
fn starts_a_word(line: &str, start: usize) -> bool {
    start == 0 || !line.as_bytes()[start - 1].is_ascii_alphanumeric()
}

/// One line's share of `reproducibility_workflow_pin_findings`: both image-
/// reference scans, combined so the caller gets one site count covering
/// each form the file could name the `rust` image by.
fn check_image_references_on_line(number: usize, line: &str, errors: &mut Vec<String>) -> usize {
    check_image_digest_occurrences(number, line, errors)
        + check_image_tag_occurrences(number, line, errors)
}

/// Every digest-pinned reference to the `rust` image (`rust@sha256:<hex>`,
/// whatever registry prefix precedes it) is extracted whole -- the anchor
/// plus the maximal run of lowercase hex that follows -- and compared for
/// exact equality against `REPRODUCIBILITY_WORKFLOW_IMAGE`, never a prefix
/// or substring match.
fn check_image_digest_occurrences(number: usize, line: &str, errors: &mut Vec<String>) -> usize {
    const ANCHOR: &str = "rust@sha256:";
    let mut sites = 0usize;
    let mut start = 0usize;
    while let Some(found) = line[start..].find(ANCHOR) {
        let anchor_start = start + found;
        if !starts_a_word(line, anchor_start) {
            start = anchor_start + ANCHOR.len();
            continue;
        }
        let digest_start = anchor_start + ANCHOR.len();
        let digest_end = line[digest_start..]
            .find(|c: char| !matches!(c, '0'..='9' | 'a'..='f'))
            .map(|offset| digest_start + offset)
            .unwrap_or(line.len());
        let reference = &line[anchor_start..digest_end];
        sites += 1;
        if reference != REPRODUCIBILITY_WORKFLOW_IMAGE {
            errors.push(format!(
                "REPRODUCIBILITY WORKFLOW: {REPRODUCIBILITY_WORKFLOW_PATH}:{} names image \
                 `{reference}`, not the recorded `{REPRODUCIBILITY_WORKFLOW_IMAGE}`: {}",
                number + 1,
                line.trim()
            ));
        }
        start = digest_end;
    }
    sites
}

/// Every tag-form reference to the `rust` image (`rust:<tag>`) is its own
/// finding, regardless of whether a correct digest-form reference also
/// exists elsewhere on the file -- a tag is the form that looks pinned and
/// silently is not (RFC 070 §0.1 Amendment 1), so its mere presence is the
/// defect, not a value to compare.
fn check_image_tag_occurrences(number: usize, line: &str, errors: &mut Vec<String>) -> usize {
    const ANCHOR: &str = "rust:";
    let mut sites = 0usize;
    let mut start = 0usize;
    while let Some(found) = line[start..].find(ANCHOR) {
        let anchor_start = start + found;
        if !starts_a_word(line, anchor_start) {
            start = anchor_start + ANCHOR.len();
            continue;
        }
        let tag_start = anchor_start + ANCHOR.len();
        let tag_end = line[tag_start..]
            .find(char::is_whitespace)
            .map(|offset| tag_start + offset)
            .unwrap_or(line.len());
        let reference = &line[anchor_start..tag_end];
        sites += 1;
        errors.push(format!(
            "REPRODUCIBILITY WORKFLOW: {REPRODUCIBILITY_WORKFLOW_PATH}:{} names the tag-form \
             image reference `{reference}`, which looks pinned and is not -- use a digest \
             (`{REPRODUCIBILITY_WORKFLOW_IMAGE}`): {}",
            number + 1,
            line.trim()
        ));
        start = tag_end;
    }
    sites
}

/// `ROADMAP.md`'s own path, the file `README.md` sends every reader to as
/// "Roadmap and status".
const ROADMAP_PATH: &str = "ROADMAP.md";

/// RFC 068 S4: `ROADMAP.md`'s `## Current status` answers the forward
/// question **by pointer**, to `rfcs/destination-sequence.md` and
/// `rfcs/deferral-register.md`, rather than restating a forward plan in
/// prose. This asserts the two links are present -- a positive, offline
/// check -- and deliberately does **not** try to detect a heading that
/// promises a future it does not hold: that would require reading intent,
/// which is the shape property G exists to condemn (handoff §4).
fn check_roadmap_points_forward(errors: &mut Vec<String>) {
    let Some(source) = read_required(ROADMAP_PATH, errors) else {
        return;
    };
    errors.extend(roadmap_points_forward_findings(&source));
}

/// The pure half of `check_roadmap_points_forward`, so the two-link
/// assertion is unit-testable against synthetic text without touching
/// `ROADMAP.md` on disk.
fn roadmap_points_forward_findings(source: &str) -> Vec<String> {
    let mut findings = Vec::new();
    for (path, label) in [
        ("rfcs/destination-sequence.md", "the destination sequence"),
        ("rfcs/deferral-register.md", "the deferral register"),
    ] {
        if !source.contains(path) {
            findings.push(format!(
                "DOC: {ROADMAP_PATH} does not link `{path}` ({label}), which `## Current status` \
                 must point forward to rather than restate (RFC 068 S4)"
            ));
        }
    }
    findings
}

/// `rfcs/deferral-register.md`'s own path.
const DEFERRAL_REGISTER_PATH: &str = "rfcs/deferral-register.md";

/// One row of `rfcs/deferral-register.md`: its `#` cell (e.g. `D4`) and its
/// `Confirmed` cell (e.g. `` post-`0.30.1` ``), read generically from the
/// first and last `|`-delimited cells of any table row whose first cell
/// matches `D<digits>` -- the register's six tables (§2, §3, §5, §5.1, §5.2
/// and §5.3) share that shape even though the middle column count differs
/// between them (the residuals table in §5 has no `why deferred` column).
/// The count was `five (§2-§5.1)` until 2026-12-14 and was already stale
/// then: §5.2 was added by architect review 173. A range is what made it
/// stale silently, so the sections are named individually.
#[derive(Debug)]
struct DeferralRow {
    id: String,
    confirmed: String,
}

fn deferral_register_rows(source: &str) -> Vec<DeferralRow> {
    let mut rows = Vec::new();
    for line in source.lines() {
        let trimmed = line.trim();
        if !trimmed.starts_with('|') {
            continue;
        }
        let cells: Vec<&str> = trimmed
            .trim_matches('|')
            .split('|')
            .map(str::trim)
            .collect();
        let Some(first) = cells.first() else {
            continue;
        };
        // Architect review 170 N2: the id cell is normalised (bold markers,
        // backticks, and whitespace stripped) before the `D<digits>` test,
        // so that `**D14**` -- bold, in a file whose other cells already
        // use bold -- is still read as the row `D14` rather than silently
        // dropped from both halves of this check.
        let normalized_id =
            first.trim_matches(|byte: char| "*`".contains(byte) || byte.is_whitespace());
        let is_row_id = normalized_id.len() > 1
            && normalized_id.starts_with('D')
            && normalized_id[1..].bytes().all(|byte| byte.is_ascii_digit());
        if !is_row_id {
            continue;
        }
        let Some(confirmed) = cells.last() else {
            continue;
        };
        rows.push(DeferralRow {
            id: normalized_id.to_owned(),
            confirmed: (*confirmed).to_owned(),
        });
    }
    rows
}

/// Every register-row ID a document names, as a bare token (`D4`) only. RFC
/// 068 Amendment 2 withdrew the range form (`D5-D13`, naming `D5` through
/// `D13` inclusive): one sentence, `Rows D1-D14 are all deferred.`, took
/// this check to zero findings with no row actually read, so a range is no
/// longer accepted at all -- the scope document now names every row
/// individually. Tokens are bounded by non-alphanumeric, non-hyphen
/// characters -- the hyphen stays part of a token's extent, not a
/// separator, specifically so `D1-D14` is read as **one** token that fails
/// `parse_d_id` and names nothing, rather than splitting into the two bare
/// tokens `D1` and `D14` either side of it.
fn scope_document_named_row_ids(source: &str) -> BTreeSet<String> {
    let is_token_byte = |byte: u8| byte.is_ascii_alphanumeric() || byte == b'-';
    let mut named = BTreeSet::new();
    let bytes = source.as_bytes();
    let mut index = 0;
    while index < bytes.len() {
        if !is_token_byte(bytes[index]) {
            index += 1;
            continue;
        }
        let start = index;
        let mut end = start;
        while end < bytes.len() && is_token_byte(bytes[end]) {
            end += 1;
        }
        let token = &source[start..end];
        if parse_d_id(token).is_some() {
            named.insert(token.to_owned());
        }
        index = end;
    }
    named
}

/// `token` is exactly `D` followed by one or more digits -- its numeral, if
/// so.
fn parse_d_id(token: &str) -> Option<u32> {
    let digits = token.strip_prefix('D')?;
    if digits.is_empty() || !digits.bytes().all(|byte| byte.is_ascii_digit()) {
        return None;
    }
    digits.parse().ok()
}

/// RFC 068 S6: the newest scope document under `rfcs/handoffs/post-*-scope/`
/// must name every row of `rfcs/deferral-register.md`, each as its own bare
/// token (`D4`; RFC 068 Amendment 2 withdrew the range form `D5-D13`, since
/// one sentence naming the full `D1-D14` span discharged all fourteen rows
/// with none of them actually read -- architect review 170 N1), and each
/// row's own `Confirmed` cell must equal that document's cycle. This proves
/// *contact*, not reading -- a `sed` could bump every `Confirmed` cell at
/// once -- so the claim is only that a deferral cannot survive a cycle
/// unless both documents are edited for it, by row (RFC 068 §7, as narrowed
/// by Amendment 2). "Newest" is derived from the directory's own version,
/// sorted as a semver triple; a cycle that names its directory differently
/// would silently become invisible to this check, so it **fails closed**
/// when none matches rather than silently walking zero files and passing --
/// the defect RFC 063's implementer hit (RFC 068 §13). Rule 1 of the
/// register (no tracked document defers work by prose alone) is explicitly
/// **not** mechanized here or anywhere: that would need a gate that reads
/// deferral language, which is a phrase blocklist, and property G exists to
/// condemn one.
const HANDOFFS_DIR: &str = "rfcs/handoffs";

/// RFC 068 S6's own derivation: the newest `rfcs/handoffs/<version>-scope/`
/// directory, sorted as a semver triple. Reused unchanged by RFC 075 §4.3
/// (S3's explicit instruction not to write a second one) -- the wording
/// of "no such directory" is left to each caller, which has its own gate
/// name to put in front of it; fails closed rather than walking zero
/// files and passing, the defect RFC 063's implementer hit (RFC 068 §13).
///
/// Renamed from `newest_post_scope_dir` (RFC handoff
/// `0.33.0-scope/followup-handoff-cycle-directory-naming.md` S1): the
/// directory used to read `post-<released-version>-scope`, naming the
/// release that had just shipped while the cycle it scopes develops the
/// *next* version, so every handoff pointed a reader at the wrong number.
/// The naming convention dropped the `post-` prefix and this function's own
/// name, which stated it, had to drop it too. The eight historical
/// `post-*-scope` directories this scan no longer matches are not renamed
/// (out of scope, per that handoff) and are correctly invisible to a scan
/// for the newest *current* one.
fn newest_scope_dir() -> Result<((u32, u32, u32), String), String> {
    let entries = fs::read_dir(HANDOFFS_DIR)
        .map_err(|error| format!("cannot read {HANDOFFS_DIR}: {error}"))?;
    let mut newest: Option<((u32, u32, u32), String)> = None;
    for entry in entries {
        let Ok(entry) = entry else { continue };
        let name = entry.file_name().to_string_lossy().into_owned();
        let Some(version_str) = name.strip_suffix("-scope") else {
            continue;
        };
        let Some(triple) = parse_version_triple(version_str) else {
            continue;
        };
        if newest
            .as_ref()
            .is_none_or(|(existing, _)| triple > *existing)
        {
            newest = Some((triple, name));
        }
    }
    newest.ok_or_else(|| {
        format!(
            "no `{HANDOFFS_DIR}/<version>-scope/` directory matches the version-sorted naming \
             convention; the mechanism has nothing to confirm against (RFC 068 S6 / §13 -- fail \
             closed rather than walk zero files and pass)"
        )
    })
}

fn check_deferral_register_confirmed_this_cycle(errors: &mut Vec<String>) {
    let (dir_triple, dir_name) = match newest_scope_dir() {
        Ok(found) => found,
        Err(reason) => {
            errors.push(format!("DEFERRAL: {reason}"));
            return;
        }
    };
    let dir_version = dir_name
        .strip_suffix("-scope")
        .unwrap_or(&dir_name)
        .to_owned();
    let scope_path = format!("{HANDOFFS_DIR}/{dir_name}/scope-and-decision-points.md");
    // The cycle identifier is the directory's own version, bare -- it used
    // to carry a `post-` prefix (RFC handoff
    // `0.33.0-scope/followup-handoff-cycle-directory-naming.md` S1),
    // which would now read as *after* a version that has not shipped. The
    // directory naming invariant below (strictly greater than the newest
    // released version) is what keeps this string unambiguous without one.
    let cycle = format!("`{dir_version}`");

    // 0.32.0 slice A: the yardstick itself can be stale.
    if let Some(changelog_source) = read_required(CHANGELOG_PATH, errors) {
        errors.extend(stale_scope_directory_finding(
            &scope_path,
            &dir_version,
            dir_triple,
            &changelog_source,
        ));
    }

    let Some(scope_source) = read_required(&scope_path, errors) else {
        return;
    };
    let Some(register_source) = read_required(DEFERRAL_REGISTER_PATH, errors) else {
        return;
    };
    let named = scope_document_named_row_ids(&scope_source);
    let rows = deferral_register_rows(&register_source);
    errors.extend(deferral_rows_confirmed_for_cycle(
        &named,
        &rows,
        &cycle,
        &scope_path,
    ));
}

/// Every bold span (`**...**`) in `text`, in order.
fn bold_spans(text: &str) -> Vec<&str> {
    text.split("**").skip(1).step_by(2).collect()
}

const CUT_TRIGGER_CLOCK_WORDS: &[&str] = &[
    "daily", "weekly", "monthly", "every", "schedule", "calendar", "interval",
];

/// A sliding scan for `YYYY-MM-DD`-shaped text, byte-only so it never
/// risks slicing a `str` off a UTF-8 character boundary the way indexing
/// `release_gate::is_calendar_date_shaped`'s exact-length input across an
/// arbitrary window would.
fn contains_calendar_date(text: &str) -> bool {
    let bytes = text.as_bytes();
    bytes.len() >= 10
        && (0..=bytes.len() - 10).any(|start| {
            let window = &bytes[start..start + 10];
            window[..4].iter().all(u8::is_ascii_digit)
                && window[4] == b'-'
                && window[5..7].iter().all(u8::is_ascii_digit)
                && window[7] == b'-'
                && window[8..10].iter().all(u8::is_ascii_digit)
        })
}

/// RFC 075 §4.3.1: the literal marker a scope document's cut trigger must
/// begin with -- a declaration, not a subject. The predicate this replaced
/// accepted any bold span merely naming "trigger", so a section label
/// (`"What changed about this project's trigger discipline."`) and a claim
/// *about* the trigger (`"T3 is the first trigger this project cannot
/// forget"`) both satisfied it while the live trigger's own sentence, which
/// never uses the word, satisfied it not at all. Matching this literal
/// marker instead means prose *about* triggers cannot pass by accident.
const CUT_TRIGGER_MARKER: &str = "Cut trigger";

/// Whether a bold span, trimmed of leading whitespace (RFC 075 handoff §4
/// judgement call: the architect's assumption, pinned here rather than left
/// implicit), begins with `CUT_TRIGGER_MARKER` followed by a word boundary --
/// so `"Cut triggers"` (plural) and `"Cut triggering"` (participle) do not
/// qualify. Judgement call, the architect's own lean taken: a span nobody
/// intends as the marker should not pass it by the accident of a plural,
/// and the check costs one `char` lookup, the same idiom `phase_references`
/// above already uses.
fn is_cut_trigger_marker_span(span: &str) -> bool {
    let Some(rest) = span.trim_start().strip_prefix(CUT_TRIGGER_MARKER) else {
        return false;
    };
    rest.chars().next().is_none_or(|c| !c.is_alphanumeric())
}

/// §4.3's retained filters -- unchanged from the retired predicate, and
/// correct, per the handoff -- now applied to a *marked* span rather than to
/// any span merely naming the topic.
fn cut_trigger_span_is_a_real_condition(span: &str) -> bool {
    let lower = span.to_lowercase();
    if lower.contains("no cut trigger") || lower.contains("no trigger") {
        return false;
    }
    if CUT_TRIGGER_CLOCK_WORDS
        .iter()
        .any(|word| lower.contains(word))
    {
        return false;
    }
    !contains_calendar_date(&lower)
}

/// RFC 075 §4.3.1: exactly one bold span in `text` must carry
/// `CUT_TRIGGER_MARKER`, and that span must pass the retained filters.
/// `None` means the document states exactly one real cut trigger; `Some`
/// names which of the three failure shapes applied -- none declared, more
/// than one declared, or the one declared is not a condition -- rather
/// than the single, case-blind message the retired predicate reported
/// regardless of which was true.
fn cut_trigger_finding(text: &str) -> Option<String> {
    let marked: Vec<&str> = bold_spans(text)
        .into_iter()
        .filter(|span| is_cut_trigger_marker_span(span))
        .collect();
    match marked.as_slice() {
        [] => Some("declares no cut trigger -- no bold span begins with `Cut trigger`".to_owned()),
        [only] => (!cut_trigger_span_is_a_real_condition(only)).then(|| {
            format!(
                "declares a cut trigger that is not a condition -- negated, a date or an \
                 interval is not an acceptable value: {only:?}"
            )
        }),
        many => Some(format!(
            "declares {} cut triggers, not exactly one",
            many.len()
        )),
    }
}

/// RFC 075 §4.3/§4.3.1: while an unreleased `CHANGELOG.md` entry exists, the
/// newest scope document must state a cut trigger. The two consecutive
/// scope documents this cycle fixed are the failure: the second repeated
/// the hole the first had already named in writing. Runs only while there
/// is something unreleased to accumulate against -- a cycle that has
/// already cut has nothing this check is for.
fn check_cut_trigger(errors: &mut Vec<String>) {
    let Some(changelog) = read_required(CHANGELOG_PATH, errors) else {
        return;
    };
    if !changelog_unreleased_entry(&changelog).contains("## [") {
        return;
    }
    let (_, dir_name) = match newest_scope_dir() {
        Ok(found) => found,
        Err(reason) => {
            errors.push(format!("CUT TRIGGER: {reason}"));
            return;
        }
    };
    let scope_path = format!("{HANDOFFS_DIR}/{dir_name}/scope-and-decision-points.md");
    let Some(scope_source) = read_required(&scope_path, errors) else {
        return;
    };
    if let Some(reason) = cut_trigger_finding(&scope_source) {
        errors.push(format!(
            "CUT TRIGGER: {scope_path} {reason}, while an unreleased entry exists in \
             {CHANGELOG_PATH} (RFC 075 §4.3.1)"
        ));
    }
}

/// Slice A's own comparison, pulled out from the directory scan for the
/// same reason `deferral_rows_confirmed_for_cycle` below was: the three
/// cases (older, equal, newer) must be pinned against a synthetic
/// changelog without touching the filesystem. `dir_triple` is the newest
/// `<version>-scope` directory's own version; `None` when `changelog` names
/// no released version at all, which is not this function's finding to
/// raise (an empty `CHANGELOG.md` is a different gate's problem).
///
/// The comparison is `<=`, not `<` (RFC handoff
/// `0.33.0-scope/followup-handoff-cycle-directory-naming.md` S1): the
/// directory now names the version *being developed*, which must be
/// strictly greater than the newest released version the same way
/// `release_gate::validate_intended_binding` already requires a release
/// candidate's own tag to advance past the last one -- so a directory merely
/// equal to the newest release is just as stale as one older. (The
/// handoff's own justification cited `check_apex_currency` for this
/// comparison; that function checks the apex blocks agree with each other
/// and with the workspace version, not against `CHANGELOG.md`'s newest
/// released version, so the citation above points at the real precedent
/// instead.)
fn stale_scope_directory_finding(
    scope_path: &str,
    dir_version: &str,
    dir_triple: (u32, u32, u32),
    changelog: &str,
) -> Option<String> {
    let (released_triple, released_version) = newest_released_version(changelog)?;
    if dir_triple <= released_triple {
        Some(format!(
            "DEFERRAL: {scope_path} names `{dir_version}`, which must be strictly greater than \
             the newest released version `{released_version}` in {CHANGELOG_PATH} -- the \
             deferral register's `Confirmed` column attests to a cycle that is not the current \
             one"
        ))
    } else {
        None
    }
}

/// The comparison half of `check_deferral_register_confirmed_this_cycle`,
/// pulled out from the directory scan so it can be unit-tested against
/// synthetic rows without touching the filesystem. **Both branches are
/// independent and must be checked separately** (architect review 170
/// N1 / RFC 068 §9 proof 10's own precedent, RFC 064 A1.2): a row named but
/// `Confirmed` for the wrong cycle, and a row not named at all, are two
/// different defects, and a test that only ever exercises one could not
/// tell a mechanism that checks both from one that checks only one.
fn deferral_rows_confirmed_for_cycle(
    named: &BTreeSet<String>,
    rows: &[DeferralRow],
    cycle: &str,
    scope_path: &str,
) -> Vec<String> {
    let mut errors = Vec::new();
    for row in rows {
        if !named.contains(&row.id) {
            errors.push(format!(
                "DEFERRAL: {scope_path} does not name row `{}` of {DEFERRAL_REGISTER_PATH} \
                 (RFC 068 S6)",
                row.id
            ));
        }
        if row.confirmed != cycle {
            errors.push(format!(
                "DEFERRAL: {DEFERRAL_REGISTER_PATH} row `{}` is confirmed `{}`, not `{cycle}`, \
                 the newest scope document's own cycle (RFC 068 S6)",
                row.id, row.confirmed
            ));
        }
    }
    errors
}

// ---------------------------------------------------------------------------
// Handoff `0.33.0-scope/followup-handoff-register-closure-checks.md` S1: a
// gate that re-runs twelve of the register's fourteen closure checks, so a
// `Confirmed` cell ticked without the command having run is no longer
// indistinguishable from one earned by running it (`rfcs/deferral-register.md`
// §1.1). `D7` is excluded because its closure check is already an enforced
// gate row (`cargo xtask published-metadata`); `D13` is excluded on cost,
// since its figure is `review-evidence`'s own near-miss count and
// re-deriving it here would duplicate that scanner.
//
// No RFC covers this on the owner's authorization: the design is fixed by
// documents already under change control (rule 3's "the command whose
// result decides", and each row's own stated command and value), so this
// is mechanization rather than a design question.
// ---------------------------------------------------------------------------

/// Counts matching **lines**, mirroring `grep -c PATTERN FILE` -- a line
/// count, not an occurrence count, which is a different number whenever a
/// pattern can repeat on one line. Shared by the five rows (`D9`, `D10`,
/// `D14`, `D15`, `D16`) whose own closure check is exactly that shell
/// command over one file.
fn count_matching_lines(content: &str, needle: &str) -> usize {
    content.lines().filter(|line| line.contains(needle)).count()
}

/// `D1`/`D2`'s own closure check: `grep -A 2 '^## Phase <roman> —'
/// rfcs/destination-sequence.md | grep -c 'deferred'` -- the heading line
/// plus the next two, filtered for a line containing `deferred`. The em
/// dash in `heading_prefix` is load-bearing and is the row's own
/// measurement: an unanchored `"## Phase V"` also matches `"## Phase VI"`.
fn count_deferred_within_phase_heading(content: &str, heading_prefix: &str) -> usize {
    let lines: Vec<&str> = content.lines().collect();
    let Some(start) = lines
        .iter()
        .position(|line| line.starts_with(heading_prefix))
    else {
        return 0;
    };
    let end = (start + 3).min(lines.len());
    lines[start..end]
        .iter()
        .filter(|line| line.contains("deferred"))
        .count()
}

/// `D5`'s own closure check: `grep -o 'loeres::[A-Za-z]*' docs/src/cli.md |
/// wc -l` -- every occurrence of the literal `loeres::`, not every line
/// that contains one (the row's own stated trap: the four names this
/// counts sit on three lines, so a line-based count returns `3` and would
/// open the row falsely). `[A-Za-z]*` can match zero letters, but `::`
/// never recurs inside a run of letters, so `-o`'s match count and a bare
/// count of `loeres::` occurrences agree.
fn count_loeres_prefixed_tokens(content: &str) -> usize {
    content.match_indices("loeres::").count()
}

/// `D6`'s own closure check reads `DOOR_EXIT_TRAITS`' definition in
/// `crates/loeres-cli/src/contract.rs` (`grep -A 5 'pub const
/// DOOR_EXIT_TRAITS' … | grep -c '^    "'`) rather than an importer, which
/// is the exact correction its own row records having needed once already.
/// This module already imports `loeres_cli::contract::DOOR_EXIT_TRAITS`
/// (used elsewhere for the door contract check), so reading
/// `DOOR_EXIT_TRAITS.len()` directly *is* reading the definition -- more
/// faithfully than re-parsing the source text, and with no risk of
/// repeating the importer-vs-definition class of bug by accident in a
/// hand-rolled scanner. Stated as a judgement call in the review request
/// rather than assumed silently.
fn count_door_exit_traits_members() -> usize {
    DOOR_EXIT_TRAITS.len()
}

/// `D12`'s own closure check: `awk '!/^\|/ && length($0)>100' CHANGELOG.md |
/// wc -l` -- non-table lines over 100 **characters**, not bytes. `awk` on
/// the host this was measured on is locale-aware; counting bytes instead
/// returns `64` on the real file because it is full of multi-byte em
/// dashes, which is the row's own named trap and this cycle's second
/// instance of a false figure from that exact confusion.
fn count_non_table_lines_over_100_chars(content: &str) -> usize {
    content
        .lines()
        .filter(|line| !line.starts_with('|') && line.chars().count() > 100)
        .count()
}

/// `D8`'s own closure check counts `#[test]` **lines**, mirroring `grep -c
/// '#\[test\]'` applied to each file `find … -name '*.rs'` returns (today,
/// exactly one file, so the aggregate and the single-file count coincide).
fn count_test_attribute_lines(content: &str) -> usize {
    content
        .lines()
        .filter(|line| line.contains("#[test]"))
        .count()
}

/// Every regular file under `root`, recursively -- `D3`'s own closure
/// check is `find conformance -type f | wc -l`, which this mirrors for any
/// root rather than hard-coding `conformance/`, so `D8`'s directory walk
/// (`device-size-reference`) can share it.
fn list_files_recursive(root: &Path) -> std::io::Result<Vec<PathBuf>> {
    let mut found = Vec::new();
    for entry in fs::read_dir(root)? {
        let entry = entry?;
        let path = entry.path();
        if path.is_dir() {
            found.extend(list_files_recursive(&path)?);
        } else {
            found.push(path);
        }
    }
    Ok(found)
}

const RELEASE_GATE_PACKAGE_PATH: &str = "xtask/src/checks/release_gate/package.rs";
const DOC_BUILD_SOURCE_PATH: &str = "xtask/src/checks/doc_build.rs";
const CONFORMANCE_CORPUS_DIR: &str = "conformance";
const DEVICE_SIZE_REFERENCE_DIR: &str = "device-size-reference";

fn measure_deferral_closure(id: &str) -> Result<usize, String> {
    let read = |path: &str| {
        fs::read_to_string(path).map_err(|error| format!("cannot read {path}: {error}"))
    };
    match id {
        "D1" => Ok(count_deferred_within_phase_heading(
            &read(DESTINATION_SEQUENCE_PATH)?,
            "## Phase V —",
        )),
        "D2" => Ok(count_deferred_within_phase_heading(
            &read(DESTINATION_SEQUENCE_PATH)?,
            "## Phase VI —",
        )),
        "D3" => list_files_recursive(Path::new(CONFORMANCE_CORPUS_DIR))
            .map(|files| files.len())
            .map_err(|error| format!("cannot read {CONFORMANCE_CORPUS_DIR}: {error}")),
        "D5" => Ok(count_loeres_prefixed_tokens(&read(DOOR_CHAPTER_PATH)?)),
        "D6" => Ok(count_door_exit_traits_members()),
        "D8" => {
            let files = list_files_recursive(Path::new(DEVICE_SIZE_REFERENCE_DIR))
                .map_err(|error| format!("cannot read {DEVICE_SIZE_REFERENCE_DIR}: {error}"))?;
            let mut total = 0;
            for path in files {
                if path.extension().and_then(|ext| ext.to_str()) == Some("rs") {
                    let content = fs::read_to_string(&path)
                        .map_err(|error| format!("cannot read {}: {error}", path.display()))?;
                    total += count_test_attribute_lines(&content);
                }
            }
            Ok(total)
        }
        "D9" => Ok(count_matching_lines(
            &read(RELEASE_GATE_PACKAGE_PATH)?,
            "release-evidence/{}-v{}",
        )),
        "D10" => Ok(count_matching_lines(
            &read(RELEASE_GATE_PACKAGE_PATH)?,
            "not performed or authorized",
        )),
        "D12" => Ok(count_non_table_lines_over_100_chars(&read(CHANGELOG_PATH)?)),
        "D14" => Ok(count_matching_lines(&read(CHANGELOG_PATH)?, "yanked in")),
        "D15" => Ok(count_matching_lines(
            &read(DOC_BUILD_SOURCE_PATH)?,
            "CARGO_TERM_COLOR",
        )),
        "D16" => Ok(count_matching_lines(
            &read(DOOR_CHAPTER_PATH)?,
            "no machine-readable output",
        )),
        other => Err(format!(
            "no closure-check measurement is defined for `{other}`"
        )),
    }
}

/// The twelve rows in scope (handoff §2) and the value each one's own
/// cell states today. **Deliberately literal, not read from the register
/// at runtime**: §7's judgement call was whether to additionally assert
/// that the row's own prose *contains* this number as a token, and that
/// partial tie is left out here -- seven of the twelve values are `0` or
/// `1`, and a token that short is close to certain to appear somewhere in
/// a multi-hundred-word row for reasons unrelated to this check (an id, a
/// section number, a date), so the tie would read as coverage for those
/// seven rows that it does not actually have, which is the defect class
/// this cycle has been spent on. Left out; say if that argument does not
/// persuade.
const DEFERRAL_CLOSURE_CHECKS: &[(&str, usize)] = &[
    ("D1", 1),
    ("D2", 1),
    ("D3", 68),
    ("D5", 4),
    ("D6", 4),
    ("D8", 0),
    ("D9", 1),
    ("D10", 1),
    ("D12", 19),
    ("D14", 0),
    ("D15", 0),
    ("D16", 0),
];

/// Re-runs each of `DEFERRAL_CLOSURE_CHECKS`' own closure check and
/// compares it against the value its cell states, naming the row, the
/// stated value and the measured value in that order (handoff §5) so a
/// reader can see which moved. Silent on a clean tree -- a check that is
/// silently skipped looks identical to one that passes, so its having run
/// is stated in the review request rather than left to be inferred from a
/// gate with nothing to say.
fn check_deferral_register_closure_checks(errors: &mut Vec<String>) {
    for &(id, expected) in DEFERRAL_CLOSURE_CHECKS {
        match measure_deferral_closure(id) {
            Ok(measured) if measured == expected => {}
            Ok(measured) => errors.push(format!(
                "DEFERRAL CLOSURE: {DEFERRAL_REGISTER_PATH} row `{id}` states `{expected}`, \
                 measured `{measured}` -- re-run that row's own closure check and correct \
                 whichever is wrong"
            )),
            Err(reason) => errors.push(format!("DEFERRAL CLOSURE: row `{id}`: {reason}")),
        }
    }
}

// ---------------------------------------------------------------------------
// RFC 064 I6 item 3: the book's door chapter, asserted against the code.
// ---------------------------------------------------------------------------

const DOOR_CHAPTER_PATH: &str = "docs/src/cli.md";
const DOOR_CARGO_TOML_PATH: &str = "crates/loeres-cli/Cargo.toml";
const DOOR_README_PATH: &str = "crates/loeres-cli/README.md";
/// Pre-cut corrections handoff P2: the front page is a third source the
/// install line and binary name must hold, since a stranger reads it before
/// either of the other two.
const DOOR_ROOT_README_PATH: &str = "README.md";
/// RFC 066 S2: the fixture pair `crates/loeres-cli/tests/door_chapter.rs` runs
/// the real binary against, inside the package. The problem file is also what
/// `--help` prints, so it lives under `src/`. The chapter's own `## 2` and
/// `## 3` fences must byte-equal these (`door_fixture_findings`) -- that,
/// together with the in-package test's `binary == fixture`, gives
/// `chapter == binary` without a second implementation of either.
const DOOR_PROBLEM_FIXTURE_PATH: &str = "crates/loeres-cli/src/cli/example-problem.toml";
const DOOR_EXPECTED_STDOUT_FIXTURE_PATH: &str = "crates/loeres-cli/tests/door/expected-stdout.txt";

/// RFC 067 Amendment 1 A1.1: the reader's convenience command's own chapter.
const VERIFICATION_CHAPTER_PATH: &str = "docs/src/verification.md";
const DEVELOPMENT_PATH: &str = "docs/src/development.md";

/// Every `SolverError` variant, for `door_exit_status_findings`'s split
/// count. Duplicated from `crates/loeres/src/error/tests.rs`'s own
/// `all_errors()` rather than imported: that function is test-only and
/// private to `loeres`, and this file already keeps its own literal problem
/// corpora elsewhere (RFC 058's precedent for a bounded, hand-verified list).
const UNNAMED: InputFault = InputFault::new(Input::Unspecified, Fault::Rejected);

const ALL_SOLVER_ERRORS: [SolverError; 13] = [
    SolverError::DimensionMismatch {
        input: Input::Unspecified,
        extent: Extent::Length,
        expected: 0,
        actual: 0,
    },
    SolverError::InvalidDimension(UNNAMED),
    SolverError::InvalidInput(UNNAMED),
    SolverError::NonFiniteInput(UNNAMED),
    SolverError::UnsupportedProblemStructure,
    SolverError::SingularMatrix,
    SolverError::IllConditioned,
    SolverError::NumericalDomain,
    SolverError::Overflow,
    SolverError::WorkspaceTooSmall,
    SolverError::Cancelled,
    SolverError::BackendUnavailable,
    SolverError::InternalInvariantViolation,
];

fn check_door_contract(errors: &mut Vec<String>) {
    let Some(chapter) = read_required(DOOR_CHAPTER_PATH, errors) else {
        return;
    };
    let Some(manifest) = read_required(DOOR_CARGO_TOML_PATH, errors) else {
        return;
    };
    let Some(readme) = read_required(DOOR_README_PATH, errors) else {
        return;
    };
    let Some(root_readme) = read_required(DOOR_ROOT_README_PATH, errors) else {
        return;
    };
    errors.extend(door_install_findings(
        &chapter,
        &readme,
        &root_readme,
        &manifest,
    ));
    errors.extend(door_config_defaults_findings(&chapter));
    errors.extend(door_exit_status_findings(&chapter));
    errors.extend(door_fixture_findings(&chapter));
    errors.extend(door_problem_statement_findings(&chapter));
    errors.extend(door_section_7_trait_findings(&chapter));
    errors.extend(door_machine_readable_promise_findings(&chapter));
    let precondition_refusal_findings = door_precondition_refusal_findings(&chapter);
    if precondition_refusal_findings.is_empty() {
        eprintln!(
            "  {DOOR_CHAPTER_PATH}: {} precondition-refusal detail string(s) agree with \
             loeres_cli::contract verbatim",
            PRECONDITION_REFUSAL_DETAILS.len()
        );
    }
    errors.extend(precondition_refusal_findings);
    let config_range_findings = door_config_ranges_findings(&chapter);
    if config_range_findings.is_empty() {
        eprintln!(
            "  {DOOR_CHAPTER_PATH}: {} [config] admissible range(s) stated, not only a default",
            CONFIG_RANGE_FRAGMENTS.len()
        );
    }
    errors.extend(config_range_findings);
}

/// RFC 071 §3 / RFC 072 §3 assertion 1: every door detail string re-exported
/// from `loeres_cli::contract` must appear in the chapter verbatim, read
/// from the constant rather than compared against a resemblance of it --
/// the same precedent `check_identity_reader_commands_documented` (RFC 068
/// S1) establishes. RFC 072 `## 0.2` defect 2: `ALL_ZERO_OBJECTIVE_DETAIL`
/// held none before this slice, even though it is one of the three strings
/// a user could already be shown -- this loop now covers every one of them,
/// not two of three. Nineteen entries now: seventeen already here, plus
/// `## 0.5 Amendment 4`'s `NUMERICAL_DOMAIN_DETAIL` -- the fifth class
/// review 184 found missing from the enumeration this very list is part of --
/// and RFC 079 §3.8's `UNEXPLAINED_ERROR_DETAIL`.
const PRECONDITION_REFUSAL_DETAILS: &[(&str, &str)] = &[
    ("ASYMMETRIC_QUADRATIC_DETAIL", ASYMMETRIC_QUADRATIC_DETAIL),
    (
        "NOT_POSITIVE_SEMIDEFINITE_DETAIL",
        NOT_POSITIVE_SEMIDEFINITE_DETAIL,
    ),
    ("ALL_ZERO_OBJECTIVE_DETAIL", ALL_ZERO_OBJECTIVE_DETAIL),
    ("CROSSED_BOUNDS_DETAIL", CROSSED_BOUNDS_DETAIL),
    ("ZERO_MAX_ITERATIONS_DETAIL", ZERO_MAX_ITERATIONS_DETAIL),
    (
        "ZERO_PROJECTION_MAX_SWEEPS_DETAIL",
        ZERO_PROJECTION_MAX_SWEEPS_DETAIL,
    ),
    (
        "NON_POSITIVE_TOLERANCE_DETAIL",
        NON_POSITIVE_TOLERANCE_DETAIL,
    ),
    (
        "NON_POSITIVE_PROJECTION_TOLERANCE_DETAIL",
        NON_POSITIVE_PROJECTION_TOLERANCE_DETAIL,
    ),
    (
        "NON_POSITIVE_STEP_SCALE_DETAIL",
        NON_POSITIVE_STEP_SCALE_DETAIL,
    ),
    ("DIVERGENT_STEP_SCALE_DETAIL", DIVERGENT_STEP_SCALE_DETAIL),
    ("ZERO_CONSTRAINT_ROW_DETAIL", ZERO_CONSTRAINT_ROW_DETAIL),
    ("NON_FINITE_ENTRY_DETAIL", NON_FINITE_ENTRY_DETAIL),
    (
        "SUGAR_DERIVATION_OVERFLOW_DETAIL",
        SUGAR_DERIVATION_OVERFLOW_DETAIL,
    ),
    ("ZERO_VARIABLES_DETAIL", ZERO_VARIABLES_DETAIL),
    (
        "DERIVED_CURVATURE_OVERFLOW_DETAIL",
        DERIVED_CURVATURE_OVERFLOW_DETAIL,
    ),
    ("DERIVED_STEP_OVERFLOW_DETAIL", DERIVED_STEP_OVERFLOW_DETAIL),
    (
        "DERIVED_CONSTRAINT_ROW_OVERFLOW_DETAIL",
        DERIVED_CONSTRAINT_ROW_OVERFLOW_DETAIL,
    ),
    (
        "DERIVED_CONSTRAINT_ROW_UNDERFLOW_DETAIL",
        DERIVED_CONSTRAINT_ROW_UNDERFLOW_DETAIL,
    ),
    ("NUMERICAL_DOMAIN_DETAIL", NUMERICAL_DOMAIN_DETAIL),
    ("UNEXPLAINED_ERROR_DETAIL", UNEXPLAINED_ERROR_DETAIL),
];

/// Whitespace-normalized (`normalize_whitespace`), not a per-line
/// `contains`, because each detail is one long sentence and this chapter's
/// prose wraps at a column width that need not fall on the same boundary as
/// the Rust string literal's own backslash-continuations.
fn door_precondition_refusal_findings(chapter: &str) -> Vec<String> {
    let normalized_chapter = normalize_whitespace(chapter);
    let mut findings = Vec::new();
    for (name, detail) in PRECONDITION_REFUSAL_DETAILS {
        if !normalized_chapter.contains(&normalize_whitespace(detail)) {
            findings.push(format!(
                "DOOR PRECONDITION REFUSAL: {DOOR_CHAPTER_PATH} does not contain \
                 `loeres_cli::contract::{name}` verbatim: {detail:?}"
            ));
        }
    }
    findings
}

/// RFC 072 §3 assertion 2 / corrections handoff §3-4: §4's `[config]` table
/// states a default for all five keys, but a default is not a range --
/// this asserts the chapter also states each key's admissible range, in
/// the chapter's own words rather than a reconstruction of them (there is
/// no `RANGE` constant to read; the range is a mathematical fact about the
/// kernel, stated directly in both places, same as `door_exit_status_
/// findings`'s meaning fragments). The **Class** column RFC 072 §3 does
/// not ask for is intentionally not asserted here either.
///
/// Review 182 nit 2: this asserts **presence, not truth**. It compares the
/// chapter against literals `xtask` itself defines, so it detects the
/// chapter drifting from `xtask`'s five fragments and cannot detect either
/// of them being wrong together -- which is exactly how review 182's N1
/// passed a green gate: the paragraph and this function agreed with each
/// other while both disagreed with the kernel. A clean result here is
/// evidence the two texts match, not a verdict on the claim.
fn door_config_ranges_findings(chapter: &str) -> Vec<String> {
    let normalized_chapter = normalize_whitespace(chapter);
    let mut findings = Vec::new();
    for (key, range) in CONFIG_RANGE_FRAGMENTS {
        if !normalized_chapter.contains(&normalize_whitespace(range)) {
            findings.push(format!(
                "DOOR CONFIG RANGE: {DOOR_CHAPTER_PATH} does not state `{key}`'s admissible \
                 range: {range:?}"
            ));
        }
    }
    findings
}

/// RFC 072 `## 0.3 Amendment 2` / corrections handoff §3: all five
/// `[config]` keys that carry an enforced range, restated from the kernel's
/// own sites rather than from the original three-key paragraph review 182
/// found false. `step_scale`'s fragment states both halves of its range --
/// positive, and small enough for `quadratic`'s curvature -- because
/// stating only the first is the necessary-condition-as-range defect
/// review 182's N1 found.
const CONFIG_RANGE_FRAGMENTS: &[(&str, &str)] = &[
    ("max_iterations", "`max_iterations` must be at least `1`"),
    (
        "projection_max_sweeps",
        "`projection_max_sweeps` must be at least `1`",
    ),
    ("tolerance", "`tolerance` must be greater than `0`"),
    (
        "projection_tolerance",
        "`projection_tolerance` must be greater than `0`",
    ),
    (
        "step_scale",
        "`step_scale`, when given in `[config]`, must be greater than `0` and small enough \
         that `step_scale` times `quadratic`'s largest diagonal entry stays under `2`",
    ),
];

/// The lines strictly between the line matching `heading` exactly (ignoring
/// trailing whitespace) and the chapter's next `## ` heading, or the
/// chapter's end -- the same convention
/// `crates/loeres-cli/tests/door_chapter.rs`'s own `section_after` uses, so
/// the two independent extractions agree on what a "section" is. `None`
/// rather than a panic: this is a finding-producing gate, not a test.
fn door_chapter_section<'a>(lines: &'a [&'a str], heading: &str) -> Option<&'a [&'a str]> {
    let start = lines.iter().position(|line| line.trim_end() == heading)?;
    let end = lines[start + 1..]
        .iter()
        .position(|line| line.starts_with("## "))
        .map(|offset| start + 1 + offset)
        .unwrap_or(lines.len());
    Some(&lines[start + 1..end])
}

/// The content of the ```` ```{lang} ```` fence that opens somewhere under
/// `heading`, joined with `\n` and without a trailing newline -- again the
/// same convention the in-package test's own `fenced_block_after` uses.
fn door_chapter_fenced_block(lines: &[&str], heading: &str, lang: &str) -> Option<String> {
    let section = door_chapter_section(lines, heading)?;
    let open_marker = format!("```{lang}");
    let open = section
        .iter()
        .position(|line| line.trim_end() == open_marker)?;
    let close_offset = section[open + 1..]
        .iter()
        .position(|line| line.trim_end() == "```")?;
    let content = &section[open + 1..open + 1 + close_offset];
    if content.is_empty() {
        return None;
    }
    Some(content.join("\n"))
}

/// RFC 066 §3.2: `chapter == fixture`, byte for byte, in both fences. The
/// in-package test asserts `binary == fixture`; together the two give
/// `chapter == binary`, the claim RFC 065 S1 asserted directly in one test
/// that could not run from the published `.crate`.
fn door_fixture_findings(chapter: &str) -> Vec<String> {
    let lines: Vec<&str> = chapter.lines().collect();
    let mut findings = Vec::new();

    match door_chapter_fenced_block(&lines, "## 2. Write a problem file", "toml") {
        Some(input) => match fs::read_to_string(DOOR_PROBLEM_FIXTURE_PATH) {
            Ok(fixture) if fixture == input => {}
            Ok(_) => findings.push(format!(
                "DOOR FIXTURE: {DOOR_CHAPTER_PATH}'s `## 2` `toml` fence does not byte-equal \
                 {DOOR_PROBLEM_FIXTURE_PATH}"
            )),
            Err(error) => findings.push(format!(
                "DOOR FIXTURE: cannot read {DOOR_PROBLEM_FIXTURE_PATH}: {error}"
            )),
        },
        None => findings.push(format!(
            "DOOR FIXTURE: {DOOR_CHAPTER_PATH} has no `toml` fence under `## 2. Write a \
             problem file`"
        )),
    }

    match door_chapter_fenced_block(&lines, "## 3. Solve it", "text") {
        Some(expected) => {
            let expected_with_newline = format!("{expected}\n");
            match fs::read_to_string(DOOR_EXPECTED_STDOUT_FIXTURE_PATH) {
                Ok(fixture) if fixture == expected_with_newline => {}
                Ok(_) => findings.push(format!(
                    "DOOR FIXTURE: {DOOR_CHAPTER_PATH}'s `## 3` `text` fence does not byte-equal \
                     {DOOR_EXPECTED_STDOUT_FIXTURE_PATH}"
                )),
                Err(error) => findings.push(format!(
                    "DOOR FIXTURE: cannot read {DOOR_EXPECTED_STDOUT_FIXTURE_PATH}: {error}"
                )),
            }
        }
        None => findings.push(format!(
            "DOOR FIXTURE: {DOOR_CHAPTER_PATH} has no `text` fence under `## 3. Solve it`"
        )),
    }

    findings
}

/// Every distinct identifier written as `loeres::Identifier` somewhere in
/// `text` -- the same scan `crates/loeres-cli/tests/door_chapter.rs`'s own
/// `loeres_identifiers_named_in` uses.
fn loeres_identifiers_named_in(text: &str) -> BTreeSet<String> {
    let marker = "loeres::";
    let mut found = BTreeSet::new();
    let mut rest = text;
    while let Some(start) = rest.find(marker) {
        let after = &rest[start + marker.len()..];
        let end = after
            .find(|c: char| !(c.is_ascii_alphanumeric() || c == '_'))
            .unwrap_or(after.len());
        let identifier = &after[..end];
        if !identifier.is_empty() {
            found.insert(identifier.to_owned());
        }
        rest = &after[end..];
    }
    found
}

/// RFC 066 §3.3: §7 must name exactly `DOOR_EXIT_TRAITS`, in both
/// directions -- moved here from `tests/door_chapter.rs` because a crate's
/// `tests/` is not importable from `xtask`. The compiler direction (the
/// `where`-bound function) stays in the crate.
fn door_section_7_trait_findings(chapter: &str) -> Vec<String> {
    let lines: Vec<&str> = chapter.lines().collect();
    let Some(section_7) = door_chapter_section(&lines, "## 7. If you outgrow this door") else {
        return vec![format!(
            "DOOR SECTION 7: {DOOR_CHAPTER_PATH} has no heading `## 7. If you outgrow this door`"
        )];
    };
    let named_in_chapter = loeres_identifiers_named_in(&section_7.join("\n"));
    let required: BTreeSet<String> = DOOR_EXIT_TRAITS
        .iter()
        .map(|name| (*name).to_owned())
        .collect();
    let mut findings = Vec::new();
    for name in named_in_chapter.difference(&required) {
        findings.push(format!(
            "DOOR SECTION 7: {DOOR_CHAPTER_PATH}'s §7 names `loeres::{name}`, which is not in \
             DOOR_EXIT_TRAITS"
        ));
    }
    for name in required.difference(&named_in_chapter) {
        findings.push(format!(
            "DOOR SECTION 7: DOOR_EXIT_TRAITS names `{name}`, which {DOOR_CHAPTER_PATH}'s §7 \
             does not name as `loeres::{name}`"
        ));
    }
    findings
}

/// RFC 064 D-b: the crate and the binary differ deliberately, and property
/// B requires the install snippet to name both correctly, read from the
/// manifest rather than assumed.
fn door_install_findings(
    chapter: &str,
    readme: &str,
    root_readme: &str,
    manifest: &str,
) -> Vec<String> {
    let document = match manifest.parse::<toml::Value>() {
        Ok(document) => document,
        Err(error) => {
            return vec![format!(
                "DOOR INSTALL: cannot parse {DOOR_CARGO_TOML_PATH}: {error}"
            )];
        }
    };
    let package_name = document
        .get("package")
        .and_then(|package| package.get("name"))
        .and_then(toml::Value::as_str);
    let bin_name = document
        .get("bin")
        .and_then(toml::Value::as_array)
        .and_then(|bins| bins.first())
        .and_then(|bin| bin.get("name"))
        .and_then(toml::Value::as_str);
    let (Some(package_name), Some(bin_name)) = (package_name, bin_name) else {
        return vec![format!(
            "DOOR INSTALL: {DOOR_CARGO_TOML_PATH} has no [package].name or [[bin]].name"
        )];
    };

    let mut findings = Vec::new();
    let install_line = format!("cargo install {package_name}");
    for (label, source) in [("the book's cli.md", chapter), (DOOR_README_PATH, readme)] {
        if !source.contains(&install_line) {
            findings.push(format!(
                "DOOR INSTALL: {label} does not say `{install_line}`"
            ));
        }
        if !source.contains(bin_name) {
            findings.push(format!(
                "DOOR INSTALL: {label} does not name the installed binary `{bin_name}`"
            ));
        }
    }

    // 0.29.0 item B2 (review 155 N4): on the root README, a bin-name
    // `contains` check cannot fire where it sits -- "loeres" recurs
    // throughout the file regardless of the door section, and `bin_name`
    // itself is a substring of `package_name`. Deleted rather than kept
    // alongside (the project's standing rule for unused machinery), and
    // replaced by the one assertion this source can actually fail: that it
    // points a stranger at the chapter that does assert the bin name.
    if !root_readme.contains(&install_line) {
        findings.push(format!(
            "DOOR INSTALL: {DOOR_ROOT_README_PATH} does not say `{install_line}`"
        ));
    }
    if !root_readme.contains(DOOR_CHAPTER_PATH) {
        findings.push(format!(
            "DOOR INSTALL: {DOOR_ROOT_README_PATH} does not link to {DOOR_CHAPTER_PATH}"
        ));
    }
    findings
}

/// RFC 079 §3.7: the chapter states what is solved in the words `--help`
/// uses. Whitespace is normalized, since prose wraps where it pleases.
fn door_problem_statement_findings(chapter: &str) -> Vec<String> {
    if normalize_whitespace(chapter).contains(&normalize_whitespace(PROBLEM_STATEMENT)) {
        return Vec::new();
    }
    vec![format!(
        "DOOR PROBLEM STATEMENT: {DOOR_CHAPTER_PATH} does not state what is solved in the words \
         `--help` uses: \"{PROBLEM_STATEMENT}\""
    )]
}

/// RFC 064 A1.3: the door's `[config]` defaults are its own claim, sourced
/// from the corpus. Asserted here against the real constants rather than a
/// transcription of them, so a changed default cannot go stale in the book.
/// The two size limits of RFC 079 §3.4 are rows of the same kind.
fn door_config_defaults_findings(chapter: &str) -> Vec<String> {
    let rows = [
        format!("| `max_iterations` | `{DEFAULT_MAX_ITERATIONS}` |"),
        format!("| `tolerance` | `{DEFAULT_TOLERANCE:e}` |"),
        format!("| `projection_max_sweeps` | `{DEFAULT_PROJECTION_MAX_SWEEPS}` |"),
        format!("| `projection_tolerance` | `{DEFAULT_PROJECTION_TOLERANCE:e}` |"),
        format!("| variables, `n` | `{MAX_VARIABLES}` |"),
        format!("| the problem file | `{MAX_PROBLEM_FILE_BYTES}` bytes"),
    ];
    let mut findings = Vec::new();
    for row in &rows {
        if !chapter.contains(row.as_str()) {
            findings.push(format!(
                "DOOR CONFIG DEFAULTS: {DOOR_CHAPTER_PATH} does not contain the row `{row}`"
            ));
        }
    }
    findings
}

/// RFC 064 §3.3: the book's exit-status table, checked against the real
/// exit codes and against `refusal_class`'s own split, rather than against
/// a copy of either.
fn door_exit_status_findings(chapter: &str) -> Vec<String> {
    let mut findings = Vec::new();
    let rows = [
        (
            EXIT_SOLVED,
            "converged: the point stopped moving and every check passed",
        ),
        (EXIT_NOT_CONVERGED, "not converged, or not accepted"),
        (EXIT_FILE_NOT_FOUND, "usage"),
        (EXIT_SCOPE, "out of scope"),
        (EXIT_PRECISION, "unrepresentable precision"),
        (EXIT_OPERATIONAL, "operational"),
    ];
    for (status, meaning_fragment) in rows {
        let marker = format!("| `{status}` |");
        let Some(line) = chapter
            .lines()
            .find(|line| line.trim_start().starts_with(&marker))
        else {
            findings.push(format!(
                "DOOR EXIT STATUS: {DOOR_CHAPTER_PATH} has no exit-status row for `{status}`"
            ));
            continue;
        };
        if !line.contains(meaning_fragment) {
            findings.push(format!(
                "DOOR EXIT STATUS: {DOOR_CHAPTER_PATH}'s row for `{status}` does not say \
                 \"{meaning_fragment}\": {line}"
            ));
        }
    }

    let (mut scope, mut precision, mut operational) = (0u32, 0u32, 0u32);
    for error in ALL_SOLVER_ERRORS {
        match refusal_class(error) {
            RefusalClass::Scope => scope += 1,
            RefusalClass::Precision => precision += 1,
            RefusalClass::Operational => operational += 1,
        }
    }
    if (scope, precision, operational) != (4, 5, 4) {
        findings.push(format!(
            "DOOR EXIT STATUS: refusal_class's split is ({scope}, {precision}, {operational}), \
             not the (4, 5, 4) the book's three refusal-shaped rows describe"
        ));
    }
    findings
}

/// RFC 073 §5 / handoff §7.3: anchored on the promise, not the word `yet` --
/// a bare `grep -oiw 'yet'` would pass today (the word occurs once) and
/// then fail falsely the first time the chapter used an ordinary English
/// "yet" anywhere, the "sound and fragile" shape `D2`'s own cell already
/// declined once. Two assertions, matching §7.3 exactly:
///
/// 1. The chapter must not contain `no machine-readable output` --
///    `D16`'s own closure check (`rfcs/deferral-register.md` row `D16`),
///    so this *is* that row's check, automated.
/// 2. The chapter must contain §7.2's replacement sentence verbatim,
///    `not planned` together with the sentence it sits in -- presence,
///    not only absence, since an absence-only pair of assertions would
///    pass if the whole bullet were deleted.
///
/// Whitespace-normalized like `door_precondition_refusal_findings`, since
/// the replacement sentence wraps across a line break in the chapter's own
/// prose and a raw `contains` would not see it as one string.
const DOOR_NO_MACHINE_READABLE_PROMISE: &str = "no machine-readable output";
const DOOR_NOT_PLANNED_SENTENCE: &str = "A machine-readable rendering is **not planned**. If \
     you need one, say what you are parsing today";

fn door_machine_readable_promise_findings(chapter: &str) -> Vec<String> {
    let normalized = normalize_whitespace(chapter);
    let mut findings = Vec::new();
    if normalized.contains(DOOR_NO_MACHINE_READABLE_PROMISE) {
        findings.push(format!(
            "DOOR MACHINE-READABLE PROMISE: {DOOR_CHAPTER_PATH} still contains \
             \"{DOOR_NO_MACHINE_READABLE_PROMISE}\" -- RFC 073 §5's deferral with no row, no \
             trigger and no condition, which `D16`'s own closure check also reads"
        ));
    }
    if !normalized.contains(DOOR_NOT_PLANNED_SENTENCE) {
        findings.push(format!(
            "DOOR MACHINE-READABLE PROMISE: {DOOR_CHAPTER_PATH} does not contain RFC 073 \
             §7.2's replacement sentence verbatim: \"{DOOR_NOT_PLANNED_SENTENCE}\""
        ));
    }
    findings
}

fn workspace_release_marker(errors: &mut Vec<String>) -> Option<String> {
    let source = match fs::read_to_string("Cargo.toml") {
        Ok(source) => source,
        Err(error) => {
            errors.push(format!("CARGO: cannot read Cargo.toml: {error}"));
            return None;
        }
    };
    let document = match source.parse::<toml::Value>() {
        Ok(document) => document,
        Err(error) => {
            errors.push(format!("CARGO: cannot parse Cargo.toml: {error}"));
            return None;
        }
    };
    let version = document
        .get("workspace")
        .and_then(|workspace| workspace.get("package"))
        .and_then(|package| package.get("version"))
        .and_then(toml::Value::as_str);
    match version {
        Some(version) => Some(format!("v{version}")),
        None => {
            errors.push("CARGO: missing workspace.package.version".to_owned());
            None
        }
    }
}

/// Returns the apex block's `Last reconciled repository release` field, raw
/// and without a `v` prefix — the release-table assertions' own lineage
/// value (RFC 052 §3), parsed once here rather than a second time there.
/// RFC 060 S1 moved `check_readme_requirements`'s (RFC 049 S4) binding off
/// this value and onto `newest_published_version`'s result instead: which
/// releases the documents are reconciled to is a different question from
/// what a user can install.
fn check_apex_currency(
    expected_release: Option<&str>,
    scope: Option<&str>,
    errors: &mut Vec<String>,
) -> Option<String> {
    let changelog_source = match fs::read_to_string(CHANGELOG_PATH) {
        Ok(source) => Some(source),
        Err(error) => {
            errors.push(format!("MISSING/UNREADABLE: {CHANGELOG_PATH}: {error}"));
            None
        }
    };
    let mut found = Vec::new();
    for path in APEX_DOCS {
        let source = match read_required(path, errors) {
            Some(source) => source,
            None => continue,
        };
        let (Some(scope), Some(changelog_source)) = (scope, changelog_source.as_deref()) else {
            continue;
        };
        match parse_ordinary_apex_currency(&source, scope, changelog_source) {
            Ok(currency) => {
                if let Some(expected) = expected_release {
                    if currency.release != expected {
                        errors.push(format!(
                            "APEX RELEASE: {path} has `{}`, expected workspace `{expected}`",
                            currency.release
                        ));
                    }
                }
                found.push(((*path).to_owned(), currency));
            }
            Err(error) => errors.push(format!("APEX METADATA: {path}: {error}")),
        }
    }

    if let Some((_, first)) = found.first() {
        for (path, currency) in found.iter().skip(1) {
            if currency != first {
                errors.push(format!(
                    "APEX MISMATCH: {path} shared currency block differs from the first apex document (release `{}` vs `{}`)",
                    currency.release, first.release,
                ));
            }
        }
    }

    found
        .first()
        .map(|(_, currency)| currency.last_reconciled.clone())
}

/// Parse the RFC 024 ordinary apex block, as amended by Amendment 1 §0.1/§0.2.
///
/// The block records identity and lineage only, never release status: it
/// does not hard-code a scope or a version, and equality between `this tree`
/// and `last reconciled` is never valid (review 036 B3). The caller binds
/// `release` to the workspace version.
fn parse_ordinary_apex_currency(
    source: &str,
    expected_scope: &str,
    changelog_source: &str,
) -> Result<ApexCurrency, String> {
    if source.contains(LEGACY_APEX_MARKER) {
        return Err("retired RFC 020 draft metadata must be absent".to_owned());
    }
    if source.contains(RETIRED_CONDITIONAL_APEX_MARKER) {
        return Err("retired RFC 021 conditional metadata must be absent".to_owned());
    }

    let block = extract_currency_block(source, ORDINARY_APEX_MARKER)?;
    let normalized_block = normalize_whitespace(&block);

    let release = bounded_value(&normalized_block, "This tree: **", "**")
        .ok_or_else(|| "missing this-tree field".to_owned())?;
    let last_reconciled = bounded_value(
        &normalized_block,
        "Last reconciled repository release: **",
        "**",
    )
    .ok_or_else(|| "missing last-reconciled field".to_owned())?;

    let Some(tree_triple) = parse_version_triple(&release) else {
        return Err(format!("this-tree `{release}` is not `X.Y.Z`"));
    };
    let Some(reconciled_triple) = parse_version_triple(&last_reconciled) else {
        return Err(format!(
            "last-reconciled `{last_reconciled}` is not `X.Y.Z`"
        ));
    };
    // Strict, unconditionally: equality would let a tracked tree claim to be
    // a specific past release, which is exactly the identity conflation this
    // RFC exists to remove (Amendment 1 §0.1). There is no release-mode
    // exception and no authenticated context to establish.
    if tree_triple <= reconciled_triple {
        return Err(format!(
            "this-tree `{release}` does not strictly exceed last-reconciled `{last_reconciled}`"
        ));
    }
    changelog_marks_released(changelog_source, &last_reconciled)?;

    let scope_field = format!("Implemented scope: **{expected_scope}**");
    if !normalized_block.contains(&scope_field) {
        return Err(format!(
            "missing or stale scope field; expected `{scope_field}`"
        ));
    }

    Ok(ApexCurrency {
        release: format!("v{release}"),
        last_reconciled,
        normalized_block,
    })
}

fn extract_currency_block(source: &str, marker: &str) -> Result<String, String> {
    if source.matches(marker).count() != 1 {
        return Err(format!("expected exactly one `{marker}` metadata marker"));
    }

    let lines = source.lines().collect::<Vec<_>>();
    let Some(start) = lines.iter().position(|line| line.contains(marker)) else {
        return Err(format!("missing `{marker}` metadata marker"));
    };
    if !lines[start].trim_start().starts_with('>') {
        return Err(format!("`{marker}` metadata marker is not in a blockquote"));
    }

    let mut block = Vec::new();
    for line in lines.iter().skip(start) {
        if !line.trim_start().starts_with('>') {
            break;
        }
        if line.trim_start().trim_start_matches('>').trim().is_empty() {
            break;
        }
        block.push(*line);
    }
    if block.is_empty() {
        Err("shared draft metadata block is empty".to_owned())
    } else {
        Ok(block.join("\n"))
    }
}

fn check_rfc_index(errors: &mut Vec<String>) {
    let index = match read_required(RFC_INDEX_PATH, errors) {
        Some(index) => index,
        None => return,
    };

    for folder in RFC_FOLDERS {
        let root = Path::new("rfcs").join(folder);
        let entries = match fs::read_dir(&root) {
            Ok(entries) => entries,
            Err(error) => {
                errors.push(format!(
                    "RFC DIRECTORY: cannot read {}: {error}",
                    root.display()
                ));
                continue;
            }
        };
        let mut paths = Vec::new();
        for entry in entries {
            match entry {
                Ok(entry) => {
                    let path = entry.path();
                    if path.extension().and_then(|ext| ext.to_str()) == Some("md") {
                        paths.push(path);
                    }
                }
                Err(error) => errors.push(format!(
                    "RFC DIRECTORY ENTRY: cannot read entry under {}: {error}",
                    root.display()
                )),
            }
        }
        paths.sort();
        for path in paths {
            check_rfc_index_entry(folder, &path, &index, errors);
        }
    }
}

fn check_rfc_index_entry(folder: &str, path: &Path, index: &str, errors: &mut Vec<String>) {
    let Some(file_name) = path.file_name().and_then(|name| name.to_str()) else {
        errors.push(format!("RFC INDEX: invalid UTF-8 path {}", path.display()));
        return;
    };
    let number = file_name.chars().take(3).collect::<String>();
    let link = format!("[{number}]({folder}/{file_name})");
    let matching = index
        .lines()
        .filter(|line| line.contains(&link))
        .collect::<Vec<_>>();
    if matching.len() != 1 {
        errors.push(format!(
            "RFC INDEX: expected one row for `{link}`, found {}",
            matching.len()
        ));
        return;
    }
    let index_status = index_row_status(matching[0]);
    if !index_status_matches(folder, matching[0]) {
        errors.push(format!(
            "RFC INDEX STATUS: `{link}` row does not match `{folder}` lifecycle"
        ));
    }

    if folder == "accepted" {
        let source = match fs::read_to_string(path) {
            Ok(source) => source,
            Err(error) => {
                errors.push(format!(
                    "RFC ACCEPTED: cannot read {}: {error}",
                    path.display()
                ));
                return;
            }
        };
        let source_status = source
            .lines()
            .find(|line| line.starts_with("**Status.**"))
            .and_then(|line| line.strip_prefix("**Status.** "));
        let source_freeze = source_status.and_then(parse_design_freeze);
        let index_freeze = index_status.and_then(parse_design_freeze);
        match (source_freeze, index_freeze) {
            (Some(source_freeze), Some(index_freeze)) if source_freeze == index_freeze => {}
            (Some(source_freeze), Some(index_freeze)) => errors.push(format!(
                "RFC ACCEPTED: {} source freeze `{source_freeze}` differs from index `{index_freeze}`",
                path.display()
            )),
            _ => errors.push(format!(
                "RFC ACCEPTED: {} lacks complete matching YYYY-MM-DD design-freeze metadata",
                path.display()
            )),
        }
    }
}

fn index_status_matches(folder: &str, row: &str) -> bool {
    let Some(status) = index_row_status(row) else {
        return false;
    };
    match folder {
        "proposed" => status.starts_with("Proposed"),
        "accepted" => parse_design_freeze(status).is_some(),
        "done" => status.starts_with("Implemented"),
        "archive" => status.starts_with("Withdrawn") || status.starts_with("Superseded"),
        _ => false,
    }
}

fn index_row_status(row: &str) -> Option<&str> {
    let fields = row
        .split('|')
        .map(str::trim)
        .filter(|field| !field.is_empty())
        .collect::<Vec<_>>();
    fields.get(2).copied()
}

/// The freeze date does not stop being true when an RFC is amended while
/// still `Accepted` (RFC 000's in-place-amendment rule), so the Status line
/// must be able to carry both facts -- handoff 2, raised by architect
/// review 174: `Accepted (design frozen 2026-12-13); Amendment 1 (...).` is
/// admissible, with the date read up to the **first** `)` and everything
/// after it ignored, never "whatever text precedes some `)`" -- a bad date
/// before that first `)` (`Accepted (design frozen 2026-12-1). Amendment
/// 1.`) must still be `None`, not rescued by a later parenthesis.
fn parse_design_freeze(status: &str) -> Option<&str> {
    let rest = status.strip_prefix("Accepted (design frozen ")?;
    let date = &rest[..rest.find(')')?];
    if valid_date(date) { Some(date) } else { None }
}

fn valid_date(value: &str) -> bool {
    let bytes = value.as_bytes();
    if bytes.len() != 10 || bytes[4] != b'-' || bytes[7] != b'-' {
        return false;
    }
    if !bytes
        .iter()
        .enumerate()
        .all(|(index, byte)| index == 4 || index == 7 || byte.is_ascii_digit())
    {
        return false;
    }
    let Ok(year) = value[0..4].parse::<u32>() else {
        return false;
    };
    let Ok(month) = value[5..7].parse::<u32>() else {
        return false;
    };
    let Ok(day) = value[8..10].parse::<u32>() else {
        return false;
    };
    let days = match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if year % 400 == 0 || (year % 4 == 0 && year % 100 != 0) => 29,
        2 => 28,
        _ => return false,
    };
    year >= 2000 && day >= 1 && day <= days
}

fn check_root_roadmap(errors: &mut Vec<String>) {
    let source = match read_required("ROADMAP.md", errors) {
        Some(source) => source,
        None => return,
    };
    // Normalized: a bounded marker must survive ordinary re-wrapping, otherwise
    // the check enforces line breaks rather than content.
    let normalized = normalize_whitespace(&source);
    for marker in [
        "RFC 019",
        "RFC 020",
        "Accepted (design frozen",
        "No-Go",
        "release-gate",
        "fail-closed",
        "reviewed S2 apex reconciliation",
        "owner-durable",
    ] {
        if !normalized.contains(&normalize_whitespace(marker)) {
            errors.push(format!(
                "ROADMAP RECOVERY: missing bounded marker `{marker}`"
            ));
        }
    }
}

fn check_book_navigation(errors: &mut Vec<String>) {
    let source = match read_required("docs/src/SUMMARY.md", errors) {
        Some(source) => source,
        None => return,
    };
    for marker in [
        "[Threat Model](threat-model.md)",
        "[Architecture Recovery Roadmap](recovery-roadmap.md)",
        "[Specifications & RFCs](specifications.md)",
    ] {
        if !source.contains(marker) {
            errors.push(format!("MDBOOK NAVIGATION: missing `{marker}`"));
        }
    }
}

fn check_release_local_paths(errors: &mut Vec<String>) {
    let source = match read_required("docs/src/specifications.md", errors) {
        Some(source) => source,
        None => return,
    };
    for marker in [
        "docs/specs/loeres-requirements-v1.md",
        "docs/specs/loeres-external-design-v1.md",
        "docs/specs/loeres-roadmap-milestones-v1.md",
        "rfcs/README.md",
        "rfcs/done/000-rfc-lifecycle-policy.md",
        "moving-branch navigation",
    ] {
        if !source.contains(marker) {
            errors.push(format!("RELEASE-LOCAL DOCS: missing `{marker}`"));
        }
    }
}

fn check_stale_ledger(errors: &mut Vec<String>) {
    for path in APEX_DOCS {
        if let Some(source) = read_required(path, errors) {
            let current = source.lines().take(40).collect::<Vec<_>>().join("\n");
            stale_phrases_in(&current, path, errors);
        }
    }

    // RFC 051 §8: built from `CRATE_README_PATHS` rather than a second,
    // independently-ordered copy of the same five paths, so a sixth crate
    // cannot fall outside this ledger while remaining inside RFC 049's
    // wildcard denial. `CRATE_README_PATHS` orders `loeres-backend-static`
    // before `loeres-backend-std`; the reverse order held here before this
    // unification, so a finding naming more than one of these paths now
    // prints in a different order than before — the paths covered are
    // unchanged.
    let whole_file_targets = std::iter::once(README_PATH)
        .chain(CRATE_README_PATHS.iter().copied())
        .chain(["docs/src/threat-model.md", "docs/src/specifications.md"]);
    for path in whole_file_targets {
        if let Some(source) = read_required(path, errors) {
            stale_phrases_in(&source, path, errors);
        }
    }

    if let Some(source) = read_required("ROADMAP.md", errors) {
        let current = current_before_historical(&source);
        stale_phrases_in(current, "ROADMAP.md current-status prefix", errors);
    }
}

fn stale_phrases_in(source: &str, label: &str, errors: &mut Vec<String>) {
    let undecorated = source.to_ascii_lowercase().replace(['`', '*'], "");
    let lower = normalize_whitespace(&undecorated);
    for phrase in STALE_PHRASES {
        if lower.contains(phrase) {
            errors.push(format!("STALE CURRENT PROSE: {label} contains `{phrase}`"));
        }
    }
}

/// RFC 054 S4: every `SUITABILITY_CLAIM_DOCS` entry, scanned for
/// `SUITABILITY_CLAIM_TERMS`. One finding per occurrence, naming the
/// document, the line, and the term — unlike `stale_phrases_in`'s one
/// finding per phrase per whole document, because each occurrence here is a
/// separate site a writer needs to see and fix (backtick it or delete it),
/// not one defect cited from several places.
fn check_suitability_claims(errors: &mut Vec<String>) {
    for path in suitability_claim_docs() {
        if let Some(source) = read_required(path, errors) {
            errors.extend(suitability_claim_findings_in(&source, path));
        }
    }
}

/// Pure over one document's text (the shape of `stale_phrases_in`), but the
/// **opposite** masking behaviour: `stale_phrases_in` strips decoration so a
/// backticked phrase still matches, while this masks inline code spans
/// (`mask_code_spans`, RFC 050 S2) first, so a term named inside an inline
/// code span is exposition, not a claim, and does not fire (RFC 054 S4's
/// third required test). Fenced code blocks are **not** masked — the same
/// conservative direction RFC 053's clause 1 takes — so a term inside one
/// still fires; a writer who needs to name a term in a covered document
/// backticks it inline.
fn suitability_claim_findings_in(source: &str, label: &str) -> Vec<String> {
    let mut findings = Vec::new();
    for (index, line) in source.lines().enumerate() {
        let masked = mask_code_spans(line).to_ascii_lowercase();
        for term in SUITABILITY_CLAIM_TERMS {
            if masked.contains(term) {
                findings.push(format!(
                    "SUITABILITY CLAIM: {label}:{} contains `{term}`",
                    index + 1
                ));
            }
        }
    }
    findings
}

/// RFC 024 retires the RFC 021 conditional apparatus permanently (§11.3): no
/// tracked document may still claim, in the present tense, that the apex,
/// lifecycle, or recovery state is conditional, staged, or pending external
/// activation (review 036 blocker B1). Historical descriptions of the
/// protocol, framed as past events, are unaffected.
fn check_conditional_current_prose(errors: &mut Vec<String>) {
    for path in CONDITIONAL_CURRENT_DOCS {
        let Some(source) = read_required(path, errors) else {
            continue;
        };
        retired_conditional_prose_in(&source, path, errors);
    }
}

fn retired_conditional_prose_in(source: &str, label: &str, errors: &mut Vec<String>) {
    let normalized = normalize_whitespace(source);
    for marker in CONDITIONAL_BOUNDARY_MARKERS {
        if normalized.contains(&normalize_whitespace(marker)) {
            errors.push(format!(
                "RETIRED CONDITIONAL PROSE: {label} still carries `{marker}`"
            ));
        }
    }
    for phrase in CONDITIONAL_STALE_PHRASES {
        if normalized.contains(&normalize_whitespace(phrase)) {
            errors.push(format!(
                "RETIRED CONDITIONAL PROSE: {label} retains stale phrase `{phrase}`"
            ));
        }
    }
}

fn current_before_historical(source: &str) -> &str {
    source
        .split_once("### Historical completion:")
        .map(|(current, _)| current)
        .unwrap_or(source)
}

fn read_required(path: &str, errors: &mut Vec<String>) -> Option<String> {
    match fs::read_to_string(path) {
        Ok(source) => Some(source),
        Err(error) => {
            errors.push(format!("MISSING/UNREADABLE: {path}: {error}"));
            None
        }
    }
}

fn normalize_whitespace(source: &str) -> String {
    source
        .lines()
        .map(str::trim)
        .map(|line| line.strip_prefix('>').unwrap_or(line).trim_start())
        .flat_map(str::split_whitespace)
        .collect::<Vec<_>>()
        .join(" ")
}

/// RFC 035 §3.2: the README stays inside the reference guideline's band, and its
/// Quick Start example is the region marked in a gated example, byte-for-byte.
const README_PATH: &str = "README.md";
/// The RFC index, distinct from `README_PATH` above (the repository's root
/// landing page) -- RFC 075 §4.6 / S5 reads this one.
const RFC_INDEX_PATH: &str = "rfcs/README.md";
const README_LINE_RANGE: (usize, usize) = (100, 200);
const README_EXAMPLE_SOURCE: &str = "examples/device-mpc-step/src/main.rs";
const README_EXAMPLE_BEGIN: &str = "// README-EXAMPLE-BEGIN";
const README_EXAMPLE_END: &str = "// README-EXAMPLE-END";
/// The guideline's minimal working example is under 20 lines.
const README_EXAMPLE_MAX_LINES: usize = 19;

fn check_readme_landing(errors: &mut Vec<String>) {
    let Some(readme) = read_required(README_PATH, errors) else {
        return;
    };
    let Some(source) = read_required(README_EXAMPLE_SOURCE, errors) else {
        return;
    };
    errors.extend(readme_length_findings(&readme));
    errors.extend(readme_example_findings(&readme, &source));
}

fn readme_length_findings(readme: &str) -> Vec<String> {
    let lines = readme.lines().count();
    let (min, max) = README_LINE_RANGE;
    if (min..=max).contains(&lines) {
        Vec::new()
    } else {
        vec![format!(
            "README LENGTH: {README_PATH} has {lines} lines; RFC 035 requires {min}-{max}"
        )]
    }
}

fn readme_example_findings(readme: &str, source: &str) -> Vec<String> {
    let Some(quick_start) = quick_start_rust_block(readme) else {
        return vec![format!(
            "README EXAMPLE: no ```rust block under `## Quick Start` in {README_PATH}"
        )];
    };
    let Some(region) = marked_region(source) else {
        return vec![format!(
            "README EXAMPLE: {README_EXAMPLE_SOURCE} has no complete \
             `{README_EXAMPLE_BEGIN}` / `{README_EXAMPLE_END}` region"
        )];
    };
    let mut findings = Vec::new();
    if region.lines().count() > README_EXAMPLE_MAX_LINES {
        findings.push(format!(
            "README EXAMPLE: the marked region in {README_EXAMPLE_SOURCE} is {} lines; the limit is {README_EXAMPLE_MAX_LINES}",
            region.lines().count()
        ));
    }
    if quick_start != region {
        findings.push(format!(
            "README EXAMPLE: the Quick Start block in {README_PATH} does not match the region marked in {README_EXAMPLE_SOURCE}; copy the region again"
        ));
    }
    findings
}

/// The first ```rust block after the `## Quick Start` heading, body only, with
/// the newline that ends its last line.
fn quick_start_rust_block(readme: &str) -> Option<String> {
    let (_, after_heading) = readme.split_once("\n## Quick Start\n")?;
    let (_, after_open) = after_heading.split_once("\n```rust\n")?;
    let (body, _) = after_open.split_once("\n```\n")?;
    Some(format!("{body}\n"))
}

/// The lines between the begin and end markers, each ending in a newline.
/// `None` if a marker is missing, repeated, or the region never closes.
fn marked_region(source: &str) -> Option<String> {
    let mut inside = false;
    let mut region = String::new();
    for line in source.lines() {
        let trimmed = line.trim();
        if trimmed == README_EXAMPLE_BEGIN {
            if inside {
                return None;
            }
            inside = true;
        } else if trimmed == README_EXAMPLE_END {
            return inside.then_some(region);
        } else if inside {
            region.push_str(line);
            region.push('\n');
        }
    }
    None
}

/// `crates/*/README.md`: RFC 049 §2.4/§4 — no install snippet is asked for,
/// but clause 2 covers them so that a future one cannot be a wildcard.
const CRATE_README_PATHS: &[&str] = &[
    "crates/loeres/README.md",
    "crates/loeres-backend-static/README.md",
    "crates/loeres-backend-std/README.md",
    "crates/loeres-cluster/README.md",
    "crates/loeres-device/README.md",
];

/// RFC 049 S4, clause 1's source corrected by RFC 060 S1: `README.md`'s
/// dependency requirement names the newest **published** minor (clause 1),
/// and no requirement site in `README.md` or any `crates/*/README.md` may
/// be a wildcard (clause 2) — `deny.toml:49`'s own rule, applied to what a
/// user is told to write rather than only to what this workspace compiles.
/// `newest_published` is `newest_published_version`'s result (the newest
/// `CHANGELOG.md` heading that is both released and published, already
/// computed once by the caller), reduced to `MAJOR.MINOR` (`0.24`) here —
/// the single site of that derivation — before being passed to the pure
/// predicate below.
///
/// `newest_published` is `None` for two different reasons, both of which
/// skip clause 1 (RFC 060 S3): `CHANGELOG.md` itself could not be read, in
/// which case a second, derived complaint would be noise over the
/// `MISSING/UNREADABLE` error the caller already reported; or
/// `CHANGELOG.md` read fine but nothing in it is marked both released and
/// published, in which case there is no installable minor to name and
/// asserting one would invent it. **Clause 2 still runs in both cases** —
/// it needs no version.
fn check_readme_requirements(newest_published: Option<&str>, errors: &mut Vec<String>) {
    let expected_minor = newest_published.and_then(major_minor);
    if let Some(readme) = read_required(README_PATH, errors) {
        errors.extend(readme_requirement_findings(
            README_PATH,
            &readme,
            expected_minor.as_deref(),
        ));
    }
    for path in CRATE_README_PATHS {
        if let Some(source) = read_required(path, errors) {
            errors.extend(readme_requirement_findings(path, &source, None));
        }
    }
}

/// `docs/specs/loeres-external-design-v1.md` §1.4 **Public Import Model** —
/// a normative spec, not an example a user is free to vary. RFC 051
/// treatment B: its `toml` fences name crates and features only; the
/// version requirement's one home is `README.md` (RFC 049), so a site here
/// is a finding regardless of what value it names, including the correct
/// one.
const IMPORT_MODEL_PATH: &str = "docs/specs/loeres-external-design-v1.md";

fn check_import_model_requirements(errors: &mut Vec<String>) {
    if let Some(source) = read_required(IMPORT_MODEL_PATH, errors) {
        errors.extend(import_model_findings(IMPORT_MODEL_PATH, &source));
    }
}

/// RFC 051 S2's predicate: `requirement_sites` over this file must be
/// empty. Every site found is a finding, never silently accepted — a
/// version named here, even `MAJOR.MINOR`-correct, contradicts treatment
/// B, which is why this does not reuse `readme_requirement_findings`.
fn import_model_findings(path: &str, source: &str) -> Vec<String> {
    requirement_sites(source)
        .into_iter()
        .map(|(line, crate_name, _value)| {
            format!(
                "IMPORT MODEL: {path}:{line} `{crate_name}` names a version requirement; the \
                 import model fixes crates and features only, and the requirement's one home is \
                 README.md (RFC 051)"
            )
        })
        .collect()
}

/// `MAJOR.MINOR` of an `X.Y.Z` version string, or `None` if it is not that
/// shape.
fn major_minor(version: &str) -> Option<String> {
    let mut parts = version.split('.');
    let major = parts.next()?;
    let minor = parts.next()?;
    parts.next()?;
    if parts.next().is_some() {
        return None;
    }
    Some(format!("{major}.{minor}"))
}

/// `docs/src/specifications.md`'s `## Release currency` section: the one
/// home RFC 048 designated for release currency, carrying a table, a
/// crates.io paragraph, and (one file up) the apex block, none of which
/// were held against each other or against `CHANGELOG.md` before RFC 052.
const RELEASE_TABLE_PATH: &str = "docs/src/specifications.md";
const RELEASE_TABLE_HEADER: &str = "| Repository release | Shipped | Carries RFCs |";
const RELEASE_TABLE_SEPARATOR: &str = "|---|---|---|";

fn check_release_table(
    last_reconciled: Option<&str>,
    implemented_scope: Option<&str>,
    newest_published: Option<&str>,
    errors: &mut Vec<String>,
) {
    let Some(specifications) = read_required(RELEASE_TABLE_PATH, errors) else {
        return;
    };
    let Some(changelog) = read_required(CHANGELOG_PATH, errors) else {
        return;
    };
    errors.extend(release_table_findings(
        &specifications,
        &changelog,
        last_reconciled,
        implemented_scope,
        newest_published,
    ));
}

/// RFC 052 §3's five clauses, as amended by its own §0.1 (architect review
/// 118). Pure over strings so every branch is exercisable on literals.
/// `last_reconciled` and `implemented_scope` are `None` when the apex block
/// itself already failed to parse; the clauses that need them are then
/// skipped rather than raising a second, derived complaint (the same rule
/// RFC 049 S4 applies). `newest_published` is RFC 060 S2's threaded value —
/// the caller's single call to `newest_published_version` — passed to
/// clause 5 (`release_table_crates_io_paragraph`) instead of letting it
/// call `newest_published_version` a second time, which would duplicate
/// `is_published`'s fail-closed findings in the report.
fn release_table_findings(
    specifications: &str,
    changelog: &str,
    last_reconciled: Option<&str>,
    implemented_scope: Option<&str>,
    newest_published: Option<&str>,
) -> Vec<String> {
    // RFC 052 corrections §3 (F3): a header that cannot be found is one
    // finding, not twelve derived ones. The other clauses need rows to say
    // anything meaningful, so this returns early exactly as the `None`
    // apex-value case already does elsewhere in this file.
    let Some((rows, malformed)) = release_table_rows(specifications) else {
        return vec![format!(
            "RELEASE TABLE: {RELEASE_TABLE_PATH} has no table header; looked for \
             `{RELEASE_TABLE_HEADER}`"
        )];
    };
    let mut findings = malformed;
    findings.extend(release_table_row_set_symmetry(&rows, changelog));
    findings.extend(release_table_ascending(&rows));
    findings.extend(release_table_shipped_is_distributed(&rows, changelog));
    findings.extend(release_table_lineage(
        &rows,
        last_reconciled,
        implemented_scope,
    ));
    findings.extend(release_table_crates_io_paragraph(
        specifications,
        &rows,
        newest_published,
    ));
    findings.extend(release_table_patch_test_paragraph(specifications));
    findings
}

/// `(version, Shipped cell, Carries RFCs cell)` for each row, plus any
/// malformed-row findings (RFC 052 §3.6).
type ReleaseTableRows = (Vec<(String, String, String)>, Vec<String>);

/// The `## Release currency` table's rows, in order. `None` if the
/// table's header and separator cannot be found at all — the caller turns
/// that into one finding rather than letting every other clause report a
/// derived, misleading complaint (RFC 052 corrections §3). RFC 052 §3.6: a
/// line between the header's separator and the table's end that looks
/// like a row but does not parse as exactly three `|`-delimited columns is
/// reported in the second return value, never silently skipped.
fn release_table_rows(source: &str) -> Option<ReleaseTableRows> {
    let mut rows = Vec::new();
    let mut malformed = Vec::new();
    let marker = format!("{RELEASE_TABLE_HEADER}\n{RELEASE_TABLE_SEPARATOR}\n");
    let (_, after_header) = source.split_once(&marker)?;
    for line in after_header.lines() {
        let trimmed = line.trim();
        if !trimmed.starts_with('|') {
            break;
        }
        let fields: Vec<&str> = trimmed
            .trim_matches('|')
            .split('|')
            .map(str::trim)
            .collect();
        if fields.len() != 3 {
            malformed.push(format!(
                "RELEASE TABLE: malformed row in {RELEASE_TABLE_PATH}: `{trimmed}`"
            ));
            continue;
        }
        let version = fields[0].trim_matches('`').to_owned();
        rows.push((version, fields[1].to_owned(), fields[2].to_owned()));
    }
    Some((rows, malformed))
}

/// Every version named by a `## [X]` heading in `CHANGELOG.md`'s own
/// order — the heading grammar `parse_changelog_release_status` already
/// assumes (`## [` + version + `]` followed by end-of-line or whitespace),
/// read here only to enumerate the versions it does not itself enumerate.
fn changelog_heading_versions(source: &str) -> Vec<String> {
    let mut versions = Vec::new();
    for line in source.lines() {
        let Some(rest) = line.strip_prefix("## [") else {
            continue;
        };
        let Some((version, suffix)) = rest.split_once(']') else {
            continue;
        };
        if suffix.is_empty() || suffix.starts_with(char::is_whitespace) {
            versions.push(version.to_owned());
        }
    }
    versions
}

/// Repair handoff S3: every `[<version>]:` link definition at the bottom of
/// `CHANGELOG.md`.
///
/// **Architect review 198 B1.** CommonMark keeps the *first* matching
/// definition when a label repeats (spec 0.31.2, Example 204: `[foo]:
/// first` / `[foo]: second` renders `href="first"`), and `mdbook` renders
/// through pulldown-cmark, so that is the rule this repository's own book
/// follows. The returned map holds each version's first definition, never
/// overwritten by a later one, so the gate reads the same URL the renderer
/// does; every version seen more than once is also returned, so a
/// duplicate is reported rather than silently collapsed.
fn changelog_link_definitions(source: &str) -> (BTreeMap<String, String>, BTreeSet<String>) {
    let mut definitions = BTreeMap::new();
    let mut duplicates = BTreeSet::new();
    for line in source.lines() {
        let Some(rest) = line.strip_prefix('[') else {
            continue;
        };
        let Some((version, url)) = rest.split_once("]: ") else {
            continue;
        };
        if !version.starts_with("0.") {
            continue;
        }
        if definitions.contains_key(version) {
            duplicates.insert(version.to_owned());
            continue;
        }
        definitions.insert(version.to_owned(), url.trim().to_owned());
    }
    (definitions, duplicates)
}

/// `ci-tag-availability-repair` handoff, R2: `git tag` succeeding with an
/// empty set means this checkout has no tags, never that no version was
/// ever tagged — a shallow `actions/checkout` produces exactly this, and
/// `18f52e4`'s CI run condemned all 64 real links on it. Isolated in its
/// own function (not only inside the `match` in
/// `check_changelog_version_links`) so a unit test reaches the decision
/// directly without going through `local_git_tags`'s own `git` process
/// call.
fn changelog_version_links_need_a_full_checkout(tags: &BTreeSet<String>) -> Option<String> {
    if tags.is_empty() {
        Some(
            "CHANGELOG VERSION LINKS: `git tag` returned no tags in this checkout, which is \
             not the same as no version ever having been tagged — `cargo xtask check` needs a \
             checkout with tags; add `fetch-depth: 0` to `actions/checkout`, as release.yml's \
             own checkout already does"
                .to_owned(),
        )
    } else {
        None
    }
}

/// Repair handoff S3: every heading is linkable, every definition is
/// correct, and every link names something that exists. Pure function of
/// the changelog text and the repository's own tag set, so tests drive
/// every clause without a real git checkout.
///
/// **Measured correction to the handoff's own clause 3.** It read "except an
/// entry whose status is `withdrawn candidate`, which must not be [a tag]" —
/// written against `0.10.2`, the only such entry at the time, which is
/// indeed untagged. But `0.20.1` (`## [0.20.1] — ... (candidate)`) is also
/// `withdrawn candidate` and **is** a real local tag — `git tag` lists it —
/// with no GitHub release page: `curl -o /dev/null -w '%{http_code}'
/// https://github.com/nabbisen/loeres/releases/tag/0.20.1` returns `404`,
/// against `200` for six spot-checked ordinary releases including the oldest
/// (`0.1.0`) and the newest (`0.31.1`). `git tag` alone does not decide
/// "has a release page" for a withdrawn candidate, so this check does not
/// use it there: a `withdrawn candidate` heading is treated exactly like
/// `unreleased` — no definition, in either direction, because neither names
/// something a reader can reach. The "must not be a tag" framing is dropped
/// as the specific case it was inferred from, not the general rule.
///
/// **`ci-tag-availability-repair` handoff, R2.** `tags` being empty means
/// *this checkout* has no tags — `local_git_tags`'s `git tag` succeeds and
/// returns nothing on a shallow `actions/checkout` with no `fetch-depth:
/// 0` — not that every linked version in `CHANGELOG.md` was never tagged.
/// `changelog_version_links_need_a_full_checkout`, below, is checked first
/// and short-circuits to one finding naming the real cause; every clause
/// after it assumes a non-empty, trustworthy tag set.
fn changelog_version_link_findings(changelog: &str, tags: &BTreeSet<String>) -> Vec<String> {
    if let Some(finding) = changelog_version_links_need_a_full_checkout(tags) {
        return vec![finding];
    }
    const BASE: &str = "https://github.com/nabbisen/loeres/releases/tag/";
    let mut findings = Vec::new();

    let headings: BTreeSet<String> = changelog_heading_versions(changelog).into_iter().collect();
    let (definitions, duplicates) = changelog_link_definitions(changelog);
    let status = |version: &str| parse_changelog_release_status(changelog, version).ok();

    for version in &duplicates {
        findings.push(format!(
            "CHANGELOG VERSION LINKS: `[{version}]:` is defined more than once — CommonMark \
             keeps the first and ignores the rest, so a wrong first definition would render \
             while a correct second one is silently unused"
        ));
    }
    let unlinkable = |version: &str| {
        matches!(
            status(version).as_deref(),
            Some("unreleased") | Some("withdrawn candidate")
        )
    };

    for version in &headings {
        let has_definition = definitions.contains_key(version);
        if has_definition && unlinkable(version) {
            findings.push(format!(
                "CHANGELOG VERSION LINKS: `## [{version}]` is `{}` and must not have a \
                 `[{version}]:` definition — it names no release page to link to",
                status(version).unwrap_or_default()
            ));
        } else if !has_definition && !unlinkable(version) {
            findings.push(format!(
                "CHANGELOG VERSION LINKS: `## [{version}]` has no `[{version}]:` definition"
            ));
        }
    }
    for version in definitions.keys() {
        if !headings.contains(version) {
            findings.push(format!(
                "CHANGELOG VERSION LINKS: `[{version}]:` has no `## [{version}]` heading"
            ));
        }
    }
    for (version, url) in &definitions {
        if !headings.contains(version) || unlinkable(version) {
            continue; // already reported above
        }
        let expected = format!("{BASE}{version}");
        if url != &expected {
            findings.push(format!(
                "CHANGELOG VERSION LINKS: `[{version}]:` must read `{expected}` exactly, not \
                 `{url}`"
            ));
        } else if !tags.contains(version) {
            findings.push(format!(
                "CHANGELOG VERSION LINKS: `[{version}]:` links `{version}`, which is not a tag \
                 in this repository"
            ));
        }
    }
    findings
}

/// The repository's own tags — local, so this check never touches the
/// network and never fails offline or in a clean checkout.
fn local_git_tags() -> Result<BTreeSet<String>, String> {
    release_gate::git_output(&["tag"]).map(|output| output.lines().map(str::to_owned).collect())
}

fn check_changelog_version_links(errors: &mut Vec<String>) {
    let Some(changelog) = read_required(CHANGELOG_PATH, errors) else {
        return;
    };
    match local_git_tags() {
        Ok(tags) => errors.extend(changelog_version_link_findings(&changelog, &tags)),
        Err(reason) => errors.push(format!("CHANGELOG VERSION LINKS: {reason}")),
    }
}

/// Clause 1: the table's versions are exactly the versions `CHANGELOG.md`
/// marks `released` — reusing `parse_changelog_release_status` per version
/// rather than a second classifier.
fn release_table_row_set_symmetry(
    rows: &[(String, String, String)],
    changelog: &str,
) -> Vec<String> {
    let mut findings = Vec::new();
    let is_released = |version: &str| {
        parse_changelog_release_status(changelog, version)
            .map(|status| status == "released")
            .unwrap_or(false)
    };
    for version in changelog_heading_versions(changelog) {
        if is_released(&version) && !rows.iter().any(|(v, _, _)| v == &version) {
            findings.push(format!(
                "RELEASE TABLE: CHANGELOG.md marks `{version}` released, but {RELEASE_TABLE_PATH}'s \
                 table has no row for it"
            ));
        }
    }
    for (version, _, _) in rows {
        let status = parse_changelog_release_status(changelog, version)
            .unwrap_or_else(|_| "no CHANGELOG.md status line".to_owned());
        if status != "released" {
            findings.push(format!(
                "RELEASE TABLE: {RELEASE_TABLE_PATH}'s table has a row for `{version}`, but \
                 CHANGELOG.md marks it `{status}`"
            ));
        }
    }
    findings
}

/// Clause 2: consecutive rows ascend by `parse_version_triple`.
fn release_table_ascending(rows: &[(String, String, String)]) -> Vec<String> {
    let mut findings = Vec::new();
    for index in 1..rows.len() {
        let (previous, _, _) = &rows[index - 1];
        let (current, _, _) = &rows[index];
        match (
            parse_version_triple(previous),
            parse_version_triple(current),
        ) {
            (Some(a), Some(b)) if a >= b => findings.push(format!(
                "RELEASE TABLE: {RELEASE_TABLE_PATH}'s table is not ascending: `{previous}` then \
                 `{current}`"
            )),
            (Some(_), Some(_)) => {}
            _ => findings.push(format!(
                "RELEASE TABLE: {RELEASE_TABLE_PATH}'s table has a row whose version is not \
                 `X.Y.Z`: `{previous}` or `{current}`"
            )),
        }
    }
    findings
}

/// The raw `**Release status:** …` text for one version's heading —
/// distinct from `parse_changelog_release_status`, which reduces that same
/// text to a bare token and discards the `distributed`/`published`
/// sub-text clauses 3 and 5 need.
fn changelog_status_line_value<'a>(source: &'a str, version: &str) -> Option<&'a str> {
    let heading_prefix = format!("## [{version}]");
    let lines: Vec<&str> = source.lines().collect();
    let heading_index = lines.iter().position(|line| {
        line.strip_prefix(&heading_prefix)
            .map(|suffix| suffix.is_empty() || suffix.starts_with(char::is_whitespace))
            .unwrap_or(false)
    })?;
    let status_line = lines[heading_index + 1..]
        .iter()
        .find(|line| !line.trim().is_empty())?;
    status_line.trim().strip_prefix("**Release status:** ")
}

/// The `distributed` date from a status line's parenthesised
/// `(tagged YYYY-MM-DD, distributed YYYY-MM-DD)` group — read by its
/// clause structure (split the group on `", "`, match each field's own
/// prefix) rather than searched for as a substring, which is the shape
/// F1 corrected one clause to the right (RFC 052 corrections §2). `None`
/// if the group, the `distributed` field, or its date is absent or fails
/// `valid_date`.
fn changelog_distributed_date(source: &str, version: &str) -> Option<String> {
    let line = changelog_status_line_value(source, version)?;
    let (_, after_open) = line.split_once('(')?;
    let (group, _) = after_open.split_once(')')?;
    for field in group.split(", ") {
        if let Some(date) = field.trim().strip_prefix("distributed ") {
            return valid_date(date).then(|| date.to_owned());
        }
    }
    None
}

/// Clause 3: each `Shipped` cell is that release's *distributed* date, not
/// its tagged date (architect review 118 F1 — `0.20.2` is the one row
/// where they differ).
fn release_table_shipped_is_distributed(
    rows: &[(String, String, String)],
    changelog: &str,
) -> Vec<String> {
    let mut findings = Vec::new();
    for (version, shipped, _) in rows {
        let Ok(status) = parse_changelog_release_status(changelog, version) else {
            continue; // row-set symmetry already reports this row
        };
        if status != "released" {
            continue; // row-set symmetry already reports this row
        }
        let Some(distributed) = changelog_distributed_date(changelog, version) else {
            findings.push(format!(
                "RELEASE TABLE: CHANGELOG.md's `{version}` status line has no valid \
                 `distributed YYYY-MM-DD` to check {RELEASE_TABLE_PATH}'s `Shipped` cell against"
            ));
            continue;
        };
        if shipped != &distributed {
            findings.push(format!(
                "RELEASE TABLE: {RELEASE_TABLE_PATH}'s `Shipped` cell for `{version}` is \
                 `{shipped}`, but CHANGELOG.md records it distributed `{distributed}`"
            ));
        }
    }
    findings
}

/// The largest decimal number appearing anywhere in a scope string.
/// `render_scope` emits comma-separated parts when `rfcs/done/` has a gap
/// (`RFCs 001-040, 042-044`), so this reads every digit run rather than
/// assuming a single `NNN-NNN` range or a `RFCs ` prefix.
fn max_scope_number(scope: &str) -> Option<u32> {
    let mut max = None;
    let mut current = String::new();
    for ch in scope.chars().chain(std::iter::once(' ')) {
        if ch.is_ascii_digit() {
            current.push(ch);
            continue;
        }
        if !current.is_empty() {
            if let Ok(number) = current.parse::<u32>() {
                max = Some(max.map_or(number, |previous: u32| previous.max(number)));
            }
            current.clear();
        }
    }
    max
}

/// Clause 4, as amended (review 118 F2): bounded and ordered, not equated
/// to `implemented_scope` — that field runs ahead of every row during a
/// release cut, so equality would fail the gate mid-cut.
fn release_table_lineage(
    rows: &[(String, String, String)],
    last_reconciled: Option<&str>,
    implemented_scope: Option<&str>,
) -> Vec<String> {
    let mut findings = Vec::new();
    let Some((last_version, _, last_carries)) = rows.last() else {
        return findings;
    };

    if let Some(last_reconciled) = last_reconciled {
        if last_version != last_reconciled {
            findings.push(format!(
                "RELEASE TABLE: {RELEASE_TABLE_PATH}'s last row is `{last_version}`, but the apex \
                 block's last reconciled release is `{last_reconciled}`"
            ));
        }
    }

    let mut previous_max: Option<u32> = None;
    for (version, _, carries) in rows {
        let Some(max) = max_scope_number(carries) else {
            findings.push(format!(
                "RELEASE TABLE: {RELEASE_TABLE_PATH}'s `Carries RFCs` cell for `{version}` has no \
                 number to read: `{carries}`"
            ));
            continue;
        };
        if let Some(previous) = previous_max {
            if max < previous {
                findings.push(format!(
                    "RELEASE TABLE: {RELEASE_TABLE_PATH}'s `Carries RFCs` column decreases at \
                     `{version}` ({max} after {previous})"
                ));
            }
        }
        previous_max = Some(max);
    }

    if let (Some(last_max), Some(scope)) = (max_scope_number(last_carries), implemented_scope) {
        if let Some(scope_max) = max_scope_number(scope) {
            if last_max > scope_max {
                findings.push(format!(
                    "RELEASE TABLE: {RELEASE_TABLE_PATH}'s last row claims RFCs up to {last_max}, \
                     which exceeds the apex block's implemented scope maximum {scope_max}"
                ));
            }
        }
    }
    findings
}

/// The two literals a `released` version's status line's final
/// `"; "`-separated clause must equal — read as the clause, never searched
/// for as a substring, because `CHANGELOG_NOT_PUBLISHED` contains
/// `CHANGELOG_PUBLISHED` (architect review 119 F1: the substring form
/// admits an unpublished release as published).
const CHANGELOG_PUBLISHED: &str = "published to crates.io";
const CHANGELOG_NOT_PUBLISHED: &str = "not published to crates.io";

/// A `released` version's publication verdict, read from its status
/// line's final clause (after the last `"; "`) and compared for equality
/// against the two literals above. `Err` when that clause is neither —
/// fail closed, naming the version and what its line says, rather than
/// silently defaulting to "not published."
pub(crate) fn is_published(changelog: &str, version: &str) -> Result<bool, String> {
    let line = changelog_status_line_value(changelog, version).ok_or_else(|| {
        format!("`{version}` is released but has no status line to read a publication clause from")
    })?;
    let clause = line.rsplit("; ").next().unwrap_or(line).trim();
    match clause {
        CHANGELOG_PUBLISHED => Ok(true),
        CHANGELOG_NOT_PUBLISHED => Ok(false),
        other => Err(format!(
            "`{version}`'s status line's final clause is neither `{CHANGELOG_PUBLISHED}` nor \
             `{CHANGELOG_NOT_PUBLISHED}`: `{other}`"
        )),
    }
}

/// The newest (by `parse_version_triple`) version `CHANGELOG.md` marks
/// `released`, triple and string together so a caller can both compare
/// and name it. **Not the helper to reach for when "published" is not
/// the question.** `newest_published_version` below requires
/// `is_published` as well as `released`, so a release that is distributed
/// but not yet published — a normal, disclosed state (`CHANGELOG.md`'s
/// own "Two words, two facts" paragraph; review 118 F3) — makes that
/// function report an *older* version than this one. A caller asking
/// "what is the newest version the project has released" (0.32.0 slice A
/// / `post-0.31.0-scope/implementation-handoff.md` §2) must use this one:
/// using `newest_published_version` there would reintroduce, one level
/// down, the exact failure the caller exists to catch — an older
/// yardstick standing in for the current one.
fn newest_released_version(changelog: &str) -> Option<((u32, u32, u32), String)> {
    changelog_heading_versions(changelog)
        .into_iter()
        .filter(|version| {
            parse_changelog_release_status(changelog, version)
                .map(|status| status == "released")
                .unwrap_or(false)
        })
        .filter_map(|version| parse_version_triple(&version).map(|triple| (triple, version)))
        .max()
}

/// The newest (by `parse_version_triple`) *released* version whose
/// publication clause is `published to crates.io` — published and
/// released are independent (review 118 F3): a release can be
/// distributed and never published, and `CHANGELOG.md` is the record of
/// which. Release 0.27.2 I3: a prior version of this comment hardcoded a
/// tally here ("five of this project's own releases..."), the same claim
/// `release_gate/package.rs`'s deleted sentence made, and for the same
/// reason it went false at the next release distributed and not
/// published. No gate holds this comment and it reaches no user, but the
/// fix is the same: state the invariant, not a count nothing updates.
/// The second return
/// value is any fail-closed finding `is_published` raised along the way;
/// every one of the released entries in the committed tree carries one of
/// the two literals, so this is unreachable there and is exercised only by
/// a unit test (RFC 052 corrections §1.1).
pub(crate) fn newest_published_version(changelog: &str) -> (Option<String>, Vec<String>) {
    let mut findings = Vec::new();
    let newest = changelog_heading_versions(changelog)
        .into_iter()
        .filter(|version| {
            parse_changelog_release_status(changelog, version)
                .map(|status| status == "released")
                .unwrap_or(false)
        })
        .filter_map(|version| match is_published(changelog, &version) {
            Ok(true) => parse_version_triple(&version).map(|triple| (triple, version)),
            Ok(false) => None,
            Err(reason) => {
                findings.push(format!("RELEASE TABLE: {reason}"));
                None
            }
        })
        .max()
        .map(|(_, version)| version);
    (newest, findings)
}

/// The `**What is on crates.io.**` paragraph's text, up to the next blank
/// line.
fn crates_io_paragraph(source: &str) -> Option<&str> {
    let (_, after) = source.split_once("**What is on crates.io.**")?;
    Some(match after.find("\n\n") {
        Some(end) => &after[..end],
        None => after,
    })
}

/// Clause 5's version check: the paragraph's own lead sentence must *state*
/// the newest published version, never merely mention it (0.29.0 item B1,
/// F23). A bare substring containment check is satisfied by any mention
/// anywhere in a paragraph that deliberately names several recent releases
/// — measured during `0.28.0`'s F20 proof: with the lead sentence reverted
/// to `0.27.0`, that containment check still passed, because `0.27.0` is
/// also named later in the same paragraph as an unrelated aside (a
/// dependent crate's unchanged-compilation note). The same correction
/// `is_published` already carries for `CHANGELOG.md`'s status line: the
/// value is read from the specific clause that makes the claim, not
/// searched for as a substring of the whole text.
fn paragraph_states_newest_published(paragraph: &str, newest_published: &str) -> bool {
    const LEAD: &str = "The newest published version of every Loeres crate is `";
    paragraph
        .find(LEAD)
        .map(|start| &paragraph[start + LEAD.len()..])
        .is_some_and(|after| after.starts_with(&format!("{newest_published}`,")))
}

/// Clause 5: the crates.io paragraph names the newest *published* version
/// (not `last_reconciled`) and that version's own row's `Carries RFCs`.
/// `newest_published` is the caller's single, already-computed call to
/// `newest_published_version` (RFC 060 S2) — this function must not call
/// it again, which would duplicate `is_published`'s fail-closed findings.
fn release_table_crates_io_paragraph(
    specifications: &str,
    rows: &[(String, String, String)],
    newest_published: Option<&str>,
) -> Vec<String> {
    let mut findings = Vec::new();
    let Some(newest_published) = newest_published else {
        findings
            .push("RELEASE TABLE: CHANGELOG.md names no version published to crates.io".to_owned());
        return findings;
    };
    let Some((_, _, carries)) = rows.iter().find(|(v, _, _)| v.as_str() == newest_published) else {
        findings.push(format!(
            "RELEASE TABLE: `{newest_published}` is the newest version CHANGELOG.md marks \
             published to crates.io, but {RELEASE_TABLE_PATH}'s table has no row for it"
        ));
        return findings;
    };
    let Some(paragraph) = crates_io_paragraph(specifications) else {
        findings.push(format!(
            "RELEASE TABLE: {RELEASE_TABLE_PATH} has no `What is on crates.io.` paragraph to check"
        ));
        return findings;
    };
    if !paragraph_states_newest_published(paragraph, newest_published) {
        findings.push(format!(
            "RELEASE TABLE: the `What is on crates.io.` paragraph in {RELEASE_TABLE_PATH} must \
             open with `The newest published version of every Loeres crate is \
             `{newest_published}`,`, the newest version CHANGELOG.md marks published to \
             crates.io — not merely mention it elsewhere in the paragraph"
        ));
    }
    if !paragraph.contains(&format!("RFCs {carries}")) {
        findings.push(format!(
            "RELEASE TABLE: the `What is on crates.io.` paragraph in {RELEASE_TABLE_PATH} must \
             state `RFCs {carries}`, matching `{newest_published}`'s own row"
        ));
    }
    findings
}

/// The `**What a version number meant before 2026-12-19.**` paragraph's
/// text, up to the next blank line.
fn patch_test_paragraph(source: &str) -> Option<&str> {
    let (_, after) = source.split_once("**What a version number meant before 2026-12-19.**")?;
    Some(match after.find("\n\n") {
        Some(end) => &after[..end],
        None => after,
    })
}

/// Repair handoff S4: `docs/src/development.md`'s "What a patch means, and
/// what this table got wrong until 2026-12-19" section corrects the test
/// releases before that date were numbered under, but the correction was
/// recorded only there -- maintainer-facing. Nothing a user reads said it,
/// though a version number is the most-read signal this project emits.
/// Gated beside clause 5 (`release_table_crates_io_paragraph`) because a
/// paragraph of prose with no gate is the exact defect class RFC 047
/// property **B** exists for, and this release is about checks that did
/// not check what they claimed.
fn release_table_patch_test_paragraph(specifications: &str) -> Vec<String> {
    let mut findings = Vec::new();
    let Some(paragraph) = patch_test_paragraph(specifications) else {
        findings.push(format!(
            "RELEASE TABLE: {RELEASE_TABLE_PATH} has no `What a version number meant before \
             2026-12-19.` paragraph"
        ));
        return findings;
    };
    for needed in ["0.31.1", "0.21.1", "0.6.3", "2026-12-19"] {
        if !paragraph.contains(needed) {
            findings.push(format!(
                "RELEASE TABLE: the `What a version number meant before 2026-12-19.` paragraph \
                 in {RELEASE_TABLE_PATH} must name `{needed}`"
            ));
        }
    }
    findings
}

/// RFC 049 S4's predicate, as a pure function over strings so every branch
/// can be exercised on literals (architect review 113 F5: an unexercised
/// branch is how a predicate goes vacuous). A wildcard site is reported
/// instead of a clause-1 mismatch against it — the wildcard is the defect;
/// comparing a wildcard's literal text to a specific minor would just add a
/// second, redundant message for the one broken line.
fn readme_requirement_findings(
    path: &str,
    readme: &str,
    expected_minor: Option<&str>,
) -> Vec<String> {
    let mut findings = Vec::new();
    for (line, crate_name, value) in requirement_sites(readme) {
        if crate_name == "version" {
            findings.push(format!(
                "README VERSION: {path}:{line} a `version = ...` line with no crate name \
                 before it is not a shape this assertion reads"
            ));
            continue;
        }
        if is_wildcard_requirement(value) {
            findings.push(format!(
                "README VERSION: {path}:{line} `{crate_name}` must not advertise a wildcard \
                 requirement (found `{value}`)"
            ));
            continue;
        }
        if let Some(expected_minor) = expected_minor {
            if value != expected_minor {
                findings.push(format!(
                    "README VERSION: {path}:{line} `{crate_name}` requires `{value}`, expected \
                     the newest published minor `{expected_minor}`"
                ));
            }
        }
    }
    findings
}

/// Every `version = "…"` line inside a ` ```toml ` fence, as
/// `(1-based line number, identifier before the line's first '=', the
/// quoted value)`. The identifier is the crate name for an ordinary site
/// (`crate = { version = "…" }`) and the literal `version` for the
/// `[dependencies.<crate>]` form, which `readme_requirement_findings`
/// reports rather than silently skips (RFC 049 §4.2).
fn requirement_sites(source: &str) -> Vec<(usize, &str, &str)> {
    let mut sites = Vec::new();
    let mut in_fence = false;
    for (index, line) in source.lines().enumerate() {
        match line.trim() {
            "```toml" => {
                in_fence = true;
                continue;
            }
            "```" => {
                in_fence = false;
                continue;
            }
            _ => {}
        }
        if !in_fence {
            continue;
        }
        let Some(value) = requirement_value(line) else {
            continue;
        };
        let Some(equals) = line.find('=') else {
            continue;
        };
        sites.push((index + 1, line[..equals].trim(), value));
    }
    sites
}

/// The quoted value of a `version = "…"` occurrence on one line, or `None`
/// if the line does not contain the literal `version` followed by `=` and a
/// double-quoted string.
fn requirement_value(line: &str) -> Option<&str> {
    let (_, after_version) = line.split_once("version")?;
    let after_eq = after_version.trim_start().strip_prefix('=')?.trim_start();
    let (value, _) = after_eq.strip_prefix('"')?.split_once('"')?;
    Some(value)
}

/// `deny.toml:49`'s own rule (`wildcards = "deny"`), applied to a version
/// requirement string: a `*`, or any dot-separated component equal to `x` or
/// `X`.
fn is_wildcard_requirement(value: &str) -> bool {
    value.contains('*') || value.split('.').any(|part| part.eq_ignore_ascii_case("x"))
}

fn bounded_value(source: &str, prefix: &str, suffix: &str) -> Option<String> {
    let (_, after_prefix) = source.split_once(prefix)?;
    let (value, _) = after_prefix.split_once(suffix)?;
    if value.is_empty() {
        None
    } else {
        Some(value.to_owned())
    }
}

/// RFC 038 §2.3: every example under `examples/` carries a `README.md`, is
/// named in both the root `README.md` table and `examples/README.md`, and —
/// for a worked problem — that README's problem paragraph is the second
/// paragraph structurally extracted from its `src/main.rs`.
///
/// Amendment 1 drops the `README-EXAMPLE-BEGIN`/`END` marker mechanism
/// originally specified for this: inside a `//!` block a bare marker-comment
/// line contributes nothing to rustdoc, so the paragraphs either side of it
/// would silently merge in the rendered documentation, and `doc-build`'s
/// `-D warnings` would not necessarily catch the merge. Structural extraction
/// needs no source edit at all.
#[derive(Clone, Copy, PartialEq, Eq)]
enum ExampleCategory {
    WorkedProblem,
    ApiArtifact,
}

const EXAMPLE_REGISTRY: &[(&str, ExampleCategory)] = &[
    ("device-mpc-step", ExampleCategory::WorkedProblem),
    ("device-box-pfo", ExampleCategory::ApiArtifact),
    ("cluster-capacity-dispatch", ExampleCategory::WorkedProblem),
    ("cluster-qp-constrained", ExampleCategory::ApiArtifact),
    ("cluster-batch-solve", ExampleCategory::ApiArtifact),
    ("cluster-counted-work", ExampleCategory::WorkedProblem),
];

/// RFC 053: the single, non-RFC definition of RFC 047's phases. Not in
/// `APEX_DOCS` and carries no apex currency block — it makes no release
/// or scope claim.
const DESTINATION_SEQUENCE_PATH: &str = "rfcs/destination-sequence.md";

/// The three state literals, checked by equality on the trimmed value,
/// never `contains` — `unscheduled` contains `scheduled`, which is how
/// RFC 052's clause 5 shipped a defect past its own gate (architect
/// review 119 F1), and the literals here are pairwise non-substrings as a
/// second line of defence.
const PHASE_STATES: &[&str] = &["deferred", "scheduled", "shipped"];

/// One phase's own held fields, parsed from `rfcs/destination-sequence.md`.
#[derive(Debug, Clone, PartialEq, Eq)]
struct DestinationPhase {
    numeral: String,
    state: String,
    rfcs: Vec<String>,
}

/// Parse `rfcs/destination-sequence.md`'s `## Phase <roman> — <title>`
/// sections into their own `**State.**` and `**RFCs.**` fields. Pure over
/// the file's own text so every branch is exercisable on literals.
fn parse_destination_phases(source: &str) -> Vec<DestinationPhase> {
    let mut phases = Vec::new();
    let mut current: Option<DestinationPhase> = None;
    for line in source.lines() {
        if let Some(rest) = line.strip_prefix("## Phase ") {
            if let Some(phase) = current.take() {
                phases.push(phase);
            }
            let numeral = rest.split_whitespace().next().unwrap_or("").to_owned();
            current = Some(DestinationPhase {
                numeral,
                state: String::new(),
                rfcs: Vec::new(),
            });
            continue;
        }
        let Some(phase) = current.as_mut() else {
            continue;
        };
        if let Some(value) = line.strip_prefix("**State.**") {
            phase.state = value.trim().to_owned();
        } else if let Some(value) = line.strip_prefix("**RFCs.**") {
            let value = value.trim();
            if value != "—" {
                phase.rfcs = value.split(',').map(|s| s.trim().to_owned()).collect();
            }
        }
    }
    if let Some(phase) = current.take() {
        phases.push(phase);
    }
    phases
}

/// Every `Phase <roman-run>` reference on a line already passed through
/// `mask_code_spans` — a maximal run of `IVXLCDM` characters immediately
/// after the literal `"Phase "`, non-empty, and followed by a word
/// boundary, so `Phase IV9` is not read as `Phase IV` and arabic
/// `Phase 0`-`3` never match at all (RFC 053 S3 clause 1). This is a
/// roman-numeral *run*, not an enumeration of defined phases: a future
/// `Phase VII` is matched here and only fails later, for want of a
/// definition, which is the point.
fn phase_references(line: &str) -> Vec<&str> {
    let mut found = Vec::new();
    for (pos, _) in line.match_indices("Phase ") {
        let start = pos + "Phase ".len();
        let tail = &line[start..];
        let end = tail
            .find(|c: char| !"IVXLCDM".contains(c))
            .unwrap_or(tail.len());
        if end == 0 {
            continue;
        }
        let boundary = tail[end..]
            .chars()
            .next()
            .is_none_or(|c| !c.is_alphanumeric());
        if boundary {
            found.push(&tail[..end]);
        }
    }
    found
}

/// Clause 1: every roman-numeral phase reference, in every file
/// `collect_md` finds, resolves to a phase `defined` names. One finding
/// per undefined phase, naming every site it is cited from — not one
/// finding per occurrence, which is architect review 119 F3's mistake
/// repeated (a renamed table header produced twelve findings for one
/// cause). Historical documents are in scope by design: the point is that
/// `rfcs/done/049-…:188`'s reference resolves, and exempting `done/`
/// would exempt the citations that motivated this RFC.
fn phase_reference_findings(
    files: &[(PathBuf, String)],
    defined: &BTreeSet<String>,
) -> Vec<String> {
    let mut sites: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for (path, source) in files {
        for (index, line) in source.lines().enumerate() {
            let masked = mask_code_spans(line);
            for numeral in phase_references(&masked) {
                if !defined.contains(numeral) {
                    sites.entry(numeral.to_owned()).or_default().push(format!(
                        "{}:{}",
                        path.display(),
                        index + 1
                    ));
                }
            }
        }
    }
    sites
        .into_iter()
        .map(|(numeral, cited_at)| {
            format!(
                "PHASE REFERENCE: `Phase {numeral}` is not defined in \
                 {DESTINATION_SEQUENCE_PATH}; cited at {}",
                cited_at.join(", ")
            )
        })
        .collect()
}

/// Clause 2: every phase's `State.` equals one of `PHASE_STATES`, by
/// equality on the trimmed value, failing closed on anything else —
/// `unscheduled` included.
fn phase_state_findings(phases: &[DestinationPhase]) -> Vec<String> {
    phases
        .iter()
        .filter(|phase| !PHASE_STATES.contains(&phase.state.as_str()))
        .map(|phase| {
            format!(
                "PHASE STATE: {DESTINATION_SEQUENCE_PATH}'s Phase {} state `{}` is not one of \
                 {PHASE_STATES:?}",
                phase.numeral, phase.state
            )
        })
        .collect()
}

/// Clause 3 (RFC 053 Amendment 2, 0.29.0 item C; Amendment 3): a `shipped`
/// phase names at least one RFC and every RFC it names resolves to a file
/// in `rfcs/done/`; a `scheduled` phase names at least one RFC, **every**
/// named RFC resolves to a file somewhere under `rfcs/` (Amendment 3 --
/// previously unchecked, so `**RFCs.** 099` passed), and **at least one**
/// named RFC does not yet resolve under `rfcs/done/` specifically — a
/// part-landed phase is read off its own `RFCs.` field instead of carried
/// in prose that can go stale (F21, `rfcs/handoffs/release-0.28.0/cut-plan.md`
/// §6.1). `deferred` stays entirely unconstrained, deliberately: it asserts
/// nothing about what landed, and Phases IV, V and VI must not start
/// failing the moment this branch lands. `done_numbers` and `all_numbers`
/// are both read by `numbered_rfc_file`'s own filename grammar (RFC 053
/// asks whether an RFC's *file* is present, a narrower question than
/// `implemented_scope`'s rendered range), not re-derived from that range.
fn phase_rfc_findings(
    phases: &[DestinationPhase],
    done_numbers: &BTreeSet<u32>,
    all_numbers: &BTreeSet<u32>,
) -> Vec<String> {
    let mut findings = Vec::new();
    for phase in phases {
        match phase.state.as_str() {
            "shipped" => {
                if phase.rfcs.is_empty() {
                    findings.push(format!(
                        "PHASE STATE: {DESTINATION_SEQUENCE_PATH}'s Phase {} is `shipped` but \
                         names no RFC",
                        phase.numeral
                    ));
                    continue;
                }
                for rfc in &phase.rfcs {
                    let resolves = rfc
                        .parse::<u32>()
                        .is_ok_and(|number| done_numbers.contains(&number));
                    if !resolves {
                        findings.push(format!(
                            "PHASE STATE: {DESTINATION_SEQUENCE_PATH}'s Phase {} is `shipped` \
                             but names RFC {rfc}, which does not resolve to a file in \
                             rfcs/done/",
                            phase.numeral
                        ));
                    }
                }
            }
            "scheduled" => {
                if phase.rfcs.is_empty() {
                    findings.push(format!(
                        "PHASE STATE: {DESTINATION_SEQUENCE_PATH}'s Phase {} is `scheduled` but \
                         names no RFC",
                        phase.numeral
                    ));
                    continue;
                }
                for rfc in &phase.rfcs {
                    let resolves = rfc
                        .parse::<u32>()
                        .is_ok_and(|number| all_numbers.contains(&number));
                    if !resolves {
                        findings.push(format!(
                            "PHASE STATE: {DESTINATION_SEQUENCE_PATH}'s Phase {} is \
                             `scheduled` but names RFC {rfc}, which does not resolve to a \
                             file under rfcs/",
                            phase.numeral
                        ));
                    }
                }
                let all_resolved = phase.rfcs.iter().all(|rfc| {
                    rfc.parse::<u32>()
                        .is_ok_and(|number| done_numbers.contains(&number))
                });
                if all_resolved {
                    findings.push(format!(
                        "PHASE STATE: {DESTINATION_SEQUENCE_PATH}'s Phase {} is `scheduled`, \
                         but every RFC it names already resolves to a file in rfcs/done/; it \
                         should be `shipped`",
                        phase.numeral
                    ));
                }
            }
            _ => {}
        }
    }
    findings
}

/// A roman numeral's integer value, or `None` if `numeral` is not one
/// this gate can read — Amendment 1 clause 4 treats that as its own
/// finding, not a silent skip. Lenient (additive/subtractive), not a
/// strict-grammar validator: this file's numerals are small and few, and
/// the clause's job is contiguity, not roman-numeral orthography.
fn roman_value(numeral: &str) -> Option<u32> {
    const VALUES: &[(char, u32)] = &[
        ('I', 1),
        ('V', 5),
        ('X', 10),
        ('L', 50),
        ('C', 100),
        ('D', 500),
        ('M', 1000),
    ];
    let value_of = |c: char| VALUES.iter().find(|&&(ch, _)| ch == c).map(|&(_, v)| v);
    let chars: Vec<char> = numeral.chars().collect();
    if chars.is_empty() {
        return None;
    }
    let mut total: u32 = 0;
    let mut i = 0;
    while i < chars.len() {
        let current = value_of(chars[i])?;
        if i + 1 < chars.len() {
            let next = value_of(chars[i + 1])?;
            if current < next {
                total += next - current;
                i += 2;
                continue;
            }
        }
        total += current;
        i += 1;
    }
    (total > 0).then_some(total)
}

/// The roman-numeral text for a small positive integer — `roman_value`'s
/// inverse, used only to name a missing numeral in a finding.
fn render_roman(mut value: u32) -> String {
    const NUMERALS: &[(u32, &str)] = &[
        (1000, "M"),
        (900, "CM"),
        (500, "D"),
        (400, "CD"),
        (100, "C"),
        (90, "XC"),
        (50, "L"),
        (40, "XL"),
        (10, "X"),
        (9, "IX"),
        (5, "V"),
        (4, "IV"),
        (1, "I"),
    ];
    let mut out = String::new();
    for &(n, symbol) in NUMERALS {
        while value >= n {
            out.push_str(symbol);
            value -= n;
        }
    }
    out
}

/// Clause 4 (Amendment 1): `rfcs/destination-sequence.md`'s phase
/// numerals form a duplicate-free, contiguous roman sequence starting at
/// I — I, II, … N — with no gap and no numeral defined twice. Clause 1
/// cannot promise a deleted phase is caught, because every phase heading
/// cites its own phase; the protection for Phases IV and VI, which no
/// other tracked document names in the singular, comes only from this
/// clause. One finding per defect, not per phase (review 119 F3): a
/// duplicate is one finding naming it. Contiguity is checked as a single
/// comparison — the highest numeral present against how many distinct
/// numerals are defined — rather than enumerated numeral by numeral
/// (review 123 F1: a stray four-digit numeral, `M`, once enumerated 994
/// individually-true findings for one cause); on a mismatch, one finding
/// names the highest numeral present and the lowest missing one, the
/// only numeral a reader needs to act on.
fn phase_numeral_sequence_findings(phases: &[DestinationPhase]) -> Vec<String> {
    let mut findings = Vec::new();
    let mut seen: BTreeMap<u32, Vec<String>> = BTreeMap::new();
    for phase in phases {
        let Some(value) = roman_value(&phase.numeral) else {
            findings.push(format!(
                "PHASE STATE: {DESTINATION_SEQUENCE_PATH}'s Phase {} numeral is not a roman \
                 numeral this gate can read",
                phase.numeral
            ));
            continue;
        };
        seen.entry(value).or_default().push(phase.numeral.clone());
    }
    for numerals in seen.values() {
        if numerals.len() > 1 {
            findings.push(format!(
                "PHASE STATE: {DESTINATION_SEQUENCE_PATH} defines Phase {} more than once",
                numerals[0]
            ));
        }
    }
    if let Some(&max) = seen.keys().max() {
        let distinct_count = seen.len() as u32;
        if max != distinct_count {
            let lowest_missing = (1..=max)
                .find(|value| !seen.contains_key(value))
                .expect("max != distinct_count implies a gap exists at or below max");
            findings.push(format!(
                "PHASE STATE: {DESTINATION_SEQUENCE_PATH} defines {distinct_count} phase(s) up \
                 to Phase {}, but Phase {} is missing; the sequence must be contiguous from I",
                render_roman(max),
                render_roman(lowest_missing)
            ));
        }
    }
    findings
}

/// A `done/` RFC's own `**Governing scoping.**` field, with every line it
/// spans joined by a single space before any matching happens — the only
/// field of this shape in the tree, RFC 058's, wraps the phase numeral
/// onto its second line, and a line-at-a-time matcher would find nothing
/// here and pass while asserting nothing (release 0.27.2 I1 item 3).
fn governing_scoping_field(source: &str) -> Option<String> {
    let start = source.find("**Governing scoping.**")?;
    let rest = &source[start..];
    let end = rest.find("\n\n").unwrap_or(rest.len());
    Some(rest[..end].replace('\n', " "))
}

/// Every phase numeral a `Governing scoping` field names, via the same
/// `Phase <roman-run>` reading `phase_references` already uses elsewhere
/// in this file — only when the field also cites
/// `rfcs/destination-sequence.md` by its own path, matching release
/// 0.27.2 I1's own conjunction ("names `rfcs/destination-sequence.md`
/// *and* a phase numeral"), so an RFC that mentions a phase in some other
/// sense (RFC 049's "RFC 047 **Phase I**", with no citation of the
/// sequence file in the same field) is not pulled into scope.
fn governing_scoping_phase_numerals(field: &str) -> Vec<String> {
    if !field.contains(DESTINATION_SEQUENCE_PATH) {
        return Vec::new();
    }
    phase_references(field)
        .into_iter()
        .map(str::to_owned)
        .collect()
}

/// Release 0.27.2 I1: the reverse direction of `phase_rfc_findings`, and
/// deliberately not limited to `shipped` phases — a phase that
/// *understates* what landed (`deferred`/`scheduled` claiming nothing)
/// is exactly what `phase_rfc_findings`'s `shipped`-only early return
/// cannot see, which is how `rfcs/destination-sequence.md` Phase III sat
/// for two releases naming no RFC while RFC 058's own `Governing
/// scoping` field reported landing three of its four elements. One
/// finding per `(rfc, phase)` cause, naming the RFC's path, the phase
/// numeral, and what that phase's `RFCs.` field actually holds.
///
/// **Coverage, measured rather than assumed from the handoff that scoped
/// this:** of the **27** `rfcs/done/` files carrying a `Governing
/// scoping` field, **four** name `rfcs/destination-sequence.md` and a
/// phase numeral in that field — RFC 054 (`Phase II`), RFC 058 (`Phase
/// III`), RFC 064 (`Phase III`) and RFC 066 (`Phase IV` **and** `Phase
/// VI`, the first field to name two) — not the one the scoping handoff's
/// own fact table stated before this was implemented. The figures were
/// `24` and `two` when this was written and both had gone stale by two
/// releases; the companion unit test pins the count, which is what
/// forced them to be re-measured at the `0.30.0` cut rather than read
/// off this comment. An RFC that takes a phase's work without declaring
/// it in `Governing scoping` stays invisible to this check, because
/// nothing connects them; this does not assert "all phase claims are now
/// asserted."
///
/// Architect review 151 N2: there is a second invisible class, and it is
/// the reason the figure above is "two of the three declarations in the
/// tree" rather than simply "two". RFC 049 *does* name a phase in its
/// `Governing scoping` field — "RFC 047 **Phase I**" — but cites no path,
/// so `governing_scoping_phase_numerals`'s conjunction excludes it by
/// design; see that function's own comment. Phase I already names 049
/// back, so nothing is wrong today.
fn governing_scoping_findings(
    files: &[(PathBuf, String)],
    phases: &[DestinationPhase],
) -> Vec<String> {
    let mut findings = Vec::new();
    for (path, source) in files {
        if !is_under_rfcs_done(path) {
            continue;
        }
        let Some(number) = path
            .file_name()
            .and_then(|name| name.to_str())
            .and_then(numbered_rfc_file)
        else {
            continue;
        };
        let Some(field) = governing_scoping_field(source) else {
            continue;
        };
        // A field can name the same phase more than once in its own prose
        // (RFC 058's does, twice) — one cause, one finding, not one per
        // occurrence (architect review 123 F1's precedent).
        let numerals: BTreeSet<String> = governing_scoping_phase_numerals(&field)
            .into_iter()
            .collect();
        for numeral in numerals {
            let phase = phases.iter().find(|phase| phase.numeral == numeral);
            // Numeric comparison, not string equality: the `RFCs.` field
            // keeps the file name's leading zero ("054"), which
            // `numbered_rfc_file`'s `u32` does not.
            let names_it = phase
                .is_some_and(|phase| phase.rfcs.iter().any(|r| r.parse::<u32>() == Ok(number)));
            if names_it {
                continue;
            }
            let rfcs_field = match phase {
                Some(phase) if !phase.rfcs.is_empty() => phase.rfcs.join(", "),
                Some(_) => "—".to_owned(),
                None => "no such phase".to_owned(),
            };
            findings.push(format!(
                "GOVERNING SCOPING: {}'s Governing scoping field names Phase {numeral}, but \
                 {DESTINATION_SEQUENCE_PATH}'s Phase {numeral} RFCs field holds `{rfcs_field}`, \
                 not {number}",
                path.display()
            ));
        }
    }
    findings
}

/// The RFC numbers present as files under `rfcs/done/`, by file name
/// alone. A non-`NNN-slug.md` name is skipped silently here rather than
/// reported: `implemented_scope` already reports that defect as its own
/// `RFC SCOPE` finding, and reporting it a second time from here would be
/// architect review 119 F4's mistake again (the same cause, found twice).
fn done_rfc_numbers(errors: &mut Vec<String>) -> Option<BTreeSet<u32>> {
    let entries = match fs::read_dir(Path::new("rfcs").join("done")) {
        Ok(entries) => entries,
        Err(error) => {
            errors.push(format!("PHASE STATE: cannot read rfcs/done: {error}"));
            return None;
        }
    };
    let mut numbers = BTreeSet::new();
    for entry in entries.flatten() {
        let name = entry.file_name();
        let Some(name) = name.to_str() else {
            continue;
        };
        if let Some(number) = numbered_rfc_file(name) {
            numbers.insert(number);
        }
    }
    Some(numbers)
}

/// The RFC numbers present as files under any of `RFC_DIRS`
/// (`proposed`, `accepted`, `done`, `archive`) -- "does this RFC exist
/// anywhere in the lifecycle" rather than `done_rfc_numbers`'s narrower
/// "has it shipped". RFC 053 Amendment 3: a `scheduled` phase may name an
/// RFC that is merely authorized, so `done_rfc_numbers` is the wrong set
/// to check it against -- a `scheduled` RFC in `rfcs/accepted/` would
/// otherwise read as nonexistent. A missing folder is its own finding,
/// same shape as `done_rfc_numbers`', not folded into the others.
fn all_rfc_numbers(errors: &mut Vec<String>) -> Option<BTreeSet<u32>> {
    let mut numbers = BTreeSet::new();
    for folder in RFC_DIRS {
        let entries = match fs::read_dir(Path::new("rfcs").join(folder)) {
            Ok(entries) => entries,
            Err(error) => {
                errors.push(format!("PHASE STATE: cannot read rfcs/{folder}: {error}"));
                return None;
            }
        };
        for entry in entries.flatten() {
            let name = entry.file_name();
            let Some(name) = name.to_str() else {
                continue;
            };
            if let Some(number) = numbered_rfc_file(name) {
                numbers.insert(number);
            }
        }
    }
    Some(numbers)
}

/// RFC 074 §4 / implementation-handoff S1: a citation of the form
/// `<path>.{md,rs,toml,yml,lock}:<line>` (optionally `-<line>`) is a line
/// number into a prose document — exactly the form
/// `docs/src/documentation-convention.md` §4 says a citation must not take,
/// and the shape `D11`'s retirement showed reading as closed after an edit
/// moved the line it named. Four legitimate uses are known (RFC 074 §4's
/// table) and each gets a registry row rather than a rule shape, so the
/// next one is an edit somebody has to justify, not a silent exception.
///
/// The fifth row is `D12`'s, decided by measurement rather than carried
/// from the RFC: `rfcs/deferral-register.md`'s `D12` row still reads
/// *"Restated by count because the previous list named `CHANGELOG.md:26`
/// at 103"* — the citation is reproduced as the record of why the check
/// changed, the same shape as `D6`'s, so it is registered rather than
/// deleted.
const CITATION_FORM_REGISTRY: &[(&str, &str, &str)] = &[
    (
        "docs/src/documentation-convention.md",
        "development.md:482",
        "§4's own counter-example -- the form the rule forbids, quoted as what not to write",
    ),
    (
        "rfcs/deferral-register.md",
        "rfcs/handoffs/release-0.29.1/philosophy-test.md:134",
        "`D13` reproduces the line number `review-evidence` prints, so the row matches the \
         finding a reader sees",
    ),
    (
        "rfcs/deferral-register.md",
        "rfcs/handoffs/release-0.29.1/scope-and-decision-points.md:306",
        "the second of the same pair",
    ),
    (
        "rfcs/deferral-register.md",
        "xtask/src/checks/doc_currency.rs:1110-1122",
        "`D6`'s superseded citation, kept as the record of a correction",
    ),
    (
        "rfcs/deferral-register.md",
        "CHANGELOG.md:26",
        "`D12`'s superseded citation, kept as the record of why the check changed from a line \
         number to a count",
    ),
];

const CITATION_FORM_EXTENSIONS: &[&str] = &[".md", ".rs", ".toml", ".yml", ".lock"];

fn is_citation_path_char(c: char) -> bool {
    c.is_ascii_alphanumeric() || matches!(c, '/' | '.' | '-' | '_')
}

/// Every substring of `text` matching `<path>.{md,rs,toml,yml,lock}:<line>`
/// (optionally `-<line>`), in order of appearance. A pure scanner rather than
/// a regex -- this workspace carries no regex dependency, and the shape is a
/// literal one: an extension immediately followed by `:` and a digit run,
/// backtracked to the start of the contiguous path-character run that
/// precedes it, so a leading backtick or parenthesis in the surrounding
/// prose is never swallowed into the citation.
fn line_citations_in(text: &str) -> Vec<String> {
    let mut citations = Vec::new();
    let mut search_from = 0;
    while let Some(colon_offset) = text[search_from..].find(':') {
        let colon = search_from + colon_offset;
        let before = &text[..colon];
        let Some(extension) = CITATION_FORM_EXTENSIONS
            .iter()
            .find(|extension| before.ends_with(*extension))
        else {
            search_from = colon + 1;
            continue;
        };
        let after = &text[colon + 1..];
        let first_run = after.bytes().take_while(u8::is_ascii_digit).count();
        if first_run == 0 {
            search_from = colon + 1;
            continue;
        }
        let mut end = colon + 1 + first_run;
        if text[end..].starts_with('-') {
            let second_run = text[end + 1..]
                .bytes()
                .take_while(u8::is_ascii_digit)
                .count();
            if second_run > 0 {
                end += 1 + second_run;
            }
        }
        let path_start = before
            .char_indices()
            .rev()
            .take_while(|&(_, c)| is_citation_path_char(c))
            .last()
            .map_or(colon - extension.len(), |(index, _)| index);
        citations.push(text[path_start..end].to_owned());
        search_from = end;
    }
    citations
}

/// RFC 074 §4's predicate, as a pure function of `(document, text,
/// registry)` so every clause is unit-testable without touching the
/// filesystem — the same reason `changelog_version_link_findings` is pure.
fn citation_form_findings(
    document: &str,
    text: &str,
    registry: &[(&str, &str, &str)],
) -> Vec<String> {
    line_citations_in(text)
        .into_iter()
        .filter(|citation| {
            !registry
                .iter()
                .any(|(doc, cited, _)| *doc == document && cited == citation)
        })
        .map(|citation| {
            format!(
                "CITATION FORM: {document} cites `{citation}`, a line number into a prose \
                 document rather than a section or symbol (documentation-convention.md §4), \
                 and it is not in the citation-form registry"
            )
        })
        .collect()
}

/// RFC 074, Design approval item 3: "the unreleased entry" is the text
/// above the first dated `## [x.y.z] —` heading whose status line is not
/// `unreleased` — released entries are records and out of scope, and that
/// boundary moves at every release. Pure function of `source` so the
/// boundary itself, the clause with no natural fixture, is directly
/// testable.
fn changelog_unreleased_entry(source: &str) -> &str {
    let mut offset = 0usize;
    for raw_line in source.split_inclusive('\n') {
        let line = raw_line.trim_end_matches(['\n', '\r']);
        if let Some(version) = line
            .strip_prefix("## [")
            .and_then(|rest| rest.split_once(']'))
            .map(|(version, _)| version)
        {
            if let Ok(status) = parse_changelog_release_status(source, version) {
                if status != "unreleased" {
                    return &source[..offset];
                }
            }
        }
        offset += raw_line.len();
    }
    source
}

/// RFC 074 §4's scope, exactly: `docs/src/**.md`, `docs/specs/**.md`,
/// `ROADMAP.md`, `README.md`, `rfcs/accepted/**.md`,
/// `rfcs/deferral-register.md`, `rfcs/destination-sequence.md`, and only
/// the unreleased entry of `CHANGELOG.md`. Everything under
/// `rfcs/handoffs/`, `rfcs/done/`, `rfcs/archive/`, and every released
/// `CHANGELOG.md` entry, is a record and stays out of scope — the gate does
/// not even read them for this clause.
/// RFC 074 §4's scope, the "current-facing" document set: every book and
/// spec page, every Accepted RFC, and the four standalone live documents.
/// Pulled out so RFC 075 §4.4's cross-document amendment-ordinal check
/// can scan the identical set `check_citation_form` already scans,
/// rather than a second, independently-maintained list that could drift
/// from it.
fn current_facing_documents() -> Vec<PathBuf> {
    let mut documents: Vec<PathBuf> = Vec::new();
    for dir in ["docs/src", "docs/specs", "rfcs/accepted"] {
        link_audit::collect_md(Path::new(dir), &mut documents);
    }
    documents.push(PathBuf::from(ROADMAP_PATH));
    documents.push(PathBuf::from(README_PATH));
    documents.push(PathBuf::from(DEFERRAL_REGISTER_PATH));
    documents.push(PathBuf::from(DESTINATION_SEQUENCE_PATH));
    documents.sort();
    documents
}

fn check_citation_form(errors: &mut Vec<String>) {
    for path in &current_facing_documents() {
        let Some(document) = path.to_str() else {
            errors.push(format!(
                "CITATION FORM: {} is not valid UTF-8",
                path.display()
            ));
            continue;
        };
        let Some(text) = read_required(document, errors) else {
            continue;
        };
        errors.extend(citation_form_findings(
            document,
            &text,
            CITATION_FORM_REGISTRY,
        ));
    }

    if let Some(changelog) = read_required(CHANGELOG_PATH, errors) {
        let unreleased = changelog_unreleased_entry(&changelog);
        errors.extend(citation_form_findings(
            CHANGELOG_PATH,
            unreleased,
            CITATION_FORM_REGISTRY,
        ));
    }
}

/// Every RFC file's folder and file name, keyed by number -- built once
/// for both RFC 075 §4.4 (the amendment-ordinal cross-check) and §4.6
/// (the index-row-table check), which both resolve a cited number to a
/// real file rather than trust a citation's own claim about it. `root`
/// is `.` for every real caller; a parameter rather than a hardcoded
/// `"rfcs"` so a test can point it at `cargo test`'s own working
/// directory (`xtask/`, not the repository root `cargo xtask` runs from)
/// resolved via `CARGO_MANIFEST_DIR`, the same need
/// `governing_scoping_findings`'s own tests already have.
fn rfc_files_by_number(root: &Path) -> BTreeMap<u32, (&'static str, String)> {
    let mut found = BTreeMap::new();
    for folder in RFC_DIRS {
        let Ok(entries) = fs::read_dir(root.join("rfcs").join(folder)) else {
            continue;
        };
        for entry in entries.flatten() {
            let name = entry.file_name();
            let Some(name) = name.to_str() else {
                continue;
            };
            if let Some(number) = numbered_rfc_file(name) {
                found.insert(number, (*folder, name.to_owned()));
            }
        }
    }
    found
}

const AMENDMENT_CITATION_WINDOW: usize = 40;

/// The largest prefix length of `text` that is both `<= max_bytes` and a
/// valid UTF-8 boundary -- a plain byte-length window risks slicing a
/// multi-byte character (this tree's prose uses `—` throughout) in half,
/// which would panic rather than merely mis-scan.
fn safe_prefix_len(text: &str, max_bytes: usize) -> usize {
    let max_bytes = max_bytes.min(text.len());
    (0..=max_bytes)
        .rev()
        .find(|&index| text.is_char_boundary(index))
        .unwrap_or(0)
}

/// RFC 075 §4.4 / S4: every `(cited RFC number, claimed ordinal set)` pair
/// in `text`, read as `RFC <N> ... Amendment(s) <list>` -- the forward
/// order every real instance in this tree uses (measured: `RFC 027
/// Amendment 5`, `RFC 053's **Amendment 2**`, `RFC 069's Amendments 1 and
/// 2`). **A stated limit, not an oversight**: the reversed phrasing
/// `Amendment N of RFC M` (one real instance, RFC 070's own text citing
/// RFC 069's Amendment 3) is not caught -- a bidirectional scanner risks
/// misattributing an ordinal to whichever RFC happens to be nearest in
/// either direction, and §5 already bars this check from pretending to
/// full prose comparison. Self-referential headings (`## 0.N Amendment
/// N`) are skipped: that agreement is
/// `check_amendable_rfc_amendments_are_named_by_status`'s job already,
/// inside the same file it is about.
///
/// **The window stops at the first `.` or `;`, not only at a byte count.**
/// Measured against RFC 047's own Status line: *"...under RFC 000's
/// in-place-amendment rule. Amendment 3 authorized..."* names RFC 047's
/// *own* Amendment 3, not RFC 000's -- the sentence boundary is what
/// separates the citation from the self-reference, and a fixed-width
/// window alone attributed it to the wrong RFC in three places in this
/// tree before the clause boundary was added.
fn amendment_citation_claims(text: &str) -> Vec<(u32, BTreeSet<u32>)> {
    let mut claims = Vec::new();
    for line in text.lines() {
        if is_amendment_heading(line) {
            continue;
        }
        let mut rest = line;
        while let Some(at) = rest.find("RFC ") {
            let after_rfc = &rest[at + "RFC ".len()..];
            let Some((rfc_number, after_digits)) = leading_u32(after_rfc) else {
                rest = after_rfc;
                continue;
            };
            let clause_end = after_digits.find(['.', ';']).unwrap_or(after_digits.len());
            let window_len =
                safe_prefix_len(after_digits, AMENDMENT_CITATION_WINDOW.min(clause_end));
            if let Some(amend_at) = after_digits[..window_len].find("Amendment") {
                let after_word = &after_digits[amend_at + "Amendment".len()..];
                let after_word = after_word.strip_prefix('s').unwrap_or(after_word);
                let mut ordinals = BTreeSet::new();
                collect_ordinal_list(after_word.trim_start(), &mut ordinals);
                if !ordinals.is_empty() {
                    claims.push((rfc_number, ordinals));
                }
            }
            rest = after_digits;
        }
    }
    claims
}

/// The real amendment ordinals RFC `rfc_number` carries, from the union
/// of its own headings and its Status line -- either is enough, since
/// `check_amendable_rfc_amendments_are_named_by_status` already keeps the
/// two in step for every `accepted/` or `done/` RFC. `None` when no file
/// for that number exists at all, which is a different finding from "the
/// ordinal is wrong."
fn rfc_amendment_ordinals(
    rfc_number: u32,
    files: &BTreeMap<u32, (&'static str, String)>,
    root: &Path,
) -> Option<BTreeSet<u32>> {
    let (folder, file_name) = files.get(&rfc_number)?;
    let path = root.join("rfcs").join(folder).join(file_name);
    let src = fs::read_to_string(&path).ok()?;
    let mut ordinals: BTreeSet<u32> = amendment_headings(&src)
        .iter()
        .filter_map(|heading| amendment_ordinal(heading))
        .collect();
    if let Some(status) = src.lines().find(|line| line.starts_with("**Status.**")) {
        ordinals.extend(amendments_named_in_status(status));
    }
    Some(ordinals)
}

fn amendment_citation_findings(document: &str, text: &str) -> Vec<String> {
    amendment_citation_findings_under(document, text, Path::new("."))
}

fn amendment_citation_findings_under(document: &str, text: &str, root: &Path) -> Vec<String> {
    let mut findings = Vec::new();
    let files = rfc_files_by_number(root);
    let mut cache: BTreeMap<u32, Option<BTreeSet<u32>>> = BTreeMap::new();
    for (rfc_number, claimed) in amendment_citation_claims(text) {
        let real = cache
            .entry(rfc_number)
            .or_insert_with(|| rfc_amendment_ordinals(rfc_number, &files, root));
        match real {
            None => findings.push(format!(
                "AMENDMENT ORDINAL: {document} cites RFC {rfc_number:03}'s Amendment(s), but no \
                 RFC {rfc_number:03} file exists under rfcs/{{proposed,accepted,done,archive}} \
                 to check it against (RFC 075 §4.4)"
            )),
            Some(real_ordinals) => {
                for ordinal in &claimed {
                    if !real_ordinals.contains(ordinal) {
                        findings.push(format!(
                            "AMENDMENT ORDINAL: {document} claims RFC {rfc_number:03} \
                             Amendment {ordinal}, but RFC {rfc_number:03}'s own file names no \
                             such amendment in its headings or Status line (RFC 075 §4.4)"
                        ));
                    }
                }
            }
        }
    }
    findings
}

fn check_amendment_ordinal_citations(errors: &mut Vec<String>) {
    for path in &current_facing_documents() {
        let Some(document) = path.to_str() else {
            continue;
        };
        let Some(text) = read_required(document, errors) else {
            continue;
        };
        errors.extend(amendment_citation_findings(document, &text));
    }
    if let Some(changelog) = read_required(CHANGELOG_PATH, errors) {
        let unreleased = changelog_unreleased_entry(&changelog);
        errors.extend(amendment_citation_findings(CHANGELOG_PATH, unreleased));
    }
}

const README_INDEX_SECTIONS: &[(&str, &str)] = &[
    ("proposed", "## Proposed RFCs"),
    ("accepted", "## Accepted RFCs"),
    ("done", "## Done RFCs"),
    ("archive", "## Archived RFCs"),
];

/// Each section's `[start, end)` byte range in `rfcs/README.md`, `end`
/// being the next heading's own start or the document's end. Built from
/// the headings `check_readme_index` already trusts to exist, so RFC 075
/// §4.6 reads no new input -- only how the existing link and the
/// existing headings relate to each other.
fn readme_index_sections(readme: &str) -> Vec<(&'static str, usize, usize)> {
    let mut found: Vec<(&'static str, usize)> = README_INDEX_SECTIONS
        .iter()
        .filter_map(|(folder, heading)| readme.find(heading).map(|offset| (*folder, offset)))
        .collect();
    found.sort_by_key(|(_, offset)| *offset);
    found
        .iter()
        .enumerate()
        .map(|(index, &(folder, start))| {
            let end = found.get(index + 1).map_or(readme.len(), |&(_, next)| next);
            (folder, start, end)
        })
        .collect()
}

/// RFC 075 §4.6 / S5: a row's own link directory (`proposed/`,
/// `accepted/`, `done/`, `archive/`) must agree with the table it sits
/// in -- `check_readme_index` already asserts the link exists exactly
/// once; this asserts *where*. Caught during RFC 075's own acceptance:
/// its row moved into the done table carrying an `accepted/` link, and
/// both `check-rfcs` and `cargo xtask check` passed at real exit 0.
fn readme_index_table_findings(readme: &str) -> Vec<String> {
    readme_index_table_findings_under(readme, Path::new("."))
}

fn readme_index_table_findings_under(readme: &str, root: &Path) -> Vec<String> {
    let sections = readme_index_sections(readme);
    let mut findings = Vec::new();
    for (number, (folder, file_name)) in rfc_files_by_number(root) {
        let link = format!("({folder}/{file_name})");
        let Some(position) = readme.find(&link) else {
            continue; // `check_readme_index` already reports a missing link.
        };
        let actual = sections
            .iter()
            .find(|&&(_, start, end)| position >= start && position < end)
            .map(|&(folder, _, _)| folder);
        if actual != Some(folder) {
            findings.push(format!(
                "README INDEX TABLE: RFC {number:03}'s link `{link}` sits in the {} table, not \
                 the `{folder}` table its own link directory names (RFC 075 §4.6)",
                actual.unwrap_or("no")
            ));
        }
    }
    findings
}

fn check_readme_index_table(errors: &mut Vec<String>) {
    let Some(readme) = read_required(RFC_INDEX_PATH, errors) else {
        return;
    };
    errors.extend(readme_index_table_findings(&readme));
}

const SEMVER_PATCH_CLAUSE: &str = "Patch version Z (x.y.Z | x > 0) MUST be incremented if only \
     backward compatible bug fixes are introduced. A bug fix is defined as an internal change \
     that fixes incorrect behavior.";
const SEMVER_INITIAL_DEVELOPMENT_CLAUSE: &str =
    "Major version zero (0.y.z) is for initial development. Anything MAY change at any time.";

/// RFC 075 §4.5 / S6, named as the weak member it is: no gate can require
/// that a person read something, so this only asserts the two Semantic
/// Versioning 2.0.0 clauses are quoted verbatim, including the `x > 0`
/// scoping that refutes treating this project's `0.y.z` as bound by §6's
/// `MUST` -- the exact overstatement an earlier correction made. Putting
/// the text where the reasoning happens converts a memory question into
/// a reading question; it does not and cannot convert it into a judged
/// one.
fn check_semver_clauses_quoted(errors: &mut Vec<String>) {
    let Some(development) = read_required(DEVELOPMENT_PATH, errors) else {
        return;
    };
    let development = normalize_whitespace(&development);
    for (label, clause) in [
        ("§6", SEMVER_PATCH_CLAUSE),
        ("§4", SEMVER_INITIAL_DEVELOPMENT_CLAUSE),
    ] {
        if !development.contains(clause) {
            errors.push(format!(
                "SEMVER CLAUSE: {DEVELOPMENT_PATH} does not quote Semantic Versioning 2.0.0 \
                 {label} verbatim (RFC 075 §4.5) -- the scoping is the point, not decoration"
            ));
        }
    }
}

fn check_phase_sequence(errors: &mut Vec<String>) {
    let Some(sequence_source) = read_required(DESTINATION_SEQUENCE_PATH, errors) else {
        return;
    };
    let phases = parse_destination_phases(&sequence_source);
    let defined: BTreeSet<String> = phases.iter().map(|phase| phase.numeral.clone()).collect();

    let mut paths = Vec::new();
    link_audit::collect_md(Path::new("."), &mut paths);
    let files: Vec<(PathBuf, String)> = paths
        .into_iter()
        .filter_map(|path| fs::read_to_string(&path).ok().map(|source| (path, source)))
        .collect();
    errors.extend(phase_reference_findings(&files, &defined));

    errors.extend(phase_state_findings(&phases));
    errors.extend(phase_numeral_sequence_findings(&phases));

    if let (Some(done_numbers), Some(all_numbers)) =
        (done_rfc_numbers(errors), all_rfc_numbers(errors))
    {
        errors.extend(phase_rfc_findings(&phases, &done_numbers, &all_numbers));
    }
    errors.extend(governing_scoping_findings(&files, &phases));
}

const EXAMPLES_INDEX_PATH: &str = "examples/README.md";

fn check_example_guides(errors: &mut Vec<String>) {
    check_example_guides_at(Path::new("."), errors);
}

fn check_example_guides_at(root: &Path, errors: &mut Vec<String>) {
    let Some(directories) = example_directories_at(root, errors) else {
        return;
    };
    errors.extend(registry_symmetry_findings(&directories));
    errors.extend(readme_presence_findings(root, &directories));
    for &(name, category) in EXAMPLE_REGISTRY {
        if category == ExampleCategory::WorkedProblem && directories.iter().any(|d| d == name) {
            errors.extend(extraction_findings(root, name));
        }
    }
    // The two tables are read and checked independently, each against the
    // real directory set: a missing or unreadable `examples/README.md` must
    // not suppress the root `README.md` table's own symmetry findings (or
    // vice versa).
    if let Some(root_readme) = read_example_file(root, README_PATH, errors) {
        errors.extend(table_symmetry_findings(
            &directories,
            README_PATH,
            section_after_heading(&root_readme, "## Examples").unwrap_or_default(),
        ));
    }
    if let Some(examples_index) = read_example_file(root, EXAMPLES_INDEX_PATH, errors) {
        errors.extend(table_symmetry_findings(
            &directories,
            EXAMPLES_INDEX_PATH,
            &examples_index,
        ));
    }
}

fn read_example_file(root: &Path, relative: &str, errors: &mut Vec<String>) -> Option<String> {
    let path = root.join(relative);
    match fs::read_to_string(&path) {
        Ok(source) => Some(source),
        Err(error) => {
            errors.push(format!("MISSING/UNREADABLE: {}: {error}", path.display()));
            None
        }
    }
}

fn example_directories_at(root: &Path, errors: &mut Vec<String>) -> Option<Vec<String>> {
    let examples_dir = root.join("examples");
    let entries = match fs::read_dir(&examples_dir) {
        Ok(entries) => entries,
        Err(error) => {
            errors.push(format!(
                "EXAMPLE REGISTRY: cannot read {}: {error}",
                examples_dir.display()
            ));
            return None;
        }
    };
    let mut directories = Vec::new();
    for entry in entries.flatten() {
        if !entry.path().is_dir() {
            continue;
        }
        match entry.file_name().to_str() {
            Some(name) => directories.push(name.to_owned()),
            None => errors.push(format!(
                "EXAMPLE REGISTRY: {} contains a non-UTF-8 directory name",
                examples_dir.display()
            )),
        }
    }
    directories.sort();
    Some(directories)
}

/// RFC 038 §2.3 item 1: every registered name is a directory that exists, and
/// every directory is registered, in both directions.
fn registry_symmetry_findings(directories: &[String]) -> Vec<String> {
    let mut findings = Vec::new();
    for &(name, _) in EXAMPLE_REGISTRY {
        if !directories.iter().any(|directory| directory == name) {
            findings.push(format!(
                "EXAMPLE REGISTRY: `{name}` is registered but examples/{name} does not exist"
            ));
        }
    }
    for directory in directories {
        if !EXAMPLE_REGISTRY.iter().any(|&(name, _)| name == directory) {
            findings.push(format!(
                "EXAMPLE REGISTRY: examples/{directory} exists but is not registered"
            ));
        }
    }
    findings
}

/// RFC 038 §2.3 item 2: every example directory has a `README.md`.
fn readme_presence_findings(root: &Path, directories: &[String]) -> Vec<String> {
    directories
        .iter()
        .filter(|name| !root.join("examples").join(name).join("README.md").is_file())
        .map(|name| format!("EXAMPLE README: examples/{name} has no README.md"))
        .collect()
}

/// Paragraphs of a `//!` module doc block, read from the top: strip `//!` and
/// one following space from each leading `//!` line, then split into
/// paragraphs on blank stripped lines. RFC 038 §0.1's extraction rule.
///
/// A bare `//!` line (no trailing space) strips to an empty `rest`, which
/// must still count as a blank separator line — the fallback on a missing
/// space must stay on `rest`, not revert to the original `//!`-prefixed
/// `line`, or a bare marker line would be swallowed into the paragraph text
/// instead of splitting it.
fn module_doc_paragraphs(source: &str) -> Vec<String> {
    let mut paragraphs = Vec::new();
    let mut current: Vec<&str> = Vec::new();
    for line in source.lines() {
        let Some(rest) = line.strip_prefix("//!") else {
            break;
        };
        let rest = rest.strip_prefix(' ').unwrap_or(rest);
        if rest.is_empty() {
            if !current.is_empty() {
                paragraphs.push(current.join(" "));
                current.clear();
            }
        } else {
            current.push(rest);
        }
    }
    if !current.is_empty() {
        paragraphs.push(current.join(" "));
    }
    paragraphs
}

/// The problem statement (worked problems) or the fixed API-artifact line
/// (RFC 038 §0.1), or `None` if the block has no second paragraph.
fn module_doc_second_paragraph(source: &str) -> Option<String> {
    module_doc_paragraphs(source).into_iter().nth(1)
}

/// Markdown paragraphs: runs of non-blank lines separated by one or more
/// blank lines, each paragraph's lines joined with a space.
fn markdown_paragraphs(source: &str) -> Vec<String> {
    let mut paragraphs = Vec::new();
    let mut current: Vec<&str> = Vec::new();
    for line in source.lines() {
        if line.trim().is_empty() {
            if !current.is_empty() {
                paragraphs.push(current.join(" "));
                current.clear();
            }
        } else {
            current.push(line.trim());
        }
    }
    if !current.is_empty() {
        paragraphs.push(current.join(" "));
    }
    paragraphs
}

/// The first paragraph in a per-example `README.md` that is not itself a
/// heading — the problem paragraph, by the convention §1 of the handoff
/// requires every worked-problem README to follow (title heading, then the
/// problem paragraph, then the run command and the links).
fn readme_problem_paragraph(readme: &str) -> Option<String> {
    markdown_paragraphs(readme)
        .into_iter()
        .find(|paragraph| !paragraph.starts_with('#'))
}

/// RFC 038 §2.3 item 3, worked problems only.
fn extraction_findings(root: &Path, name: &str) -> Vec<String> {
    let main_rs_path = root.join("examples").join(name).join("src").join("main.rs");
    let readme_path = root.join("examples").join(name).join("README.md");
    let main_rs = match fs::read_to_string(&main_rs_path) {
        Ok(source) => source,
        Err(error) => {
            return vec![format!(
                "EXAMPLE EXTRACTION: cannot read {}: {error}",
                main_rs_path.display()
            )];
        }
    };
    let readme = match fs::read_to_string(&readme_path) {
        Ok(source) => source,
        Err(error) => {
            return vec![format!(
                "EXAMPLE EXTRACTION: cannot read {}: {error}",
                readme_path.display()
            )];
        }
    };
    extraction_findings_from(name, &main_rs, &readme)
}

fn extraction_findings_from(name: &str, main_rs: &str, readme: &str) -> Vec<String> {
    let Some(expected) = module_doc_second_paragraph(main_rs) else {
        return vec![format!(
            "EXAMPLE EXTRACTION: `{name}`'s src/main.rs has no second `//!` paragraph to extract"
        )];
    };
    let Some(actual) = readme_problem_paragraph(readme) else {
        return vec![format!(
            "EXAMPLE EXTRACTION: `{name}`'s README.md has no problem paragraph to compare"
        )];
    };
    if normalize_whitespace(&expected) == normalize_whitespace(&actual) {
        Vec::new()
    } else {
        vec![format!(
            "EXAMPLE EXTRACTION: `{name}`'s README problem paragraph does not match the module doc's second paragraph — extracted: \"{expected}\" — readme: \"{actual}\""
        )]
    }
}

/// The directory names linked as `` [`name`] `` in the table rows of
/// `markdown` — lines starting with `|`, so a prose "see also" link using the
/// same backtick-code style elsewhere in the document is not mistaken for a
/// table entry.
///
/// GitHub-flavoured Markdown also permits a table whose rows carry no leading
/// pipe, and this scanner would find no rows in one. That cannot pass silently:
/// the two directions interlock. With no rows found, the directory-to-table
/// direction reports *every* example as unlisted and fails loudly, long before
/// the table-to-directory direction could miss a row naming something absent.
fn linked_directory_names(markdown: &str) -> BTreeSet<String> {
    let mut names = BTreeSet::new();
    for line in markdown.lines() {
        if !line.trim_start().starts_with('|') {
            continue;
        }
        let mut rest = line;
        while let Some(start) = rest.find("[`") {
            let after = &rest[start + 2..];
            let Some(end) = after.find("`]") else {
                break;
            };
            names.insert(after[..end].to_owned());
            rest = &after[end..];
        }
    }
    names
}

/// The body of the first section under `heading`: the text up to the next
/// `#` line, or the end of the document if there is none.
fn section_after_heading<'a>(markdown: &'a str, heading: &str) -> Option<&'a str> {
    let marker = format!("\n{heading}\n");
    let (_, after) = markdown.split_once(&marker)?;
    Some(match after.find("\n#") {
        Some(end) => &after[..end],
        None => after,
    })
}

/// RFC 038 §2.3 item 4: every example directory has a row in both tables,
/// and every row in either table names a directory that exists.
fn table_symmetry_findings(directories: &[String], label: &str, table: &str) -> Vec<String> {
    let actual: BTreeSet<String> = directories.iter().cloned().collect();
    let linked = linked_directory_names(table);
    let mut findings = Vec::new();
    for name in &actual {
        if !linked.contains(name) {
            findings.push(format!(
                "EXAMPLE TABLE: examples/{name} has no row in {label}"
            ));
        }
    }
    for name in &linked {
        if !actual.contains(name) {
            findings.push(format!(
                "EXAMPLE TABLE: {label} links examples/{name}, which does not exist"
            ));
        }
    }
    findings
}

#[cfg(test)]
mod tests {
    use super::published_identity;
    use super::{
        ALL_ZERO_OBJECTIVE_DETAIL, ASYMMETRIC_QUADRATIC_DETAIL, BTreeSet, CONFIG_RANGE_FRAGMENTS,
        CROSSED_BOUNDS_DETAIL, DEFERRAL_CLOSURE_CHECKS, DERIVED_CONSTRAINT_ROW_OVERFLOW_DETAIL,
        DERIVED_CURVATURE_OVERFLOW_DETAIL, DERIVED_STEP_OVERFLOW_DETAIL,
        DIVERGENT_STEP_SCALE_DETAIL, DOCUMENTATION_CONVENTION_CITATIONS, DOOR_CHAPTER_PATH,
        DOOR_EXIT_TRAITS, DOOR_NO_MACHINE_READABLE_PROMISE, DOOR_NOT_PLANNED_SENTENCE, DeferralRow,
        DestinationPhase, NON_FINITE_ENTRY_DETAIL, NON_POSITIVE_PROJECTION_TOLERANCE_DETAIL,
        NOT_POSITIVE_SEMIDEFINITE_DETAIL, NUMERICAL_DOMAIN_DETAIL, PRECONDITION_REFUSAL_DETAILS,
        REPRODUCIBILITY_WORKFLOW_IMAGE, REPRODUCIBILITY_WORKFLOW_PATH,
        REPRODUCIBILITY_WORKFLOW_RUSTC_VERSION, SUGAR_DERIVATION_OVERFLOW_DETAIL,
        VERIFICATION_CHAPTER_PATH, ZERO_CONSTRAINT_ROW_DETAIL, ZERO_PROJECTION_MAX_SWEEPS_DETAIL,
        ZERO_VARIABLES_DETAIL, amendment_citation_claims, amendment_citation_findings_under,
        bold_spans, changelog_marks_released, changelog_unreleased_entry,
        changelog_version_link_findings, changelog_version_links_need_a_full_checkout,
        check_fenced_block_claim, citation_findings, citation_form_findings,
        contains_calendar_date, count_deferred_within_phase_heading,
        count_door_exit_traits_members, count_loeres_prefixed_tokens, count_matching_lines,
        count_non_table_lines_over_100_chars, count_test_attribute_lines,
        current_before_historical, cut_trigger_finding, cut_trigger_span_is_a_real_condition,
        deferral_register_rows, deferral_rows_confirmed_for_cycle, door_config_defaults_findings,
        door_config_ranges_findings, door_machine_readable_promise_findings,
        door_precondition_refusal_findings, door_problem_statement_findings,
        governing_scoping_field, governing_scoping_findings, governing_scoping_phase_numerals,
        implemented_scope_at, import_model_findings, index_status_matches,
        is_cut_trigger_marker_span, is_under_rfcs_done, line_citations_in, list_files_recursive,
        major_minor, newest_published_version, newest_released_version, normalize_whitespace,
        numbered_rfc_file, paragraph_states_newest_published, parse_changelog_release_status,
        parse_d_id, parse_design_freeze, parse_destination_phases, parse_ordinary_apex_currency,
        phase_numeral_sequence_findings, phase_reference_findings, phase_rfc_findings,
        phase_state_findings, read_required, readme_index_sections,
        readme_index_table_findings_under, readme_requirement_findings, release_table_findings,
        render_scope, reproducibility_workflow_pin_findings, retired_conditional_prose_in,
        rfc_amendment_ordinals, rfc_files_by_number, roadmap_points_forward_findings,
        safe_prefix_len, scope_document_named_row_ids, stale_phrases_in,
        stale_scope_directory_finding, suitability_claim_docs, suitability_claim_findings_in,
        table_cell_findings_under, table_findings_in, verification_chapter_gate_names,
        verification_chapter_gate_table_findings,
    };
    use std::fs;
    use std::path::{Path, PathBuf};
    use std::sync::atomic::{AtomicUsize, Ordering};

    fn valid_apex(last_reconciled: &str, this_tree: &str) -> String {
        format!(
            "# Spec\nStatus: Accepted v1\n\n\
             > **Release currency metadata.**\n\
             > This tree: **{this_tree}**.\n\
             > Last reconciled repository release: **{last_reconciled}**.\n\
             > Implemented scope: **RFCs 001-021**."
        )
    }

    fn valid_changelog() -> String {
        "## [0.20.3] — unreleased\n\
         **Release status:** unreleased\n\n\
         ## [0.20.2] — 2026-07-22 — RFC 021 conditional finalization\n\
         **Release status:** released (tagged 2026-07-22, distributed 2026-07-30)\n\n\
         ## [0.20.1] — 2026-07-17 — RFC 019/RFC 020 architecture recovery (candidate)\n\
         **Release status:** withdrawn candidate\n"
            .to_owned()
    }

    #[test]
    fn ordinary_apex_accepts_tree_strictly_ahead_of_released_last_reconciled() {
        let parsed = parse_ordinary_apex_currency(
            &valid_apex("0.20.2", "0.20.3"),
            "RFCs 001-021",
            &valid_changelog(),
        )
        .unwrap();
        assert_eq!(parsed.release, "v0.20.3");
        assert_eq!(parsed.last_reconciled, "0.20.2");
    }

    #[test]
    fn ordinary_apex_rejects_equality_between_this_tree_and_last_reconciled() {
        // Equality is never valid (Amendment 1 §0.1) — not even at the moment
        // of a release, and not tied to any authenticated context.
        let source = valid_apex("0.20.3", "0.20.3");
        assert!(parse_ordinary_apex_currency(&source, "RFCs 001-021", &valid_changelog()).is_err());
    }

    #[test]
    fn ordinary_apex_rejects_tree_behind_last_reconciled() {
        let source = valid_apex("0.20.3", "0.20.2");
        assert!(parse_ordinary_apex_currency(&source, "RFCs 001-021", &valid_changelog()).is_err());
    }

    #[test]
    fn ordinary_apex_rejects_last_reconciled_naming_an_unreleased_or_withdrawn_record() {
        for version in ["0.20.1", "0.20.3"] {
            let source = valid_apex(version, "0.20.4");
            assert!(
                parse_ordinary_apex_currency(&source, "RFCs 001-021", &valid_changelog()).is_err(),
                "accepted last-reconciled = {version}"
            );
        }
    }

    #[test]
    fn ordinary_apex_rejects_last_reconciled_with_no_changelog_record() {
        let source = valid_apex("0.9.9", "0.20.3");
        assert!(parse_ordinary_apex_currency(&source, "RFCs 001-021", &valid_changelog()).is_err());
    }

    #[test]
    fn ordinary_apex_rejects_scope_disagreeing_with_the_lifecycle() {
        let source = valid_apex("0.20.2", "0.20.3");
        assert!(parse_ordinary_apex_currency(&source, "RFCs 001-022", &valid_changelog()).is_err());
    }

    #[test]
    fn ordinary_apex_rejects_retired_markers() {
        let legacy = valid_apex("0.20.2", "0.20.3")
            + "\n\n> **RFC 020 shared currency metadata (draft).** leftover";
        assert!(parse_ordinary_apex_currency(&legacy, "RFCs 001-021", &valid_changelog()).is_err());
        let conditional = valid_apex("0.20.2", "0.20.3")
            + "\n\n> **RFC 021 conditional release-finalization metadata.** leftover";
        assert!(
            parse_ordinary_apex_currency(&conditional, "RFCs 001-021", &valid_changelog()).is_err()
        );
    }

    #[test]
    fn ordinary_apex_rejects_duplicate_markers() {
        let source =
            valid_apex("0.20.2", "0.20.3") + "\n\n> **Release currency metadata.** duplicate";
        assert!(parse_ordinary_apex_currency(&source, "RFCs 001-021", &valid_changelog()).is_err());
    }

    #[test]
    fn ordinary_apex_rejects_field_displaced_outside_block() {
        let source = valid_apex("0.20.2", "0.20.3")
            .replace("> Last reconciled repository release: **0.20.2**.\n", "")
            + "\n\nHistorical: Last reconciled repository release: **0.20.2**.";
        assert!(parse_ordinary_apex_currency(&source, "RFCs 001-021", &valid_changelog()).is_err());
    }

    #[test]
    fn ordinary_apex_rejects_missing_block_rather_than_passing_vacuously() {
        let source = "# Spec\nNo currency block here.";
        assert!(parse_ordinary_apex_currency(source, "RFCs 001-021", &valid_changelog()).is_err());
    }

    #[test]
    fn retired_prose_check_rejects_leftover_conditional_boundary() {
        let mut errors = Vec::new();
        retired_conditional_prose_in(
            "Before external predicate `P` succeeds, things are pending.",
            "doc.md",
            &mut errors,
        );
        assert!(!errors.is_empty());
    }

    #[test]
    fn retired_prose_check_accepts_plain_released_wording() {
        let mut errors = Vec::new();
        retired_conditional_prose_in(
            "0.20.2 is released; 0.20.3 is in development.",
            "doc.md",
            &mut errors,
        );
        assert!(errors.is_empty());
    }

    /// Representative present-tense conditional claims actually found and
    /// removed from current-facing documents (review 036 B1); each must
    /// individually fail the retired-prose check so a regression is caught.
    #[test]
    fn retired_prose_check_rejects_each_representative_b1_marker() {
        let representative_stale_sentences = [
            "RFCs 019-021 are implementation-complete and conditionally staged.",
            "**Status.** Implemented (conditional finalization for 0.20.2)",
            "> Last released repository release: **0.20.2**.",
            "RFC 021's exact conditional Status and do not prove activation.",
            "Their stored lifecycle paths are not proof of which RFC 021 predicate branch applies.",
            "RFCs 019/020/021 use RFC 021's conditional Status here.",
            "RFCs 019/020/021 are conditionally staged in `done/` under the tracked metadata.",
        ];
        for sentence in representative_stale_sentences {
            let mut errors = Vec::new();
            retired_conditional_prose_in(sentence, "doc.md", &mut errors);
            assert!(!errors.is_empty(), "accepted stale sentence: {sentence}");
        }
    }

    #[test]
    fn changelog_status_parses_each_permitted_value() {
        let source = valid_changelog();
        assert_eq!(
            parse_changelog_release_status(&source, "0.20.2").unwrap(),
            "released"
        );
        assert_eq!(
            parse_changelog_release_status(&source, "0.20.3").unwrap(),
            "unreleased"
        );
        assert_eq!(
            parse_changelog_release_status(&source, "0.20.1").unwrap(),
            "withdrawn candidate"
        );
    }

    #[test]
    fn changelog_status_rejects_missing_heading_missing_marker_and_unknown_value() {
        let source = valid_changelog();
        assert!(parse_changelog_release_status(&source, "9.9.9").is_err());
        assert!(parse_changelog_release_status("## [0.20.2]\nno marker here\n", "0.20.2").is_err());
        assert!(
            parse_changelog_release_status("## [0.20.2]\n**Release status:** maybe\n", "0.20.2")
                .is_err()
        );
    }

    #[test]
    fn changelog_marks_released_distinguishes_released_from_other_statuses() {
        let source = valid_changelog();
        assert!(changelog_marks_released(&source, "0.20.2").is_ok());
        assert!(changelog_marks_released(&source, "0.20.3").is_err());
        assert!(changelog_marks_released(&source, "0.20.1").is_err());
    }

    #[test]
    fn numbered_rfc_file_parses_canonical_names_and_rejects_others() {
        assert_eq!(numbered_rfc_file("001-stratified-scalar.md"), Some(1));
        assert_eq!(
            numbered_rfc_file("024-post-release-documentation-steady-state.md"),
            Some(24)
        );
        for invalid in [
            "README.md",
            "1-x.md",
            "0012-x.md",
            "abc-x.md",
            "001-.md",
            "001x.md",
        ] {
            assert_eq!(numbered_rfc_file(invalid), None, "accepted `{invalid}`");
        }
    }

    #[test]
    fn render_scope_collapses_runs_of_two_or_more_and_keeps_isolated_numbers_bare() {
        let contiguous_with_gaps: BTreeSet<u32> = (1..=18).chain([21, 24]).collect();
        assert_eq!(
            render_scope(&contiguous_with_gaps),
            "RFCs 001-018, 021, 024"
        );

        // The two-element boundary: a run of exactly two collapses, never
        // renders as a comma-separated pair (re-review 037 N1).
        let two_element_boundary: BTreeSet<u32> = [20, 21].into_iter().collect();
        assert_eq!(render_scope(&two_element_boundary), "RFCs 020-021");

        let isolated: BTreeSet<u32> = [5].into_iter().collect();
        assert_eq!(render_scope(&isolated), "RFCs 005");
    }

    struct ScopeFixture {
        root: PathBuf,
    }

    impl ScopeFixture {
        fn new(done_files: &[&str]) -> Self {
            static NEXT_FIXTURE: AtomicUsize = AtomicUsize::new(0);
            let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(format!(
                "../target/xtask-tests/doc-currency-scope-{}-{}",
                std::process::id(),
                NEXT_FIXTURE.fetch_add(1, Ordering::Relaxed)
            ));
            fs::create_dir_all(root.join("rfcs/done")).unwrap();
            for name in done_files {
                fs::write(root.join("rfcs/done").join(name), "# RFC\n").unwrap();
            }
            Self { root }
        }

        fn write_other_folder(&self, folder: &str, name: &str) {
            let dir = self.root.join("rfcs").join(folder);
            fs::create_dir_all(&dir).unwrap();
            fs::write(dir.join(name), "# RFC\n").unwrap();
        }
    }

    impl Drop for ScopeFixture {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.root);
        }
    }

    #[test]
    fn implemented_scope_binds_the_exact_done_set_and_excludes_rfc_000() {
        let fixture = ScopeFixture::new(&["000-a.md", "001-a.md", "002-a.md", "003-a.md"]);
        let mut errors = Vec::new();
        assert_eq!(
            implemented_scope_at(&fixture.root, &mut errors),
            Some("RFCs 001-003".to_owned())
        );
        assert!(errors.is_empty());
    }

    #[test]
    fn implemented_scope_reflects_accepted_and_archived_gaps() {
        // An RFC sitting in accepted/ or archive/ must never appear in scope,
        // even though a neighbouring number is implemented: only done/ counts
        // (review 036 B2 — a maximum is not a set).
        let fixture = ScopeFixture::new(&["001-a.md", "002-a.md", "004-a.md"]);
        fixture.write_other_folder("accepted", "003-a.md");
        fixture.write_other_folder("archive", "005-a.md");
        let mut errors = Vec::new();
        assert_eq!(
            implemented_scope_at(&fixture.root, &mut errors),
            Some("RFCs 001-002, 004".to_owned())
        );
        assert!(errors.is_empty());
    }

    #[test]
    fn implemented_scope_fails_closed_on_a_malformed_done_file_name() {
        let fixture = ScopeFixture::new(&["001-a.md", "not-a-valid-name.md"]);
        let mut errors = Vec::new();
        assert_eq!(implemented_scope_at(&fixture.root, &mut errors), None);
        assert!(!errors.is_empty());
    }

    #[test]
    fn index_status_is_folder_specific() {
        let accepted =
            "| [020](accepted/020-x.md) | X | Accepted (design frozen 2026-07-15) | note |";
        assert!(index_status_matches("accepted", accepted));
        assert!(!index_status_matches("proposed", accepted));
        assert!(index_status_matches(
            "done",
            "| [018](done/018-x.md) | X | Implemented (v0.20.0) | note |"
        ));
        assert!(index_status_matches(
            "proposed",
            "| [021](proposed/021-x.md) | X | Proposed | note |"
        ));
        assert!(index_status_matches(
            "archive",
            "| [022](archive/022-x.md) | X | Superseded by RFC 023 | note |"
        ));
        assert!(!index_status_matches(
            "done",
            "| [018](done/018-x.md) | X | Proposed but Implemented elsewhere | note |"
        ));
    }

    #[test]
    fn design_freeze_requires_complete_valid_date() {
        assert_eq!(
            parse_design_freeze("Accepted (design frozen 2026-07-15)"),
            Some("2026-07-15")
        );
        assert_eq!(parse_design_freeze("Accepted (design frozen )"), None);
        assert_eq!(
            parse_design_freeze("Accepted (design frozen 2026-02-30)"),
            None
        );
        assert_eq!(
            parse_design_freeze("Accepted (design frozen 2026/07/15)"),
            None
        );
    }

    #[test]
    fn source_and_index_freeze_dates_can_be_compared_exactly() {
        let source = parse_design_freeze("Accepted (design frozen 2026-07-15)");
        let matching_index = parse_design_freeze("Accepted (design frozen 2026-07-15)");
        let mismatched_index = parse_design_freeze("Accepted (design frozen 2026-07-16)");
        assert_eq!(source, matching_index);
        assert_ne!(source, mismatched_index);
    }

    /// Handoff 2 / architect review 174: an in-place amendment while still
    /// `Accepted` must not make the Status line unparsable -- this is the
    /// gap that was real exit `1` before the fix.
    #[test]
    fn design_freeze_admits_a_trailing_amendment_clause() {
        assert_eq!(
            parse_design_freeze(
                "Accepted (design frozen 2026-12-13); Amendment 1 (2026-12-14) adds the \
                 measurement."
            ),
            Some("2026-12-13")
        );
    }

    /// Handoff 2 trap 1: the date is what is between the prefix and the
    /// *first* `)`, never "whatever precedes some `)`" -- a bad date must
    /// not be rescued by a later, unrelated parenthesis.
    #[test]
    fn design_freeze_does_not_let_a_trailing_clause_rescue_a_bad_date() {
        assert_eq!(
            parse_design_freeze("Accepted (design frozen 2026-12-1). Amendment 1."),
            None
        );
    }

    /// Handoff 2 trap 2: the source-against-index mismatch must still fire
    /// when one side carries a trailing clause and the other does not.
    #[test]
    fn design_freeze_mismatch_still_fires_with_a_trailing_clause_on_one_side() {
        let source = parse_design_freeze(
            "Accepted (design frozen 2026-12-13); Amendment 1 (2026-12-14) adds the measurement.",
        );
        let index = parse_design_freeze("Accepted (design frozen 2026-12-12)");
        assert_ne!(source, index);
    }

    /// Handoff 2 §2: `parse_design_freeze` has three callers, and
    /// `index_status_matches` (the README-row direction) must tolerate the
    /// clause too, not only the source-vs-index comparison pair.
    #[test]
    fn index_status_matches_accepts_a_trailing_amendment_clause_in_the_readme_row() {
        assert!(index_status_matches(
            "accepted",
            "| [069](accepted/069-x.md) | X | Accepted (design frozen 2026-12-13); Amendment 1 \
             (2026-12-14) | note |"
        ));
    }

    #[test]
    fn stale_phrase_scan_catches_current_claims() {
        let mut errors = Vec::new();
        stale_phrases_in("Status: current as of v0.13.1", "synthetic", &mut errors);
        assert_eq!(errors.len(), 1);
    }

    #[test]
    fn stale_phrase_scan_ignores_markdown_decoration() {
        let mut errors = Vec::new();
        stale_phrases_in("`release-gate` remains an alias", "synthetic", &mut errors);
        assert_eq!(errors.len(), 1);
    }

    #[test]
    fn stale_phrase_scan_normalizes_wrapped_decorated_text() {
        let mut errors = Vec::new();
        stale_phrases_in(
            "Current: no **std-side** solver\n`kernel` exists yet.",
            "synthetic",
            &mut errors,
        );
        assert_eq!(errors.len(), 1);
    }

    #[test]
    fn historical_suffix_is_outside_root_current_status_scan() {
        let source = "Current status is No-Go.\n### Historical completion: old\nno std-side solver kernel exists yet";
        let mut errors = Vec::new();
        stale_phrases_in(current_before_historical(source), "synthetic", &mut errors);
        assert!(errors.is_empty());
    }

    #[test]
    fn stale_phrase_scan_rejects_same_phrase_before_history() {
        let source = "no std-side solver kernel exists yet\n### Historical completion: old";
        let mut errors = Vec::new();
        stale_phrases_in(current_before_historical(source), "synthetic", &mut errors);
        assert_eq!(errors.len(), 1);
    }

    #[test]
    fn suitability_claim_scan_catches_a_covered_terms_document_and_line() {
        let source = "line one\nthe device path is safety-relevant here\nline three\n";
        let findings = suitability_claim_findings_in(source, "example.md");
        assert_eq!(findings.len(), 1, "{findings:?}");
        assert!(findings[0].contains("example.md:2"), "{}", findings[0]);
        assert!(findings[0].contains("safety-relevant"), "{}", findings[0]);
    }

    #[test]
    fn suitability_claim_scan_excludes_terms_of_use_and_the_threat_model_by_rule() {
        // RFC 054 S4's exclusion is a rule, not a convenience: a document whose
        // purpose is to name a standard and disclaim it must be able to.
        let mut docs = suitability_claim_docs();
        assert!(!docs.any(|path| path == "TERMS_OF_USE.md"));
        assert!(!suitability_claim_docs().any(|path| path == "docs/src/threat-model.md"));
    }

    #[test]
    fn suitability_claim_scan_covers_the_third_apex_spec() {
        // Architect review 131 F1: the roadmap/milestones spec was never
        // surveyed when S4's document set was drawn up, so a claim there went
        // unseen until this slice.
        assert!(
            suitability_claim_docs()
                .any(|path| path == "docs/specs/loeres-roadmap-milestones-v1.md")
        );
    }

    #[test]
    fn suitability_claim_scan_masks_a_backticked_term_but_not_its_unbackticked_sibling() {
        let source = "naming `safety-relevant` here is exposition, not a claim\nsafety-relevant unbackticked\n";
        let findings = suitability_claim_findings_in(source, "example.md");
        assert_eq!(findings.len(), 1, "{findings:?}");
        assert!(findings[0].contains("example.md:2"), "{}", findings[0]);
    }

    #[test]
    fn suitability_claim_scan_is_case_insensitive() {
        let findings = suitability_claim_findings_in("Safety-Critical system", "example.md");
        assert_eq!(findings.len(), 1, "{findings:?}");
    }

    #[test]
    fn readme_length_accepts_the_band_and_rejects_either_side() {
        let body = |n: usize| "line\n".repeat(n);
        assert!(super::readme_length_findings(&body(100)).is_empty());
        assert!(super::readme_length_findings(&body(200)).is_empty());
        assert_eq!(super::readme_length_findings(&body(99)).len(), 1);
        assert_eq!(super::readme_length_findings(&body(201)).len(), 1);
    }

    fn readme_with(block: &str) -> String {
        format!(
            "# Loeres\n\n## Overview\n\n```rust\nnot the example\n```\n\n\
             ## Quick Start\n\n```sh\ncargo check\n```\n\n```rust\n{block}```\n\n## More\n"
        )
    }

    fn source_with(region: &str) -> String {
        format!(
            "fn a() {{}}\n// README-EXAMPLE-BEGIN\n{region}// README-EXAMPLE-END\nfn b() {{}}\n"
        )
    }

    #[test]
    fn readme_example_matches_the_marked_region_and_reports_a_changed_digit() {
        let region = "fn step() -> f64 {\n    0.9\n}\n";
        assert!(
            super::readme_example_findings(&readme_with(region), &source_with(region)).is_empty()
        );

        let changed = readme_with("fn step() -> f64 {\n    0.8\n}\n");
        let findings = super::readme_example_findings(&changed, &source_with(region));
        assert_eq!(findings.len(), 1, "{findings:?}");
        assert!(findings[0].contains("does not match"), "{findings:?}");
    }

    #[test]
    fn readme_example_reports_an_over_long_region_and_missing_markers() {
        let long: String = "let x = 0;\n".repeat(20);
        let findings = super::readme_example_findings(&readme_with(&long), &source_with(&long));
        assert!(
            findings.iter().any(|f| f.contains("limit is 19")),
            "{findings:?}"
        );

        let no_markers = super::readme_example_findings(&readme_with("x\n"), "fn a() {}\n");
        assert_eq!(no_markers.len(), 1, "{no_markers:?}");
        assert!(no_markers[0].contains("no complete"), "{no_markers:?}");

        let unclosed = "// README-EXAMPLE-BEGIN\nx\n";
        assert!(super::marked_region(unclosed).is_none());
        assert!(
            super::marked_region(
                "// README-EXAMPLE-BEGIN\n// README-EXAMPLE-BEGIN\n// README-EXAMPLE-END\n"
            )
            .is_none()
        );
    }

    #[test]
    fn quick_start_block_ignores_rust_blocks_before_the_heading() {
        let readme = readme_with("fn real() {}\n");
        assert_eq!(
            super::quick_start_rust_block(&readme).as_deref(),
            Some("fn real() {}\n")
        );
        assert!(super::quick_start_rust_block("# no quick start\n```rust\nx\n```\n").is_none());
    }

    // RFC 038: the per-example README guide and its doc-currency assertions.

    struct ExampleFixture {
        root: PathBuf,
    }

    impl ExampleFixture {
        fn new(directories: &[&str]) -> Self {
            static NEXT_FIXTURE: AtomicUsize = AtomicUsize::new(0);
            let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(format!(
                "../target/xtask-tests/doc-currency-examples-{}-{}",
                std::process::id(),
                NEXT_FIXTURE.fetch_add(1, Ordering::Relaxed)
            ));
            for name in directories {
                fs::create_dir_all(root.join("examples").join(name)).unwrap();
            }
            Self { root }
        }

        fn write_readme(&self, name: &str, body: &str) {
            fs::write(
                self.root.join("examples").join(name).join("README.md"),
                body,
            )
            .unwrap();
        }
    }

    impl Drop for ExampleFixture {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.root);
        }
    }

    #[test]
    fn module_doc_second_paragraph_extracts_a_multi_line_paragraph() {
        let source = "//! Title.\n//!\n//! Line one.\n//! Line two.\n//!\n//! Third paragraph.\n";
        assert_eq!(
            super::module_doc_second_paragraph(source).as_deref(),
            Some("Line one. Line two.")
        );
    }

    #[test]
    fn module_doc_second_paragraph_is_none_when_the_block_has_only_a_title() {
        assert!(super::module_doc_second_paragraph("//! Title only.\n").is_none());
        assert!(super::module_doc_second_paragraph("//! Title only.\n\nfn main() {}\n").is_none());
    }

    #[test]
    fn module_doc_paragraphs_treats_a_bare_marker_line_as_a_blank_separator() {
        // A bare `//!` line (no trailing space) must split paragraphs rather
        // than being swallowed into the surrounding text: `rest` is already
        // `//!`-stripped, and the fallback on a missing space must stay on
        // `rest`, not revert to the original `//!`-prefixed line.
        let source = "//! Title.\n//!\n//! Body.\n";
        assert_eq!(
            super::module_doc_paragraphs(source),
            vec!["Title.".to_owned(), "Body.".to_owned()]
        );
    }

    #[test]
    fn readme_problem_paragraph_skips_the_title_heading() {
        let readme = "# Title\n\nThe problem, reflowed\nto one paragraph.\n\nRun:\n";
        assert_eq!(
            super::readme_problem_paragraph(readme).as_deref(),
            Some("The problem, reflowed to one paragraph.")
        );
        assert!(super::readme_problem_paragraph("# Title only\n").is_none());
    }

    #[test]
    fn extraction_matches_a_reflowed_paragraph_regardless_of_line_wrap() {
        let main_rs = "//! Title.\n//!\n//! Line one.\n//! Line two.\n";
        let readme = "# Title\n\nLine one.\nLine two.\n\nRun it.\n";
        assert!(super::extraction_findings_from("x", main_rs, readme).is_empty());
    }

    #[test]
    fn extraction_reports_a_mismatch_naming_the_example_and_both_texts() {
        let main_rs = "//! Title.\n//!\n//! The real problem statement.\n";
        let readme = "# Title\n\nA different sentence entirely.\n";
        let findings = super::extraction_findings_from("cluster-counted-work", main_rs, readme);
        assert_eq!(findings.len(), 1, "{findings:?}");
        assert!(findings[0].contains("cluster-counted-work"), "{findings:?}");
        assert!(
            findings[0].contains("The real problem statement."),
            "{findings:?}"
        );
        assert!(
            findings[0].contains("A different sentence entirely."),
            "{findings:?}"
        );
    }

    #[test]
    fn extraction_reports_a_missing_second_paragraph_as_a_finding_not_a_panic() {
        let main_rs = "//! Title only, no second paragraph.\n";
        let readme = "# Title\n\nSome problem text.\n";
        let findings = super::extraction_findings_from("x", main_rs, readme);
        assert_eq!(findings.len(), 1, "{findings:?}");
        assert!(findings[0].contains("no second"), "{findings:?}");
    }

    #[test]
    fn extraction_reports_a_missing_readme_paragraph() {
        let main_rs = "//! Title.\n//!\n//! A problem statement.\n";
        let readme = "# Title only\n";
        let findings = super::extraction_findings_from("x", main_rs, readme);
        assert_eq!(findings.len(), 1, "{findings:?}");
        assert!(findings[0].contains("no problem paragraph"), "{findings:?}");
    }

    #[test]
    fn registry_symmetry_accepts_the_real_six_registered_directories() {
        let directories: Vec<String> = super::EXAMPLE_REGISTRY
            .iter()
            .map(|&(name, _)| name.to_owned())
            .collect();
        assert!(super::registry_symmetry_findings(&directories).is_empty());
    }

    #[test]
    fn registry_symmetry_reports_a_registered_name_with_no_directory() {
        let directories: Vec<String> = super::EXAMPLE_REGISTRY
            .iter()
            .skip(1)
            .map(|&(name, _)| name.to_owned())
            .collect();
        let findings = super::registry_symmetry_findings(&directories);
        let missing = super::EXAMPLE_REGISTRY[0].0;
        assert!(
            findings
                .iter()
                .any(|f| f.contains(missing) && f.contains("is registered but")),
            "{findings:?}"
        );
    }

    #[test]
    fn registry_symmetry_reports_an_unregistered_directory() {
        let mut directories: Vec<String> = super::EXAMPLE_REGISTRY
            .iter()
            .map(|&(name, _)| name.to_owned())
            .collect();
        directories.push("not-registered".to_owned());
        let findings = super::registry_symmetry_findings(&directories);
        assert_eq!(findings.len(), 1, "{findings:?}");
        assert!(findings[0].contains("not-registered"), "{findings:?}");
        assert!(findings[0].contains("not registered"), "{findings:?}");
    }

    #[test]
    fn readme_presence_reports_each_directory_missing_a_readme() {
        let fixture = ExampleFixture::new(&["a", "b"]);
        fixture.write_readme("a", "# A\n\nProblem.\n");
        let findings =
            super::readme_presence_findings(&fixture.root, &["a".to_owned(), "b".to_owned()]);
        assert_eq!(
            findings,
            vec!["EXAMPLE README: examples/b has no README.md".to_owned()]
        );
    }

    #[test]
    fn section_after_heading_stops_at_the_next_heading() {
        let markdown = "# Top\n\n## Examples\n\nrow one\nrow two\n\n## Design Notes\n\nother\n";
        assert_eq!(
            super::section_after_heading(markdown, "## Examples"),
            Some("\nrow one\nrow two\n")
        );
        assert!(super::section_after_heading(markdown, "## Missing").is_none());
    }

    #[test]
    fn table_symmetry_reports_both_directions_in_both_tables() {
        let directories = vec!["a".to_owned(), "b".to_owned()];
        let root_readme =
            "# Loeres\n\n## Examples\n\n| [`a`](examples/a/) | p | device |\n\n## Design Notes\n";
        let root_table = super::section_after_heading(root_readme, "## Examples").unwrap();
        let examples_index =
            "# Examples\n\n| [`a`](a/) | p | device |\n| [`c`](c/) | p | device |\n";
        let mut findings = super::table_symmetry_findings(&directories, "README.md", root_table);
        findings.extend(super::table_symmetry_findings(
            &directories,
            "examples/README.md",
            examples_index,
        ));
        assert!(
            findings
                .iter()
                .any(|f| f.contains("examples/b has no row in README.md")),
            "{findings:?}"
        );
        assert!(
            findings
                .iter()
                .any(|f| f.contains("examples/b has no row in examples/README.md")),
            "{findings:?}"
        );
        assert!(
            findings
                .iter()
                .any(|f| f.contains("examples/README.md links examples/c, which does not exist")),
            "{findings:?}"
        );
    }

    #[test]
    fn table_symmetry_ignores_a_backtick_code_link_outside_a_table_row() {
        // A prose "see also" link in the same backtick-code style as a table
        // cell (e.g. `[`README`](../README.md)`) must not be read as a table
        // row naming a directory `README`.
        let directories = vec!["a".to_owned()];
        let index = "# Examples\n\n\
                      | [`a`](a/) | p | device |\n\n\
                      See also: the root [`README`](../README.md).\n";
        let findings = super::table_symmetry_findings(&directories, "examples/README.md", index);
        assert!(findings.is_empty(), "{findings:?}");
    }

    /// RFC 049 S4 §4.3's seven required branches, each on a literal rather
    /// than a real file, so the predicate is exercised rather than merely
    /// satisfied by today's tree.
    fn real_readme_fence() -> String {
        "```toml\n\
         # Cluster / server user\n\
         loeres-cluster        = { version = \"0.24\", features = [\"parallel-rayon\"] }\n\
         loeres-backend-std    = { version = \"0.24\", features = [\"dense\"] }\n\n\
         # Device / edge user\n\
         loeres-device         = { version = \"0.24\", default-features = false }\n\
         loeres-backend-static = { version = \"0.24\", default-features = false, features = [\"owned-arrays\"] }\n\
         ```\n"
            .to_owned()
    }

    #[test]
    fn readme_requirements_accepts_the_four_real_sites_at_the_released_minor() {
        let findings = readme_requirement_findings("README.md", &real_readme_fence(), Some("0.24"));
        assert!(findings.is_empty(), "{findings:?}");
    }

    #[test]
    fn readme_requirements_reports_a_wildcard_naming_the_crate_and_line() {
        let readme = "```toml\nloeres-device = { version = \"0.x\" }\n```\n";
        let findings = readme_requirement_findings("README.md", readme, Some("0.24"));
        assert_eq!(findings.len(), 1, "{findings:?}");
        assert!(findings[0].contains("README.md:2"), "{findings:?}");
        assert!(findings[0].contains("loeres-device"), "{findings:?}");
        assert!(findings[0].contains("wildcard"), "{findings:?}");
    }

    #[test]
    fn readme_requirements_reports_a_stale_minor_and_reads_the_value_rather_than_a_literal() {
        let readme = "```toml\nloeres-device = { version = \"0.23\" }\n```\n";
        let stale = readme_requirement_findings("README.md", readme, Some("0.24"));
        assert_eq!(stale.len(), 1, "{stale:?}");
        assert!(stale[0].contains("README.md:2"), "{stale:?}");
        assert!(stale[0].contains("loeres-device"), "{stale:?}");

        // Same input, the value the site actually names: no finding. This is
        // what proves the function compares against `expected_minor` rather
        // than a literal `"0.24"` baked into the predicate.
        let matching = readme_requirement_findings("README.md", readme, Some("0.23"));
        assert!(matching.is_empty(), "{matching:?}");
    }

    #[test]
    fn readme_requirements_reports_a_wildcard_in_a_per_crate_readme() {
        // Clause 2 over `crates/*/README.md` matches nothing in the tree
        // today — no per-crate README contains `version =` at all — so this
        // synthetic site is the only thing that has ever exercised it.
        let readme = "```toml\nloeres = { version = \"0.x\" }\n```\n";
        let findings = readme_requirement_findings("crates/loeres/README.md", readme, None);
        assert_eq!(findings.len(), 1, "{findings:?}");
        assert!(
            findings[0].contains("crates/loeres/README.md:2"),
            "{findings:?}"
        );
        assert!(findings[0].contains("wildcard"), "{findings:?}");
    }

    #[test]
    fn readme_requirements_with_no_expected_minor_reports_the_wildcard_and_nothing_else() {
        let readme = "```toml\nloeres-device = { version = \"0.x\" }\n```\n";
        let findings = readme_requirement_findings("README.md", readme, None);
        assert_eq!(findings.len(), 1, "{findings:?}");
        assert!(findings[0].contains("wildcard"), "{findings:?}");
        assert!(
            !findings[0].contains("expected"),
            "a clause-1 finding must not also fire: {findings:?}"
        );
    }

    #[test]
    fn readme_requirements_ignores_a_version_line_outside_any_toml_fence() {
        let readme = "Prose mentioning version = \"0.x\" is not a requirement site.\n";
        let findings = readme_requirement_findings("README.md", readme, Some("0.24"));
        assert!(findings.is_empty(), "{findings:?}");
    }

    #[test]
    fn readme_requirements_fails_closed_on_the_dependencies_table_shape() {
        let readme = "```toml\n[dependencies.loeres-device]\nversion = \"0.24\"\n```\n";
        let findings = readme_requirement_findings("README.md", readme, Some("0.24"));
        assert_eq!(findings.len(), 1, "{findings:?}");
        assert!(findings[0].contains("README.md:3"), "{findings:?}");
        assert!(
            findings[0].contains("not a shape this assertion reads"),
            "{findings:?}"
        );
    }

    /// RFC 051 §3.2's five required branches.
    #[test]
    fn import_model_accepts_fences_with_no_version_site() {
        let source = "```toml\n\
                       [dependencies]\n\
                       loeres-cluster = { features = [\"parallel-rayon\"] }  # version: see README.md\n\
                       loeres-backend-std = { features = [\"dense\"] }       # version: see README.md\n\
                       ```\n";
        let findings = import_model_findings("docs/specs/loeres-external-design-v1.md", source);
        assert!(findings.is_empty(), "{findings:?}");
    }

    #[test]
    fn import_model_rejects_a_correct_version_too() {
        // Treatment B asserts the absence of a requirement site, not the
        // wildcard — a *correct* version is still a finding, which is the
        // whole point of B over A.
        let source = "```toml\nloeres-cluster = { version = \"0.24\", features = [\"parallel-rayon\"] }\n```\n";
        let findings = import_model_findings("docs/specs/loeres-external-design-v1.md", source);
        assert_eq!(findings.len(), 1, "{findings:?}");
        assert!(
            findings[0].contains("docs/specs/loeres-external-design-v1.md:2"),
            "{findings:?}"
        );
        assert!(findings[0].contains("loeres-cluster"), "{findings:?}");
    }

    #[test]
    fn import_model_rejects_the_historical_wildcard() {
        let source =
            "```toml\nloeres-device = { version = \"0.x\", default-features = false }\n```\n";
        let findings = import_model_findings("docs/specs/loeres-external-design-v1.md", source);
        assert_eq!(findings.len(), 1, "{findings:?}");
        assert!(findings[0].contains("loeres-device"), "{findings:?}");
    }

    #[test]
    fn import_model_ignores_prose_naming_a_version_outside_a_fence() {
        let source = "The requirement, `version = \"0.24\"`, lives in README.md.\n";
        let findings = import_model_findings("docs/specs/loeres-external-design-v1.md", source);
        assert!(findings.is_empty(), "{findings:?}");
    }

    #[test]
    fn import_model_accepts_the_s1_comment_as_prose_not_a_site() {
        // The one false positive this slice could plausibly ship: the
        // trailing `# version: see README.md` comment must not itself read
        // as a requirement site.
        let source = "```toml\nloeres-cluster = { features = [\"parallel-rayon\"] }  # version: see README.md\n```\n";
        let findings = import_model_findings("docs/specs/loeres-external-design-v1.md", source);
        assert!(findings.is_empty(), "{findings:?}");
    }

    /// RFC 052 §3.7's twelve required branches, each on a literal
    /// reproduction of the real table and the real `CHANGELOG.md` status
    /// set (test 1) or a minimal perturbation of it.
    fn release_table_valid_specifications() -> String {
        "## Release currency\n\n\
         This is the one home for release currency.\n\n\
         | Repository release | Shipped | Carries RFCs |\n\
         |---|---|---|\n\
         | `0.20.2` | 2026-07-30 | 001-021 |\n\
         | `0.21.0` | 2026-09-12 | 001-026 |\n\
         | `0.21.1` | 2026-09-24 | 001-029 |\n\
         | `0.21.2` | 2026-09-24 | 001-030 |\n\
         | `0.21.3` | 2026-09-24 | 001-033 |\n\
         | `0.22.0` | 2026-09-24 | 001-034 |\n\
         | `0.22.1` | 2026-10-07 | 001-036 |\n\
         | `0.22.2` | 2026-10-07 | 001-037 |\n\
         | `0.22.3` | 2026-10-07 | 001-040 |\n\
         | `0.23.0` | 2026-10-08 | 001-042 |\n\
         | `0.24.0` | 2026-10-08 | 001-044 |\n\n\
         **What a version number meant before 2026-12-19.** Before 2026-12-19, `0.31.1`, \
         `0.21.1` and `0.6.3` shipped as patches under a narrower test.\n\n\
         **What is on crates.io.** The newest published version of every Loeres crate is \
         `0.24.0`, published on 2026-10-08. It carries RFCs 001-044.\n\n\
         Historical notes follow.\n"
            .to_owned()
    }

    fn release_table_valid_changelog() -> String {
        "## [0.24.1] — unreleased\n\
         **Release status:** unreleased\n\n\
         ## [0.24.0] — 2026-10-08\n\
         **Release status:** released (tagged 2026-10-08, distributed 2026-10-08); published to \
         crates.io\n\n\
         ## [0.23.0] — 2026-10-08\n\
         **Release status:** released (tagged 2026-10-08, distributed 2026-10-08); published to \
         crates.io\n\n\
         ## [0.22.3] — 2026-10-07\n\
         **Release status:** released (tagged 2026-10-07, distributed 2026-10-07); published to \
         crates.io\n\n\
         ## [0.22.2] — 2026-10-07\n\
         **Release status:** released (tagged 2026-10-07, distributed 2026-10-07); published to \
         crates.io\n\n\
         ## [0.22.1] — 2026-10-07\n\
         **Release status:** released (tagged 2026-10-07, distributed 2026-10-07); published to \
         crates.io\n\n\
         ## [0.22.0] — 2026-09-24\n\
         **Release status:** released (tagged 2026-09-24, distributed 2026-09-24); not published \
         to crates.io\n\n\
         ## [0.21.3] — 2026-09-24\n\
         **Release status:** released (tagged 2026-09-24, distributed 2026-09-24); not published \
         to crates.io\n\n\
         ## [0.21.2] — 2026-09-24\n\
         **Release status:** released (tagged 2026-09-24, distributed 2026-09-24); not published \
         to crates.io\n\n\
         ## [0.21.1] — 2026-09-24\n\
         **Release status:** released (tagged 2026-09-24, distributed 2026-09-24); not published \
         to crates.io\n\n\
         ## [0.21.0] — 2026-09-12\n\
         **Release status:** released (tagged 2026-09-12, distributed 2026-09-12); not published \
         to crates.io\n\n\
         ## [0.20.2] — 2026-07-22\n\
         **Release status:** released (tagged 2026-07-22, distributed 2026-07-30); published to \
         crates.io\n\n\
         ## [0.20.1] — 2026-07-17\n\
         **Release status:** withdrawn candidate\n"
            .to_owned()
    }

    #[test]
    fn release_table_accepts_the_real_table_and_the_real_status_set() {
        let findings = release_table_findings(
            &release_table_valid_specifications(),
            &release_table_valid_changelog(),
            Some("0.24.0"),
            Some("RFCs 001-044"),
            Some("0.24.0"),
        );
        assert!(findings.is_empty(), "{findings:?}");
    }

    #[test]
    fn release_table_reports_a_released_version_with_no_row() {
        let specifications = release_table_valid_specifications()
            .replace("| `0.22.1` | 2026-10-07 | 001-036 |\n", "");
        let findings = release_table_findings(
            &specifications,
            &release_table_valid_changelog(),
            Some("0.24.0"),
            Some("RFCs 001-044"),
            Some("0.24.0"),
        );
        assert!(
            findings
                .iter()
                .any(|f| f.contains("0.22.1") && f.contains("no row")),
            "{findings:?}"
        );
    }

    #[test]
    fn release_table_reports_an_extra_row_for_an_unreleased_version() {
        let specifications = release_table_valid_specifications().replace(
            "| `0.24.0` | 2026-10-08 | 001-044 |\n",
            "| `0.24.0` | 2026-10-08 | 001-044 |\n| `0.24.1` | 2026-10-30 | 001-044 |\n",
        );
        let findings = release_table_findings(
            &specifications,
            &release_table_valid_changelog(),
            Some("0.24.0"),
            Some("RFCs 001-044"),
            Some("0.24.0"),
        );
        assert!(
            findings
                .iter()
                .any(|f| f.contains("0.24.1") && f.contains("unreleased")),
            "{findings:?}"
        );
    }

    #[test]
    fn release_table_reports_two_rows_out_of_order() {
        let specifications = release_table_valid_specifications().replace(
            "| `0.20.2` | 2026-07-30 | 001-021 |\n| `0.21.0` | 2026-09-12 | 001-026 |\n",
            "| `0.21.0` | 2026-09-12 | 001-026 |\n| `0.20.2` | 2026-07-30 | 001-021 |\n",
        );
        let findings = release_table_findings(
            &specifications,
            &release_table_valid_changelog(),
            Some("0.24.0"),
            Some("RFCs 001-044"),
            Some("0.24.0"),
        );
        assert!(
            findings
                .iter()
                .any(|f| f.contains("0.21.0") && f.contains("0.20.2") && f.contains("ascending")),
            "{findings:?}"
        );
    }

    #[test]
    fn release_table_reports_a_shipped_cell_carrying_the_tagged_date() {
        // Review 118 F1 as a test: `0.20.2` is tagged `2026-07-22` and
        // distributed `2026-07-30`; the cell must be the latter.
        let specifications = release_table_valid_specifications().replace(
            "| `0.20.2` | 2026-07-30 | 001-021 |",
            "| `0.20.2` | 2026-07-22 | 001-021 |",
        );
        let findings = release_table_findings(
            &specifications,
            &release_table_valid_changelog(),
            Some("0.24.0"),
            Some("RFCs 001-044"),
            Some("0.24.0"),
        );
        assert!(
            findings
                .iter()
                .any(|f| f.contains("0.20.2") && f.contains("distributed `2026-07-30`")),
            "{findings:?}"
        );
    }

    #[test]
    fn release_table_reports_a_last_row_not_the_reconciled_release() {
        let findings = release_table_findings(
            &release_table_valid_specifications(),
            &release_table_valid_changelog(),
            Some("0.23.0"),
            Some("RFCs 001-044"),
            Some("0.24.0"),
        );
        assert!(
            findings
                .iter()
                .any(|f| f.contains("0.24.0") && f.contains("0.23.0")),
            "{findings:?}"
        );
    }

    #[test]
    fn release_table_accepts_the_cut_window_with_no_findings() {
        // Review 118 F2 as a test, and the one not to skip: `implemented_scope`
        // runs ahead of every row during a release cut. Equality would fail
        // this; the inequality must not.
        let findings = release_table_findings(
            &release_table_valid_specifications(),
            &release_table_valid_changelog(),
            Some("0.24.0"),
            Some("RFCs 001-052"),
            Some("0.24.0"),
        );
        assert!(findings.is_empty(), "{findings:?}");
    }

    #[test]
    fn release_table_reports_a_last_row_maximum_exceeding_the_scope() {
        let findings = release_table_findings(
            &release_table_valid_specifications(),
            &release_table_valid_changelog(),
            Some("0.24.0"),
            Some("RFCs 001-040"),
            Some("0.24.0"),
        );
        assert!(
            findings
                .iter()
                .any(|f| f.contains("44") && f.contains("40")),
            "{findings:?}"
        );
    }

    #[test]
    fn release_table_reports_a_decreasing_carries_sequence() {
        let specifications = release_table_valid_specifications().replace(
            "| `0.22.0` | 2026-09-24 | 001-034 |",
            "| `0.22.0` | 2026-09-24 | 001-030 |",
        );
        let findings = release_table_findings(
            &specifications,
            &release_table_valid_changelog(),
            Some("0.24.0"),
            Some("RFCs 001-044"),
            Some("0.24.0"),
        );
        assert!(
            findings
                .iter()
                .any(|f| f.contains("0.22.0") && f.contains("decreases")),
            "{findings:?}"
        );
    }

    #[test]
    fn release_table_scope_with_a_gap_parses_to_its_true_maximum() {
        let findings = release_table_findings(
            &release_table_valid_specifications(),
            &release_table_valid_changelog(),
            Some("0.24.0"),
            Some("RFCs 001-040, 042-044"),
            Some("0.24.0"),
        );
        assert!(findings.is_empty(), "{findings:?}");
    }

    #[test]
    fn release_table_reports_the_crates_io_paragraph_naming_an_unpublished_version() {
        let specifications = release_table_valid_specifications().replace(
            "The newest published version of every Loeres crate is `0.24.0`, published on \
             2026-10-08. It carries RFCs 001-044.",
            "The newest published version of every Loeres crate is `0.22.0`, published on \
             2026-09-24. It carries RFCs 001-034.",
        );
        let findings = release_table_findings(
            &specifications,
            &release_table_valid_changelog(),
            Some("0.24.0"),
            Some("RFCs 001-044"),
            Some("0.24.0"),
        );
        assert!(
            findings
                .iter()
                .any(|f| f.contains("0.24.0") && f.contains("crates.io")),
            "{findings:?}"
        );
    }

    #[test]
    fn release_table_reports_a_malformed_row() {
        let specifications = release_table_valid_specifications().replace(
            "| `0.24.0` | 2026-10-08 | 001-044 |\n",
            "| `0.24.0` | 2026-10-08 |\n",
        );
        let findings = release_table_findings(
            &specifications,
            &release_table_valid_changelog(),
            Some("0.24.0"),
            Some("RFCs 001-044"),
            Some("0.24.0"),
        );
        assert!(
            findings.iter().any(|f| f.contains("malformed row")),
            "{findings:?}"
        );
    }

    /// RFC 052 corrections §5's six required branches. The twelve tests
    /// above are unedited, per §7.
    ///
    /// RFC 060 S1/S2 moved `newest_published_version`'s own call out of
    /// `release_table_crates_io_paragraph` and up to the caller both
    /// consumers share; this test moves with it; below,
    /// `release_table_crates_io_paragraph_names_the_value_it_is_given`
    /// covers clause 5's own comparison against a passed-in value.
    #[test]
    fn newest_published_version_selects_the_newest_published_not_the_newest_released() {
        // Architect review 119 F1 as a test: `0.24.0` is the newest
        // *released* version but (here) not published; the function must
        // select `0.23.0`, the newest version that *is* published, not
        // `0.24.0` just because `0.24.0` is the newest release.
        let changelog = release_table_valid_changelog().replace(
            "## [0.24.0] — 2026-10-08\n\
             **Release status:** released (tagged 2026-10-08, distributed 2026-10-08); \
             published to crates.io\n\n",
            "## [0.24.0] — 2026-10-08\n\
             **Release status:** released (tagged 2026-10-08, distributed 2026-10-08); not \
             published to crates.io\n\n",
        );
        let (newest, findings) = newest_published_version(&changelog);
        assert_eq!(newest, Some("0.23.0".to_owned()), "{findings:?}");
        assert!(findings.is_empty(), "{findings:?}");
    }

    /// RFC 060 proof 2, end to end through S1's new source: with `0.26.0`
    /// published, a README still at `0.25` is reported, naming the crate
    /// and the site — clause 1 still catches a stale README once its
    /// source is `newest_published_version` rather than `last_reconciled`.
    #[test]
    fn clause_one_end_to_end_catches_a_readme_stale_against_the_newest_published_version() {
        let changelog = "## [0.26.0] — 2026-12-05\n\
             **Release status:** released (tagged 2026-12-05, distributed 2026-12-05); \
             published to crates.io\n\n"
            .to_owned();
        let (newest_published, findings) = newest_published_version(&changelog);
        assert_eq!(newest_published, Some("0.26.0".to_owned()), "{findings:?}");
        assert!(findings.is_empty(), "{findings:?}");

        let expected_minor = newest_published.as_deref().and_then(major_minor);
        let readme = "```toml\nloeres-cluster = { version = \"0.25\" }\n```\n";
        let findings = readme_requirement_findings("README.md", readme, expected_minor.as_deref());
        assert_eq!(findings.len(), 1, "{findings:?}");
        assert!(findings[0].contains("README.md:2"), "{findings:?}");
        assert!(findings[0].contains("loeres-cluster"), "{findings:?}");
        assert!(findings[0].contains("0.26"), "{findings:?}");
    }

    /// RFC 060 proof 3, end to end: with nothing marked published, clause 1
    /// is skipped (S3's second `None` meaning) but clause 2 still catches a
    /// wildcard requirement in the same README.
    #[test]
    fn clause_one_end_to_end_skips_when_nothing_is_published_and_clause_two_still_runs() {
        let changelog = "## [0.26.0] — 2026-12-05\n\
             **Release status:** released (tagged 2026-12-05, distributed 2026-12-05); not \
             published to crates.io\n\n"
            .to_owned();
        let (newest_published, findings) = newest_published_version(&changelog);
        assert_eq!(newest_published, None, "{findings:?}");
        assert!(findings.is_empty(), "{findings:?}");

        let expected_minor = newest_published.as_deref().and_then(major_minor);
        let readme = "```toml\nloeres-device = { version = \"0.x\" }\n```\n";
        let findings = readme_requirement_findings("README.md", readme, expected_minor.as_deref());
        assert_eq!(findings.len(), 1, "{findings:?}");
        assert!(findings[0].contains("wildcard"), "{findings:?}");
        assert!(
            !findings[0].contains("expected"),
            "clause 1 must stay skipped, not fire alongside clause 2: {findings:?}"
        );
    }

    /// RFC 060 proof 5, in its own literal numbers: `0.25.2` published and
    /// `0.26.0` released-not-published — `expected_minor` must be `0.25`,
    /// the published-but-older version, not `0.26` just because `0.26.0`
    /// is the newer release.
    #[test]
    fn proof_five_published_older_beats_released_newer_unpublished() {
        let changelog = "## [0.26.0] — 2026-12-05\n\
             **Release status:** released (tagged 2026-12-05, distributed 2026-12-05); not \
             published to crates.io\n\n\
             ## [0.25.2] — 2026-12-03\n\
             **Release status:** released (tagged 2026-12-03, distributed 2026-12-03); \
             published to crates.io\n\n"
            .to_owned();
        let (newest_published, findings) = newest_published_version(&changelog);
        assert_eq!(newest_published, Some("0.25.2".to_owned()), "{findings:?}");
        assert!(findings.is_empty(), "{findings:?}");
        let expected_minor = newest_published.as_deref().and_then(major_minor);
        assert_eq!(expected_minor, Some("0.25".to_owned()));
    }

    #[test]
    fn paragraph_states_newest_published_is_not_satisfied_by_a_mention_elsewhere() {
        // The failing case first (0.29.0 item B1): a paragraph whose lead
        // sentence still names `0.23.0`, but which also names `0.24.0`
        // later as an unrelated aside -- exactly the shape measured during
        // `0.28.0`'s F20 proof. The old `contains` check would pass here;
        // the predicate must not.
        let paragraph = "The newest published version of every Loeres crate is `0.23.0`, \
                          published on 2026-10-08. It carries RFCs 001-042, unaffected by the \
                          `0.24.0` documentation fix that followed.";
        assert!(
            paragraph.contains("`0.24.0`"),
            "the masking precondition must hold for this test to mean anything"
        );
        assert!(!paragraph_states_newest_published(paragraph, "0.24.0"));

        // Restored: a paragraph whose lead sentence actually states it.
        assert!(paragraph_states_newest_published(
            "The newest published version of every Loeres crate is `0.24.0`, published on \
             2026-10-08. It carries RFCs 001-044.",
            "0.24.0"
        ));
    }

    #[test]
    fn release_table_crates_io_paragraph_names_the_value_it_is_given() {
        // Clause 5 no longer computes `newest_published` itself (RFC 060
        // S2); this pins its own comparison against whatever value its
        // caller threads in, independent of `newest_published_version`.
        let specifications = release_table_valid_specifications().replace(
            "The newest published version of every Loeres crate is `0.24.0`, published on \
             2026-10-08. It carries RFCs 001-044.",
            "The newest published version of every Loeres crate is `0.22.0`, published on \
             2026-09-24. It carries RFCs 001-034.",
        );
        let findings = release_table_findings(
            &specifications,
            &release_table_valid_changelog(),
            Some("0.24.0"),
            Some("RFCs 001-044"),
            Some("0.23.0"),
        );
        assert!(
            findings
                .iter()
                .any(|f| f.contains("0.23.0") && f.contains("crates.io")),
            "{findings:?}"
        );
    }

    /// Repair handoff S4: proved against the live `CHANGELOG.md` and
    /// `docs/src/specifications.md` before this test was written (both
    /// failure branches), then pinned here as a fixture so the proof does
    /// not depend on a real file on disk.
    #[test]
    fn release_table_patch_test_paragraph_reports_a_missing_version_number() {
        let specifications = release_table_valid_specifications()
            .replace("`0.21.1` and `0.6.3` shipped", "`0.21.1` shipped");
        let findings = release_table_findings(
            &specifications,
            &release_table_valid_changelog(),
            Some("0.24.0"),
            Some("RFCs 001-044"),
            Some("0.24.0"),
        );
        assert!(
            findings
                .iter()
                .any(|f| f.contains("0.6.3") && f.contains("must name")),
            "{findings:?}"
        );
    }

    #[test]
    fn release_table_patch_test_paragraph_reports_a_missing_paragraph() {
        let specifications = release_table_valid_specifications().replace(
            "**What a version number meant before 2026-12-19.**",
            "**Some heading.**",
        );
        let findings = release_table_findings(
            &specifications,
            &release_table_valid_changelog(),
            Some("0.24.0"),
            Some("RFCs 001-044"),
            Some("0.24.0"),
        );
        assert!(
            findings
                .iter()
                .any(|f| f.contains("has no") && f.contains("paragraph")),
            "{findings:?}"
        );
    }

    #[test]
    fn release_table_crates_io_reports_no_published_version_when_none_is() {
        let changelog = release_table_valid_changelog()
            .replace("; published to crates.io", "; not published to crates.io");
        let findings = release_table_findings(
            &release_table_valid_specifications(),
            &changelog,
            Some("0.24.0"),
            Some("RFCs 001-044"),
            None,
        );
        assert!(
            findings
                .iter()
                .any(|f| f.contains("names no version published to crates.io")),
            "{findings:?}"
        );
    }

    #[test]
    fn newest_published_version_fails_closed_on_an_unrecognized_publication_clause() {
        // Moved from `release_table_findings` (RFC 060 S2): the finding is
        // `is_published`'s own, raised inside `newest_published_version`
        // itself now that its sole consumer is the caller that computes it
        // once, not `release_table_crates_io_paragraph`.
        let changelog = release_table_valid_changelog().replace(
            "## [0.22.0] — 2026-09-24\n\
             **Release status:** released (tagged 2026-09-24, distributed 2026-09-24); not \
             published to crates.io\n\n",
            "## [0.22.0] — 2026-09-24\n\
             **Release status:** released (tagged 2026-09-24, distributed 2026-09-24); \
             published on request\n\n",
        );
        let (newest, findings) = newest_published_version(&changelog);
        assert_eq!(newest, Some("0.24.0".to_owned()), "{findings:?}");
        assert_eq!(findings.len(), 1, "{findings:?}");
        assert!(
            findings
                .iter()
                .any(|f| f.contains("0.22.0") && f.contains("neither")),
            "{findings:?}"
        );
    }

    /// RFC 060 S2 / proof 4: calling `newest_published_version` once and
    /// threading only its *value* (never its findings) to both consumers
    /// must not duplicate the unparseable-clause finding. A careless S2 —
    /// recomputing it inside either consumer — would report it twice; this
    /// asserts the count, not mere presence (a `contains` check also
    /// passes on a duplicate).
    #[test]
    fn newest_published_is_computed_once_and_its_finding_does_not_duplicate_across_consumers() {
        let changelog = release_table_valid_changelog().replace(
            "## [0.22.0] — 2026-09-24\n\
             **Release status:** released (tagged 2026-09-24, distributed 2026-09-24); not \
             published to crates.io\n\n",
            "## [0.22.0] — 2026-09-24\n\
             **Release status:** released (tagged 2026-09-24, distributed 2026-09-24); \
             published on request\n\n",
        );
        let (newest_published, publication_findings) = newest_published_version(&changelog);

        let expected_minor = newest_published.as_deref().and_then(major_minor);
        let readme_findings = readme_requirement_findings(
            "README.md",
            "```toml\nloeres = { version = \"0.24\" }\n```\n",
            expected_minor.as_deref(),
        );
        let release_findings = release_table_findings(
            &release_table_valid_specifications(),
            &changelog,
            Some("0.24.0"),
            Some("RFCs 001-044"),
            newest_published.as_deref(),
        );

        let occurrences = publication_findings
            .iter()
            .chain(readme_findings.iter())
            .chain(release_findings.iter())
            .filter(|f| f.contains("0.22.0") && f.contains("neither"))
            .count();
        assert_eq!(
            occurrences, 1,
            "publication={publication_findings:?} readme={readme_findings:?} \
             release={release_findings:?}"
        );
    }

    #[test]
    fn release_table_shipped_reports_a_missing_distributed_field() {
        // Pins F2's refactor against regression: the existing clause-3
        // finding must still fire when the parenthesised group has no
        // `distributed` field at all.
        let changelog = release_table_valid_changelog().replace(
            "## [0.20.2] — 2026-07-22\n\
             **Release status:** released (tagged 2026-07-22, distributed 2026-07-30); \
             published to crates.io\n\n",
            "## [0.20.2] — 2026-07-22\n\
             **Release status:** released (tagged 2026-07-22); published to crates.io\n\n",
        );
        let findings = release_table_findings(
            &release_table_valid_specifications(),
            &changelog,
            Some("0.24.0"),
            Some("RFCs 001-044"),
            Some("0.24.0"),
        );
        assert!(
            findings
                .iter()
                .any(|f| f.contains("0.20.2") && f.contains("no valid")),
            "{findings:?}"
        );
    }

    #[test]
    fn release_table_shipped_reports_an_unparseable_distributed_date() {
        let changelog = release_table_valid_changelog().replace(
            "## [0.20.2] — 2026-07-22\n\
             **Release status:** released (tagged 2026-07-22, distributed 2026-07-30); \
             published to crates.io\n\n",
            "## [0.20.2] — 2026-07-22\n\
             **Release status:** released (tagged 2026-07-22, distributed 2026-13-99); \
             published to crates.io\n\n",
        );
        let findings = release_table_findings(
            &release_table_valid_specifications(),
            &changelog,
            Some("0.24.0"),
            Some("RFCs 001-044"),
            Some("0.24.0"),
        );
        assert!(
            findings
                .iter()
                .any(|f| f.contains("0.20.2") && f.contains("no valid")),
            "{findings:?}"
        );
    }

    #[test]
    fn release_table_reports_exactly_one_finding_when_the_header_is_missing() {
        let specifications = release_table_valid_specifications().replace(
            "| Repository release | Shipped | Carries RFCs |",
            "| Repository release | Shipped date | Carries RFCs |",
        );
        let findings = release_table_findings(
            &specifications,
            &release_table_valid_changelog(),
            Some("0.24.0"),
            Some("RFCs 001-044"),
            Some("0.24.0"),
        );
        assert_eq!(findings.len(), 1, "{findings:?}");
        assert!(findings[0].contains("no table header"), "{findings:?}");
    }

    /// RFC 053 S3.4's eight required branches.
    #[test]
    fn phase_reference_to_an_undefined_phase_fails() {
        let defined: BTreeSet<String> = ["I".to_owned()].into_iter().collect();
        let files = vec![(
            PathBuf::from("doc.md"),
            "See Phase II for details.\n".to_owned(),
        )];
        let findings = phase_reference_findings(&files, &defined);
        assert_eq!(findings.len(), 1, "{findings:?}");
        assert!(findings[0].contains("Phase II"), "{findings:?}");
        assert!(findings[0].contains("doc.md:1"), "{findings:?}");
    }

    #[test]
    fn phase_vii_fails_proving_a_roman_run_not_an_enumeration() {
        let defined: BTreeSet<String> = ["I", "II", "III", "IV", "V", "VI"]
            .iter()
            .map(|s| (*s).to_owned())
            .collect();
        let files = vec![(
            PathBuf::from("doc.md"),
            "A future Phase VII would need defining.\n".to_owned(),
        )];
        let findings = phase_reference_findings(&files, &defined);
        assert_eq!(findings.len(), 1, "{findings:?}");
        assert!(findings[0].contains("Phase VII"), "{findings:?}");
    }

    #[test]
    fn an_undefined_reference_inside_backticks_passes_and_unbackticked_fails() {
        let defined: BTreeSet<String> = ["I".to_owned()].into_iter().collect();
        let quoted = vec![(
            PathBuf::from("doc.md"),
            "Quoting `Phase IX` as text.\n".to_owned(),
        )];
        assert!(
            phase_reference_findings(&quoted, &defined).is_empty(),
            "a backticked reference must not be checked"
        );

        let real = vec![(
            PathBuf::from("doc.md"),
            "Citing Phase IX for real.\n".to_owned(),
        )];
        let findings = phase_reference_findings(&real, &defined);
        assert_eq!(findings.len(), 1, "{findings:?}");
    }

    #[test]
    fn arabic_phase_2_does_not_match() {
        let defined: BTreeSet<String> = BTreeSet::new();
        let files = vec![(
            PathBuf::from("doc.md"),
            "Phase 2 is the static backend.\n".to_owned(),
        )];
        let findings = phase_reference_findings(&files, &defined);
        assert!(findings.is_empty(), "{findings:?}");
    }

    #[test]
    fn a_state_of_in_progress_fails_closed() {
        let phases = vec![DestinationPhase {
            numeral: "I".to_owned(),
            state: "in progress".to_owned(),
            rfcs: Vec::new(),
        }];
        let findings = phase_state_findings(&phases);
        assert_eq!(findings.len(), 1, "{findings:?}");
    }

    #[test]
    fn a_state_of_unscheduled_fails_the_substring_trap() {
        // The literal a `contains("scheduled")` implementation would pass.
        let phases = vec![DestinationPhase {
            numeral: "II".to_owned(),
            state: "unscheduled".to_owned(),
            rfcs: Vec::new(),
        }];
        let findings = phase_state_findings(&phases);
        assert_eq!(findings.len(), 1, "{findings:?}");
        assert!(findings[0].contains("unscheduled"), "{findings:?}");
    }

    #[test]
    fn a_shipped_phase_naming_an_accepted_not_done_rfc_fails() {
        let phases = vec![DestinationPhase {
            numeral: "I".to_owned(),
            state: "shipped".to_owned(),
            rfcs: vec!["047".to_owned()],
        }];
        let done_numbers: BTreeSet<u32> = [49, 50, 51].into_iter().collect();
        let all_numbers: BTreeSet<u32> = [47, 49, 50, 51].into_iter().collect();
        let findings = phase_rfc_findings(&phases, &done_numbers, &all_numbers);
        assert_eq!(findings.len(), 1, "{findings:?}");
        assert!(findings[0].contains("047"), "{findings:?}");
    }

    #[test]
    fn a_deferred_phase_naming_no_rfc_passes() {
        let phases = vec![DestinationPhase {
            numeral: "II".to_owned(),
            state: "deferred".to_owned(),
            rfcs: Vec::new(),
        }];
        let done_numbers: BTreeSet<u32> = BTreeSet::new();
        let all_numbers: BTreeSet<u32> = BTreeSet::new();
        let findings = phase_rfc_findings(&phases, &done_numbers, &all_numbers);
        assert!(findings.is_empty(), "{findings:?}");
    }

    /// RFC 053 Amendment 2 (0.29.0 item C): the trap named in the handoff,
    /// proved before the branch was trusted to pass. `deferred` must stay
    /// entirely unconstrained even when it names RFCs that are not done --
    /// Phases IV, V and VI must not start failing the moment this branch
    /// lands.
    #[test]
    fn a_deferred_phase_naming_an_undone_rfc_still_passes() {
        let phases = vec![DestinationPhase {
            numeral: "IV".to_owned(),
            state: "deferred".to_owned(),
            rfcs: vec!["099".to_owned()],
        }];
        let done_numbers: BTreeSet<u32> = BTreeSet::new();
        let all_numbers: BTreeSet<u32> = BTreeSet::new();
        let findings = phase_rfc_findings(&phases, &done_numbers, &all_numbers);
        assert!(findings.is_empty(), "{findings:?}");
    }

    #[test]
    fn a_scheduled_phase_naming_no_rfc_fails() {
        let phases = vec![DestinationPhase {
            numeral: "V".to_owned(),
            state: "scheduled".to_owned(),
            rfcs: Vec::new(),
        }];
        let done_numbers: BTreeSet<u32> = BTreeSet::new();
        let all_numbers: BTreeSet<u32> = BTreeSet::new();
        let findings = phase_rfc_findings(&phases, &done_numbers, &all_numbers);
        assert_eq!(findings.len(), 1, "{findings:?}");
        assert!(findings[0].contains("names no RFC"), "{findings:?}");
    }

    /// RFC 053 Amendment 3: the gap the amendment closes. Before it, a
    /// `scheduled` phase naming an RFC that resolves nowhere under `rfcs/`
    /// passed clean -- the only spelling of "authorized, design not yet
    /// written" the gate accepted was a reference to nothing.
    #[test]
    fn a_scheduled_phase_naming_a_nonexistent_rfc_fails() {
        let phases = vec![DestinationPhase {
            numeral: "IV".to_owned(),
            state: "scheduled".to_owned(),
            rfcs: vec!["099".to_owned()],
        }];
        let done_numbers: BTreeSet<u32> = BTreeSet::new();
        let all_numbers: BTreeSet<u32> = BTreeSet::new();
        let findings = phase_rfc_findings(&phases, &done_numbers, &all_numbers);
        assert_eq!(findings.len(), 1, "{findings:?}");
        assert!(findings[0].contains("names RFC 099"), "{findings:?}");
        assert!(
            findings[0].contains("does not resolve to a file under rfcs/"),
            "{findings:?}"
        );
    }

    /// The branch fired before it was trusted to pass: a `scheduled` phase
    /// whose every named RFC is already in `rfcs/done/` is the honest
    /// signal that it should be `shipped`, not `scheduled`.
    #[test]
    fn a_scheduled_phase_whose_every_rfc_is_already_done_fails() {
        let phases = vec![DestinationPhase {
            numeral: "V".to_owned(),
            state: "scheduled".to_owned(),
            rfcs: vec!["049".to_owned(), "050".to_owned()],
        }];
        let done_numbers: BTreeSet<u32> = [49, 50].into_iter().collect();
        let all_numbers: BTreeSet<u32> = [49, 50].into_iter().collect();
        let findings = phase_rfc_findings(&phases, &done_numbers, &all_numbers);
        assert_eq!(findings.len(), 1, "{findings:?}");
        assert!(findings[0].contains("should be `shipped`"), "{findings:?}");
    }

    /// Restored: a genuinely part-landed `scheduled` phase -- at least one
    /// named RFC resolved, at least one not -- passes clean.
    #[test]
    fn a_part_landed_scheduled_phase_passes() {
        let phases = vec![DestinationPhase {
            numeral: "V".to_owned(),
            state: "scheduled".to_owned(),
            rfcs: vec!["049".to_owned(), "099".to_owned()],
        }];
        let done_numbers: BTreeSet<u32> = [49].into_iter().collect();
        let all_numbers: BTreeSet<u32> = [49, 99].into_iter().collect();
        let findings = phase_rfc_findings(&phases, &done_numbers, &all_numbers);
        assert!(findings.is_empty(), "{findings:?}");
    }

    /// Release 0.27.2 I1 item 3: the field must be read with its
    /// continuation line joined, wrapped exactly as RFC 058's is — the
    /// phase numeral on the second line, after a line break mid-sentence.
    #[test]
    fn governing_scoping_field_joins_a_wrapped_continuation_line() {
        let source = "# RFC 999\n\n\
             **Governing scoping.** RFC 047 properties **A**, **D** and **E**, and\n\
             `rfcs/destination-sequence.md` Phase III, *the front door's contract*.\n\n\
             The next paragraph, not part of the field.\n";
        let field = governing_scoping_field(source).expect("field present");
        assert!(field.contains("rfcs/destination-sequence.md"), "{field:?}");
        assert!(field.contains("Phase III"), "{field:?}");
        assert!(!field.contains('\n'), "{field:?}");
        assert!(!field.contains("next paragraph"), "{field:?}");
    }

    #[test]
    fn governing_scoping_phase_numerals_requires_both_the_path_and_a_numeral() {
        // RFC 058's real shape: both present, in file-path-then-phase order.
        assert_eq!(
            governing_scoping_phase_numerals(
                "RFC 047 properties A, D and E, and `rfcs/destination-sequence.md` Phase III, \
                 the front door's contract."
            ),
            vec!["III".to_owned()]
        );
        // RFC 054's real shape: phase named before the path, reverse order —
        // still in scope, since the spec's conjunction names no order.
        assert_eq!(
            governing_scoping_phase_numerals(
                "This is **Phase II** of `rfcs/destination-sequence.md`, and it is the whole \
                 of Phase II's work."
            ),
            vec!["II".to_owned(), "II".to_owned()]
        );
        // RFC 049's real shape: a phase named, but the sequence file's path
        // is not cited in the same field — out of scope by the conjunction.
        assert!(
            governing_scoping_phase_numerals("RFC 047 Phase I — stop misdirecting.").is_empty()
        );
        // The path alone, no phase numeral named.
        assert!(
            governing_scoping_phase_numerals("See `rfcs/destination-sequence.md` for context.")
                .is_empty()
        );
    }

    /// Release 0.27.2 I1 item 4: a literal pair where a `done/` RFC claims
    /// a phase and that phase's `RFCs.` field omits the RFC's number must
    /// produce exactly one finding — a clean result has not been earned
    /// until this fires.
    #[test]
    fn a_claimed_phase_that_does_not_name_the_rfc_back_fires_once() {
        let files = vec![(
            PathBuf::from("rfcs/done/099-a-literal-pair.md"),
            "# RFC 099\n\n\
             **Governing scoping.** `rfcs/destination-sequence.md` Phase V, the channel.\n\n\
             Body.\n"
                .to_owned(),
        )];
        let phases = vec![DestinationPhase {
            numeral: "V".to_owned(),
            state: "deferred".to_owned(),
            rfcs: Vec::new(),
        }];
        let findings = governing_scoping_findings(&files, &phases);
        assert_eq!(findings.len(), 1, "{findings:?}");
        assert!(findings[0].contains("099"), "{findings:?}");
        assert!(findings[0].contains("Phase V"), "{findings:?}");
    }

    /// Found live on the real tree while proving I1 fires: RFC 058's own
    /// field names `Phase III` twice in its own prose (once introducing
    /// it, once in "so Phase III's contract cannot be written on it"),
    /// which the first version of `governing_scoping_findings` reported
    /// as two findings for the one real cause — exactly architect review
    /// 123 F1's mistake. A mismatched phase named twice in one field must
    /// still produce exactly one finding.
    #[test]
    fn a_phase_named_twice_in_one_field_still_fires_once() {
        let files = vec![(
            PathBuf::from("rfcs/done/099-a-literal-pair.md"),
            "# RFC 099\n\n\
             **Governing scoping.** `rfcs/destination-sequence.md` Phase V, the channel. Also \
             see Phase V's own remaining work below.\n\n\
             Body.\n"
                .to_owned(),
        )];
        let phases = vec![DestinationPhase {
            numeral: "V".to_owned(),
            state: "deferred".to_owned(),
            rfcs: Vec::new(),
        }];
        let findings = governing_scoping_findings(&files, &phases);
        assert_eq!(findings.len(), 1, "{findings:?}");
    }

    #[test]
    fn a_claimed_phase_that_does_name_the_rfc_back_passes() {
        let files = vec![(
            PathBuf::from("rfcs/done/099-a-literal-pair.md"),
            "# RFC 099\n\n\
             **Governing scoping.** `rfcs/destination-sequence.md` Phase V, the channel.\n\n\
             Body.\n"
                .to_owned(),
        )];
        let phases = vec![DestinationPhase {
            numeral: "V".to_owned(),
            state: "deferred".to_owned(),
            rfcs: vec!["099".to_owned()],
        }];
        assert!(governing_scoping_findings(&files, &phases).is_empty());
    }

    #[test]
    fn a_file_outside_rfcs_done_is_not_examined_even_if_it_names_a_phase() {
        let files = vec![(
            PathBuf::from("rfcs/handoffs/099-x/implementation-handoff.md"),
            "**Governing scoping.** `rfcs/destination-sequence.md` Phase V, the channel.\n"
                .to_owned(),
        )];
        let phases = vec![DestinationPhase {
            numeral: "V".to_owned(),
            state: "deferred".to_owned(),
            rfcs: Vec::new(),
        }];
        assert!(governing_scoping_findings(&files, &phases).is_empty());
    }

    /// Release 0.27.2 I1 item 5: the real-tree coverage, asserted before
    /// emptiness, in the shape of `conformance.rs`'s `visited == 52`. The
    /// handoff's own fact table said this number was 1; measuring it
    /// (rather than trusting the table, as its own §1 instructs) found
    /// RFC 054 also names a phase in its `Governing scoping` field, so
    /// the real figure was 2.
    ///
    /// `0.28.0` moves RFC 064 into `rfcs/done/` with a `Governing scoping`
    /// field naming Phase III, taking the figure to **3**. The pin moving
    /// with the tree is the point: this assertion is what made the cut
    /// declare the new RFC here instead of leaving the coverage figure to
    /// drift. `cargo xtask check` does not run the test suite, so the
    /// release gate is where it surfaced.
    #[test]
    fn governing_scoping_findings_examines_exactly_six_rfcs_on_the_real_tree_and_is_clean() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .expect("xtask's manifest dir has a parent")
            .to_path_buf();
        let sequence_source =
            fs::read_to_string(root.join("rfcs/destination-sequence.md")).expect("sequence file");
        let phases = parse_destination_phases(&sequence_source);

        let mut paths = Vec::new();
        super::link_audit::collect_md(&root, &mut paths);
        let files: Vec<(PathBuf, String)> = paths
            .into_iter()
            .filter(|path| is_under_rfcs_done(path))
            .filter_map(|path| fs::read_to_string(&path).ok().map(|source| (path, source)))
            .collect();

        let examined = files
            .iter()
            .filter(|(_, source)| {
                governing_scoping_field(source)
                    .is_some_and(|field| !governing_scoping_phase_numerals(&field).is_empty())
            })
            .count();
        assert_eq!(
            examined, 6,
            "expected RFC 054, RFC 058, RFC 064, RFC 066, RFC 067 and RFC 068 only"
        );

        let findings = governing_scoping_findings(&files, &phases);
        assert!(findings.is_empty(), "{findings:?}");
    }

    /// RFC 053 Amendment 1 clause 4 (corrections handoff C2)'s two
    /// required branches.
    #[test]
    fn a_duplicated_numeral_fails_once_naming_it() {
        let phases = vec![
            DestinationPhase {
                numeral: "I".to_owned(),
                state: "shipped".to_owned(),
                rfcs: vec!["049".to_owned()],
            },
            DestinationPhase {
                numeral: "I".to_owned(),
                state: "deferred".to_owned(),
                rfcs: Vec::new(),
            },
        ];
        let findings = phase_numeral_sequence_findings(&phases);
        assert_eq!(findings.len(), 1, "{findings:?}");
        assert!(findings[0].contains("Phase I"), "{findings:?}");
    }

    #[test]
    fn a_gap_in_the_sequence_fails_naming_the_missing_numeral() {
        let phases = vec![
            DestinationPhase {
                numeral: "I".to_owned(),
                state: "deferred".to_owned(),
                rfcs: Vec::new(),
            },
            DestinationPhase {
                numeral: "II".to_owned(),
                state: "deferred".to_owned(),
                rfcs: Vec::new(),
            },
            DestinationPhase {
                numeral: "IV".to_owned(),
                state: "deferred".to_owned(),
                rfcs: Vec::new(),
            },
        ];
        let findings = phase_numeral_sequence_findings(&phases);
        assert_eq!(findings.len(), 1, "{findings:?}");
        assert!(findings[0].contains("III"), "{findings:?}");
    }

    #[test]
    fn a_stray_four_digit_numeral_yields_exactly_one_gap_finding() {
        // Review 123 F1: `## Phase VI` → `## Phase M` once enumerated 994
        // individually-true findings for one cause. `assert_eq!(len, 1)`
        // is the point of this test, asserted before the contents.
        let phases = ["I", "II", "III", "IV", "V", "M"]
            .iter()
            .map(|numeral| DestinationPhase {
                numeral: (*numeral).to_owned(),
                state: "deferred".to_owned(),
                rfcs: Vec::new(),
            })
            .collect::<Vec<_>>();
        let findings = phase_numeral_sequence_findings(&phases);
        assert_eq!(findings.len(), 1, "{findings:?}");
        assert!(findings[0].contains("VI"), "{findings:?}");
        assert!(findings[0].contains('M'), "{findings:?}");
    }

    /// RFC 062 S6 proof: the claim table is a count of eleven — ten plus
    /// RFC 074 §4's citation-form row, now enforced — and every citation in
    /// it resolves against the real tree — re-measured here, not trusted
    /// from the row text, the same discipline §5's own "measured twice"
    /// note asks of the citation author.
    #[test]
    fn all_eleven_documentation_convention_citations_resolve() {
        assert_eq!(DOCUMENTATION_CONVENTION_CITATIONS.len(), 11);
        let findings = citation_findings(DOCUMENTATION_CONVENTION_CITATIONS);
        assert!(findings.is_empty(), "{findings:?}");
    }

    /// RFC 062 S6 proof: a citation naming a function that does not exist
    /// is refused, with a finding that names the row — not a silent pass,
    /// and not a finding that only an implementer reading the source could
    /// trace back to which row broke.
    #[test]
    fn a_broken_citation_produces_a_finding_naming_its_row() {
        let broken: &[(&str, &str, &str)] = &[(
            "a deliberately fictitious row",
            "doc_currency.rs",
            "this_function_does_not_exist",
        )];
        let findings = citation_findings(broken);
        assert_eq!(findings.len(), 1, "{findings:?}");
        assert!(
            findings[0].contains("a deliberately fictitious row"),
            "{findings:?}"
        );
        assert!(
            findings[0].contains("this_function_does_not_exist"),
            "{findings:?}"
        );
    }

    // -----------------------------------------------------------------
    // RFC 063 S3: table cell counts (the self-test vectors are
    // `rfcs/handoffs/063-…/implementation-handoff.md` §5.1, reproduced
    // here as data rather than as a second implementation per §5.1's own
    // closing instruction)
    // -----------------------------------------------------------------

    /// §5.1 vector 1: a body row with more cells than its header — the
    /// detector must be proved to fire, by count, not merely "find
    /// something" (RFC 063 §2.3 item 5; `0.27.0` shipped two checks that
    /// examined nothing and reported zero).
    #[test]
    fn mode_b_a_body_row_with_excess_cells_is_exactly_one_finding() {
        let source = "| a | b |\n|---|---|\n| x | y | z |\n";
        let findings = table_findings_in(Path::new("t.md"), source);
        assert_eq!(findings.len(), 1, "{findings:?}");
        assert!(findings[0].contains("mode B"), "{findings:?}");
    }

    /// §5.1 vector 2: a header whose cell count disagrees with its
    /// delimiter row — mode A, which destroys the whole table (RFC 063
    /// §2.3 item 6: a check that only catches mode B would have passed
    /// `effectiveness.md`). Exactly one finding, not one per downstream
    /// row (RFC 063 fact 7/A2.3; architect review 123 F1).
    #[test]
    fn mode_a_a_header_delimiter_mismatch_is_exactly_one_finding() {
        let source = "| c | d | e |\n|---|---|\n| 1 | 2 |\n";
        let findings = table_findings_in(Path::new("t.md"), source);
        assert_eq!(findings.len(), 1, "{findings:?}");
        assert!(findings[0].contains("mode A"), "{findings:?}");
    }

    /// §5.1 vector 3, "the regression that matters": a cell whose
    /// content carries a backslash-escaped bar inside a code span must
    /// not be flagged — a naive `split('|')` (or one that masks code
    /// spans and then still counts raw bars) reports this as a
    /// mismatch; `0.27.0` shipped that exact mistake twice in one
    /// afternoon.
    #[test]
    fn a_correctly_escaped_bar_inside_a_code_span_is_zero_findings() {
        let source = "| bound | refusals |\n|---|---|\n| `tolerance · max\\|Qᵢᵢ\\|` | 0 |\n";
        let findings = table_findings_in(Path::new("t.md"), source);
        assert_eq!(findings.len(), 0, "{findings:?}");
    }

    /// RFC 063 fact 5/6: a *plain*, unescaped bar inside a code span
    /// still splits the cell — this is `docs/src/effectiveness.md`'s
    /// original defect before its fix added the backslashes. Without
    /// this behaviour the check would have passed the exact row that
    /// motivated it.
    #[test]
    fn an_unescaped_bar_inside_a_code_span_still_splits_the_cell() {
        let source = "| a | b |\n|---|---|\n| `x|y` | 0 |\n";
        let findings = table_findings_in(Path::new("t.md"), source);
        assert_eq!(findings.len(), 1, "{findings:?}");
        assert!(findings[0].contains("mode B"), "{findings:?}");
    }

    /// RFC 063 A2.6: GFM renders no table inside a fence, so an example
    /// table *shown* in one — exactly what this handoff's own §5.1 does
    /// — must not be flagged. This is the only false positive the
    /// architect's detector ever produced, found by applying it to the
    /// document that specifies it.
    #[test]
    fn a_malformed_table_inside_a_fenced_code_block_is_not_flagged() {
        let source = "```text\n| c | d | e |\n|---|---|\n| 1 | 2 |\n```\n";
        let findings = table_findings_in(Path::new("t.md"), source);
        assert_eq!(findings.len(), 0, "{findings:?}");
    }

    /// Independent body-row mismatches under one valid header are
    /// independent causes, not one cascading defect — "one finding per
    /// cause" must not collapse genuinely distinct rows into either 1
    /// or (the bug this guards against) every row after the first.
    #[test]
    fn two_independent_mismatched_body_rows_are_two_findings() {
        let source = "| a | b |\n|---|---|\n| x | y | z |\n| p | q |\n| m | n | o |\n";
        let findings = table_findings_in(Path::new("t.md"), source);
        assert_eq!(findings.len(), 2, "{findings:?}");
    }

    /// A table with two or more columns whose header and delimiter agree
    /// renders correctly and must report nothing — the ordinary case,
    /// checked so the above vectors are not the only passing input.
    #[test]
    fn a_well_formed_table_is_zero_findings() {
        let source =
            "prose\n\n| a | b | c |\n|---|---|---|\n| 1 | 2 | 3 |\n| 4 | 5 | 6 |\n\nmore prose\n";
        let findings = table_findings_in(Path::new("t.md"), source);
        assert_eq!(findings.len(), 0, "{findings:?}");
    }

    /// An ordinary horizontal rule or setext-heading underline (`---`,
    /// no pipe) must never be mistaken for a one-cell delimiter row —
    /// `table_row_cells` requires at least one `|` precisely to prevent
    /// this.
    #[test]
    fn a_horizontal_rule_is_never_mistaken_for_a_delimiter_row() {
        let source = "Some Heading\n---\n\nMore text\n\n---\n\nEven more text\n";
        let findings = table_findings_in(Path::new("t.md"), source);
        assert_eq!(findings.len(), 0, "{findings:?}");
    }

    #[test]
    fn is_under_rfcs_done_matches_only_the_done_folder() {
        assert!(is_under_rfcs_done(Path::new(
            "./rfcs/done/000-rfc-lifecycle-policy.md"
        )));
        assert!(is_under_rfcs_done(Path::new(
            "rfcs/done/061-a-precondition-a-stranger-cannot-violate-silently.md"
        )));
        assert!(!is_under_rfcs_done(Path::new(
            "rfcs/handoffs/063-claims-held-where-they-are-made/implementation-handoff.md"
        )));
        assert!(!is_under_rfcs_done(Path::new("docs/src/effectiveness.md")));
        assert!(!is_under_rfcs_done(Path::new(
            "rfcs/accepted/063-claims-held-where-they-are-made.md"
        )));
    }

    /// RFC 063 Amendment 1 A1.1: `rfcs/done/` is excluded by design, so
    /// the real tree's current-facing markdown — everything this scan
    /// actually reaches — must report zero findings. `rfcs/done/` itself
    /// is proved, separately and by hand against fact 4, to still hold
    /// its three known, out-of-scope malformed files; this test is the
    /// regression guard for everything S3 *does* cover.
    #[test]
    fn the_real_current_facing_tree_has_no_malformed_table() {
        // `cargo test`'s working directory is `xtask/`, not the repo root
        // `cargo xtask doc-currency` runs from — resolve the real root so
        // this scans the real tree rather than passing vacuously over an
        // empty one (exactly the `0.27.0` failure mode this slice exists
        // to rule out, and the one this test itself first shipped with).
        let root = Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .expect("xtask's manifest dir has a parent")
            .to_path_buf();
        // Release 0.27.2 I5 / architect review 150 N2: asserting emptiness
        // alone never distinguished "clean" from "root resolution broke
        // and nothing was scanned" — the same vacuity hole the test above
        // this one was once protected from only *indirectly*, by a
        // sibling test's continued existence. Count what was examined
        // before asserting it is clean.
        //
        // Architect review 151 N3: a **floor**, not a census, and the
        // handoff that specified this asked for the wrong shape. It said
        // to copy `conformance.rs`'s `assert_eq!(visited, 52, ...)`; that
        // is right for a curated fixture corpus whose count is a
        // meaningful fact, and wrong for a file census that ordinary
        // documentation edits move — 143 became 145 in two days, two of
        // those files being this release's own handoff and scope
        // document. The hole guarded here is "scanned nothing"; a filter
        // inversion would land at the `rfcs/done/` count (63) or at 0.
        // Both sit far below this floor, so the floor rules out every
        // failure an exact count would, without failing on each commit
        // that adds a markdown file and without teaching the next reader
        // to bump a number on faith.
        let mut paths = Vec::new();
        super::link_audit::collect_md(&root, &mut paths);
        let examined = paths.iter().filter(|p| !is_under_rfcs_done(p)).count();
        assert!(
            examined > 100,
            "only {examined} current-facing markdown files examined, which looks vacuous"
        );
        let findings = table_cell_findings_under(&root);
        assert!(findings.is_empty(), "{findings:?}");
    }

    /// The same scan, over the real `rfcs/done/` tree with the exclusion
    /// bypassed, pinned to RFC 063 fact 4/A2.5's measured state: exactly
    /// four findings across exactly three files, all under `rfcs/done/`.
    /// If this test ever sees a finding outside `rfcs/done/`, or a
    /// different count, that is this check's own scope or counting
    /// logic drifting — stop and report, per the handoff's own
    /// instruction, rather than updating the number to match.
    #[test]
    fn rfcs_done_still_holds_exactly_the_four_known_findings() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .expect("xtask's manifest dir has a parent")
            .join("rfcs/done");
        let mut paths = Vec::new();
        super::link_audit::collect_md(&root, &mut paths);
        let mut findings = Vec::new();
        for path in paths {
            let Ok(source) = fs::read_to_string(&path) else {
                continue;
            };
            findings.extend(table_findings_in(&path, &source));
        }
        assert_eq!(findings.len(), 4, "{findings:?}");
        let mut files: Vec<String> = findings
            .iter()
            .filter_map(|f| f.split(':').next().map(str::to_owned))
            .collect();
        files.sort();
        files.dedup();
        assert_eq!(files.len(), 3, "{findings:?}");
    }

    /// Architect review 170 N1: RFC 068 Amendment 2 withdrew the range form.
    /// One sentence naming `D1-D14` must satisfy **nothing** -- not even
    /// the two bare ids at its ends -- because the hyphen keeps the whole
    /// span as a single token that fails `parse_d_id`, rather than
    /// splitting into two bare tokens either side of it.
    #[test]
    fn scope_document_named_row_ids_rejects_the_range_form() {
        let named = scope_document_named_row_ids("Rows D1-D14 are all deferred.");
        assert!(named.is_empty(), "{named:?}");
    }

    #[test]
    fn scope_document_named_row_ids_still_accepts_bare_ids() {
        let named = scope_document_named_row_ids("See D1, D4 and D14 for detail.");
        assert_eq!(
            named,
            BTreeSet::from(["D1".to_owned(), "D4".to_owned(), "D14".to_owned()])
        );
    }

    #[test]
    fn scope_document_named_row_ids_does_not_match_d_inside_a_longer_word() {
        let named = scope_document_named_row_ids("D14x and xD14 are not row ids.");
        assert!(named.is_empty(), "{named:?}");
    }

    /// Architect review 170 N2: a bolded id cell, in a file whose other
    /// cells already use bold, must still be read as the row -- not
    /// silently dropped from both the citation check and the `Confirmed`
    /// check.
    #[test]
    fn deferral_register_rows_recognizes_a_bolded_id() {
        let source = "| # | item |\n|---|---|\n\
                       | **D14** | an item | post-`0.30.1` |\n";
        let rows = deferral_register_rows(source);
        assert_eq!(rows.len(), 1, "{rows:?}");
        assert_eq!(rows[0].id, "D14");
        assert_eq!(rows[0].confirmed, "post-`0.30.1`");
    }

    #[test]
    fn deferral_register_rows_still_recognizes_a_bare_id() {
        let source = "| D4 | an item | post-`0.30.1` |\n";
        let rows = deferral_register_rows(source);
        assert_eq!(rows.len(), 1, "{rows:?}");
        assert_eq!(rows[0].id, "D4");
    }

    #[test]
    fn deferral_register_rows_ignores_a_non_row_line() {
        let source = "| # | item |\n|---|---|\n| not a row | an item |\n";
        assert!(deferral_register_rows(source).is_empty());
    }

    /// RFC 068 §9 proof 10 / RFC 064 A1.2's own lesson: a row not named,
    /// and a row named but confirmed for the wrong cycle, are two
    /// independent defects. Each is proven alone, and then together, so a
    /// mechanism that only ever checked one of the two could not pass this.
    #[test]
    fn deferral_rows_confirmed_for_cycle_catches_an_unnamed_row() {
        let named = BTreeSet::new();
        let rows = vec![DeferralRow {
            id: "D4".to_owned(),
            confirmed: "post-`0.30.1`".to_owned(),
        }];
        let findings =
            deferral_rows_confirmed_for_cycle(&named, &rows, "post-`0.30.1`", "scope.md");
        assert_eq!(findings.len(), 1, "{findings:?}");
        assert!(
            findings[0].contains("does not name row `D4`"),
            "{findings:?}"
        );
    }

    #[test]
    fn deferral_rows_confirmed_for_cycle_catches_a_stale_confirmed_cycle() {
        let named = BTreeSet::from(["D4".to_owned()]);
        let rows = vec![DeferralRow {
            id: "D4".to_owned(),
            confirmed: "post-`0.30.0`".to_owned(),
        }];
        let findings =
            deferral_rows_confirmed_for_cycle(&named, &rows, "post-`0.30.1`", "scope.md");
        assert_eq!(findings.len(), 1, "{findings:?}");
        assert!(
            findings[0].contains("is confirmed `post-`0.30.0``, not `post-`0.30.1``"),
            "{findings:?}"
        );
    }

    #[test]
    fn deferral_rows_confirmed_for_cycle_catches_both_defects_independently() {
        let named = BTreeSet::new();
        let rows = vec![DeferralRow {
            id: "D4".to_owned(),
            confirmed: "post-`0.30.0`".to_owned(),
        }];
        let findings =
            deferral_rows_confirmed_for_cycle(&named, &rows, "post-`0.30.1`", "scope.md");
        assert_eq!(findings.len(), 2, "{findings:?}");
    }

    #[test]
    fn deferral_rows_confirmed_for_cycle_is_silent_when_both_hold() {
        let named = BTreeSet::from(["D4".to_owned()]);
        let rows = vec![DeferralRow {
            id: "D4".to_owned(),
            confirmed: "post-`0.30.1`".to_owned(),
        }];
        let findings =
            deferral_rows_confirmed_for_cycle(&named, &rows, "post-`0.30.1`", "scope.md");
        assert!(findings.is_empty(), "{findings:?}");
    }

    /// A minimal synthetic changelog, released-only, for slice A's own
    /// tests -- distinct from `release_table_valid_changelog` (which pins
    /// a full release-table fixture with a published/not-published split
    /// for `newest_published_version`'s own tests) because this function
    /// must not be exercised through that helper (see its doc comment).
    fn minimal_changelog_with_newest_released(version: &str) -> String {
        format!(
            "## [{version}] — 2026-12-19\n\n\
             **Release status:** released (tagged 2026-12-19, distributed 2026-12-19); \
             published to crates.io\n\n\
             ## [0.30.0] — 2026-11-01\n\n\
             **Release status:** released (tagged 2026-11-01, distributed 2026-11-01); \
             published to crates.io\n"
        )
    }

    #[test]
    fn newest_released_version_ignores_unreleased_and_picks_the_newest_released() {
        let changelog = format!(
            "## [0.32.0] — unreleased\n\n**Release status:** unreleased\n\n{}",
            minimal_changelog_with_newest_released("0.31.1")
        );
        let (triple, version) = newest_released_version(&changelog).expect("a released version");
        assert_eq!(triple, (0, 31, 1));
        assert_eq!(version, "0.31.1");
    }

    /// Review 119 F1's own case, restated for the released-only helper:
    /// an unpublished `0.24.0` is still the newest *released* version, and
    /// this function -- unlike `newest_published_version` -- must say so.
    #[test]
    fn newest_released_version_does_not_require_publication() {
        let changelog = "## [0.24.0] — 2026-10-08\n\n\
                          **Release status:** released (tagged 2026-10-08, distributed \
                          2026-10-08); not published to crates.io\n";
        let (triple, version) = newest_released_version(changelog).expect("a released version");
        assert_eq!(triple, (0, 24, 0));
        assert_eq!(version, "0.24.0");
    }

    /// 0.32.0 slice A, proof 1: a stale yardstick fires -- the directory
    /// names `0.31.0`, strictly older than the `0.31.1` the synthetic
    /// changelog marks released.
    #[test]
    fn stale_scope_directory_finding_fires_when_the_directory_names_an_older_version() {
        let changelog = minimal_changelog_with_newest_released("0.31.1");
        let finding = stale_scope_directory_finding(
            "rfcs/handoffs/0.31.0-scope/x.md",
            "0.31.0",
            (0, 31, 0),
            &changelog,
        );
        let finding = finding.expect("an older directory version must raise a finding");
        assert!(finding.contains("0.31.0"), "{finding}");
        assert!(finding.contains("0.31.1"), "{finding}");
        assert!(finding.starts_with("DEFERRAL:"), "{finding}");
    }

    /// RFC handoff `0.33.0-scope/followup-handoff-cycle-directory-naming.md`
    /// S1: the comparison moved from `<` to `<=`, since the directory now
    /// names the version being developed. Equal used to pass; it is now the
    /// exact case the flip exists to catch -- the case the `<` comparison
    /// would have passed and the old `post-<released>-scope` convention's own
    /// name for a cycle that already ended.
    #[test]
    fn stale_scope_directory_finding_fires_when_equal() {
        let changelog = minimal_changelog_with_newest_released("0.31.1");
        let finding = stale_scope_directory_finding("scope.md", "0.31.1", (0, 31, 1), &changelog);
        let finding =
            finding.expect("a directory equal to the newest release must raise a finding");
        assert!(finding.contains("strictly greater"), "{finding}");
    }

    /// A directory naming a version *newer* than the newest released one is
    /// the ordinary state between a scope document and the release it
    /// precedes, and must still pass.
    #[test]
    fn stale_scope_directory_finding_is_silent_when_newer() {
        let changelog = minimal_changelog_with_newest_released("0.31.1");
        assert!(
            stale_scope_directory_finding("scope.md", "0.32.0", (0, 32, 0), &changelog).is_none()
        );
    }

    // Handoff `0.33.0-scope/followup-handoff-register-closure-checks.md` S1
    // -- the deferral register's closure checks, re-run by a gate.

    #[test]
    fn deferral_closure_checks_covers_exactly_the_twelve_rows_in_scope() {
        let ids: Vec<&str> = DEFERRAL_CLOSURE_CHECKS.iter().map(|&(id, _)| id).collect();
        assert_eq!(
            ids,
            vec![
                "D1", "D2", "D3", "D5", "D6", "D8", "D9", "D10", "D12", "D14", "D15", "D16"
            ],
            "D7 (already an enforced gate row) and D13 (review-evidence's own figure) stay out"
        );
    }

    #[test]
    fn count_matching_lines_counts_lines_not_occurrences() {
        // D9/D10/D14/D15/D16's own shape: `grep -c` counts matching
        // *lines*, so two occurrences on one line must count once, not
        // twice -- the opposite trap from D5's (which counts occurrences).
        assert_eq!(count_matching_lines("needle needle\nother\n", "needle"), 1);
        assert_eq!(count_matching_lines("needle\nneedle\n", "needle"), 2);
        assert_eq!(count_matching_lines("nothing here\n", "needle"), 0);
    }

    #[test]
    fn count_matching_lines_fires_on_drift_for_each_of_the_five_grep_c_rows() {
        // D9: the evidence-directory suffix generator's format string.
        let present = "    \".git-exclude/release-evidence/{}-v{}\",\n";
        assert_eq!(count_matching_lines(present, "release-evidence/{}-v{}"), 1);
        assert_eq!(
            count_matching_lines("retired\n", "release-evidence/{}-v{}"),
            0
        );
        // D10: the publication-line generator.
        let present = "**Publication:** not performed or authorized\n";
        assert_eq!(
            count_matching_lines(present, "not performed or authorized"),
            1
        );
        assert_eq!(
            count_matching_lines(
                "**Publication:** published\n",
                "not performed or authorized"
            ),
            0
        );
        // D14: no release entry records a yank.
        assert_eq!(count_matching_lines("## [0.30.0]\n", "yanked in"), 0);
        assert_eq!(count_matching_lines("yanked in 0.30.0\n", "yanked in"), 1);
        // D15: the colour-fragile diagnostic is unpinned.
        assert_eq!(
            count_matching_lines("stderr.lines()\n", "CARGO_TERM_COLOR"),
            0
        );
        assert_eq!(
            count_matching_lines(
                "std::env::set_var(\"CARGO_TERM_COLOR\", \"never\");\n",
                "CARGO_TERM_COLOR"
            ),
            1
        );
        // D16: the door's machine-readable promise stays retired.
        assert_eq!(
            count_matching_lines("one format only\n", "no machine-readable output"),
            0
        );
        assert_eq!(
            count_matching_lines(
                "there is no machine-readable output\n",
                "no machine-readable output"
            ),
            1
        );
    }

    #[test]
    fn count_deferred_within_phase_heading_reads_the_heading_and_the_next_two_lines_only() {
        // D1/D2's own shape: `grep -A 2 '^## Phase <roman> —' … | grep -c
        // 'deferred'`. The em dash anchor is load-bearing -- passing the
        // unanchored prefix would also match "## Phase VI" from "## Phase
        // V", which is the row's own recorded trap; this function is
        // given the exact anchor rather than discovering it, so the test
        // instead shows the *window* is bounded to the heading plus two
        // lines, not the rest of the document.
        let content = "## Phase V — the channel.\n\
                        deferred\n\
                        still deferred\n\
                        this line is outside the window and says deferred too\n";
        assert_eq!(
            count_deferred_within_phase_heading(content, "## Phase V —"),
            2
        );
        // Drift: Phase VI's status window no longer says `deferred` at all.
        let drifted = "## Phase VI — the gates half.\n\
                        shipped\n\
                        nothing to see\n";
        assert_eq!(
            count_deferred_within_phase_heading(drifted, "## Phase VI —"),
            0
        );
        // No matching heading at all.
        assert_eq!(
            count_deferred_within_phase_heading("no headings here\n", "## Phase V —"),
            0
        );
    }

    #[test]
    fn count_loeres_prefixed_tokens_counts_occurrences_not_lines() {
        // D5's own recorded trap: four names on three lines, so a
        // line-based count must not equal the occurrence-based one.
        let content = "loeres::Foo loeres::Bar\nloeres::Baz\nloeres::Qux\n";
        assert_eq!(count_loeres_prefixed_tokens(content), 4);
        assert_eq!(
            content.lines().filter(|l| l.contains("loeres::")).count(),
            3
        );
        // Drift: one name loses its prefix, becoming invisible to the scan.
        let drifted = "loeres::Foo Bar\nloeres::Baz\nloeres::Qux\n";
        assert_eq!(count_loeres_prefixed_tokens(drifted), 3);
    }

    #[test]
    fn count_door_exit_traits_members_matches_the_real_constant() {
        // D6 reads the live imported constant rather than re-parsing its
        // source declaration (review request states this judgement call).
        assert_eq!(count_door_exit_traits_members(), DOOR_EXIT_TRAITS.len());
        assert_eq!(count_door_exit_traits_members(), 4);
    }

    #[test]
    fn count_non_table_lines_over_100_chars_counts_characters_not_bytes() {
        // D12's own recorded trap: `awk`'s `length()` is locale-aware and
        // counts characters. An em dash is three bytes but one character,
        // so a line of 90 ASCII characters plus 10 em dashes is 100
        // characters (not over 100, must not fire) but 120 bytes (over
        // 100, which a byte-based port would wrongly fire on).
        let ninety_ascii = "a".repeat(90);
        let ten_em_dashes = "—".repeat(10);
        assert_eq!((ninety_ascii.clone() + &ten_em_dashes).chars().count(), 100);
        assert_eq!((ninety_ascii.clone() + &ten_em_dashes).len(), 120);
        let content = format!("{ninety_ascii}{ten_em_dashes}\nshort line\n");
        assert_eq!(
            count_non_table_lines_over_100_chars(&content),
            0,
            "exactly 100 characters must not count as over 100"
        );
        // One more character tips it over.
        let over = format!("a{ninety_ascii}{ten_em_dashes}\n");
        assert_eq!(count_non_table_lines_over_100_chars(&over), 1);
        // A table row long enough to trip the naive length check must not
        // count: `!/^\|/` excludes it.
        let table_row = format!("|{}|\n", "x".repeat(105));
        assert_eq!(count_non_table_lines_over_100_chars(&table_row), 0);
    }

    #[test]
    fn count_test_attribute_lines_counts_test_lines_not_files() {
        // D8's own shape: `grep -c '#\[test\]'` per `.rs` file, summed
        // across the files `find … -name '*.rs'` returns.
        assert_eq!(count_test_attribute_lines("fn x() {}\n"), 0);
        assert_eq!(
            count_test_attribute_lines("#[test]\nfn a() {}\n#[test]\nfn b() {}\n"),
            2
        );
    }

    /// D3's and D8's shared primitive: a recursive file count / walk,
    /// against a scratch directory tree rather than the real one, so the
    /// count is pinned independent of what `conformance/` or
    /// `device-size-reference/` happen to hold today.
    #[test]
    fn list_files_recursive_counts_every_file_at_every_depth() {
        let root = std::env::temp_dir().join(format!(
            "doc-currency-list-files-recursive-test-{}",
            std::process::id()
        ));
        let nested = root.join("nested");
        fs::create_dir_all(&nested).expect("create scratch directory tree");
        fs::write(root.join("a.txt"), "a").expect("write a.txt");
        fs::write(root.join("b.toml"), "b").expect("write b.toml");
        fs::write(nested.join("c.rs"), "c").expect("write c.rs");
        let found = list_files_recursive(&root).expect("walk the scratch tree");
        assert_eq!(found.len(), 3, "{found:?}");
        fs::remove_dir_all(&root).expect("clean up the scratch directory tree");
    }

    fn verification_chapter_fixture() -> String {
        "# Verification & Evidence\n\n\
         ## The gate set\n\n\
         | Gate | Class | Asserts |\n\
         |---|---|---|\n\
         | `host-check` | Enforced | a |\n\
         | `zero-bleed` | Enforced | b |\n\
         | `no-std` | Enforced | c |\n\n\
         ## Claims that are deliberately kept apart\n\n\
         more text\n"
            .to_owned()
    }

    #[test]
    fn verification_chapter_gate_names_reads_the_gate_set_table_in_order() {
        let names = verification_chapter_gate_names(&verification_chapter_fixture());
        assert_eq!(names, vec!["host-check", "zero-bleed", "no-std"]);
    }

    #[test]
    fn verification_chapter_gate_names_stops_at_the_next_heading() {
        // The fixture's next section's prose is not a table row at all, so
        // this also covers `table_row_cells` returning `None` for it --
        // proof that the scan does not run past "## The gate set" by
        // accident.
        let names = verification_chapter_gate_names(&verification_chapter_fixture());
        assert!(!names.iter().any(|n| n == "more"));
    }

    #[test]
    fn verification_chapter_gate_table_findings_is_clean_when_names_and_order_agree() {
        let findings = verification_chapter_gate_table_findings(
            &verification_chapter_fixture(),
            &["host-check", "zero-bleed", "no-std"],
        );
        assert!(findings.is_empty(), "{findings:?}");
    }

    /// 0.32.0 slice C, proof 7's first half: one row removed from the
    /// chapter must fire as a membership defect, named by gate.
    #[test]
    fn verification_chapter_gate_table_findings_fires_when_a_row_is_removed() {
        let chapter =
            verification_chapter_fixture().replace("| `zero-bleed` | Enforced | b |\n", "");
        assert!(
            !chapter.contains("zero-bleed"),
            "the mutation must remove the row"
        );
        let findings = verification_chapter_gate_table_findings(
            &chapter,
            &["host-check", "zero-bleed", "no-std"],
        );
        assert_eq!(findings.len(), 1, "{findings:?}");
        assert!(findings[0].contains("zero-bleed"), "{findings:?}");
        assert!(findings[0].contains("no row"), "{findings:?}");
    }

    /// Proof 7's second half: the same two sets, transposed, must fire as
    /// an order defect distinct from the membership check above -- proof
    /// that order is asserted separately rather than folded into set
    /// equality, which an equal-sets comparison alone would pass.
    #[test]
    fn verification_chapter_gate_table_findings_fires_when_two_rows_are_transposed() {
        let chapter = verification_chapter_fixture();
        assert!(chapter.contains("| `host-check` |") && chapter.contains("| `zero-bleed` |"));
        let findings = verification_chapter_gate_table_findings(
            &chapter,
            // Transposed relative to the chapter's own order.
            &["zero-bleed", "host-check", "no-std"],
        );
        assert_eq!(findings.len(), 1, "{findings:?}");
        assert!(findings[0].contains("runner's own order"), "{findings:?}");
    }

    #[test]
    fn verification_chapter_gate_table_findings_is_clean_on_the_real_chapter() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .expect("xtask's manifest dir has a parent")
            .to_path_buf();
        let chapter = fs::read_to_string(root.join(VERIFICATION_CHAPTER_PATH))
            .expect("docs/src/verification.md");
        let runner_names = super::release_gate::gate_names();
        let findings = verification_chapter_gate_table_findings(&chapter, &runner_names);
        assert!(findings.is_empty(), "{findings:?}");
        assert_eq!(runner_names.len(), 21, "{runner_names:?}");
    }

    #[test]
    fn parse_d_id_rejects_a_hyphenated_token() {
        assert_eq!(parse_d_id("D14"), Some(14));
        assert_eq!(parse_d_id("D1-D14"), None);
        assert_eq!(parse_d_id("D"), None);
        assert_eq!(parse_d_id("Dx"), None);
    }

    /// RFC 068 S4: `ROADMAP.md` must link both files, each checked
    /// independently so a mechanism that only recognised one could not
    /// pass this.
    #[test]
    fn roadmap_points_forward_findings_requires_both_links() {
        let both = "See rfcs/destination-sequence.md and rfcs/deferral-register.md.";
        assert!(roadmap_points_forward_findings(both).is_empty());

        let only_sequence = "See rfcs/destination-sequence.md.";
        let findings = roadmap_points_forward_findings(only_sequence);
        assert_eq!(findings.len(), 1, "{findings:?}");
        assert!(findings[0].contains("deferral-register.md"), "{findings:?}");

        let only_register = "See rfcs/deferral-register.md.";
        let findings = roadmap_points_forward_findings(only_register);
        assert_eq!(findings.len(), 1, "{findings:?}");
        assert!(
            findings[0].contains("destination-sequence.md"),
            "{findings:?}"
        );

        let neither = "Nothing here.";
        assert_eq!(roadmap_points_forward_findings(neither).len(), 2);
    }

    /// RFC 068 S1: the chapter's fenced reader commands are the asserted
    /// copy of the `xtask` constants, following `check_sparse_index_url_documented`'s
    /// precedent. Mutating the fence must fail naming the expected text;
    /// the real constants, fenced correctly, must pass.
    #[test]
    fn check_fenced_block_claim_matches_the_real_identity_constants() {
        let good = format!(
            "```text\n{}\n```\n",
            published_identity::PACKAGE_SHA256_DOWNLOAD_COMMAND
        );
        let mut errors = Vec::new();
        check_fenced_block_claim(
            &good,
            "sha256sum loeres-",
            published_identity::PACKAGE_SHA256_DOWNLOAD_COMMAND,
            &mut errors,
            "test",
        );
        assert!(errors.is_empty(), "{errors:?}");

        let mutated = "```text\nsha256sum loeres-X.Y.Z.tar.gz\n```\n";
        let mut errors = Vec::new();
        check_fenced_block_claim(
            mutated,
            "sha256sum loeres-",
            published_identity::PACKAGE_SHA256_DOWNLOAD_COMMAND,
            &mut errors,
            "test",
        );
        assert_eq!(errors.len(), 1, "{errors:?}");
        assert!(errors[0].contains("does not match"), "{errors:?}");
    }

    #[test]
    fn check_fenced_block_claim_fails_closed_when_no_fence_matches_the_anchor() {
        let mut errors = Vec::new();
        check_fenced_block_claim(
            "no fenced block here at all",
            "sha256sum loeres-",
            "irrelevant",
            &mut errors,
            "test",
        );
        assert_eq!(errors.len(), 1, "{errors:?}");
        assert!(errors[0].contains("names no fenced block"), "{errors:?}");
    }

    /// Reads the real tracked workflow, the way `check_reproducibility_workflow_pins`
    /// does, so a mutation test can start from a copy of it rather than the
    /// tracked file itself (handoff-5 §5 proof 1's own wording).
    fn real_reproducibility_workflow_source() -> String {
        let root = Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .expect("xtask's manifest dir has a parent")
            .to_path_buf();
        fs::read_to_string(root.join(REPRODUCIBILITY_WORKFLOW_PATH)).expect("reproducibility.yml")
    }

    /// RFC 070 §4 / S1 proof 2: the real file examines exactly 11 rustc-version
    /// sites and 3 image sites (handoff-5 §1's pre-measured facts) and is clean.
    ///
    /// Architect review 178 §2: the anchor list is an absence claim ("no
    /// rustc-version literal appears outside an anchored site") that nothing
    /// searched for. The closing assertion below turns that claim into a
    /// measurement: the raw count of the recorded literal in the file text
    /// must equal the anchored count. An unanchored occurrence (e.g. a
    /// `# ... 1.100.1 ...` comment with no anchor phrase before it) would
    /// raise the raw count without raising `version_sites`, and this
    /// assertion would fail where the anchored scan alone stays silent.
    #[test]
    fn reproducibility_workflow_pin_findings_examines_eleven_and_three_on_the_real_file_and_is_clean()
     {
        let source = real_reproducibility_workflow_source();
        let (findings, version_sites, image_sites) = reproducibility_workflow_pin_findings(&source);
        assert_eq!(
            version_sites, 11,
            "expected handoff-5 §1's pre-measured count"
        );
        assert_eq!(image_sites, 3, "expected handoff-5 §1's pre-measured count");
        assert!(findings.is_empty(), "{findings:?}");
        assert_eq!(
            source
                .matches(REPRODUCIBILITY_WORKFLOW_RUSTC_VERSION)
                .count(),
            version_sites,
            "a literal occurrence of {REPRODUCIBILITY_WORKFLOW_RUSTC_VERSION:?} exists outside \
             every anchored site the scan examined"
        );
    }

    /// RFC 070 §4 / S1 proof 1(a): one version literal changed, on a copy of
    /// the real file. The mutation's own application is asserted first (the
    /// phrase disappears from the copy and its replacement appears exactly
    /// once) before the finding is asserted, per this project's own rule that
    /// a mutation proof must assert the mutation applied.
    #[test]
    fn reproducibility_workflow_pin_findings_fires_on_one_version_literal_changed() {
        let source = real_reproducibility_workflow_source();
        assert_eq!(source.matches("toolchain: 1.100.1").count(), 1);
        let mutated = source.replacen("toolchain: 1.100.1", "toolchain: 1.100.2", 1);
        assert_eq!(mutated.matches("toolchain: 1.100.1").count(), 0);
        assert_eq!(mutated.matches("toolchain: 1.100.2").count(), 1);

        let (findings, version_sites, _) = reproducibility_workflow_pin_findings(&mutated);
        assert_eq!(version_sites, 11, "{findings:?}");
        assert_eq!(findings.len(), 1, "{findings:?}");
        assert!(findings[0].contains("1.100.2"), "{findings:?}");
        assert!(findings[0].contains("toolchain: "), "{findings:?}");
    }

    /// RFC 070 §4 / S1 trap 4: `1.100.10` *contains* `1.100.1`, so a naive
    /// `contains`-based check would accept this real drift silently. The
    /// extracted literal must be compared whole.
    #[test]
    fn reproducibility_workflow_pin_findings_rejects_a_version_shaped_substring() {
        let source = real_reproducibility_workflow_source();
        let mutated = source.replacen("toolchain: 1.100.1", "toolchain: 1.100.10", 1);
        assert_eq!(mutated.matches("toolchain: 1.100.10").count(), 1);

        let (findings, _, _) = reproducibility_workflow_pin_findings(&mutated);
        assert_eq!(findings.len(), 1, "{findings:?}");
        assert!(findings[0].contains("1.100.10"), "{findings:?}");
    }

    /// RFC 070 §4 / S1 trap 1: the version literal in the `RUSTUP_TOOLCHAIN`
    /// comment must agree like any other site, not be skipped as prose.
    #[test]
    fn reproducibility_workflow_pin_findings_fires_on_the_commented_site() {
        let source = real_reproducibility_workflow_source();
        assert_eq!(source.matches("# RUSTUP_TOOLCHAIN=1.100.1").count(), 1);
        let mutated = source.replacen(
            "# RUSTUP_TOOLCHAIN=1.100.1",
            "# RUSTUP_TOOLCHAIN=1.100.2",
            1,
        );
        assert_eq!(mutated.matches("# RUSTUP_TOOLCHAIN=1.100.2").count(), 1);

        let (findings, version_sites, _) = reproducibility_workflow_pin_findings(&mutated);
        assert_eq!(version_sites, 11, "{findings:?}");
        assert_eq!(findings.len(), 1, "{findings:?}");
        assert!(findings[0].contains("1.100.2"), "{findings:?}");
    }

    /// RFC 070 §4 / S1 proof 1(b): one image reference changed, on a copy of
    /// the real file. Three sites carry the same digest; exactly one is
    /// mutated, so the finding must name that one site while the other two
    /// still agree.
    #[test]
    fn reproducibility_workflow_pin_findings_fires_on_one_image_reference_changed() {
        let source = real_reproducibility_workflow_source();
        assert_eq!(source.matches(REPRODUCIBILITY_WORKFLOW_IMAGE).count(), 3);
        let wrong_digest =
            "rust@sha256:6a8589f7477584a6dc4e8a573a3469fd8ce973e6c8124089da5bf37820d1c781";
        let mutated = source.replacen(REPRODUCIBILITY_WORKFLOW_IMAGE, wrong_digest, 1);
        assert_eq!(mutated.matches(REPRODUCIBILITY_WORKFLOW_IMAGE).count(), 2);
        assert_eq!(mutated.matches(wrong_digest).count(), 1);

        let (findings, _, image_sites) = reproducibility_workflow_pin_findings(&mutated);
        assert_eq!(image_sites, 3, "{findings:?}");
        assert_eq!(findings.len(), 1, "{findings:?}");
        assert!(findings[0].contains("d1c781"), "{findings:?}");
    }

    /// RFC 070 §4 / S1 proof 1(c): the digest replaced by the tag
    /// `rust:1.100.1-slim`, on a copy of the real file -- the form that looks
    /// pinned and silently is not (RFC 070 §0.1 Amendment 1).
    #[test]
    fn reproducibility_workflow_pin_findings_fires_on_a_tag_form_reference() {
        let source = real_reproducibility_workflow_source();
        assert_eq!(source.matches(REPRODUCIBILITY_WORKFLOW_IMAGE).count(), 3);
        assert_eq!(source.matches("rust:1.100.1-slim").count(), 0);
        let mutated = source.replacen(REPRODUCIBILITY_WORKFLOW_IMAGE, "rust:1.100.1-slim", 1);
        assert_eq!(mutated.matches(REPRODUCIBILITY_WORKFLOW_IMAGE).count(), 2);
        assert_eq!(mutated.matches("rust:1.100.1-slim").count(), 1);

        let (findings, _, image_sites) = reproducibility_workflow_pin_findings(&mutated);
        assert_eq!(image_sites, 3, "{findings:?}");
        assert_eq!(findings.len(), 1, "{findings:?}");
        assert!(findings[0].contains("tag-form"), "{findings:?}");
        assert!(findings[0].contains("rust:1.100.1-slim"), "{findings:?}");
    }

    /// `check_reproducibility_workflow_pins` must fail closed like every
    /// other `read_required` caller -- a missing dispatch-only file must be a
    /// finding, not a silent pass (handoff-5 §3 item 4). Calling
    /// `read_required` directly with a path guaranteed not to exist, rather
    /// than changing the process's current directory, which `cargo test`
    /// runs in parallel threads that share one.
    #[test]
    fn read_required_fails_closed_when_the_reproducibility_workflow_path_is_wrong() {
        let mut errors = Vec::new();
        let found = read_required("xtask/does/not/exist/reproducibility.yml", &mut errors);
        assert!(found.is_none());
        assert_eq!(errors.len(), 1, "{errors:?}");
        assert!(errors[0].contains("MISSING/UNREADABLE"), "{errors:?}");
    }

    /// RFC 071 §9 proofs 4/5: `real_reproducibility_workflow_source`'s own
    /// pattern, applied to the door chapter, so a mutation test starts from
    /// a copy of the real tracked file rather than the file itself.
    fn real_door_chapter_source() -> String {
        let root = Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .expect("xtask's manifest dir has a parent")
            .to_path_buf();
        fs::read_to_string(root.join(DOOR_CHAPTER_PATH)).expect("docs/src/cli.md")
    }

    /// RFC 079 §3.7: the statement is in the chapter, and losing it is found.
    #[test]
    fn door_problem_statement_findings_fires_when_the_statement_drifts() {
        let chapter = real_door_chapter_source();
        assert_eq!(
            door_problem_statement_findings(&chapter),
            Vec::<String>::new()
        );
        let stated = "positive semidefinite, and every bound finite.";
        assert_eq!(chapter.matches(stated).count(), 1);
        let findings = door_problem_statement_findings(&chapter.replacen(stated, "convex.", 1));
        assert_eq!(findings.len(), 1, "{findings:?}");
    }

    /// RFC 079 §3.4: the chapter states both limits, and a figure that drifts
    /// from the constant is found.
    #[test]
    fn door_config_defaults_findings_fires_on_a_limit_that_drifted() {
        let chapter = real_door_chapter_source();
        assert_eq!(
            door_config_defaults_findings(&chapter),
            Vec::<String>::new()
        );
        for (stated, drifted) in [("`4096`", "`8192`"), ("`8388608` bytes", "`1024` bytes")] {
            assert_eq!(chapter.matches(stated).count(), 1, "{stated}");
            let findings = door_config_defaults_findings(&chapter.replacen(stated, drifted, 1));
            assert_eq!(findings.len(), 1, "{findings:?}");
        }
    }

    /// RFC 071 §9 proof 5 / RFC 072 §9 proof 7 / corrections handoff §6
    /// proof 6 / `## 0.4 Amendment 3` S2 handoff §8 proof 6 / `## 0.5
    /// Amendment 4` S2 corrections handoff §7 proof 7: the real chapter is
    /// clean, and the number of strings compared is reported alongside, so
    /// a clean result is distinguishable from a scan that compared
    /// nothing. All nineteen detail strings now re-exported through
    /// `loeres_cli::contract` -- the three that existed before RFC 072 S1,
    /// S1's eight (its original four and `## 0.3 Amendment 2`'s four
    /// more), S2's six (`## 0.4 Amendment 3`), and Amendment 4's one
    /// (`NUMERICAL_DOMAIN_DETAIL`), the fifth class review 184 found this
    /// very enumeration had omitted.
    #[test]
    fn door_precondition_refusal_findings_is_clean_on_the_real_chapter() {
        let chapter = real_door_chapter_source();
        let normalized = normalize_whitespace(&chapter);
        for (name, detail) in PRECONDITION_REFUSAL_DETAILS {
            assert_eq!(
                normalized.matches(&normalize_whitespace(detail)).count(),
                1,
                "{name} should occur exactly once"
            );
        }
        let findings = door_precondition_refusal_findings(&chapter);
        assert!(findings.is_empty(), "{findings:?}");
    }

    /// RFC 072 §9 proof 8 / corrections handoff §6 proof 6: the real
    /// chapter states all five admissible ranges, and the finding that
    /// would catch a missing one is clean.
    #[test]
    fn door_config_ranges_findings_is_clean_on_the_real_chapter() {
        let chapter = real_door_chapter_source();
        assert_eq!(CONFIG_RANGE_FRAGMENTS.len(), 5);
        let findings = door_config_ranges_findings(&chapter);
        assert!(findings.is_empty(), "{findings:?}");
    }

    /// `0.32.0` slice 7 / RFC 073 §5 / handoff §7.4: the real chapter
    /// carries neither the old promise nor an absence of the new one.
    #[test]
    fn door_machine_readable_promise_findings_is_clean_on_the_real_chapter() {
        let chapter = real_door_chapter_source();
        let findings = door_machine_readable_promise_findings(&chapter);
        assert!(findings.is_empty(), "{findings:?}");
    }

    /// Handoff §7.4 proof 1, first direction: restoring the old sentence
    /// makes assertion 1 fire. Appended beside the replacement rather than
    /// in place of it, so this isolates assertion 1 -- assertion 2 stays
    /// satisfied, and only the finding naming the restored promise appears.
    #[test]
    fn door_machine_readable_promise_findings_fires_when_the_old_promise_returns() {
        let chapter = real_door_chapter_source();
        let normalized = normalize_whitespace(&chapter);
        assert_eq!(
            normalized.matches(DOOR_NO_MACHINE_READABLE_PROMISE).count(),
            0,
            "the old promise should already be gone"
        );
        let mutated = format!(
            "{normalized} It prints one format, this one. There is no machine-readable output \
             yet."
        );
        assert_eq!(
            mutated.matches(DOOR_NO_MACHINE_READABLE_PROMISE).count(),
            1,
            "the mutation should have restored the old promise"
        );
        let findings = door_machine_readable_promise_findings(&mutated);
        assert_eq!(findings.len(), 1, "{findings:?}");
        assert!(
            findings[0].contains(DOOR_NO_MACHINE_READABLE_PROMISE),
            "{findings:?}"
        );
    }

    /// Handoff §7.4 proof 1, second direction: deleting the new bullet
    /// entirely makes assertion 2 fire — presence, not only absence, is
    /// what catches a wholesale deletion the first assertion would miss.
    #[test]
    fn door_machine_readable_promise_findings_fires_when_the_new_bullet_is_deleted() {
        let chapter = real_door_chapter_source();
        let normalized = normalize_whitespace(&chapter);
        let normalized_new_sentence = normalize_whitespace(DOOR_NOT_PLANNED_SENTENCE);
        assert_eq!(
            normalized.matches(&normalized_new_sentence).count(),
            1,
            "the replacement sentence should occur exactly once before mutation"
        );
        let mutated = normalized.replacen(&normalized_new_sentence, "", 1);
        assert_eq!(
            mutated.matches(&normalized_new_sentence).count(),
            0,
            "the mutation should have removed the replacement sentence"
        );
        let findings = door_machine_readable_promise_findings(&mutated);
        assert_eq!(findings.len(), 1, "{findings:?}");
        assert!(
            findings[0].contains(DOOR_NOT_PLANNED_SENTENCE),
            "{findings:?}"
        );
    }

    /// RFC 071 §9 proof 4: mutate a copy of the chapter so the symmetry
    /// refusal's detail differs by one character; assert the mutation
    /// applied (the verbatim phrase disappears, the mutated one appears
    /// exactly once) before asserting exactly one finding naming it.
    ///
    /// Re-anchored at architect review 180 §4: the phrase this test mutated
    /// before that review (`"symmetric (a transposition typo"`) no longer
    /// exists in either string. The replacement anchor,
    /// `"a transposition typo, or a row and a column swapped"`, sits inside
    /// one physical line of `docs/src/cli.md` (confirmed below and by
    /// direct inspection) — the same constraint `door_precondition_refusal_
    /// findings`'s own doc comment states for why it compares whitespace-
    /// normalized text rather than raw `contains`.
    #[test]
    fn door_precondition_refusal_findings_fires_on_the_asymmetric_detail_mutated_by_one_character()
    {
        let chapter = real_door_chapter_source();
        assert_eq!(
            normalize_whitespace(&chapter)
                .matches("a transposition typo, or a row and a column swapped")
                .count(),
            1
        );
        let mutated = chapter.replacen(
            "a transposition typo, or a row and a column swapped",
            "a transposition typo, or A row and a column swapped",
            1,
        );
        let normalized_mutated = normalize_whitespace(&mutated);
        assert_eq!(
            normalized_mutated
                .matches(&normalize_whitespace(ASYMMETRIC_QUADRATIC_DETAIL))
                .count(),
            0
        );
        assert_eq!(
            normalized_mutated
                .matches("a transposition typo, or A row and a column swapped")
                .count(),
            1
        );

        let findings = door_precondition_refusal_findings(&mutated);
        assert_eq!(findings.len(), 1, "{findings:?}");
        assert!(
            findings[0].contains("ASYMMETRIC_QUADRATIC_DETAIL"),
            "{findings:?}"
        );
    }

    /// RFC 071 §9 proof 4, the semidefiniteness refusal's half: same shape,
    /// one character changed in the other constant only.
    ///
    /// Re-anchored at architect review 180 §4, same reason as the sibling
    /// test above: the old anchor and the old constant name
    /// (`INDEFINITE_QUADRATIC_DETAIL`) are both gone. The replacement
    /// anchor, `"a single sign error is the commonest cause"`, sits inside
    /// one physical line of `docs/src/cli.md`.
    #[test]
    fn door_precondition_refusal_findings_fires_on_the_not_positive_semidefinite_detail_mutated_by_one_character()
     {
        let chapter = real_door_chapter_source();
        assert_eq!(
            normalize_whitespace(&chapter)
                .matches("a single sign error is the commonest cause")
                .count(),
            1
        );
        let mutated = chapter.replacen(
            "a single sign error is the commonest cause",
            "a Single sign error is the commonest cause",
            1,
        );
        let normalized_mutated = normalize_whitespace(&mutated);
        assert_eq!(
            normalized_mutated
                .matches(&normalize_whitespace(NOT_POSITIVE_SEMIDEFINITE_DETAIL))
                .count(),
            0
        );
        assert_eq!(
            normalized_mutated
                .matches("a Single sign error is the commonest cause")
                .count(),
            1
        );

        let findings = door_precondition_refusal_findings(&mutated);
        assert_eq!(findings.len(), 1, "{findings:?}");
        assert!(
            findings[0].contains("NOT_POSITIVE_SEMIDEFINITE_DETAIL"),
            "{findings:?}"
        );
    }

    /// RFC 072 §9 proof 5, the all-zero objective's half: `## 0.2` defect 2
    /// is that nothing held this string before RFC 072 S1, so this is the
    /// one `door_precondition_refusal_findings`'s own doc comment names
    /// explicitly -- not optional, because §4's whole point is that this
    /// string had no gate at all.
    #[test]
    fn door_precondition_refusal_findings_fires_on_the_all_zero_objective_detail_mutated_by_one_character()
     {
        let chapter = real_door_chapter_source();
        assert_eq!(
            normalize_whitespace(&chapter)
                .matches("no safe step to suggest; supply")
                .count(),
            1
        );
        let mutated = chapter.replacen(
            "no safe step to suggest; supply",
            "no safe step to Suggest; supply",
            1,
        );
        let normalized_mutated = normalize_whitespace(&mutated);
        assert_eq!(
            normalized_mutated
                .matches(&normalize_whitespace(ALL_ZERO_OBJECTIVE_DETAIL))
                .count(),
            0
        );
        assert_eq!(
            normalized_mutated
                .matches("no safe step to Suggest; supply")
                .count(),
            1
        );

        let findings = door_precondition_refusal_findings(&mutated);
        assert_eq!(findings.len(), 1, "{findings:?}");
        assert!(
            findings[0].contains("ALL_ZERO_OBJECTIVE_DETAIL"),
            "{findings:?}"
        );
    }

    /// RFC 072 §9 proof 5, one of S1's four new strings: same shape, on
    /// `CROSSED_BOUNDS_DETAIL`.
    #[test]
    fn door_precondition_refusal_findings_fires_on_the_crossed_bounds_detail_mutated_by_one_character()
     {
        let chapter = real_door_chapter_source();
        assert_eq!(
            normalize_whitespace(&chapter)
                .matches("is greater than `upper` for at least one variable, so the box")
                .count(),
            1
        );
        let mutated = chapter.replacen(
            "is greater than `upper` for at least one variable, so the box",
            "is greater than `upper` for at least One variable, so the box",
            1,
        );
        let normalized_mutated = normalize_whitespace(&mutated);
        assert_eq!(
            normalized_mutated
                .matches(&normalize_whitespace(CROSSED_BOUNDS_DETAIL))
                .count(),
            0
        );
        assert_eq!(
            normalized_mutated
                .matches("is greater than `upper` for at least One variable, so the box")
                .count(),
            1
        );

        let findings = door_precondition_refusal_findings(&mutated);
        assert_eq!(findings.len(), 1, "{findings:?}");
        assert!(
            findings[0].contains("CROSSED_BOUNDS_DETAIL"),
            "{findings:?}"
        );
    }

    /// Corrections handoff §6 proof 5: one mutation proof per new detail
    /// string `## 0.3 Amendment 2` added, same shape as the four above.
    #[test]
    fn door_precondition_refusal_findings_fires_on_the_zero_projection_max_sweeps_detail_mutated_by_one_character()
     {
        let chapter = real_door_chapter_source();
        let anchor = "to stop before it takes a sweep; omit the key for this door's default of";
        assert_eq!(normalize_whitespace(&chapter).matches(anchor).count(), 1);
        let mutated = chapter.replacen(
            anchor,
            "to stop before it takes A sweep; omit the key for this door's default of",
            1,
        );
        let normalized_mutated = normalize_whitespace(&mutated);
        assert_eq!(
            normalized_mutated
                .matches(&normalize_whitespace(ZERO_PROJECTION_MAX_SWEEPS_DETAIL))
                .count(),
            0
        );
        let findings = door_precondition_refusal_findings(&mutated);
        assert_eq!(findings.len(), 1, "{findings:?}");
        assert!(
            findings[0].contains("ZERO_PROJECTION_MAX_SWEEPS_DETAIL"),
            "{findings:?}"
        );
    }

    #[test]
    fn door_precondition_refusal_findings_fires_on_the_non_positive_projection_tolerance_detail_mutated_by_one_character()
     {
        let chapter = real_door_chapter_source();
        let anchor = "converged only when the iterate's change, the multipliers' change, and";
        assert_eq!(normalize_whitespace(&chapter).matches(anchor).count(), 1);
        let mutated = chapter.replacen(
            anchor,
            "converged only when the iterate's Change, the multipliers' change, and",
            1,
        );
        let normalized_mutated = normalize_whitespace(&mutated);
        assert_eq!(
            normalized_mutated
                .matches(&normalize_whitespace(
                    NON_POSITIVE_PROJECTION_TOLERANCE_DETAIL
                ))
                .count(),
            0
        );
        let findings = door_precondition_refusal_findings(&mutated);
        assert_eq!(findings.len(), 1, "{findings:?}");
        assert!(
            findings[0].contains("NON_POSITIVE_PROJECTION_TOLERANCE_DETAIL"),
            "{findings:?}"
        );
    }

    #[test]
    fn door_precondition_refusal_findings_fires_on_the_divergent_step_scale_detail_mutated_by_one_character()
     {
        let chapter = real_door_chapter_source();
        let anchor = "diagonal entry of `quadratic` (or `quadratic_diag`). A step that large can";
        assert_eq!(normalize_whitespace(&chapter).matches(anchor).count(), 1);
        let mutated = chapter.replacen(
            anchor,
            "diagonal entry of `quadratic` (or `quadratic_diag`). A step that Large can",
            1,
        );
        let normalized_mutated = normalize_whitespace(&mutated);
        assert_eq!(
            normalized_mutated
                .matches(&normalize_whitespace(DIVERGENT_STEP_SCALE_DETAIL))
                .count(),
            0
        );
        let findings = door_precondition_refusal_findings(&mutated);
        assert_eq!(findings.len(), 1, "{findings:?}");
        assert!(
            findings[0].contains("DIVERGENT_STEP_SCALE_DETAIL"),
            "{findings:?}"
        );
    }

    #[test]
    fn door_precondition_refusal_findings_fires_on_the_zero_constraint_row_detail_mutated_by_one_character()
     {
        let chapter = real_door_chapter_source();
        let anchor = "needs every row to have a direction; a row that constrains nothing is";
        assert_eq!(normalize_whitespace(&chapter).matches(anchor).count(), 1);
        let mutated = chapter.replacen(
            anchor,
            "needs every row to have A direction; a row that constrains nothing is",
            1,
        );
        let normalized_mutated = normalize_whitespace(&mutated);
        assert_eq!(
            normalized_mutated
                .matches(&normalize_whitespace(ZERO_CONSTRAINT_ROW_DETAIL))
                .count(),
            0
        );
        let findings = door_precondition_refusal_findings(&mutated);
        assert_eq!(findings.len(), 1, "{findings:?}");
        assert!(
            findings[0].contains("ZERO_CONSTRAINT_ROW_DETAIL"),
            "{findings:?}"
        );
    }

    #[test]
    fn door_precondition_refusal_findings_fires_on_the_zero_variables_detail_mutated_by_one_character()
     {
        let chapter = real_door_chapter_source();
        let anchor = "describes zero variables, so there is nothing to solve";
        assert_eq!(normalize_whitespace(&chapter).matches(anchor).count(), 1);
        let mutated = chapter.replacen(
            anchor,
            "describes zero Variables, so there is nothing to solve",
            1,
        );
        let normalized_mutated = normalize_whitespace(&mutated);
        assert_eq!(
            normalized_mutated
                .matches(&normalize_whitespace(ZERO_VARIABLES_DETAIL))
                .count(),
            0
        );
        let findings = door_precondition_refusal_findings(&mutated);
        assert_eq!(findings.len(), 1, "{findings:?}");
        assert!(
            findings[0].contains("ZERO_VARIABLES_DETAIL"),
            "{findings:?}"
        );
    }

    #[test]
    fn door_precondition_refusal_findings_fires_on_the_sugar_derivation_overflow_detail_mutated_by_one_character()
     {
        let chapter = real_door_chapter_source();
        let anchor = "derives from them is not: `c = -(quadratic_diag \u{2299} center)` overflowed";
        assert_eq!(normalize_whitespace(&chapter).matches(anchor).count(), 1);
        let mutated = chapter.replacen(
            anchor,
            "derives from them is not: `c = -(quadratic_diag \u{2299} center)` Overflowed",
            1,
        );
        let normalized_mutated = normalize_whitespace(&mutated);
        assert_eq!(
            normalized_mutated
                .matches(&normalize_whitespace(SUGAR_DERIVATION_OVERFLOW_DETAIL))
                .count(),
            0
        );
        let findings = door_precondition_refusal_findings(&mutated);
        assert_eq!(findings.len(), 1, "{findings:?}");
        assert!(
            findings[0].contains("SUGAR_DERIVATION_OVERFLOW_DETAIL"),
            "{findings:?}"
        );
    }

    #[test]
    fn door_precondition_refusal_findings_fires_on_the_derived_curvature_overflow_detail_mutated_by_one_character()
     {
        let chapter = real_door_chapter_source();
        let anchor = "derives from `quadratic` is not: one row's sum of absolute values";
        assert_eq!(normalize_whitespace(&chapter).matches(anchor).count(), 1);
        let mutated = chapter.replacen(
            anchor,
            "derives from `quadratic` is not: one row's Sum of absolute values",
            1,
        );
        let normalized_mutated = normalize_whitespace(&mutated);
        assert_eq!(
            normalized_mutated
                .matches(&normalize_whitespace(DERIVED_CURVATURE_OVERFLOW_DETAIL))
                .count(),
            0
        );
        let findings = door_precondition_refusal_findings(&mutated);
        assert_eq!(findings.len(), 1, "{findings:?}");
        assert!(
            findings[0].contains("DERIVED_CURVATURE_OVERFLOW_DETAIL"),
            "{findings:?}"
        );
    }

    #[test]
    fn door_precondition_refusal_findings_fires_on_the_derived_step_overflow_detail_mutated_by_one_character()
     {
        let chapter = real_door_chapter_source();
        let anchor = "small that the step this door would suggest \u{2014} `1` divided by that";
        assert_eq!(normalize_whitespace(&chapter).matches(anchor).count(), 1);
        let mutated = chapter.replacen(
            anchor,
            "small that the step this door would Suggest \u{2014} `1` divided by that",
            1,
        );
        let normalized_mutated = normalize_whitespace(&mutated);
        assert_eq!(
            normalized_mutated
                .matches(&normalize_whitespace(DERIVED_STEP_OVERFLOW_DETAIL))
                .count(),
            0
        );
        let findings = door_precondition_refusal_findings(&mutated);
        assert_eq!(findings.len(), 1, "{findings:?}");
        assert!(
            findings[0].contains("DERIVED_STEP_OVERFLOW_DETAIL"),
            "{findings:?}"
        );
    }

    #[test]
    fn door_precondition_refusal_findings_fires_on_the_derived_constraint_row_overflow_detail_mutated_by_one_character()
     {
        let chapter = real_door_chapter_source();
        let anchor = "`constraint_matrix` row is not: its entries' squares sum past what a";
        assert_eq!(normalize_whitespace(&chapter).matches(anchor).count(), 1);
        let mutated = chapter.replacen(
            anchor,
            "`constraint_matrix` row is not: its entries' Squares sum past what a",
            1,
        );
        let normalized_mutated = normalize_whitespace(&mutated);
        assert_eq!(
            normalized_mutated
                .matches(&normalize_whitespace(
                    DERIVED_CONSTRAINT_ROW_OVERFLOW_DETAIL
                ))
                .count(),
            0
        );
        let findings = door_precondition_refusal_findings(&mutated);
        assert_eq!(findings.len(), 1, "{findings:?}");
        assert!(
            findings[0].contains("DERIVED_CONSTRAINT_ROW_OVERFLOW_DETAIL"),
            "{findings:?}"
        );
    }

    #[test]
    fn door_precondition_refusal_findings_fires_on_the_numerical_domain_detail_mutated_by_one_character()
     {
        let chapter = real_door_chapter_source();
        let anchor = "derives from it, but a value computed during the solve is not: this";
        assert_eq!(normalize_whitespace(&chapter).matches(anchor).count(), 1);
        let mutated = chapter.replacen(
            anchor,
            "derives from it, but a value computed during the solve is Not: this",
            1,
        );
        let normalized_mutated = normalize_whitespace(&mutated);
        assert_eq!(
            normalized_mutated
                .matches(&normalize_whitespace(NUMERICAL_DOMAIN_DETAIL))
                .count(),
            0
        );
        let findings = door_precondition_refusal_findings(&mutated);
        assert_eq!(findings.len(), 1, "{findings:?}");
        assert!(
            findings[0].contains("NUMERICAL_DOMAIN_DETAIL"),
            "{findings:?}"
        );
    }

    #[test]
    fn door_precondition_refusal_findings_fires_on_the_non_finite_entry_detail_mutated_by_one_character()
     {
        let chapter = real_door_chapter_source();
        let anchor = "this project solves only problems whose data is finite, and a value in";
        assert_eq!(normalize_whitespace(&chapter).matches(anchor).count(), 1);
        let mutated = chapter.replacen(
            anchor,
            "this project solves only problems whose data is finite, and a Value in",
            1,
        );
        let normalized_mutated = normalize_whitespace(&mutated);
        assert_eq!(
            normalized_mutated
                .matches(&normalize_whitespace(NON_FINITE_ENTRY_DETAIL))
                .count(),
            0
        );
        let findings = door_precondition_refusal_findings(&mutated);
        assert_eq!(findings.len(), 1, "{findings:?}");
        assert!(
            findings[0].contains("NON_FINITE_ENTRY_DETAIL"),
            "{findings:?}"
        );
    }

    /// RFC 072 §9 proof 6 / corrections handoff §6 proof 5 ("the range gate
    /// fires for each of the five sentences"): one mutation proof per
    /// `CONFIG_RANGE_FRAGMENTS` entry.
    ///
    /// Mutated on the **normalized** chapter, not the raw one: §4's
    /// paragraph wraps `max_iterations`' and `tolerance`'s own range
    /// sentences across a line break (`least `1`;` starts the line after
    /// `must be at` ends it), so a raw `str::replacen` of the full fragment
    /// finds nothing to replace and silently leaves the chapter unmutated --
    /// exactly the false-clean result this project's mutation-proof
    /// discipline exists to catch. `door_config_ranges_findings` itself
    /// normalizes its input before comparing, so feeding it an
    /// already-normalized, already-mutated string is equivalent.
    fn assert_range_finding_fires_when_removed(key: &str, fragment: &str) {
        let chapter = real_door_chapter_source();
        let normalized = normalize_whitespace(&chapter);
        let normalized_fragment = normalize_whitespace(fragment);
        assert_eq!(
            normalized.matches(&normalized_fragment).count(),
            1,
            "{key}: {fragment:?} should occur exactly once"
        );
        let mutated = normalized.replacen(&normalized_fragment, "", 1);
        assert_eq!(
            normalize_whitespace(&mutated)
                .matches(&normalized_fragment)
                .count(),
            0
        );
        let findings = door_config_ranges_findings(&mutated);
        assert_eq!(findings.len(), 1, "{key}: {findings:?}");
        assert!(findings[0].contains(key), "{key}: {findings:?}");
    }

    #[test]
    fn door_config_ranges_findings_fires_when_each_range_is_removed() {
        for (key, fragment) in CONFIG_RANGE_FRAGMENTS {
            assert_range_finding_fires_when_removed(key, fragment);
        }
    }

    /// Repair handoff S3. Three headings: an ordinary released/published
    /// version linked correctly (`0.3.0`), a `withdrawn candidate` with no
    /// tag and (correctly) no definition (`0.2.0`), and another ordinary
    /// released version linked correctly (`0.1.0`). `tags` mirrors `0.2.0`
    /// being absent from `git tag`, which is what makes it a candidate that
    /// was never actually released as far as the repository's own history
    /// is concerned.
    fn version_links_fixture() -> (String, BTreeSet<String>) {
        let changelog = "## [0.3.0] — 2026-01-03 — c\n\n\
             **Release status:** released (tagged 2026-01-03, distributed 2026-01-03); \
             published to crates.io\n\n\
             Body.\n\n\
             ## [0.2.0] — 2026-01-02 — b (candidate)\n\n\
             **Release status:** withdrawn candidate\n\n\
             Body.\n\n\
             ## [0.1.0] — 2026-01-01 — a\n\n\
             **Release status:** released (tagged 2026-01-01, distributed 2026-01-01); \
             published to crates.io\n\n\
             Body.\n\n\
             [0.3.0]: https://github.com/nabbisen/loeres/releases/tag/0.3.0\n\
             [0.1.0]: https://github.com/nabbisen/loeres/releases/tag/0.1.0\n"
            .to_owned();
        let tags = BTreeSet::from(["0.3.0".to_owned(), "0.1.0".to_owned()]);
        (changelog, tags)
    }

    #[test]
    fn changelog_version_link_findings_is_empty_on_the_correct_fixture() {
        let (changelog, tags) = version_links_fixture();
        assert_eq!(
            changelog_version_link_findings(&changelog, &tags),
            Vec::<String>::new()
        );
    }

    /// `ci-tag-availability-repair` handoff, R2/proof 3: an empty tag set
    /// names the checkout, not 64 versions, and the per-version clauses do
    /// not run. `version_links_fixture`'s own correct changelog is reused
    /// with an empty `tags` set — on a real shallow checkout every one of
    /// its (normally passing) links would otherwise be condemned.
    #[test]
    fn changelog_version_link_findings_reports_one_finding_on_an_empty_tag_set() {
        let (changelog, _) = version_links_fixture();
        let findings = changelog_version_link_findings(&changelog, &BTreeSet::new());
        assert_eq!(findings.len(), 1, "{findings:?}");
        assert!(
            findings[0].contains("checkout") && findings[0].contains("fetch-depth"),
            "{findings:?}"
        );
    }

    #[test]
    fn changelog_version_links_need_a_full_checkout_is_none_when_tags_exist() {
        assert_eq!(
            changelog_version_links_need_a_full_checkout(&BTreeSet::from(["0.1.0".to_owned()])),
            None
        );
    }

    #[test]
    fn changelog_version_links_need_a_full_checkout_fires_on_an_empty_set() {
        assert!(changelog_version_links_need_a_full_checkout(&BTreeSet::new()).is_some());
    }

    /// RFC 074 §4 / S5 proof 4: each extension, and the optional range.
    #[test]
    fn line_citations_in_finds_every_registered_extension_and_the_optional_range() {
        let text = "see `docs/src/development.md:166`, Cargo.lock:2, \
                     xtask/src/checks/doc_currency.rs:2419-2425, a.toml:9, and ci.yml:35-40.";
        assert_eq!(
            line_citations_in(text),
            vec![
                "docs/src/development.md:166".to_owned(),
                "Cargo.lock:2".to_owned(),
                "xtask/src/checks/doc_currency.rs:2419-2425".to_owned(),
                "a.toml:9".to_owned(),
                "ci.yml:35-40".to_owned(),
            ]
        );
    }

    /// A bare `:NNN` with no extension immediately before it is not a
    /// citation — the shape `rfcs/deferral-register.md`'s `D1`, `D10` and
    /// `D14` rows already write it safely in, e.g. "it read `:235`".
    #[test]
    fn line_citations_in_ignores_a_bare_colon_number() {
        assert_eq!(
            line_citations_in("it read `:235`, which is wrong"),
            Vec::<String>::new()
        );
    }

    /// RFC 074 §4 / S5 proof 4: the predicate fires on an unregistered
    /// citation, is silent once it is registered, and does not let a
    /// registration for a *different* document silence it — a registry row
    /// is `(document, citation, reason)`, not `citation` alone.
    #[test]
    fn citation_form_findings_fires_unless_the_exact_document_is_registered() {
        let text = "cited at `docs/src/development.md:166`.";
        let registry: &[(&str, &str, &str)] =
            &[("CHANGELOG.md", "docs/src/development.md:166", "test reason")];

        let findings = citation_form_findings("CHANGELOG.md", text, registry);
        assert!(findings.is_empty(), "{findings:?}");

        let findings = citation_form_findings("README.md", text, registry);
        assert_eq!(findings.len(), 1, "{findings:?}");
        assert!(
            findings[0].contains("docs/src/development.md:166"),
            "{findings:?}"
        );
    }

    #[test]
    fn citation_form_findings_is_empty_on_text_with_no_citation() {
        let findings = citation_form_findings("README.md", "nothing to see here", &[]);
        assert!(findings.is_empty(), "{findings:?}");
    }

    /// RFC 074 Design approval item 3 / S5 proof 4: the clause with no
    /// natural fixture. A released heading below an unreleased one must not
    /// contribute its citation to "the unreleased entry".
    #[test]
    fn changelog_unreleased_entry_excludes_text_under_a_released_heading() {
        let source = "## [0.20.3] — unreleased\n\
                       **Release status:** unreleased\n\n\
                       cites docs/src/development.md:1\n\n\
                       ## [0.20.2] — 2026-07-22 — released\n\
                       **Release status:** released (tagged 2026-07-22, distributed 2026-07-30)\n\n\
                       cites docs/src/development.md:2\n";
        let unreleased = changelog_unreleased_entry(source);
        assert!(
            unreleased.contains("docs/src/development.md:1"),
            "{unreleased:?}"
        );
        assert!(
            !unreleased.contains("docs/src/development.md:2"),
            "{unreleased:?}"
        );
    }

    /// When the first heading is already released — no cycle currently
    /// unreleased — "the unreleased entry" is the empty prefix before it,
    /// not the whole file.
    #[test]
    fn changelog_unreleased_entry_is_the_empty_prefix_when_nothing_is_unreleased() {
        let source = "preamble text, no citation here\n\n\
                       ## [0.20.2] — 2026-07-22 — released\n\
                       **Release status:** released (tagged 2026-07-22, distributed 2026-07-30)\n\n\
                       cites docs/src/development.md:2\n";
        let unreleased = changelog_unreleased_entry(source);
        assert!(
            !unreleased.contains("docs/src/development.md:2"),
            "{unreleased:?}"
        );
    }

    /// Architect review 198 B1: a duplicate definition must not silently
    /// collapse to whichever one the map happened to keep. `[0.3.0]:` is
    /// defined wrong first and right second; CommonMark (and this
    /// repository's own `mdbook`, via pulldown-cmark) renders the first, so
    /// the gate must read `wrong`, not `right`, and fail on it.
    #[test]
    fn changelog_version_link_findings_reads_the_first_definition_not_the_last() {
        let (changelog, tags) = version_links_fixture();
        let mutated = changelog.replace(
            "[0.3.0]: https://github.com/nabbisen/loeres/releases/tag/0.3.0",
            "[0.3.0]: https://github.com/nabbisen/loeres/releases/tag/wrong\n\
             [0.3.0]: https://github.com/nabbisen/loeres/releases/tag/0.3.0",
        );
        assert_ne!(mutated, changelog);
        let findings = changelog_version_link_findings(&mutated, &tags);
        assert!(
            findings.iter().any(|f| f.contains("[0.3.0]:")
                && f.contains("must read")
                && f.contains("not `https://github.com/nabbisen/loeres/releases/tag/wrong`")),
            "{findings:?}"
        );
    }

    #[test]
    fn changelog_version_link_findings_reports_a_duplicate_definition() {
        let (changelog, tags) = version_links_fixture();
        let mutated = changelog.replace(
            "[0.3.0]: https://github.com/nabbisen/loeres/releases/tag/0.3.0",
            "[0.3.0]: https://github.com/nabbisen/loeres/releases/tag/0.3.0\n\
             [0.3.0]: https://github.com/nabbisen/loeres/releases/tag/0.3.0",
        );
        assert_ne!(mutated, changelog);
        let findings = changelog_version_link_findings(&mutated, &tags);
        assert!(
            findings
                .iter()
                .any(|f| f.contains("[0.3.0]:") && f.contains("defined more than once")),
            "{findings:?}"
        );
    }

    #[test]
    fn changelog_version_link_findings_fires_when_a_definition_keeps_its_v() {
        let (changelog, tags) = version_links_fixture();
        let mutated = changelog.replace(
            "[0.3.0]: https://github.com/nabbisen/loeres/releases/tag/0.3.0",
            "[0.3.0]: https://github.com/nabbisen/loeres/releases/tag/v0.3.0",
        );
        assert_ne!(mutated, changelog);
        let findings = changelog_version_link_findings(&mutated, &tags);
        assert!(
            findings
                .iter()
                .any(|f| f.contains("[0.3.0]:") && f.contains("must read")),
            "{findings:?}"
        );
    }

    #[test]
    fn changelog_version_link_findings_fires_when_a_heading_has_no_definition() {
        let (changelog, tags) = version_links_fixture();
        let mutated = changelog.replace(
            "[0.3.0]: https://github.com/nabbisen/loeres/releases/tag/0.3.0\n",
            "",
        );
        assert_ne!(mutated, changelog);
        let findings = changelog_version_link_findings(&mutated, &tags);
        assert!(
            findings
                .iter()
                .any(|f| f.contains("## [0.3.0]") && f.contains("no `[0.3.0]:` definition")),
            "{findings:?}"
        );
    }

    #[test]
    fn changelog_version_link_findings_fires_when_a_definition_has_no_heading() {
        let (changelog, tags) = version_links_fixture();
        let mutated =
            format!("{changelog}[0.9.9]: https://github.com/nabbisen/loeres/releases/tag/0.9.9\n");
        assert_ne!(mutated, changelog);
        let findings = changelog_version_link_findings(&mutated, &tags);
        assert!(
            findings
                .iter()
                .any(|f| f.contains("[0.9.9]:") && f.contains("no `## [0.9.9]` heading")),
            "{findings:?}"
        );
    }

    #[test]
    fn changelog_version_link_findings_fires_when_a_linked_version_is_not_a_tag() {
        let (changelog, tags) = version_links_fixture();
        let mutated_tags = BTreeSet::from(["0.3.0".to_owned()]); // `0.1.0` dropped
        assert_ne!(mutated_tags, tags);
        let findings = changelog_version_link_findings(&changelog, &mutated_tags);
        assert!(
            findings
                .iter()
                .any(|f| f.contains("[0.1.0]:") && f.contains("not a tag")),
            "{findings:?}"
        );
    }

    /// Clause 5 — but measured, not as the handoff first framed it (S3's own
    /// doc comment above `changelog_version_link_findings` records why):
    /// `0.10.2` fires this exact way on the real `CHANGELOG.md`, confirmed
    /// by mutation on the live file before this test was written.
    #[test]
    fn changelog_version_link_findings_fires_when_a_withdrawn_candidate_is_linked() {
        let (changelog, tags) = version_links_fixture();
        let mutated =
            format!("{changelog}[0.2.0]: https://github.com/nabbisen/loeres/releases/tag/0.2.0\n");
        assert_ne!(mutated, changelog);
        let findings = changelog_version_link_findings(&mutated, &tags);
        assert!(
            findings.iter().any(|f| f.contains("## [0.2.0]")
                && f.contains("withdrawn candidate")
                && f.contains("must not have")),
            "{findings:?}"
        );
    }

    #[test]
    fn changelog_version_link_findings_fires_when_an_unreleased_heading_is_linked() {
        let (changelog, tags) = version_links_fixture();
        let mutated = changelog.replace(
            "## [0.2.0] — 2026-01-02 — b (candidate)\n\n\
             **Release status:** withdrawn candidate\n\n\
             Body.\n",
            "## [0.2.0] — unreleased\n\n\
             **Release status:** unreleased\n",
        );
        assert_ne!(mutated, changelog);
        let with_link =
            format!("{mutated}[0.2.0]: https://github.com/nabbisen/loeres/releases/tag/0.2.0\n");
        let findings = changelog_version_link_findings(&with_link, &tags);
        assert!(
            findings.iter().any(|f| f.contains("## [0.2.0]")
                && f.contains("unreleased")
                && f.contains("must not have")),
            "{findings:?}"
        );
        assert_eq!(
            changelog_version_link_findings(&mutated, &tags),
            Vec::<String>::new(),
            "an unreleased heading with no definition is correct and must pass"
        );
    }

    // RFC 075 §4.3 / S3 -- the cut trigger.

    #[test]
    fn bold_spans_finds_every_pair_and_ignores_unbolded_text() {
        assert_eq!(
            bold_spans("plain **one** middle **two** end"),
            vec!["one", "two"]
        );
        assert_eq!(bold_spans("no bold here"), Vec::<&str>::new());
    }

    #[test]
    fn contains_calendar_date_requires_the_exact_shape_inside_longer_text() {
        assert!(contains_calendar_date("set on 2026-12-25 for the cycle"));
        // Shape only, like `release_gate::is_calendar_date_shaped` itself
        // (not full calendar validation): a `13` month still matches the
        // digit-hyphen-digit grammar a prose date would use.
        assert!(contains_calendar_date(
            "2026-13-99 is not a real calendar date, but still matches the shape"
        ));
        assert!(!contains_calendar_date("no date at all"));
    }

    #[test]
    fn is_cut_trigger_marker_span_requires_the_literal_prefix_and_a_word_boundary() {
        assert!(is_cut_trigger_marker_span(
            "Cut trigger -- `0.33.0` is cut when the first tracked change lands under `crates/`."
        ));
        assert!(
            is_cut_trigger_marker_span("  Cut trigger: leading whitespace is trimmed."),
            "RFC 075 handoff §4 judgement call: a marker is still a marker past leading whitespace"
        );
        assert!(
            !is_cut_trigger_marker_span("Cut triggers -- plural, not the marker."),
            "a word boundary after the literal prefix excludes the plural"
        );
        assert!(
            !is_cut_trigger_marker_span("Cut triggering -- a participle, not the marker."),
            "a word boundary after the literal prefix excludes the participle"
        );
        assert!(!is_cut_trigger_marker_span(
            "T1 -- the corrected trigger. The crate version moves only when `crates/` moves."
        ));
        assert!(!is_cut_trigger_marker_span(
            "What changed about this project's trigger discipline."
        ));
        assert!(!is_cut_trigger_marker_span(
            "T3 is the first trigger this project cannot forget"
        ));
    }

    #[test]
    fn cut_trigger_span_is_a_real_condition_rejects_the_defect_shapes() {
        assert!(cut_trigger_span_is_a_real_condition(
            "Cut trigger -- `0.33.0` is cut when the first tracked change lands under `crates/`."
        ));
        assert!(
            !cut_trigger_span_is_a_real_condition("Cut trigger -- no trigger is stated."),
            "negation through the marker must still be refused"
        );
        assert!(
            !cut_trigger_span_is_a_real_condition("Cut trigger: 2026-12-25."),
            "a bare calendar date is a clock, not a condition"
        );
        assert!(
            !cut_trigger_span_is_a_real_condition("Cut trigger: every Monday."),
            "an interval word is a clock, not a condition"
        );
    }

    #[test]
    fn cut_trigger_finding_matches_the_real_0_33_0_scope_text() {
        // `cargo test`'s working directory is `xtask/`, not the repo root
        // `cargo xtask` runs from (same note as
        // `governing_scoping_findings_examines_exactly_six_rfcs_on_the_real_tree_and_is_clean`
        // above).
        let root = Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .expect("xtask's manifest dir has a parent")
            .to_path_buf();
        let real = fs::read_to_string(
            root.join("rfcs/handoffs/0.33.0-scope/scope-and-decision-points.md"),
        )
        .expect("0.33.0-scope/scope-and-decision-points.md must exist");
        assert_eq!(
            cut_trigger_finding(&real),
            None,
            "the marker §4.3.1 requires is the one span this document's own amendment added"
        );
    }

    #[test]
    fn cut_trigger_finding_names_none_declared_when_no_span_carries_the_marker() {
        let text = "**Defect 1 -- no cut trigger was stated.** Nothing else in this document \
                     names one, and prose about triggers does not count: **T3 is the first \
                     trigger this project cannot forget.**";
        let finding = cut_trigger_finding(text).expect("no span carries the literal marker");
        assert!(finding.contains("no cut trigger"), "{finding}");
    }

    #[test]
    fn cut_trigger_finding_names_more_than_one_when_two_spans_carry_the_marker() {
        let text = "**Cut trigger -- the first.** Some prose in between. \
                     **Cut trigger -- a second, conflicting declaration.**";
        let finding = cut_trigger_finding(text).expect("two spans carry the literal marker");
        assert!(finding.contains("2 cut triggers"), "{finding}");
    }

    #[test]
    fn cut_trigger_finding_names_the_marked_span_as_not_a_condition() {
        let text = "**Cut trigger -- no trigger is stated.**";
        let finding = cut_trigger_finding(text).expect("the one marked span is not a condition");
        assert!(finding.contains("not a condition"), "{finding}");
    }

    #[test]
    fn cut_trigger_finding_is_blind_to_a_plural_or_participle_near_miss() {
        let text = "**Cut triggers -- several, described loosely.** **Cut triggering -- a \
                     participle near miss.**";
        let finding = cut_trigger_finding(text).expect("neither span carries the exact marker");
        assert!(finding.contains("no cut trigger"), "{finding}");
    }

    // RFC 075 §4.4 / S4 -- the amendment-ordinal citation.

    #[test]
    fn amendment_citation_claims_reads_the_forward_form_singular_and_plural() {
        let text = "Recorded in RFC 069 Amendment 3, and kept in RFC 069's Amendments 1 and 2.";
        assert_eq!(
            amendment_citation_claims(text),
            vec![(69, BTreeSet::from([3])), (69, BTreeSet::from([1, 2])),]
        );
    }

    #[test]
    fn amendment_citation_claims_skips_self_referential_headings() {
        assert_eq!(
            amendment_citation_claims("## 0.3 Amendment 3 -- RFC 069 is not named here"),
            Vec::new()
        );
    }

    #[test]
    fn amendment_citation_claims_does_not_attribute_across_a_clause_boundary() {
        // RFC 047's real Status line: "Amendment 3" is its own, not RFC
        // 000's, and the sentence boundary is what tells them apart.
        let text = "under RFC 000's in-place-amendment rule. Amendment 3 authorized a new \
                     obligation, implemented by RFC 071 S1; Amendments 1, 2 and 4 are \
                     corrections.";
        assert_eq!(amendment_citation_claims(text), Vec::new());
    }

    #[test]
    fn amendment_citation_claims_ignores_the_reversed_phrasing_as_a_stated_limit() {
        let text = "Amendment 3 of RFC 069 records it.";
        assert_eq!(amendment_citation_claims(text), Vec::new());
    }

    fn repo_root() -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .expect("xtask's manifest dir has a parent")
            .to_path_buf()
    }

    #[test]
    fn rfc_amendment_ordinals_reads_the_real_rfc_070_file() {
        let root = repo_root();
        let files = rfc_files_by_number(&root);
        let ordinals =
            rfc_amendment_ordinals(70, &files, &root).expect("RFC 070 must resolve to a real file");
        assert_eq!(ordinals, BTreeSet::from([1, 2, 3]));
        assert_eq!(rfc_amendment_ordinals(999, &files, &root), None);
    }

    #[test]
    fn amendment_citation_findings_fires_only_on_the_wrong_ordinal() {
        let root = repo_root();
        let correct =
            amendment_citation_findings_under("test.md", "See RFC 070 Amendment 3.", &root);
        assert_eq!(correct, Vec::<String>::new(), "{correct:?}");

        let wrong = amendment_citation_findings_under("test.md", "See RFC 070 Amendment 4.", &root);
        assert_eq!(wrong.len(), 1, "{wrong:?}");
        assert!(wrong[0].contains("RFC 070 Amendment 4"), "{wrong:?}");

        let no_such_rfc =
            amendment_citation_findings_under("test.md", "See RFC 999 Amendment 1.", &root);
        assert_eq!(no_such_rfc.len(), 1, "{no_such_rfc:?}");
        assert!(
            no_such_rfc[0].contains("no RFC 999 file exists"),
            "{no_such_rfc:?}"
        );
    }

    // RFC 075 §4.6 / S5 -- the index row's table.

    #[test]
    fn readme_index_sections_orders_the_four_real_tables_correctly() {
        let readme = fs::read_to_string(repo_root().join("rfcs/README.md"))
            .expect("rfcs/README.md must exist");
        let sections = readme_index_sections(&readme);
        assert_eq!(
            sections
                .iter()
                .map(|&(folder, _, _)| folder)
                .collect::<Vec<_>>(),
            vec!["proposed", "accepted", "done", "archive"]
        );
        for window in sections.windows(2) {
            assert!(window[0].2 <= window[1].1, "{sections:?}");
        }
    }

    #[test]
    fn readme_index_table_findings_fires_when_a_real_rfcs_link_sits_in_the_wrong_table() {
        // RFC 070's real file lives under `accepted/`; this reproduces RFC
        // 075's own acceptance-time defect (S5's named first mutation) by
        // placing its link in the done table instead, via a synthetic
        // README rather than touching the real one.
        let readme = "\
# Loeres RFC Index

## Proposed RFCs

## Accepted RFCs

## Done RFCs

(accepted/070-where-a-binary-digest-lives-and-what-asserts-it.md)

## Archived RFCs
";
        let findings = readme_index_table_findings_under(readme, &repo_root());
        assert_eq!(findings.len(), 1, "{findings:?}");
        assert!(
            findings[0].contains("RFC 070") && findings[0].contains("done table"),
            "{findings:?}"
        );
    }

    #[test]
    fn readme_index_table_findings_is_silent_when_every_real_link_sits_in_its_own_table() {
        let readme = "\
# Loeres RFC Index

## Proposed RFCs

## Accepted RFCs

(accepted/070-where-a-binary-digest-lives-and-what-asserts-it.md)

## Done RFCs

## Archived RFCs
";
        assert_eq!(
            readme_index_table_findings_under(readme, &repo_root()),
            Vec::<String>::new()
        );
    }

    #[test]
    fn readme_index_table_findings_is_silent_on_the_real_tree() {
        let root = repo_root();
        let readme =
            fs::read_to_string(root.join("rfcs/README.md")).expect("rfcs/README.md must exist");
        assert_eq!(
            readme_index_table_findings_under(&readme, &root),
            Vec::<String>::new()
        );
    }

    // Shared helper.

    #[test]
    fn safe_prefix_len_never_lands_mid_character() {
        let text = "a—b—c"; // `—` is three UTF-8 bytes.
        for candidate in 0..=text.len() {
            let len = safe_prefix_len(text, candidate);
            assert!(text.is_char_boundary(len), "{candidate} -> {len}");
            assert!(len <= candidate, "{candidate} -> {len}");
        }
        assert_eq!(safe_prefix_len("short", 100), 5);
    }
}
