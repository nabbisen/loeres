# `0.30.0` — cut plan

**Author tier.** `architect`. **Date.** 2026-12-11. **Revision this plan was measured at.**
`95853c3`, `main`, level with `origin/main`, CI green on all three workflows.

**Status.** Nothing here is authorized. `docs/src/development.md:574` makes the tag the owner's;
`docs/src/development.md:238-242` makes publication a separate authorization again, run by the
architect **and** the project owner. This plan is the schedule. The authorization is the owner's.

**What has already happened.** Five slices, implemented and reviewed across four architect reviews
(161, 162, 163, 164). Every blocking finding is closed. The one open item is **N3, which is mine**,
and §5 item 8 is where it lands.

## 0. How this plan differs from `0.29.1`'s, deliberately

**§6 is derived again, from the code, not copied.** This is the third cut to require it. The record
of why: `0.26.0`'s copied step list cost a tag, and `0.27.0`'s omitted six steps and would have
shipped an empty release page. `0.29.1`'s derivation held, and the temptation at the third repetition
is to treat a method that worked twice as a result that can be reused. **Re-running it changed two
things in opposite directions, and one of them is a step `0.29.1`'s table would have told me to
skip.**

**`0.30.0` is a minor, and `0.29.1` was a patch.** That single difference moves two steps and is the
reason copying would have failed here specifically:

| | `0.29.1`'s plan said | measured for `0.30.0` |
|---|---|---|
| README's four dependency minors | **no-op** — `major_minor("0.29.1")` is `0.29`, already there | **live step** — `major_minor("0.30.0")` is `0.30`; `README.md:35`, `:36`, `:39`, `:40` all read `"0.29"` |
| `rfcs/destination-sequence.md` | **must not be touched** | **must be edited in the cut commit** — Phase IV flips `scheduled` → `shipped` |

Copying `0.29.1`'s §6 would have carried a *"no-op"* annotation onto a step that changes four lines
of the file a stranger reads first, and copying its §4 would have left the gate failing on the
sequence file. Both are measured below.

## 1. Measured facts — `95853c3`, 2026-12-11

1. `rfcs/done/` holds **65** files; `rfcs/accepted/` holds **two** — `047` and `066`.
2. `Cargo.toml:36` is `version = "0.30.0"`; the six pins at `:45-50` all read `"0.30.0"`. **The
   pre-cut bump already happened**, at slice 1, under
   `docs/src/development.md:365-399` — an additive slice bumps the minor before the cut, because
   `release-gate --intended-tag` validates the tag against the workspace version.
3. **8** tracked lockfiles — `git ls-files '*Cargo.lock' | wc -l`.
4. **Seven** apex documents carry `This tree: **…**` outside `rfcs/`: `ROADMAP.md`,
   `docs/src/introduction.md`, `docs/src/specifications.md`, `docs/src/threat-model.md`,
   `docs/specs/loeres-external-design-v1.md`, `docs/specs/loeres-requirements-v1.md`,
   `docs/specs/loeres-roadmap-milestones-v1.md`. `ROADMAP.md:15-17` currently reads
   `This tree: **0.30.0**`, `Last reconciled repository release: **0.29.1**`,
   `Implemented scope: **RFCs 001-046, 048-065**`.
