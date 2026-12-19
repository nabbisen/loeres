# `0.32.0` — cut plan

**Architect, 2026-12-20.** Base `e667f39`. **Nothing here is executed until the owner authorizes
it**, and publication is authorized separately from the cut (RFC 021 §7).

## 0. How this plan differs from `0.31.1`'s, deliberately

**§6 was re-derived and then simulated, not copied.** The previous two cycles both shipped a wrong
§6 — `0.26.0`'s cost a tag, and `0.27.0`'s omitted six steps and would have published an empty
release page — while §1 held both times. Re-running the derivation found **three** differences from
`0.31.1`'s §6, and a copy would have carried all three:

1. **Row 2 is live.** `0.31.1`'s plan says *"Row 2 is dead… Nothing in `README.md` is edited"*,
   because `major_minor("0.31.1")` is `0.31` and the README already read `"0.31"`. **This is a
   minor**: `major_minor("0.32.0")` is `0.32`, and `README.md` still reads `"0.31"` in **four**
   places. **Copying that sentence would have left the README stale and failed the gate.**
2. **Two rows are new**, and they come from this cycle's own slice 4: the post-release commit must
   create `rfcs/handoffs/post-0.32.0-scope/scope-and-decision-points.md` **naming every register
   row**, and advance the `Confirmed` cells. Before slice A those steps could lag by two commits;
   they now cannot.
3. **The `Confirmed` cell count is 15, not 14.** `D16` opened when RFC 073 was accepted.

**And this release is numbered correctly, which the last one was not.** `0.31.1` was numbered a
patch and carried seventeen new printed sentences; the corrected test is at
`docs/src/development.md` and makes this a minor on the first slice that adds observable output.

## 1. Measured facts — `e667f39`, 2026-12-20

| fact | value |
|---|---|
| workspace version | `0.32.0` |
| commits since the cycle opened (`1d00d8a`) | **31**, of which **11** are slice commits |
| `cargo test --workspace --all-features` | real exit `0`, **1047**, 18 `test result:` lines, 0 `FAILED` |
| `cargo xtask check` | real exit `0`, PASS, **21** summary gate lines, **2** near-miss, **0** `DEFERRAL` |
| `cargo fmt` / `clippy -D warnings` / `check-public-api` | real exit `0` each |
| `rfcs/done/` | **70** files — `001-046, 048-068, 071-072` |
| `rfcs/accepted/` | **4** — 047, 069, 070, **073** |
| deferral register | **15** rows, 15 `Confirmed` cells reading ``post-`0.31.1` `` |
| D12 | **19** |
| D13 | **2** |
| `## [0.32.0]` entry body | **one line** — the status line only. **§3 is owed.** |

## 2. What this release contains

Eleven slice commits, reviewed across reviews 186-195:

| slice | what a user gets |
|---|---|
| 1 | one number-rendering rule across all seven report sites |
| 2 | the kernel's infeasibility evidence reaches the door's report |
| 3 | the book stops naming a download that does not exist |
| 4 (A-D) | the register's cycle key cannot go stale; the amendment gate covers `accepted/`; one gate table; a `FAIL` line that names what failed |
| 4b | the door survives a closed pipe and exits inside its documented set |
| 5 | RFC 073, Accepted |
| 6 | one structured report behind the same printed bytes |
| 7 | the book stops promising a machine-readable output that is not planned |

**Why this is a minor.** Slices 1, 2 and 7 change what a user can read; slice 2 adds a printed line
that did not exist. Under `docs/src/development.md`'s corrected test, the first slice that adds
observable output makes the release a minor.

## 3. Before the cut: the `CHANGELOG.md` entry — **owed**

The entry is one line today. It needs the release's prose and a title.

**Proposed title: *"One report, and the promises the book stopped making."*** It names the two
halves honestly — slice 6's internal report, and slices 3 and 7 removing a download that was never
published and a promise with no date. **The title is the architect's to propose and the owner's to
reject**; nothing else in this plan depends on it.

