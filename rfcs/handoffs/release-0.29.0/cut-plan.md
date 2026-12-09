# `0.29.0` — cut plan

**Status.** Architect plan, 2026-12-09. Scope authorized in
`rfcs/handoffs/release-0.29.0/scope-and-decision-points.md` §1. Implementation is **Go** on
`e628482` per architect reviews `157` and `158`. **The cut itself, the tag, and publication are the
owner's to authorize and are not authorized yet.**

**Proposed title: *A door whose surface we designed*.** Tag message form, per RFC 028:
`Loeres 0.29.0 — a door whose surface we designed`. The title leads with item A because it is the
only item a user meets; items B and C are described in the entry body, not the title.

**§6 of this plan is derived, not copied — that is item E.** See §6.0 for the derivation and for
the step that copying `0.28.0`'s §6 would have produced wrongly.

## 1. What this release contains

| Item | What it does | User-visible |
|---|---|---|
| **A** | `loeres-cli`'s `cli`, `read`, `solve` modules become private; `pub fn run()` and `pub mod contract` (eleven constants) replace them | **yes — breaking** |
| **B1** | the crates.io paragraph's version clause reads the lead sentence, not any mention (F23) | no |
| **B2** | the root README's vacuous bin-name assertion replaced by a chapter-link assertion (review 155 N4) | no |
| **B3** | RFC 024's gloss on the lineage field no longer reads as a content-audit claim | no |
| **C** | the three phase-state literals defined against each phase's RFC set; `scheduled` gated | no |

**Not in this release**, and each is a decision, not an omission: item **D** (the external design's
crate inventory — downstream of A, and A leaves ED-001 correct); item **E** (executed by this plan);
`device-size-reference`'s missing test target (§6.5 of the scope document — pre-existing,
`publish = false`, no gate sees it); the three carry-forward items the philosophy test ranked below
these.

**No RFC moved.** `rfcs/done/` holds 64 files, highest `064`, and the apex `Implemented scope`
stays `RFCs 001-046, 048-064`. Two RFCs were **amended in place** (024 Amendment 3, 053 Amendment
2), which does not change the scope set.

## 2. Pre-cut state, already verified

`e628482`: version `0.29.0` in all four gated places, `Last reconciled` held at `0.28.0`,
`cargo xtask check` real exit `0` / 21 summary lines, `cargo xtask release-gate` real exit `0`.
Review `158` independently re-measured the seven `Cargo.toml` strings, the apex trio deduped to two
distinct lines, the eight lockfiles' diff as 28 version lines with nothing else, and the sweep.

**Not yet pushed.** `e628482` is local; §4 step 1 pushes it.

## 3. The CHANGELOG entry is incomplete — a pre-cut step, not a cut step

**Measured:** the `## [0.29.0]` entry carries **two** bold-lead paragraphs — the status line and
item A's. **Items B and C have no paragraph at all**, and the heading has **no title**.

`0.25.2`'s entry is the precedent that machinery changes are described even when no library code
moves. So before the cut:

1. **Title the heading:** `## [0.29.0] — <date> — A door whose surface we designed`. The date is
   the day the tag is cut, which `0.28.0` learned the hard way when the cut crossed midnight and
   forced two steps to re-run.
2. **Add a paragraph for B**, naming all three parts: the crates.io paragraph's clause now reads the
   lead sentence rather than any mention of the version (and **say that the old clause passed a
   paragraph whose lead sentence named the wrong version** — that is the defect, and it is more
   useful than naming the function); the root README's bin-name check replaced by one that can
   actually fail; and RFC 024's gloss reworded.
3. **Add a paragraph for C**, stating that the three phase-state literals now have definitions tied
   to each phase's RFC list, that a `scheduled` phase whose RFCs have all landed is now a finding,
   and — honestly — that **no phase's state changes in this release**.
4. **State the gate count**: no new gate; `cargo xtask check` still reports 21 summary lines.

**Do not restate item A's paragraph.** It is already correct and says the breaking change plainly.

## 4. The cut, in order

1. **Push `e628482`** to `origin/main`. Nothing is tagged from an unpushed commit.
2. **Land §3's CHANGELOG completion** as its own commit, then re-run `cargo xtask check` — real
   exit status, captured directly, never read off a pipe.
3. **`cargo xtask release-gate --intended-tag 0.29.0`** on a clean tree. This is the run that
   matters: it validates the intended tag against the workspace version, which is why N1's bump had
   to land first. Record the evidence path.
4. **Tag**: annotated and PGP-signed, message `Loeres 0.29.0 — a door whose surface we designed`.
   Verify the signature and that the tag peels to the intended commit.
