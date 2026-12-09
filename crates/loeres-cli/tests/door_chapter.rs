//! RFC 065 S1 (§2): the chapter is the fixture. This test reads
//! `docs/src/cli.md`, extracts its own `[problem]` example and its own
//! documented output by fence and heading -- not by line number, which
//! rots on the next edit (RFC 062) -- runs the real binary on the
//! extracted input, and asserts stdout equals the extracted output byte
//! for byte. Input and expectation come from one source, so neither can
//! drift from the other or from the binary, and there is no second
//! implementation of the door's formatting anywhere.
//!
//! RFC 065 S2 (§3): the door's `[problem]` keys map onto three `loeres`
//! traits -- `QuadraticObjective`, `BoxBounds`, `LinearInequalities` --
//! which the chapter's new §7 names as the exit into Rust. The assertion
//! is the compiler: if any of the three is renamed or removed, this file
//! fails to build.

use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::Command;

use loeres::{BoxBounds, LinearInequalities, QuadraticObjective};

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

/// The content of the ```` ```{lang} ```` fence that opens somewhere under
/// `heading` (a line matching it exactly, ignoring trailing whitespace)
/// and before the chapter's next `## ` heading.
///
/// Fails closed: panics, rather than returning an empty or default
/// string, when the heading, the fence open or the fence close cannot be
/// found. A fence-locating extractor that silently matches nothing is the
/// defect RFC 063's implementer hit first: a real-tree test that walked
/// zero files and reported success.
fn fenced_block_after(lines: &[&str], heading: &str, lang: &str) -> String {
    let heading_index = lines
        .iter()
        .position(|line| line.trim_end() == heading)
        .unwrap_or_else(|| panic!("the door chapter has no heading {heading:?}"));

    let section_end = lines[heading_index + 1..]
        .iter()
        .position(|line| line.starts_with("## "))
        .map(|offset| heading_index + 1 + offset)
        .unwrap_or(lines.len());
    let section = &lines[heading_index + 1..section_end];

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

#[test]
fn the_three_traits_section_7_points_to_still_exist() {
    fn _requires_the_three_traits<S, T>()
    where
        S: loeres::BaseScalar,
        T: QuadraticObjective<S> + BoxBounds<S> + LinearInequalities<S>,
    {
    }
}
