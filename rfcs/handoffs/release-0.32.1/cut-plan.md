# Cut plan — `0.32.1`

**Architect, 2026-12-20.** Derived at `3aa76a1`. **Every figure in §1 and §6 was measured, and §6
was simulated end to end in a detached worktree before this file was written.**

## 0. How this plan differs from `0.32.0`'s, deliberately

**Three differences, each one a defect that cycle paid for.**

**0.1 — The release date moves into the cut commit.** `0.32.0`'s plan derived the heading's date as
row 1 of the *post-release* commit, so the tag was created while the heading still read
`unreleased` and the release page published that word. **One tag in sixty-four.** Here the dated
heading is **§4 step 1**, before the gate, before the tag.

**This is the first step in four cycles that a mechanism holds rather than a paragraph.** The gate
`0.32.1` itself ships refuses `--intended-tag` on an undated heading — verified both directions at
reviews 196 and 197, and again in this plan's own simulation. **If step 1 is forgotten, step 4
fails.** That is why this plan does not restate the warning three times, as the last one had to.

**0.2 — §6 has eight live rows, not nine.** `0.32.0`'s row 2 — README's four dependency minors —
is **dead this cycle**, because `0.32.1` is a patch and a patch does not move the minor. The four
are already `"0.32"`. **Measured, not reasoned:** no README finding appeared in any of the three
gate runs of §6's derivation. It was live at `0.32.0` and dead at `0.31.1`; it alternates, which
is exactly why it is re-derived rather than copied.

**0.3 — One pre-cut correction, which is a live defect on `main`.** See §3.1.

## 1. Measured facts — `3aa76a1`, 2026-12-20

| fact | value |
|---|---|
| workspace version | `0.32.1`; **7** occurrences in `Cargo.toml` |
| newest released / published | `0.32.0`, 2026-12-20, six crates, `yanked=false` |
| `cargo xtask check` | real exit **0**, 21 gate lines, 2 near-miss, **0** `DEFERRAL` |
| `cargo test --workspace --all-features` | **1051** passed, **18** result lines, **0** `FAILED` |
| `cargo fmt` / `clippy -D warnings` | real exit **0** / real exit **0** |
| register | **15** rows, all re-run 2026-12-20, all matching, **no trigger fired** |
| tags | **64** |
| D12 | **19** |
| apex `This tree` / `Last reconciled` | `0.32.1` / `0.32.0`, all seven |
| `Implemented scope` | RFCs `001-046, 048-068, 071-072` |

## 2. What this release contains

**Four items, all reviewed Go** — S1 and S2-S4 at reviews 197 and 196 respectively. **No public
API, printed output or exit status changes**, which is the basis for the patch number.

- **S1** — `release-gate` refuses a real-tag-shaped run whose `CHANGELOG.md` heading has no
  calendar date, and never fires on a developer run.
- **S2** — the closed-pipe behaviour is pinned by a deterministic unit test; the arm whose premise
  was a race is gone, the arm that breaks a real pipe stays.
- **S3** — `D6`'s citation and closure check now name and read the definition.
- **S4** — `published-identity` names the version it compared.

## 3. Before the cut: the `CHANGELOG.md` entry

**Drafted and already simulated.** The entry's heading, title and body were written into the
simulation worktree and `cargo xtask check` returned real exit **0** on that tree, with **D12
holding at 19**. The title is *The checks that did not check what they claimed*, and the four
bullets are the four items of §2 stated as what each gate was actually looking at.

**The status line stays `unreleased` in the cut commit** and becomes §6 row 1 afterwards. This is
not a repeat of `0.32.0`'s defect: `render_release_notes` drops the status line from the page —
**verified on this cycle's own generated `RELEASE_NOTES.md`, which contains `Release status` zero
times** — so the page shows the dated heading and nothing contradicts it.

### 3.1 A pre-cut correction — a false date on `main` now

`docs/src/specifications.md:60` states that `0.32.0` was **published on 2026-12-19**.

