# Release 0.27.2 — cut plan

**From.** architect. **Date.** 2026-12-07. **Authorized by the owner on 2026-12-07
("Authorized on cutting 0.27.2."),** over the architect's standing recommendation to wait for a
user-visible change. That recommendation is withdrawn; §5.1 records what it was and why cutting
now is sound rather than merely permitted.

**No lead RFC.** This release implements none. `rfcs/accepted/` holds only
`047-the-state-worth-aiming-at.md`, the destination RFC, which stays. So the three steps that
dominate every recent cut — move the lead RFC to `rfcs/done/`, repoint its index link, re-assert
no stale link remains — **do not exist here**, and the release title is not an RFC title. The only
other release that moved nothing into `rfcs/done/` is `0.20.1`, a **withdrawn candidate** that was
never a finished release (`CHANGELOG.md:20-22`); measured across every tag. `0.27.2` is therefore
the first finished release of this repository with no RFC in it.

**Release title.** *A phase claim read in the other direction, and three crates that forbid unsafe*
— written for this release, there being no RFC title to take. *The other direction*, not *both
directions*: the pre-existing direction is checked only for phases claiming `shipped`, so the pair
is not symmetric and a title saying it was would be this project's own named defect class.
**Base.** `6511657` (`main`, clean, 21 PASS, CI green on `ci`, `msrv` and `no-std`).
**Record.** `rfcs/handoffs/release-0.27.2/scope-and-decision-points.md` and
`rfcs/handoffs/release-0.27.2/implementation-handoff.md`; implemented at `20c6d5e`, accepted by
architect review 151 (Go), with the architect's own three corrections landed at `6511657`.

**This is a patch.** No public API change. The only published-crate files the slice touched are
three `lib.rs` files, each gaining exactly one line — `#![forbid(unsafe_code)]`, a crate-level lint
attribute that constrains the crate's own source and binds nothing a caller compiles.

## 0. How this plan differs from its predecessor, deliberately

`release-0.27.1/cut-plan.md` §0 adopted the rule that every step carries the measurement that
licenses it, taken on the base revision before the step was written. That cut executed with **zero
wrong steps**, the first in three, so the rule is kept verbatim. What changes is the step list:
§3 **drops three steps** and converts one edit into a check, because nothing moved into
`rfcs/done/`. Steps marked **(check)** produce no edit and must not be skipped. **Any disagreement
between this file and the tree at execution is this file's error**, to be corrected here before
proceeding.

## 1. Measured facts — `6511657`, 2026-12-07

| # | Fact | How measured |
|---|---|---|
| F1 | Workspace version is **already `0.27.2`**, with **5** internal pins at `0.27.2` and **0** at `0.27.1` | `Cargo.toml:35`, `Cargo.toml:44-48` |
| F2 | **8** tracked lockfiles | `git ls-files '*Cargo.lock'` |
| F3 | All **7** apex docs: `This tree` **0.27.2**, `Last reconciled repository release` **0.27.1**, `Implemented scope` **RFCs 001-046, 048-063** | per-file grep |
| F4 | The CHANGELOG placeholder `## [0.27.2] — unreleased` has a body of exactly **1** non-blank line, the status line. **The body is empty** — the defect `0.27.0` hit at execution | `awk` between headings |
| F5 | `rfcs/accepted/` holds **only `047`**. Highest in `rfcs/done/` is **063**, whose status already reads `Implemented (v0.27.1)` | `ls rfcs/accepted/`, `rfcs/README.md:28` |
| F6 | So `Implemented scope` **does not move**: `048-063` is already the exact `done/` set | F3 with F5 |
| F7 | The release table's last row is `0.27.1`, `2026-12-06`, `001-046, 048-063` at `docs/src/specifications.md:48`; `RELEASE_TABLE_PATH` is that file alone | `sed`, `doc_currency.rs:1428` |
| F8 | `release_table_lineage` requires the last row's version to **equal** the apex `Last reconciled`, and the `Carries RFCs` maximum to be **non-decreasing** and **≤** the apex scope maximum. **Equality is permitted** at both ends, which is what a release carrying no new RFC needs | `doc_currency.rs:1703-1756` |
| F9 | `cargo-deny 0.20.2` present | `cargo deny --version` |
| F10 | `tag.gpgsign = true`, key `25757DA6CBF7022C4E14CCAC1B3066B87DB99A34`; `0.27.1`'s tag message is `Loeres 0.27.1 — claims held where they are made` | `git config`, `git cat-file -p 0.27.1` |
| F11 | The fixture I6 corrected travels in the **release archive** and the public repository, and in **no** crates.io package: `git archive HEAD \| tar -t` contains it, `cargo package --list` for `crates/loeres` contains **0** `conformance` paths, and `conformance/` lies outside every crate directory with no `include`/`exclude` key in any published manifest | `git archive`, `cargo package --list`, manifest grep |
| F12 | Nothing couples a release to an RFC: `changelog_heading_versions` reads only the `## [` + version + `]` prefix, so a title naming no RFC is well-formed and no gate asks for one | `doc_currency.rs:1539-1560` |
| F13 | Current-facing markdown **145**, `rfcs/done/` **63**, total **208** = `git ls-files '*.md'`. **Adding this plan makes it 146/209, and the cut adds more.** Context, **not** a step precondition; no step may fail on it | walk + `git ls-files` |

