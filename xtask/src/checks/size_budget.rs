//! `size-budget` — report current size-budget evidence (RFC 010).
//!
//! RFC 040 adds the measurement RFC 010 §3.7 asked for and nobody had built: `.text`
//! and `.rodata` of one concrete device-kernel instantiation, measured on the
//! instantiation's own compiled object (`cargo rustc -- --emit=obj` in a **declared**
//! environment, then `size -A`), summed by section-name prefix because the target
//! emits one section per function (`.text.<symbol>`, so an exact `.text` match reads
//! zero — RFC 040 §2.3).
//!
//! **The reference build runs through `util::cargo_in_declared_env`, not the
//! ambient shell's cargo environment** (architect review 129 F2, following F1):
//! `RUSTFLAGS`, `CARGO_PROFILE_*`, `CARGO_TARGET_DIR` and a handful of siblings each
//! produce a *different, confidently wrong* number — measured moves of 54.8% and
//! 54.2% from the pinned baseline, or an object the gate cannot find at all — with no
//! change to the measured code path. `CARGO_INCREMENTAL=0` is set explicitly (closing
//! a prior, narrower version of the same hazard) rather than merely cleared, since it
//! is a declared constant of the measurement and not only something to neutralize.
//! The failure message's printed remedy — re-measure and re-pin — is actively wrong
//! under any of these, since re-pinning to a flag-dependent number would then fail
//! for everyone whose shell does not have that flag set.
//!
//! **This figure is enforced**, not by an absolute ceiling but by a bounded delta from
//! a pinned baseline (RFC 040 §2.3): a move past the declared fraction fails. On a
//! legitimate failure — the measured code path genuinely changed — the remedy is to
//! re-measure, understand the change, and update the figure that moved (and the
//! fraction, if that judgement changes too) in the same commit that moved it, exactly
//! as a `bench-baseline` pin is updated when counted work legitimately changes.
//!
//! The device **rlib** file size below measures something else — compiler metadata,
//! not code (RFC 040 §1): the device entry points are generic over `const N` and
//! `const M`, so a standalone build of the crate itself emits almost no instantiated
//! code. It stays, advisory, with its `.rmeta`-vs-other composition stated so it is
//! never mistaken for a device budget again.

use std::fs;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use super::util::{cargo, cargo_in_declared_env, collect_ext, command_stdout};

