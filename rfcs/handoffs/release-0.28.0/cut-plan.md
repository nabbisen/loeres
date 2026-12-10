# Release 0.28.0 — cut plan

**Status.** **Authorized by the owner on 2026-12-08** — the cut, the tag and publication together,
*"when ready"*. Publication remains subject to `docs/src/development.md:240-242`: it is run by the
architect and the project owner, and §5 step 4 stands unchanged — no step here reads, inspects or
looks for a credential, and a credential failure is reported, not worked around.

**Not yet ready.** *"When ready"* is one condition, and it is not met at the time this line is
written: the three crate-inventory corrections in
`rfcs/handoffs/release-0.28.0/crate-inventory-corrections-handoff.md` (Q1, Q2, Q3) are with the dev
team and unreviewed. They are documentation, ungated, and owed **before** the cut — cutting first
would either tag three false crate counts into the release or land a documentation commit between
the tag and publication. The cut starts at §4 step 1 once those land and pass architect review.

**Base.** `ab83f02`, tree clean, `cargo xtask check` exit 0 with 21 summary lines. **Superseded**:
P1, P2 and Q1-Q3 all land after it, so §1's table is a measurement of a tree that no longer exists.
**F12 and F13 are already false by design** — P2 put `loeres-cli` on the front page, and P1
corrected the publication section to six crates. §4 step 1 is therefore not a formality here: it
re-derives §1 on the real base, and F12/F13 must come back **inverted**, not confirmed.

**Lead RFC.** 064, *a door a stranger can open*, with its Amendment 1. Reviews 152 (No-Go),
153 and 154 (both Go) are rows `152`-`154` of `rfcs/review-evidence-index.md`.

**Proposed title.** *A door a stranger can open*. Tag message
`Loeres 0.28.0 — a door a stranger can open`.

---

## 0. How this plan differs from its predecessor, deliberately

`0.27.2`'s plan was built around **not** doing things: its §3 steps 3, 4 and 5 asserted that no RFC
moves, no version bumps, and `Implemented scope` does not change. **This cut inverts all three.** It
is the first release since `0.27.0` to move an RFC into `rfcs/done/`, the first minor since
`0.27.0`, the first to publish since `0.27.0`, the first to publish **six** crates, and the first in
which a destination-sequence phase completes **on a publication decision rather than on code**.

Reading the predecessor's step list as a template is therefore the single largest risk in this file,
and §7.1 says so. Two of this plan's steps exist only because a predecessor step inverted.

## 1. Measured facts — `ab83f02`, 2026-12-07

| | Fact | Measured |
|---|---|---|
| F1 | Workspace version `0.28.0`; **6** pins at `0.28.0` in `[workspace.dependencies]` | `Cargo.toml:36`, 6 matches |
| F2 | **8** lockfiles, all carrying `0.28.0` | root, `device-size-reference`, 6 examples |
| F3 | CHANGELOG top is `## [0.28.0] — unreleased` / `**Release status:** unreleased`, **body empty** | `CHANGELOG.md:14-16` |
| F4 | All **7** apex files identical: `This tree: 0.28.0`, `Last reconciled: 0.27.2`, `Implemented scope: RFCs 001-046, 048-063` | per-file grep, 7/7 |
| F5 | `rfcs/accepted/` holds **047 and 064**; `rfcs/done/` holds **63** files, highest `063` | `ls` |
| F6 | RFC 064's Status line reads `**Status.** Accepted (design frozen 2026-12-07)` | `:3` |
| F7 | Release table's last row carries version `0.27.2`, shipped 2026-12-07, RFCs `001-046, 048-063` | `docs/src/specifications.md:49` |
| F8 | Phase III: `State. scheduled`, `RFCs. 058`, and a **"Remaining:** the exit statuses, and the door itself" paragraph | `rfcs/destination-sequence.md` |
| F9 | The `GOVERNING SCOPING` check scans **only** `rfcs/done/` (`if !is_under_rfcs_done(path) { continue; }`) | `doc_currency.rs`'s `governing_scoping_findings` (§1.0: cited as `:2537`, rotted) |
| F10 | `phase_rfc_findings` constrains **only** `shipped` phases; a `scheduled` phase may name any RFC or none | `doc_currency.rs`'s `phase_rfc_findings` (§1.0: cited as `:2325-2331`, rotted) |
| F11 | Newest published is **`0.27.0`**; README's **4** dependency minors read `"0.27"`, bound to it by `newest_published_version` | `CHANGELOG.md:118`, `README.md:35,36,39,40` (§1.0: cited as `:25,26,29,30`, rotted) |
| F12 | ~~The root `README.md` does not mention `loeres-cli`~~ — **inverted by P2**, see §1.0 | grep |
| F13 | ~~`docs/src/development.md`'s publication section says "all five crates"~~ — **inverted by P1**, see §1.0 | grep |
| F14 | **No gate runs `cargo package`.** The release gate certifies the `git archive` tarball with `tar --list` | `xtask/src/checks/release_gate/package.rs`'s `validate_archive` calls `tar --list` (`:258`/`:271`); the only `"cargo"` calls in that file are `--version` at `:526`/`:537`. §1.0: the path was cited without `checks/` and did not exist |
| F15 | `cargo xtask check` exit **0**, **21** summary lines; 868 tests; device `.text+.rodata` **10728** against pinned 10736 | measured |
| F16 | ~~`origin/main` is at `fefb2d6`; 4 commits are local~~ — **inverted**: `origin/main` = `HEAD` = `42a810f`, count `0 0`, see §1.0 | `git rev-list --left-right --count` |

### 1.0 §4 step 1, run 2026-12-08 on `42a810f` — the result

Step 1 exists because §6/§7 of two predecessors were wrong while §1 held both times. This run says
§1 held a third time **in substance** and was wrong in its citations four times, inverted three
facts as predicted, and **falsified one claim of mine outright**. Nothing below was recalled; each
line names what was run.

