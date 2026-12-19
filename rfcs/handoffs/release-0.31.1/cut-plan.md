# Cut plan — `0.31.1`

**Architect, 2026-12-19.** Prepared at `8820076`, 21 commits past the `0.31.0` tag.

**What this release is.** RFC 072 — *a refusal that names what is wrong*. Every refusal the door
can reach from a problem file now names the condition rather than printing a class. Nothing else:
the three small slices of `rfcs/handoffs/post-0.31.0-scope/implementation-handoff.md` (A, B, C and
D) are authorized and unstarted, and are not in this release.

**Status of the work.** S1 accepted at architect review 183, S2 at review 185 after a No-Go at 184;
review 185's three pre-cut items landed in `8820076` and are **verified in §1 item 8** of this plan,
measured rather than read.

## 0. How this plan differs from `0.31.0`'s, deliberately

`§6` has been wrong in three of the last six cycles while `§1` held every time, so every item below
is re-derived against this tree. Eight departures, named here rather than discovered mid-cut.

1. **README's dependency minors are DEAD this cycle, and that reverses `0.31.0`'s central §6
   finding.** `major_minor("0.31.1")` is `0.31`; `README.md` already reads `"0.31"` at `:35`, `:36`,
   `:39` and `:40` — measured, not assumed. `0.31.0`'s plan had this row **live** and called out
   that the two plans before it had wrongly carried it as dead. **The reversal is the trap: a plan
   copied from `0.31.0`'s would edit four lines that are already correct.**
2. **RFC 072 carries four amendments, not one.** The measured Status form for a `done/` RFC whose
   amendments were all made while Accepted, at three or more, is the **range**:
   `Amendments 1-4 were made while Accepted, under RFC 000's in-place-amendment rule.` — the exact
   sentence already carried by a `v0.24.0` RFC, with `1-3` and `1-6` precedents beside it. **Not**
   "Amendments 1, 2, 3 and 4". `0.31.0`'s cut wrote the singular form; this one cannot.
3. **The apex scope collapses to a range.** `RFCs 001-046, 048-068, 071` becomes
   **`RFCs 001-046, 048-068, 071-072`**, because `docs/src/development.md:166-168` renders the set
   canonically and *"a run of two or more consecutive numbers collapses to `NNN-NNN`."* A plan that
   appended `, 072` would be wrong in all seven apex documents at once.
4. **No version string moves in the cut commit.** `0.31.1` is already on `main` — mechanism (c), a
   patch that fixes and documents rather than adding or breaking a caller
   (`docs/src/development.md:400-407`). Same conclusion as `0.31.0`'s item 3, different reason.
5. **The coverage pin must not move, and this cycle that is designed rather than lucky — which is
   exactly the sentence `0.31.0`'s plan had to retract.** RFC 072 §6.1 declines to cite
   `rfcs/destination-sequence.md` or a phase numeral, *and* keeps the explanation out of the
   `Governing scoping` field, because `governing_scoping_field` reads every line to the first blank
   one and that is what broke the pin mid-cut last time. Measured now: the field (`:21-25`) names
   properties **A** and **B** and contains neither `destination-sequence` nor `Phase`.
   **Step 1 proves this by running the test after the move, not by citing this paragraph.** The
   same sentence saved the last cut.
6. **`rfcs/destination-sequence.md` is not touched**, for item 5's reason. No phase state changes.
7. **`ROADMAP.md`'s status rides in this cut (H1).** New this cycle: the owner authorized the split
   on 2026-12-19 (`rfcs/handoffs/post-0.31.0-scope/scope-and-decision-points.md` §8.2), which puts
   the status housekeeping in the cut commit and leaves the `CHANGELOG` restructure and the
   documentation audit to the next cycle. **No previous plan has this step.**
8. **One correction travels with the cut.** `CHANGELOG.md`'s `0.31.1` entry says *"All nine printed
   … with nothing after it on `0.31.0`."* Three file shapes were measured, not nine sites; each of
   the nine **would have** printed it, since `0.31.0` had no arm for the code at all. One word, and
   it is the last unmeasured claim in the entry.

## 1. Measured facts — `8820076`, 2026-12-19

