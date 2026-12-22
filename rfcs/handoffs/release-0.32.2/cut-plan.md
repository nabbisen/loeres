# Cut plan — `0.32.2`

**Architect, 2026-12-22.** Derived at `3d6baf8`. **Every figure in §1 and §6 was measured, and §6
was simulated end to end in a detached worktree before this file was written** — `cargo xtask
check` real exit `0`, PASS, 21 gate lines, 2 near-miss, 0 `DEFERRAL` on the complete simulated
post-release commit.

## 0. How this plan differs from `0.32.1`'s, deliberately

**Four differences. Three are new rows; the fourth is a correction to a claim this architect made
to the owner.**

**0.1 — The cut commit carries rows of its own, which `0.32.1`'s did not.** RFC 074 is implemented
by this release, and RFCs 071 and 072 both moved to `rfcs/done/` **in the cut commit itself** —
`git describe` confirms each move commit *is* the tagged commit. `Implemented scope` is derived
from `rfcs/done/`'s filenames (`implemented_scope_at`), so the move changes all seven apex blocks
in the same commit. §4 step 1 is therefore five edits, not one, and **one of the five is held by no
gate** — see §7.1.

**0.2 — §6 gains a row `0.32.1` could not have had.** `## [0.32.2]` needs a `[0.32.2]:` link
definition, because the changelog-link gate ships *in this release*. A release has never before had
to satisfy a check it introduced. **Surfaced by the simulation, not reasoned.**

**0.3 — §6's register row is 14 cells, not 15.** `D11` was retired on 2026-12-21 under rule 6.
**Measured**, not carried: `grep -cE '^\| D[0-9]+ \|'` returns 14, and all 14 `Confirmed` cells read
``post-`0.32.1` ``.

**0.4 — A false precedent this architect reported, corrected here.** I told the owner that `0.30.2`
was *"published 2026-12-12 with the same shape"* — zero `crates/` changes — and used it to argue
that publishing `0.32.2` would repeat an accepted precedent. **`0.30.2` was not published.** Its
own status line reads *"released (tagged 2026-12-12, distributed 2026-12-12); **not published to
crates.io**"*, one of **nine** entries carrying that clause. I had read the release table in
`docs/src/specifications.md`, which lists releases, not publications. **This project has never
published a version whose crate source did not change**, and `0.30.2` — its only prior release with
zero `crates/` changes — is the precedent for *not* publishing. §5 and §8 decision 1 follow from
the corrected measurement.

## 1. Measured facts — `3d6baf8`, 2026-12-22

| fact | value |
|---|---|
| workspace version | `0.32.2`; **7** occurrences in `Cargo.toml` |
| **files changed under `crates/` since `0.32.1`** | **0** — and the `Cargo.toml` diff is the version bump alone |
| newest released | `0.32.1`, tagged and distributed 2026-12-21, published |
| newest published | `0.32.1`, `yanked=false` — read from the sparse index for `loeres` and `loeres-cli`, the first and last of `PUBLISHED_CRATES` |
| `cargo xtask check` | real exit **0**, 21 gate lines, 2 near-miss, **0** `DEFERRAL` |
| `cargo test --workspace --all-features` | **1072** passed, **18** result lines, **0** `FAILED` |
| `cargo fmt` / `clippy -D warnings` | real exit **0** / real exit **0** |
| register | **14** rows, all `Confirmed` ``post-`0.32.1` `` |
| tags | **65**, none at `HEAD` |
| `D12` | **19** non-table lines over 100 characters, longest **129** |
| apex `This tree` / `Last reconciled` | `0.32.2` / `0.32.1`, all seven |
| `Implemented scope` | RFCs `001-046, 048-068, 071-072` |

## 2. What this release contains

**Five corrections and one register retirement. No public API, printed output or exit status
changes — and no crate source change at all**, which is the basis for the patch number and the
subject of §5.

- The release page stops publishing a digest of a file nobody can download.
- Two installable versions (`0.7.2`, `0.8.0`) gained the entries this file's own first sentence
  promised; `0.10.2` is marked a withdrawn candidate.
- All 34 changelog version links were dead; a gate now holds them, including the duplicate-
  definition case CommonMark resolves to the first and the old code resolved to the last.
- `docs/src/specifications.md` now states what a version number meant before 2026-12-19.
- RFC 074's citation gate: a line number cited into a current-facing prose document now fails
  `doc-currency`, with a five-row registry of permitted uses.
- `D11` retired under rule 6, its closing release named in the entry.

## 3. Before the cut: the `CHANGELOG.md` entry