### 1.1 A word in the implementation handoff that F11 falsifies

`rfcs/handoffs/release-0.27.2/implementation-handoff.md` I6 says of the fixture: "This file is
packaged, so a user can read it." F11 measures that it is **not** in any crates.io package. The
conclusion the item rested on survives untouched — a user can read it, and the sentence in it was
false — but *packaged* is the wrong word for how it reaches them, and it is the architect's word,
written into a document the implementer was told to rely on. The same word stands at three
places in that handoff and two in `rfcs/handoffs/release-0.27.2/scope-and-decision-points.md`
(S6's heading and §4's version argument); **all five** are corrected in place at §3 step 2,
together with one more defect found beside the last of them — that same §4 paragraph said the
`xtask` and documentation items "ship to nobody", which is the exact false sentence `0.27.1`'s
step 12 caught in its changelog body, and is false here for the same reason F11 gives: every
tracked file travels in the release archive. Replaced with what the version argument actually
needs, that they change nothing a caller compiles —
following the precedent set for I2's rationale by review 151 N1: a handoff is a working document,
not a frozen record, so an error in it is fixed rather than annotated. **The CHANGELOG body must
not repeat the word** (§3 step 6).

## 2. What this release contains

Seven items, implemented at `20c6d5e`, accepted by architect review 151; three architect
corrections at `6511657`.

- **I1** — `doc-currency` asserts the **reverse direction** of the destination map: an RFC in
  `rfcs/done/` whose `Governing scoping` field names `rfcs/destination-sequence.md` and a phase
  numeral must be listed in that phase's own `RFCs.` field, **whatever the phase's state**. That
  closes the blind spot that let Phase III sit for two releases saying no work had begun while
  RFC 058 reported landing three of its four elements. **Declared coverage is two RFCs** — 054
  (`Phase II`) and 058 (`Phase III`) — of the twenty-four `rfcs/done/` files carrying a
  `Governing scoping` field, and two of the **three** declarations in the tree, RFC 049's naming a
  phase but no path. The test asserts that number and the doc comment states it, including that an
  RFC taking a phase's work without declaring it stays invisible. The handoff's fact table said
  **one**; the implementer measured two and corrected it, and this plan re-introduced the stale
  figure before the doc comment was read back. No new gate; the suite stays at **20 named gates**.
- **I2** — `#![forbid(unsafe_code)]` added to `crates/loeres-backend-static/src/lib.rs`,
  `crates/loeres-backend-std/src/lib.rs` and `crates/loeres-cluster/src/lib.rs`. The other two
  published crates already carried it. This is the only thing in the tree that makes `unsafe` in
  those three **fail** rather than print: `unsafe-audit` reports and does not enforce.