5. `CHANGELOG.md:14` is `## [0.30.0] — unreleased`, with `**Release status:** unreleased` at `:16`.
6. `docs/src/specifications.md:52` is the release table's last row, `0.29.1 | 2026-12-10 |
   001-046, 048-065`; `:54` opens the `**What is on crates.io.**` paragraph naming `0.29.1`.
7. `cargo xtask check` real exit **0**, 21 summary lines, the two baseline near-misses.
   `cargo xtask release-gate --intended-tag 0.30.0` real exit **0**, PASS.
   `cargo test --workspace --all-features` real exit **0**, 16 `test result:` lines, **889 passed**,
   0 FAILED. All three run by the architect at this revision or at its byte-identical predecessor
   (review 164 §4).

## 2. What this release contains

Four user-visible changes and one correction:

1. **`loeres --version` and `loeres -V` print the installed version** instead of exiting `2`. The
   first thing a stranger types after `cargo install` that this project did not answer.
2. **The six published `.crate` files have recorded, checkable identity** — two SHA-256 digests
   each, in the release's own CHANGELOG entry, verifiable offline by
   `cargo xtask published-identity --check` and asserted present by `doc-currency`. Retroactively
   recorded for `0.29.1` as well, all twelve digests independently reproduced by the architect.
3. **Every test in a published crate runs from the package.** `loeres-cli`'s door test no longer
   reads the book through `CARGO_MANIFEST_DIR/../..`; the fixture is in the package, the chapter is
   asserted byte-equal to it, and a `published-metadata` clause forbids the escape class.
4. **`loeres_cli::contract` gains `DOOR_EXIT_TRAITS`**, the twelfth constant, with §7 of the door
   chapter asserted against it.
5. **`ROADMAP.md`'s T4 claim is corrected** — it said a benchmark harness was unanswered, 24 days
   after the chapter shipped — and RFC 053 gains Amendment 3.

**Title, and the four places a version string or a title actually appears.** Measured from the
`0.29.1` artifacts rather than described, because three of the four are not interchangeable:

| | value for `0.30.0` | measured source |
|---|---|---|
| the **tag name** | `0.30.0` | `git tag -l` — every tag in this repository is bare `X.Y.Z`, no `v` prefix, no title |
| the **tag message** | `Loeres 0.30.0 — what you installed, and how to check it` | `git cat-file tag 0.29.1`, whose message is `Loeres 0.29.1 — what the door prints, and where it leads` — **lowercase** after the em dash |
| the **`CHANGELOG.md` heading** | `## [0.30.0] — <cut date> — What you installed, and how to check it` | `CHANGELOG.md:76`, which **capitalizes** the same words |
| the **release page title** | `0.30.0` | `.github/workflows/release-page.yml:104` and `:109` pass `--title "${TAG}"` — the page's title **is the tag name**, chosen by the workflow, not by this plan |

So the only choice in the title is the prose clause in rows 2 and 3, and it must appear in both with
the case each carries. The release page shows `0.30.0` as its title and the entry's heading inside
its rendered notes. `0.29.1`'s §7.4 recorded the first title that claimed exactly the release's
content; this is the second, and the standard holds: item 1 is *what you installed*, item 2 is *how
to check it*, and item 3 is what makes item 2 true of the thing users receive rather than of the
repository.

## 3. Before the cut: `CHANGELOG.md`'s entry

The entry at `:14-74` is written and reviewed. At the cut, one edit:

- `## [0.30.0] — unreleased` → `## [0.30.0] — <cut date> — What you installed, and how to check it`,
  matching `:76`'s shape for `0.29.1` exactly.

The `**Release status:**` line at `:16` **stays `unreleased`** through the cut commit and the tag.
It moves in the post-release commit (§6, row 1), never before: it is the input every other derived
step reads, and `release-gate` requires the tagged revision to carry `unreleased`.

**No identity block is added for `0.30.0` here.** It cannot be: the digests do not exist until the
crates are published. The architect measured the gate that makes forgetting it impossible — marking
`0.30.0` released and published with no block gives **real exit 1**, *"entry carries 0
`**Published artifact identity.**` blocks, not exactly one"* (review 161 §1).

## 4. The cut, in order

