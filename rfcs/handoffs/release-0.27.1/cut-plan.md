# Release 0.27.1 — cut plan

**From.** architect. **Date.** 2026-12-06. **Authorized by the owner on 2026-12-06 ("Yes.")**, on
the sequencing recommendation that `0.27.1` is cut before the next release is scoped.

**Lead RFC.** `rfcs/accepted/063-claims-held-where-they-are-made.md` (Accepted, Amendments 1-3),
implemented at `44cb87a`, accepted by architect review 150.
**Release title.** *Claims held where they are made* — the lead RFC's own title in sentence case.
**Base.** `bc2820d` (`main`, clean, 21 PASS, CI green).

**This is a patch.** No public API change: review 150 confirmed the only published-crate file the
slice touched is `crates/loeres/src/access/tests.rs`, declared `#[cfg(test)] mod tests;` at
`crates/loeres/src/access.rs:26`, so it compiles out of the library entirely.

## 0. How this plan differs from its predecessor, deliberately

`release-0.27.0/cut-plan.md` §7.1 closes with an instruction to its successor: *"The next cut plan
should carry its step list as measured expectations too, not only its position facts."* Four of that
plan's steps were wrong at execution against ten §1 facts that all held — **§1 was measured, §6 and
§7 were written.**

So every step below carries the measurement that establishes its precondition, taken on `bc2820d`
before the step was written. Steps marked **(check)** produce no edit and must not be skipped.
**Any disagreement between this file and the tree at execution is this file's error**, to be
corrected here before proceeding.

## 1. Measured facts — `bc2820d`, 2026-12-06

| # | Fact | How measured |
|---|---|---|
| F1 | Workspace version is **already `0.27.1`**, with **5** internal pins at `0.27.1` and **0** at `0.27.0` | `Cargo.toml:35`, `[workspace.dependencies]` grep |
| F2 | **8** tracked lockfiles | `git ls-files '*Cargo.lock'` |
| F3 | All **7** apex docs: `This tree` **0.27.1**, `Last reconciled` **0.27.0**, `Implemented scope` **048-062** | per-file grep |
| F4 | The CHANGELOG placeholder `## [0.27.1] — unreleased` has a **body of exactly 1 line** — the status line. **The body is empty** | `awk` between headings |
| F5 | RFC 063 carries **3** amendment headings: `0.1`, `0.2`, `0.3` | `grep -cE '^## 0\.[0-9]+'` |
| F6 | **One** tracked markdown **link** to `accepted/063-`: `rfcs/README.md:28`. The handoff's `:4` reference is a **plain code span**, not a link | `grep -rn 'accepted/063-'` |
| F7 | `rfcs/accepted/` holds **047** (destination RFC, stays) and **063**. Highest in `done/` is **062** | `ls` |
| F8 | `cargo-deny 0.20.2` present | `cargo deny --version` |
| F9 | Current-facing markdown: **143** files; `rfcs/done/`: **62**; total **205**, equal to `git ls-files '*.md'`. **Measured before this plan existed — adding it makes 144/206, and the cut adds more.** Context for S3's coverage, **not** a step precondition; step 1 must not fail on it | walk + `git ls-files` |

### 1.1 A defect found while measuring F6, and fixed before the cut

`rfcs/README.md:28` contained **two literal `{B}` placeholders** — `` `max{B}Qᵢᵢ{B} = 1` `` — leaked
from the architect's own generation script, which mixed f-strings with plain strings when writing
RFC 063's index row. They were pushed to `main` and **passed 21 PASS and CI**, because no gate looks
for stray brace placeholders. Fixed here to `` `max\|Qᵢᵢ\| = 1` ``; **0** remain in tracked
markdown. Every other `{…}` hit in the tree is a legitimate command placeholder in a handoff
(`{TAG}`, `{commit}`, `{GITHUB_REF_NAME}`).

Two things this says, both worth recording rather than just fixing. First, **S3 would not have
caught it**: the row's cell count was correct, which is the §4 non-goal RFC 063 §0.1 already
records — the check asserts cells, not inline content. Second, it is the **third** defect this
cycle introduced by generating tracked prose programmatically rather than writing it, and the first
to reach `main`. A candidate for the next scope: nothing asserts that tracked markdown contains no
unresolved template placeholder, and the cost would be one assertion over the same
`collect_md` traversal S3 already uses.

