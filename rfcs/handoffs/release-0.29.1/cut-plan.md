# `0.29.1` — cut plan

**Status.** Architect plan, 2026-12-10. Design is
`rfcs/accepted/065-what-the-door-prints-and-where-it-leads.md`; scope is
`rfcs/handoffs/release-0.29.1/scope-and-decision-points.md` §8 as revised by
`rfcs/handoffs/release-0.29.1/philosophy-test.md`; implementation is **Go** on `98e3c03` per
architect reviews 159 and 160. **The cut, the tag, and publication are the owner's to authorize
and are not authorized by this plan.**

**Proposed title: *What the door prints, and where it leads*.** RFC 065's own title, as `0.27.1`
took RFC 063's and `0.28.0` took RFC 064's. Tag message form, per RFC 028:
`Loeres 0.29.1 — what the door prints, and where it leads`.

**§6 is derived again, not copied.** `0.29.0`'s §7.1 said its derivation was unproven and that
one use proves little, and told the next cut to re-run the enumeration rather than copy the
table. It was re-run (§6.0). It produced one row `0.29.0`'s table does not contain, and turned
one of `0.29.0`'s six rows into a no-op — in opposite directions, which is the result that makes
re-running worth its cost.

**One finding neither review 159 nor review 160 asked for: C1, §7.1.** The test this release is
about is packaged to crates.io and cannot run from the package. It is not an implementation
defect, it reaches nobody who installs or depends on the crate, and it does not hold the cut.

## 0. How this plan differs from `0.29.0`'s, deliberately

`0.28.0`'s §7.1 recorded that the predecessor's step list is the wrong template and that three of
`0.27.2`'s steps inverted at the next cut. Four invert here, every one measured, not recalled.

1. **An RFC moves.** `0.29.0`'s plan says *"No RFC moved"* and its apex `Implemented scope` stayed
   put. Here RFC 065 moves to `rfcs/done/`, so the apex scope becomes `RFCs 001-046, 048-065` in
   all seven documents **in the cut commit**, not in the post-release commit. The precedent is
   `d9e6e82` (`0.27.1`), whose own message records that `0.27.0`'s cut plan omitted this step and
   recovered it only by reading `0.26.0`'s.
