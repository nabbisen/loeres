# Release `0.30.1` — cut plan

**Author.** architect. **Date.** 2026-12-12. **Authorized.** The owner authorized the cut on
2026-12-12, conditioned on review 166's N5 and N6 closing first.

**Precondition, not a step.** N5 and N6 are open — see
`rfcs/handoffs/release-0.30.1/implementation-handoff.md` §7. **Nothing in §4 begins until both are
closed and reviewed.** They are one gate clause each; neither changes anything this plan derives.

## 0. How this plan differs from `0.30.0`'s, deliberately

`0.30.0`'s §6 and §7 were right where they were **derived** and wrong where they were **carried**,
and the same was true of `0.29.1`'s and `0.27.0`'s. So every step below was re-measured against this
tree today. Four differences are not cosmetic:

1. **This is a patch, so no version moves at the cut.** `0.30.1` is already the workspace version
   (`Cargo.toml:36` and the six pins at `:45-50`), set by `0.30.0`'s post-release commit. The
   convention is `docs/src/development.md:371-377`: a release that *fixes a defect, or only measures
   or documents* ships the patch already on `main` and nobody bumps. **No step in §4 edits a version
   string.** The bump happens once, in §6, to `0.30.2`.
2. **The README step is dead this time, and `0.30.0`'s plan is why I checked.** At `0.30.0` the
   README's four dependency minors were **live** and a copied plan would have skipped them.
   Re-measured now: `major_minor("0.30.1")` is `0.30`, and `README.md:35`, `:36`, `:39`, `:40`
   already read `"0.30"`. **So §6 row 2 is a no-op, measured, not assumed** — the reverse of last
   time, which is exactly why it is re-derived rather than inherited.
3. **The coverage pin is a planned step, not a surprise.** At `0.30.0` the test
   `governing_scoping_findings_examines_exactly_three_rfcs_…` exited **101** mid-cut with
   `left: 4, right: 3`, and the cut commit had to be amended. It now reads `…exactly_four_rfcs_…`
   (`xtask/src/checks/doc_currency.rs:5112`) and RFC 067's `Governing scoping` field names
   `rfcs/destination-sequence.md`'s **Phase VI** (`:20-22`), so moving RFC 067 into `rfcs/done/`
   makes the examined set **five**. **§4 item 1 carries the update.** The pin's own doc comment says
   `cargo xtask check` does not run the suite, so it surfaces in `release-gate` — which means the
   step must be done *before* §4 item 2, not discovered by it.
4. **Publication can now assert its own result, for the first time.** `0.30.1` adds
   `published-identity --against-registry` (RFC 067 S2). §5 gains item 8: the release verifies its
   own published bytes against the registry index, which no previous release could do.

## 1. Measured facts — `e10e846`, 2026-12-12

**Re-measured at the head the cut will branch from, not carried from this plan's first draft.** It
was written at `fa6c483`; reviews 166-169 and four implementation rounds have landed since, and two
of the figures below moved.

1. `main` is at `e10e846`. CI green on each pushed predecessor; green on `e10e846` itself is §4
   item 3's precondition, not a fact yet.
2. Workspace version `0.30.1`: `Cargo.toml:36` plus six pins at `:45-50`. **8** tracked lockfiles
   (`git ls-files '*Cargo.lock'`).
3. `rfcs/done/` holds **66** files, highest numeral `066`. `rfcs/accepted/` holds **two**: `047` and
   `067`. At the cut `done/` becomes **67** and the rendered scope becomes `001-046, 048-067` — the
   gap at `047` is unchanged and is RFC 047 itself, still Accepted.
4. The seven apex documents carry `This tree: **0.30.1**`, `Last reconciled repository release:
   **0.30.0**`, `Implemented scope: **RFCs 001-046, 048-066**`: `ROADMAP.md:15-17`,
   `docs/src/introduction.md:4-6`, `docs/src/specifications.md:17-19`,
   `docs/src/threat-model.md:18-20`, `docs/specs/loeres-external-design-v1.md:9-11`,
   `docs/specs/loeres-requirements-v1.md:13-15`,
   `docs/specs/loeres-roadmap-milestones-v1.md:8-10`.
5. `CHANGELOG.md`'s `0.30.1` entry is **130 lines** — it was 75 at this plan's first draft; the
   four review rounds each added a paragraph — heading `## [0.30.1] — unreleased`, status line
   `**Release status:** unreleased`.
