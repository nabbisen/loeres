# `0.30.2` — cut plan

**Status.** Architect plan, 2026-12-12. **Authorized by the owner on 2026-12-12** ("Yes.
Authorized." — to cut and tag).

**Reviews that cleared it.** Architect review 170 (No-Go, five findings) and architect review 171
(Go, with N3 withdrawn). Both registered in `rfcs/review-evidence-index.md` as rows `170` and
`171`.

## 0. How this plan differs from `0.30.1`'s, deliberately

§6 has been wrong in two consecutive cycles — `0.26.0` cost a tag, `0.27.0` omitted six steps and
would have shipped an empty release page — while §1 held both times. So every item below was
re-derived against this release's own tree, and the four places this plan departs from `0.30.1`'s
are named here rather than discovered during execution.

1. **This release is not published to crates.io, and that is derived, not a scheduling choice.**
   `git diff --name-only 34675d1..30e2c9d -- crates/` is **empty**: not one file in any publishable
   crate changed. The six packages would differ from `0.30.1`'s only in version metadata, so a
   publication would ask every user to move for nothing — **P5**. Seven of this project's
   twenty-six released entries are `released (tagged …); not published to crates.io`, so the state
   is well-precedented and the gates support it. **This also means §6 takes its second branch**:
   rows 1, 3, 5, 6 only; rows 4 and 7 are not written.
2. **The expected CI set at the cut commit is four runs, not three.** `0.30.1`'s plan said three
   because `published-identity.yml` did not exist. It does now, and it fires on `push` to `main`
   touching `CHANGELOG.md` — which the cut commit does. A plan copied from last cycle would wait
   for the wrong set and read a missing fourth run as nothing to wait for.
3. **`published-identity --check` is not run at all.** Its whole purpose is to reproduce digests
   before publishing, and nothing is published. `--against-registry` *is* run, as a check that the
   registry still matches `0.30.1`'s record, not as a step this release owes.
4. **The release gate cannot be re-run at a commit it has already gated.** Measured at review 171:
   real exit `1`, `cannot create fresh evidence directory …-v0.30.2: File exists`. That is correct
   fail-closed behaviour. The cut commit is new, so no collision is expected — but if a run must be
   repeated, move the previous evidence directory aside rather than deleting it.

## 1. Measured facts — `a07b3d1`, 2026-12-12

1. Workspace version is already **`0.30.2`** (`Cargo.toml:36` plus six pins at `:45-50`). By
   `docs/src/development.md:371-377` a release that fixes a defect, or only measures or documents,
   ships the patch already on `main`. **No version string moves in the cut commit.**
2. `cargo xtask check`: real exit **`0`**, 21 summary lines, 21 PASS, 0 FAIL, two baseline
   near-misses at `rfcs/handoffs/release-0.29.1/philosophy-test.md:134` and
   `rfcs/handoffs/post-0.30.1-scope/scope-and-decision-points.md:306`.
3. `cargo test --workspace --all-features`: real exit `0`, 18 `test result:` lines, **929** passed,
   0 failed. `fmt`, `clippy -D warnings`, `check-public-api`: each real exit `0`.
4. RFC folders: proposed **0**, accepted **2** (`047`, `068`), done **67**, archived **0**.
5. The apex `Implemented scope` line reads `RFCs 001-046, 048-067` in **seven** documents:
   `ROADMAP.md`, `docs/src/introduction.md`, `docs/src/specifications.md`,
   `docs/src/threat-model.md`, `docs/specs/loeres-external-design-v1.md`,
   `docs/specs/loeres-requirements-v1.md`, `docs/specs/loeres-roadmap-milestones-v1.md`.
6. The coverage pin is at `xtask/src/checks/doc_currency.rs:5555`, named
   `governing_scoping_findings_examines_exactly_five_rfcs_on_the_real_tree_and_is_clean`, asserting
   `examined, 5` with the message
   *"expected RFC 054, RFC 058, RFC 064, RFC 066 and RFC 067 only"*.
7. RFC 068's `Governing scoping` names `rfcs/destination-sequence.md` **and Phase VI**
   (`rfcs/accepted/068-…:20`), and Phase VI's `**RFCs.**` already reads `066, 067, 068`
   (`rfcs/destination-sequence.md:126`). **No phase state changes in this release**; Phase V's
   `**RFCs.**` stays `—` and RFC 068 names the *channel* phase without its numeral, which is the
   R4 trap `0.30.1` hit and recorded.
8. `release-gate --intended-tag 0.30.2` at `30e2c9d`: real exit `0`, PASS. Two independent runs
   agree byte for byte — uncompressed tar SHA-256
   `e34616cec2e1d826edce4ab33b48501aae89ea9003f8f3d3921b3f8a433ced02`, **541** tracked files.
   (Review 171 and its commit message say 542: `TRACKED_CONTENT_MANIFEST.tsv`'s first line is a
   `type mode git_object path` header, and `wc -l` counted it. `git archive --format=tar 30e2c9d`
   holds 541 non-directory entries. The anchor itself is unaffected.)
   **That run predates this plan's cut commit and is superseded by step 2 below.**

## 2. What this release contains

RFC 068's six slices: the reader's two digest forms with each one's audience stated,
`--against-registry` keyed on the newest *published* version so it runs from `main`, a corpus guard
that proves it ran the corpus, a roadmap that points forward instead of promising, a three-release-
old deferral note retired, and every deferral tied to the schedule in `rfcs/deferral-register.md`.
Plus review 170's five fixes and the 25 tests that hold them.

**Nothing in `crates/` changed.** Property F holds trivially rather than by argument.

## 3. Before the cut: `CHANGELOG.md`'s entry

One edit:

- `## [0.30.2] — unreleased` → `## [0.30.2] — 2026-12-12 — What you can verify with nothing but a
  download`.

The `**Release status:**` line **stays `unreleased`** through the cut commit and the tag.
`release-gate` requires the tagged revision to carry it, and it is the input every derived step in
§6 reads.

**No identity block is added, now or later** — nothing is published, so there are no digests to
record and `doc-currency` requires a block only of a released-**and**-published entry.

**The present-tense publication search, run:** the `0.30.2` entry matched
`is not published|is published|not yet published|will be published|unpublished` **0** times. **No
step is owed.** This is the instruction `0.30.0`'s §9 forwarded, discharged by measurement.

## 4. The cut, in order

1. **The cut commit**, one commit, five parts — `cargo xtask check` sees them together and they are
   co-dependent:
   - **RFC 068 moves** `rfcs/accepted/068-the-verification-a-reader-can-run.md` → `rfcs/done/`,
     Status line becoming `**Status.** Implemented (v0.30.2). Amendments 1 and 2 were made while
     Accepted, under RFC 000's in-place-amendment rule.` **That form is measured, not composed**:
     `rfcs/done/059-assertions-that-hold-what-they-claim.md:3` carries it verbatim for its own two
     amendments, and `0.30.1` used it for RFC 067. Both of 068's amendments were made while the
     RFC was in `accepted/`, so `053`'s mixed form does not apply.
     `check_done_rfc_amendments_are_named_by_status` makes naming them mandatory under `done/`.
   - **`rfcs/README.md`'s row moves** out of the Accepted table — leaving `047` alone there — into
     the Done table after `067`, link rewritten to `done/068-…`, Status cell rewritten to match the
     file's. Notes carries forward with both amendment sentences.
   - **The apex `Implemented scope` becomes `RFCs 001-046, 048-068`** in all seven documents of §1
     item 5, byte-identical. `implemented_scope_at` reads `rfcs/done/` directly.
   - **The coverage pin**: rename `…exactly_five_rfcs…` → `…exactly_six_rfcs…`, and update the
     count and message to name RFC 068. **Re-measure the figure from the tree rather than
     incrementing it** — the pin's own doc comment asks the new RFC to be declared here instead of
     letting the figure drift, and `0.30.0` learned this by exiting `101` mid-cut.
   - **`CHANGELOG.md`'s heading gains its date and title** (§3). The status line does not move.
   - **No phase state changes** (§1 item 7), **no version strings** (§1 item 1), **no README
     dependency-minor edit** (§6.0). Each is a step a copied plan would have carried.

   Then `cargo xtask check` — **real exit status captured directly, never read off a pipe** — 21
   summary lines and no more than the two baseline near-misses.
2. **`cargo xtask release-gate --intended-tag 0.30.2`** on a clean tree. Record the evidence path.
   §1 item 8's run is superseded: it predates the RFC move, the apex change, the pin and the titled
   heading. This run also executes the suite, which is where an omitted pin update surfaces.
3. **Push the cut commit and watch CI go green before the tag exists.** **Four** runs are expected,
   not three: `ci`, `msrv`, `no-std`, and **`published-identity`** — the cut commit touches
   `CHANGELOG.md`, which is that workflow's trigger. It will compare `0.30.1`'s recorded digests,
   since `newest_published_version` still reads `0.30.1`, and must pass.
4. **Tag**: annotated and PGP-signed, message `Loeres 0.30.2 — what you can verify with nothing
   but a download` — **lowercase after the em dash**, which is the measured form of both `0.30.0`
   and `0.30.1`'s tags (`git tag -l --format='%(contents:subject)'`), not the entry
   heading's case. Verify the signature and that the tag peels to the pushed cut commit.
5. **Compute the RFC 028 anchor three ways** — SHA-256 of the **uncompressed** tar. The compressed
   digest is **not** the anchor and must not be recorded as one. Cross-check with
   `git archive --format=tar 0.30.2 | sha256sum`, **no `--prefix`**, reading each command's own exit
   status rather than a pipe's. Ways 2 and 3 must agree before the value is used.
6. **Push the tag, then resolve runs by `headSha`, never by name.** The second workflow is named
   **`release page`, with a space**; a filter on `release-page` matches nothing and its silence
   reads as "nothing to wait for". `gh run list --commit <sha>` returns nothing here: use
   `gh run list --limit N` and filter `headSha` locally. **Six** runs are expected at the cut
   commit in total — the four from step 3 plus `release` and `release page`.
7. **Verify the release page**: live, non-draft, non-prerelease, title exactly `0.30.2`, notes
   carrying the entry's heading and the anchor. `assets: 0` is this project's convention, not a
   defect. `gh release view --json assetCount` is **real exit 1** in this `gh`; the field is
   `assets`.

## 5. Publication — not performed

**No step here, and the reason is in §0 item 1.** Nothing in `crates/` changed, so publishing would
move six version numbers and no code. The owner's authorization covers the cut and the tag; it does
not cover publication, and none is requested.

`EVIDENCE.md`'s `**Publication:** not performed or authorized` line is **true** for this release,
for the first time since `0.30.0` — the residual that makes it false for a published release
(register row D5's group) does not apply here.

## 6. The post-release commit — **derived**

### 6.0 The derivation, re-run rather than copied

**Method:** enumerate what actually reads publication state and let the step list fall out.
`newest_published_version` (`xtask/src/checks/doc_currency.rs:2661`) derives it from `CHANGELOG.md`
alone, threaded to `check_readme_requirements` (RFC 060 clause 1, reduced to `MAJOR.MINOR` inside)
and `check_release_table`. A third, separate dependency: `changelog_marks_released`, called on the
apex `last_reconciled`.

**What re-running changed:**

- **This release is not published, so `newest_published_version` does not move at all.** It reads
  `0.30.1` before the post-release commit and `0.30.1` after it. That is what kills rows 4 and 7,
  and it is the single fact that distinguishes this cycle's §6 from last cycle's.
- **Consumer 1 is dead again, and measured.** `major_minor("0.30.2")` is `0.30`, and `README.md`
  already reads `"0.30"` at `:35`, `:36`, `:39`, `:40`. At `0.30.0` this row was live; carrying
  that plan here would add a no-op edit to the four lines a stranger reads first.
- **The new release-table row's `Carries RFCs` must read `001-046, 048-068`**, re-derived from
  `rfcs/done/` at **68** files after the move — not copied from the row above.
  `release_table_lineage` only asserts the last row's maximum does not *exceed* the apex scope,
  so `048-067` would **pass the gate and be false**.
- **`rfcs/destination-sequence.md` is not touched**, here or in the cut commit (§1 item 7).

### 6.1 The derived set — rows 1, 3, 5, 6

| # | Site | Driven by | `0.30.2` note |
|---|---|---|---|
| 1 | the `0.30.2` **status line** | the input every other row reads | ends **`; not published to crates.io`** |
| 2 | README's four dependency minors | consumer 1, clause 1 | **dead** — already `"0.30"`; measured |
| 3 | the **release table**'s new `0.30.2` row | consumer 2, row-set symmetry + lineage | three cells: `0.30.2`, the **distributed** date, and `001-046, 048-068` |
| 4 | the **`What is on crates.io.` paragraph** | consumer 2, clause 5 | **not written** — keeps naming `0.30.1`, which stays the newest published version |
| 5 | apex **`Last reconciled`** → `0.30.2`, **`This tree`** → `0.30.3`, all seven files | `changelog_marks_released` + RFC 024's strict `>` | `Implemented scope` already moved in the cut commit |
| 6 | `## [0.30.3] — unreleased` **with its `**Release status:** unreleased` line**; version + 6 pins + 8 lockfiles → `0.30.3` | `docs/src/development.md:428-436` | the next patch |
| 7 | the **`**Published artifact identity.**` block** | RFC 066 S1 | **not written** — nothing published |

**The final `"; "`-separated clause is what `is_published` reads, never a substring** — because
`not published to crates.io` contains `published to crates.io`. Row 1's exact text:
`**Release status:** released (tagged 2026-12-12, distributed <date>); not published to crates.io`.

### 6.2 Fixed values, re-measured at execution rather than trusted here

- The release table's `Shipped` cell equals the **`distributed`** date from the status line, which
  `release_table_shipped_is_distributed` compares directly — not the tag date.
- `Carries RFCs`: re-derive from `rfcs/done/`, which will hold **68** files.
- **8** tracked lockfiles. The eight `cargo update` commands are listed verbatim at
  `docs/src/development.md:441-448`. **Run all eight literally, one per line.** They were once
  passed through an unquoted shell variable and seven silently did nothing: in zsh an unquoted
  `$var` is a single word, and the failure is invisible because the exit status is `0`.
- The lockfile diff must be **our own version strings only**: filter for any changed line that is
  not a version string and expect that filter to produce **nothing**.
- `cargo xtask check` real exit **`0`**, 21 summary lines, no third near-miss, after the commit.
- **Then push, and verify `published-identity` ran again and passed.** The post-release commit
  touches `CHANGELOG.md`, so this is the trigger's second firing. It still compares `0.30.1`.
  Resolve the run by `headSha`.

## 7. Risks

### 7.1 The pin is the first thing to fire if item 1 is done out of order

Moving RFC 068 into `rfcs/done/` without updating the coverage pin exits `101` in the suite, which
`release-gate` runs. `0.30.0` discovered this mid-cut. The pin is part of the same commit for that
reason.

### 7.2 A release that publishes nothing still changes what the gates assert

Three of this release's six slices add gate code, and review 170 found four defects in it that the
gates themselves could not see. The 25 tests added at review 171 are what make the next edit safe;
they are not evidence that this release's gate code is correct, only that its known defects stay
closed. **The first real exercise of `published-identity.yml`'s trigger happens at this cut**, and
it has never run on GitHub — review 171 §4 accepted that as unobservable in the sandbox. If it
fails, the failure is the workflow's own and not the release's: the comparison it runs passed
locally at real exit `0` for all six crates.

### 7.3 Residuals shipping, disclosed and unfixed

Every one is a row of `rfcs/deferral-register.md` with a trigger and a closure check: D1-D3
(scope-level trades), D4 (phase claims in prose), D5-D13 (the residual table, including
`ROADMAP.md`'s `0.22.2` narrative and `device-size-reference`'s absent tests), D14 (no yank
procedure). **None is closed in passing by this release**, and rule 7 now says how a row born
mid-cycle is cited.

### 7.4 What this release does not reach

No published artifact, no `crates/` source file, no public API item (`check-public-api` real exit
`0`; `xtask` is `publish = false`), and nothing in `0.30.1` or earlier. The whole release is
`xtask` gate code, one book chapter, `ROADMAP.md`, `CHANGELOG.md`, and governance documents.

## 8. Decision points for the owner

**None outstanding.** The cut and the tag are authorized. Publication is not requested and §0
item 1 gives the reason; if the owner wants `0.30.2` on crates.io despite no source change, that is
a separate authorization and §5 would gain the `0.30.1` plan's publication steps plus §6 rows 4
and 7.

## 9. Executed — held at step 3 — 2026-12-12

**The cut is held. No tag exists** (`git tag -l 0.30.2` → `0`). Architect review 172 carries the
finding; `rfcs/handoffs/release-0.30.2/implementation-handoff.md` §11 carries the fix.

**Steps 1 and 2 executed and are correct, and are not to be redone:**

1. The cut commit is **`27cfd4d`**, five parts as §4 item 1 specifies. `cargo xtask check` real exit
   **`0`**, 21 summary lines, 21 PASS, 0 FAIL, and exactly the two baseline near-misses at
   `rfcs/handoffs/release-0.29.1/philosophy-test.md:134` and
   `rfcs/handoffs/post-0.30.1-scope/scope-and-decision-points.md:306`.
   - The coverage pin's figure was **re-measured, not incremented**, and came out as the plan
     predicted: `054`, `058`, `064`, `066`, `067`, `068` are exactly the `rfcs/done/` files whose
     `Governing scoping` names both the sequence file and a phase numeral. **Six.**
2. `cargo xtask release-gate --intended-tag 0.30.2` real exit **`0`**, **PASS (non-publishing
   candidate evidence)**, 0 FAILED in the suite it runs. Evidence at
   `.git-exclude/release-evidence/27cfd4dc6fa640e9cbd5b851c72ae3f1b2b00620-v0.30.2`.

**Step 3 is where it stopped, and §0 item 2's derivation was right.** Four runs registered at the
cut commit, not three: `ci`, `msrv`, `no-std` and **`published-identity`**. Three succeeded —
including `published-identity`'s **first real firing on GitHub**, which discharges the item review
171 §4 had to accept as unobservable in this sandbox. `ci` **failed**: run `48983435494`, job
`gates`, step `Run cargo xtask check`, `[conformance] FAIL`, on slice 3's colour-fragile
target-line assertion. All 28 fixtures passed in that same run; the corpus is fine and the
assertion about it is not.

**Steps 4 through 7 were not reached.** No tag, no anchor recorded as final, no release page.

### 9.1 Corrections made to this plan while executing it

- **§1 item 8's tracked-file figure was wrong by one, and so was review 171's.**
  `TRACKED_CONTENT_MANIFEST.tsv`'s first line is a `type mode git_object path` header, and `wc -l`
  counted it. Measured from the archives: **541** non-directory entries at `30e2c9d`, **542** at
  `27cfd4d`. The anchors are unaffected.
- **§4 step 4's tag message case was wrong.** Both prior tags read lowercase after the em dash
  (`git tag -l --format='%(contents:subject)'` gives `Loeres 0.30.1 — what you can finish checking
  yourself`). The plan had capitalised it from the entry heading. Corrected before use, so the tag
  that eventually lands matches its two predecessors.
- **§6.1 row 3 carried a nested table row inside a code span**, whose escaped pipes still count as
  cell separators — 8 cells against a 4-cell header. `doc-currency` caught it at real exit `1`
  before the cut, and the three values are named in prose instead.

### 9.2 Measured two ways, and recomputed when the cut resumes

The RFC 028 anchor at `27cfd4d`, agreeing across the gate's `EVIDENCE.md` and
`git archive --format=tar 27cfd4dc…` read as its own exit status rather than a pipe's:
`bfe6bc68c61536bdb74258ce83e23ce327ec10dbf515ed04d4841f93bf5abe16`, over **542** tracked files.
The compressed **archive** digest is
`29a7bf156d3f112350980eaa204f2e567dc9f4bdf9bfd424d281b46b99317cb4` and is **not** the anchor —
EVIDENCE.md lists it first, and reading "the first 64-hex string" out of that file gave the wrong
value once during this execution.

**Both die with the cut commit.** N7's fix makes a new commit, so the anchor, the evidence
directory and the CI set are all recomputed from step 2.

### 9.3 Forwarded to the next cut plan

1. **Expect one run per workflow that the commit's paths trigger, and derive the set** rather than
   carrying a count. This cycle it was four at the cut commit, where `0.30.1`'s was three.
2. **`EVIDENCE.md` lists the compressed archive digest before the uncompressed anchor.** Read the
   anchor by its label, never by position.
3. **A gate that parses a subprocess's human-readable output is environment-dependent until it
   pins the environment.** N7 is the instance; the general form is that a local green is not an
   environment-independent green.

## 10. Executed — resumed and distributed — 2026-12-12

**`0.30.2` is tagged and distributed. Not published to crates.io**, by §0 item 1's derivation.

The cut resumed at step 2 on a new cut commit, **`2313133`**, because the anchor, the evidence
directory and the CI set are all commit-scoped and died with `27cfd4d`. `27cfd4d`'s five parts
remain in history and were not redone.

| step | result |
|---|---|
| 2 | `release-gate --intended-tag 0.30.2` real exit **`0`**, PASS (non-publishing candidate evidence) |
| 3 | **four** runs at the cut commit, all **success**: `ci`, `msrv`, `no-std`, `published-identity` |
| 4 | tag `0.30.2` signed; *"Good signature from nabbisen"*, RSA key `25757DA6CBF7022C4E14CCAC1B3066B87DB99A34`; peels to `2313133…` locally **and on the remote** (`git ls-remote origin 'refs/tags/0.30.2^{}'`) |
| 5 | anchor **three ways agreeing**, tars byte-identical (`cmp` real exit `0`), **542** tracked files |
| 6 | **six** runs at the cut commit, all **success** — the four above plus `release` and `release page` |
| 7 | page live: `name` `0.30.2`, `tagName` `0.30.2`, `isDraft` False, `isPrerelease` False, `targetCommitish` `main`, `publishedAt` `2026-12-12T14:44:55Z`, **0** assets, notes **241** lines, first line the entry heading, anchor at line **200**, **no** `Release status` line |

**The anchor:** `0da2ece145f481f67c3b081fc0942a440dfe3d69beea0f507390155aea8fb333` — the gate's
`EVIDENCE.md` read **by label** (§9.3 item 2), `git archive --format=tar 0.30.2`, and the same from
the commit sha, each command's own exit status read rather than a pipe's. The compressed archive
digest is **not** this value and is not the anchor.

**N7 is confirmed fixed in the environment that found it.** `ci` failed at `27cfd4d` and succeeded
at `2313133`; the only difference in that step is the colour pin and the ANSI strip.

### 10.1 The post-release commit — rows 1, 3, 5, 6 only

As §6.1's second branch requires, because `newest_published_version` never moves this cycle:

- **Row 1**: `**Release status:** released (tagged 2026-12-12, distributed 2026-12-12); not
  published to crates.io` — the final `"; "`-separated clause, which `is_published` reads whole and
  never as a substring.
- **Row 3**: `| `0.30.2` | 2026-12-12 | 001-046, 048-068 |`, the `Shipped` cell equal to the
  **distributed** date and `Carries RFCs` re-derived from `rfcs/done/` at **68** files.
- **Row 5**: `Last reconciled` → `0.30.2` and `This tree` → `0.30.3` in all seven documents.
- **Row 6**: `## [0.30.3] — unreleased` with its own `**Release status:** unreleased`; the workspace
  version and six pins (7 occurrences) and all eight lockfiles → `0.30.3`.
- **Rows 2, 4 and 7 deliberately not written**, each verified absent rather than assumed: README
  already reads `"0.30"`; the crates.io paragraph still names `0.30.1`; the `0.30.2` entry carries
  **0** identity blocks.

**The eight `cargo update` commands were written out literally, one per line.** All eight real exit
`0` and **all eight files changed** — the check that catches the zsh single-word failure. The
lockfile diff holds **56** version-string lines and **0** other changed lines, and **0** `name =`
changes, so no third-party package moved.

`cargo xtask check` real exit **`0`**, 21 PASS, 0 FAIL, the two baseline near-misses at their usual
sites. Suite **931** passed, 0 failed. `fmt` and `clippy` real exit `0`.

### 10.2 One observation raised and withdrawn

I flagged that the release page might say nothing about a release deliberately not on crates.io —
a **P5** question about the most visible surface — intending a register row with a `condition:`
trigger. **Reading the actual page withdrew it.** Its notes carry: *"This page records
distribution, not publication. Whether this version is on crates.io is stated in `CHANGELOG.md`."*
I had grepped the notes file for one phrase, `not published to crates.io`, and read its absence as
silence; the surface says the right thing in different words. **An absence claim needs the right
search, and the cheapest right search was to read the page.**

### 10.3 Forwarded to the next cut plan

Carrying §9.3's three items forward unchanged — they were written for the next cut, not this
resumption — plus:

4. **The expected-run count changes with the trigger set, and it changed twice this cycle**: four
   at a cut-commit push, six once the tag push adds `release` and `release page`. Derive both from
   the workflows' triggers against the commit's paths; never carry a number.
5. **A `release-gate` evidence directory already exists for any commit that has been gated once.**
   Re-gating the same commit is real exit `1`, `cannot create fresh evidence directory`. Move the
   previous run aside rather than deleting it, as review 171 did.
6. **CI is always coloured, and now we know why.** The pinned `dtolnay/rust-toolchain` action runs a
   step named *"enable colors in Cargo output"* that sets `CARGO_TERM_COLOR=always` when unset —
   observed in the `published-identity` run at this release's post-release commit. Review 172 said
   only that nothing in `.github/workflows/` sets it and the runner colourises "on its own"; the
   cause is this action, and it applies to **every** job that installs a toolchain. So any gate step
   that parses cargo's human-readable output will see escapes in CI, always. That is N7's root
   condition, D15's standing trigger, and the thing to check first the next time a gate is green
   locally and red in CI.