1. **The cut commit**, one commit, five parts — `cargo xtask check` sees all of them at once and
   several are co-dependent:
   - **RFC 066 moves** `rfcs/accepted/066-an-artifact-a-stranger-can-check.md` → `rfcs/done/`, with
     its Status line becoming
     `**Status.** Implemented (v0.30.0). Amendment 1 was made while Accepted, under RFC 000's
     in-place-amendment rule.`
     That exact form is **measured from a file already in `done/` with the suite green**:
     `rfcs/done/065-what-the-door-prints-and-where-it-leads.md:3` carries it verbatim for its own
     amendment. RFC 066's **Amendment 1** heading makes naming it mandatory the moment the file is
     under `done/` — `check_done_rfc_amendments_are_named_by_status` — and the amendment's own text
     records that it could not be named while the file was Accepted, because `parse_design_freeze`
     requires an exact `Accepted (design frozen YYYY-MM-DD)` status. The two gates pull opposite
     ways across the folder boundary; this step is where that resolves.
   - **`rfcs/README.md`'s row moves** out of the Accepted table (leaving `047` alone there) into the
     Done table after `065`, link rewritten to `done/066-…`, Status cell rewritten to match the
     file's. `check_rfc_index_entry` requires **exactly one** row carrying
     `[066](done/066-an-artifact-a-stranger-can-check.md)` and requires the row's status to match
     the folder's lifecycle. The Notes cell carries forward unchanged, Amendment 1's sentence
     included.
   - **The apex `Implemented scope` becomes `RFCs 001-046, 048-066`** in all **seven** documents of
     §1 item 4, byte-identical. `implemented_scope_at` reads `rfcs/done/` directly, so this is not
     optional and not deferrable.
   - **`rfcs/destination-sequence.md`'s Phase IV: `**State.** scheduled` → `**State.** shipped`.**
     Required, and the opposite of `0.29.1`. `phase_rfc_findings` makes a phase whose every named
     RFC is in `rfcs/done/` fail while it still says `scheduled` — the architect measured this
     clause firing with a real exit **1** and the finding *"should be `shipped`"* (review 161 §1).
     `**RFCs.** 066` stays as written. See §7.2 for whether the claim is true, which is a separate
     question from whether the gate demands it.
   - **`CHANGELOG.md`'s heading gains its date and title** (§3). The `**Release status:**` line does
     not move.
   - **`rfcs/destination-sequence.md`'s Phase VI gains `**RFCs.** 066`**, state unchanged at
     `deferred`. **A sixth part, added during execution**, because §6.0's claim that
     `governing_scoping_findings` creates no obligation was false — see §6.0, which now records the
     finding, the bad search behind it, and why the fix names the RFC back rather than moving the
     prose. Phase IV also gains a *How this phase reached `shipped`* paragraph, matching the
     convention Phase III's body already sets, and recording that under RFC 053 Amendments 2 and 3
     the state is read off the design's folder rather than off publication — measured: Phase III sat
     `scheduled` with RFC 064 already in `rfcs/done/` on 2026-12-08 on a green tree, because the
     clause did not exist yet.
   Then `cargo xtask check` — **real exit status, captured directly, never read off a pipe** — 21
   summary lines and no more than the two baseline near-misses.
2. **`cargo xtask release-gate --intended-tag 0.30.0`** on a clean tree. Record the evidence path.
   This is the run that counts: §1 item 7's run predates the RFC move, the apex scope change, the
   Phase IV flip and the titled heading, and is **superseded**.
3. **Push the cut commit, and watch CI go green on it, before the tag exists.** Carried forward
   deliberately: this step was missing from the last two plans. A tag pushed to a revision the
   remote has never seen gives CI two heads to reconcile and leaves the release page's
   `workflow_run` trigger reading a revision no branch points at. **The tag is not pushed until the
   cut commit's three workflows are green.**
4. **Tag**: annotated and PGP-signed, message
   `Loeres 0.30.0 — what you installed, and how to check it`. Verify the signature, and that the tag
   peels to the pushed cut commit.
5. **Compute the RFC 028 anchor three ways** — SHA-256 of the **uncompressed** tar. The compressed
   digest is **not** expected to reproduce and must not be recorded as the anchor. The gate's own
   recorded value is the source of truth; the cross-check command is
   `git archive --format=tar 0.30.0 | sha256sum` with **no `--prefix`** — `0.29.0`'s §6.3 records an
   invented `--prefix` producing a disagreeing digest, and the code comment that already forbade it.
   Ways 2 and 3 must agree before the value is used.
6. **Push the tag**, then watch every workflow. **Resolve runs by listing them for the pushed
   revision and confirming the set is complete** — never by filtering on a tag or branch name.
   `release-page.yml` is `workflow_run`-triggered and reports `headBranch main`, so a filtered
   watcher matches nothing and its silence reads as *"nothing to wait for"*. A watcher's silence is
   a claim about the query before it is a claim about the world. In this repository
   `gh run list --commit <sha>` also returns nothing; resolve by `gh run list --limit N` and filter
   `headSha` locally.
7. **Verify the release page** is live, non-draft and non-prerelease, that its **title is
   `0.30.0`** — `release-page.yml:104`/`:109` set it from the tag name, so a title carrying the
   prose clause would mean the workflow did not render it — and that its **notes** carry the
   entry's heading and the anchor. `assets: 0` is this project's convention and is **not** a
   defect.

## 5. Publication — separately authorized, and irreversible

`docs/src/development.md:240-242`: publication is authorized separately from distribution, and is
run by the architect **and** the project owner. **It is not authorized by this plan.**

1. **From the tag, in a detached worktree, never from `main`** — `Cargo.lock` is packaged, so a
   `main` that has moved past the tag ships different bytes under the version the tag names.