**Constraint:** `release-gate`'s *first* preflight check reads the `## [x.y.z] — unreleased`
heading, and **D12 pins the file's >100-character non-table line count at 19**. Re-measure D12
after writing the entry and expect **19**.

## 4. The cut, in order

1. Write §3's entry. Re-measure **D12 = 19**.
2. `cargo xtask check` — real exit `0`, read directly.
3. **Commit.** This step was numbered 4 in the first draft of this plan, after `release-gate`.
   **That order cannot run**, and executing the plan is what found it: `release-gate` refuses a
   tree with uncommitted tracked changes — measured, `CLEANLINESS: staged or unstaged tracked
   changes exist`, real exit `1`. The entry must be committed before the candidate can be
   validated, which is also what `0.31.1`'s record shows ("real exit `0` **on a clean tree**").
4. `cargo xtask release-gate --intended-tag 0.32.0` on the now-clean tree — real exit `0`.
5. **Push, and confirm CI**: `ci`, `msrv`, `no-std`, and `published-identity`, which fires **only**
   because this push touches `CHANGELOG.md` — unlike every push this cycle, where its absence was
   correct.
6. **Tag** — the architect's and the owner's, never the implementer's
   (`docs/src/development.md:574`). Signed, at the cut commit. **Verify it by exit status**:
   `git tag -v <tag>` real exit `0`, not the presence of a *"Good signature"* line.
7. **Distribute — push the tag.** **This step was missing from this plan entirely**, and the gap
   was found by executing it: the word *"distributed"* appeared only in §6's field list and §6.2,
   never as an action, while §6 row 1 requires a **`distributed`** date the plan gave no step to
   earn. A tag that exists only locally is not a release. **Distribution is a separate dated fact
   from tagging** — the status line records both — and it is separately authorized, because
   pushing the tag publishes a release page.
8. One documentation item, the only thing here beyond the closed slices: **`docs/src/development.md`
   gains a pointer from its post-release section to this plan's §6**, because review 193 §3
   measured that the section documents part of that commit and `grep -c 'specifications.md'` over
   the file returns **0**. One sentence, documentation only, reversible. **If the owner prefers the
   cycle stay closed, it moves to the next scope document instead** — say so and it is dropped.

**Use `git rev-parse` for every SHA passed to `gh run list`.** A short SHA returns **zero runs**,
which is indistinguishable from CI not having started.

## 5. Publication — requested, separately authorized, irreversible

**Publication is authorized separately from the cut** (RFC 021 §7, and
`docs/src/development.md:238-242`) and is run by the architect and the owner; no workflow
publishes. **A published version can be
yanked, never replaced.**

Six crates in `PUBLISHED_CRATES` order, `loeres-cli` last. If `cargo publish` fails for a missing
token, **that is reported, not worked around**.

Twelve digests — two per crate — are measured from a detached worktree at the tag and compared
against the sparse index's own `cksum` before §6 row 7 is written.

## 6. The post-release commit — **derived, then simulated**

### 6.0 Method

Enumerate what reads publication state, let the steps fall out, **then apply the whole set in a
detached worktree and run the real gate until it passes.** Review 192's finding was that the
positive direction had never been simulated by anyone; it has been now.

**Result: `cargo xtask check` real exit `0`, PASS, 2 near-miss, on the complete simulated commit.**
The worktree has been removed. Each step below was *also* observed to be necessary — it appeared
as a gate finding before it was applied, so none of these nine rows is in the list on my say-so.

### 6.1 The derived set