6. `cargo xtask check` real exit **0**, 21 summary lines, 21 PASS, 0 FAIL, **2** near-misses.
   `cargo test --workspace --all-features` real exit **0**, 18 result lines, **904** passed.
   `cargo xtask release-gate --intended-tag 0.30.1` real exit **0** (review 166 §6).
7. **Corrected 2026-12-12 at execution — this item was wrong; see §9.** It considered only
   Phase VI, and RFC 067's `Governing scoping` field names **two** numerals. The original text
   follows, with its Phase VI reasoning intact and still correct. Phase VI is `deferred` and names
   `**RFCs.** 066, 067`. **Read from the code, not assumed:**
   `phase_rfc_findings`'s doc comment states *"`deferred` stays entirely unconstrained,
   deliberately … Phases IV, V and VI must not start failing the moment this branch lands."* So
   RFC 067 entering `done/` demands **no** state change, and RFC 067's own `Governing scoping`
   claim that Phase VI *"stays `deferred`"* is consistent with the gate. **No decision is owed
   here**, unlike `0.30.0`, where Phase IV had to flip.

## 2. What this release contains

RFC 067 S1-S4, four slices, plus the **five** review rounds that corrected them (165-169). The diff
`05cacb9..e10e846` touches **fourteen** paths and no others, in two groups. Shipped surface:
`crates/loeres-cluster`, `crates/loeres-device`, `xtask/src/checks/doc_currency.rs`,
`xtask/src/checks/published_identity.rs`, `xtask/src/checks/published_metadata.rs`,
`xtask/src/checks/conformance.rs`, `docs/src/verification.md`, `docs/src/development.md`,
`CHANGELOG.md`, `Cargo.lock`. Record only: `rfcs/handoffs/release-0.30.1/cut-plan.md`,
`rfcs/accepted/067-an-identity-a-stranger-can-finish-checking.md` (Amendment 2),
`rfcs/handoffs/release-0.30.1/implementation-handoff.md` (§7) and `rfcs/review-evidence-index.md`
(rows 165 and 166) — the architect's own commits, which a first draft of this section omitted while
claiming "nothing else", and which `git diff --name-only` then named.

**Property F holds over the whole range** — `git diff --stat 05cacb9..e10e846 -- crates/loeres
crates/loeres-backend-static` is empty, so no kernel changed.

Reviews: `165` (slices, three findings), `166` (follow-up, N1-N3 closed, N5/N6 raised). Both
registered in `rfcs/review-evidence-index.md` at **179** rows.

## 3. Before the cut: `CHANGELOG.md`'s entry

One edit, matching `:76`'s shape for `0.30.0` exactly:

- `## [0.30.1] — unreleased` → `## [0.30.1] — <cut date> — <title>`.

The `**Release status:**` line **stays `unreleased`** through the cut commit and the tag. It moves
in §6 row 1 and never before: it is the input every derived step reads, and `release-gate` requires
the tagged revision to carry `unreleased`.

**No identity block is added here.** The digests cannot exist until the crates are published.
Forgetting it later is a measured real exit **1** (review 161 §1).

**The entry carries no present-tense publication prose, and here is the search.** `0.30.0`'s §9
instructed this plan to carry a step for it, because the `0.30.0` entry said *"`0.30.0` is not
published"* and publication made that false inside the release's own entry. Searching the `0.30.1`
entry for `is not published|is published|not yet published|will be published|unpublished` returns
**nothing**. **So no step is owed** — the forwarded instruction is discharged by measurement, not
by omission.

## 4. The cut, in order

**Not before N5 and N6 are closed.**

