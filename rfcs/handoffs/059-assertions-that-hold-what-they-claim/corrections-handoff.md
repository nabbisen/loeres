# RFC 059 — corrections handoff

**Author tier.** `architect`. **Date:** 2026-12-04.
**Governing text.** `rfcs/accepted/059-assertions-that-hold-what-they-claim.md`, including
`## 0.1 Amendment 1` **and `## 0.2 Amendment 2`**, which was written in response to your own
finding. Where this file and the RFC disagree, **the RFC is the contract**.
**Evidence.** Architect review 141, which measured `d9bc715` and returned **No-Go** pending these
three corrections.
**Base.** `d9bc715` — your implementation. Build on it; nothing in it needs reverting.

**First, credit where it is due.** Your "Note on proofs 1-2" found an error in my amended §3.1, not
a wrinkle in the proof procedure. C1 below exists because of it, and Amendment 2 records the defect
as the architect's. The rest of the slice measured well: S2's derivation reading the `case` arm
while its fixture deliberately makes the comment table name `0.9.9`, S3's `?`-propagation and
`released` filter, S4's presence message, and `watch-runs` refusing to pass on an empty expected
set are all better than the handoff asked for. Your §2.2 judgment call — putting
`unpublished_released_count` inside `doc_currency.rs` — is **accepted as made**.

**Order: C2, C3, C1.** C2 and C3 are local; C1 adds an assertion whose failure mode you will want
a quiet tree to read.

## C1 — `REQUIRED_FILES`' membership, per Amendment 2 A2.2

**Your per-entry test stays.** It proves the predicate covers every entry it holds, which is worth
having. It does not hold the constant's *membership*, and no shaping of it can — see A2.1 for why
the `EXAMPLE_REGISTRY` precedent does not transfer, which was my error to make and not yours to
work around.

**Add:** every file in `.github/workflows/` must appear in `REQUIRED_FILES`. Read the directory,
compare against the constant, fail naming any workflow file that is not listed. That is the
precedent's real mechanism — a constant checked against the filesystem — and it is what would have
caught `no-std.yml` without anyone remembering to.

- Put it where the other release inputs are checked, so it fails as a release-input defect.
- **Direction: filesystem → constant only.** Do **not** assert the reverse for all entries; most
  tracked files are not release inputs, and a listed-but-absent workflow is already caught by
  `require_release_inputs` itself.
- **Extension:** `.yml` only, matching `watch_runs.rs`'s `read_workflow_sources`. If a `.yaml`
  file ever appears, that is a finding to report, not a case to silently skip — say which you did.
- **Do not** invent a filesystem rule for the non-workflow entries. A2.2 states plainly that their
  membership is held by nothing; that statement is the deliverable for them, not a rule.

**Mutation proofs (report individually):**

1. Remove `.github/workflows/no-std.yml` from `REQUIRED_FILES` → the new assertion fails, naming
   `no-std.yml`. **This is the proof the first implementation could not produce.**
2. Add a new `.github/workflows/scratch-c1-proof.yml` without listing it → the assertion fails,
   naming it. Delete the file afterwards and confirm the tree is clean.

## C2 — delete the `supply_chain.rs` occurrence-count assertion

**File:** `xtask/src/checks/release_gate.rs`. **Delete** the assertion you added:

```rust
assert_eq!(
    supply_chain_rs.matches(&format!("cargo-deny {pinned_version}")).count(),
    2,
    "supply_chain.rs's own test fixtures must carry the pinned version {pinned_version} exactly twice"
);
```

Your diagnosis in §2.1 was right — the old assertion's subject ceased to exist when S2 removed the
literal — but of the two moves available, repointing was the wrong one:

1. **It fails on correct code.** It pins how many times a version string appears in a source file.
   The next legitimately added `tool_gate` fixture naming the pinned version breaks
   `release-gate`.
2. **It protects nothing.** `tool_gate` is pure in `(probed, expected)`; its tests need not use the
   real pinned version at all, as your own `a_version_mismatch_fails_and_names_both_versions`
   correctly demonstrates with `0.9.0`.