**Held exactly.** F1 (`Cargo.toml:36`; 6 pins `:45-50`), F2 (8 tracked lockfiles at `0.28.0` — the
root, `device-size-reference` and 6 examples; `find` returns 18, the other 10 being untracked
archives under `.git-exclude/`), F3 (`CHANGELOG.md:14`/`:16`, body empty — the next heading is
`:18`), F4 (`sort | uniq -c` over the 7 `APEX_DOCS` returns exactly `7` for each of the three
fields), F5 (`accepted/` = 047 and 064; `done/` = 63, highest 063), F6 (`:3`), F7
(`docs/src/specifications.md:49`), F8, F15 (`check` exit 0 / 21 lines; 868 tests across 15 binaries;
device `.text+.rodata` **10728** against pinned 10736, delta 0.1%).

**Substance held, citation rotted.** Replaced with function names per RFC 062 S6 where the citation
was a line, and with the right path where it was a path:

- F9: `doc_currency.rs:2537` → **`governing_scoping_findings`** (the function opens at `:2552`, the
  `if !is_under_rfcs_done(path) { continue; }` guard is at `:2558`).
- F10: `doc_currency.rs:2325-2331` → **`phase_rfc_findings`** (opens at `:2346`).
- F11: values hold (4 minors, all `"0.27"`), lines moved — `README.md:25,26,29,30` →
  **`:35,36,39,40`**, because P2's door section added 10 lines above them.
- F14: substance holds (`tar --list` in `validate_archive`; the only `"cargo"` calls are
  `+stable --version` and `deny --version`), but **the path was wrong**:
  `xtask/src/release_gate/package.rs` does not exist. It is
  **`xtask/src/checks/release_gate/package.rs`**.

**Inverted, as §0's Base block predicted.** F12 — `README.md` now names `loeres-cli` at `:15` and
`:18` and carries `cargo install loeres-cli`. F13 — the publication section now says six, with the
six-crate order and `loeres-cli` last.

**Inverted, not predicted.** F16 is gone: `origin/main` and `HEAD` are both `42a810f` and
`git rev-list --left-right --count origin/main...HEAD` returns `0 0`. The four local commits F16
measured were pushed with P1/P2. §4 step 8 therefore no longer pushes a backlog — it pushes this
cut's own commits, which is still required and still before the tag, for the same reason.

### 1.0.1 F17 — a false absence claim in §4 step 2, retracted

**§4 step 2 said "Measured: nothing asserts this" of the Status line naming Amendment 1. That is
false.** `xtask/src/checks/check_rfcs.rs`'s **`check_done_rfc_amendments_are_named_by_status`**,
with **`unaccounted_amendments`**, **`amendment_headings`** and **`amendments_named_in_status`**,
asserts exactly this for every `done/` RFC.

**Proved firing, not reasoned.** In a detached worktree at `42a810f`: `git mv` RFC 064 to `done/`,
Status line set to `**Status.** Implemented (v0.28.0)` with no amendment clause →
`cargo xtask check-rfcs` exit **1**:

> `AMENDMENT NOT IN STATUS: rfcs/done/064-a-door-a-stranger-can-open.md carries`
> `` `## 0.1 Amendment 1 (2026-12-07)` but its Status line does not name amendment 1; a shipped ``
> `RFC's amendments must be accounted for there (RFC 025 §0)`

**How I got it wrong.** I measured `status_matches_folder`, described it correctly — it compares only
the Status line's first alphabetic word — and concluded from that one function that nothing asserts
the amendment. I did not search for a second check. The project's own rule is that an absence claim
needs a search; this one did not get one. **RFC 064 A1.5's sentence was right and I called it
misleading**: it says the naming is what *"RFC 000's rule requires and `check-rfcs` asserts for
`done/`"*, and `check-rfcs` does assert it. §7.1's bullet listing this as ungated is corrected
there.

### 1.0.2 F18 — step 2, 3 and 4's edit set, and the limit of what the probe proved

Same worktree, continuing. Each claim was made to fail before it was made to pass:

1. With 064 in `done/` and nothing else changed, `cargo xtask doc-currency` exit **1** with
   **eight** findings: seven `APEX METADATA` demanding
   `Implemented scope: **RFCs 001-046, 048-064**` — the exact string step 4 must write — and
   `GOVERNING SCOPING: ...064...'s Governing scoping field names Phase III, but
   rfcs/destination-sequence.md's Phase III RFCs field holds `058`, not 64`. **§1.1 and step 4's
   "fail apart" are both now measured, not argued.**
2. Adding Phase III `RFCs.` → `058, 064` and the 7 apex scope fields → `048-064`:
   `doc-currency` exit **0**.
3. `check-rfcs` exit **0** once the Status line names Amendment 1 **and** the `rfcs/README.md` row
   moves. The index is gated harder than step 2 implies — the probe reported both
   `README INDEX: expected one `(done/064-...)` entry for RFC 064, found 0` and
   `BROKEN LINK at rfcs/README.md` — but review 151's finding stands unchanged: the gate counts
   link occurrences, so **which table holds the row is still ungated**.

**The exact text the probe passed with**, for step 2 to write rather than compose:

- Status line: `**Status.** Implemented (v0.28.0). Amendment 1 was made while Accepted, under RFC
  000's in-place-amendment rule.` — the wording 12 `done/` RFCs already use.
- Index row: link `accepted/064-...` → `done/064-...`, Status cell to the line above, row moved from
  the Accepted table to the Done table immediately after 063's row.

**Step 3's prose is confirmed ungated**: `doc-currency` reached exit 0 in the probe **without** the
"Remaining" rewrite. It is owed because it is false, not because a gate demands it.

**Correction, written after §4 step 9 ran.** This section first said the edit set was *"proved
sufficient"*. It was proved sufficient **for `check-rfcs` and `doc-currency`, which is what the
probe ran** — not for the release. `cargo xtask check` does **not** run the test suite;
`release-gate` does, and it failed on the first attempt:

> `governing_scoping_findings_examines_exactly_two_rfcs_on_the_real_tree_and_is_clean`
> `... assertion left == right failed: expected RFC 054 and RFC 058 only; left: 3, right: 2`

`0.27.2` pinned the real-tree coverage figure at **2** precisely so a later tree could not reduce
it quietly. RFC 064 entering `rfcs/done/` with a `Governing scoping` field naming Phase III takes it
to **3**, so the pin had to move with the tree — see §4 step 5.5. **The plan's step list did not
name this edit**, and the probe could not have found it. The lesson is the narrow one: a probe
proves what it ran, and saying "sufficient" claimed more than two gate invocations can.

### 1.0.3 F19 — a second stale claim in Phase III, which step 3 did not name

`rfcs/destination-sequence.md:78` ends Phase III with *"the design opens as RFC 064 under
`rfcs/proposed/`."* **RFC 064 has not been in `rfcs/proposed/` since it was accepted** (F5: it is in
`accepted/`), and this cut moves it to `done/`. So the sentence is **already false in the current
tree**, not merely false after the cut, and it is a pointer a reader would follow to an empty
folder.

Ungated: it is inline code, not a markdown link, so `link-audit` cannot see it, and `link-audit`
passes today. Found only because step 1 read Phase III's whole block instead of the three fields
§1's F8 names. **§4 step 3 is extended to cover it.**

### 1.1 F9 and F10 together are why two edits are inseparable

RFC 064's `Governing scoping` field names Phase III (`:7-8`). By F9 that claim is **invisible today**
and becomes visible the instant the RFC file moves into `rfcs/done/`. By F10, Phase III naming `064`
while `scheduled` constrains nothing. So the `done/` move and the Phase III `RFCs.` edit **must be in
one commit**: the move alone makes the tree red, and the edit alone asserts nothing.

### 1.2 F14 is what keeps the cut from being blocked

`docs/src/development.md:258-262` records that `cargo package` of a dependent **refuses** until its
siblings are in the registry. `loeres-cli` depends on `loeres`, `loeres-backend-std` and
`loeres-cluster`, so its tarball cannot be built before they are published at `0.28.0`. If any gate
packaged crates, this cut could not pass its own gate. F14 measures that none does — the constraint
binds **§5 only**, where it fixes the publication order. (F14's path is
`xtask/src/checks/release_gate/package.rs`; §1.0 corrects the citation, which omitted `checks/`.)

## 2. What this release contains

- **I1** `loeres::RefusalClass` and `pub const fn refusal_class` — the only addition to a kernel
  crate's public API, and the reason the door's own `match` can be exhaustive without a wildcard.
- **I2-I5** `loeres-cli`, publishing a binary named `loeres`: a stated subset of RFC 058's grammar,
  the settings it used printed back, and six exit statuses.
- **I6** `published-metadata` at six crates; `zero-bleed` forbidding an edge to the door from all
  five production crates; three new `doc-currency` door assertions; the door's grammar bound
  one-way to the constrained contract. **No 21st gate.**
- **I7** `docs/src/cli.md`, linked twice from `getting-started.md`, plus the crate README.
- Review 152's N4, closed in `79efb03`: `crates/loeres-cli/src` is now inside `check-public-api`'s
  `PUBLISHED_SRC`, proven by a probe that the pre-fix gate passed at exit 0.
- **A1.2 as shipped behaviour:** exit `0` requires the kernel's own `Converged` **and**
  `projection_cap_hits == 0` **and** `max_constraint_violation <= projection_tolerance`.

## 3. Pre-cut corrections — two defects this plan found, which land before the cut

Separate commit, before step 1. Neither is release mechanics, which is exactly why neither belongs
inside the cut commit.

**P1 — the publication procedure is wrong for this release (F13).** `docs/src/development.md` is in
the book, and a reader following its Order **would not publish the door at all**. Fix three sites:
`:245` "all five crates" → six; `:248-249`'s Order → append `loeres-cli` **last**, with the reason
(F14/§1.2: its tarball cannot be built until its three siblings are in the registry); `:264` "all
five crates together" → six, keeping the parenthetical's `0.24.1` file counts labelled as the
five-crate snapshot they are. **(check)** No gate asserts this prose, so the check is a hand-read
against the six names in `published_metadata.rs:113-120`.

**P2 — the front door is invisible from the repository's front page (F12).** A release whose point
is that *"a stranger solves their own problem without writing Rust and without cloning the
repository"* ships with a README that never names the tool. Add a short section: what it is,
`cargo install loeres-cli`, the binary's name, and a link to `docs/src/cli.md`. **Extend
`door_install_findings` to read `README.md` as a third source**, so the claim is held rather than
merely written — the function already checks the book and the crate README, and adding a source is
one array entry. **(check)** Prove it fires: break the install line in `README.md`, see
`DOOR INSTALL` name it, restore, confirm exit 0.

**Cost, stated because P2 is a judgment call and droppable.** Including it adds a README section and
a gate source to a release that is otherwise frozen; omitting it ships the first published front
door with no mention on the page most strangers see first. **Do not add a version to the install
snippet** — a bare `cargo install loeres-cli` carries no version claim, so it creates no fifth site
under RFC 060 clause 1 and leaves F11's four-site arithmetic untouched. That is what settles RFC 064
§3.5 item 1, which asked whether the snippet becomes a fifth site: it does not, by construction.

## 4. The cut, in order — each step with the measurement that licenses it

1. **(check)** Re-derive §1's whole table on the base revision. Disagreement is this file's error,
   corrected here before anything else runs. §6/§7 of two predecessors were wrong while §1 held
   both times, so this step is cheap and the ones it guards are not.