1. **The cut commit**, one commit, five parts — `cargo xtask check` sees them together and they are
co-dependent: - **RFC 067 moves** `rfcs/accepted/067-an-identity-a-stranger-can-finish-checking.md`
→ `rfcs/done/`, Status line becoming `**Status.** Implemented (v0.30.1). Amendments 1 and 2 were
made while Accepted, under RFC 000's in-place-amendment rule.` **That form is measured, not
composed**: `rfcs/done/059-assertions-that-hold-what-they-claim.md:3` carries it verbatim for its
own two amendments, in `done/`, with the suite green. Both of RFC 067's amendments were made while
Accepted, so `053`'s mixed form does not apply. `check_done_rfc_amendments_are_named_by_status`
makes naming them mandatory under `done/`; `parse_design_freeze` forbade it while Accepted. This
step is where that resolves. - **`rfcs/README.md`'s row moves** out of the Accepted table — leaving
`047` alone there — into the Done table after `066`, link rewritten to `done/067-…`, Status cell
rewritten to match the file's. `check_rfc_index_entry` requires exactly one row carrying the new
link and the row's status to match the folder's lifecycle. Notes carries forward, both amendment
sentences included. - **The apex `Implemented scope` becomes `RFCs 001-046, 048-067`** in all seven
documents of §1 item 4, byte-identical. `implemented_scope_at` reads `rfcs/done/` directly, so this
is neither optional nor deferrable. - **The coverage pin**: rename
`governing_scoping_findings_examines_exactly_four_rfcs_on_the_real_tree_and_is_clean` to
`…exactly_five_rfcs…` and update its expected count to **5**. Re-measure the figure from the tree
rather than incrementing: the pin's own doc comment asks the new RFC to be declared here instead of
letting the figure drift. `0.30.0` learned this by exiting `101` mid-cut. - **`CHANGELOG.md`'s
heading gains its date and title** (§3). The status line does not move. - **No Phase state changes**
(§1 item 7), **no version strings** (§0 item 1), **no README edit** (§0 item 2). Each of those is a
step a copied plan would have carried.

   Then `cargo xtask check` — **real exit status, captured directly, never read off a pipe** — 21
   summary lines and no more than the two baseline near-misses.
2. **`cargo xtask release-gate --intended-tag 0.30.1`** on a clean tree. Record the evidence path.
   §1 item 6's run predates the RFC move, the apex scope change, the pin update and the titled
   heading, and is **superseded**. This run also executes the suite, which is where the pin would
   have surfaced had item 1 omitted it.
3. **Push the cut commit, and watch CI go green on it, before the tag exists.** The tag is not
   pushed until the cut commit's three workflows are green.
4. **Tag**: annotated and PGP-signed, message `Loeres 0.30.1 — <title>`. Verify the signature, and
   that the tag peels to the pushed cut commit.
5. **Compute the RFC 028 anchor three ways** — SHA-256 of the **uncompressed** tar. The compressed
   digest is **not** expected to reproduce and must not be recorded as the anchor. Cross-check with
   `git archive --format=tar 0.30.1 | sha256sum`, **no `--prefix`**. Ways 2 and 3 must agree before
   the value is used.
6. **Push the tag, then resolve runs by listing them for the pushed revision** and confirming the
   set is complete — never by filtering on a name. The second workflow's name is **`release page`,
   with a space**; a watcher filtered on `release-page` matches nothing and its silence reads as
   "nothing to wait for". `gh run list --commit <sha>` also returns nothing here: use
   `gh run list --limit N` and filter `headSha` locally. **Five** runs are expected.
7. **Verify the release page** is live, non-draft, non-prerelease, title exactly `0.30.1`, notes
   carrying the entry's heading and the anchor. `assets: 0` is this project's convention and is not
   a defect.

## 5. Publication — separately authorized, and irreversible

`docs/src/development.md:240-242`: publication is authorized separately from distribution and is run
by the architect **and** the project owner. **It is not authorized by this plan.**

1. **From the tag, in a detached worktree, never from `main`** — `Cargo.lock` is packaged, so a
   `main` that has moved past the tag ships different bytes under the version the tag names.
2. **Order, six crates, the sixth forced:** `loeres`, `loeres-backend-static`, `loeres-backend-std`,
   `loeres-device`, `loeres-cluster`, **`loeres-cli` last** — `PUBLISHED_CRATES`,
   `xtask/src/checks/published_metadata.rs:113-120`.
3. **`cargo publish --dry-run -p <crate>` before each real publish** — a dependent's dry-run *is*
   the propagation check for the one before it.
4. **Credentials are not this plan's business.** No step reads, inspects, writes or looks for a
   crates.io token. A credential failure is **reported, and stops**; it is not worked around.
5. **Irreversible.** A published version can be **yanked, never replaced**.
6. **Verify against `index.crates.io` per crate**, not against `cargo`'s own output.
7. **Record the twelve digests** from the published `.crate` files — six package digests against
   each crate's registry `cksum`, six content digests by RFC 066 §2.1's algorithm.
   `cargo xtask published-identity --check` must give real exit **0** against them before §6's
   commit.