**Closed 2026-12-13, and the cost stated above was wrong.** Measured at that date: the tree
holds 37 brace-identifier tokens and **every one is legitimate**, shape-identical to the two
`{B}` this section fixed — so no rule on shape both catches the defect, which sat *inside* a
code span, and spares correct documents, and a rule keyed on which names are allowed is the
phrase list property G condemns. The item was closed rather than deferred because nothing is
owed: zero live instances, and `cargo package --list` shows **no `rfcs/` or `docs/` file ships
in any package**, so no user could ever meet it. The one document every user receives, the root
`README.md`, has its substitution-prone region asserted against compiled, tested code. See
`rfcs/handoffs/post-0.30.2-scope/philosophy-test.md`. **This forward is discharged; a later
scope document should not rediscover it.**

## 2. What this release contains

RFC 063's four slices, implemented at `44cb87a`:

- **S3** — `doc-currency` asserts that a markdown table renders the cells it writes, over
  current-facing markdown, reusing `link_audit::collect_md`. No new gate; the suite stays at **20
  named gates**.
- **S1** — the release page's "distributed and never published" count is deleted, with
  `unpublished_released_count` and its four tests removed as dead, and a guard test against silent
  reintroduction.
- **S2** — the symmetry-coverage invariant moves out of `#[cfg(test)]` into `conformance`'s run
  path, ANDed into the verdict.
- **S4** — architect review 149's three corrections, including N1's crossover formula fixed **and**
  newly exercised at `max|Qᵢᵢ| ≠ 1`, where the wrong formula differs by exactly `√max`.

## 3. The cut, in order — each step with the measurement that licenses it

1. **(check)** Re-derive §1's whole table. Disagreement is this file's error.
2. Move `rfcs/accepted/063-claims-held-where-they-are-made.md` to `rfcs/done/`. Status becomes:
   `**Status.** Implemented (v0.27.1). Amendments 1-3 were made while Accepted, under RFC 000's in-place-amendment rule.`
   **(check)** F5 measured **3** amendment headings, so the range form `Amendments 1-3` is required
   and is one `check_rfcs.rs` pins. Re-assert the heading count equals 3 and each ordinal is
   present. The trailing period after `(v0.27.1)` is **sentence punctuation before the amendment
   clause**, matching RFCs 058-061; a zero-amendment RFC takes none (RFC 000:265-271) — `0.27.0`
   §6.1 resolved this conflict by reading both sources rather than by precedence.
3. Update RFC 063's row in `rfcs/README.md`: path `accepted/` → `done/`, status field →
   `Implemented (v0.27.1)` (**no trailing period in the index field**).
   **(check)** F6 says this is the **only** markdown link to repoint. Leave the handoff's `:4` plain
   code span naming `rfcs/accepted/063-…` **unchanged** — that is the established practice of RFCs
   058/059/060's handoffs, it never breaks, and the historical path stays accurate.
4. **(check)** Confirm no tracked document still **links** to `rfcs/accepted/063-`. `check-rfcs`
   reports BROKEN LINK; links from inside `rfcs/` need `../`-relative paths, not the `](handoffs/…)`
   form only `rfcs/README.md` can use.
5. **(check) No version bump and no relock.** F1 measured the workspace and all 5 pins already at
   `0.27.1`, because `0.27.0`'s post-release commit opened this patch. This is the step `0.27.0`'s
   §6 items 6-7 performed and this cut must **not**: re-assert F1 rather than editing, and assert
   `git status --porcelain` shows no lockfile change.
6. Set `Implemented scope: **RFCs 001-046, 048-063**.` in all **7** apex docs. F3 measured
   **048-062**. **Leave `This tree` at `0.27.1` and `Last reconciled` at `0.27.0`.**
   **(check)** This is §6.1 item 1 — the step `0.27.0`'s plan omitted, which would have shipped a
   tree calling its own lead RFC unimplemented. Assert the three fields byte-identical across all
   seven via `sort -u` returning one line each.
7. Rename `## [0.27.1] — unreleased` to `## [0.27.1] — 2026-12-06 — Claims held where they are made`,
   keeping `**Release status:** unreleased` until §4. **Write the body** — F4 measured it **empty**,
   which is the defect `0.27.0` hit at execution. The body states what a reader needs: that the
   release changes no library behaviour, that its one user-visible fix is a book page whose accuracy
   table rendered as literal pipes, and that the suite stays at 20 named gates.
   **(check)** Exactly one `## [0.27.1]` heading; the body is more than the status line.
