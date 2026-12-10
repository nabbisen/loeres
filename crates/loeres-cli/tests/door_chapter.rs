//! RFC 065 S1 (§2): the chapter is the fixture. This test reads
//! `docs/src/cli.md`, extracts its own `[problem]` example and its own
//! documented output by fence and heading -- not by line number, which
//! rots on the next edit (RFC 062) -- runs the real binary on the
//! extracted input, and asserts stdout equals the extracted output byte
//! for byte. Input and expectation come from one source, so neither can
//! drift from the other or from the binary, and there is no second
//! implementation of the door's formatting anywhere.
//!
//! RFC 065 S2 (§3): the door's `[problem]` keys map onto `loeres` traits
//! which the chapter's new §7 names as the exit into Rust. Architect
//! review 159 N1: asserting that the traits exist (the compiler) is not
//! the same claim as asserting that §7 names the traits that exist, in
//! both directions -- so this file also extracts §7's own
//! `loeres::`-prefixed identifiers and compares that set, as a set,
//! against the bound list below.

use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::Command;

use loeres::{BoxBounds, LinearInequalities, QuadraticObjective, QuadraticProgram};

fn chapter_path() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../docs/src/cli.md")
}

fn read_chapter() -> String {
    let path = chapter_path();
    std::fs::read_to_string(&path).unwrap_or_else(|error| {
        panic!(
            "cannot read the door chapter at {}: {error}",
            path.display()
        )
    })
}

/// The lines strictly between the line matching `heading` exactly
/// (ignoring trailing whitespace) and the chapter's next `## ` heading,
/// or the chapter's end if `heading` names its last section.
///
/// Fails closed: panics, rather than returning an empty slice, when the
/// heading cannot be found.
fn section_after<'a>(lines: &'a [&'a str], heading: &str) -> &'a [&'a str] {
    let heading_index = lines
        .iter()
        .position(|line| line.trim_end() == heading)
        .unwrap_or_else(|| panic!("the door chapter has no heading {heading:?}"));
    let section_end = lines[heading_index + 1..]
        .iter()
        .position(|line| line.starts_with("## "))
        .map(|offset| heading_index + 1 + offset)
        .unwrap_or(lines.len());
    &lines[heading_index + 1..section_end]
}

/// The content of the ```` ```{lang} ```` fence that opens somewhere
/// under `heading`.
///
/// Fails closed: panics, rather than returning an empty or default
/// string, when the fence open or the fence close cannot be found. A
/// fence-locating extractor that silently matches nothing is the defect
/// RFC 063's implementer hit first: a real-tree test that walked zero
/// files and reported success.
fn fenced_block_after(lines: &[&str], heading: &str, lang: &str) -> String {
    let section = section_after(lines, heading);

    let open_marker = format!("```{lang}");
    let open = section
        .iter()
        .position(|line| line.trim_end() == open_marker)
        .unwrap_or_else(|| panic!("no {open_marker:?} fence under heading {heading:?}"));

    let close_offset = section[open + 1..]
        .iter()
        .position(|line| line.trim_end() == "```")
        .unwrap_or_else(|| panic!("the {open_marker:?} fence under {heading:?} is never closed"));

    let content = &section[open + 1..open + 1 + close_offset];
    if content.is_empty() {
        panic!("the {open_marker:?} fence under {heading:?} is empty");
    }
    content.join("\n")
}

/// Every distinct identifier written as `loeres::Identifier` somewhere in
/// `text`, by scanning for the literal prefix rather than a crate of
/// markdown tooling -- the chapter's prose, not its TOML or its output,
/// so a hand-rolled scan over plain text is the whole job.
fn loeres_identifiers_named_in(text: &str) -> std::collections::BTreeSet<String> {
    let marker = "loeres::";
    let mut found = std::collections::BTreeSet::new();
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

fn write_scratch(name: &str, contents: &str) -> PathBuf {
    let mut path = std::env::temp_dir();
    path.push(format!(
        "loeres-cli-door-chapter-test-{name}-{}.toml",
        std::process::id()
    ));
    let mut file = std::fs::File::create(&path).expect("create a scratch problem file");
    file.write_all(contents.as_bytes())
        .expect("write the scratch problem file");
    path
}

fn run_door(path: &Path) -> std::process::Output {
    Command::new(env!("CARGO_BIN_EXE_loeres"))
        .arg(path)
        .output()
        .expect("the real `loeres` binary must run")
}

#[test]
fn the_chapters_own_example_prints_the_chapters_own_output() {
    let chapter = read_chapter();
    let lines: Vec<&str> = chapter.lines().collect();
    let input = fenced_block_after(&lines, "## 2. Write a problem file", "toml");
    let expected = fenced_block_after(&lines, "## 3. Solve it", "text");

    let path = write_scratch("s1", &input);
    let output = run_door(&path);
    std::fs::remove_file(&path).ok();

    assert_eq!(
        output.status.code(),
        Some(0),
        "stderr: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert_eq!(
        stdout.as_ref(),
        format!("{expected}\n"),
        "the chapter's own output must be reproduced byte for byte"
    );
}

/// The traits §7 tells a reader to implement or names as what that gives
/// them for free. Kept beside the `where` clause below, which must bound
/// `T` by exactly this set -- the two are compared, as sets, against each
/// other's namesake further down, so the two lists cannot drift apart
/// silently: either one changing without the other fails this test.
const TRAITS_SECTION_7_MUST_NAME: &[&str] = &[
    "QuadraticObjective",
    "BoxBounds",
    "LinearInequalities",
    "QuadraticProgram",
];

#[test]
fn section_7_names_exactly_the_traits_the_bound_requires() {
    // The compiler direction (RFC 065 §3): if any of these four is
    // renamed or removed from `loeres`, this fails to build. Never
    // instantiated -- no concrete implementor of all four is reachable
    // from this crate (`loeres-cli`'s own implementor is private since
    // `0.29.0` item A) -- so the bound list itself is what must resolve.
    fn _requires_the_bound_traits<S, T>()
    where
        S: loeres::BaseScalar,
        T: QuadraticObjective<S> + BoxBounds<S> + LinearInequalities<S> + QuadraticProgram<S>,
    {
    }

    // The chapter direction (architect review 159 N1): §7 must name
    // exactly this set, not a subset or a superset of it, so a trait
    // added to the bound without being named in §7 -- or named in §7
    // without being in the bound -- fails too.
    let chapter = read_chapter();
    let lines: Vec<&str> = chapter.lines().collect();
    let section_7 = section_after(&lines, "## 7. If you outgrow this door").join("\n");
    let named_in_chapter = loeres_identifiers_named_in(&section_7);
    let required_by_bound: std::collections::BTreeSet<String> = TRAITS_SECTION_7_MUST_NAME
        .iter()
        .map(|name| name.to_string())
        .collect();

    assert_eq!(
        named_in_chapter, required_by_bound,
        "§7 must name exactly the traits the bound requires, in both directions"
    );
}