2. **No version bump, and no relock — asserted, not performed.** `0.29.0` needed a bump before its
   gate run (that plan's §7.4). Here the workspace version, the six
   `[workspace.dependencies]` pins and all eight lockfiles already read `0.29.1`, because
   `0.29.0`'s post-release commit opened this patch. `0.27.1`'s cut commit message states the
   hazard exactly: *"Those were steps in the previous cut and are check steps in this one, which
   is the kind of divergence that gets 'fixed' by rote if the plan does not say so."*
3. **The README's dependency minors do not move, even if this release is published.**
   `check_readme_requirements` reduces the newest published version to `MAJOR.MINOR` before
   comparing (`xtask/src/checks/doc_currency.rs:1566`), and `major_minor("0.29.1")` is `0.29`,
   which is what the README already says. In `0.29.0`'s §6 this was row 2 and it moved. Here it is
   **a no-op, and the plan says so**, because a step list that mentions it invites an executor to
   find something to change.
4. **Three items come forward from review 160 §7** rather than from the implementation: N3's
   placeholder defect and the retraction it forces (§6.4), row `160`'s tick (§1 item 7), and the
   probe-B residual (§7.3).

## 1. Measured facts — `98e3c03`, 2026-12-10

1. **Version, in all four gated places, already `0.29.1`.** `Cargo.toml` holds
   `version = "0.29.1"` seven times — line 36 plus the six internal pins at lines 45-50 — and
   `grep -c 'version = "0.29.1"'` over the eight tracked lockfiles returns 7 for the root and 3
   for each of the seven satellites. The apex `This tree` is `0.29.1` and `CHANGELOG.md:14` is
   `## [0.29.1] — unreleased`.
2. **`Last reconciled repository release` is `0.29.0`** in all seven apex documents, and
   `Implemented scope` is `RFCs 001-046, 048-064`. RFC 024's inequality is strict, so this is
   correct until the post-release commit.
3. **`rfcs/done/` holds 64 files, highest `064`.** `rfcs/accepted/` holds `047` and `065`;
   `rfcs/proposed/` is empty.
4. **Eight tracked lockfiles** — `git ls-files '*Cargo.lock'`. `find` returns more; the rest are
   untracked archives under `.git-exclude/`.
5. **`cargo xtask check` real exit `0`, 21 summary lines**, with two near-miss citation lines
   reported and not blocking, both in this directory's own documents
   (`philosophy-test.md:134` and `scope-and-decision-points.md:306`, each a date read as a
   citation token). **Those two are the baseline**: a third would be new.
6. **`cargo xtask release-gate --intended-tag 0.29.1` real exit `0` at `98e3c03`** (review 160).
   `fmt` 0, `clippy --workspace --all-targets --all-features -D warnings` 0 with no warning line,
   `cargo test --workspace --all-features` 0 with 10 test binaries and 16 `test result:` lines.
7. **Row `160` of `rfcs/review-evidence-index.md` is ticked in the commit that adds this file**,
   because `review_evidence.rs` scans every tracked markdown document
   (`link_audit::collect_md` over `.`, minus the index itself) and `cited_column_disagreements` is
   symmetric: this plan cites review 160, so leaving the row unticked fails `CITED COLUMN`.
   Row `159` is already ticked, from `CHANGELOG.md:31`.
8. **`main` is level with `origin/main` at `82d6450`.** Unlike `0.29.0`, there is nothing to push
   before the cut.

## 2. What this release contains

| Item | What it does | User-visible |
|---|---|---|
| **S1** | `crates/loeres-cli/tests/door_chapter.rs` runs the real `loeres` binary on the door chapter's own `[problem]` example and asserts stdout equals the chapter's own output fence, byte for byte | no — but it is the first assertion of a claim a user reads |
| **S2** | `docs/src/cli.md` gains §7, *"If you outgrow this door"*, naming the four `loeres` traits the `[problem]` keys carry and pointing to the Device and Cluster user guides; the test asserts §7's own named set against the compiler-checked trait bound, in both directions | **yes — the book** |
| **S3** | `the_rfc_064_example_reads` renamed to `a_general_form_problem_with_a_constraint_reads`, which is what it checks; assertions unchanged | no |
| **F1** | the missing `**Release status:** unreleased` line under `## [0.29.1]` — a defect of the architect's own post-release commit, found by the dev team when `release-gate` failed closed | no |

**No library code and no public API moved.** The published-crate files the slice touched are
`tests/door_chapter.rs` (an integration test, not compiled into the library) and
`src/read/tests.rs` (declared under `cfg(test)`). `cargo test --workspace --all-features` reports
the same 10 binaries and 16 `test result:` lines as `0.29.0`, because S3 renamed a test rather
than adding one — which is the honest reading of an unchanged count, not evidence that nothing
happened.

**Property B reaches five of five.** RFC 047 property B enumerates the install command, the
version pin, the usage snippet, the printed output, and the supported scope. Four were gated
before this release; S1 closes the fifth, which had been checked by hand four times. **No phase's
state changes** — see §6.0.

**Not in this release**, each a decision rather than an omission: Phase IV and property C, the
expensive half, still unscheduled and the owner's to authorize; the probe-B residual (§7.3); C1
(§7.1); and two items open from earlier cycles — `device-size-reference`'s missing runnable test
target (`rfcs/handoffs/release-0.29.0/scope-and-decision-points.md` §6.5; `publish = false`, seen
by no gate) and `docs/src/development.md:166`, measured at 87 characters inside a 75-79
paragraph.

## 3. Before the cut: `CHANGELOG.md`'s entry

**Measured:** `CHANGELOG.md:14` is `## [0.29.1] — unreleased` with **no title**, and the entry
carries four paragraphs — the status line and three bold-lead paragraphs for S1, S2 and S3 —
which review 159 and review 160 both verified against the diff. The body is **complete**; this
section is not a rewrite.

Three edits, in the cut commit:

1. **Title the heading:** `## [0.29.1] — <date> — What the door prints, and where it leads`. The
   date is the day the tag is cut, which `0.28.0` learned when a cut crossed midnight and forced
   two steps to re-run.
2. **State that no gate was added and the count did not move**: `cargo xtask check` still reports
   21 summary lines, and the new assertion runs under every `cargo test`, every CI run, and
   `release-gate`. The entry's S1 paragraph already says this; confirm it rather than restate it.
3. **One clause for C1, and it is a judgement call the owner may strike.** The S1 paragraph says
   the chapter is the only copy of both input and expectation and that drift fails the test rather
   than a person. True in a clone and in the release archive; **not true of the crates.io
   package**, which carries the test and not the chapter (§7.1). One clause — that the test reads
   the chapter from the repository, so it runs in a clone or the release archive rather than from
   the published crate — keeps the entry from claiming reach it does not have. The cost of adding
   it is that a reader meets a limitation in a release whose subject is an assertion; the cost of
   omitting it is that the release page overstates where the assertion holds. **Recommended: add
   it.** `0.29.0`'s own entry disclosed a limit in its own words and that is this project's
   practice.

**`render_release_notes` copies the entry onto the release page verbatim**, so the entry must
carry no deictic self-reference — no *"above"*, no *"this repository"*. `0.27.1`'s cut commit
recorded this constraint; it applies to any clause added under item 3.

## 4. The cut, in order

1. **The cut commit**, one commit, five parts — `cargo xtask check` sees all of them at once and
   several are co-dependent:
   - **RFC 065 moves** `rfcs/accepted/065-what-the-door-prints-and-where-it-leads.md` →
     `rfcs/done/`, with its Status line becoming
     `**Status.** Implemented (v0.29.1). Amendment 1 was made while Accepted, under RFC 000's
     in-place-amendment rule.` That exact form is **measured from a file already in `done/`**:
     `rfcs/done/064-a-door-a-stranger-can-open.md:3` carries it with the suite green, and
     `check_done_rfc_amendments_are_named_by_status` (`xtask/src/checks/check_rfcs.rs:187`)
     requires the Status line to name amendment 1, which RFC 065's `## 0.1 Amendment 1` heading
     makes mandatory the moment the file is under `done/`.
   - **`rfcs/README.md`'s row moves** out of the Accepted table (leaving `047` alone there) into
     the Done table after `064`, with its link rewritten to `done/065-…` and its Status cell
     rewritten to match the file's. `check_rfc_index_entry` requires **exactly one** row carrying
     `[065](done/065-what-the-door-prints-and-where-it-leads.md)` and requires the row's status to
     match the folder's lifecycle; the Notes cell carries forward unchanged.
   - **The apex `Implemented scope` becomes `RFCs 001-046, 048-065`** in all seven documents,
     byte-identical: `ROADMAP.md`, `docs/src/introduction.md`, `docs/src/specifications.md`,
     `docs/src/threat-model.md`, `docs/specs/loeres-external-design-v1.md`,
     `docs/specs/loeres-requirements-v1.md`, `docs/specs/loeres-roadmap-milestones-v1.md`.
     `implemented_scope_at` reads `rfcs/done/` directly, so this is not optional and not
     deferrable to the post-release commit.
   - **`CHANGELOG.md`'s heading gains its title and date**, and §3 item 3's clause lands here.
   - **`rfcs/destination-sequence.md` is not opened.** See §6.0.
   Then `cargo xtask check` — **real exit status, captured directly, never read off a pipe** — 21
   summary lines and no more than the two baseline near-misses.
2. **`cargo xtask release-gate --intended-tag 0.29.1`** on a clean tree. Record the evidence path.
   This is the run that counts: `98e3c03`'s run (§1 item 6) predates the RFC move, the apex scope
   change and the titled heading, and is **superseded**.
3. **Tag**: annotated and PGP-signed, message
   `Loeres 0.29.1 — what the door prints, and where it leads`. Verify the signature and that the
   tag peels to the intended commit.
4. **Compute the RFC 028 anchor three ways** — SHA-256 of the **uncompressed** tar. The compressed
   digest is **not** expected to reproduce and must not be recorded as the anchor. The gate's own
   recorded value is the source of truth; a re-archive is a cross-check, and the cross-check
   command is `git archive --format=tar 0.29.1 | sha256sum` with **no `--prefix`** — `0.29.0`'s
   §6.3 records an invented `--prefix` producing a disagreeing digest and the code comment that
   already forbade it. Ways 2 and 3 must agree before the value is used.
5. **Push the tag**, then watch every workflow. **Resolve runs by listing them for the pushed
   revision and confirming the set is complete** — never by filtering on a tag or branch name.
   `release-page.yml` is `workflow_run`-triggered and reports `headBranch main`, so a filtered
   watcher matches nothing and its silence reads as "nothing to wait for". A watcher's silence is
   a claim about the query before it is a claim about the world.
6. **Verify the release page** is live, non-draft, non-prerelease, and carries the entry's heading
   and the anchor. `assets: 0` is this project's convention and is **not** a defect.

## 5. Publication — separately authorized, and irreversible

`docs/src/development.md:240-242`: publication is authorized separately from distribution, and is
run by the architect **and** the project owner. **It is not authorized by this plan.**

1. **From the tag, in a detached worktree, never from `main`** — `Cargo.lock` is packaged, so a
   `main` that has moved past the tag ships different bytes under the version the tag names.
2. **Order, six crates, the sixth forced:** `loeres`, `loeres-backend-static`,
   `loeres-backend-std`, `loeres-device`, `loeres-cluster`, **`loeres-cli` last**.
3. **`cargo publish --dry-run -p <crate>` before each real publish** — a dependent's dry-run *is*
   the propagation check for the one before it. **`loeres-cli`'s dry-run is also C1's
   measurement**: `cargo publish` verifies by building, and a build does not compile `tests/`, so
   the dry-run is expected to pass with `tests/door_chapter.rs` in the package. If it does not,
   **publication stops there** and the owner decides, because the alternative is a crate whose
   own verification cannot pass.
4. **Credentials are not this plan's business.** No step reads, inspects, writes or looks for a
   crates.io token. A credential failure is **reported, and stops** — it is not worked around.
5. **Irreversible.** A published version can be **yanked, never replaced**.
6. **Verify against `index.crates.io` per crate**, not against `cargo`'s own output.
7. **Then exercise the stranger path on the published artifact.** `cargo install loeres-cli` into
   an isolated root outside the workspace, run it on the door chapter's §2 problem file, and
   `diff` against that chapter's documented output block. **Ten of ten lines, or stop.** For this
   release this check carries the whole weight: the release's content *is* the claim that the
   binary prints that block, and §7.1 means the test that asserts it is the one thing a consumer
   of the package cannot run. The installed binary against the published chapter is the only place
   that claim is checked outside our own tree.

## 6. The post-release commit — **derived**

### 6.0 The derivation, re-run rather than copied

**Method.** Enumerate what actually reads publication state, and let the step list fall out of it.

**Re-measured entry point.** `xtask/src/checks/doc_currency.rs:686` calls
`newest_published_version` **exactly once per run** — RFC 060 S2, with a comment at the call site
saying a second call would duplicate `is_published`'s fail-closed findings — and threads the value
to **exactly two** consumers:

1. `check_readme_requirements(newest_published, …)` — RFC 060 clause 1, the README's dependency
   minors, **reduced to `MAJOR.MINOR` inside that function**.
2. `check_release_table(last_reconciled, implemented_scope, newest_published, …)` — containing
   `release_table_row_set_symmetry`, `release_table_shipped_is_distributed`,
   `release_table_lineage` and `release_table_crates_io_paragraph`.

`is_published` has **no caller outside `doc_currency.rs`** — searched, not assumed. A third,
separate dependency remains: `changelog_marks_released` at `doc_currency.rs:1044`, called on the
apex `last_reconciled`, so moving that field requires the named version's entry to read `released`.

**What re-running changed, in both directions:**

- **Row 2 of `0.29.0`'s table becomes a no-op.** This is a patch release:
  `major_minor("0.29.1")` is `0.29`, and the README already names `0.29`. Copying `0.29.0`'s six
  rows would have carried a step whose only honest execution is to change nothing.
- **A row `0.29.0`'s table does not contain appears**: the release table's `Carries RFCs` cell for
  the new row must read `001-046, 048-065`, because RFC 065 is in `rfcs/done/` from the cut commit
  onward. `release_table_lineage` only asserts that the last row's maximum does not *exceed* the
  apex scope's, so `048-064` would **pass the gate and be false**. The value is re-derived from
  `rfcs/done/`, not copied from the row above it.

**And the derivation again produces an absence.** `check_phase_sequence` takes no publication
state. Measured against `rfcs/destination-sequence.md`: Phases I, II and III are `shipped` and
Phases IV, V and VI are `deferred` naming no RFCs, and `phase_rfc_findings` leaves `deferred`
deliberately unconstrained. Property B reaching five of five changes no phase's state either:
Phase I, which carries B, is already `shipped`, and Phase VI's *"Properties B and C completed"* is
about pointing the corpus and gates outward, which this release does not do.
`governing_scoping_findings` applies only to files under `rfcs/done/` whose `Governing scoping`
field names a Phase — and RFC 065's field names **properties B and E, no phase at all**, so the
move to `done/` creates no obligation on the sequence file. **`rfcs/destination-sequence.md` must
not be touched, and the RFC move does not change that.**

Whether RFC 065 should be added to a phase's `RFCs.` field is a question the gate does not ask and
this plan answers **no**: Phase III's four elements are the input format, the refusal vocabulary,
the exit statuses, and the corpus relation, and RFC 065 is none of them. Naming it there would
make the phase's own text false in order to make the file look complete.

### 6.1 The derived set

| # | Site | Driven by | Patch-release note |
|---|---|---|---|
| 1 | the `0.29.1` **status line** | the input that flips everything else | — |
| 2 | README's four dependency minors | consumer 1, clause 1 | **no-op** — `0.29` already |
| 3 | the **release table**'s new `0.29.1` row | consumer 2, row-set symmetry + lineage | `Carries RFCs` is `001-046, 048-065`, re-derived |
| 4 | the **`What is on crates.io.` paragraph** → `0.29.1` and its row's RFC range | consumer 2, clause 5 | **only if published** |
| 5 | apex **`Last reconciled`** → `0.29.1`, **`This tree`** → `0.29.2`, all seven files | `changelog_marks_released` + RFC 024's strict `>` | `Implemented scope` already moved in the cut commit |
| 6 | `## [0.29.2] — unreleased`, **with its `**Release status:** unreleased` line**; version + 6 pins + 8 lockfiles → `0.29.2` | the placeholder convention | see §6.4 |

Row 4's lead sentence is read by `paragraph_states_newest_published`, which matches
``The newest published version of every Loeres crate is `<version>`,`` as a **prefix**, not as a
substring anywhere in the paragraph. Writing `0.29.1` later in the paragraph does not satisfy it.

### 6.2 Two branches, because publication is separately authorized

**If `0.29.1` is published:** rows 1, 3, 4, 5 and 6. Status line:
`**Release status:** released (tagged <date>, distributed <date>); published to crates.io`. Row 4
**must** move in the same commit as row 1 — `newest_published_version` flips the instant the
status line lands, so the half-done state fails the gate. Row 2 stays a no-op; this is the first
cut at which the published branch does **not** touch the README, and the reason is the minor, not
an oversight.

**If `0.29.1` is distributed but not published:** rows **1, 3, 5 and 6 only**. Status line ends
`; not published to crates.io`, and row 4 keeps naming `0.29.0`. This is `0.27.0`, `0.27.1` and
`0.27.2`'s shape.

**The final `"; "`-separated clause is what `is_published` reads, never a substring** — because
`not published to crates.io` contains `published to crates.io`.

### 6.3 Fixed values, re-measured at execution rather than trusted here

- The release table's `Shipped` cell equals the **`distributed`** date from the status line, which
  `release_table_shipped_is_distributed` compares directly — not the tag date.
- The `Carries RFCs` cell: re-derive from `rfcs/done/`, which will hold **65** files.
- **8** tracked lockfiles — `git ls-files '*Cargo.lock'`.
- The lockfile diff must be **our own version strings only**, categorised by filtering for any
  changed line that is not a version string. `0.29.0` produced 28; expect 28 again.
- `cargo xtask check` real exit `0`, 21 summary lines, no third near-miss. Commit, push, watch CI.

### 6.4 N3 — row 6 carries the status line, and `0.28.0`'s F22 is retracted here

**The defect, reproduced twice.** `cargo xtask release-gate --intended-tag 0.28.1` at `853a115`
and `--intended-tag 0.29.1` at `8a0d824` both FAIL with
``PACKAGE/CLEAN EXTRACTION: `## [0.28.1]`/`## [0.29.1]` heading's first line is not a
`**Release status:**` marker``. `release_gate/package.rs:573` calls
`parse_changelog_release_status` on the candidate version before extracting its section, and the
candidate on `main` is the placeholder. So a placeholder without that line leaves `main` unable to
pass its own release gate until the next cut writes the line in.

**Blast radius.** It reaches **no user, no tag, no artifact and no published crate** — it is
self-healing at the next cut, and both affected windows have closed. It reaches **any developer
who runs `release-gate` on `main`**, which is the one command the project tells them is the
verdict.

**`rfcs/handoffs/release-0.28.0/cut-plan.md` §6.1's F22 entry is retracted, and its measurement
was wrong.** F22 removed a correct step on the strength of two measured precedents — that
`468749b` added `## [0.26.1] — unreleased` and `7405ea6` added `## [0.27.3] — unreleased`,
*"neither with a status line"*. Both files **do** carry the line: `git show 468749b:CHANGELOG.md`
and `git show 7405ea6:CHANGELOG.md` each show `**Release status:** unreleased` directly under the
new placeholder heading. F22 read the **diffs**, where that line appears as a context line with a
leading space rather than a `+` line, because the previous placeholder's byte-identical line was
reused in place. A `+`-line scan therefore cannot see it. **F22 measured the diff and stated a
claim about the file**, and its second sentence — that both forms pass
`parse_changelog_release_status` — is false for the caller that matters.

Required, in the commit that marks F22 retracted: the entry stays in place with a leading
retraction note naming this plan's §6.4, so that a reader of `0.28.0`'s plan cannot cite it again.
Deleting it would destroy the record of how a step was removed, which is the only reason the
pattern is now visible.

## 7. Risks

### 7.1 C1 — the test this release is about cannot run from the published crate

**Measured.** `cargo package -p loeres-cli --list` returns 17 paths, including
`tests/door_chapter.rs` and **no `docs/` entry**. `door_chapter.rs:25` resolves the chapter as
`env!("CARGO_MANIFEST_DIR")/../../docs/src/cli.md`, which in an extracted package points two
levels above the package root. `read_chapter()` panics with the path when the file is absent —
correctly, since fail-closed on a missing chapter was a proof RFC 065 §5 required.

**No gate sees it, and that was searched, not assumed.** `published_metadata.rs`'s packaged-source
assertion compares `src/` files only (`packaged_source_check` filters
`path.starts_with("src/")`), and `release-gate`'s clean extraction is a whole-repository
`git archive` in which `docs/src/cli.md` is present — which is why every gate run in reviews 159
and 160 was green and honest. `door_chapter.rs` is the **only** file under any published crate's
`tests/` that reads `CARGO_MANIFEST_DIR`, so this is new with this release and is not a class the
project has shipped before.

**Blast radius.** It does **not** reach the binary, any public API, `cargo install`, any crate
that depends on `loeres-cli` (a dependency's tests are not built), or `cargo publish`'s own
verification (which builds and does not compile `tests/`; §5 step 3 measures that rather than
trusting it). It **does** reach anyone who downloads or vendors the `loeres-cli` source package
and runs `cargo test` — a distribution packager, or an auditor checking our claims against the
artifact they received.

**That last reader is the uncomfortable one**, and it is the honest reason this is recorded here
rather than fixed quietly: RFC 047's Phase VI is *"the conformance corpus and the gates become
something a user or their auditor can run against the artifact they received"*, and C1 is a small
instance of exactly that gap, in the one assertion this release adds. Phase VI is `deferred`.

**Three ways to close it, and why none is taken now.** Excluding the test from the package removes
the artifact's own evidence and leaves a published `tests/` directory that is missing the test the
release notes describe. Making the test skip when the chapter is absent is the **vacuous-pass
class** this project has spent three releases removing — review 160 §4 records the architect
producing one by accident a day ago — and it would turn a visible failure into an invisible one.
Copying the chapter into the crate contradicts RFC 065 §2's single-source design, which Amendment
1 already had to narrow once. **Recommendation: ship, disclose it in the entry per §3 item 3, and
scope the fix where it belongs** — with Phase VI, or as a small slice that gives the published
crate a self-contained fixture, which is a design question and not a patch-release edit.

### 7.2 §6's derivation is proven on one cut, and this is the second

`0.29.0`'s §7.1 named derivation's failure mode as **missing** steps where copying's is **wrong**
ones. This run produced one addition and one deletion against that table, which is evidence the
enumeration is doing work — and no evidence that it is complete. The check at execution time is
the same: **re-run the enumeration against the tree, then execute**, rather than trusting §6.1.
Three consecutive cuts before `0.29.0` had an incomplete §6 while their §1 held each time.

### 7.3 The probe-B residual ships, disclosed and unfixed

`door_chapter.rs` scans §7 for `loeres::`-prefixed identifiers, so an **unprefixed** trait name
added to §7 — telling a reader to hand-implement a derived trait — is invisible and the suite
passes. Review 160 probe B measured exactly that at exit 0. The scan's shape is the architect's
own instruction, not the implementer's choice. It is not fixed here because every realistic drift
is covered in both directions, the CHANGELOG describes the scan as prefix-based rather than
claiming more, and a CamelCase-in-backticks scan carries false positives — more machinery than a
patch release should add to police a convention. **Carried forward, unscheduled.**

A second residual is irreducible: `TRAITS_SECTION_7_MUST_NAME` is hand-maintained, so an editor
who changes both §7 and the constant passes. `check_rfcs.rs:187`'s own doc comment says nothing
readable from tracked bytes can catch that, and RFC 000 condition (4) places it in the architect's
recorded review — which reviews 159 and 160 are.

### 7.4 The title claims exactly what the release does, and that is a first

*What the door prints, and where it leads* covers S1 and S2, which is the whole user-visible
content. `0.29.0`'s §7.2 had to record a title that understated its release. The risk here is the
opposite and milder: the title sounds like a feature, and the release adds **no** capability — a
reader who installs `0.29.1` expecting new behaviour finds none. `docs/src/development.md:353-355`
already says to read the release's own entry rather than the number, and the entry's first
sentence says the output is *now asserted*, not newly produced.

### 7.5 A patch release that moves an RFC has one on-point precedent

`0.27.1` is the only prior patch release that moved an RFC to `done/`, and `0.27.0`'s plan — the
cut immediately before it — omitted the apex scope step entirely. §4 step 1 bundles the move, the
index row, the apex scope and the heading into one commit **because `cargo xtask check` sees them
together**; splitting them produces an intermediate commit that fails, which is the shape that
tempts an executor to revert the half it does not understand.