8. **New: `cargo xtask published-identity --against-registry`, real exit `0`.** This is RFC 067 S2's
   whole purpose and the first release that can run it. It needs the recorded block in place, so it
   runs after item 7's block is written and before the version bump — the window §6.3 defines.
   Six lines, *"registry cksum matches recorded package digest, yanked=false"*.
9. **RFC 067 §7 proof 7, as Amendment 2 rewrote it.** `cargo test` inside the extracted `.crate` of
   **each carrying crate**, with the **number of tests executed stated per crate and non-zero** —
   an exit status alone is not the proof, because review 165 measured `0 passed` at real exit `0`.
   Two commands, and the device one needs its feature:
   - `cargo test -p loeres-cluster --test conformance_smoke` — expect **5** tests.
   - `cargo test -p loeres-device --features owned-arrays --test conformance_smoke` — expect **3**.
   Also measure the **no-feature** device command and record real exit `101` with the message
   naming the flag: that is N1's guard, observed on the published artifact.
10. **Then the stranger path**, as at `0.30.0`: `cargo install loeres-cli` into an isolated root
    outside the workspace, run it on the door chapter's §2 problem file, `diff` against the
    chapter's documented output block — **ten of ten lines, or stop** — and `loeres --version`
    printing exactly `loeres 0.30.1`.

## 6. The post-release commit — **derived**

### 6.0 The derivation, re-run rather than copied

**Method, unchanged and still correct:** enumerate what actually reads publication state and let the
step list fall out. `newest_published_version` (`xtask/src/checks/doc_currency.rs:2004`) derives it
from `CHANGELOG.md` alone, threaded to two consumers — `check_readme_requirements` (RFC 060 clause
1, reduced to `MAJOR.MINOR` inside) and `check_release_table`. A third, separate dependency:
`changelog_marks_released`, called on the apex `last_reconciled`.

**What re-running changed, in both directions:**

- **Consumer 1 is dead this time.** `major_minor("0.30.1")` is `0.30` and the README already reads
  `"0.30"` at `:35`, `:36`, `:39`, `:40`. At `0.30.0` this row was live and carrying the previous
  plan would have skipped it; here, carrying `0.30.0`'s plan would have *added* a no-op edit to four
  lines a stranger reads first. **Both directions of the same error, one release apart.**
- **The new row's `Carries RFCs` must read `001-046, 048-067`**, re-derived from `rfcs/done/` at 67
  files, not copied from the row above. `release_table_lineage` only asserts the last row's maximum
  does not *exceed* the apex scope, so `048-066` would **pass the gate and be false**.
- **`rfcs/destination-sequence.md` is not touched here** — nor in the cut commit this time. Phase VI
  already names `066, 067` and stays `deferred` (§1 item 7).
