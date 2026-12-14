# `0.31.0` — cut plan

**Status.** Architect plan, 2026-12-15. **Not authorized.** §8 carries the two decisions that are
the owner's: the cut and tag, and — separately — publication.

**Reviews that cleared the slice.** Architect review 180 (No-Go, two blocking findings in
user-facing text) and architect review 181 (Go). Registered in `rfcs/review-evidence-index.md` as
rows `180` and `181`.

## 0. How this plan differs from `0.30.2`'s, deliberately

§6 has been wrong in three of the last five cycles while §1 held every time, so every item below
is re-derived against this release's own tree. The five departures from the previous plan are
named here rather than discovered during execution.

1. **`crates/` changed, and that reverses the previous cycle's central fact.**
   `git diff --name-only 0.30.2..HEAD -- crates/` returns **six** files across **two** published
   crates: `loeres-cli`'s `contract.rs`, `lib.rs`, `solve.rs`, `solve/tests.rs` and
   `tests/exit_statuses.rs`, and `loeres`'s `access/matrix.rs`. `0.30.2`'s plan declined
   publication because that list was **empty**; it is not empty now, and §5 is therefore a live
   request rather than a paragraph explaining its absence.
2. **The coverage pin does not move.** RFC 071's `Governing scoping` field cites **no** phase
   numeral (RFC 071 §7.1), so `governing_scoping_phase_numerals` yields nothing for it and
   `governing_scoping_findings_examines_exactly_six_rfcs_on_the_real_tree_and_is_clean`
   (`xtask/src/checks/doc_currency.rs:5857`) keeps asserting `examined == 6` after the move. Every
   cut since `0.30.0` has had to rename and re-measure that pin. **This one must not touch it** —
   and step 1 proves that by running the test, not by citing this paragraph.

   **Corrected during execution, 2026-12-15.** This item said the pin not moving was *"designed
   rather than lucky."* As written it was neither: the field's own explanatory sentence contained
   both `rfcs/destination-sequence.md` and `Phase III`, `governing_scoping_field` reads every line
   up to the first blank one, and the pin's test **failed at `examined: 7`** immediately after the
   `git mv`. The field was shortened to the citation alone and the explanation moved into RFC 071
   §6.1, which now carries the measurement; the test then passed at six. **The sentence that saved
   the cut is the last one of this item** — the plan required the test to be run rather than cited,
   because §7.1 had named exactly this as the first thing that would fire. It fired.
3. **No version string moves in the cut commit.** The bump to `0.31.0` already rode with RFC 071 S1,
   which is what `docs/src/development.md:400-407` requires of the first slice that breaks a caller.
   `0.30.2`'s plan said the same thing for the opposite reason — there, nothing needed bumping.
4. **`rfcs/destination-sequence.md` is not touched**, for item 2's reason. No phase state changes,
   no `**RFCs.**` cell gains a numeral. RFC 071 repairs a `shipped` phase's contract; it does not
   advance a phase.
5. **If publication is authorized, §6 takes its full branch** — rows 1, 3, 4, 5, 6 **and 7**. The
   previous cycle wrote rows 1, 3, 5, 6 only. Rows 4 and 7 are the two that exist solely for a
   published release, and getting that branch wrong is what `0.27.0` did.

## 1. Measured facts — `9ac9e85`, 2026-12-15

1. Workspace version is already **`0.31.0`** (`Cargo.toml:36` plus six `[workspace.dependencies]`
   pins at `:45-50`), the three apex `This tree` fields and the four other `APEX_DOCS` documents
   all read `0.31.0`, and `CHANGELOG.md:14` reads `## [0.31.0] — unreleased`. **Measured: `0.30.3`
   appears 0 times in `Cargo.toml`, 0 times across the eight lockfiles, and 0 times in any apex
   `This tree` field.**
2. `cargo xtask check`: real exit **0**, 21 summary lines, 21 pass, 0 fail, exactly **two** baseline
   near-misses — `rfcs/handoffs/release-0.29.1/philosophy-test.md:134` and
   `rfcs/handoffs/release-0.29.1/scope-and-decision-points.md:306`. `doc-currency` prints
   *"docs/src/cli.md: 2 precondition-refusal detail string(s) agree with loeres_cli::contract
   verbatim"*.