| # | site | driven by | `0.32.0` note |
|---:|---|---|---|
| 1 | the `0.32.0` **status line** | the input every other row reads | `released (tagged <date>, distributed <date>); published to crates.io` — or `; not published to crates.io` |
| 2 | **README's four dependency minors** → `"0.32"` | `check_readme_requirements` clause 1 | **LIVE** — was dead at `0.31.1`. Published-only: clause 1 reads `newest_published_version` |
| 3 | the **release table**'s new `0.32.0` row | `check_release_table` | `0.32.0`, the **distributed** date, and `001-046, 048-068, 071-072` |
| 4 | the **`What is on crates.io.` paragraph** | `check_release_table` clause 5 | published only |
| 5 | apex **`Last reconciled`** → `0.32.0`, **`This tree`** → `0.32.1`, **all seven** | `changelog_marks_released` + RFC 024's strict `>` | fires as `APEX RELEASE` until row 6 moves too |
| 6 | version + **six** pins → `0.32.1`, **and the eight lockfiles** | `docs/src/development.md` | **proved required**: with `Cargo.toml` at `0.32.1` and the lockfiles at `0.32.0`, `examples` and `bench-baseline` FAIL on `--locked` |
| 7 | the **`**Published artifact identity.**`** block | RFC 066 S1 | published only. **Six crate rows and a cargo version** — the gate names each missing crate separately |
| 8 | **`rfcs/handoffs/post-0.32.0-scope/scope-and-decision-points.md`**, naming **every** register row | slice A's yardstick **+ RFC 068 S6** | **NEW.** Creating the file is not enough: S6 fires once per un-named row |
| 9 | **15** `Confirmed` cells → ``post-`0.32.0` `` | `check_deferral_register_confirmed_this_cycle` | **NEW.** 15, not 14 |

**The final `"; "`-separated clause is what `is_published` reads, never a substring** — because
`not published to crates.io` contains `published to crates.io`.

### 6.2 Values to re-measure at execution, not trust from here

- **`Carries RFCs`**: re-derive from `rfcs/done/`. It is **70** files today and RFC 073 is in
  `accepted/`, so the range is unchanged — but `release_table_lineage` only asserts the last row's
  maximum does not *exceed* the apex scope, so **a stale range passes the gate and is false**.
- The release table's `Shipped` cell is the **distributed** date, not the tag date.
- **Run all eight `cargo update` commands literally, one per line**, from
  `docs/src/development.md`. Passed through an unquoted shell variable, seven silently did nothing:
  in zsh an unquoted `$var` is one word and the exit status is still `0`. **Verified in the
  simulation: 8 of 8 exit `0`, 8 lockfiles changed, and the non-version-line filter returns 0.**
- `cargo xtask check` real exit `0`, 21 summary lines, **no third near-miss**, after the commit.
- Then push and confirm `published-identity` ran again and passed. If published, that firing is the
  **first** where `newest_published_version` reads `0.32.0`, so the comparison is against this
  release's own digests. **Resolve by `headSha`, from `git rev-parse`.**

## 7. Risks

| risk | why it is low | what would catch it |
|---|---|---|
| the README minors are forgotten | §6 row 2 is marked LIVE and the reason is stated | `check_readme_requirements` FAILs |
| the scope directory lags, as it did at `0.31.1` | §6 rows 8-9, and the procedure is now in `development.md` | `doc-currency` FAILs with one finding per un-named row |
| a stale `Carries RFCs` | §6.2 names the gate's own weakness | **nothing** — this one is caught by re-deriving, not by a gate |
| the title overstates the release | §3 calls it the owner's to reject | review of the entry |

**The `Carries RFCs` row is the only one in this plan with no gate behind it.** That is stated
rather than assumed, and it is why §6.2 says re-derive rather than copy.

## 8. Decision points for the owner

1. **Authorize the cut** — §4 steps 1-7, the signed tag and its distribution.
2. **Authorize publication, or not** — §5. Rows 2, 4 and 7 of §6 are live **only** if publication
   is authorized; the release is coherent either way.
3. **§4 step 8** — the one-sentence pointer in `docs/src/development.md`, or defer it to the next
   scope document. **The cycle's authorized scope is otherwise closed**, so this is the only item
   that widens it, and it is documentation only.