const DEVICE_TARGET: &str = "thumbv7em-none-eabihf";
const REFERENCE_MANIFEST: &str = "device-size-reference/Cargo.toml";
const REFERENCE_CRATE: &str = "device_size_reference";
/// RFC 040 §2.1: a different instantiation is a different number, so this is a
/// declared constant of the measurement, printed beside every figure.
const REFERENCE_N: usize = 8;
const REFERENCE_M: usize = 4;
/// RFC 040 §2.3: the section-name prefixes this measurement sums.
const MEASURED_PREFIXES: &[&str] = &[".text", ".rodata"];
/// A measurement of this exact fixture, not a guess: `.text + .rodata` of
/// `reference_solve`'s compiled object, release, `thumbv7em-none-eabihf`.
///
/// Re-pinned from 10,120 for RFC 082 (`0.34.0`). The errors that carry a payload
/// made `reference_solve` smaller (10,142 bytes before them, 9,194 after): its
/// additions, multiplications and subtractions are as many as before, and why it
/// compares less was not established from the disassembly. The finite scans of
/// `c`, `Q` and `b` before the loop then added 1,190 bytes, giving 10,384.
///
/// The one problem description, with vectors as slices, brought it to 10,144.
/// The scans of `Q` and `A` stay two loops with constant bounds: one shared
/// function taking the bounds as arguments measured 11,674.
///
/// The fixture's diagonal of `Q` was a constant until `0.34.0` slice S4b, so
/// the compiler removed the convexity check's test of it: 10,144 then, and
/// 10,280 with a diagonal that depends on the run's input, over the same
/// library code.
///
/// The test of `converged` and the bound on the objective (RFC 081, slice S4b)
/// brought it to 29,076. Most of that is `refine`, `bound`, the row checks and
/// the slope facts, unrolled at `(8, 4)` over software `f64`; at
/// `opt-level = "s"` the fixture went from 9,090 to 18,440.
///
/// The check that a projection meets the rows it holds, and one price for each
/// row (RFC 081 §0.6 and §0.7), brought it to 31,532. `Rows::held_met` is 1,674
/// bytes of the 2,456; the rest is in the test of each variable, the refinement
/// and `reference_solve`.
///
/// Ending a projection at a sweep that changes nothing (RFC 081 §0.8) added 64
/// bytes: 31,596.
///
/// The proof of `infeasible` (RFC 081 §5) added 3,714 bytes, 2,488 of them the
/// test of weights: 35,310. Inlined at both of its calls that test is two
/// copies and the figure is 38,466, so it is compiled once. Comparing exact
/// sums in the wide type left the floating code 8 bytes shorter: 35,302.
///
/// Answering a proof the same way in both timing modes added 144 bytes: 35,446.
/// The violation pass, which now reads every row before it refuses one, grew by
/// 128 of them.
///
/// A step per variable (RFC 081 §6) added 392 bytes: 35,838. The fixture takes
/// one step for all, a constant, so the compiler drops the rest of the new code:
/// [`RUN_TIME_STEP_BASELINE_BYTES`] watches that.
const REFERENCE_BASELINE_BYTES: u64 = 35_838;
/// The same fixture with the step chosen from the run's input, so that the code
/// of both kinds of step is in the object: what a caller who can take either
/// pays.
///
/// 42,738 when the slice landed. Raising the quotients of a ratio, so that no
/// step over fixed point is above the rule's, added 134 bytes: 42,872. With
/// `Step::PerVariable` written as the constant the figure is 41,064.
const RUN_TIME_STEP_BASELINE_BYTES: u64 = 42_872;

/// One build of the reference instantiation, and the figure pinned for it.
struct Variant {
    step: &'static str,
    /// The fixture's feature, where this is not its default build.
    feature: Option<&'static str>,
    /// Its own, so that the object found is this build's: a build that is up to
    /// date writes none, and the newest object could then be another's.
    target_dir: &'static str,
    pinned: u64,
}

const VARIANTS: [Variant; 2] = [
    Variant {
        step: "one for all, a constant",
        feature: None,
        target_dir: "device-size-reference/target",
        pinned: REFERENCE_BASELINE_BYTES,
    },
    Variant {
        step: "chosen at run time",
        feature: Some("step-chosen-at-run-time"),
        target_dir: "device-size-reference/target/step-chosen-at-run-time",
        pinned: RUN_TIME_STEP_BASELINE_BYTES,
    },
];

impl Variant {
    /// Where this build's object is searched for.
    fn object_root(&self) -> PathBuf {
        Path::new(self.target_dir)
            .join(DEVICE_TARGET)
            .join("release")
    }
}
/// Proposed by the implementer (RFC 040 §2.3 deliberately states no number, so the
/// architect rules on this one): loose enough to absorb ordinary rustc/LLVM codegen
/// jitter across a minor toolchain bump, tight enough that a real change to the
/// measured code path — even one small added branch, on a function this size —
/// moves the figure by more than this. Justified at length in the review request.
const REFERENCE_DELTA_FRACTION: f64 = 0.10;

pub fn run() -> bool {
    eprintln!("[size-budget] reporting device artifact and public type budgets");
    eprintln!("  mode: advisory, except the pinned reference-instantiation delta below");
    let build_ok = cargo(&[
        "build",
        "--target",
        DEVICE_TARGET,
        "-p",
        "loeres-device",
        "--no-default-features",
    ]);
    if !build_ok {
        eprintln!("[size-budget] FAIL");
        return false;
    }
    let rlib_ok =
        report_rlib_composition("target/thumbv7em-none-eabihf/debug/libloeres_device.rlib");
    // Every one is measured, whether or not an earlier one failed.
    let measured = VARIANTS.map(|variant| report_reference(&variant));
    let reference_ok = !measured.contains(&false);
    eprintln!("  enforced: SolverError <= 16 bytes (const assert in crates/loeres/src/error.rs)");
    let ok = rlib_ok && reference_ok;
    eprintln!("[size-budget] {}", if ok { "PASS" } else { "FAIL" });
    ok
}