5. **Compute the RFC 028 anchor three ways** — SHA-256 of the **uncompressed** tar. The compressed
   digest is **not** expected to reproduce and must not be recorded as the anchor. Ways 2 and 3 must
   agree before the value is used.
6. **Push the tag**, then watch every workflow.

**On watching workflows — the trap that fired in `0.28.0`.** `release-page.yml` is
`workflow_run`-triggered and reports `headBranch main`, so a watcher filtered on the tag matches
nothing and its silence reads as "no run to wait for". **A watcher's silence is a claim about the
query before it is a claim about the world.** Resolve runs by listing them for the pushed revision
and confirming the set is complete, rather than by filtering on a name or branch.

7. **Verify the release page** is live, non-draft, non-prerelease, carries the entry's heading and
   the anchor. `assets: []` is this project's convention — `0.27.2`, `0.27.1` and `0.27.0` all show
   `(none)` — and is **not** a defect.

## 5. Publication — separately authorized, and irreversible

`docs/src/development.md:240-242`: publication is authorized separately from distribution, run by
the architect **and** the project owner. **It is not authorized by this plan and not by the scope
document.**

1. **From the tag, in a detached worktree, never from `main`** — `Cargo.lock` is packaged, so a
   `main` that has moved past the tag ships different bytes under the version the tag names.
2. **Order, six crates, the sixth forced:** `loeres`, `loeres-backend-static`,
   `loeres-backend-std`, `loeres-device`, `loeres-cluster`, **`loeres-cli` last**.
3. **`cargo publish --dry-run -p <crate>` before each real publish** — a dependent's dry-run *is*
   the propagation check for the one before it.
4. **Credentials are not this plan's business.** No step reads, inspects, writes or looks for a
   crates.io token. A credential failure is **reported, and stops** — it is not worked around.
5. **Irreversible.** A published version can be **yanked, never replaced**.
6. **Verify against the registry index**, per crate, not against `cargo`'s own output.
7. **Then exercise the stranger path on the published artifact**: `cargo install loeres-cli` into an
   isolated root outside the workspace, run it on `docs/src/cli.md` §2's problem file, and `diff`
   against that chapter's documented block. Ten of ten lines, or stop. For this release that check
   carries extra weight: item A refactored the binary's entire body into the library.

## 6. The post-release commit — **derived**

### 6.0 The derivation, and the step copying would have gotten wrong

**Method.** Instead of copying `0.28.0`'s §6, enumerate what actually reads publication state, and
let the step list fall out of it.

**Measured entry point.** `xtask/src/checks/doc_currency.rs` calls `newest_published_version`
**exactly once per run** — RFC 060 S2, enforced by a comment at the call site because a second call
would duplicate `is_published`'s fail-closed findings — and threads the value to **exactly two**
consumers:

1. `check_readme_requirements(newest_published, …)` — RFC 060 clause 1, the README's dependency
   minors.
2. `check_release_table(last_reconciled, implemented_scope, newest_published, …)` — which contains
   `release_table_lineage` and `release_table_crates_io_paragraph` (RFC 052 clause 5).

**A third, separate dependency:** `changelog_marks_released` is called on the apex
`last_reconciled`, so moving `Last reconciled` requires that version's entry to be `released`.

**Therefore the derived set is exactly:**

| # | Site | Driven by |
|---|---|---|
| 1 | the `0.29.0` **status line** | the input that flips everything else |
| 2 | **README's four dependency minors** → `"0.29"` | consumer 1, clause 1 — **only if published** |
| 3 | the **release table**'s new `0.29.0` row | consumer 2, `release_table_lineage` + row-set symmetry |
| 4 | the **`What is on crates.io.` paragraph** → `0.29.0` and its row's RFC range | consumer 2, clause 5 — **only if published** |
| 5 | apex **`Last reconciled`** → `0.29.0`, **`This tree`** → `0.29.1`, all seven files | `changelog_marks_released` + RFC 024's strict `>` |
| 6 | `## [0.29.1] — unreleased`; version + **6** pins + **8** lockfiles → `0.29.1` | the placeholder convention |

**What the derivation also produces is an absence, and this is the point of item E.**
`check_phase_sequence` does **not** read publication state. Measured: `rfcs/destination-sequence.md`
has **three** `shipped` phases (I, II, III) and Phases IV–VI are `deferred` naming **no** RFCs. So
**no phase's state changes in this release, and `rfcs/destination-sequence.md` must not be touched
at all.**