- **I3** — a tally in a doc comment ("five of this project's own releases were distributed and
  never published") removed rather than corrected to six, because a digit in prose reinstates the
  same defect with a later expiry date.
- **I4** and **I5** — firing proof for the symmetry-coverage detector wired into the `conformance`
  verdict by `0.27.1`, and a coverage floor under the malformed-table test so a vacuous scan cannot
  pass as a clean one.
- **I6** — one sentence in a conformance fixture header claiming the acceptance verdict reads `d2`
  alone, where the predicate tests every pivot.
- **I7** — a false clause deleted from a doc comment that contradicted the assertion three lines
  below it; RFC 063's own defect class inside RFC 063's own implementation.

## 3. The cut, in order — each step with the measurement that licenses it

1. **(check)** Re-derive §1's whole table on the base revision. Disagreement is this file's error,
   corrected here before anything else runs.
2. Correct all **five** occurrences of *packaged* in
   `rfcs/handoffs/release-0.27.2/implementation-handoff.md` and
   `rfcs/handoffs/release-0.27.2/scope-and-decision-points.md` per §1.1 and F11: the fixture
   travels in the release archive and the repository, not in a crates.io package.
   **(check)** `grep -c packaged` returns **0** for both files afterwards.
3. **(check) No RFC moves, and no index edit.** F5. Assert `rfcs/accepted/` still holds `047`
   alone, and that no `rfcs/README.md` row needs repointing. These are `0.27.1` §3 steps 2, 3 and 4
   — the whole RFC-lifecycle block — and this cut must **not** perform them. Re-assert rather than
   edit.
4. **(check) No version bump and no relock.** F1 measured the workspace and all 5 pins at `0.27.2`,
   F2 the 8 lockfiles relocked by `0.27.1`'s post-release commit. Assert `git status --porcelain`
   shows no manifest or lockfile change.
5. **(check) `Implemented scope` does not move, and must not be touched.** F6. Assert the three
   apex fields byte-identical across all **7** files via `sort -u` returning one line each, holding
   `0.27.2` / `0.27.1` / `RFCs 001-046, 048-063`. This is where the plan most resembles its
   predecessor while meaning the opposite: `0.27.1` §3 step 6 **edited** this field, and editing it
   here would claim an RFC that does not exist.
6. Rename `## [0.27.2] — unreleased` to
   `## [0.27.2] — 2026-12-07 — A phase claim read in the other direction, and three crates that forbid unsafe`,
   keeping `**Release status:** unreleased` until §4. **Write the body** — F4 measured it empty.
   The body must state, and must not exceed: that no library behaviour and no public API changes;
   that the three published-crate lines are a crate-level lint binding the crates' own source, not
   a caller's; that the one reader-visible correction is the fixture sentence, reaching readers
   through the repository and the **release archive**, not through crates.io (F11, §1.1); I1's
   **declared coverage of two RFCs of the three declarations in the tree**, in the words its doc
   comment uses at `xtask/src/checks/doc_currency.rs:2344-2360`, never "all phase claims are now
   asserted"; and that the suite stays at 20 named gates.
   **(check)** Exactly one `## [0.27.2]` heading, and a body longer than the status line. Then read
   the body as a stranger would: the title's *three crates that forbid unsafe* and I1's one-site
   coverage are both overstatement risks, and this step is where an overstatement enters the
   product. `0.27.1` §3 step 12 caught one here; A6.4 and review 151 N1 are the same class.
7. **(check)** `cargo deny fetch all`, then `cargo xtask check` — **exit 0 and 21 PASS lines**,
   gated on the exit status directly, never through a pipe. `supply-chain` reads the crates.io
   index and the advisory database, so a local PASS is only as current as those are: a stale index
   once passed locally while `ci` failed `3e95fc0` on a yanked `pin-project-lite`.
8. Commit. **(check)** Tree clean, or step 9 refuses on principle.
9. **(check)** `cargo xtask release-gate --intended-tag 0.27.2`, exit status asserted.
   `validate_intended_binding` requires the tag to **equal** the workspace version (F1) and to
   **exceed** the apex `Last reconciled` (F3: `0.27.1`). Both hold now and the second stops holding
   the moment §4 step 3 runs, which is why the apex bump is post-release and not part of the cut.
10. **(check)** Recompute the RFC 028 archive anchor **by hand, three ways** — the compressed
    archive's bytes, `gunzip -c <archive> | sha256sum`, and `git archive --format=tar <rev> |
    sha256sum`. The last two must agree, and that value is what the page states. Deliberately not
    automated (RFC 045 §4).
11. **(check)** Read the rendered `RELEASE_NOTES.md` **before** tagging. `render_release_notes`
    copies the CHANGELOG entry verbatim, so a self-reference that reads correctly inside the
    CHANGELOG can be false on a standalone page — a defect only a hand-read has ever caught.
12. Tag `0.27.2`, **annotated and signed** (F10), message
    `Loeres 0.27.2 — a phase claim read in the other direction, and three crates that forbid unsafe`.
    **(check)** The tag peels to the intended revision.
13. Push the tag.
14. **(check)** Watch `ci`, `msrv`, `no-std` and the tagged `release-gate` job to **`completed` /
    `success`**, then the release-page job. Only then is the page a fact. `watch-runs` depends on
    `gh run list --commit`, measured lagging past six minutes against its 120s window, so a
    "never registered" FAIL is **a claim about the query before it is a claim about the world**;
    cross-check with `gh run list --workflow <name>.yml` on the full 40-character SHA from
    `git rev-parse`, never a hand-typed one.

## 4. The post-release commit

Runs only after §3 step 14 is green.

1. CHANGELOG `0.27.2` status → `released (tagged 2026-12-07, distributed <date>); not published to
   crates.io`. **(check)** The publication clause is **mandatory in both directions** and is read
   as the final `"; "`-separated clause, never as a substring, because `not published to
   crates.io` contains `published to crates.io` (`doc_currency.rs:1761-1787`, `CHANGELOG.md:662`).
2. Add the release-table row to `docs/src/specifications.md`:
   `` | `0.27.2` | <distributed date> | 001-046, 048-063 | ``. **(check)** The `Shipped` cell must
   equal the CHANGELOG's **`distributed`** date, and the RFC range must be re-derived from what is
   in `rfcs/done/` rather than copied from this file — where it is **unchanged from `0.27.1`'s row**,
   which F8 permits because the lineage rule is non-decreasing, not strictly increasing. This is
   the first row in the table that repeats its predecessor's range.
3. Apex `Last reconciled repository release` → `0.27.2` in all **7** files, and `This tree` →
   `0.27.3` **in the same commit** — RFC 024's inequality is strict, so `doc-currency` fails if
   `This tree` does not exceed `Last reconciled`. This commit and step 2 are **inseparable**: F8's
   first rule binds the table's last row to this field, so either alone fails the gate.
4. **README's 4 dependency minors stay at `"0.27"`.** `newest_published_version` reads the
   CHANGELOG, not the network, and `0.27.0` is published at minor `0.27`; a `0.27.2` that is
   distributed and not published does not move the expected minor. **(check)** Assert the four
   sites still read `"0.27"` and that `doc-currency` passes — do **not** edit them.
5. Open the next placeholder `## [0.27.3] — unreleased`, workspace version and 5 pins to `0.27.3`,
   relock all 8 lockfiles. **(check)** The lockfile diff must be **only our own version strings**,
   zero third-party movement — the shape `0.24.2`, `0.25.0`, `0.27.0` and `0.27.1` all produced.
6. **(check)** `cargo xtask check` exit 0, 21 PASS. Commit, push, watch CI.

## 5. Risks

### 5.1 The architect recommended not cutting this, and that recommendation is withdrawn

`rfcs/handoffs/release-0.27.2/scope-and-decision-points.md` recommended waiting until a
user-visible change joined this slice, on the ground that nothing here is observable to a user of
the library except I6's fixture sentence. The owner authorized the cut; that is his call to make,
and the recommendation was never a safety objection. Two things make cutting sound rather than
merely permitted. The release is **honest about its own emptiness**: §3 step 6 requires the body to
say that no behaviour and no API change, so nobody upgrading reads more into it than is there. And
holding a slice back has its own cost, measured twice this cycle — `0.27.1`'s body was empty at
execution because the placeholder had sat unwritten, and the longer the gap between implementation
and cut, the colder the facts a cut plan rests on. **Risk of cutting: LOW.** What it ships is three
one-line lint attributes, one fixture sentence, and `xtask` changes that are never published.

### 5.2 Publication is not part of this plan

Whether `0.27.2` goes to crates.io is a separate owner authorization, as RFC 021 §7 and
`docs/src/development.md:237-242` require, and it is irreversible — a published version can be
yanked, never replaced. The CHANGELOG records `not published` until it happens. Nothing in §3 or §4
touches a registry, and no workflow in this repository publishes.

### 5.3 No RFC means the design record is the two handoffs, and they are not frozen

Every recent release leaves a `rfcs/done/` entry that RFC 000 forbids amending. This one leaves
`scope-and-decision-points.md` and `implementation-handoff.md`, both of which have already been
edited after the fact — twice by review 151 N1, once more at §3 step 2. That is correct for a
working document and wrong as a historical record: a reader in six months cannot tell what the
implementer was actually told. It is not a defect of this release and not a reason to invent an
RFC for a slice that needs none (`docs/src/development.md:463-465` sets the threshold at
public-boundary work, and §0 of the handoff shows no item crosses it). It is a gap worth naming in
the next scope.

### 5.4 The step list is shorter than its predecessor, and that is the risk shape

Historically §3 is the weak section: four of `0.27.0`'s steps were wrong and six were missing.
`0.27.1`'s was built by reading its predecessor in full and re-measuring, and executed clean. This
one was built the same way and then **removed three steps**. A removed step is invisible at
execution — nothing fails to remind you of it — so steps 3, 4 and 5 exist precisely to make the
three absences assert themselves. If any of them cannot be asserted, stop: the premise that this
release carries no RFC is then wrong.

### 5.5 F17 ships again

The three phase-state literals `deferred`, `scheduled` and `shipped` are fixed by RFC 053:164 and
defined nowhere. I1 now enforces a rule across all three without the meanings being written down,
which makes the gap slightly sharper than when `0.27.1` shipped it. Recorded as F17 in the scope
document and deliberately unscheduled: it is a change to the destination map's design, and it
belongs in a scope that has the front-door answer in hand.