**Written and on `main` already**, except its date. The body carries a disclosure paragraph —
*"No crate source changed in this version"* — which states the measured fact and **points at the
release status line rather than asserting a publication**, because §8 decision 1 is not yet made.
**Re-measure `D12` after the heading is dated**: 19, longest 129.

The status line stays `unreleased` in the cut commit and becomes §6 row 1 afterwards.
`render_release_notes` drops the status line from the page, so the dated heading is what a reader
sees.

## 4. The cut, in order

1. **The cut commit — five edits.** Each was applied in the simulation and the gate named the next
   until none was left:
   1. `git mv rfcs/accepted/074-…md rfcs/done/074-…md`.
   2. RFC 074's **Status line** → `Implemented (v0.32.2).`, the form 071 and 072 use. `done`
      requires exactly `Implemented` (`status_matches_folder`), and the finding is masked until
      edit 4's index entry is fixed — it appeared only on the second pass.
   3. **Seven apex `Implemented scope` fields** → `RFCs 001-046, 048-068, 071-072, 074`. The
      expected string is the gate's own, quoted from its finding.
   4. **`rfcs/README.md`'s RFC 074 row**, in three parts: the link path `accepted/…` → `done/…`
      (named by both `check-rfcs` and `link-audit`), the **status cell** (named by `doc-currency`
      as `RFC INDEX STATUS`), and **the move from the accepted table to the done table — which no
      gate holds**, see §7.1.
   5. **The dated heading**, `## [0.32.2] — <date> — <title>`. Re-measure `D12`.
2. `cargo xtask check` — real exit `0`, read directly, never from a printed line. Then
   `cargo test --workspace --all-features`, `fmt`, `clippy -D warnings`.
3. **Commit.** Before `release-gate`, which refuses a tree with uncommitted tracked changes.
4. `cargo xtask release-gate --intended-tag 0.32.2` on the clean tree — real exit `0`. **This step
   also proves step 1.5 was done**, because the gate refuses an undated heading.
5. **Push, and confirm CI** by job name: `ci/gates`, `ci/lint`, `ci/check-test`, `msrv`, `no-std`,
   and `published-identity`, the last only because the push touches `CHANGELOG.md`.
   **Use `git rev-parse` for every SHA passed to `gh run list`** — a short SHA returns zero runs,
   indistinguishable from CI not having started.
6. **Tag** — the architect's and the owner's, never the implementer's. Signed, at the cut commit.
   **Verify by exit status**: `git tag -v 0.32.2` real exit `0`, not the presence of a
   *"Good signature"* line.
7. **Distribute — push the tag.** Separately dated and separately authorized, because pushing the
   tag publishes a release page.

## 5. Publication — §8 decision 1, and the recommendation is not to

Publication is authorized separately (RFC 021 §7), run by the architect and the owner; no workflow
publishes, and **a published version can be yanked, never replaced**.

**Recommendation: tag and distribute `0.32.2`, and do not publish it to crates.io** — the status
line reading `released (tagged <d>, distributed <d>); not published to crates.io`. The reasons are
measured, not stylistic:

- **`crates/` is unchanged, every line.** Six crates would go to crates.io differing only in a
  version number. A user meets that by typing `cargo update` or `cargo install`, which is the reach
  P5 ranks highest, and they would receive a version that fixes nothing.
- **The corrections do not need a publication to reach anyone.** No workflow builds or deploys the
  book — `README.md` points a reader at `docs/src/` in the repository — so all five corrections are
  live the moment the cut commit is on `main`. The one exception is the release-page digest fix,
  which the tag and the page exercise.
- **The precedent is `0.30.2`**, this project's only prior release with zero `crates/` changes:
  tagged, distributed, **not published**. Eight other entries carry the same clause.

**If publication is authorized anyway**, it is six crates in `PUBLISHED_CRATES` order with
`loeres-cli` last, from a detached worktree at the tag, never the working tree; twelve digests, two
per crate, each package digest compared against the sparse index's own `cksum` before §6 row 7 is
written. **If `cargo publish` fails for a missing token, that is reported, not worked around.**

## 6. The post-release commit — derived, then simulated

### 6.0 Method

Apply row 1 alone, let the gate name the rest, then apply the whole set and run the real gate until
it passes. **Row 1 alone produced four findings** — rows 3, 7, 8 and the release table's pair.
**Result on the complete set: real exit `0`, PASS, 21 gate lines, 2 near-miss, 0 `DEFERRAL`.**
Worktree removed; `main` confirmed clean; tags back to **65**.

### 6.1 The derived set — nine live rows