1. **Working tree clean**, 21 commits past `0.31.0`, none pushed.
2. **`cargo xtask check`**: real exit **0**, `[check] PASS`, **21** summary lines, the same **2**
   `review-evidence` near-misses (`rfcs/handoffs/release-0.29.1/philosophy-test.md:134` and
   `scope-and-decision-points.md:306`), **0** `DEFERRAL` findings.
3. **`cargo test --workspace --all-features`**: **1020 passed, 0 failed**.
4. **`fmt --check`**, **`clippy --workspace --all-features --all-targets -- -D warnings`**,
   **`RUSTDOCFLAGS="-D warnings" cargo doc --workspace --all-features --no-deps`**: real exit **0**
   each.
5. **The seven apex documents** are `APEX_DOCS` (`xtask/src/checks/doc_currency.rs:37-45`):
   `docs/specs/loeres-requirements-v1.md`, `docs/specs/loeres-external-design-v1.md`,
   `docs/specs/loeres-roadmap-milestones-v1.md`, `ROADMAP.md`, `docs/src/introduction.md`,
   `docs/src/specifications.md`, `docs/src/threat-model.md`.
6. **`rfcs/done/` holds 69 files**; after RFC 072 moves, **70**.
7. **Apex block now**: `This tree: 0.31.1`, `Last reconciled repository release: 0.31.0`,
   `Implemented scope: RFCs 001-046, 048-068, 071`.
8. **Review 185's three items, verified here rather than in a fourth round:**

| item | measurement | result |
| --- | --- | --- |
| the magnitude formatter, at its own edge | `step_scale` `2.0` / `1e6` / `1.1e6` / `1e-4` / `9e-5` / `1e-300`, each against a `quadratic` chosen so the divergent clause fires | `2`, `1000000`, **`1.1e6`**, `0.0001`, **`9e-5`**, `1e-300` — `{}` inside `1e-4 ..= 1e6` inclusive, `{:e}` outside, **both edges and both directions** |
| the `2e0` regression | the same `step_scale = 2.0` file that produced it | prints `2` |
| the subnormal that started it | `quadratic = [1e-310]`, no `step_scale` | `the curvature bound is 1e-310` |
| §6's bullet | read in place, `docs/src/cli.md:269-272` | *"Every refusal this door can reach from a problem file names what is wrong, not just the class it belongs to."* No count, no review history, and it covers `unsupported_problem_structure` too |
| the `CHANGELOG`'s "shipped" framing | the diff | gone; the entry now states the fifth class as behaviour |
| no status moved | the eleven §1.1 files, the eight regression files, the three `numerical_domain` shapes | `3`×11; `3, 3, 3, 0, 3, 4, 4, 3`; `4, 4, 4` |
| the gate | `cargo xtask check`'s own lines | **18** detail strings, **5** ranges |
| **the parent claim** | `git log --oneline -1 HEAD^` | **`4d5ed7e`**, not the `aa467e6` the submission named. Fourth round running; harmless here, since the commits between touched only `rfcs/`, but it is a habit and not an accident |

9. **Publication is a live request.** `git diff --name-only 0.31.0..HEAD -- crates/` returns **8**
   files, all under `crates/loeres-cli/`. `0.31.0`'s plan had to explain why the list being empty
   declined publication two cycles earlier; it is not empty.
10. **Six review documents** registered this cycle (`180`-`185`); the index holds **198** and
    resolves **149** citations.
11. **D12**: `awk '!/^\|/ && length($0)>100' CHANGELOG.md | wc -l` → **19**, the pinned count.
12. **The tag message form**, measured with
    `git tag -l --sort=-v:refname --format='%(refname:short) | %(contents:subject)'`:
    `Loeres 0.31.0 — a door that refuses what it cannot solve`, and the same shape for `0.30.2`,
    `0.30.1`, `0.30.0`, `0.29.1`, `0.29.0` — **lowercase after the em dash**, unlike the entry
    heading.

## 2. What this release contains

RFC 072, both slices, and nothing else.

- **S1** — all eight `invalid_input` conditions, the `diagnose` seam, the chapter's ranges for five
  `[config]` keys, and `ALL_ZERO_OBJECTIVE_DETAIL` brought under the gate.