3. `cargo test --workspace --all-features`: real exit **0**, **956** passed, 0 failed.
   `cargo fmt --all --check`, `cargo clippy --workspace --all-features --all-targets -- -D warnings`
   and `RUSTDOCFLAGS="-D warnings" cargo doc --workspace --all-features --no-deps`: each real
   exit **0**.
4. RFC folders: proposed **0**, accepted **4** (`047`, `069`, `070`, `071`), done **68**,
   archived **0**.
5. The apex `Implemented scope` line reads `RFCs 001-046, 048-068` in **seven** documents:
   `ROADMAP.md`, `docs/src/introduction.md`, `docs/src/specifications.md`,
   `docs/src/threat-model.md`, `docs/specs/loeres-external-design-v1.md`,
   `docs/specs/loeres-requirements-v1.md`, `docs/specs/loeres-roadmap-milestones-v1.md`.
   **Seven, not three** — `docs/src/development.md` said three until architect review 180 corrected
   it; the figure had been stale since RFC 048 on 2026-10-29.
6. After RFC 071 moves to `rfcs/done/`, `implemented_scope_at` derives
   **`RFCs 001-046, 048-068, 071`** — computed from the directory, not incremented: the set is
   `{1..46} ∪ {48..68} ∪ {71}`, and `render_scope` collapses runs of two or more and leaves an
   isolated number bare. RFCs 069 and 070 stay in `accepted/`; 070's S2 and S3 are unauthorized and
   069 has no implemented slice, so neither may be certified.
7. **`newest_published_version` reads `0.30.1`** and will keep reading it unless this release is
   published. `0.30.2` is `released … ; not published to crates.io`.
8. `loeres-cli`'s own dependencies are `loeres`, `loeres-cluster`, `loeres-backend-std` (plus
   `clap` and `toml`), each pinned at `0.31.0` by the workspace table. **Publication is not
   divisible**: a user installing `loeres-cli 0.31.0` needs `loeres`, `loeres-cluster` and
   `loeres-backend-std` at `0.31.0` on the registry, and `published-metadata` requires all six
   crates to carry the workspace version in the tree.
9. `release-gate --intended-tag 0.31.0` has **not** been run. There is no evidence directory for
   this version and no tag (`git tag -l 0.31.0` → empty).

## 2. What this release contains

**RFC 071's two slices, and nothing else that reaches a user.** The command-line door now
establishes both of RFC 047 §2.2's preconditions before it solves — `require_symmetric`, then
`require_positive_semidefinite`, in the order the latter's own contract forces — and refuses a file
outside the class with exit `3` and a detail naming what is wrong, rather than answering it. The
symmetry refusal names the first `(row, col)` whose entries disagree. A singular but positive
semidefinite `quadratic` is still accepted and solved. One published API-documentation figure is
corrected: `require_positive_semidefinite` is `O(n³)` time and `O(n²)` space, not `O(n²)`.

**RFC 047 gains Amendment 3**, binding every front door — this one and any later one — to the same
obligation, in S1's own commit.

**The defect this closes, measured before and after.** All four of RFC 071 §1's files returned
`status = 0 (solved)` at `2613723`; all four exit `3` at `9ac9e85`, through a release binary built
from the tree. One of them reported a coordinate's **maximum** as solved.

## 3. Before the cut: `CHANGELOG.md`'s entry

One edit:

- `## [0.31.0] — unreleased` → `## [0.31.0] — 2026-12-15 — A door that refuses what it cannot
  solve`.

The `**Release status:**` line **stays `unreleased`** through the cut commit and the tag.
`release-gate` requires the tagged revision to carry it, and it is the input every derived step in
§6 reads.

**The identity block is written only if publication is authorized**, and then only at §5 item 7 —
`doc-currency` requires a block of a released-**and**-published entry, and requires its absence
otherwise.

**The present-tense publication search, run** against the `0.31.0` entry for
`is not published|is published|not yet published|will be published|unpublished`: **0 matches**. No
step is owed. (This is the instruction `0.30.0` forwarded; it is re-run every cycle rather than
assumed discharged.)