**It was published on 2026-12-20.** `crates.io`'s own API gives `loeres 0.32.0`'s `created_at` as
`2026-12-19T23:32:59Z`, which is **2026-12-20 08:32 JST** — and this project records JST, as its
own status line for the same release shows (`tagged 2026-12-20, distributed 2026-12-20`).

**The document contradicts itself twice over.** The release table's `0.32.0` row says shipped
`2026-12-20`; `CHANGELOG.md`'s identity block for the same release says measured `2026-12-20`;
only this paragraph says `2026-12-19`, for an event **88 seconds** after distribution.

**The cause is mine.** The `0.32.0` reconciliation applied row 4 incompletely — it changed the
version and left the date. **No gate can catch it:** `release_table_crates_io_paragraph`
(`xtask/src/checks/doc_currency.rs:3320`) asserts exactly two things, the version in the lead
sentence and the `RFCs` list, and **reads the date not at all** — confirmed by reading the
function, not by inference.

**This is a `0.32.0` defect, and correcting it widens a closed cycle, so it is §8 decision 1.** It
is one date in one APEX document and is reversible.

## 4. The cut, in order

1. **Write §3's entry with its date in the heading.** Re-measure **D12 = 19**.
2. `cargo xtask check` — real exit `0`, read directly, never from a printed line.
3. **Commit.** Before `release-gate`, which refuses a tree with uncommitted tracked changes —
   measured at `0.32.0` as `CLEANLINESS: staged or unstaged tracked changes exist`, real exit `1`.
4. `cargo xtask release-gate --intended-tag 0.32.1` on the clean tree — real exit `0`.
   **This step now also proves step 1 was done**, which is 0.1's whole point.
5. **Push, and confirm CI**: `ci`, `msrv`, `no-std`, and `published-identity` — the last fires
   **only** because this push touches `CHANGELOG.md`.
6. **Tag** — the architect's and the owner's, never the implementer's
   (`docs/src/development.md:574`). Signed, at the cut commit. **Verify by exit status**:
   `git tag -v 0.32.1` real exit `0`, not the presence of a *"Good signature"* line.
7. **Distribute — push the tag.** A separately dated fact from tagging, and separately authorized,
   because pushing the tag publishes a release page.

**Use `git rev-parse` for every SHA passed to `gh run list`.** A short SHA returns **zero runs**,
indistinguishable from CI not having started.

## 5. Publication — separately authorized, irreversible

Authorized separately from the cut (RFC 021 §7, `docs/src/development.md:238-242`), run by the
architect and the owner; no workflow publishes. **A published version can be yanked, never
replaced.**

Six crates in `PUBLISHED_CRATES` order, `loeres-cli` last. **If `cargo publish` fails for a missing
token, that is reported, not worked around.** Publish from a detached worktree at the tag, never
from the working tree — at `0.32.0` `HEAD` was two commits past the tag when publication began.

Twelve digests, two per crate, measured at the tag and compared against the sparse index's own
`cksum` before §6 row 7 is written.

## 6. The post-release commit — derived, then simulated

### 6.0 Method

Enumerate what reads publication state, apply row 1 alone, and let the gate name the rest; then
apply the whole set and run the real gate until it passes. **Result: `cargo xtask check` real exit
`0`, PASS, 21 gate lines, 2 near-miss, 0 `DEFERRAL`, on the complete simulated commit.** Worktree
removed; `main` confirmed clean at `3aa76a1`.

**Each row below appeared as a gate finding before it was applied**, so none is in this list on my
say-so. The derivation ran in three gate passes and each pass named the next layer.

### 6.1 The derived set — eight live rows