2. **`git mv rfcs/accepted/064-*.md rfcs/done/`**, and in the same commit:
   - RFC 064's Status line (F6) → **exactly** `**Status.** Implemented (v0.28.0). Amendment 1 was
     made while Accepted, under RFC 000's in-place-amendment rule.` — the wording 12 `done/` RFCs
     already use, and the text §1.0.2 passed `check-rfcs` with. **This is gated**, by
     `check_done_rfc_amendments_are_named_by_status`, proved firing in §1.0.1. `status_matches_folder`
     separately requires the first alphabetic word to be `Implemented`. **§1.0.1 retracts this
     step's former claim that nothing asserts the amendment naming**, and confirms A1.5's own
     sentence was right;
   - `rfcs/README.md`: 064's row from the Accepted table to the Done table, after 063, with its
     link `accepted/064-...` → `done/064-...` and its Status cell set to the line above. The link
     path **is** gated (§1.0.2 measured both `README INDEX: ... found 0` and `BROKEN LINK`); the
     **table placement is not** — `check_readme_index` counts link occurrences, the placement defect
     review 151 found in `0.27.1`'s cut;
   - `rfcs/destination-sequence.md` Phase III `RFCs.` → `058, 064` (**§1.1: inseparable**).
   **(check)** `rfcs/accepted/` holds `047` alone; `rfcs/done/` holds **64** files.
3. **Phase III's prose, in the same commit, but not its `State.`** Rewrite the "Remaining"
   paragraph (F8): the exit statuses and the door landed by RFC 064 in `0.28.0`, and what remains
   for `shipped` is **publication**, because the file's own last paragraph says property **A** moves
   on the publication decision and not on the code. **`State.` stays `scheduled` here** — it becomes
   `shipped` in §6, after publication is a fact. **(check)** The tagged tree must not contain
   "Remaining: the exit statuses, and the door itself", which the release itself falsifies.
   **Also in this rewrite (§1.0.3, F19):** `:78`'s *"the design opens as RFC 064 under
   `rfcs/proposed/`"* is **already false** — 064 has been in `accepted/` since acceptance and this
   step's own commit moves it to `done/`. It is a pointer to an empty folder, ungated because it is
   inline code rather than a link. **(check)** No occurrence of `rfcs/proposed/` remains in
   `rfcs/destination-sequence.md`. Step 3's prose is **ungated in full**: §1.0.2 reached
   `doc-currency` exit 0 without any of it. It is owed because it is false.
4. **`Implemented scope` → `RFCs 001-046, 048-064` in all 7 apex files** (F4), same commit as step 2:
   the rendered range is checked against `rfcs/done/`'s contents, so the move and this edit fail
   apart. **(check)** `sort -u` returns one line for each of the three fields across the 7 files.
   This is where `0.27.2`'s step 5 inverted — it asserted this field must **not** move.
5. Rename `## [0.28.0] — unreleased` to `## [0.28.0] — <date> — A door a stranger can open`,
   keeping `**Release status:** unreleased` until §6. **Write the body** — F3 measured it empty.
   The body must state, and must not exceed: the door and the six exit statuses; that `loeres` gains
   exactly `RefusalClass` and `refusal_class` and nothing else; that **exit `0` requires the kernel's
   own convergence claim as well as A1.2's two conditions**, because the first implementation did not
   and reported a 25%-wrong answer as solved (review 152 B1); that the suite stays at **21** gate
   lines with **no new gate**; and that `loeres-cli`'s library target is **not a supported API**.
   **(check)** Exactly one `## [0.28.0]` heading, body longer than the status line. Then read it as a
   stranger: *"a door a stranger can open"* is only true once published, and that is this step's
   overstatement risk — the class of A6.4 and review 151 N1.
5.5 **Move the pinned real-tree coverage figure, which the `done/` move falsifies.**
   `xtask/src/checks/doc_currency.rs`'s
   `governing_scoping_findings_examines_exactly_two_rfcs_on_the_real_tree_and_is_clean` asserts
   `examined == 2`, pinned by `0.27.2` so the figure could not drop silently. RFC 064 in
   `rfcs/done/` makes it **3**. Rename the test to `..._three_rfcs_...`, assert `3`, name RFC 064 in
   the message and in the doc comment. **This step was added after step 9 found it** (§1.0.2):
   `cargo xtask check` does not run tests, so step 6 cannot see it and only step 9 can. **This is
   `xtask`, which is `publish = false`** — it reaches no user and is deliberately **not** in the
   CHANGELOG body, whose §4 step 5 budget is "must state, and must not exceed".
6. **(check)** `cargo deny fetch all`, then `cargo xtask check` — **exit 0 and 21 lines**, gated on
   the exit status directly, never through a pipe. `supply-chain` reads the crates.io index and the
   advisory database, so a local PASS is only as current as those are.
7. Commit. **(check)** Tree clean, or step 9 refuses on principle.
8. **Push `main`** — a tag pushed against a remote `main` that does not contain the cut's commits
   would leave the release page and `ci` reading a tree nobody has. New step; the predecessor never
   needed it. **F16 is inverted** (§1.0): the four commits it measured were pushed with P1/P2, so
   this step pushes **this cut's own commits**, not a backlog. The reason and the check are
   unchanged. **(check)** `git rev-list --left-right --count origin/main...HEAD` returns `0 0`.
9. **(check)** `cargo xtask release-gate --intended-tag 0.28.0`, exit status asserted.
   `validate_intended_binding` requires the tag to **equal** the workspace version (F1: `0.28.0`)
   and to **exceed** the apex `Last reconciled` (F4: `0.27.2`). Both hold now, and the second stops
   holding the moment §6 runs — which is why the apex bump is post-release.