- **S2** — `non_finite_input`, `invalid_dimension`, `overflow` and, after review 184,
  **`numerical_domain`**: five codes, eighteen detail strings, every one asserted against the book.
- Of these, the one a stranger meets first is §1.2's: a file whose every value is finite was told
  *"an unrepresentable precision"* with nothing more. It now names the derivation that overflowed.

## 3. Before the cut: `CHANGELOG.md`'s entry

The entry is written; the cut gives it its date and title and moves its status line.

- Heading becomes `## [0.31.1] — <cut date> — A refusal that names what is wrong` — **sentence
  case with a leading capital**, matching `0.31.0`'s heading, which is *not* the tag's case.
- `**Release status:**` moves from `unreleased` to §6 row 1's form, **in the post-release commit,
  not here**.
- §0 item 8's one-word correction lands in this commit.
- **D12 stays 19.** Any line added must be ≤ 100 characters.

## 4. The cut, in order

1. **The cut commit** — one commit, six parts, because `cargo xtask check` sees them together:
   - **RFC 072 moves** `rfcs/accepted/072-…` → `rfcs/done/` by `git mv`, Status line becoming
     `**Status.** Implemented (v0.31.1). Amendments 1-4 were made while Accepted, under RFC 000's
     in-place-amendment rule.` (§0 item 2 — the measured range form).
   - **`rfcs/README.md`'s row moves** out of Accepted into Done after `071`, link rewritten to
     `done/072-…`, Status cell matching the file's, Notes carrying the four amendments forward.
   - **The apex `Implemented scope` becomes `RFCs 001-046, 048-068, 071-072`** in all **seven**
     documents of §1 item 5, byte-identical, **re-derived from `rfcs/done/` after the move** at 70
     files (§0 item 3).
   - **`CHANGELOG.md`'s heading gains its date and title** (§3). The status line does not move.
   - **§0 item 8's correction.**
   - **`ROADMAP.md`'s status (H1)**: `Current status` names `0.31.1` and what it carried; the
     `Phases` table is **checked against the tree rather than assumed**; `History` gains the
     release's line. Not the deeper reorganisation — that is the next cycle's.
   - **Not touched:** the coverage pin (§0 item 5), any version string (§0 item 4),
     `destination-sequence.md` (§0 item 6), README's four dependency minors (§0 item 1).

   Then **`cargo test -p xtask --bin xtask governing_scoping`** — the pin, **proved by running it
   after the move**, not cited — and `cargo xtask check` with its **real exit status captured
   directly, never off a pipe**, 21 summary lines, and no third near-miss.
2. **`cargo xtask release-gate --intended-tag 0.31.1`** on a clean tree; record the evidence path.
   The gate fails closed if re-run at a commit it has already gated
   (`cannot create fresh evidence directory …-v0.31.1: File exists`). To repeat it, **move the
   previous directory aside rather than deleting it.**
3. **Push the cut commit and watch CI green before the tag exists.** Expect **four** runs: `ci`,
   `msrv`, `no-std`, `published-identity` — the commit touches `CHANGELOG.md`, that workflow's
   path filter. At this point `newest_published_version` still reads `0.31.0`, so the comparison is
   against `0.31.0`'s recorded digests.
4. **Tag**: annotated and PGP-signed, message
   `Loeres 0.31.1 — a refusal that names what is wrong` (§1 item 12 — lowercase after the em dash).
   Verify the signature and that the tag peels to the pushed cut commit.
5. **Compute the RFC 028 anchor three ways** — SHA-256 of the **uncompressed** tar; the compressed
   digest is not the anchor. Cross-check with `git archive --format=tar 0.31.1 | sha256sum`, **no
   `--prefix`**, reading each command's own exit status rather than a pipe's. Ways 2 and 3 must
   agree before the value is used.
6. **Push the tag, then resolve runs by `headSha`, never by name.** The second workflow is
   **`release page`, with a space**; a filter on `release-page` matches nothing and reads as
   "nothing to wait for". `gh run list --commit <sha>` returns nothing for tag-triggered runs: use
   `gh run list --limit N` and filter `headSha` locally. **Six** runs in total at the cut commit.
