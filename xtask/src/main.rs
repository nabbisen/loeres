//! Loeres repository automation.
//!
//! `xtask` is a `std` developer tool. It must never become a dependency of any
//! library crate (external design §1.1). It hosts the verification gates that
//! keep the server/edge boundary intact.
//!
//! RFC 010 defines `check` as the developer aggregate. Accepted RFC 019
//! separates `release-gate` into a complete, non-publishing candidate gate.

mod checks;

use std::process::ExitCode;

const IMPLEMENTED: &[&str] = &[
    "check",
    "release-gate",
    "check-rfcs",
    "zero-bleed",
    "no-std",
    "feature-matrix",
    "target-profiles",
    "panic-audit",
    "check-public-api",
    "size-budget",
    "supply-chain",
    "unsafe-audit",
    "conformance",
    "doc-currency",
    "examples",
    "review-evidence",
    "link-audit",
    "differential",
    "published-metadata",
    "published-identity",
    "doc-build",
    "bench",
    "bench-baseline",
    "throughput",
    "lp",
    "watch-runs",
];

fn main() -> ExitCode {
    let args = std::env::args().skip(1).collect::<Vec<_>>();
    let cmd = args.first().map(String::as_str);
    let ok = match cmd {
        Some("check") => checks::release_gate::run_developer(),
        Some("release-gate") => checks::release_gate::run_release(&args[1..]),
        Some("zero-bleed") => checks::zero_bleed::run(),
        Some("no-std") => checks::no_std::run(),
        Some("check-rfcs") => checks::check_rfcs::run(),
        Some("feature-matrix") => checks::feature_matrix::run(),
        Some("target-profiles") => checks::target_profiles::run(),
        Some("panic-audit") => checks::panic_audit::run(),
        Some("check-public-api") => checks::public_api::run(),
        Some("size-budget") => checks::size_budget::run(),
        Some("supply-chain") => checks::supply_chain::run(),
        Some("unsafe-audit") => checks::unsafe_audit::run(),
        Some("conformance") => checks::conformance::run(&args[1..]),
        Some("doc-currency") => checks::doc_currency::run(),
        Some("examples") => checks::examples::run(),
        Some("review-evidence") => checks::review_evidence::run(),
        Some("link-audit") => checks::link_audit::run(),
        Some("differential") => checks::differential::run(),
        Some("published-metadata") => checks::published_metadata::run(),
        Some("published-identity") => checks::published_identity::run(&args[1..]),
        Some("doc-build") => checks::doc_build::run(),
        Some("bench") => checks::bench::run(),
        Some("bench-baseline") => checks::bench_baseline::run(),
        Some("throughput") => checks::throughput::run(),
        Some("lp") => checks::lp::run(),
        Some("watch-runs") => checks::watch_runs::run(&args[1..]),
        Some(other) => {
            eprintln!("xtask: unknown command `{other}`");
            usage();
            false
        }
        None => {
            usage();
            false
        }
    };
    if ok {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}

fn usage() {
    eprintln!("usage: cargo xtask <command> [args]\n");
    eprintln!("implemented:");
    for c in IMPLEMENTED {
        eprintln!("  {c}");
    }
}

#[cfg(test)]
mod tests {
    use super::IMPLEMENTED;
    use std::collections::BTreeSet;

    /// Every `Some("...")` command string the dispatch `match` in `main`
    /// actually routes, maintained by hand beside it. Rust gives no way to
    /// enumerate a `match`'s string-literal patterns at compile time, so
    /// this list and the match arms above are two independent sources of
    /// truth; this test is what notices when they drift (RFC 062 S1).
    const DISPATCHED: &[&str] = &[
        "check",
        "release-gate",
        "zero-bleed",
        "no-std",
        "check-rfcs",
        "feature-matrix",
        "target-profiles",
        "panic-audit",
        "check-public-api",
        "size-budget",
        "supply-chain",
        "unsafe-audit",
        "conformance",
        "doc-currency",
        "examples",
        "review-evidence",
        "link-audit",
        "differential",
        "published-metadata",
        "published-identity",
        "doc-build",
        "bench",
        "bench-baseline",
        "throughput",
        "lp",
        "watch-runs",
    ];

    #[test]
    fn implemented_and_the_dispatch_match_are_symmetric() {
        let implemented: BTreeSet<&str> = IMPLEMENTED.iter().copied().collect();
        let dispatched: BTreeSet<&str> = DISPATCHED.iter().copied().collect();
        let listed_but_unroutable: Vec<_> = implemented.difference(&dispatched).collect();
        let routable_but_unlisted: Vec<_> = dispatched.difference(&implemented).collect();
        assert!(
            listed_but_unroutable.is_empty(),
            "in IMPLEMENTED but no dispatch arm routes it: {listed_but_unroutable:?}"
        );
        assert!(
            routable_but_unlisted.is_empty(),
            "a dispatch arm routes it but IMPLEMENTED does not list it: {routable_but_unlisted:?}"
        );
        // A set comparison alone passes when a duplicate in one raw list
        // cancels an omission in the same list — the count is what a
        // symmetric pair of mistakes cannot survive.
        assert_eq!(
            IMPLEMENTED.len(),
            DISPATCHED.len(),
            "IMPLEMENTED and DISPATCHED must have the same length, not just the same set"
        );
        assert_eq!(IMPLEMENTED.len(), 26);
    }
}