/// Advisory (RFC 040 §2.4): the rlib file size, with its `.rmeta`-vs-other
/// composition measured and stated, so it is never read as a device code budget.
fn report_rlib_composition(path: &str) -> bool {
    let path_ref = Path::new(path);
    let total = match fs::metadata(path_ref) {
        Ok(meta) => meta.len(),
        Err(e) => {
            eprintln!("  unavailable: {path}: size unavailable ({e})");
            return false;
        }
    };
    match command_stdout("size", &["-A", path]) {
        Some(output) => {
            let (metadata, _other) = rlib_metadata_and_other_bytes(&output);
            let percent = if total == 0 {
                0.0
            } else {
                100.0 * metadata as f64 / total as f64
            };
            eprintln!(
                "  advisory: {path}: {total} bytes total, {metadata} ({percent:.0}%) is \
                 compiler metadata (.rmeta*) — not a device code budget; see \
                 device-size-reference below for one"
            );
        }
        None => {
            eprintln!(
                "  advisory: {path}: {total} bytes total (composition breakdown unavailable: \
                 `size -A` did not run)"
            );
        }
    }
    true
}

/// RFC 040 S1/S2: build the reference instantiation, find its own compiled object,
/// sum `.text*`/`.rodata*` with `size -A`, and enforce the pinned delta. An
/// unavailable tool, build or object **fails** — RFC 010 §3.7: an unavailable
/// required measurement must not pass silently.
fn report_reference(variant: &Variant) -> bool {
    let mut args = vec![
        "rustc".to_owned(),
        "--locked".to_owned(),
        "--manifest-path".to_owned(),
        REFERENCE_MANIFEST.to_owned(),
        "--target-dir".to_owned(),
        variant.target_dir.to_owned(),
        "--release".to_owned(),
        "--target".to_owned(),
        DEVICE_TARGET.to_owned(),
    ];
    if let Some(feature) = variant.feature {
        args.extend(["--features".to_owned(), feature.to_owned()]);
    }
    args.extend(["--".to_owned(), "--emit=obj".to_owned()]);
    let build_ok = cargo_in_declared_env(&args, &[("CARGO_INCREMENTAL", "0".to_owned())]);
    if !build_ok {
        eprintln!("  unavailable: device-size-reference did not build");
        return false;
    }
    let Some(object) = find_reference_object(&variant.object_root()) else {
        eprintln!("  unavailable: no compiled object found for device-size-reference");
        return false;
    };
    let Some(output) = command_stdout("size", &["-A", &object.to_string_lossy()]) else {
        eprintln!("  unavailable: `size -A` did not run (tool missing or object unreadable)");
        return false;
    };
    let total = sum_prefixed_sections(&output, MEASURED_PREFIXES);
    let delta = relative_delta(total, variant.pinned);
    let within = delta <= REFERENCE_DELTA_FRACTION;
    eprintln!(
        "  enforced: device-size-reference (N={REFERENCE_N}, M={REFERENCE_M}, release, panic=abort, \
         incremental=0, step {}): .text+.rodata = {total} bytes (pinned {}, delta {:.1}%, bound {:.0}%; tool: size -A)",
        variant.step,
        variant.pinned,
        delta * 100.0,
        REFERENCE_DELTA_FRACTION * 100.0
    );
    if !within {
        eprintln!(
            "  FAIL: device-size-reference moved {:.1}% from its pinned baseline, past the \
             {:.0}% bound. Re-measure, understand the change, and update this \
             build's pinned figure in the same commit that moved it.",
            delta * 100.0,
            REFERENCE_DELTA_FRACTION * 100.0
        );
    }
    within
}

/// `|measured - baseline| / baseline`, as a fraction. `0.0` if `baseline` is `0`
/// (nothing to compare a delta against).
fn relative_delta(measured: u64, baseline: u64) -> f64 {
    if baseline == 0 {
        return 0.0;
    }
    (measured as f64 - baseline as f64).abs() / baseline as f64
}