7. **Verify the release page**: live, non-draft, non-prerelease, title exactly `0.31.1`, notes
   carrying the heading and the anchor. `assets: 0` is this project's convention;
   `gh release view --json assetCount` is real exit **1** in this `gh` — the field is `assets`.

## 5. Publication — requested, separately authorized, irreversible

`docs/src/development.md:238-242`: publication is authorized separately from distribution and is
run by the architect **and** the project owner. **This plan does not authorize it; §8 asks.**

**Why it is asked for.** RFC 047 property **A** is *"a stranger solves their own problem without
writing Rust and without cloning the repository."* Until `0.31.1` is on crates.io,
`cargo install loeres-cli` gives `0.31.0`, whose door refuses a bad file by printing a class and
nothing else — and, for a wholly finite file, tells the stranger their input is not finite. **The
release's entire content is that message. Unpublished, it reaches nobody.**

If authorized, in this order:

1. **From the tag, in a detached worktree, never from `main`** — `Cargo.lock` is packaged in all
   six crates, so a `main` past the tag ships different bytes under the version the tag names.
2. **Order, six crates, `loeres-cli` last**: `loeres`, `loeres-backend-static`,
   `loeres-backend-std`, `loeres-device`, `loeres-cluster`, `loeres-cli` — `PUBLISHED_CRATES`,
   `xtask/src/checks/published_metadata.rs:113-120`. **All six, although only `loeres-cli` changed**
   (§1 item 9): the set is the published set, not the changed set.
3. **`cargo publish --dry-run -p <crate>` before each real publish** — a dependent's dry run *is*
   the propagation check for the one before it.
4. **Credentials are not this plan's business.** No step reads, inspects, writes or looks for a
   crates.io token. A credential failure is **reported, and stops.**
5. **Irreversible.** A published version can be **yanked, never replaced.**
6. **Verify against `index.crates.io` per crate**, not against `cargo`'s own output.
7. **Record the twelve digests** — six package digests against each crate's registry `cksum`, six
   content digests by RFC 066 §2.1's algorithm. `cargo xtask published-identity --check` real exit
   **0** before §6's commit.
8. **`cargo xtask published-identity --against-registry`**, real exit **0**, six lines reading
   *"registry cksum matches recorded package digest, yanked=false"*. It needs item 7's block in
   place, so it runs after that and before the version bump.
9. **RFC 067 §7 proof 7** — `cargo test` inside each carrying crate's extracted `.crate`, with the
   **number of tests stated per crate and non-zero**, because review 165 measured `0 passed` at real
   exit `0`: `cargo test -p loeres-cluster --test conformance_smoke` expect **5**;
   `cargo test -p loeres-device --features owned-arrays --test conformance_smoke` expect **3**; and
   the no-feature device command recorded at real exit **101** with the message naming the flag.
10. **Then the stranger path, which is this release's whole point.** `cargo install loeres-cli`
    into an isolated root outside the workspace; `loeres --version` printing exactly
    `loeres 0.31.1`; the door chapter's §2 file solved and `diff`ed against §3's documented output
    — **every line, or stop**. **Then the eighteen detail strings through the installed binary**:
    RFC 072 §1.1's eleven files, §1.3's files for all five codes, and the three `numerical_domain`
    shapes, each with its real exit status. **Eleven `3`s, the recorded `4`s, and no bare code —
    or the release did not do what its entry says.**

## 6. The post-release commit — **derived**

### 6.0 The derivation, re-run rather than copied

**Method:** enumerate what reads publication state and let the steps fall out.
`newest_published_version` derives it from `CHANGELOG.md` alone, threaded to
`check_readme_requirements` (RFC 060 clause 1, reduced to `MAJOR.MINOR` inside) and
`check_release_table`; `changelog_marks_released` is a third, separate dependency, called on the
apex `last_reconciled`.

**What re-running changed against `0.31.0`'s §6:**

- **Row 2 is dead** (§0 item 1). `0.31.0`'s was live. Nothing in `README.md` is edited.
- **Rows 4 and 7 are live if and only if publication is authorized**, and are the two rows that
  exist only for a published release.