8. **(check)** `cargo deny fetch all`, then `cargo xtask check` — **exit 0 and 21 PASS lines**,
   gated on the exit status directly, never through a pipe. `supply-chain` reads the crates.io index
   and the advisory database, so a local PASS is only as current as those are (§6.1 item 2: a stale
   index passed locally while `ci` failed `3e95fc0` on a yanked `pin-project-lite`).
9. Commit. **(check)** Tree clean, or step 10 refuses.
10. **(check)** `cargo xtask release-gate --intended-tag 0.27.1`, exit status asserted.
11. **(check)** Recompute the RFC 028 archive anchor **by hand, three ways** — archive bytes,
    `gunzip -c <archive> | sha256sum`, and `git archive --format=tar <rev> | sha256sum`. The last
    two must agree, and that value is what the page states. Deliberately not automated (RFC 045 §4).
12. **(check)** Read the rendered `RELEASE_NOTES.md` **before** tagging. `render_release_notes`
    copies the CHANGELOG entry verbatim, so a deictic self-reference that reads correctly in the
    CHANGELOG is wrong on the page — a defect only a hand-read has ever caught.
13. Tag `0.27.1`, **annotated and signed**, message `Loeres 0.27.1 — claims held where they are made`.
    **(check)** The tag peels to the intended revision.
14. Push the tag.
15. **(check)** Watch `ci`, `msrv`, `no-std` and the tagged `release-gate` job to **`completed` /
    `success`**, then the release-page job. Only then is the page a fact. `watch-runs` depends on
    `gh run list --commit`, measured lagging past six minutes against its 120s window, so **a
    "never registered" FAIL is a claim about the query before it is a claim about the world**;
    cross-check with `gh run list --workflow <name>.yml` on the **full 40-character SHA from
    `git rev-parse`**, never a hand-typed one.

## 4. The post-release commit

Runs only after §3 step 15 is green.

1. CHANGELOG `0.27.1` status → `released (tagged 2026-12-06, distributed <date>); not published to
   crates.io`. **(check)** The publication clause is **mandatory in both directions** — §7.1
   measured `doc-currency` refusing its omission by name. `not published to crates.io` *contains*
   `published to crates.io`, which is why the check reads the final clause (`CHANGELOG.md:662`).
2. Add the release-table row to `docs/src/specifications.md`:
   `` | `0.27.1` | <distributed date> | 001-046, 048-063 | ``.
   **(check)** The `Shipped` cell must equal the CHANGELOG's **`distributed`** date, and the range
   must be re-derived from what is in `done/`, not copied from this file.
3. Apex `Last reconciled repository release` → `0.27.1` in all 7 files, and `This tree` → `0.27.2`
   **in the same commit** — RFC 024's inequality is strict, so `doc-currency` fails if `This tree`
   does not exceed `Last reconciled`.
4. **README's 4 dependency minors stay at `"0.27"`.** `newest_published_version` reads the
   CHANGELOG, and `0.27.0` is published at minor `0.27`; a `0.27.1` that is distributed and not
   published does not move the expected minor. **(check)** Assert the four sites still read `"0.27"`
   and that `doc-currency` passes — do **not** edit them.
5. Open the next placeholder `## [0.27.2] — unreleased`, workspace version and 5 pins to `0.27.2`,
   relock all 8 lockfiles. **(check)** The lockfile diff must be **only our own version strings**,
   zero third-party movement — the shape `0.24.2`, `0.25.0` and `0.27.0` all produced.
6. **(check)** `cargo xtask check` exit 0, 21 PASS. Commit, push, watch CI.

## 5. Risks

- **Publication is not part of this plan.** Whether `0.27.1` goes to crates.io is a separate owner
  authorization, as RFC 021 §7 and `docs/src/development.md:238-242` require. The CHANGELOG records
  `not published` until it happens.
- **The step list is the weak section, historically.** Four of `0.27.0`'s were wrong; six were
  missing from its §6 and recovered only by reading `0.26.0`'s. This plan's §3 was built by reading
  `release-0.27.0/cut-plan.md` §6, §6.1, §7 and §7.1 in full and re-measuring each precondition —
  not from recollection. It is still the section most likely to be wrong.
- **A3.2 is open and ships.** S2's gate-path detector has no proof it fires. It is harmless at this
  cut — the surviving `#[cfg(test)]` assertion still catches a real corpus violation — but the gate
  path alone is unproven, and `0.27.1` ships that state. Recorded in RFC 063 A3.2 for the next slice
  touching `conformance.rs`, not as a blocker here.
