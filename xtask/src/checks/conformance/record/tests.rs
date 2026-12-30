use std::path::Path;

use super::{RECORD, lines};

/// RFC 082 §6: every solve returns what the record holds, to the bit. On a
/// difference the lines of this run are written beside the build, for
/// comparison. `record.txt` is rewritten only for a change that is meant to
/// change numbers, and then after what did not change has been checked.
#[test]
fn every_solve_returns_what_the_record_holds() {
    let actual = match lines() {
        Ok(actual) => actual,
        Err(message) => panic!("the cases did not run: {message}"),
    };
    let expected: Vec<&str> = RECORD.lines().collect();
    let differing: Vec<usize> = (0..actual.len().max(expected.len()))
        .filter(|&index| actual.get(index).map(String::as_str) != expected.get(index).copied())
        .collect();
    let Some(&first) = differing.first() else {
        return;
    };
    let out = Path::new(env!("CARGO_MANIFEST_DIR")).join("../target/solve-record.actual.txt");
    let written = std::fs::write(&out, actual.join("\n") + "\n");
    panic!(
        "{} of {} lines differ from record.txt, the first at line {}:\n  recorded: {:?}\n  \
         now:      {:?}\nall lines of this run: {} ({written:?})",
        differing.len(),
        expected.len(),
        first + 1,
        expected.get(first),
        actual.get(first),
        out.display()
    );
}

/// The record holds what RFC 082's handoff asks of it.
#[test]
fn the_record_covers_every_kind_of_case() {
    let count = |part: &str| RECORD.lines().filter(|line| line.contains(part)).count();
    for side in ["device", "cluster"] {
        for scalar in ["f64", "f32", "q32"] {
            let of = |family: &str| {
                RECORD
                    .lines()
                    .filter(|line| line.starts_with(family))
                    .filter(|line| line.contains(&format!("/{side}/{scalar} ")))
                    .count()
            };
            assert!(of("box/") >= 200, "box {side} {scalar}");
            assert!(of("constrained/") >= 200, "constrained {side} {scalar}");
        }
    }
    assert!(count("fixture/") >= 60);
    // Both reached and unreached caps, and a refusal.
    assert!(count("Converged ConvergenceCriterion") > 100);
    assert!(count("NotConverged IterationCap") > 100);
    assert!(count("error=") > 10);
    assert!(count("hits=0 ") > 100);
    assert!(count("Infeasible InfeasibilityProved") > 0);
}