`0.28.0`'s §6 step 5 was *"Phase III `State.` → `shipped`, and delete the publication-remains
paragraph"*. **Copying it would have produced a step with nothing to do, against a file that must
stay byte-identical** — and an executor following a plan tends to find something to change. The
derivation says: don't open the file.

### 6.1 Two branches, because publication is separately authorized

**If `0.29.0` is published:** all six rows above.
Status line: `**Release status:** released (tagged <date>, distributed <date>); published to
crates.io`. Rows 2 and 4 **must** move in the same commit — `newest_published_version` flips the
instant row 1 lands, so the half-done state fails the gate.

**If `0.29.0` is distributed but not published:** rows **1, 3, 5 and 6 only**.
Status line ends `; not published to crates.io`. **Rows 2 and 4 must NOT move** — `0.28.0` stays the
newest published version, so README's minors stay `"0.28"` and the crates.io paragraph keeps naming
`0.28.0`. This is `0.27.0`, `0.27.1` and `0.27.2`'s shape, and `0.27.2`'s plan asserted exactly
this prohibition.

**The final `"; "`-separated clause is what `is_published` reads, never a substring** — because
`not published to crates.io` contains `published to crates.io`.

### 6.2 Fixed values, to be re-measured at execution rather than trusted here

- The release table's RFC range: **re-derive from `rfcs/done/`** (currently 64 files, highest
  `064`), not copied from the `0.28.0` row it will sit under.
- The release table's `Shipped` cell equals the **`distributed`** date, not the tagged one.
- **8** tracked lockfiles — `git ls-files '*Cargo.lock'`. `find` returns 18; the other ten are
  untracked archives under `.git-exclude/`.
- The lockfile diff must be **our own version strings only**, categorised by filtering for any
  changed line that is not a version string. `0.28.0` produced 28; expect 28 again.
- `cargo xtask check` real exit `0`, 21 summary lines. Commit, push, watch CI.

## 6.3 Executed — the cut, publication, and the post-release commit — 2026-12-09

**§4, the cut.** CHANGELOG entry completed per §3 (`ec01888`).
`cargo xtask release-gate --intended-tag 0.29.0` **real exit `0`**, evidence at
`.git-exclude/release-evidence/ec01888…-v0.29.0` — the first gate run on this release with the
intended tag, which §7.4 said was the one that counts. Tag `0.29.0` annotated and PGP-signed,
`Good signature` (RSA key ending `9A34`), peels to `ec01888`, message
`Loeres 0.29.0 — a door whose surface we designed`. Release page live, non-draft, non-prerelease,
carrying the entry heading and the anchor; `assets: 0`, which is this project's convention.
All five workflows green for `ec01888`: `ci`, `msrv`, `no-std`, `release` `48301372554`, and
`release page` `48301912475`.

**§4 step 6's trap did not fire, because the plan's instruction was followed.** Runs were resolved
by listing them for the revision, not by filtering: `release` reports `br=0.29.0` and
`release page` reports `br=main` under `ev=workflow_run`, exactly as the plan warned, and the set
of five was confirmed complete rather than inferred.

**The anchor: `8fce371d2c51e222637c0e8c0f7be1e3ba187162a6e9f06d80c5b669cc254d9b`** (uncompressed
tar). This build's compressed bytes: `4c6dd2f04e1800ba4008c67f93f0fab673c38fbc27a516f6ef49a1400f30e08d`,
not expected to reproduce.

**My first third way was wrong, and the mistake is worth keeping.** I ran
`git archive --format=tar --prefix=loeres-v0.29.0/ 0.29.0 | sha256sum` and got
`c962d842…`, disagreeing with the gate's value. The prefix was my own invention: the gate runs
`git archive --format=tar.gz --output=… <revision>` with **no `--prefix`**
(`xtask/src/checks/release_gate/package.rs`). With the documented command — the one the release
notes hand a consumer, `git archive --format=tar 0.29.0 | sha256sum` — all three ways agree.
**And the code already said not to do what I did:** that function's comment states the anchor is
computed from the archive the gate itself produced, *"never from a second `git archive` run, which
would identify a tree rather than the shipped file."* A re-archive is a cross-check; the gate's
recorded value is the source of truth. The useful by-product is that the consumer-facing
reproduction command in `RELEASE_NOTES.md` was itself verified, not just the digest.

**§5, publication.** Six crates live at `0.29.0`, `yanked: false`, in §5 step 2's forced order, from
a detached worktree at the tag. Propagation **measured** at each hop by the dependents' own
dry-runs — `Downloaded loeres v0.29.0`, `loeres-backend-std v0.29.0`, `loeres-cluster v0.29.0` —
so `loeres-cli`'s dry-run resolved on the first attempt and step 2's "treat a resolution failure as
not yet propagated" branch was never needed. Verified per crate against `index.crates.io`, not
against `cargo`'s own output. No credential was read, inspected, written or looked for.