- **No step is owed for present-tense publication prose** (§3's search).

### 6.1 The derived set

| # | Site | Driven by | `0.30.1` note |
|---|---|---|---|
| 1 | the `0.30.1` **status line** | the input that flips everything else | — |
| 2 | README's four dependency minors | consumer 1, clause 1 | **dead** — already `"0.30"`; measured, not assumed |
| 3 | the **release table**'s new `0.30.1` row | consumer 2, row-set symmetry + lineage | `Carries RFCs` is `001-046, 048-067`, re-derived |
| 4 | the **`What is on crates.io.` paragraph** → `0.30.1` and its RFC range | consumer 2, clause 5 | **only if published** |
| 5 | apex **`Last reconciled`** → `0.30.1`, **`This tree`** → `0.30.2`, all seven files | `changelog_marks_released` + RFC 024's strict `>` | `Implemented scope` already moved in the cut commit |
| 6 | `## [0.30.2] — unreleased` **with its `**Release status:** unreleased` line**; version + 6 pins + 8 lockfiles → `0.30.2` | `docs/src/development.md:402-408` | the next patch |
| 7 | the **`**Published artifact identity.**` block** in the `0.30.1` entry | RFC 066 S1; `doc-currency` requires **exactly one** | **only if published**; omitting it is a measured real exit **1** |

Row 4's lead sentence is read by `paragraph_states_newest_published` as a **prefix** —
``The newest published version of every Loeres crate is `0.30.1`,`` — not as a substring anywhere in
the paragraph.

### 6.2 Two branches, because publication is separately authorized

**If `0.30.1` is published:** rows **1, 3, 4, 5, 6, 7** — row 2 is dead either way. Status line:
`**Release status:** released (tagged <date>, distributed <date>); published to crates.io`. Rows 4
and 7 **must** move in the same commit as row 1: `newest_published_version` flips the instant the
status line lands, so every half-done state fails the gate.

**If `0.30.1` is distributed but not published:** rows **1, 3, 5, 6 only**. Status line ends
`; not published to crates.io`; row 4 keeps naming `0.30.0` and row 7 is not written.

**The final `"; "`-separated clause is what `is_published` reads, never a substring** — because
`not published to crates.io` contains `published to crates.io`.

### 6.3 Fixed values, re-measured at execution rather than trusted here

- The release table's `Shipped` cell equals the **`distributed`** date from the status line, which
  `release_table_shipped_is_distributed` compares directly — not the tag date.
- `Carries RFCs`: re-derive from `rfcs/done/`, which will hold **67** files.
- **8** tracked lockfiles. The eight `cargo update` commands are listed verbatim at
  `docs/src/development.md:410-424`. **Run all eight literally.** They were once passed through an
  unquoted shell variable and seven silently did nothing: in zsh an unquoted `$var` is a single
  word, and the failure is invisible because the exit status is `0`.
- The lockfile diff must be **our own version strings only**: filter for any changed line that is
  not a version string and expect that filter to produce nothing.
- **`published-identity --check`'s window is the tag's tree, or a pre-bump tree carrying the
  block, and nothing else** — measured at `0.30.0`, not reasoned. After the bump, on a clean tree at
  `0.30.2`, it gives real exit **1** with `loeres` alone packaging and the other five at `101`,
  *"failed to prepare local package for uploading"*; it never reaches the CHANGELOG comparison. Run
  it, and `--against-registry`, **before** row 6.
- `cargo xtask check` real exit **0**, 21 summary lines, no third near-miss, after the commit. Then
  push and resolve CI by listing runs for the pushed revision.

## 7. Risks

### 7.1 The two findings that hold the cut are about gates, and gates are what this release adds

N5 and N6 are both *"a claim nothing asserts"* — the defect class RFC 067 exists to remove. Closing
them touches `doc-currency` and adds a gate that runs a test expecting failure. **A gate that
asserts a failure can pass for the wrong reason**: if it accepts any non-zero status it is satisfied
by a compile error. Review 166 §5 requires the panic message to be matched and requires the fix to
be proved two ways, the second being a deliberately broken build. **If that second proof is not in
the next request, the item is not closed**, however green the tree looks.

### 7.2 The pin will be the second thing to fire if item 1 is done out of order

The coverage pin surfaces in `release-gate`, not in `cargo xtask check`. If §4 item 1 omits it, item
2 fails after the content is committed, and the cut commit has to be amended — which is what
happened at `0.30.0`, where the amend had to be verified **by tree object, not by diff**. The order
in §4 exists for this reason.

### 7.3 Residuals shipping, disclosed and unfixed

**R3, new this release and the one residual the release's own work created** (architect review 169
§3, `rfcs/handoffs/release-0.30.1/implementation-handoff.md` §10). A **coordinated** edit of both
`docs/src/verification.md:167` and `crates/loeres-device/tests/conformance_smoke.rs:97`'s guard
message to another working `loeres-device` command leaves `doc-currency` and `conformance` both at
real exit **0** — measured with `cargo test -p loeres-device --lib`, which runs 10 tests and none of
the twenty fixtures. All seven *drift* modes are held (review 169 §1 enumerates all eight); this one
needs a deliberate two-file edit. **Both commands are correct at the cut**, measured at `5 passed`
and `3 passed`. Closure is one line and carries no count: assert each corpus run's output names the
corpus's own test path. **It must reach the post-`0.30.1` scope document**, not only the review
corpus.

**R4, new at the cut and exposed by the gate that caught the plan's error** (§9, RFC 067 §0.3).
`governing_scoping_findings` treats **any** phase numeral in a `Governing scoping` field that also
cites `rfcs/destination-sequence.md` as a claim that the phase governs the RFC's work. RFC 067's
field mentioned a phase **negatively** — *"Phase V is not entered"* — and the gate read it as a
governing claim, real exit **1**. It is the first field in the tree to do so, measured with
`grep -o 'Phase [IVX]*'` over the field. The instance is closed by naming the phase without its
numeral; **the class is not**. Narrowing the gate by detecting negation in prose would be a phrase
blocklist, which property **G** forbids and which exists because one was once mistaken for a
currency check. The mechanism worth scoping is structural — a field that declares its phases in a
list rather than in sentences — and it **must reach the post-`0.30.1` scope document** with R3.