- **The new release-table row's `Carries RFCs` must read `001-046, 048-068, 071-072`**, re-derived
  from `rfcs/done/` at **70** files after the move — not copied from the row above.
  `release_table_lineage` only asserts the last row's maximum does not *exceed* the apex scope, so
  `001-046, 048-068, 071` would **pass the gate and be false**.
- **`destination-sequence.md` is not touched**, here or in the cut commit.

### 6.1 The derived set

| # | Site | Driven by | `0.31.1` note |
|---|---|---|---|
| 1 | the `0.31.1` **status line** | the input every other row reads | `released (tagged <date>, distributed <date>); published to crates.io` — or `; not published to crates.io` |
| 2 | README's four dependency minors | consumer 1, clause 1 | **dead** — `major_minor("0.31.1")` is `0.31` and `README.md` already reads `"0.31"` |
| 3 | the **release table**'s new `0.31.1` row | consumer 2, row-set symmetry + lineage | three cells: `0.31.1`, the **distributed** date, and `001-046, 048-068, 071-072` |
| 4 | the **`What is on crates.io.` paragraph** | consumer 2, clause 5 | written **only if published** |
| 5 | apex **`Last reconciled`** → `0.31.1`, **`This tree`** → `0.31.2`, all seven files | `changelog_marks_released` + RFC 024's strict `>` | `Implemented scope` already moved in the cut commit |
| 6 | `## [0.31.2] — unreleased` **with its `**Release status:** unreleased` line**; version + 6 pins + 8 lockfiles → `0.31.2` | `docs/src/development.md:428-436` | the next patch |
| 7 | the **`**Published artifact identity.**` block** | RFC 066 S1 | written **only if published**, from §5 item 7's twelve digests |

**The final `"; "`-separated clause is what `is_published` reads, never a substring** — because
`not published to crates.io` contains `published to crates.io`.

### 6.2 Fixed values, re-measured at execution rather than trusted here

- The release table's `Shipped` cell equals the **`distributed`** date from the status line, which
  `release_table_shipped_is_distributed` compares directly — not the tag date.
- `Carries RFCs`: re-derive from `rfcs/done/`, which will hold **70** files.
- **8** tracked lockfiles; the eight `cargo update` commands are listed verbatim at
  `docs/src/development.md:441-448`. **Run all eight literally, one per line.** They were once
  passed through an unquoted shell variable and seven silently did nothing: in zsh an unquoted
  `$var` is a single word, and the failure is invisible because the exit status is `0`.
- The lockfile diff must be **our own version strings only**: filter for any changed line that is
  not a version string and expect that filter to produce **nothing**.
- `cargo xtask check` real exit **0**, 21 summary lines, no third near-miss, after the commit.
- **Then push, and verify `published-identity` ran again and passed.** If this release is
  published, that firing is the **first** where `newest_published_version` reads `0.31.1`, so the
  comparison is against this release's own digests rather than `0.31.0`'s. Resolve by `headSha`.

## 7. Risks

1. **The README reversal (§0 item 1).** The single likeliest error in this cut is editing four
   correct lines because the previous plan said to. Mitigation: §6.1 row 2 states the measurement,
   and `check_readme_requirements` would fail on a `"0.31"` → `"0.32"` edit — but a `"0.31"` left
   as `"0.31"` is invisible, which is why it is named here first.
2. **The amendment range form (§0 item 2).** `check_done_rfc_amendments_are_named_by_status`
   (`xtask/src/checks/check_rfcs.rs:187-204`) fires if the Status line does not account for all
   four headings. It fires on **absence**, not on wording, so a form inconsistent with the other 69
   would pass. The range form is measured, not chosen.
3. **The apex range collapse (§0 item 3).** Seven files must agree byte for byte; `doc-currency`
   asserts the set, so a non-canonical rendering fails — loudly, which is the good case.
4. **The coverage pin (§0 item 5).** It broke mid-cut last time. Step 1 runs the test.
5. **Publication is irreversible.** Yank, never replace. §5 item 4 governs credentials: report and
   stop.