3. **Its message outruns its predicate** — "must carry the pinned version exactly twice" reads as a
   property of the pin and is a fact about string frequency. That is this RFC's own defect,
   introduced by this RFC's implementation.

If the whole `supply_chain_rs` read becomes unused once the assertion goes, **remove the read too**
rather than leaving a bound variable — the owner's standing rule is to delete what is unused, never
to silence it.

**Keep** the two `development.md` assertions exactly as you rebased them. Prose a human reads must
name the true version, so those have a subject that still exists.

**Mutation proof:** none is required for a deletion. Instead, confirm by construction: add a third
`tool_gate` test fixture naming the pinned version, show `release-gate`'s test now passes where it
would previously have failed, then remove the fixture. That demonstrates the false-failure is gone.

## C3 — `watch-runs` must not let an older run supply the verdict

**File:** `xtask/src/checks/watch_runs.rs`.

`watch()` accumulates `seen.insert(run.workflow_name.clone(), run)` keyed by workflow name, so when
one workflow has several runs against the same commit the **last in `gh run list`'s output wins** —
and that output is newest-first, so **the oldest run survives**. `list_runs` fetches
`workflowName,status,conclusion` only, with no `databaseId` or `createdAt`, so the newest cannot be
identified from what you ask for.

The unsafe direction is reachable: a run that **succeeded and was later re-run to a failure** is
reported **PASS**. Ordinary re-runs of a flaky job create the multi-run case, and
`docs/src/development.md`'s own documented recovery (`gh workflow run ci --ref main`) is a second
run-creating path against the same commit.

**Required form — fail-closed, and it needs no new fields:** require that **every** run returned for
the commit is `completed` with conclusion `success`, and that every expected workflow has **at
least one** run. The verdict then does not depend on output ordering at all, and a
failed-then-re-run commit is a conservative FAIL.

If you would rather implement "newest wins", that is acceptable **only** with `databaseId` fetched
and the maximum kept, and the tie-break asserted by a test. The fail-closed form is simpler and is
what I recommend; **say which you chose and why.**

**Also required:** keep reporting per-workflow conclusions in the evidence lines, and make the
count line consistent with whichever rule you implement — if two runs of one workflow disagree, the
output must make that visible rather than printing one of them.

**Mutation proofs (report individually):**

1. A unit test with **two `RunStatus` values sharing one workflow name**, one `success` and one
   `failure`, both `completed` → the verdict is FAIL under either ordering of the input vector.
   **Assert it twice, with the vector reversed**, so ordering cannot be what makes it pass.
2. A unit test where one expected workflow has no run at all → still caught (your
   `incomplete_runs` already does this; extend it to the new accumulation).

## Verification

```sh
cargo fmt --all -- --check
cargo clippy --workspace --all-features --all-targets -- -D warnings
CARGO_BUILD_JOBS=8 RUST_TEST_THREADS=8 cargo test --workspace --all-features
CARGO_BUILD_JOBS=8 RUST_TEST_THREADS=8 cargo xtask check
```

Expect **exit 0** and **21 `PASS` lines**, asserted by `grep -c`, not eyeballed.

**On reporting the test count:** your report gave `cargo test --workspace --all-features` → "369
passed". That command yields **751** here, across 11 result lines (`107 + 22 + 23 + 146 + 84 +
369`); 369 is the `xtask` binary's line alone. Nothing was broken — every line was `ok` — but in a
slice about claims that outrun their predicate, please report the figure the named command actually
produces, or name the binary you are quoting.

## What must not be swept in

- The `IMPLEMENTED`/dispatch symmetry assertion — still out, still going to the owner separately.
- An independent literal list for the non-workflow `REQUIRED_FILES` entries. A2.2 deliberately
  states their membership is unheld instead.
- Anything in RFC 058.
- Moving RFC 059 to `rfcs/done/`, any tag, any push beyond your branch, publication.

## Report back with

1. Each mutation proof above, individually, with the message observed.
2. For C3, which form you implemented and why.
3. For C1, whether any non-`.yml` workflow file exists and what you did about it.
4. `cargo xtask check`'s exit status and `PASS` count, and the test figure with its scope named.
5. Anything here you believe is wrong. C1 exists because you pushed back on the last handoff; the
   same applies to this one.