| # | site | driven by | measured note |
|---:|---|---|---|
| 1 | the `0.32.1` **status line** | the input every other row reads | `released (tagged <d>, distributed <d>); published to crates.io`. Applied alone, it produced **four** findings, which are rows 3, 4, 7 and 8 |
| 2 | ~~README's four dependency minors~~ | — | **DEAD this cycle.** Already `"0.32"`; a patch does not move the minor. **No README finding in any of the three passes** |
| 3 | the **release table**'s new `0.32.1` row | `check_release_table` | `0.32.1`, the **distributed** date, `001-046, 048-068, 071-072` — the apex `Implemented scope`, unchanged because RFC 073 is still `Accepted` |
| 4 | the **`What is on crates.io.` paragraph** | `check_release_table` clause 5 | version **and `RFCs`** are gated; **the date is not** — §3.1. Set it anyway |
| 5 | apex **`Last reconciled`** → `0.32.1`, **`This tree`** → `0.32.2`, **all seven** | `changelog_marks_released` + RFC 024's strict `>` | surfaced as `RELEASE TABLE: last row is 0.32.1, but the apex block's last reconciled release is 0.32.0` |
| 6 | version + **six** pins → `0.32.2`, **and the eight lockfiles** | `docs/src/development.md:522-529` | **8 of 8 lockfiles changed**, measured. The eight commands are run literally, one per line |
| 7 | the **`**Published artifact identity.**`** block | RFC 066 S1 | six crate rows and a cargo version. `check` validates **structure**, not the digests — those are earned in §5 |
| 8 | **`rfcs/handoffs/post-0.32.1-scope/scope-and-decision-points.md`**, naming **every** register row | slice A's yardstick + RFC 068 S6 | creating the file is not enough: S6 fires once per un-named row |
| 9 | **15** `Confirmed` cells → ``post-`0.32.1` `` | `check_deferral_register_confirmed_this_cycle` | **15**, measured |

**The final `"; "`-separated clause is what `is_published` reads, never a substring** — because
`not published to crates.io` contains `published to crates.io`.

### 6.2 Values to re-measure at execution, not trust from here

D12; the twelve digests and the cargo version; the lockfile count; the register's 15 closure checks
for row 8's content; and the distributed and published dates, **which are JST and must agree with
each other across `CHANGELOG.md` and `docs/src/specifications.md`** — §3.1 is what disagreement
costs.

## 7. Risks

1. **The publication date is ungated in both documents.** §3.1 found one wrong instance; nothing
   stops the next. Recording it as a candidate rather than fixing it mid-cut is deliberate — a new
   gate is not a patch-release change.
2. **RFC 073 is still in `rfcs/accepted/` with status `Accepted`**, though `0.32.0` implemented all
   of it but §4, which `D16` holds. No gate objects — `status_matches_folder` is satisfied. Whether
   a partly-deferred RFC moves to `done/` is a governance question this plan does not answer and
   does not need to.
3. **Row 7's digests cannot be known before §5**, so the post-release commit cannot be fully
   prepared in advance. Unchanged from every prior cycle.
4. **E1 is still unfixed and ships again.** Every page this release produces will carry a digest
   that matches nothing a reader can download. §8 decision 2.

## 8. Decision points for the owner

1. **§3.1 — may the false publication date be corrected before the cut?** It is a `0.32.0` defect
   in an APEX document, so fixing it reaches back into a closed cycle. **Cost of fixing:** one
   closed cycle is touched, for one date. **Cost of not fixing:** a current-facing document keeps
   stating a wrong publication date for the newest published release, and `0.32.1`'s own row goes
   in beside it.
2. **E1's ordering against RFC 056** — carried from the scope's §12 decision 2 and still open.
   **Cost of landing it in `0.32.1`:** the convention *"release machinery must not change in the
   release that uses it"* breaks once, knowingly, on a change that only deletes output. **Cost of
   holding it:** one more release page ships a digest matching nothing.
3. **E6 — C9 and C10**, triggered since `0.31.1`, not in this release. **Cost of waiting again:**
   a third cycle passes on a fired trigger. **Cost of including them:** 4719 and 3066 lines beside
   release-machinery repair, in a cycle the owner has already said should not run long.
4. **The tag and the distribution push** (§4 steps 6 and 7) and **publication** (§5), each
   authorized separately, because each is irreversible in a different way.