2. **Order, six crates, the sixth forced:** `loeres`, `loeres-backend-static`, `loeres-backend-std`,
   `loeres-device`, `loeres-cluster`, **`loeres-cli` last** — `PUBLISHED_CRATES`,
   `xtask/src/checks/published_metadata.rs:113-120`.
3. **`cargo publish --dry-run -p <crate>` before each real publish** — a dependent's dry-run *is*
   the propagation check for the one before it.
4. **Credentials are not this plan's business.** No step reads, inspects, writes or looks for a
   crates.io token. A credential failure is **reported, and stops** — it is not worked around.
5. **Irreversible.** A published version can be **yanked, never replaced**.
6. **Verify against `index.crates.io` per crate**, not against `cargo`'s own output.
7. **Record the twelve digests**, computed from the published `.crate` files — six package digests
   against each crate's registry `cksum`, six content digests by RFC 066 §2.1's algorithm. These are
   the values the post-release commit's identity block carries, and
   `cargo xtask published-identity --check` must give real exit **0** against them before the commit
   is made.
8. **N3 — RFC 066 §5 item 6's real proof, which belongs here and nowhere else.** The item requires
   building the `.crate` and running `cargo test` inside the extraction; §7.1 of the same RFC
   measures that impossible before publication, and Amendment 1 moved the proof to this step. The
   form: download the published `loeres-cli` `.crate`, verify its digest against the index `cksum`,
   extract into its own empty directory, run `cargo test` there. **Every test target must pass.**
   This is the assertion the whole `0.30.0` package work exists to make true; at `0.29.1` the same
   command gave real exit `101`, `0 passed; 2 failed`.
9. **Then exercise the stranger path on the published artifact.** `cargo install loeres-cli` into an
   isolated root outside the workspace, run it on the door chapter's §2 problem file, and `diff`
   against that chapter's documented output block. **Ten of ten lines, or stop.** Also
   `loeres --version`, which must print exactly `loeres 0.30.0` — this release's item 1, checked on
   the thing a user installs rather than on `CARGO_BIN_EXE_loeres`.

## 6. The post-release commit — **derived**

### 6.0 The derivation, re-run rather than copied

**Method.** Enumerate what actually reads publication state, and let the step list fall out of it.

**Re-measured entry point.** `newest_published_version` (`xtask/src/checks/doc_currency.rs:2004`)
derives publication state from `CHANGELOG.md` **alone**, with no network — `xtask` has zero network
dependencies. It is called **once per run** and threaded to **two** consumers:

1. `check_readme_requirements(newest_published, …)` — RFC 060 clause 1, the README's dependency
   minors, **reduced to `MAJOR.MINOR` inside that function**.
2. `check_release_table(last_reconciled, implemented_scope, newest_published, …)` — containing
   `release_table_row_set_symmetry`, `release_table_shipped_is_distributed`,
   `release_table_lineage` and `release_table_crates_io_paragraph`.

A third, separate dependency: `changelog_marks_released`, called on the apex `last_reconciled`, so
moving that field requires the named version's entry to read `released`.

**What re-running changed, in both directions:**

- **Consumer 1 is live this time, and `0.29.1`'s table calls it a no-op.** `major_minor("0.30.0")`
  is `0.30`; `README.md:35`, `:36`, `:39` and `:40` read `"0.29"`. This is the step a copied plan
  would have skipped, in the file a stranger reads first.
- **The release table's `Carries RFCs` cell for the new row must read `001-046, 048-066`**, because
  RFC 066 is in `rfcs/done/` from the cut commit onward. `release_table_lineage` only asserts that
  the last row's maximum does not *exceed* the apex scope's, so `048-065` would **pass the gate and
  be false**. Re-derived from `rfcs/done/`, not copied from the row above.
- **`rfcs/destination-sequence.md` is not touched here — because the cut commit already did it.**
  `0.29.1`'s §6.0 concluded the file must not be opened at all; that conclusion was right for a
  release that moved an RFC naming no phase, and is wrong here. The flip belongs in the cut commit,
  not this one, because `phase_rfc_findings` fires the moment RFC 066 is in `done/`, which is the
  cut commit's own `check` run.