Carried from `rfcs/handoffs/post-0.30.0-scope/scope-and-decision-points.md` §7 and unchanged by this
release: probe-B; the hand-maintained `DOOR_EXIT_TRAITS`; the escape clause's absolute-literal and
`parent()` blind spots; `device-size-reference` having no runnable test target; the `-v0.30.1`
evidence-directory naming on non-publishing runs; `EVIDENCE.md:13`'s stale *"**Publication:** not
performed or authorized"*; `docs/src/development.md:166` at 87 characters; `CHANGELOG.md:26` at 103;
the two baseline near-misses; `ROADMAP.md:42`'s dated `## Next` heading; and the phase-state
mechanism (§3.8). **None is a correctness defect and all are disclosed**; they are not fixed in a
patch whose scope is RFC 067. **Each now has a row in `rfcs/deferral-register.md`** carrying its
trigger and its closure check, on the owner's instruction after this release that every deferral be
controlled against the schedule — so this paragraph is the explanation and the register is the
control.

### 7.4 Phase V remains blocked, and this release does not change that

RFC 047 §5 item 2: the binary-identity question is undecided, and *"no channel that ships a prebuilt
artifact can be entered honestly before it has one"*. `0.30.1` adds no prebuilt artifact. Phase V
stays `deferred` with `**RFCs.** —`.

## 8. Decision points for the owner

1. **The cut is authorized** as of 2026-12-12, conditioned on N5 and N6. No further authorization is
   needed for §4.
2. **Publication is a separate authorization** (§5) and is not granted by that. It is asked for once
   the tag exists and §4 item 7 is verified.
3. **The entry's title** is the architect's to draft; the owner may replace it. It becomes the tag
   message and the release-page notes heading, so it is fixed at the cut.

## 9. Executed — the cut — 2026-12-12

**§4 item 1, the cut commit — `680ec0d`, five parts plus one the plan did not foresee.** RFC 067
moved to `rfcs/done/`; `rfcs/README.md`'s row moved to the Done table after `066`, leaving `047`
alone in Accepted; the apex `Implemented scope` became `RFCs 001-046, 048-067` in all seven
documents; the coverage pin became `…exactly_five_rfcs…` with its message naming RFC 067; the
heading became `## [0.30.1] — 2026-12-12 — What you can finish checking yourself`. **No version
string, no phase state and no README line moved**, as §0 items 1-2 and §1 item 7 derived — each a
step a copied plan would have carried.

**The sixth part: §1 item 7 was wrong, and in the same way `0.30.0`'s plan was wrong.** Moving the
file into `rfcs/done/` gave `doc-currency` real exit **1**: *"RFC 067's Governing scoping field
names Phase V, but `rfcs/destination-sequence.md`'s Phase V RFCs field holds `—`, not 67"*. The
field names **two** numerals — Phase VI, and Phase V in the sentence *"Phase V is not entered"* —
and this plan read the first and called the search done. **§0 item 3 of this very plan cites the
`0.30.0` instance of that error**, where the plan claimed RFC 066's field named no phase and it
named two. Citing a lesson is not applying it. The numerals should have been counted with a
`grep -o 'Phase [IVX]*'`, which is one command and now sits in RFC 067 §0.3.