| # | site | driven by | measured note |
|---:|---|---|---|
| 1 | the `0.32.2` **status line** | the input every other row reads | applied alone, it produced **four** findings. **The publication clause is §8 decision 1**, and the final `"; "`-separated clause is what `is_published` reads, never a substring — `not published to crates.io` contains `published to crates.io` |
| 2 | ~~README's four dependency minors~~ | — | **DEAD this cycle.** A patch does not move the minor. **No README dependency finding in any simulation pass** |
| 3 | the **release table**'s new `0.32.2` row | `check_release_table` | `0.32.2`, the distributed date, and **`001-046, 048-068, 071-072, 074`** — the RFC list **changes this cycle**, unlike `0.32.1`'s, because RFC 074 moves to `done/` |
| 4 | the **`What is on crates.io.` paragraph** | `check_release_table` clause 5 | version and RFC list are gated; **the date is not**. If §8 decision 1 is not to publish, this paragraph still names `0.32.1` — **re-derive it, do not copy this row** |
| 5 | apex **`Last reconciled`** → `0.32.2`, **`This tree`** → `0.32.3`, **all seven** | `changelog_marks_released` + RFC 024's strict `>` | the gate rejects equality unconditionally |
| 6 | version + **six** pins → `0.32.3`, **and the eight lockfiles** | `docs/src/development.md` §"Every version bump takes **eight** lockfile updates" | **8 of 8 changed**, measured. Run the eight commands **literally, one per line** — in zsh an unquoted variable is one word and a loop over them silently updates nothing |
| 7 | the **`**Published artifact identity.**`** block | RFC 066 S1 | `check` validates **structure**, not digests. **Owed only if §8 decision 1 authorizes publication**; the simulation used placeholder digests to prove the structure |
| 8 | **`rfcs/handoffs/post-0.32.2-scope/scope-and-decision-points.md`**, naming **every** register row | `check_deferral_register_confirmed_this_cycle` | surfaced as `DEFERRAL: …post-0.32.1-scope… names 0.32.1, older than the newest released version 0.32.2`. **This is architect work, not an edit** — see §7.4 |
| 9 | **14** `Confirmed` cells → ``post-`0.32.2` `` | the same check | **14**, measured |
| 10 | **`[0.32.2]:` link definition** in `CHANGELOG.md` | `changelog_version_link_findings` | **new this cycle** — §0.2. Its final clause requires the tag to exist, so this row follows §4 step 6, never precedes it; proven by creating a throwaway lightweight tag, re-running to real exit `0`, then deleting it and confirming 65 tags |

### 6.2 Values to re-measure at execution, not trust from here

`D12`; the lockfile count; the tag count; the twelve digests and the cargo version **if** §5 is
authorized; the register's 14 closure checks for row 8's content; and the distributed and published
dates, **which are JST and must agree across `CHANGELOG.md` and `docs/src/specifications.md`**.

## 7. Risks

1. **Step 1.4's table move is held by no gate.** Measured: a row with an `Implemented` status left
   in the accepted table passes `check-rfcs` and `doc-currency` both, real exit `0` each. It is a
   convention, and conventions in this project have been applied a fraction of the way before.
2. **The publication date is ungated in both documents.** Carried from `0.32.1` §7.1 and still
   true; row 4's date is set by hand.
3. **Row 7's digests cannot be known before publication**, so the post-release commit cannot be
   fully prepared in advance. Unchanged every cycle — and moot if §8 decision 1 is not to publish.
4. **Row 8 is a document, not a cell.** Re-confirming 14 rows means re-reading 14 closure checks
   and writing a scope document that names each. It is the largest single piece of work in this
   cycle and it lands *after* the tag, where there is no gate pressure to hurry — but rule 5
   escalates a row that goes two cycles without re-confirmation.
5. **RFC 073 remains `Accepted` with `D16` holding its §4.** No gate objects. Carried, unanswered,
   and not this plan's to answer.

## 8. Decision points for the owner

1. **Is `0.32.2` published to crates.io?** **Cost of publishing:** six crates differing from
   `0.32.1` only in a version number reach every user who types `cargo update`, and publication
   cannot be undone, only yanked. **Cost of not publishing:** `cargo install loeres-cli` keeps
   installing `0.32.1` — which is accurate, since nothing it installs changed — and the tree's
   manifest reads a version crates.io does not carry, as it already did for `0.30.2`, `0.27.2` and
   `0.27.1`. **Recommended: do not publish**, per §5.
2. **The tag and the distribution push** (§4 steps 6 and 7), each authorized separately, because
   each is irreversible in a different way: a pushed tag publishes a release page.
3. **Whether `0.32.2` is cut at all.** Already authorized in substance — this plan exists because
   the owner authorized its preparation — but the cut has not been authorized, and §5's measurement
   is new information since that authorization.