/// The most recently built `device_size_reference-*.o` under the fixture's own
/// `target/<DEVICE_TARGET>/release/` subtree. **Searched for, not known**: cargo
/// 1.100 moved the object from `release/deps/` to a per-package `release/build/.../out/`
/// directory (architect review 127 E1), so this recurses the whole `release/` subtree
/// rather than reading one fixed directory — it survives the next layout change the
/// same way it survives this one, with no toolchain-version check.
fn find_reference_object(release_dir: &Path) -> Option<PathBuf> {
    let mut object_paths = Vec::new();
    collect_ext(release_dir, "o", &mut object_paths);
    let candidates = object_paths.into_iter().filter_map(|path| {
        let modified = fs::metadata(&path).and_then(|m| m.modified()).ok()?;
        Some((path, modified))
    });
    newest_object_named(candidates, REFERENCE_CRATE)
}

/// Pure over a listing of `(path, modified)` pairs — the filesystem walk and the
/// `fs::metadata` read happen outside this function, which only compares what it is
/// given. Kept pure so the two-layout search is testable on literals rather than a
/// fixture that fakes a cargo layout (RFC 040 object-path correction).
fn newest_object_named(
    candidates: impl IntoIterator<Item = (PathBuf, SystemTime)>,
    crate_name: &str,
) -> Option<PathBuf> {
    candidates
        .into_iter()
        .filter(|(path, _)| {
            path.file_name()
                .and_then(|n| n.to_str())
                .is_some_and(|n| n.starts_with(crate_name))
        })
        .max_by_key(|(_, modified)| *modified)
        .map(|(path, _)| path)
}

/// One `(name, size)` pair per real section line in `size -A` output. A "real"
/// section line's name begins `.`; this excludes the `Total` line (whose size would
/// otherwise parse as a valid number too) and the member/header lines archive output
/// adds, without needing to match them by content.
fn parsed_sections(size_a_output: &str) -> impl Iterator<Item = (&str, u64)> {
    size_a_output.lines().filter_map(|line| {
        let mut parts = line.split_whitespace();
        let name = parts.next()?;
        if !name.starts_with('.') {
            return None;
        }
        let size: u64 = parts.next()?.parse().ok()?;
        Some((name, size))
    })
}

/// Sum every section whose name begins with one of `prefixes` (RFC 040 §2.3): the
/// target emits one section per function, so an exact name match would read zero.
fn sum_prefixed_sections(size_a_output: &str, prefixes: &[&str]) -> u64 {
    parsed_sections(size_a_output)
        .filter(|(name, _)| prefixes.iter().any(|p| name.starts_with(p)))
        .map(|(_, size)| size)
        .sum()
}

/// `(.rmeta* bytes, everything else)`, over every member of an archive's `size -A`
/// output (an rlib is an `ar` archive of several objects plus the `.rmeta`/
/// `.rmeta-link` metadata members; GNU `size` reports each member's sections).
fn rlib_metadata_and_other_bytes(size_a_output: &str) -> (u64, u64) {
    let mut metadata = 0u64;
    let mut other = 0u64;
    for (name, size) in parsed_sections(size_a_output) {
        if name.starts_with(".rmeta") {
            metadata += size;
        } else {
            other += size;
        }
    }
    (metadata, other)
}

#[cfg(test)]
mod tests {
    use super::{
        VARIANTS, newest_object_named, relative_delta, rlib_metadata_and_other_bytes,
        sum_prefixed_sections,
    };
    use std::path::PathBuf;
    use std::time::{Duration, SystemTime};