**And the derivation produces one absence, with the search that found it.** Nothing tracked and
current-facing records RFC 047's properties as met or unmet:
`git grep -n 'property \*\*C\*\*\|property C' -- '*.md'`, excluding `rfcs/handoffs`, `rfcs/done` and
`.git-exclude`, returns **two** hits — `rfcs/README.md:88`, a Notes cell about RFC 056, and
`rfcs/accepted/047-…:258`, which says *"Do not cut property **C**"* in the prose about priorities.
Neither is a status claim. **So no step is owed for property C's state**, and §7.2 is where the
claim that Phase IV is shipped is examined instead.

**`governing_scoping_findings` — this plan's claim here was false, and the cut found it.** The claim
was that the check creates no obligation because RFC 066's `Governing scoping` field names *"RFC 047
property C, no phase at all"*. It names **two phases**: the field's last sentence reads
*"`rfcs/destination-sequence.md`'s **Phase IV** moves to `scheduled` naming this RFC …; **Phase VI
stays `deferred`** — §2 of this RFC is one instance of it and not the phase."* The check's
conjunction is *the sequence file's path **and** a phase numeral*, both present, so moving RFC 066
into `rfcs/done/` produced a real finding: *"names Phase VI, but … Phase VI RFCs field holds `—`,
not 66"*. **The error was reading the field's first sentence and calling the search done** — an
absence claim with the wrong search behind it, in a plan whose whole method is to re-derive rather
than assume.

**Resolved by answering the gate's question rather than relocating the prose that tripped it.** The
check asks the reverse of `phase_rfc_findings`: this RFC says a phase governs part of its work, so
does that phase name it back? For Phase VI the answer is yes — Phase VI is *"the gates become
something a user or their auditor can run against the artifact they received"*, and RFC 066's
digests are checkable with `sha256sum` and `tar` alone, with no clone. So **Phase VI's `RFCs.` field
becomes `066` and its state stays `deferred`**, which `phase_rfc_findings` leaves unconstrained
exactly so a phase can record what landed without claiming to be scheduled; a paragraph there now
states which piece landed and that the corpus and the gates are still not outward. Moving the
sentence out of RFC 066's field would have silenced a correct gate by relocating prose, which is the
disclaimer-instead-of-a-fix shape this project removes.

### 6.1 The derived set

| # | Site | Driven by | Minor-release note |
|---|---|---|---|
| 1 | the `0.30.0` **status line** | the input that flips everything else | — |
| 2 | README's **four** dependency minors → `"0.30"` | consumer 1, clause 1 | **live** — `README.md:35`, `:36`, `:39`, `:40`; **only if published** |
| 3 | the **release table**'s new `0.30.0` row | consumer 2, row-set symmetry + lineage | `Carries RFCs` is `001-046, 048-066`, re-derived |
| 4 | the **`What is on crates.io.` paragraph** → `0.30.0` and its row's RFC range | consumer 2, clause 5 | **only if published** |
| 5 | apex **`Last reconciled`** → `0.30.0`, **`This tree`** → `0.30.1`, all seven files | `changelog_marks_released` + RFC 024's strict `>` | `Implemented scope` already moved in the cut commit |
| 6 | `## [0.30.1] — unreleased`, **with its `**Release status:** unreleased` line**; version + 6 pins + 8 lockfiles → `0.30.1` | the placeholder convention, `docs/src/development.md:402-408` | the next **patch**, not the next minor |
| 7 | the **`**Published artifact identity.**` block** in the `0.30.0` entry, twelve digests + the cargo version | RFC 066 S1; `doc-currency` requires **exactly one** | **only if published**; forgetting it is a measured real exit **1** |

Row 4's lead sentence is read by `paragraph_states_newest_published`, which matches
``The newest published version of every Loeres crate is `<version>`,`` as a **prefix**, not as a
substring anywhere in the paragraph. Writing `0.30.0` later in the paragraph does not satisfy it.

### 6.2 Two branches, because publication is separately authorized

**If `0.30.0` is published:** rows **1, 2, 3, 4, 5, 6 and 7**. Status line:
`**Release status:** released (tagged <date>, distributed <date>); published to crates.io`. Rows 2,
4 and 7 **must** move in the same commit as row 1 — `newest_published_version` flips the instant the
status line lands, so every half-done state fails the gate. **This is the first cut since `0.26.0`
at which the published branch touches the README**, and the reason is the minor.

**If `0.30.0` is distributed but not published:** rows **1, 3, 5 and 6 only**. Status line ends
`; not published to crates.io`; row 2 keeps `"0.29"`, row 4 keeps naming `0.29.1`, and row 7 is not
written — the digests do not exist. This is `0.27.0`, `0.27.1` and `0.27.2`'s shape.

