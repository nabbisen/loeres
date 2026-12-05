# Release `0.27.0` — cut plan

**Status.** Drafted 2026-12-05 at `6bacc63`. **Not authorized.** Scheduling is the architect's;
authorizing a release is the project owner's (RFC 021 §7). Nothing in §6 or §7 runs until the owner
says so.

**Scope.** RFCs 061 and 062, both implemented and accepted.
**Scope document.** [`scope-and-decision-points.md`](scope-and-decision-points.md).

## 0. Position — the scope is implemented and accepted

| Slice | Implemented | Accepted by |
|---|---|---|
| RFC 061 — the PSD precondition | `15bb297` | architect review 147 |
| RFC 062 — gates that fire where they claim to | `da227f1` | architect review 148 |
| RFC 061 corrections (Amendment 3, A3.1–A3.3) | `1bbecdb` | architect review 149 |

`main` is at `6bacc63`, clean, `cargo xtask check` exit 0 with 21 PASS, and all three CI workflows
(`ci`, `msrv`, `no-std`) concluded `success` on both `7a13b40` and `6bacc63`. **Nothing is owed by
the development team.** Three nits recorded in review 149 were explicitly not held against the
push and are not blockers here.

## 1. Position facts to check at execution, not assume

Every figure below was measured at `6bacc63`. **Re-derive each one before using it.** This section
exists because the last cut plan's §6 step 1 stated an amendment count from memory and was wrong
three times.

| Fact | Value at `6bacc63` |
|---|---|
| RFC 061 amendment headings | **3** (`0.1`, `0.2`, `0.3`) |
| RFC 062 amendment headings | **0** |
| Both Status lines | `Accepted (design frozen 2026-12-05)` |
| Workspace version | `0.26.1` |
| Internal `[workspace.dependencies]` pins | **5** |
| Tracked lockfiles | **8** |
| `APEX_DOCS` | **7** files |
| Apex `This tree` / `Last reconciled` | `0.26.1` / `0.26.0` in all 7 |
| README dependency minors | **4** at `"0.26"` |
| Newest release-table row | `0.26.0`, shipped 2026-12-05, carrying `001-046, 048-060` |

**Re-derive the whole table with this block**, which is kept outside the table on purpose: a shell
pipe inside a markdown cell has to be escaped to render, and an escaped one is no longer safe to
copy. That hazard produced a wrong command in this file's own first draft (scope document §6.4
addendum).

```sh
grep -cE '^## 0\.[0-9]+' rfcs/accepted/061-*.md     # expect 3
grep -cE '^## 0\.[0-9]+' rfcs/accepted/062-*.md     # expect 0
grep -m1 '^\*\*Status\.\*\*' rfcs/accepted/061-*.md rfcs/accepted/062-*.md
grep -n '^version' Cargo.toml                       # expect 0.26.1
sed -n '/^\[workspace.dependencies\]/,/^\[/p' Cargo.toml | grep -c '0\.26\.1'   # expect 5
git ls-files '*Cargo.lock' | wc -l                  # expect 8; `find` also returns 10 gitignored
sed -n '20,28p' xtask/src/checks/doc_currency.rs    # the 7 APEX_DOCS
grep -n 'version = "0\.' README.md                  # expect 4
awk '/^. .0\.[0-9]+\.[0-9]+. /{last=$0} END{print last}' docs/src/specifications.md
```

The last command avoids a literal `|` in its pattern for the same reason, and was verified to return
the newest release-table row rather than a prose line that merely mentions a version — the first
two patterns tried did exactly that.

**RFC 047 is absent from the `Carries RFCs` ranges on purpose** — Phases IV-VI are unimplemented
(scope document §2.2), which is why the pattern is `001-046, 048-0NN` and not `001-0NN`.

## 2. The version is `0.27.0`, and the `0.26.1` placeholder is wrong for this slice