6. **`0.31.1` is a patch with a user-visible behaviour change** — eighteen new sentences on stderr.
   A script matching the old bare lines by exact string breaks. The entry says so; `0.31.0`'s own
   entry set that precedent for the first eight, and no exit status moves in either.

## 8. Decision points for the owner

1. **Authorize the cut and the tag** — §4, through the release page. Reversible up to the tag;
   after it, a tag is deletable but a release page and a pushed tag are public history.
2. **Authorize publication** — §5, separately, and **irreversible**. The architect's recommendation
   is **yes**: the release's whole content is a message a stranger reads, and unpublished it reaches
   nobody. Declining is coherent — it would mean `0.31.1` is distributed but `cargo install` keeps
   serving `0.31.0` — and then §6 rows 4 and 7 are not written and the status line reads
   `; not published to crates.io`.

Nothing in §4, §5 or §6 is executed before both answers.

## 9. Executed — cut, tagged, distributed and published — 2026-12-19

Authorized by the owner on 2026-12-19 ("Yes. Authorized.") for both §8 decisions.

**The cut commit** is `0520896`. RFC 072 moved to `rfcs/done/` with the measured range Status form;
the apex scope was **re-derived from the tree after the move** at 70 files and came out
`RFCs 001-046, 048-068, 071-072`, exactly as §0 item 3 predicted; `ROADMAP.md`'s status rode with
it (H1); and the entry's one unmeasured claim was corrected. **The coverage pin held at six, proved
by running `cargo test -p xtask --bin xtask governing_scoping` after the move** — real exit `0`,
three passed. `cargo xtask check` real exit `0`, 21 summary lines, the same two near-misses.
`release-gate --intended-tag 0.31.1` real exit `0`, evidence at
`.git-exclude/release-evidence/0520896ecf81ffa84805a967ca4858003b6386b9-v0.31.1`.

**§0 item 1 held.** README's four dependency minors were not touched. The named risk did not fire
because it was named.

**CI before the tag**: `ci`, `msrv`, `no-std`, `published-identity` — four runs, all success.
**Tag**: `0.31.1`, annotated and PGP-signed, `Loeres 0.31.1 — a refusal that names what is wrong`;
`git tag -v` real exit `0`, good signature, peeling to the pushed cut commit.
**Anchor**: `59c4db164d7cbae3b1689e4cad9b6a30637501fa499288071695adae22493b0c`, three ways,
agreeing — and see §9.1.
**After the tag**: six runs at the cut commit, `release` and `release page` included, all success.
**Release page**: live, non-draft, non-prerelease, title `0.31.1`, notes carrying the heading and
the anchor, `assets: 0`.

**Publication.** Six crates in `PUBLISHED_CRATES` order with `loeres-cli` last, each dry-run first,
each real exit `0`, from a detached worktree at the tag. All six present on `index.crates.io`,
`yanked=false`. Twelve digests recorded, `--check` real exit `0`, `--against-registry` real exit `0`
with six matching lines. RFC 067 §7 proof 7 by count: cluster **5**, device **3**, no-feature
device real exit **101** naming the flag. **The stranger path**: `loeres 0.31.1` from an isolated
install root; the chapter's §2 file `diff`ed against §3's block, **real exit `0` on all ten lines**;
and through that installed binary, eleven `§1.1` files at `3`, the five codes at `4 4 3 4 4 4`, the
three `numerical_domain` shapes at `4`, and **zero bare codes across all 35 corpus files**.

**The post-release commit** is `d91d425`: all seven rows, row 2 dead for §0 item 1's reason, the
release table's new row re-derived at 70 files, `0.31.2` across the workspace and six pins, eight
lockfiles with all eight commands run literally and a non-version-line filter returning **zero**.
`cargo xtask check` real exit `0`; pushed; `published-identity` green on its **first** firing where
`newest_published_version` reads `0.31.1`.

### 9.2 Retraction — 2026-12-19, §9.1's central claim was wrong

**§9.1 below is retracted in its conclusion and kept for the record.** Its *measurements* hold; its
*interpretation* does not. The error was mine and it is the one this project has paid for most
often: **I stated what a reference instructs without reading which artifact it names.**