**The final `"; "`-separated clause is what `is_published` reads, never a substring** — because
`not published to crates.io` contains `published to crates.io`.

### 6.3 Fixed values, re-measured at execution rather than trusted here

- The release table's `Shipped` cell equals the **`distributed`** date from the status line, which
  `release_table_shipped_is_distributed` compares directly — not the tag date.
- The `Carries RFCs` cell: re-derive from `rfcs/done/`, which will hold **66** files.
- **8** tracked lockfiles — `git ls-files '*Cargo.lock'`. The eight `cargo update` commands are
  listed verbatim at `docs/src/development.md:410-424`.
- The lockfile diff must be **our own version strings only**: categorise by filtering for any
  changed line that is not a version string, and expect that filter to produce nothing.
- `cargo xtask published-identity --check` real exit **0** before the commit, and
  `cargo xtask check` real exit **0** with 21 summary lines and no third near-miss after it. Commit,
  push, watch CI.

## 7. Risks

### 7.1 The identity block for `0.30.0` is written after publication, which is when it can exist

Every other release artifact is reviewed before it ships. This one cannot be: the digests are
properties of bytes the registry does not hold until the publish succeeds. The mitigation is not
review but a gate — `doc-currency` fails closed if a released-and-published entry carries anything
other than exactly one block, measured at real exit **1** before any of this was scheduled — plus
`published-identity --check`, which recomputes all twelve from the tree and refuses a single wrong
digit (measured: real exit 1, naming both values). **The window is real and it is held by two
mechanisms rather than by a person remembering.**

### 7.2 Phase IV is marked `shipped` by a gate's demand, and the claim needs to be true on its own

`phase_rfc_findings` will require `shipped` the moment RFC 066 is in `rfcs/done/`. A gate demanding
a word is not evidence the word is accurate, and the phase's own text is the claim: *"Extend RFC 028
to the artifacts users install, as one identity story rather than two. This gates every real channel,
so it precedes the channel."*

**The architect's judgment is that this is true, and the reason it is not circular:** RFC 066 extends
the anchor from the source archive to the six `.crate` files users install, with one algorithm and
one checker rather than two stories; the `0.29.1` block demonstrates the mechanism on a release that
is already published; and §7.1's two gates carry it forward without a person. **What is not true is
that the phase is shipped *for `0.30.0`* at the cut commit** — at that revision no block for
`0.30.0` exists and cannot. If `0.30.0` is distributed but not published, the phase will be `shipped`
while the newest published release's identity is the retroactive `0.29.1` block. That is a real
asymmetry; it is disclosed here rather than papered over, and it closes at publication.

**Phase VI stays `deferred`.** RFC 066 §2 is one instance of it, not the phase.

### 7.3 This is the third cut whose §6 had to be derived, and the first where copying would have *added* work rather than only missed it

`0.26.0` and `0.27.0` failed by omission. `0.29.1`'s re-derivation found a no-op it would have
executed pointlessly. **This one would have failed in both directions at once**: it would have
skipped the README (a live step marked no-op) and left the sequence file alone (a required edit
marked forbidden). The method's value is not that it catches omissions; it is that a step list is a
set of claims about the current tree, and this tree is a minor release where the last one was a
patch. **The next cut must derive §6 again, and the fact that three in a row have found something is
the argument, not an excuse to stop.**

### 7.4 Residuals shipping, disclosed and unfixed

Carried deliberately and not scheduled: the probe-B residual (`doc-currency`'s §7 scan reads
`loeres::`-prefixed names and is blind to an unprefixed one); `DOOR_EXIT_TRAITS` is hand-maintained
against the `where` bound, with one comment line as the link (review 161 N4);
`device-size-reference` has no runnable test target; `docs/src/development.md:166` is 87 characters;
the two baseline near-miss citations; and the `published-metadata` escape clause does not see an
absolute-path join or a `parent()` climb, which the `0.30.0` entry now states rather than claims
otherwise (review 163 §3).

### 7.5 The evidence directory name still says `-v0.30.0` for a non-publishing run

`.git-exclude/release-evidence/<sha>-v0.30.0` is written by every candidate `release-gate` run,
including the many that are not cuts. Carried forward from `0.29.1`'s plan unfixed: the name reads
like a release's evidence when it is a candidate's. **It misleads only someone reading the directory
listing rather than the run's own `PASS (non-publishing candidate evidence)` line**, which is why it
has not earned a slice; it is recorded so the next scope can decide rather than rediscover it.