    #[test]
    fn newest_object_named_prefers_the_newer_candidate_regardless_of_layout() {
        let deps_layout = (
            PathBuf::from(
                "device-size-reference/target/thumbv7em-none-eabihf/release/deps/device_size_reference-aaa.o",
            ),
            SystemTime::UNIX_EPOCH + Duration::from_secs(1),
        );
        let build_layout = (
            PathBuf::from(
                "device-size-reference/target/thumbv7em-none-eabihf/release/build/device-size-reference/bbb/out/device_size_reference-bbb.o",
            ),
            SystemTime::UNIX_EPOCH + Duration::from_secs(2),
        );

        // build/ layout newer: it wins, proving deps/ is not privileged.
        assert_eq!(
            newest_object_named(
                [deps_layout.clone(), build_layout.clone()],
                "device_size_reference"
            ),
            Some(build_layout.0.clone())
        );

        // deps/ layout newer: it wins, proving build/ is not privileged either.
        let older_build = (
            build_layout.0.clone(),
            SystemTime::UNIX_EPOCH + Duration::from_secs(0),
        );
        assert_eq!(
            newest_object_named([deps_layout.clone(), older_build], "device_size_reference"),
            Some(deps_layout.0)
        );
    }

    #[test]
    fn newest_object_named_excludes_an_unrelated_crates_object() {
        let unrelated = (
            PathBuf::from(
                "device-size-reference/target/thumbv7em-none-eabihf/release/deps/some_other_crate-aaa.o",
            ),
            SystemTime::UNIX_EPOCH + Duration::from_secs(1),
        );
        assert_eq!(
            newest_object_named([unrelated], "device_size_reference"),
            None
        );
    }

    #[test]
    fn no_build_is_searched_for_another_s_object() {
        for (i, one) in VARIANTS.iter().enumerate() {
            for (k, other) in VARIANTS.iter().enumerate() {
                if i != k {
                    assert!(!other.object_root().starts_with(one.object_root()));
                }
            }
        }
    }

    #[test]
    fn sums_only_text_and_rodata_prefixed_sections() {
        let output = "\
object.o  :\n\
section                          size   addr\n\
.text                                0      0\n\
.text.reference_solve             9024      0\n\
.ARM.exidx.text.reference_solve      8      0\n\
.rodata.big_table                  512      0\n\
.comment                            45      0\n\
Total                            10873\n";
        assert_eq!(sum_prefixed_sections(output, &[".text", ".rodata"]), 9536);
    }

    #[test]
    fn an_exact_name_match_alone_would_read_zero() {
        // The reason the sum is by prefix, not by exact name: the target emits one
        // section per function (`.text.<symbol>`), so an exact `.text` match on its
        // own reads only the always-empty umbrella section.
        let output = ".text    0    0\n.text.reference_solve   9024   0\n";
        assert_eq!(
            output
                .lines()
                .find(|l| l.split_whitespace().next() == Some(".text"))
                .and_then(|l| l.split_whitespace().nth(1))
                .and_then(|s| s.parse::<u64>().ok()),
            Some(0)
        );
        assert_eq!(sum_prefixed_sections(output, &[".text"]), 9024);
    }

    #[test]
    fn an_empty_or_header_only_output_sums_to_zero() {
        assert_eq!(sum_prefixed_sections("", &[".text", ".rodata"]), 0);
        assert_eq!(
            sum_prefixed_sections("section size addr\nTotal 0\n", &[".text", ".rodata"]),
            0
        );
    }

    #[test]
    fn relative_delta_is_symmetric_around_the_baseline() {
        assert_eq!(relative_delta(11_000, 10_000), 0.1);
        assert_eq!(relative_delta(9_000, 10_000), 0.1);
        assert_eq!(relative_delta(10_000, 10_000), 0.0);
        assert_eq!(relative_delta(5, 0), 0.0);
    }

    #[test]
    fn rlib_composition_excludes_the_total_line_from_either_bucket() {
        // A naive "not .rmeta" filter would double-count the `Total` line, since its
        // size parses as a valid number too; `parsed_sections` excludes it by
        // requiring the name to start with `.`.
        let output = "\
lib.rmeta   (ex target/.../libloeres_device.rlib):\n\
section    size   addr\n\
.rmeta   23631      0\n\
Total    23631\n\
\n\
loeres_device-abc.o   (ex target/.../libloeres_device.rlib):\n\
section           size   addr\n\
.text                0      0\n\
.comment            45      0\n\
Total               45\n";
        assert_eq!(rlib_metadata_and_other_bytes(output), (23631, 45));
    }
}
