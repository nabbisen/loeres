# Implementation handoff 5 — assert that the reproducibility recipe names one toolchain

**Architect handoff, 2026-12-14.** One slice, two files plus tests. Governing records:
`rfcs/accepted/070-where-a-binary-digest-lives-and-what-asserts-it.md` **S1** (§3, §4 and §7.1 —
what this buys and what it does not) and its **§0.1 Amendment 1**, which widened the site set after
measurement and is the specification this handoff implements.

## 0. Why this slice exists

`.github/workflows/reproducibility.yml` names one `rustc` version at **eleven** sites and one build
image at three. Nothing relates the image digest to a version, so a bump to one site without the
others leaves a recipe that **looks pinned, passes, and is not** — in the container's case by
syncing a different toolchain from the network inside the container, and in the gnu and musl blocks'
case by silently changing what their recorded *failures* are claims about.

**This slice asserts agreement between tracked sites. It does not run a container and does not
verify the image's contents** (RFC 070 §7.1). Say it that way in any comment you write: the
guarantee is that no edit leaving the file internally inconsistent can pass, and nothing more.

## 1. Pre-measured facts, so you re-derive none of them

All measured 2026-12-14 at commit `e97bbb0` on `.github/workflows/reproducibility.yml`.

| fact | value |
| --- | --- |
| occurrences of the literal `1.100.1` | **11** |
| of those, inside the container block | 3 |
| of those, host-side | 8 |
| occurrences of `rust@sha256:6a8589f7477584a6dc4e8a573a3469fd8ce973e6c8124089da5bf37820d1c780` | 3 |
| distinct `sha256:` image pins in the file | 1 |
| tag-form references such as `rust:1.100.1-slim` | **0** |
| the version the pinned image reports | `rustc 1.100.1 (20ddd0171 2026-11-25)` |
| the gate that already reads `.github/workflows/` and runs in `check` | `workflow-files-required` |

The last two rows are the ones that decide placement, and §2 states the decision rather than leaving
it to you.

## 2. Where this goes, and the alternative that was rejected

**Put the constants and the check in `xtask/src/checks/doc_currency.rs`.** That gate's charter is
*"stable metadata, lifecycle/index facts"* asserted from tracked bytes, and it already owns two
assertions of exactly this shape — `check_sparse_index_url_documented` and
`check_identity_reader_commands_documented`, each comparing a tracked file's copy of a fact against
the `xtask` constant that holds it. This is that, with a workflow in place of a chapter.

**Rejected: a twenty-second gate.** One coupling assertion does not earn its own entry in
`release_gate.rs`'s list, its own name in the summary and its own line in every document that counts
the gates. P1 prefers extending the mechanism that exists.

**Rejected: `workflow-files-required`.** It asserts which workflow files exist, in both directions.
Content assertions do not belong under that name, and the name is load-bearing — it is what a reader
of the summary sees.

**Do not add a gate name to the summary.** The count stays 21.

## 3. The change

1. **Two constants**, near the top of the module with the other `const` declarations, each carrying
   a doc comment that names *how it was measured* and *what re-derives it*:
   - the recorded `rustc` version the pinned image reports — re-derived by dispatching the workflow
     and reading its `ctr-rustc` line, which already prints it;
   - the recorded image reference, the full `rust@sha256:…` form.
2. **One check function** that reads `.github/workflows/reproducibility.yml` and reports a finding
   for each of:
   - any occurrence of a `rustc`-version literal in the file that is not the recorded version;
   - any image reference that is not the recorded reference;
   - any tag-form image reference at all, which is the form that looks pinned and is not.
3. **Call it from `doc_currency::run`**, with the other document assertions.
4. **Fail closed** if the file cannot be read. A missing file must be a finding, not a silent pass —
   the file is dispatch-only and nobody would notice its absence.

## 4. Traps

1. **The version literal appears in a comment too.** Line 82's comment explains the
   `RUSTUP_TOOLCHAIN` trap and contains `1.100.1`. That occurrence is part of the eleven and must
   agree like any other; a check that skips comments would pass a file whose explanation contradicts
   its code.
2. **Do not match on `RUSTUP_TOOLCHAIN` alone.** That is the specification Amendment 1 replaced. It
   would leave ten sites unasserted.
3. **Count occurrences, not lines.** Line 92 carries the digest and the version in one line. A
   `grep -c` based implementation reports lines and will under-count; this project has paid for that
   exact mistake.
4. **A version literal is not a version-shaped substring.** `1.100.10` contains `1.100.1`. Decide
   what a literal is and prove the decision — a naive `contains` would accept a real drift.
5. **Do not touch the workflow.** No value in it changes in this slice. The diff must show zero
   deletions in `.github/workflows/reproducibility.yml`, and ideally the file untouched entirely.
6. **Do not add the file to `REQUIRED_FILES`.** `release_gate/package.rs:48-51` records deliberately
   that `reproducibility.yml` exists in `.github/workflows/` and is *not* a release input. A
   measurement is not a release input, and `workflow_files_are_required_inputs` is unconditional in
   the other direction.
7. **`rust-toolchain.toml` stays `channel = "stable"`.** RFC 069 §4 item 1 is answered precisely by
   *not* pinning the repository's toolchain. Changing it would reverse a decision this RFC records.

## 5. Proofs owed

Report these as asserted numbers, not prose. A clean result is not earned until the detector is
proved to fire.

1. **The check fires, three ways, each alone.** On a copy of the workflow with (a) one version
   literal changed, (b) one image reference changed, (c) the digest replaced by the tag
   `rust:1.100.1-slim` — one finding each, naming the site. Mutate a copy, never the tracked file,
   and assert the mutation applied before asserting the finding.
2. **The real file is clean**, and the number of sites examined is reported alongside, so a clean
   result is distinguishable from a scan that examined nothing. Expected: 11 version sites, 3 image
   sites.
3. **`cargo xtask check` real exit status**, the 21-line summary block, and `PASS`/`FAIL` counts by
   uppercase match.
4. **`cargo test --workspace --all-features`** passed and failed counts.
5. **`cargo fmt --check` and `cargo clippy` real exit statuses.**
6. **RFC 047 property F**: the count of changed files under `crates/` must be `0`.
7. **The cut condition**: the count of changed files under `crates/`, `docs/` and the root
   `README.md` must be `0`, so `0.30.3` stays a placeholder rather than becoming a candidate.

## 6. What is not in this slice

**No binary digest is recorded anywhere, and no block is added to `CHANGELOG.md`.** That is RFC 070
S2, which is **not authorized** and may not land before the first release that distributes a binary
(RFC 070 §3). If this slice makes S2 look like a small next step, it is not — it waits on the
channel decision, which is the owner's.

**No register row is added here.** RFC 070 §6 names an `event:` trigger owed for the recorded
version, and it becomes owed when the constant lands. Filing it is the architect's at review, not
yours, and the review of this slice is where it happens.