10. **(check)** Recompute the RFC 028 archive anchor **by hand, three ways**: the compressed
    archive's bytes, `gunzip -c <archive> | sha256sum`, and `git archive --format=tar <rev> |
    sha256sum`. The last two must agree, and that value is what the page states. Deliberately not
    automated (RFC 045 §4).
11. **(check)** Read the rendered `RELEASE_NOTES.md` **before** tagging. `render_release_notes`
    copies the CHANGELOG entry verbatim, so a self-reference that reads correctly inside the
    CHANGELOG can be false on a standalone page.
12. Tag `0.28.0`, **annotated and signed**, message `Loeres 0.28.0 — a door a stranger can open`.
    **(check)** The tag peels to the intended revision.
13. Push the tag.
14. **(check)** Watch `ci`, `msrv`, `no-std` and the tagged `release-gate` job to **`completed` /
    `success`**, then the release-page job. Only then is the page a fact. `watch-runs` depends on
    `gh run list --commit`, measured lagging past six minutes against its 120s window, so a "never
    registered" FAIL is **a claim about the query before it is a claim about the world** — the
    `0.27.2` watcher exited 1 for exactly this reason while the world was correct. Cross-check with
    `gh run list --workflow <name>.yml` on the full 40-character SHA from `git rev-parse`, never a
    hand-typed one.

## 5. Publication — authorized separately, and irreversible

### 5.0 §4 is complete, and §5's first two dry-runs are measured — 2026-12-09

**§4 closed.** Tag `0.28.0` is annotated and PGP-signed (good signature, RSA key ending `9A34`),
peels to `7c451b7`, message `Loeres 0.28.0 — a door a stranger can open`. The anchor was computed by
hand three ways and the last two agree:
`f34448075a4b818dc562ada69c92e250e578cf3813bf3c3330ee0f6115fe487b` (uncompressed tar);
`99ffa299d36eb9cbdcc20b5038ffda0f8c9b4a3bfbe70b408ba2eaf3794701e9` (this build's compressed bytes,
not expected to reproduce). The release page is live, non-draft, carrying that heading and that
anchor. `ci`, `msrv`, `no-std`, `release` and `release-page` are all `completed` / `success`.

**Step 14's hazard fired, in the direction the step names.** My first watcher filtered
`release-page.yml` on `headBranch == "0.28.0"`; that workflow is `workflow_run`-triggered and reports
`main`, so the filter matched nothing and the silence read as "no run to wait for". The run existed.
A watcher's silence is a claim about the query before it is a claim about the world — which is what
this step says about `--commit`, and was just as true of `--workflow`.

**Worktree, per step 1:** `git worktree add --detach <path> 0.28.0`, clean, `HEAD` = `7c451b7` =
the tag. Not `main`, which has moved.

**Dry-runs, in step 2's order.** No credential was read, written, inspected or looked for:

1. `cargo publish --dry-run -p loeres` — **exit 0**. Packaged 26 files, 197.2 KiB (55.3 KiB
   compressed), verified, `aborting upload due to dry run`.
2. `cargo publish --dry-run -p loeres-backend-static` — **exit 101**, as it must:
   `failed to select a version for the requirement loeres = "^0.28.0"`, candidates
   `0.27.0, 0.26.0, 0.25.2, ...`.

**Item 2 is a result, not a failure.** It measures §1.2 for this release rather than reasoning it:
the dependent cannot be packaged until its sibling is in the registry, so step 2's order is forced
and `loeres` must go first. It also **cross-checks F11 against the registry instead of our own
`CHANGELOG.md`** — the newest published `loeres` is `0.27.0`, which is what the index says, not only
what we wrote.

**The remaining five dry-runs cannot be run before their siblings are live**, by the same
measurement. Each is the propagation check for the one before it.

Runs only after §4 step 14 is green. **This is the step this release exists for**: F11 measures the
newest published version as `0.27.0`, so until this runs, the door reaches nobody and Phase III's
own reasoning says property **A** has not moved.

1. **From the tag, in a detached worktree, never from `main`** (`development.md:244`):
   `Cargo.lock` is packaged, so a `main` that has moved past the tag ships different bytes under the
   version the tag names.
2. **Order — six, the sixth forced by §1.2:** `loeres`, `loeres-backend-static`,
   `loeres-backend-std`, `loeres-device`, `loeres-cluster`, then **`loeres-cli` last**. Each
   dependent needs its siblings in the registry at `0.28.0` first; `loeres-cli`'s tarball **cannot
   be built** before `loeres`, `loeres-backend-std` and `loeres-cluster` are there. Allow for index
   propagation between the fifth and the sixth, and treat a resolution failure on `loeres-cli` as
   "not yet propagated" before anything else.
3. **`cargo publish --dry-run -p <crate>` before each real publish**, in the same order and for the
   same reason: a dry-run of a dependent is itself the propagation check.
4. **Credentials are not this plan's business.** No step here reads, inspects, writes or looks for a
   crates.io token in any form. If `cargo publish` fails for a missing or invalid credential, the
   step **reports the failure and stops** — it does not search for a token or work around the
   refusal. The owner supplies credentials outside this repository and outside this plan.
5. **Irreversible.** A published version can be **yanked, never replaced**. There is no step 6 that
   undoes step 2. Everything in §4 that reads like ceremony is the reason this step is allowed to be
   short.

### 5.1 Publication ran, and is verified against the registry — 2026-12-09

**All six crates are live at `0.28.0`, `yanked: false`,** in §1.2's forced order: `loeres`,
`loeres-backend-static`, `loeres-backend-std`, `loeres-device`, `loeres-cluster`, `loeres-cli`.
Published from the detached worktree at the tag (`HEAD` = `7c451b7` = `0.28.0`), never from `main`,
which had moved to `8190fe8`. No credential was read, inspected, written or looked for at any step.

**The worktree had to be recreated.** `git worktree list` reported §5.0's worktree `prunable` — its
directory had been cleaned from under it. Pruned, re-added at the tag, and the `loeres` dry-run
re-run before anything was published: **26 files, 197.2 KiB / 55.3 KiB compressed**, byte-identical
to §5.0's figures. That re-run is why the recreation is a footnote and not a risk.

**Step 3's dry-runs did the work they were specified for.** Each dependent's dry-run downloaded its
sibling from the registry — `Downloaded loeres v0.28.0`, `Downloaded loeres-backend-std v0.28.0` —
so propagation was *measured* at each hop rather than waited out. `loeres-cli`'s dry-run resolved
all three siblings on the first attempt, so step 2's "treat a resolution failure as not yet
propagated" branch was never needed.

**Verified against the index, not against `cargo`'s own output:** `index.crates.io` was queried per
crate for `"vers":"0.28.0"` and its `yanked` flag. Six present, six `yanked: false`.

**The stranger path was then exercised end to end, on the published artifact.**
`cargo install loeres-cli --root <isolated dir>`, run from outside the workspace with the command
`docs/src/cli.md:11` prints, installed `Installed package loeres-cli v0.28.0 (executable loeres)` —
the crate is `-cli`, the binary is not, as `:13-14` promises. Run on that chapter's own problem
file it reproduced that chapter's documented output: **all ten lines identical by `diff`**,
including `x = [0.500000, 0.000000]`, `iterations_executed = 17` and `status = 0 (solved)`. That is
the answer RFC 064 A1.2's strengthened convergence test exists to protect — `[0.375, 0]`, the value
a suite that could not tell the two rules apart would have accepted, is 25% wrong and did not ship.

## 6. The post-release commit

Runs only after §5 is complete and verified against the registry.

### 6.0 Targets pre-measured on the tagged tree, 2026-12-09

Measured on `7c451b7`, the revision tag `0.28.0` peels to, **before** publication, so the
post-release commit is transcription rather than composition. Step 1 of §4 is the precedent: a step
that looks mechanical is where a plan's unmeasured claims surface.

1. Status line, exact — the final `"; "` clause is what `is_published` reads, never a substring:
   `**Release status:** released (tagged 2026-12-09, distributed 2026-12-09); published to crates.io`
2. README minors at **`:35`, `:36`, `:39`, `:40`** — `"0.27"` → `"0.28"`, four sites.
   (§1.0 corrected these lines from the plan's original `:25,26,29,30`.)
3. Release table, new last row appended after `docs/src/specifications.md:49`:
   `` | `0.28.0` | 2026-12-09 | 001-046, 048-064 | ``. The RFC range is re-derived from `rfcs/done/`
   (64 files, highest `064`), not copied from this file.
4. All **7** `APEX_DOCS`: `> Last reconciled repository release: **0.28.0**.` and
   `> This tree: **0.28.1**.`, byte-identical across all seven.
5. `rfcs/destination-sequence.md` Phase III `**State.** scheduled` → `shipped`, and the
   **Remaining: publication** paragraph deleted. The *"On the state literal"* paragraph then says
   *"the three paragraphs above"* and must become **two**, since deleting one of them is the point.
6. `## [0.28.1] — unreleased` with `**Release status:** unreleased`; `Cargo.toml:36` and the
   **6** pins at `:45-50` → `0.28.1`; relock the **8 tracked** lockfiles — `git ls-files '*Cargo.lock'`
   returns exactly 8. (`find` returns 18; the other 10 are untracked archives under
   `.git-exclude/`. F2's figure is right under the tracked predicate, which is the one that
   matters.)