**What §9.1 claimed.** That RFC 028's consumer instruction is falsified, because the only archive a
consumer can download is GitHub's prefixed source tarball while the recorded anchor is the
no-prefix form.

**What the tree says.** Read at `a6fb271`:

- `xtask/src/checks/release_gate/package.rs:180-189` runs
  `git archive --format=tar.gz --output=…/loeres-v<version>.tar.gz <revision>` — **no `--prefix`**
  — and `:197` takes the uncompressed digest of that exact file. The anchor is the no-prefix form
  of the archive the gate itself produced.
- The release notes the gate writes (`:661-672`) give the reproduction command
  `git archive --format=tar <version> | sha256sum`, which is also no-prefix, **and state in bold
  that "GitHub's own 'Source code (zip)' and 'Source code (tar.gz)' downloads on this page are not
  that identity."**
- `docs/src/verification.md:229` names **`loeres-vX.Y.Z.tar.gz`** — the gate's own artifact, not
  GitHub's, which is served from `…/tarball/<tag>` under a different name entirely.

**So the chain is internally consistent and the anchor is reproducible by the published command.**
The two digests §9.1 measured are both real; what was false was the claim that the project tells
anyone to compare them. **It tells readers the opposite, in bold, on every release page.**

**What is actually wrong, and it is much smaller.** `docs/src/verification.md:229` says *"To verify
a download or a rebuild…"*. **The rebuild half is sound.** The download half names a file that is
distributed nowhere: `loeres-v<version>.tar.gz` is built into the untracked evidence bundle, and
every release carries **`assets: 0`** (measured for `0.31.1`). A reader following that sentence
looks for a file that does not exist.

**Consequence for the scope.** C2 in `rfcs/handoffs/post-0.31.1-scope/scope-and-decision-points.md`
is restated there under §3.2a. Its property-**C** mapping was also wrong: the anchor does cover what
a reader can reproduce, so nothing about *"covers what users receive, not only what this project
archives"* was being violated.

### 9.1 One finding, measured during §4 step 5 and not caused by this cut

**The recorded RFC 028 anchor does not match the archive a consumer can download.** Measured
2026-12-19:

| value | digest |
|---|---|
| `git archive --format=tar 0.31.1`, no prefix — **what is recorded** | `59c4db164d7cbae3b1689e4cad9b6a30637501fa499288071695adae22493b0c` |
| `git archive --format=tar --prefix=loeres-0.31.1/ 0.31.1` | `32dd95595ac8038c58bbe339f76fc8b7baddb0157b3c879df62bbe493c0b58dd` |
| GitHub's release tarball, `gzip -dc \| sha256sum` | `32dd95595ac8038c58bbe339f76fc8b7baddb0157b3c879df62bbe493c0b58dd` |

RFC 028 §64 tells a consumer to *"download, `gzip -dc | sha256sum`, compare against the
uncompressed digest."* **That comparison fails**, because the release page carries no asset of this
project's own (`assets: 0`) and GitHub's generated source archive is the prefixed form.

**How far it goes, measured rather than assumed:** `0.30.2` and `0.31.0` both recorded the
no-prefix form too, so this is **pre-existing and not introduced by this cut**; `0.21.0`'s recorded
value matches neither form against today's tree, which is a separate question and is not this
record's business.

**Blast radius, including what it does not reach.** It does **not** touch the published crates:
their twelve digests are recorded, recomputed and compared against the registry, and all six
matched. It does **not** make any release wrong, and nothing needs yanking. What it reaches is
exactly the reader RFC 028 was written for — someone verifying the source archive with nothing but
a download — and `0.30.2`'s own release theme was *"what you can verify with nothing but a
download."* Under Consequence 1 that is a defect a stranger meets by following the book, which
outranks everything else now open.

**Carried, with its condition**, to
`rfcs/handoffs/post-0.31.0-scope/scope-and-decision-points.md` §8.2 as **H4**. It is a defect
rather than a deferral: the repair is to record the digest of the archive a consumer can actually
fetch, or to say which archive the recorded digest is of — one of the two, decided when the next
cycle is scoped, and not by leaving the sentence as it stands.