`docs/src/development.md:370-382` decides this by what the slice does, not by preference:

| The slice | Next release |
|---|---|
| fixes a defect, or only measures or documents | the patch already on `main` |
| **adds** functionality a caller can call | **a minor** |
| breaks a caller | a minor (Cargo's `0.x` rules) |

RFC 061 adds `pub fn require_positive_semidefinite` to `crates/loeres/src/access/matrix.rs` — a
function a caller can call that did not exist in `0.26.0`. **That is the middle row**, so the
placeholder bumps to `0.27.0`. RFC 062 alone would not have forced it: its changes are assertions
and gate wiring, which is the first row.

The bump touches **four** gated places (`development.md:384-394`), and `Last reconciled` is **not**
one of them — it stays at `0.26.0` until the post-release commit, because RFC 024's inequality is
strict and the release has not happened yet.

## 3. One decision for the owner, with its cost either way

**`0.26.0` was tagged, distributed *and* published to crates.io today, 2026-12-05.** If `0.27.0`
cuts today it is the second minor in one day on the registry.

| Option | Cost |
|---|---|
| **Cut today** | Two minors dated the same day in the release table and on crates.io. A user who pinned `"0.26"` this morning sees it superseded the same afternoon. Nothing technical breaks, and `0.26.0`'s own history already carries a withdrawn attempt, so the table is not pristine. |
| **Hold the cut** | The tree sits with accepted, unreleased work and a stale `0.26.1` placeholder. Every further slice lands on top, and the eventual release carries more than two RFCs — which is ordinary here, several past releases carried four or more. Costs nothing but time. |

**I recommend holding only if the owner expects another slice within days**; otherwise cutting today
is cleaner than leaving the placeholder wrong. **Either way this is the owner's call, not mine** —
scheduling is mine, but the cadence users see on the registry is a product decision.

## 4. What is different about this cut

1. **It carries a version bump**, like `0.26.0` and unlike the patch releases. §2's four places.
2. **It moves two RFCs to `done/`, one with three amendments.** The Status line must name them in a
   form `amendments_named_in_status` parses.
3. **It rewrites the two index rows that §6.4 of the scope document found broken** — the exact
   moment the unescaped-bar defect recurs. §5 item 6 makes that check mandatory.
4. **Publication is separate.** Distribution is this plan; publishing to crates.io is authorized
   independently (RFC 021 §7, `docs/src/development.md`) and run by the owner and architect. **No
   step below publishes, and publication is irreversible — a version can be yanked, never
   replaced.**

## 5. Gate couplings that will bite, measured

1. **`release-gate`'s *first* preflight is the CHANGELOG heading**, not the tag: it requires exactly
   one `## [<workspace version>]`. A half-done bump reports
   `CHANGELOG: expected exactly one ...`, which reads like a CHANGELOG problem and is really an
   unfinished version bump.
2. **`release-gate` refuses a dirty tree.** Commit before gating, not after.
3. **`doc-currency` demands `This tree` with three `APEX RELEASE` findings** if the apex blocks lag
   the workspace version.
4. **`release_table_shipped_is_distributed` reads the CHANGELOG's `distributed YYYY-MM-DD`**, not
   the tagged date. `0.26.0` cost a correction here when the heading date was inherited from a
   withdrawn attempt; the two dates must agree deliberately, not by accident.
5. **`review-evidence` ticks on citation, not on release.** Any review this plan or any tracked
   document cites must have its row ticked in `rfcs/review-evidence-index.md`. This gate fired
   **four times** across the session that produced this scope, always for the same reason.
6. **The index cell count is *not* gated** (scope document §6.4; the assertion is scheduled for
   `0.28.0`). **After editing `rfcs/README.md`, re-run the self-tested cell count** — prove the
   detector finds a deliberate 6-cell row before trusting its `0`. A detector whose negative has not
   been earned is worse than none, because it is believed.

## 6. The cut, in order — **every step is a claim, and carries its own check**

§1's rule applies here, not only to §1: **a step's stated figure is checked at execution.** Steps
that only assert are marked **(check)**; they produce no edit and must not be skipped as overhead.

1. **(check)** Re-derive §1's whole table. Any disagreement with this file is **this file's error**,
   to be corrected before proceeding — not worked around.
2. Move `rfcs/accepted/061-a-precondition-a-stranger-cannot-violate-silently.md` to `rfcs/done/`.
   Status becomes:
   `**Status.** Implemented (v0.27.0). Amendments 1-3 were made while Accepted, under RFC 000's in-place-amendment rule.`
   **(check)** The range form is required: `check_rfcs.rs`'s own test
   `status_line_ordinals_accept_the_phrasings_a_human_writes` pins `Amendments 1-3` → `{1,2,3}`.
   Assert `grep -cE '^## 0\.[0-9]+'` on the moved file equals **3** and that every ordinal named is
   present.
3. Move `rfcs/accepted/062-gates-that-fire-where-they-claim-to.md` to `rfcs/done/`. Status becomes
   `**Status.** Implemented (v0.27.0).` — **no amendment clause**, because the file carries none.
   **(check)** Assert the heading count is **0**; an added clause naming a nonexistent amendment is
   as wrong as a missing one.
4. Update both rows in `rfcs/README.md`: path `accepted/` → `done/`, index status field →
   `Implemented (v0.27.0)` (no trailing period in the index field).
   **(check)** `index_status_matches` compares field 3 against the file; run the §5 item 6 cell
   count and confirm **4 cells on every row**, detector self-tested first.
5. **(check)** Confirm no tracked document still links to `rfcs/accepted/061-` or `rfcs/accepted/062-`.
   `check-rfcs` reports BROKEN LINK, and links from inside `rfcs/` need `../handoffs/`-style
   relative paths, not the `](handoffs/…)` form that only `rfcs/README.md` can use.
6. Bump the workspace version to `0.27.0` **and all 5 internal pins** — `published-metadata` fails
   closed if the pins lag.
7. Regenerate all **8 tracked** lockfiles.
8. Set `This tree: **0.27.0**` in all **7** `APEX_DOCS`. **Leave `Last reconciled` at `0.26.0`.**
9. Rename the CHANGELOG placeholder heading `## [0.26.1] — unreleased` to
   `## [0.27.0] — <cut date> — <release title>`, keeping `**Release status:** unreleased` until the
   post-release commit.
   **(check)** Exactly one `## [0.27.0]` heading and no remaining `## [0.26.1]`.
10. **(check)** `cargo xtask check` — **exit 0 and 21 PASS lines**. Gate on the exit status, and
    assert the count; a printed status proves nothing, and a status read through a pipe proves less.
11. Commit. **(check)** Tree clean, or step 12 refuses.
12. **(check)** `cargo xtask release-gate --intended-tag 0.27.0`, exit status asserted.
13. Tag `0.27.0` and push the tag.
14. **(check)** Watch `ci`, `msrv`, `no-std` and the tagged `release-gate` job to **`completed` /
    `success`**. `watch-runs` depends on `gh run list --commit`, which scope document §6.3 measured
    lagging past six minutes against its 120s window — **a "never registered" FAIL is a claim about
    the query before it is a claim about the world.** Cross-check with
    `gh run list --workflow <name>.yml` filtered on the **full 40-character SHA from
    `git rev-parse`**, never a hand-typed one.

### 6.1 Correction, 2026-12-05 at execution — **this §6 was incomplete, and `release-0.26.0`'s was the authority**

Executing against `release-0.26.0/cut-plan.md` §6 exposed **six steps this plan omitted**. §1's rule
("any disagreement with this file is this file's error") applied to the step list itself, which is
the fourth consecutive cut where §6 was the weak section. What was missing, now done:

1. **The apex `Implemented scope` field.** Step 8 moved only `This tree`. The seven apex blocks also
   carry `Implemented scope: **RFCs 001-046, 048-0NN**.`, which had to go `048-060` → **`048-062`**,
   byte-identical across all seven. **Omitting it would have shipped a tree claiming RFCs 061 and
   062 were unimplemented while their files sat in `done/`.**
2. **`cargo deny fetch all` before gating.** `supply-chain` reads the crates.io index and the
   advisory database, so a local PASS is only as current as those are. On 2026-12-03 a stale local
   index passed at exit 0 while `ci` failed `3e95fc0` with `error[yanked]` on
   `pin-project-lite 0.2.17`; the tagged run's conclusion is the release predicate (RFC 057 S1).
   Run here: `cargo-deny 0.20.2`, both commands exit 0.
3. **The lockfile diff's shape must be verified, not assumed.** Measured: **27 insertions, 27
   deletions across 8 files, every changed line one of our own five crates' version strings** and
   zero third-party movement — the same shape `0.24.2` and `0.25.0` produced.
4. **Recompute the RFC 028 anchor by hand, three ways** — archive bytes, `gunzip -c <archive> |
   sha256sum`, `git archive --format=tar <rev> | sha256sum`. The last two must agree, and that value
   is what the release page states.
5. **Read the rendered `RELEASE_NOTES.md` before tagging.** `render_release_notes` copies the
   CHANGELOG entry verbatim, so a deictic self-reference that reads correctly in the CHANGELOG is
   wrong on the page (`release-0.25.1/cut-plan.md` §5.1 — a defect only a hand-read caught).
6. **An annotated, signed tag, confirmed to peel to the intended revision**, and **the tagged
   `release.yml` run watched to success before any `distributed` claim** (RFC 021 §7), then the
   `release page` job — only then is the page a fact rather than an expectation.

**One convention conflict, resolved by reading rather than by precedence.** `release-0.26.0`'s §6
step 1 states the `done/` Status takes a trailing period. **RFC 000:265-271's canonical form has
none** (`**Status.** Implemented (v1.4.0)`), and the three newest zero-amendment RFCs — 048, 050,
051 — carry none either. Both forms pass every gate, which only read the leading `Implemented`
token. Resolved as: RFC 061 reads `Implemented (v0.27.0). Amendments 1-3 were made while Accepted,
under RFC 000's in-place-amendment rule.` — where the period is sentence punctuation, matching
058/059/060 — and RFC 062 reads a bare `Implemented (v0.27.0)`, matching RFC 000 and 048/050/051.

**A seventh item, found by step 5's check rather than by this plan.** Three handoffs linked their
governing text as `[`rfcs/accepted/06N-…`](../../accepted/06N-…)`, which the `done/` move broke.
The established practice — RFCs 058, 059 and 060's handoffs — is a **plain code span with no
markdown link**, which is why none of theirs ever broke and why the historical `accepted/` path
stays accurate. Converted to match, rather than repointed to `done/`.

## 7. The post-release commit — **also claims, also checked**

Runs only after §6 step 14 is green.

1. CHANGELOG `0.27.0` status → `released (tagged <date>, distributed <date>)`, adding
   `; published to crates.io` **only if publication actually happened**.
2. Add the release-table row: `` | `0.27.0` | <distributed date> | 001-046, 048-062 | ``.
   **(check)** The `Shipped` cell must equal the CHANGELOG's **`distributed`** date (§5 item 4), and
   the range must be re-derived from what is in `done/`, not copied from this file.
3. Apex `Last reconciled repository release` → `0.27.0` in all 7 files. **(check)** `This tree` must
   still strictly exceed it, so the next placeholder (`0.27.1`) is set in the same commit or
   `doc-currency` fails.
4. README's **4** dependency minors → `"0.27"` — **only once `0.27.0` is in the crates.io index for
   every publishable crate.** RFC 060 rekeyed this to `newest_published_version`; writing `"0.27"`
   against an unpublished version tells users to depend on something they cannot install, which is
   the exact failure RFC 049 §3.1 rejected `workspace.package.version` to avoid.
5. Open the next placeholder: `## [0.27.1] — unreleased`, workspace version and pins to `0.27.1`,
   lockfiles, apex `This tree`.
6. **(check)** `cargo xtask check` exit 0, 21 PASS. Commit, push, watch CI.

### 7.1 Correction, 2026-12-05 at execution — §7 item 1 implied an omission the gate refuses

Item 1 said to add `; published to crates.io` "**only if** publication actually happened", which
reads as *omit the clause when it did not*. **`doc-currency` refuses that**, by name:

```text
RELEASE TABLE: `0.27.0`'s status line's final clause is neither `published to crates.io`
nor `not published to crates.io`: `released (tagged 2026-12-05, distributed 2026-12-05)`
```

The clause is **mandatory in both directions**; the repo's unpublished releases word it
`; not published to crates.io` (`CHANGELOG.md:1160`, `:1252`). Corrected to:

```text
**Release status:** released (tagged 2026-12-05, distributed 2026-12-05); not published to crates.io
```

**Why the assertion reads the final clause rather than searching for a substring** is recorded in
`CHANGELOG.md:662`: `not published to crates.io` *contains* `published to crates.io`, so a naive
derivation reads an unpublished release as published. That is RFC 062's own defect class — a check
whose predicate is narrower than its wording — caught here by a gate that was already precise.

**Four of this plan's steps were wrong at execution** (§6.1's six omissions, the empty CHANGELOG
body, the `done/` period conflict, and this clause), against §1's ten facts which all held. **The
asymmetry is the lesson: §1 was measured, §6 and §7 were written.** The next cut plan should carry
its step list as measured expectations too, not only its position facts.