**§5 step 7, twice, because item A moved the binary's whole body into the library.**
`cargo install loeres-cli` from the registry into an isolated root outside the workspace:
executable `loeres`, and `docs/src/cli.md`'s documented block reproduced **10 of 10 lines identical
by `diff`**, real exit `0`. Then the published *API*: a probe crate depending on
`loeres-cli = "0.29"` **from the registry** compiles `loeres_cli::contract::EXIT_SOLVED` and fails
on `use loeres_cli::read::read;` with `error[E0603]: module 'read' is private`. **The breaking
change reached users, not only the tree** — which no gate in this repository can assert.

**§6, the post-release commit** (`ff5109b`). The enumeration was **re-run before executing**, per
§7.1: `newest_published_version` is called once and threaded to exactly two consumers
(`check_readme_requirements`, `check_release_table`), with `changelog_marks_released` on the apex
`last_reconciled` as the third, separate dependency. All six derived rows applied, published
branch. `cargo xtask check` **real exit `0`**, 21 summary lines, **18 files**. Lockfile diff: **28**
version lines on our own crates, categorised by filtering for any changed line that is not a
version string — which returned nothing.

**The derivation beat copying on exactly the case that failed last time, and its absence held.**
`0.28.0`'s §6 **omitted** the `What is on crates.io.` paragraph, which cost a failed gate run and
became that plan's F20; here it was row 4 of the derived table and landed with the status line it
depends on. And `check_phase_sequence` takes no publication state, so **no phase state changed and
`rfcs/destination-sequence.md` was never opened** — confirmed by `git status` on that path
returning nothing. Copying `0.28.0`'s §6 step 5 would have opened it to do nothing.

**§7.1's own failure mode did not materialise, but one use proves little.** No missing step has
surfaced; the enumeration being bounded by a measurement is what makes that claim checkable rather
than hopeful, and the next cut should re-run it rather than copy this table.

## 7. Risks

### 7.1 This plan's own §6 is the first use of a method, and its failure mode is a missing step

Three consecutive cuts had an incomplete §6 while §1 held each time. §6.0's derivation is the
remedy, and it is **unproven** — this is its first use. Its specific failure mode is different from
copying's: copying produces **wrong** steps, derivation produces **missing** ones if the enumeration
is incomplete. The enumeration above is bounded by a measurement (`newest_published_version` has
exactly two consumers, plus `changelog_marks_released`), so the check at execution time is to
**re-run that enumeration** rather than to trust the table.

### 7.2 The title claims less than the release does, deliberately

*A door whose surface we designed* covers item A and says nothing about B or C. That is correct —
item A is the only item a user meets — but it means the title understates a release that also fixes
two vacuous assertions. **The entry body carries B and C (§3), and that is where a reader is sent.**
`docs/src/development.md:349-361` already says the version signals nothing and the entry is what to
read.

### 7.3 Item A's blast radius is a user we cannot see

`loeres_cli::read` and `loeres_cli::solve` were public for the lifetime of exactly one release. If a
third party took them in those days, `0.29.0` breaks them with no deprecation period. Pre-`1.0` the
minor is the compatibility unit and `development.md:343` puts this in the right position, but the
honest statement is that **we are choosing a clean boundary over a hypothetical dependent**, and
the CHANGELOG says so in those terms.

### 7.4 `release-gate` has run twice already, and neither run was the one that counts

`e628482`'s `release-gate` ran **without** `--intended-tag`. §4 step 3's run is the first with it,
and the first on the completed CHANGELOG entry. The earlier evidence directories
(`…-v0.28.1`, `…-v0.29.0`) are **superseded**, and the `v0.28.1` one is misleading by its name
alone — it records a gate run at a version this release will never carry.

### 7.5 `scheduled` is now gated, and no phase currently uses it

Item C's `scheduled` branch is live and **unexercised by the real tree** — Phase III shipped, and
IV–VI are `deferred` naming no RFCs. Its proof is a constructed case (review `157` N2 records that
the architect's handoff wrongly claimed otherwise). The first real use will be the next phase the
owner authorizes, and that is when the branch is first tested against real data.

### 7.6 Publication is not authorized, and the title presumes nothing about it

Unlike `0.28.0`, this release's title makes no claim about reach, so a decision to distribute
without publishing leaves nothing in the product overstated. §6.1's second branch exists for
exactly that case and is the cheaper path if publication is deferred.