## 8. Decision points for the owner

1. **Authorize the cut** — §4, through the release page, at the title in §2.
2. **Authorize publication, or defer it** — §5, separately, and irreversibly. **This decision has
   a trigger, and the trigger is not the authorization of the cut.** Its window is bounded at both
   ends by measured constraints: the earliest it can be acted on is **after §4 item 4**, because
   §5 item 1 publishes from the tag and the tag does not exist before then; the latest it can be
   left is **before §6's post-release commit**, because §6.2's two branches write different files
   and the commit cannot be composed without the answer. Inside that window the decision costs
   nothing to hold. Deferring past it is also a real option with a real cost: `0.30.0`'s
   `--version` fix and its identity block reach nobody who has not cloned the repository, §6.2's
   unpublished branch leaves the README naming `0.29`, and §7.2's asymmetry stays open. The cost of
   publishing is that it cannot be undone, only yanked.
3. **The cut date** — §3's heading and §6.3's `Shipped` cell both take it, and they must agree.

## 9. Executed — the cut, publication, and the post-release commit — 2026-12-11

**§4, the cut.** Heading completed per §3, with `**Release status:** unreleased` deliberately left
in place for §6 to flip. Cut commit **`523dd05`**, seven parts. `cargo xtask check` real exit **0**,
21 summary lines, the two baseline near-misses. `cargo xtask release-gate --intended-tag 0.30.0`
real exit **0** PASS, evidence at
`.git-exclude/release-evidence/523dd057167a4d6be069a8b74092419e00d6c34d-v0.30.0`. Pushed, and
`ci` `48683818684`, `msrv` `48683818736`, `no-std` `48683818817` were confirmed green **before the
tag existed** — the step the previous two cut plans omitted. Tag `0.30.0` annotated and PGP-signed,
`Good signature` (RSA key ending `9A34`), peels to `523dd05`, message
`Loeres 0.30.0 — what you installed, and how to check it`. Release page live, non-draft,
non-prerelease, title exactly `0.30.0`, notes carrying the entry heading and the anchor;
`assets: 0`, this project's convention.

**The coverage pin §6 did not list, and it fired before a tag existed.** After `check` passed on
the six content parts, `release-gate`'s test stage exited **101** on
`governing_scoping_findings_examines_exactly_three_rfcs_…` — `left: 4, right: 3`. The pin exists to
force exactly that notice when a fourth RFC enters the check's scope. Re-measured to **27** stale
doc-comment figures across **four** RFCs, test and doc comment updated, and the cut commit amended
to `523dd05`; the amend was verified by **tree object**, not by diff.

**The anchor: `7c414c9cad706e365cfac1e29fca69058b6c15d54638521392330c02500716e3`** (uncompressed
tar), agreeing three ways — the gate's own `EVIDENCE.md`, `git archive --format=tar 0.30.0`, and the
same from the commit SHA, both with **no `--prefix`**. The compressed digest
`7d182a995bf9d9936deec624e061a89594daee3216541e2d0536ead4567032f1` is recorded and not expected to
reproduce. **481** tracked regular files.