## 4. The cut, in order

1. **The cut commit**, one commit, four parts — `cargo xtask check` sees them together and they are
   co-dependent:
   - **RFC 071 moves** `rfcs/accepted/071-a-door-that-refuses-what-it-cannot-solve.md` →
     `rfcs/done/`, its Status line becoming
     `**Status.** Implemented (v0.31.0). Amendment 1 was made while Accepted, under RFC 000's
     in-place-amendment rule.`
     **That form is measured, not composed**: **19** files under `rfcs/done/` carry a Status line
     ending in exactly that sentence (`grep -l` on the full anchored form; 21 carry *some*
     `Amendment 1 was made while Accepted` clause, the two extras being `025`'s, which appends a
     self-referential clause, and `024`'s mixed form). `rfcs/done/059-…:3` carries the plural.
     Amendment 1 was made on 2026-12-14 while the file was in `accepted/`, so `024`'s mixed form
     does not apply.
     `check_done_rfc_amendments_are_named_by_status` (`xtask/src/checks/check_rfcs.rs:187`) makes
     naming it mandatory under `done/`.
   - **`rfcs/README.md`'s row moves** out of the Accepted table — leaving `047`, `069` and `070`
     there — into the Done table after `068`, link rewritten to `done/071-…`, Status cell rewritten
     to match the file's, Notes carried forward with the amendment sentence.
   - **The apex `Implemented scope` becomes `RFCs 001-046, 048-068, 071`** in all seven documents of
     §1 item 5, byte-identical. Re-derive it from `rfcs/done/` after the move rather than trusting
     §1 item 6.
   - **`CHANGELOG.md`'s heading gains its date and title** (§3). The status line does not move.
   - **No coverage-pin edit** (§0 item 2), **no version strings** (§0 item 3), **no
     `destination-sequence.md` change** (§0 item 4), **no README dependency-minor edit** —
     `major_minor("0.31.0")` is `0.31` and `README.md` reads `"0.30"` at `:35`, `:36`, `:39`, `:40`,
     so that row is **live this cycle**, and it belongs to §6 row 2, not here. Each of these is a
     step a copied plan would have carried or dropped.

   Then **`cargo test -p xtask --bin xtask governing_scoping`** — the pin, proved rather than
   asserted — and `cargo xtask check`, **real exit status captured directly, never read off a
   pipe**, 21 summary lines and no more than §1 item 2's two near-misses.
2. **`cargo xtask release-gate --intended-tag 0.31.0`** on a clean tree. Record the evidence path.
   The gate cannot be re-run at a commit it has already gated — it fails closed with
   `cannot create fresh evidence directory …-v0.31.0: File exists`. If a run must be repeated, move
   the previous directory aside rather than deleting it.
3. **Push the cut commit and watch CI go green before the tag exists.** **Four** runs: `ci`, `msrv`,
   `no-std`, and `published-identity` — the cut commit touches `CHANGELOG.md`, which is that
   workflow's path filter. It compares `0.30.1`'s recorded digests, since
   `newest_published_version` still reads `0.30.1` at this point, and must pass.
4. **Tag**: annotated and PGP-signed, message
   `Loeres 0.31.0 — a door that refuses what it cannot solve` — **lowercase after the em dash**,
   the measured form of `0.29.0`, `0.29.1`, `0.30.0`, `0.30.1` and `0.30.2`
   (`git tag -l --format='%(contents:subject)'`), not the entry heading's case. Verify the signature
   and that the tag peels to the pushed cut commit.
5. **Compute the RFC 028 anchor three ways** — SHA-256 of the **uncompressed** tar. The compressed
   digest is **not** the anchor and must not be recorded as one. Cross-check with
   `git archive --format=tar 0.31.0 | sha256sum`, **no `--prefix`**, reading each command's own exit
   status rather than a pipe's. Ways 2 and 3 must agree before the value is used.
6. **Push the tag, then resolve runs by `headSha`, never by name.** The second workflow is named
   **`release page`, with a space**; a filter on `release-page` matches nothing and its silence
   reads as "nothing to wait for". `gh run list --commit <sha>` returns nothing for tag-triggered
   runs: use `gh run list --limit N` and filter `headSha` locally. **Six** runs in total at the cut
   commit — step 3's four plus `release` and `release page`.
7. **Verify the release page**: live, non-draft, non-prerelease, title exactly `0.31.0`, notes
   carrying the entry's heading and the anchor. `assets: 0` is this project's convention, not a
   defect. `gh release view --json assetCount` is **real exit 1** in this `gh`; the field is
   `assets`.

## 5. Publication — requested, separately authorized, and irreversible

`docs/src/development.md:238-242`: publication is authorized separately from distribution and is run
by the architect **and** the project owner. **This plan does not authorize it; §8 asks for it.**

**Why it is asked for this time.** RFC 047 property **A** is *"a stranger solves their own problem
without writing Rust and without cloning the repository."* Until `0.31.0` is on crates.io,
`cargo install loeres-cli` installs `0.30.1`, which answers an out-of-class problem and calls it
`solved`. The fix reaches no such stranger until it is published. That is the whole reason the
defect was ranked where it was.

If authorized, in this order:

1. **From the tag, in a detached worktree, never from `main`** — `Cargo.lock` is packaged, so a
   `main` that has moved past the tag ships different bytes under the version the tag names.
2. **Order, six crates, the sixth forced:** `loeres`, `loeres-backend-static`, `loeres-backend-std`,
   `loeres-device`, `loeres-cluster`, **`loeres-cli` last** — `PUBLISHED_CRATES`,
   `xtask/src/checks/published_metadata.rs:113-120`.
3. **`cargo publish --dry-run -p <crate>` before each real publish** — a dependent's dry-run *is*
   the propagation check for the one before it.
4. **Credentials are not this plan's business.** No step reads, inspects, writes or looks for a
   crates.io token. A credential failure is **reported, and stops**; it is not worked around.
5. **Irreversible.** A published version can be **yanked, never replaced**.
6. **Verify against `index.crates.io` per crate**, not against `cargo`'s own output.
7. **Record the twelve digests** from the published `.crate` files — six package digests against
   each crate's registry `cksum`, six content digests by RFC 066 §2.1's algorithm.
   `cargo xtask published-identity --check` must give real exit **0** against them before §6's
   commit.
8. **`cargo xtask published-identity --against-registry`, real exit `0`.** It needs the recorded
   block in place, so it runs after item 7's block is written and before the version bump.
   Six lines, *"registry cksum matches recorded package digest, yanked=false"*.
9. **RFC 067 §7 proof 7.** `cargo test` inside the extracted `.crate` of each carrying crate, with
   the **number of tests executed stated per crate and non-zero** — an exit status alone is not the
   proof, because review 165 measured `0 passed` at real exit `0`:
   - `cargo test -p loeres-cluster --test conformance_smoke` — expect **5**.
   - `cargo test -p loeres-device --features owned-arrays --test conformance_smoke` — expect **3**.
   Also measure the **no-feature** device command and record real exit `101` with the message
   naming the flag.
10. **Then the stranger path, and this release is the first where it is the point.**
    `cargo install loeres-cli` into an isolated root outside the workspace; `loeres --version`
    printing exactly `loeres 0.31.0`; the door chapter's §2 problem file solved and `diff`ed
    against §3's documented output block — **every line, or stop**. **And then the thing this
    release exists for**: run RFC 071 §1's four files through the *installed* binary and record
    each real exit status. Four `3`s, or the release did not do what its entry says.

## 6. The post-release commit — **derived**

### 6.0 The derivation, re-run rather than copied

**Method:** enumerate what actually reads publication state and let the step list fall out.
`newest_published_version` derives it from `CHANGELOG.md` alone, threaded to
`check_readme_requirements` (RFC 060 clause 1, reduced to `MAJOR.MINOR` inside) and
`check_release_table`. A third, separate dependency: `changelog_marks_released`, called on the apex
`last_reconciled`.

**What re-running changed, against `0.30.2`'s §6:**

- **Row 2 is alive this cycle.** `major_minor("0.31.0")` is `0.31`; `README.md` reads `"0.30"` at
  `:35`, `:36`, `:39`, `:40`. The previous two plans recorded this row as dead because the minor
  had not moved. It has. **Four lines a stranger reads first.**
- **Rows 4 and 7 are live if and only if publication is authorized.** They are the two rows that
  exist for a published release: the `What is on crates.io.` paragraph, and the
  `**Published artifact identity.**` block. If publication is declined, neither is written and the
  paragraph keeps naming `0.30.1`.
- **The new release-table row's `Carries RFCs` must read `001-046, 048-068, 071`**, re-derived from
  `rfcs/done/` at **69** files after the move — not copied from the row above.
  `release_table_lineage` only asserts the last row's maximum does not *exceed* the apex scope, so
  `048-068` would **pass the gate and be false**.
- **`rfcs/destination-sequence.md` is not touched**, here or in the cut commit.

### 6.1 The derived set

| # | Site | Driven by | `0.31.0` note |
|---|---|---|---|
| 1 | the `0.31.0` **status line** | the input every other row reads | `released (tagged <date>, distributed <date>); published to crates.io` — or `; not published to crates.io` |
| 2 | README's four dependency minors | consumer 1, clause 1 | **live** — `"0.30"` → `"0.31"` at `:35`, `:36`, `:39`, `:40` |
| 3 | the **release table**'s new `0.31.0` row | consumer 2, row-set symmetry + lineage | three cells: `0.31.0`, the **distributed** date, and `001-046, 048-068, 071` |
| 4 | the **`What is on crates.io.` paragraph** | consumer 2, clause 5 | written **only if published** |
| 5 | apex **`Last reconciled`** → `0.31.0`, **`This tree`** → `0.31.1`, all seven files | `changelog_marks_released` + RFC 024's strict `>` | `Implemented scope` already moved in the cut commit |
| 6 | `## [0.31.1] — unreleased` **with its `**Release status:** unreleased` line**; version + 6 pins + 8 lockfiles → `0.31.1` | `docs/src/development.md:428-436` | the next patch |
| 7 | the **`**Published artifact identity.**` block** | RFC 066 S1 | written **only if published**, from §5 item 7's twelve digests |

**The final `"; "`-separated clause is what `is_published` reads, never a substring** — because
`not published to crates.io` contains `published to crates.io`.

### 6.2 Fixed values, re-measured at execution rather than trusted here

- The release table's `Shipped` cell equals the **`distributed`** date from the status line, which
  `release_table_shipped_is_distributed` compares directly — not the tag date.
- `Carries RFCs`: re-derive from `rfcs/done/`, which will hold **69** files.
- **8** tracked lockfiles. The eight `cargo update` commands are listed verbatim at
  `docs/src/development.md:441-448`. **Run all eight literally, one per line.** They were once
  passed through an unquoted shell variable and seven silently did nothing: in zsh an unquoted
  `$var` is a single word, and the failure is invisible because the exit status is `0`.
- The lockfile diff must be **our own version strings only**: filter for any changed line that is
  not a version string and expect that filter to produce **nothing**.
- `cargo xtask check` real exit **0**, 21 summary lines, no third near-miss, after the commit.
- **Then push, and verify `published-identity` ran again and passed.** The post-release commit
  touches `CHANGELOG.md`. If this release is published, this is the **first** firing where
  `newest_published_version` reads `0.31.0`, so the comparison is against this release's own
  recorded digests rather than `0.30.1`'s — the one step whose meaning changes with §8's second
  decision. Resolve the run by `headSha`.

## 7. Risks

### 7.1 The pin is the first thing to fire if §0 item 2 is wrong

If `governing_scoping_findings` does examine RFC 071 after the move, the suite exits `101` inside
`release-gate`, mid-cut, as `0.30.0` discovered. That is why step 1 runs the test by name before
`check`, rather than relying on this plan's claim that the field was written to avoid it.

### 7.2 This release changes what a user's script sees

Exit `0` becomes exit `3` for a file the door accepted at `0.30.1`. That break is the release, not
a side effect of it, and it is why the version is a minor. A user who was relying on the old
behaviour has the library, where RFC 047 §2.2 puts the opt-in. **The entry says this where a reader
upgrading will meet it.**

### 7.3 Publishing moves four crates whose source did not change

`loeres-backend-static`, `loeres-backend-std`, `loeres-device` and `loeres-cluster` have **no**
source change against `0.30.2` (§0 item 1). Publishing them carries four versions no caller has a
reason to want — the P5 argument that declined publication last cycle. **It does not apply here**:
publication is not divisible (§1 item 8), and `loeres-cli 0.31.0` is the artifact the release
exists to deliver. The cost is four inert versions; the alternative is that the defect stays live
for every stranger who installs from crates.io.

### 7.4 Residuals shipping, disclosed and unfixed

Every one is a row of `rfcs/deferral-register.md` with a trigger and a closure check: D1-D3, D5-D15
and D16. **None is closed in passing by this release.** D16's own `release:` trigger fires in the
cycle *after* this one.

### 7.5 What this release does not reach

No `--json` or machine-readable output, no second front door, no binary, no digest block for a
binary, no channel. RFC 070 S2 and S3 stay unauthorized and are now gated on the channel decision
answered in the `0.31.0` scope: no prebuilt binaries until someone asks.

## 8. Decision points for the owner

**Two, and they are separate.**

1. **Cut and tag `0.31.0`.** *Cost of yes:* a tag and a release page, reversible only by deleting
   both, which this project has done once. *Cost of no:* the fix stays on `main`, and the entry
   stays `unreleased` with a date that will have to be rewritten. **Recommended: yes.** The slice
   is reviewed, accepted, and gate-clean, and the defect it closes is one a user meets by typing a
   command.
2. **Publish `0.31.0` to crates.io.** *Cost of yes:* **irreversible** — six versions enter the
   registry and can be yanked, never replaced — and four of the six carry no source change.
   *Cost of no:* `cargo install loeres-cli` keeps installing `0.30.1`, which answers an
   out-of-class problem and reports `status = 0 (solved)`; RFC 047 property **A** is about exactly
   that stranger, so the release would close the defect for nobody who has not cloned the
   repository. **Recommended: yes**, and §5 is written on the assumption that the answer may be no.

**Neither is assumed. Nothing in §4 or §5 runs before the answer.**

## 9. Executed — cut, tagged, distributed and published — 2026-12-15

**Authorized by the owner on 2026-12-15** ("Yes. Authorized." to §8 item 1, and "Yes. Proceed." to
§8 item 2, asked again at the publication boundary rather than inferred from the first answer).

### 9.1 What step 1 caught, which is the reason it is step 1

RFC 071 §6.1 claimed its `Governing scoping` field *"as written moves nothing"* — meaning this
plan's §0 item 2. **The `git mv` into `rfcs/done/` moved the pin from 6 to 7 and the test failed.**
The field contained both `rfcs/destination-sequence.md` and `Phase III`, inside the sentence
asserting it contained neither; `governing_scoping_field` joins every line up to the first blank
one, so rationale written inside a citation field is read as citation. The field was shortened to
the citation alone, the explanation moved to RFC 071 §6.1 with the measurement beside it, and the
test then passed at six. §0 item 2 carries the correction.

**`cargo xtask check` would not have caught this** — it does not run the suite. The next thing to
see it would have been `release-gate` at step 2, mid-cut, which is where `0.30.0` met the same
class of failure. The plan's own sentence *"step 1 proves that by running the test, not by citing
this paragraph"* is the whole reason it surfaced before anything was tagged.

### 9.2 The steps, with the numbers each produced

| step | result |
| --- | --- |
| 1, cut commit | **`c9cb630`**. `governing_scoping` 3 passed / 0 failed after the repair; `check` real exit **0**, 21 summary lines, 21 pass, 0 fail, exactly the two baseline near-misses |
| 2, release gate | `release-gate --intended-tag 0.31.0` real exit **0**, `PASS`. Evidence: `.git-exclude/release-evidence/c9cb630e7c72823a9e4e92252838a1c719efee60-v0.31.0` |
| 3, push and CI | **4** runs at `c9cb630`: `ci`, `msrv`, `no-std`, `published-identity` — all success |
| 4, tag | `0.31.0`, annotated, PGP-signed with key `25757DA6…9A34`. `git verify-tag` real exit **0**, *Good signature*. Peels to `c9cb630` |
| 5, anchor | `882e271c804b9bd9c4fd7cfa7f38508f4ddd96349e30bb7ac7565d1c68bcdaf9`, **three** ways agreeing: file-then-hash, piped archive, and `release-gate`'s own `EVIDENCE.md`. **556** non-directory entries (`TRACKED_CONTENT_MANIFEST.tsv` has 557 lines — its header is the difference, as `0.30.2` recorded) |
| 6, push tag | **6** runs total at `c9cb630`, resolved by `headSha`: step 3's four plus `release` and `release page`, all success |
| 7, release page | live, non-draft, non-prerelease, title exactly `0.31.0`, `assets: []`. Notes carry the entry heading **1** time and the anchor **1** time |

### 9.3 Publication — performed

Six crates in `PUBLISHED_CRATES` order, `loeres-cli` last, each from a **detached worktree at the
tag** and each preceded by its own dry run: **six dry runs real exit 0, six publishes real exit 0.**

Verified against `index.crates.io` rather than against cargo's output: all six versions present,
every registry `cksum` equal to the local `.crate`'s own SHA-256, `yanked=false` on all six.
`published-identity --against-registry` real exit **0**, six lines, run with the identity block in
the working tree and before the version bump.

**What was published, tested rather than assumed** (RFC 067 §7 proof 7, counts stated because an
exit status alone is not the proof):

- `cargo test -p loeres-cluster --test conformance_smoke` inside the extracted `.crate`:
  **5 passed, 0 failed**.
- `cargo test -p loeres-device --features owned-arrays --test conformance_smoke`:
  **3 passed, 0 failed**.
- the same without the feature: real exit **101**, message naming `owned-arrays`.
- **The stranger path:** `cargo install loeres-cli --version 0.31.0` into an isolated root outside
  the workspace, real exit **0**; `loeres --version` → `loeres 0.31.0`; the door chapter's problem
  file solved and `diff`ed against its documented output — **10 lines, `diff` real exit 0**.
- **The release's own point, through the installed binary:** RFC 071 §1's four files return
  **3, 3, 3, 3**, where `0.30.1` returned **0, 0, 0, 0**. The singular-but-PSD file still
  returns **0**.

### 9.4 The post-release commit — rows 1 through 7

**`d4997a7`**, the full branch, because this is the first published release since `0.30.1`. Row 2
was alive after two cycles dead (`README.md`'s four dependency minors `0.30` → `0.31`); rows 4 and
7 were written for the first time since `0.30.1`. `Carries RFCs` re-derived from `rfcs/done/` at
**69** files: `001-046, 048-068, 071`.

The eight `cargo update` commands were run **literally, one per line** — eight real exit 0. The
lockfile diff filtered for any changed line that is not one of our own version strings returns
**0**; **28** lines carry `version = "0.31.1"`.

`cargo xtask check` real exit **0**, 21 summary lines, no third near-miss. **4** CI runs at
`d4997a7`, all success — and that `published-identity` run is the first to compare **this**
release's own recorded digests against the registry rather than `0.30.1`'s.

### 9.5 Forwarded to the next cut plan

1. **The pin claim is a standing trap, not a one-off.** Any RFC whose `Governing scoping` field
   *explains* why it cites no phase will contain the tokens that make it cite one. Keep the field
   to the citation; put the reasoning in a numbered section. Step 1's "run the test, do not cite
   the paragraph" sentence stays.
2. **`docs/src/development.md`'s apex count was stale for seven weeks** and nobody met it, because
   the gate fails closed and every bump simply did seven. A procedure whose errors are absorbed by
   a gate is a procedure nobody reads — worth asking, next cycle, what else in that document is
   true only because something downstream is strict.
3. **Row 2 is alive whenever the minor moves.** Two consecutive plans recorded it dead and the
   third had to revive it. Derive it from `major_minor`, never from the previous plan.