**`main` has moved past the tag** — this measurement block itself is such a commit. That is safe
only because §5 step 1 publishes **from the tag, in a detached worktree, never from `main`**, since
`Cargo.lock` is packaged. If publication is ever run from `main`, it ships different bytes under the
version the tag names.

1. CHANGELOG `0.28.0` status → `released (tagged <date>, distributed <date>); published to
   crates.io`. **(check)** The publication clause is **mandatory in both directions** and is read as
   the final `"; "`-separated clause, never as a substring, because `not published to crates.io`
   contains `published to crates.io`. Cited by function, not line: `is_published` and
   `parse_changelog_release_status` in `xtask/src/checks/doc_currency.rs` — this slice inserted 169
   lines above them and `0.27.2`'s plan cited a range that has since rotted.
2. **README's 4 dependency minors → `"0.28"`, in this same commit** (F11). `newest_published_version`
   reads the CHANGELOG, so step 1 moves the expected minor the instant it lands; these two are
   **inseparable** in the other direction from `0.27.2`'s step 4, which asserted the minors must
   **not** move. RFC 060 clause 1.
3. Release-table row in `docs/src/specifications.md`:
   `` | `0.28.0` | <distributed date> | 001-046, 048-064 | ``. **(check)** The `Shipped` cell equals
   the CHANGELOG's **`distributed`** date, and the RFC range is **re-derived from `rfcs/done/`**, not
   copied from F7's row — `release_table_lineage` requires the last row's version to equal the apex
   `Last reconciled` and the `Carries RFCs` maximum to be non-decreasing and within apex scope.
4. Apex `Last reconciled repository release` → `0.28.0` in all **7** files, and `This tree` →
   **`0.28.1`** in the same commit — RFC 024's inequality is strict, and
   `development.md:369-370` fixes the placeholder as *the next patch, not a prediction*. Steps 3 and
   4 are **inseparable**: the table's last row is bound to this field, so either alone fails.
5. **`rfcs/destination-sequence.md` Phase III `State.` → `shipped`**, and delete step 3's
   publication-remains sentence. Licensed only now, and only by §5 having happened: F10 then
   requires `058` and `064` both to resolve in `rfcs/done/`, which step 2 of §4 made true.
   **(check)** `PHASE STATE` findings empty, and no phase after III claims `shipped` out of order.
6. Open `## [0.28.1] — unreleased`; workspace version and **6** pins → `0.28.1`; relock all **8**
   lockfiles. **(check)** The lockfile diff must be **only our own version strings**, zero
   third-party movement — the shape `0.24.2`, `0.25.0`, `0.27.0`, `0.27.1` and `0.28.0` all
   produced. Relock **offline** where possible.