**§4 item 6's trap fired — on my own watcher, not on the plan.** The background watcher waited for
run names `release` and `release-page`; GitHub reports the second workflow's name as **`release
page`**, with a space. It was therefore waiting on a set it could never observe, and was still
waiting when the session ended. The plan's instruction is what produced the answer instead:
**resolve runs by listing them for the pushed revision and confirming the set is complete.** Five
runs on `523dd05`, all `success` — the three above plus `release` `48684145488` and `release page`
`48684603486`. **A watcher's silence was a claim about its query before it was a claim about the
world**, which is what §4 item 6 says in as many words.

**§5, publication.** Six crates live at `0.30.0`, `yanked: false`, in §5 item 2's forced order, from
a detached worktree at the tag whose own `git archive` reproduced the anchor before anything was
uploaded. Propagation **measured** at the hops where cargo had to fetch rather than reuse its cache
— `Downloaded loeres v0.30.0`, `loeres-backend-std v0.30.0`, `loeres-cluster v0.30.0` — so
`loeres-cli`'s dry-run resolved on the first attempt. Every crate verified against
`index.crates.io`, not against `cargo`'s own output. **No credential was read, inspected, written or
looked for**, and none needed to be.

**The twelve digests agree three ways, which is more than §5 item 7 asked for.** The six package
digests are identical across the tag rebuild (`published-identity`), each crate's `cksum` in the
registry index, and `sha256sum` of the `.crate` files downloaded from `static.crates.io`. The six
content digests were additionally reproduced **by hand** from those downloaded artifacts —
`find -printf '%P\n' | LC_ALL=C sort | xargs sha256sum | sha256sum`, the algorithm read out of
`published_identity.rs` rather than recalled — over file sets of 26, 15, 12, 18, 31 and 19, matching
`cargo package`'s own counts. This is RFC 047 property **C** holding on the artifact rather than on
a rebuild of it.

**§5 item 8 — N3 is closed.** The published `loeres-cli` `.crate` downloaded, its digest checked
against the index, extracted into its own empty directory, `cargo test` there: real exit **0**, five
test targets, **40 passed, 0 failed**. The same command on `0.29.1`'s package gave real exit `101`
with `0 passed; 2 failed`. Both `tests/door/problem.toml` and `tests/door/expected-stdout.txt` ship
in the package. This is the assertion the whole `0.30.0` package work existed to make true.

**§5 item 9 — the stranger path, on the published artifact.** `cargo install loeres-cli` into an
isolated root outside the workspace installed `loeres-cli v0.30.0` as a binary named `loeres`. Run
on the door chapter's **own** §2 fence, extracted from `docs/src/cli.md` rather than from the
fixture: stdout byte-identical to the chapter's §3 output fence, **ten of ten lines**, empty stderr,
exit `0`. The comparison was proved live by mutating one digit of the captured output and measuring
`diff` at real exit `1`. `loeres --version` and `loeres -V` both print exactly `loeres 0.30.0`.

**§6, the post-release commit — `7768fa4`, on the published branch.** All seven derived rows moved,
in one commit, as §6.2 requires. **18 files**, against `0.29.1`'s 17: row 2 is live because
`major_minor("0.30.0")` is `0.30` and the README read `"0.29"` — the first published-branch
post-release commit since `0.26.0` to touch `README.md`, and the step a copied plan would have
skipped. Row 3's `Carries RFCs` re-derived from `rfcs/done/` at **66** files. 28 lockfile version
lines and, under a filter for any changed line that is not one of our own version strings, nothing
else. `cargo xtask check` real exit **0**, 21 summary lines, two near-misses and no third;
`cargo test --workspace --all-features` real exit **0**, 16 result lines, **889 passed** — the same
count as the cut, which is the first evidence that `--version`'s `env!("CARGO_PKG_VERSION")`
derivation needs no edit at a bump, as the entry claims. CI green on `7768fa4`: 3/3.

**An eighth row, which §6.0's method could not have produced.** The enumeration asks what *reads*
publication state. The `0.30.0` entry's last paragraph *stated* it, in the present tense —
*"`0.30.0` is not published"* — and publication made that sentence false inside the release's own
entry, where no gate looks. It is now past tense, and a new paragraph after it records §5 item 8's
result. **The lesson is not that the method failed but that it is scoped**: a derivation over
consumers finds every file a check reads and no sentence a person wrote, and the release's own entry
is read by users rather than by `xtask`. The next cut's §6 should carry a step for prose in the
outgoing entry that speaks about publication in the present tense.

**§6.3's `published-identity --check` window, measured rather than reasoned.** Before the bump, with
the block written and the tree dirty only outside the packages: real exit **0**, all twelve
reproduced. After the bump, dirty: real exit **1**, `cargo package` refusing the modified
`Cargo.toml`. After the commit, clean at `0.30.1`: real exit **1** again, with `loeres` alone
packaging and the other five at `101`, *"failed to prepare local package for uploading"*. **So it
never reaches the CHANGELOG comparison at all, and my first explanation — that it would fail on the
missing `## [0.30.1]` block — was wrong.** `published_identity.rs`'s own doc comment had already
said five of six cannot be packaged at an unpublished version. The window is the tag's tree, or a
pre-bump tree carrying the block, and nothing else.

**§7.2's disclosed asymmetry closed, as that section said it would.** Phase IV was marked `shipped`
at the cut while the newest published identity block was `0.29.1`'s retroactive one. From `7768fa4`
the newest published release carries its own block, measured from its own artifacts.