## 8. Risks

| Risk | Severity | Mitigation |
|---|---|---|
| Index rows re-break on the §6 step 4 edit | **Medium** — it is ungated until `0.28.0` and I introduced it once already | §5 item 6, self-tested, mandatory |
| Amendment count wrong in RFC 061's Status | Medium — wrong three times on the last cut | §6 step 2 asserts against the file's own headings |
| A step's figure here is stale by execution | Medium | §1 and §6's **(check)** marks; disagreement is this file's error |
| `Last reconciled` moved too early | Low | §6 step 8 states the omission explicitly; `doc-currency` fails closed |
| README minors bumped before publication | Low | §7 item 4's condition |
| A false CI "never registered" read as a real failure | Low | §6 step 14's cross-check and the full-SHA rule |
| Publication attempted inside this plan | **High if it happened** | §4 item 4: no step publishes; separate authorization |

## 9. Open after `0.27.0`

1. **The public-API gap** — the first open item, and it needs a design before a release
   (scope document §2.1; `public_api.rs` is a token scan, ~339 `pub` items unasserted, rustdoc JSON
   is nightly-only against a `channel = "stable"` pin).
2. **An index-row cell-count assertion in `check-rfcs`** (scope document §6.4), ~10 lines.
3. **`watch-runs`' single eventually-consistent index** (scope document §6.3) — **measure the lag's
   distribution first**; the one six-minute sample must not become a constant.
4. **The long-parked set** — `release-0.26.0/cut-plan.md` §9 item 6, with the moving
   `channel = "stable"` pin and unverified `Carries RFCs` the strongest candidates.
5. **Review 149's three nits** — the proof 7d crossover formula (`√(n·ε·max)` where the doc comment
   says `√(n·ε)·max`, equal only because that construction pins `max = 1`), the fixture header's
   `d₁·d₂` sitting beside a numerically identical tolerance band, and one sentence conflating the
   computed determinants with the unique exact one. **All three are wording or latent, none
   blocking**; fold them into the next slice that touches those files.