7. **(check)** `cargo xtask check` exit 0, 21 lines. Commit, push, watch CI.

### 6.1 What §6 omitted — F20, F21, F22 — and one weakness in the gate that caught F20

**§6 is the third consecutive cut whose §6 was incomplete**, while §1 held for the third time. The
pattern is now long enough to be a property of how these plans are written, not an accident:
pre-measuring §6's *values* (§6.0) does not find a *missing step*, because a value can only be
measured for a step somebody already listed.

**F20 — the `What is on crates.io.` paragraph was not in §6's step list.** RFC 052 clause 5 binds
it to the newest **published** version, and `release_table_crates_io_paragraph` asserts it against
both that version and that version's own `Carries RFCs` cell. The cut plans for `0.24.1`, `0.24.2`,
`0.25.0` and `0.25.1` all name this edit explicitly; this one does not, in §6 or §6.0.
**Blast radius: it could not have shipped.** Proved by reverting only that paragraph in a detached
worktree at `853a115` and running the real gate, which failed exit 1 with

```text
RELEASE TABLE: the `What is on crates.io.` paragraph in docs/src/specifications.md must state
`RFCs 001-046, 048-064`, matching `0.28.0`'s own row
```

§6 step 7 would have blocked the commit.
The cost of the omission is a failed gate run, not a false document.

**F21 — §6 step 5 left two paragraphs describing a literal Phase III no longer carries.** Taking
`State.` to `shipped` was listed; what was not is that Phase III held **this file's only use of
`scheduled`** (measured: `grep '^\*\*State\.\*\*' rfcs/destination-sequence.md` → two `shipped`,
one `scheduled`, three `deferred`). So the *On the state literal* paragraph explaining what
`scheduled` means here, and the paragraph headed *This is the first use of `scheduled` in this
file*, both lost their subject the moment the state moved — and the second one's body asserted "the
newest published version is `0.27.0`", which publication falsified. **No gate reads prose**, so
unlike F20 this one *would* have shipped. Resolved by deleting the state-literal paragraph outright
rather than editing its figure: the owner's standing rule is to remove what is unused, and the
paragraph's own premise — that a partly landed phase has no literal simply true of it — stops being
true of a phase that is simply `shipped`. Deleting it also **subsumes §6.0 step 5's "three
paragraphs above" → "two" edit**, since that phrase was inside it. The authorization record is kept
and restated in the past tense.

**F22 — RETRACTED on 2026-12-10. Its measurement was wrong and the step it removed was correct.
Do not cite it. The retraction, with the reproduction, is
`rfcs/handoffs/release-0.29.1/cut-plan.md` §6.4.** In short: both `468749b` and `7405ea6` *do*
carry the status line under the new placeholder heading, as `git show <commit>:CHANGELOG.md`
shows. F22 read the diffs, where that line appears as a context line rather than a `+` line
because the previous placeholder's byte-identical line was reused in place — so it measured the
diff and stated a claim about the file. Removing the step left `main` unable to pass
`cargo xtask release-gate` until the following cut, twice. The entry is kept below, unedited, as
the record of how the step was removed.

**F22 — §6.0 step 6 specified a `**Release status:** unreleased` line under the `0.28.1`
placeholder, against this repository's own precedent.** Measured on the two preceding post-release
commits: `468749b` added `## [0.26.1] — unreleased` and `7405ea6` added `## [0.27.3] — unreleased`,
**neither with a status line**. Followed the precedent, not the plan. Both forms pass
`parse_changelog_release_status`, which is queried per version rather than over all headings, so
this is a consistency question in a document users read and not a gate question.

**F23 — clause 5's version check is a substring test over a paragraph that names many versions,
and it passed vacuously during F20's proof.** `release_table_crates_io_paragraph` asks
`paragraph.contains("`<newest_published>`")`. The paragraph is a running history that deliberately
names every recent release, so that test is satisfied by *any* mention anywhere in it. In F20's
proof the lead sentence was reverted to `0.27.0` and the version clause **still passed**, because
`0.28.0` appears a sentence later in the same paragraph; only the `RFCs` clause fired. The clause
therefore cannot distinguish "names the newest published version **as** the newest" from "mentions
it somewhere". This is the same hazard the project already took seriously for `is_published`, where
`not published to crates.io` contains `published to crates.io` and the fix was to read the final
`"; "` clause rather than a substring. **Not scheduled here** — it is a gate-strengthening slice,
not release work, and the `RFCs` clause currently makes the pair sound in practice because that
figure moves with every release. Recorded for a future slice.

## 7. Risks

### 7.1 The predecessor's step list is the wrong template, and three steps prove it

`0.27.2` §3 steps 3, 4 and 5 asserted *no RFC moves*, *no version bump*, *scope does not move*. Here
all three invert, and `0.27.2` §4 step 4's *"minors stay at `0.27`"* inverts in §6 step 2. A plan
written by analogy would assert four things that are now false, and `cargo xtask check` would catch
only some of them: the Phase III `RFCs.` edit (§1.1) and the `Implemented scope` bump are gated —
**both now proved firing in §1.0.2** — and so, contrary to what this section first said, is the
Status line naming Amendment 1 (§1.0.1, retracted and proved). What is genuinely ungated is **P1**,
**step 3's whole prose rewrite**, and **which table holds the `rfcs/README.md` row**.

**This file was checked by the tree's own instruments, and two of its claims failed.** RFC 063's
table-cell detector rejected F7's first draft, which embedded a markdown table row inside a table
cell (`mode B, renders truncated`) — the exact defect class RFC 063 exists to catch, in the plan
that cites it. And §7.2's publication count was wrong. Both are recorded rather than quietly fixed,
because a cut plan that claims its predecessors' §6 and §7 were wrong owes the same standard to
itself.