**Resolved against the gate's premise, not by feeding it.** For Phase VI the premise holds and
nothing changed. For the *channel* phase it does not: the sentence says the phase **is not
entered**, so adding `067` to its `RFCs.` field would have recorded a contribution to a phase this
release deliberately does not advance — read as progress by anyone scanning the file, and read by
`phase_rfc_findings` the moment that state word changes. The fact is stated without the numeral,
naming the phase by its own heading and by RFC 047 §5 item 2. **This is the opposite call from
`0.30.0`'s** — there the fix was to name the RFC back, because there the gate was right — and the
difference is which way the premise ran. Recorded as RFC 067 **Amendment 3**, with the gate's scope
limit (any numeral in a field citing the sequence file reads as a governing claim; this is the
tree's first negative mention) sent to the post-`0.30.1` scope rather than narrowed by detecting
negation, which property **G** forbids.

**§4 item 1's gates.** `cargo xtask check` real exit **0**, 21 summary lines, 21 PASS, 0 FAIL, the
two baseline near-misses and no third. `cargo test --workspace --all-features` real exit **0**, 18
result lines, **904** passed, 0 FAILED — run explicitly because `check` does not execute the suite
and the coverage pin lives there; it is green at five.

**§4 item 2.** `cargo xtask release-gate --intended-tag 0.30.1` real exit **0**, PASS, evidence at
`.git-exclude/release-evidence/680ec0ddbee13d852b8e4cacd24e479b84b67193-v0.30.1`.

**§4 item 3 — CI green before the tag existed.** `ci` `48941676610`, `msrv` `48941676595`,
`no-std` `48941676589`, all `success` on `680ec0d` with no tag in existence. The step the two cut
plans before `0.30.0` omitted, kept and honoured.

**§4 item 4, the tag.** Annotated and PGP-signed. `git tag -v 0.30.1`: *"Good signature from
nabbisen"*, RSA key `25757DA6CBF7022C4E14CCAC1B3066B87DB99A34` — the same key as `0.30.0`. Peels to
`680ec0ddbee13d852b8e4cacd24e479b84b67193`, compared against the pushed cut commit and **equal**.
Message `Loeres 0.30.1 — what you can finish checking yourself`.

**§4 item 5, the anchor, agreeing three ways.**
**`d3c8f9fba2df0bdec776cc6046bfbf409f177ae9560a8aee6c57073e354765e7`** — the gate's own
`EVIDENCE.md` line *"Uncompressed tar SHA-256"*, `git archive --format=tar 0.30.1`, and the same
from the commit SHA, both with **no `--prefix`**. The two archives are byte-identical under `cmp`
(real exit `0`), and each `git archive` exit status was read **directly, not off the pipe into
`sha256sum`**. The compressed digest
`44c25820fe014e87e9a40073078fca8b9bc8a90faa0fef9282de7544f4dfbf43` is recorded and was not expected
to reproduce. **536** tracked files.

**§4 item 6, the runs, resolved by `headSha` and not by name.** **Five** on `680ec0d`, all
`success`: the three above plus `release` `48941893042` and `release page` `48942231773`. The
filter trap §4 item 6 warns about did not fire, because no name filter was used.

**§4 item 7, the release page.** Live at
`https://github.com/nabbisen/loeres/releases/tag/0.30.1`. `name` **`0.30.1`** and `tagName`
`0.30.1` — the title is the tag name, so the workflow rendered it rather than carrying the prose
clause; `isDraft` false, `isPrerelease` false, `targetCommitish` `main`, `publishedAt`
`2026-12-12T06:34:07Z`, **0** assets, this project's convention. Notes **175** lines, first line the
entry's own heading, the anchor at line **134**, and **no `Release status` line** — the workflow
omits it, as at `0.30.0`.

**A plan detail that was stale and is now measured.** `0.30.0`'s §9 recorded the release page's
asset count as `assetCount`. That field does not exist in this `gh`: `gh release view --json
assetCount` is real exit **1** and lists the valid fields, `assets` among them. Read with `assets`,
the value is the expected **0**. Carried here so the next cut's item 7 does not spend a failed call
on it.

**`**Release status:** unreleased` is still in place**, as §3 requires. It moves in §6, and §5 is
not authorized by this plan.

## 10. Executed — publication and reconciliation — 2026-12-12

**Authorized by the owner separately from the cut, as `docs/src/development.md:240-242` requires.**

**§5 items 1-5.** Six crates from a detached worktree at the tag, never from `main`; the worktree's
`git archive --format=tar HEAD` reproduced the anchor
`d3c8f9fba2df0bdec776cc6046bfbf409f177ae9560a8aee6c57073e354765e7` **before** any upload. Order as
`PUBLISHED_CRATES` gives it, `loeres-cli` last, each real publish preceded by its dry-run: twelve
commands, twelve real exit **0**. No step read, inspected or looked for a credential.

**§5 item 6, against the index and not against `cargo`'s output.** Six `index.crates.io` entries
fetched with `curl`, each carrying a `0.30.1` version with `yanked=false`. Compared to
`published-identity`'s independently derived package digests **programmatically, not by eye**: six
of six equal, zero mismatches, asserted in the comparison script.

**§5 item 7.** The twelve digests recorded in the entry. `published-identity --check` real exit
**0**, PASS, from a checkout of the tag carrying the block.

**Why that window is the tag's tree — measured, where §6.3 had only asserted it.** `--check` in the
main tree gave real exit **1** on **all twelve** digests. The cause is not reasoning: every package
embeds `.cargo_vcs_info.json`, and it records the **workspace HEAD sha1** — `5eae73285b…` in the
main tree against `680ec0dd…` at the tag, read out of both `.crate` files. `CHANGELOG.md` is in
**no** package (`tar -tzf | grep -c CHANGELOG` is `0`), which is what makes writing the block into
a checkout of the tag harmless to the bytes, and what makes the recorded block's own sentence —
*"reproduces both from this same tag"* — true as written rather than nearly true. **The next cut
plan's §6.3 should carry the cause, not just the rule**; a rule whose reason is unrecorded is a
rule someone re-derives under pressure.

**§5 item 8 — RFC 067 S2's purpose, met for the first time.**
`published-identity --against-registry` real exit **0**, six lines, each *"registry cksum matches
recorded package digest, yanked=false"*. Run before the bump, inside the window item 8 defines. The
link the architect closed by hand with `curl` at `0.30.0` is now one command.

**§5 item 9, RFC 067 §7 proof 7 as Amendment 2 rewrote it.** Both artifacts downloaded from
`static.crates.io` and their SHA-256 compared to the index `cksum` **before extraction** — match,
both — each extracted into its own new empty directory. `loeres-cluster` carries **28** fixtures at
`tests/conformance/smoke/` and runs **5 tests, 5 passed**, real exit 0. `loeres-device` carries
**20** and runs **3, 3 passed** with `--features owned-arrays`. Both counts match RFC 067
Amendment 1 A1.2's measured figures. **Counts stated and non-zero**, which is the whole of what
A2.2 added after review 165 measured `0 passed` at real exit `0`.

**Two measurements the amended proof does not require, taken because a green result has to be
earned.** Moving the cluster corpus aside **inside the extraction** gives real exit **101** with
three test functions `FAILED` — so the 5 passing tests do read the 28 files, rather than passing
over an absent corpus. And the device command **without** its feature gives real exit **101** on
the published artifact, printing the flag and the full command by name: review 165's N1, observed
where a user meets it.

**A probe of mine that was wrong, recorded because it would have read as a defect.** The first
fixture count ran `find conformance/smoke` and returned **0**, which looks exactly like a package
that ships no corpus. The packaged path is `tests/conformance/smoke/`. The package was right and
the probe was wrong; the tar's own path list settled it in one command.

**§5 item 10, the stranger path.** `cargo install loeres-cli --version 0.30.1` into an isolated root
outside the workspace, real exit **0**. `loeres --version` printed exactly `loeres 0.30.1`, compared
as a whole string. The door chapter's §2 problem file and its documented output block were both
**extracted from the chapter rather than retyped**; `diff` real exit **0**, **ten of ten lines**.

**§6, the published branch: rows 1, 3, 4, 5, 6, 7.** Row 2 confirmed dead by measurement, not
assumption. Row 3's `Carries RFCs` re-derived from `rfcs/done/` at **67** files — `001-046,
048-067` — because `release_table_lineage` only bounds the maximum and `048-066` would have passed
the gate and been false. Row 5 moved `Last reconciled` to `0.30.1` and `This tree` to `0.30.2` in
all seven apex documents.

**Row 6's eight lockfile updates were written out literally, one command per line.** Eight real
exit **0** and **eight** files changed — the check that matters, because the same step once passed
through an unquoted zsh variable and seven of eight silently did nothing at real exit `0`. §6.3's
filter for any changed lockfile line that is not one of our own version strings produced **zero**
lines, against **56** version-string lines.

**Gates after the post-release commit.** `cargo xtask check` real exit **0**, 21 summary lines, 21
PASS, 0 FAIL, the two baseline near-misses and no third. Suite real exit **0**, 18 result lines,
**904** passed, 0 FAILED. `fmt` and `clippy` real exit **0**. CI green on `0f52763` — `ci`, `msrv`,
`no-std`. The publication worktree is removed; `git worktree list` holds the main tree alone.
