//! RFC 066 S2 (§3): replaces RFC 065 S1's chapter-reading test.
//! `binary == fixture` is asserted here, against a fixture pair
//! (`src/cli/example-problem.toml`, which `--help` prints, and
//! `tests/door/expected-stdout.txt`) that is *inside the package*, so this test runs from a clone, from the source
//! archive, and from the published `.crate` -- which `docs/src/cli.md`
//! never is (C1). `doc-currency` asserts `chapter == fixture`,
//! repository-only; together the two give `chapter == binary`, the claim
//! this file used to assert directly in one test that could not run from
//! the package.
//!
//! §7's trait-set assertion (RFC 065 §3) keeps its compiler direction here
//! -- the `where`-bound function below, now bounding exactly
//! `loeres_cli::contract::DOOR_EXIT_TRAITS`' namesakes -- but its chapter
//! direction moved to `doc-currency`, which cannot read this file. The
//! runtime check just below the bound closes the loop: without it, nothing
//! would notice `DOOR_EXIT_TRAITS` (published, read by `doc-currency`)
//! drifting from the literal names the bound actually requires.

use std::path::{Path, PathBuf};
use std::process::Command;

use loeres::{BoxBounds, LinearInequalities, QuadraticObjective, QuadraticProgram};
use loeres_cli::contract::DOOR_EXIT_TRAITS;

fn fixture_path(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(name)
}

fn read_fixture(name: &str) -> String {
    let path = fixture_path(name);
    std::fs::read_to_string(&path)
        .unwrap_or_else(|error| panic!("cannot read fixture {}: {error}", path.display()))
}

fn run_door(path: &Path) -> std::process::Output {
    Command::new(env!("CARGO_BIN_EXE_loeres"))
        .arg(path)
        .output()
        .expect("the real `loeres` binary must run")
}

#[test]
fn the_fixture_problem_prints_the_fixture_stdout() {
    // Architect review 186 N1: of this fixture's lines, only
    // `max_constraint_violation = 0` discriminates `render_f64_by_magnitude`
    // from the `{:e}`-always rule it replaced -- `tolerance`/
    // `projection_tolerance`'s default `1e-10` and `step_scale`'s `0.25`
    // render identically under both, so this byte-for-byte equality pins
    // one of the seven sites `0.32.0` slice 1 repaired, not all seven.
    // `exit_statuses.rs`'s `c1_report_renders_*` tests pin the rest, with
    // values chosen so the two rules disagree.
    let problem_path = fixture_path("src/cli/example-problem.toml");
    let expected = read_fixture("tests/door/expected-stdout.txt");

    let output = run_door(&problem_path);

    assert_eq!(
        output.status.code(),
        Some(0),
        "stderr: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert_eq!(
        stdout.as_ref(),
        expected,
        "the fixture's own expected stdout must be reproduced byte for byte"
    );
}

#[test]
fn section_7_s_bound_is_exactly_door_exit_traits() {
    // The compiler direction (RFC 065 §3): if any of `DOOR_EXIT_TRAITS`'
    // namesakes is renamed or removed from `loeres`, this fails to build.
    // Never instantiated -- no concrete implementor of all four is
    // reachable from this crate (`loeres-cli`'s own implementor is private
    // since `0.29.0` item A) -- so the bound list itself is what must
    // resolve.
    fn _requires_the_bound_traits<S, T>()
    where
        S: loeres::BaseScalar,
        T: QuadraticObjective<S> + BoxBounds<S> + LinearInequalities<S> + QuadraticProgram<S>,
    {
    }

    // The runtime direction: the four literal names the bound above
    // actually requires must equal `DOOR_EXIT_TRAITS`, as a set, in both
    // directions -- otherwise the constant `doc-currency` compares §7
    // against could silently drift from what the bound requires, and
    // nothing in this crate would notice.
    // Architect review 161 N4: the `where` bound above is authoritative --
    // this literal list is a copy of it for comparison, so a trait added to
    // or removed from the bound must be added to or removed from this list
    // too, in the same edit.
    let bound_requires: std::collections::BTreeSet<&str> = [
        "QuadraticObjective",
        "BoxBounds",
        "LinearInequalities",
        "QuadraticProgram",
    ]
    .into_iter()
    .collect();
    let contract: std::collections::BTreeSet<&str> = DOOR_EXIT_TRAITS.iter().copied().collect();
    assert_eq!(
        bound_requires, contract,
        "DOOR_EXIT_TRAITS must name exactly the traits the bound above requires"
    );
}
