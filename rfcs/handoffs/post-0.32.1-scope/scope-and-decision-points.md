# Scope and decision points — the cycle after `0.32.1`

**Architect, 2026-12-21.** Created at the post-release bump, which is where it has to be created:
`check_deferral_register_confirmed_this_cycle` fails when the newest scope directory names an older
version than the newest released one, and RFC 068 S6 fails once per register row this document does
not name.

**Strategic content grows in later commits that edit this file in place**, as `0.32.0`'s equivalent
did under its Amendment 1. What cannot wait past the bump is §1. **The ranking and the version
recommendation are deliberately not here yet** — they are written when the owner asks for the cycle
to be scoped, because a ranking produced before that request is a ranking nobody asked a question
of, and this project has already paid once for re-ranking a settled question to no effect
(`D1`'s retired `release:` trigger).

## 0.1 Amendment 1 (2026-12-21) — the two carried decisions, tested

Added when the owner asked for each carried decision to be reviewed against the philosophy. The
test is `rfcs/handoffs/post-0.32.1-scope/philosophy-test.md`, and **it corrects this document in
two places**, both the architect's own framing:

- **§3.1's remedy is wrong.** RFC 056 §S3 fixes the page's substance as four items and the
  compressed-archive digest is not among them, so removing it restores the page to its own
  specification and needs **no RFC amendment** — the opposite of what §3.1 says.
- **§3.1's and §4's ordering cost does not exist.** *"Release machinery must not change in the
  release that uses it"* is RFC 056's own scheduling rationale, not a project convention — it
  occurs **zero** times in `docs/src/development.md`, RFC 021 and RFC 000 — and `0.32.1` set it
  aside anyway, when S1 changed `release-gate` and `0.32.1`'s own cut ran the change.

**§3.1 and §4 below are corrected in place rather than left standing**, because this document is
read as current state, not as a record.

## 0.2 Amendment 2 (2026-12-21) — `0.33` scoped

Added when the owner asked for `0.33` to be scoped against the philosophy. §5 is that scope.
**Its answer is that there is no `0.33.0` to scope, and that is a measured finding rather than an
absence of work.**

## 0.3 Amendment 3 (2026-12-21) — `D11` retired, and a correction to the architect's reading

**`D11` is gone from `rfcs/deferral-register.md`.** §1 below records what was measured on
2026-12-21 and stays as that record; the register now carries **14** rows, not 15.

**Why retired rather than re-measured.** Two independent defects, both measured:

- Its closure check pinned `awk 'NR==166' docs/src/development.md`. This cycle's own R3 edit
  inserted ten lines at `@@ -72,6 +72,16 @@`, moving the 87-character line to **`:176`** with its
  text unchanged. The recorded command now returns **0**, so it would read as closed.
- Its premise cites an *"80-character prose convention"*. A repo-wide search for
  `80-character|80 characters|80-col|eighty character` across `.md`, `.rs`, `.toml` and `.yml`
  returns **one line — D11's own row**. The 100-character gate is cited in six other documents.
  Meanwhile the same file carries **over 250** non-table prose lines above 80 characters, one at
  **108** and one at **102**. The row named one line under a rule nothing states.

Rule 6 deletes a retired row rather than striking it, and names the closing release in
`CHANGELOG.md`; the `0.32.2` entry carries that line.

**A correction the architect owes, in the same breath.** The retirement was proposed alongside a
second change — dropping the register's release-named column — on the stated ground that it named
a finished cycle and had no next value now that there is no `0.33`. **That ground was false, and
the proposal is withdrawn.** The column is `Confirmed`, and rule 4 says it *"records the cycle that
last did it"* — a past fact, not a due date. It is asserted by
`check_deferral_register_confirmed_this_cycle`, which derives the cycle from the newest
`rfcs/handoffs/post-*-scope/` directory and
fails on any row that disagrees; ``post-`0.32.1` `` is therefore correct and stays correct until a
new scope cycle begins. Rule 5's escalation is counted in cycles, not dates, so a project at rest
cannot go stale. **The register's schema is right as it is and nothing about it changes.**

## 1. The register, re-confirmed row by row

**15 rows**, every one named bare below, because the gate requires it and a range names none of
them. Measured 2026-12-21 at the post-release tree, after `0.32.1` was published.

| row | state 2026-12-21 |
|---|---|
| `D1` | Phase V still deferred — its own check returns **1**, re-run. The packager/consumer event has not occurred |
| `D2` | Phase VI still deferred — its own check returns **1**, re-run. The auditor event has not occurred |
| `D3` | the corpus is **68** files, the figure the 28-file decision rested on — re-run, matching |
| `D5` | `grep -o 'loeres::[A-Za-z]*' docs/src/cli.md \| wc -l` is **4**, equal to `DOOR_EXIT_TRAITS`' four members — re-run, matching |
| `D6` | the constant has **4** members — re-run against the **corrected** check, which `0.32.1` S3 pointed at the definition rather than at an importer. First cycle in which this row's check reads the thing the row controls |
| `D7` | `cargo xtask published-metadata` real exit **0** — re-run, no instance of either blind path exists |
| `D8` | **0** `#[test]` items in `device-size-reference` — re-run, matching |
| `D9` | the generator still emits the `-v` suffix unconditionally, **1** — re-run, row stands |
| `D10` | the fixed `not performed or authorized` string is still emitted, **1** — re-run, row stands |
| `D11` | **Retired 2026-12-21 — see §0.3.** As measured that day: `docs/src/development.md:166` is **87** characters — re-run, matching |
| `D12` | `CHANGELOG.md`'s >100-character non-table line count is **19** — re-run and matching. **`0.32.1`'s own entry inherited none**: its longest line is 98 |
| `D13` | the `review-evidence` near-miss count is **2** — re-run and matching |
| `D14` | `grep -c 'yanked in' CHANGELOG.md` returns **0** — re-run; no release entry records a yank |
| `D15` | `grep -c 'CARGO_TERM_COLOR' xtask/src/checks/doc_build.rs` returns **0** — re-run; still unpinned, row stands |
| `D16` | `grep -c 'no machine-readable output' docs/src/cli.md` returns **0** — re-run; the promise is gone and this row is the only place the capability is tracked. **RFC 073 §4 is held here** |

**All fifteen re-run at this commit, every one matching the value its row records, and no trigger
has fired.** Thirteen were measured directly; `D7` is a gate's real exit status and `D13` is read
from `cargo xtask check`'s own near-miss count, both captured at this tree.

## 2. The position, measured 2026-12-21

| fact | value |
|---|---|
| newest released | `0.32.1`, tagged and distributed 2026-12-21 |
| newest published | `0.32.1`, six crates, **six** index `cksum` comparisons, six matches, `yanked=false` on all six |
| this tree | `0.32.2`, all seven apex documents |
| `Last reconciled` | `0.32.1`, all seven apex documents |
| tags | **65** |
| `Implemented scope` | RFCs `001-046, 048-068, 071-072` |
| stranger path | `cargo install loeres-cli --version 0.32.1 --locked` into an empty root, real exit **0**; `loeres --version` prints `loeres 0.32.1` |

## 3. What is carried into this cycle

Each item below was already enumerated, is still open, and is named here with its current
measurement rather than with the measurement it was written against.

### 3.1 E1 / C12 — the release page publishes a digest that matches nothing a reader can download

**This is the only carried item that `0.32.1` made worse by shipping.** It is now measured on
`0.32.1`'s own page, which is the fourth instance:

- the live page states the build's compressed archive hashed
  `7a74609fff1dd534ff2eb62cf3a2a0be8788abe595e2e14b39812cebcefda376`;
- the same sentence rendered from the same tag on the architect's machine gives
  `d88a37791855d5b619f96baff2efc1dc105496fdc7ae57ed21595665d7614c1c`;
- the release's `assets` list is **empty**, so neither digest names an object any reader can
  download.

So the two renderings of *"this build's compressed archive"* do not agree with each other, and
neither describes anything reachable. **The remedy is a template edit**: RFC 056 §S3's four
required items do not include this digest, and RFC 028 §11 item 2 keeps it in `EVIDENCE.md`, where
the file it names exists beside it. Nothing is dropped and no RFC is amended — see
`philosophy-test.md` §1.2. **The ordering objection that held it three times does not exist**
(§0.1). **It ships again in every release until it is answered.**

### 3.2 E6 — C9 and C10, triggered since `0.31.1`, now through a third cycle

C9 is the `CHANGELOG.md` restructure to keepachangelog 1.1.0 (**4719** lines, **64** entries at the
time of measurement) and C10 is the documentation audit (**3066** lines across `docs/src/`). Both
were triggered by `0.31.1` shipping. Neither has begun, and `0.32.1` is the second cycle to pass on
the fired trigger. Cut plan §8 decision 3.

### 3.3 E7 — the pointer that was never written

One sentence pointing `docs/src/development.md`'s post-release section at the cut plan's §6
derivation (review 193 §3). **Measured again at this commit: `grep -c 'cut.plan'
docs/src/development.md` returns `0`.** It was dropped from the `0.32.1` handoff after being ranked
*"with E2"*, which was the architect's own enumeration mistake and is recorded as such.

### 3.4 The publication date is ungated, and the same reconciliation row failed twice

`0.32.1`'s cut repaired `docs/src/specifications.md`'s false publication date for `0.32.0`
(2026-12-19 for an event on 2026-12-20 JST). **While writing this cycle's row 4 the architect found
the same reconciliation had failed a second way in the same paragraph**: the rolling narrative that
leads *"What is on crates.io."* skipped `0.32.0` entirely, so a reader was told the newest published
version's number and nothing about what it does. That is repaired in this commit alongside
`0.32.1`'s own sentence.

`release_table_crates_io_paragraph` (`xtask/src/checks/doc_currency.rs:3320`) asserts the lead
sentence's version and the `RFCs` list. It reads neither the date nor whether the narrative names
the release. **Two defects in two cycles, in the same paragraph, both invisible to the gate that
owns it** — which is the case for gating it, and the reason a gate is not a patch-release change is
the only reason it was not written at the cut.

### 3.5 RFC 073 sits in `rfcs/accepted/` with `0.32.0` having implemented all but §4

`D16` holds §4. No gate objects: `status_matches_folder` is satisfied. Whether a partly-deferred
RFC moves to `rfcs/done/` is a governance question no document answers, and it is not urgent — it
reaches a maintainer editing a governance folder, never a user typing a command.

## 4. Decision points

Three of the `0.32.1` cut plan's four decisions were answered by the cycle itself. **Two remain
open and both are the owner's.** Neither was blocking, and both have since been tested against the
philosophy — which changed what each of them costs, so neither is carried here unchanged.
**`philosophy-test.md` §4 supersedes the wording they were first given.** In short:

1. **E1 — answered 2026-12-21: fix it, as S1 of the repair.** **Cost of fixing:** one deletion in
   `render_release_notes` and its unit test; no RFC amendment; no gate verdict changes. **Cost of
   holding:** 16 release pages carry it today and every future one adds another, under the
   paragraph written to prevent that exact confusion. The fix lands on `main` and appears on the
   next release's page, whichever release that is.
2. **E6 — answered 2026-12-21: split, as S2-S4.** C9's completeness and link defects are
   user-reachable and
   gate-shaped — **two published versions have no entry**, one entry names a version that was
   never released, and **34 version links are dead**. The keepachangelog bucketing is a separate
   question and **the architect now recommends against it**, on measurement. C10 is one required
   finding, not three, and its size turns on a question `post-0.31.0-scope` §8.2 put to the owner
   and never had answered.

## 5. `0.33` — the scope, 2026-12-21

**Asked for by the owner. Every figure below was measured at `8742db3`, and the five enumeration
sources were run rather than recalled.**

### 5.1 The direct answer

**There is no `0.33.0`.** Not "none yet" and not "none that is ready": the project has no source of
minor-version content that it can act on by itself. Three independent enumerations terminate, and
they terminate in different documents, which is why this is reported as a position rather than as a
gap.

### 5.2 Source 1 — RFC 047's properties A-G

Read at `rfcs/accepted/047-the-state-worth-aiming-at.md:237-243`, each tested:

| | state 2026-12-21 |
|---|---|
| **A** | **holds, measured end to end today.** `cargo install loeres-cli --version 0.32.1 --locked` into an empty root, real exit **0**; a `[problem]` file copied from `docs/src/cli.md` solved by the installed binary — `x = [0.500000, 0.000000]`, `status = 0 (solved)`, real exit **0**. No clone, no Rust written. The printed numbers also obey the `0.32.0` rule in the shipped binary: `0` plain, `1e-10` scientific |
| **B** | **breached, and only where the approved repair reaches.** 34 dead version links, two published versions with no entry, a release-page sentence no test asserts, and a crates.io paragraph whose date and narrative are ungated. S1-S4 are exactly these |
| **C** | **holds.** Twelve digests for `0.32.1` measured at the tag and six compared against the index's own `cksum`, six matches, `yanked=false` |
| **D** | **holds.** `0.31.0` and `0.31.1` made refusal first-class and `0.32.0` added the infeasibility evidence; `SolveStatus` is unchanged and the door's five refusal statuses are documented and gated |
| **E** | **holds.** Unchanged since `0.29.0` narrowed the door |
| **F** | **holds, empty.** `git diff --name-only` over the three crates returns nothing |
| **G** | **breached by the same things as B.** `CHANGELOG.md` states *"All notable changes to Loeres are recorded here"* while two published versions are absent — a release list a current-facing document states and the workspace contradicts, asserted by nothing |

**So the properties name the approved repair and nothing else.** After S0-S4 land, all seven hold.

### 5.3 Source 2 — the destination sequence

`rfcs/destination-sequence.md`: **Phases I, II, III and IV are `shipped`. Phases V and VI are
`deferred`**, and the file ends at VI. Both deferrals are `event:` triggers — `D1` waits for a
packager or consumer to ask for a prebuilt artifact, `D2` for an auditor to ask to run this
project's gates against a published artifact. **Neither is an action this project can take.**

### 5.4 Source 3 — the milestone specification

`docs/specs/loeres-roadmap-milestones-v1.md:12-18`: Milestones 1 and 2 complete; Milestone 3's
only stated shortfall is *"Cross-layer conformance is an enforced bounded smoke corpus, not broad
numerical parity"* — which is **`D3`**, whose trigger has not fired. **`grep -c 'Milestone 4'`
returns `0` in that file and in `ROADMAP.md`. There is no Milestone 4.**

### 5.5 Sources 4 and 5 — the register, and what escaped it

The register's **15** rows were re-run at `248fedb` (§1) and again confirmed here: **no trigger has
fired.** And nothing live escaped it: of the files naming a deferred or forwarded item outside
`rfcs/deferral-register.md`, the only current-facing hits are in `ROADMAP.md`, and **every one is a
historical resolution** (*"Resolved — implemented (v0.11.0)"* and its siblings) except `:246`, whose
deferral to RFC 008 was implemented at `v0.13.0`.

### 5.6 The one thing that could make a minor, and why it is not scheduled

`rfcs/accepted/` holds four RFCs: **047** (this destination document), **069** and **070** (Phase V,
held by `D1`), and **073**, whose **§4** — a machine-readable rendering of the report — is held by
**`D16`**. `rfcs/proposed/` is **empty**.

`D16`'s trigger is *a script author or downstream consumer asks, **naming what they parse today***.
Re-measured this morning with the other fourteen rows: unfired. Its reasoning is unchanged —
permanent unwithdrawable surface on a door `0.29.0` narrowed on purpose, demand **unmeasured**, and
a format's version field cannot be decided later than its first byte.

### 5.7 The philosophy test

- **P1 — decisive.** Inventing a `0.33.0` so that a `0.33.0` exists is the purest case of the thing
  P1 forbids: surface carried without a live purpose. **"Nothing is owed next" is a legitimate
  state**, and dressing it as a cycle would be the defect, not the remedy.
- **P5 — decisive, by the number alone.** A minor tells every reader that new backward-compatible
  functionality arrived. Publishing one with none misleads before a single line is read — the
  `0.31.1` defect inverted, which this project corrected eight days ago.
- **P4.** The mechanism for choosing what comes next is a **stated destination**, not a version
  number. RFC 047's is reached. Picking work to fill a roadmap-shaped hole is the mechanism that
  happens to pass.
- **P2, P3.** Nothing at stake either way.

### 5.8 What is actually next

**The approved repair, S0-S4** (`rfcs/handoffs/post-0.32.1-scope/implementation-handoff.md`),
landing on `main` with no tag and no publication. The `## [0.32.2] — unreleased` heading S0 creates
is where it accumulates. **If `D1`'s or `D16`'s event fires mid-cycle the number becomes `0.33.0`
and the cut plan renames that heading** — S0 records that the rename is a cut step, because a
renamed placeholder inherits its body and that has cost a release page once.

### 5.9 The decision this scope surfaces, which is the owner's

**It is not "what goes in `0.33`". It is whether this project wants a destination beyond RFC 047's.**
Three answers, with what each costs:

1. **No new destination — maintenance.** Repair what measurement finds; wait for `D1` and `D16`.
   **Cost:** feature work has no home, and candidates accumulate as repair items.
   **Benefit:** every version number this project publishes keeps meaning what semver says it
   means. **Recommended.**
2. **Write an RFC 047 successor** naming what comes after Phase VI. **Cost:** design work with no
   user asking for it, and the standing risk that a roadmap written to fill a hole becomes the
   thing that justifies work rather than the other way round — P4's objection.
   **Benefit:** feature work gets a stated test again.
3. **Pull `D16`'s trigger deliberately** — ship RFC 073 §4 without waiting to be asked.
   **Cost:** permanent unwithdrawable public surface on a door narrowed on purpose, with demand
   still unmeasured; it is the single irreversible step in RFC 073, and a format's version field
   cannot be decided after its first byte. **Benefit:** a real `0.33.0` with real content.
   **Not recommended** — the reasoning that deferred it survived re-measurement this morning and
   nothing about it has changed.