### 7.2 Publication is the first since `0.27.0`, and the first of six crates

**Seven** releases have been distributed and not published — `0.21.0`, `0.21.1`, `0.21.2`,
`0.21.3`, `0.22.0`, `0.27.1`, `0.27.2` — so publishing is the exception in this project's recent
history rather than the rule, and the muscle for it is correspondingly cold. (`0.20.1` is a
withdrawn candidate, a different category: never distributed at all.) The six-crate order has never
been exercised; the five-crate order has, most recently at `0.27.0`.

**This figure was wrong in the first draft of this file**, which said "three" from recollection
while the measured answer is seven. Recorded because §7.1's whole argument is that a plan's
statements are claims, and this one was mine.

§5 step 3's dry-runs exist because the sixth crate is the one no previous release has published,
and because §1.2 makes its tarball unbuildable until the fifth is live.

### 7.3 The title and Phase III both overstate if publication does not happen

**Resolved 2026-12-09 — this risk did not land.** Publication ran on the day of the tag (§5.1), so
the window this section describes never opened. The title and `State. shipped` are both earned: six
crates in the index, and the published binary reproducing `docs/src/cli.md`'s own output. The three
exposed sites it names — the CHANGELOG entry, `README.md:15` and `architecture.md:16` — are all
true as written, and needed no repair. Kept because the reasoning is what should be reused if a
future cut tags and does not publish the same day.

*"A door a stranger can open"* and `State. shipped` are both claims about reach, not about code.
§4 step 5 writes the title into the CHANGELOG **before** §5 runs, and §6 step 5 holds the state
change **until after** it. If publication is deferred after tagging, the CHANGELOG title is an
overstatement already in the product and the correct repair is a `0.28.1` that says so — not an
edit to a released entry. The cheaper alternative is to title the release for the code
(*"the exit statuses, and the door itself"*) and let §6 add the reach. **I recommend the current
title and accept the risk**, because the release will be published in the same session, but the
owner may prefer the cheaper one.

**Resolved 2026-12-08.** The owner authorized the cut, the tag and publication *together*, which is
exactly the condition this recommendation was conditional on. The title stands as
*A door a stranger can open*. The risk is not thereby zero — it transfers onto §5: if publication
fails for any reason after the tag is pushed, the overstatement is already in the product, and the
repair is a `0.28.1` that says so, **never** an edit to a released entry. §4 step 12's tag message
and §4 step 5's heading are now fixed text, not proposals.

**Amended 2026-12-08, review 156 §5: this section named one site and there are three.** Phase III is
**not** among them — §6 step 5 holds `State.` at `scheduled` until after §5, which is the one place
this plan already got the ordering right. The claims exposed between the tag and a successful
publication, every one of them false at tag time and all three in the tagged tree, are:

1. `CHANGELOG.md`'s `0.28.0` **entry** — the title *A door a stranger can open*, and, as
   written at §4 step 5, the body's *"A new published crate"* and *"The crate is published so
   the binary can be installed"*. Widened from "title" when the body was written, because a
   list that is precise and still short is the defect N2 corrected;
2. `README.md:15`, `cargo install loeres-cli`, landed by P2;
3. `docs/src/architecture.md:16`, *"is published alongside these five"*, landed by Q2.

Measured, not recalled: `CHANGELOG.md:118` is the newest entry marked `published to crates.io`, at
`0.27.0`; `:20` and `:73` mark `0.27.2` and `0.27.1` explicitly *not published*; and no version of
`loeres-cli` has ever been published, the crate first existing in `0.28.0`.

**A `0.28.1` repair must name all three.** None of the three is being reworded, because there is no
honest wording that describes the door's distribution without claiming it — the only alternative was
to defer the architecture sentence past the tag, which would ship a book whose inventory chapter
omits the door, the defect Q2 exists to fix. A repair list naming one site of three is worse than
none: it reads as complete.

### 7.4 `loeres-cli`'s library target is published surface nobody designed

Accepted in review 153 §9 on two conditions, both met: the crate doc and README now disclaim it, and
N4 brought it inside `check-public-api`. It remains true that `cargo add loeres-cli` offers a
stranger `read::read`, `solve::solve` and friends. Pre-1.0 bounds the obligation; `0.28.0` is where
that surface first becomes real, and the first slice that wants it narrower should say so before
`1.0`.

### 7.5 The undefined phase-state literals ship again

**Citation corrected.** This section first read *"F17 ships again"*, meaning
`rfcs/handoffs/release-0.27.2/scope-and-decision-points.md`'s F17. But **this** release's
`scope-and-decision-points.md` has its own F17, about deferring a standard-format reader, and §1 of
this file has no F17 at all — so the bare label pointed a reader at the wrong fact in the nearest
place they would look. Named in full below. `release-0.28.0/scope-and-decision-points.md:205`
already writes it correctly as *"(`0.27.2` scope F17)"*; this file did not.

The three phase-state literals still have no defined meanings (`deferred`, `scheduled`, `shipped`);
RFC 053 fixes the set and defines none. Phase III's two explanatory paragraphs exist because no
literal is simply true of a part-landed phase, and §6 step 5 removes the need for one of them
without removing the gap. Recorded, deliberately unscheduled, and now **used twice** — once for
`scheduled` in `0.27.2` and once for `shipped` here. Source:
`rfcs/handoffs/release-0.27.2/scope-and-decision-points.md:42`.

### 7.6 The external design's crate inventory predates the door

`docs/specs/loeres-external-design-v1.md:1296`'s *Decision* line enumerates the five by name, and
`:1460`'s acceptance checklist reads *"Defines all five
required public crates"*. `loeres-cli` is a sixth **published** crate but deliberately not a library
(§7.4), so whether the external design should define it is a design question, not release mechanics.
**Not in this cut.** Recorded here so the next reader does not mistake the silence for agreement.
