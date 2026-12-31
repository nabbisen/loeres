# The deferral register

**Every deferral this project makes is controlled from here, against the release schedule.**
Written 2026-12-12 on the owner's instruction, after `0.30.1`: *"All what were deferred or will be
deferred should be controlled with relation to the schedule. When, what trigger or what
condition."*

**Why it exists.** Before this file, deferrals lived in prose in whatever document happened to make
them, with no return date. Three costs were measured rather than supposed:

- `rfcs/handoffs/release-0.28.0/cut-plan.md` §7.1, *"The predecessor's step list is the wrong
  template, and three steps prove it,"* deferred **F23** *"for a future slice"*. F23 was closed in
  `0.29.0` by `paragraph_states_newest_published`, and the note outlived the item by three
  releases. It then misled the `0.30.1` scope for one search before the code refuted it.
- `rfcs/destination-sequence.md` ended a paragraph *"Recorded for a later scope"* when `0.30.0`
  shipped it. The sentence is gone today — the same commit that wrote this register replaced it
  with **D4**, itself retired 2026-12-14 as a known weakness, not a carried deferral. The
  quotation survives in the two scope documents that were that later scope:
  `rfcs/handoffs/post-0.30.0-scope/scope-and-decision-points.md` §0, which omitted the item
  entirely and had to be corrected after authorization, and
  `rfcs/handoffs/post-0.30.1-scope/scope-and-decision-points.md` §3.5, which deferred it again.
- A deferral stated only as a reach ranking is never re-measured. `ROADMAP.md`'s `## Next` section
  sat in the residual list at *"reach zero to one reader"* for two cycles while `README.md`'s
  `Roadmap and status:` bullet sent every reader to it. The rank was an assumption that no cycle
  re-took.

## 1. The rules

1. **A deferral is not deferred until it has a row here.** No tracked document may defer work with
   prose alone. Where a document explains a deferral at length, the prose stays and the row is the
   control; the row is what the next cycle reads.
2. **Every row carries a trigger, of exactly one kind**, named in the owner's three words:
   - **`release:`** — *when*. A named release or scope document brings it back.
   - **`event:`** — *what trigger*. A specific occurrence brings it back.
   - **`condition:`** — *what condition*. A measurable predicate brings it back.
3. **Every row carries a closure check**: the command whose result says whether the item is still
   open, so no row can outlive its item the way F23's note did. Where no command can decide it, the
   row says **`judgement at the trigger`** in that column, explicitly rather than by omission.
4. **Every row is re-read at every scope document**, and `Confirmed` records the cycle that last
   did it. Re-reading means running the closure check, not reading the row.
5. **Two cycles without re-confirmation escalates.** A row whose `Confirmed` is two or more cycles
   stale must be **scheduled or retired** in that cycle, not carried a third time. Carrying on cost
   alone is what rule 5 forbids.
6. **A retired row is deleted, not struck through**, with the release that closed it named in the
   `CHANGELOG.md` entry. A register of dead rows is the defect this file exists to prevent (P1).
   **A deleted row's id is not reused**, because the `CHANGELOG.md` entry that named it stays and
   a reused id makes that entry read as being about the wrong item. `D16` was reused once, before
   this sentence was written, and §5.2 says so where a reader meets it.
7. **A row born after the newest scope document froze is cited by a dated in-place amendment to
   that document**, naming the RFC or release that created it. It is not owed a new scope document,
   and it is never exempted: an exemption is prose asserting that a mechanism does not apply, which
   is what this file exists to replace. Added by RFC 068 Amendment 2 after D14 — created by that
   RFC's own Amendment 1, mid-cycle — had no honest home and the mechanism correctly said so.
8. **A row cites a file by a stable anchor, never by a line number.** **This is not a new rule.**
   `docs/src/documentation-convention.md` §4 already states it for every document in this project:
   a prose citation names the section, a code citation names the symbol *"which `grep` finds and no
   insertion moves"*, and a line number is acceptable *"only alongside the revision it was read at,
   and only where no symbol exists."* Rule 8 is that rule applied to rows, with the two exceptions a
   row needs, both because the number is quoted rather than asserted: a closure check whose own
   output prints one (`D13`), and a superseded citation reproduced as the record of a correction
   (`D6`, `D12`). **Stated here 2026-12-21**, after an audit of all 14 rows found `D1`, `D10` and
   `D14` carrying anchors **70**, **3** and **10** lines off, and after `D11` was retired for the
   same defect — a pinned line made its closure check read as **closed**. Every closure check was
   string-based already; the rot was in the prose beside them. The convention's own sentence records
   that this project *"has broken seven of them in two days"*, so the register was late to a rule it
   should have been following rather than first to find one.

## 1.1 What `Confirmed` asserts, and what actually re-runs the checks

**Twelve of the fourteen rows' closure checks are now re-run by a gate, as of `e0349d7`
(2026-12-23).** `check_deferral_register_closure_checks`, inside `doc-currency`, re-measures `D1`,
`D2`, `D3`, `D5`, `D6`, `D8`, `D9`, `D10`, `D12`, `D14`, `D15` and `D16` and fails when a row's
measured value differs from the value the row states, naming the row, the stated value and the
measured one. `D7`'s check is `cargo xtask published-metadata` at real exit `0`, which is already a
gate row. **`D13` still rests on a person's word**, because its figure is `review-evidence`'s
near-miss count and re-deriving it here would duplicate that scanner. So does `D17`, added on
2026-12-31, which has no command to run.

**What `Confirmed` asserts is therefore narrower than it looks.**
`check_deferral_register_confirmed_this_cycle` asserts only that every row's `Confirmed` cell names
the current cycle, and that the cycle directory it is compared against is not itself stale. **It
executes no closure check** -- the re-running is the separate check named above. For `D13`, and for
any row's *trigger* as opposed to its value, the column still rests on whoever wrote it.

**Re-run in full in the `0.34.0` cycle, by the architect. Every one returned the value its row states** --
Phase V and Phase VI each still `deferred`; `68` files under `conformance`; `4` prefixed door traits
and `4` `DOOR_EXIT_TRAITS` members; `published-metadata` at real exit `0`; `0` `#[test]` items in
`device-size-reference`; the `-v<version>` suffix generator and `EVIDENCE.md`'s publication line
generator each still `1`; `19` over-long non-table lines in `CHANGELOG.md`; `2` near-miss citation
formats; `0` for a release entry recording a yank, for `CARGO_TERM_COLOR` in `doc_build.rs`, and for
the retired machine-readable promise. **No row's trigger has fired**, and the corpus figure is
unchanged by the adversarial-pin work, which added no fixture.

**That list is prose rather than a table for a measured reason.** Written as a table keyed by row id,
it **fails this project's own gate**: `deferral_rows_confirmed_for_cycle` identifies a row by its
leading id cell and reads the last cell as `Confirmed`, so a summary table keyed `D1`, `D2`, … was
read as fourteen register rows whose `Confirmed` values were `1`, `68`, `4` and so on, and
`cargo xtask check` reported fourteen `DEFERRAL` findings at real exit `1`. **This register cannot
restate its own rows in the shape of rows** -- the same constraint RFC 075 §4.3.1 carries, where
quoting the cut-trigger marker trips its `exactly one`. Recorded so the next person meets it as a
convention rather than as a gate failure.

**Why this section exists rather than being left as practice.** This document's own opening records
that *"a deferral stated only as a reach ranking is never re-measured"*, and that such a rank *"was
an assumption that no cycle re-took"*. **The same hazard applies to the register itself.** `D11` was
retired after a pinned line number made its closure check read as **closed**, and an audit of all
fourteen rows found `D1`, `D10` and `D14` carrying anchors **70**, **3** and **10** lines off. A
`Confirmed` cell ticked without the command being run reproduces that failure one level up, where
nothing is left to catch it.

**Mechanizing the checks: the cost, corrected.** An earlier form of this paragraph said a gate would
have to *"execute shell, a capability no check in this repository takes on"*. **That is false and was
corrected 2026-12-23**: ten check modules call `Command::new` today, and the capability is not needed
for thirteen of the fourteen rows anyway -- D1, D2, D3, D5, D6, D8, D9, D10, D12, D14, D15 and D16
are counts over file contents or a directory walk, which `doc_currency` already performs in Rust for
dozens of other claims, and D13's figure is already printed by `review-evidence`. The fourteenth, D7,
**is** `cargo xtask published-metadata` at exit `0`, already an enforced gate inside
`cargo xtask check`.

**The real cost is drift, and it is the only one.** A row prints a command; a gate would run a second
expression of it, with nothing holding the two together -- the defect rule 3 exists to prevent, and
one this project has paid for: `D9` and `D10` were each corrected twice for checks that counted
references in an importer rather than reading the generator, and `D11` was retired when a pinned line
number made its check read as **closed**. For thirteen string counts that second expression would be
a near-transcription rather than a reinterpretation, so the drift risk is smaller than the retracted
sentence implied.

**The owner authorized closing it, and it is closed for twelve of the fourteen rows.** What the
drift cost buys is now explicit: each expected value exists twice, in the row's prose and in
`DEFERRAL_CLOSURE_CHECKS`, with nothing tying them together -- stated in that table's own doc
comment. **A `Confirmed` cell ticked without the command being run is now detectable for those
twelve**; for `D13`, and for every row's trigger, it is not.

## 2. Deferred by a named authority

| # | item | why deferred | trigger | closure check | Confirmed |
|---|---|---|---|---|---|
| D1 | **Phase V — the channel.** Distribution through the user's own package manager and trust root. | `rfcs/accepted/047-the-state-worth-aiming-at.md` §5 item 2: the binary-identity question. **Citation corrected 2026-12-21**: it read `:235`, which is the properties table's header row; §5 is at `:297` and item 2 at `:305`, so the anchor was 70 lines off and pointed into a different section of an Accepted RFC. **Answered 2026-12-13 by RFC 069**, which defines a binary's release identity as the triple (RFC 028 source anchor, exact `rustc` version, target triple) bound to a recorded digest. The blocker is no longer the absence of a definition but RFC 069 §4's obligations, and **item 2 is discharged as of 2026-12-14**: three recipes were measured and the third reproduces across machines, recorded in RFC 069 Amendment 3. RFC 047 is **not** amended: its §5 item 2 says that RFC supplies no answer, which stays true. **What remains of this row's item is §4 item 3, §4 item 4 and the channel decision** — work and a decision, not missing evidence. This cell previously read that item 2 was *unmeasured* and appended the correction below it, leaving a row that contradicted itself; the superseded reading is kept where history belongs, in RFC 069's Amendments 1 and 2, and not in a control document whose cells are read as current state. | **`event:`** a packager or a consumer asks for a prebuilt artifact, or this project chooses to package for a named ecosystem. **Set 2026-12-14, when the owner answered the channel question: no prebuilt binaries until someone asks.** The previous `release:` trigger — *the next scope document brings Phase V back for scoping* — fired at `rfcs/handoffs/release-0.31.0/scope-and-decision-points.md` §3.2, which ranked the phase and found that it serves **no property** of RFC 047 §3: its `Properties.` field in `rfcs/destination-sequence.md` is the only one in the sequence that names none. A `release:` trigger re-asks a question whose answer is now on the record, which is the re-ranking-to-no-effect that rule 5 exists to stop; an `event:` waits for the one thing that would change the answer. **The `condition:` trigger before it fired and was discharged at architect review 177**: a cross-machine measurement returned **identical** digests, `689da626…` at 1 476 320 bytes, from a CI runner under `docker` and this host under `podman`, built inside `rust@sha256:6a8589f7…` with `RUSTUP_TOOLCHAIN=1.100.1` and the source mounted read-only. Three recipes were measured in all: gnu failed on the host C toolchain, musl failed on the host linker, and the pinned container succeeds because it names both. **The row is rewritten, not retired**, because the condition was about a *recipe* and the item is a *channel*: a channel does not exist because a recipe reproduces, and deleting the row would record a solved problem as a shipped capability. | `grep -A 2 '^## Phase V —' rfcs/destination-sequence.md \| grep -c 'deferred'` returns `1` ⇒ still deferred. The em-dash anchor is load-bearing and was measured: `'^## Phase V'` alone also matches `## Phase VI` and returns `2`, so the obvious form of this check would never have meant what it says. | `0.34.0` |

## 3. Phase work, deferred on sequence

| # | item | why deferred | trigger | closure check | Confirmed |
|---|---|---|---|---|---|
| D2 | **Phase VI — the gates half.** `xtask` is `publish = false`, so running a gate still means cloning. | The only shape that reaches a user adds public surface to a door `0.29.0` deliberately narrowed, and would force a minor. **The measurement this cell demanded has been made.** RFC 068 item A shipped in `0.30.2` and delivered the phase's user-facing goal with **no** new surface: a reader verifies a download with `sha256sum`, `tar` and a documented manifest algorithm, without cloning and without trusting this project. What remains of the gates half is therefore not *"a user cannot check our claims"* but *"an auditor who wants our gate, rather than their own check, must clone"* — and that person can clone. Ranked third of four against the philosophy in `rfcs/handoffs/post-0.30.2-scope/scope-and-decision-points.md` §4, where P1 opposes unwithdrawable surface on a narrowed door and P4 holds that a published gate binary is the mechanism that would work rather than the right one. Deferred a third time, on substance rather than cost. | **`event:`** an auditor or consumer asks to run **this project's** gates or corpus against a published artifact, rather than verifying its identity and running their own tests. That request is the only evidence that the clone requirement actually blocks someone; until it arrives the gap is one this project asserts on their behalf. **The previous trigger — the first scope document after RFC 068 item A ships — fired and was discharged** by that document's §4, so this row would otherwise have been left without a live condition. | `grep -A 2 '^## Phase VI —' rfcs/destination-sequence.md \| grep -c 'deferred'` returns `1` ⇒ still deferred. (Anchored with the em dash at architect review 177. The unanchored form returned the right answer only because no `## Phase VII` exists for its prefix to catch; it was sound and fragile, and P3 asks that it hold without a person remembering that.) | `0.34.0` |
| D3 | **Phase VI — the corpus remainder.** `conformance/smoke`'s 28 fixtures are carried inside `loeres-cluster` and `loeres-device`; the rest of `conformance/` is not. | The owner decided the 28-file subset after `0.30.0` on the stated cost that every consumer downloads whatever is carried. **The figure that decision was given was wrong**: it read *"all 78 files"*, and the tree held **68** at tag `0.30.0` — 28 smoke, 32 adversarial, 7 extended, one `README.md`. The choice was all-or-smoke, which 68 against 78 does not flip, so the decision stands and the figure is corrected here. | **`condition:`** a fixture group is added outside `conformance/smoke/`, or a consumer asks for the extended corpus. Either makes the carried subset's narrowness a new fact rather than the one already disclosed. | `find conformance -type f \| wc -l` returns `68` ⇒ the corpus is unchanged since the decision and the row stands. | `0.34.0` |

## 5. Residuals — reach zero to one reader, each re-measured where a command could do it

None is a correctness defect and all are disclosed where a reader could meet them.

| # | item | trigger | closure check | Confirmed |
|---|---|---|---|---|
| D5 | **probe-B** — `doc-currency`'s door-chapter §7 scan reads `loeres::`-prefixed names only, so a trait named without the prefix is invisible to it. | **`condition:`** the chapter names a door trait without the `loeres::` prefix. | `grep -o 'loeres::[A-Za-z]*' docs/src/cli.md \| wc -l` returns `4`, equal to `DOOR_EXIT_TRAITS`' member count ⇒ every door trait is still prefixed and the scan still sees them all. **Counts occurrences, not lines**: the four names sit on three lines, so `grep -c` returns `3` and would open this row falsely. | `0.34.0` |
| D6 | **`DOOR_EXIT_TRAITS` is hand-maintained** (`crates/loeres-cli/src/contract.rs`) — the trait set is a `contract` constant a person edits, asserted in both directions against the chapter but not against the compiler. | **`event:`** a door trait is added or removed. | `cargo xtask check` passes ⇒ `DOOR_EXIT_TRAITS` still has four members, read as `DOOR_EXIT_TRAITS.len()` from the imported constant. **Corrected 0.33.0**: the stated command was a source-text scan (`grep -A 5 'pub const DOOR_EXIT_TRAITS' crates/loeres-cli/src/contract.rs \| grep -c '^    "'`), which returns `0` when the array is reformatted onto one line, re-indented, or moved to another module, while its members are unchanged -- rule 3 in the other direction, the gate being right and the stated command fragile (architect review 211 §4). The figure is `4` either way -- the same figure `D5`'s own closure check compares the chapter against, and which no row measured directly before this correction. **Corrected 0.32.1**: the citation named `xtask/src/checks/doc_currency.rs:1110-1122`, which only *imports* the constant and by this cycle held unrelated code (`check_fenced_block_claim`); the closure check counted references in that importer, so deleting the definition would still return the same count and the row would read unchanged -- the class `D9` and `D10` were corrected for twice, on rule 3: the command whose result decides. | `0.34.0` |
| D7 | **The escape clause's absolute-literal and `parent()` blind spots** — `published-metadata`'s rule forbidding a test path resolving outside its package root cannot see two path shapes. Zero instances measured. | **`condition:`** a test file under a publishable crate uses an absolute literal or a `parent()` climb. | `cargo xtask published-metadata` real exit `0` ⇒ no instance exists today; the clause's blindness is unchanged. | `0.34.0` |
| D8 | **`device-size-reference` has no runnable test target** — `publish = false`, no `tests/` directory, **0** `#[test]` items. | **`condition:`** the crate gains an assertion worth running, or a release needs a figure from it. | `find device-size-reference -name '*.rs' \| xargs grep -c '#\[test\]'` returns `0` ⇒ unchanged. | `0.34.0` |
| D9 | **The `-v<version>` evidence-directory suffix on non-publishing runs** — `release-gate` names its evidence directory `<sha>-v<version>` even when the run is a non-publishing candidate, which reads as a release that happened. | **`condition:`** someone other than the architect reads `.git-exclude/release-evidence/`. The directory is excluded from the repository, so reach is one reader today. | `grep -c 'release-evidence/{}-v{}' xtask/src/checks/release_gate/package.rs` returns **`1`** ⇒ the suffix is still generated unconditionally and the row stands; `0` ⇒ retired. **Measured and replaced 2026-12-14, twice.** The original check read *"`ls … \| tail -1` shows the `-v` suffix"*, which states no value to compare against and so cannot fail; rule 3 asks for the command whose *result* decides. The first replacement counted suffixed directories against the total and asserted they were equal — and they are not: **135** of **141** carry it, the six exceptions being five legacy `ci-0.2x.y` directories and one `…-INCOMPLETE-disk-full-…` marker. That figure would also grow at every release, which is the staleness D12 already paid for. The check now reads the **generator**'s `".git-exclude/release-evidence/{}-v{}"` format string in `xtask/src/checks/release_gate/package.rs`, which is the only thing whose change could close the item. | `0.34.0` |
| D10 | **`EVIDENCE.md`'s publication line** — reads *"**Publication:** not performed or authorized"* inside the evidence directory of a release that **was** published, so the line is now false rather than stale. Reach: the architect, since the directory is under `.git-exclude/`. | **`event:`** the evidence directory becomes readable by anyone but the architect, or a release's evidence is cited outside the repository. | `grep -c 'not performed or authorized' xtask/src/checks/release_gate/package.rs` returns **`1`** ⇒ the line is still emitted as a fixed string and the row stands; `0` ⇒ retired. **Measured and replaced 2026-12-14, twice.** The original check was written as `sed -n '13p' …/<sha>-v<version>/EVIDENCE.md` and **is not runnable**: `<sha>` and `<version>` are placeholders a person must substitute, so the row's own control required judgement it did not declare. The first replacement globbed the directories and returned **41**, not the **36** this cell states — the glob also caught four directories for `0.29.2`, a version that was never released, and one `…-v0.30.2-implementer-run`. The per-version count is the honest one and is recorded here rather than in the check, because it grows at every publication: of **141** evidence directories, **36** belong to a published version and carry the false line — `0.28.0` 2, `0.28.1` 1, `0.29.0` 2, `0.29.1` 5, `0.30.0` 13, `0.30.1` 9, `0.30.2` 4. The check itself reads the **generator**, `render_evidence` in `xtask/src/checks/release_gate/package.rs` (**citation corrected 2026-12-21**: it read `:720`; the string is at `:717`, three lines off after `0.32.1`'s S1 deleted a sentence above it), which is what would have to change to close the item. | `0.34.0` |
| D12 | **`CHANGELOG.md`'s long prose lines** — **19** non-table lines over 100 characters, the longest **129**. Restated by count because the previous list named *"`CHANGELOG.md:26` at 103"*, and line 26 is **96** characters: a line number into this file goes stale at every release, since the file grows at the top. | **`condition:`** the count rises above 19, which means a new entry added one rather than inheriting them. | `awk '!/^\|/ && length($0)>100' CHANGELOG.md \| wc -l` returns `19` ⇒ unchanged. | `0.34.0` |
| D13 | **The two `review-evidence` near-misses** — the token `11` adjacent to `review` at `rfcs/handoffs/release-0.29.1/philosophy-test.md:134` and `rfcs/handoffs/release-0.29.1/scope-and-decision-points.md:306`, each a citation-shaped token that is not a citation. | **`condition:`** the count moves from 2, which would mean a real citation was missed or a third false shape appeared. | `cargo xtask check` reports exactly `2` citation-shaped near-misses ⇒ unchanged. | `0.34.0` |
| D17 | **Over fixed point, a clearly empty set can return `Err(Overflow)` where `Infeasible` is wanted** — the multipliers, or the box's correction, leave the range before the first test of the weights: a very wide margin, or rows with small coefficients. Disclosed in the guides. A remedy is measured: try the weights where a sweep would overflow. | **`condition:`** such a set is reported at a margin and scale a real problem has, or RFC 081 §5 is amended for another reason. | judgement at the trigger | `0.34.0` |

## 5.1 Added by RFC 068 Amendment 1

| # | item | why deferred | trigger | closure check | Confirmed |
|---|---|---|---|---|---|
| D14 | **No procedure exists for yanking a published version.** `docs/src/development.md` states that a published version *"can be yanked but never replaced"*. **Citation corrected 2026-12-21**: it read `:282`; the sentence is at `:292`, ten lines off after this cycle's own R3 edit inserted ten lines above it. Nothing says what else must move if one ever is — which release entry records it, and what a reader of that entry is told. | RFC 066 **§2.6** is an explicit non-claim: *"Whether crates.io still serves those bytes is the registry's to answer."* So no standing assertion about yank state is owed, and writing a procedure for an event that has never occurred would be machinery ahead of its need. What is owed, if it ever occurs, is that the release's own entry say so. | **`event:`** this project yanks a published version. Not a clock: RFC 068 §0.1 records that a time-based watch would assert exactly what §2.6 declines to assert. | `grep -c 'yanked in' CHANGELOG.md` returns **`0`** ⇒ no release entry records a yank and the row stands; `≥1` ⇒ one does, and the row is retired against it. **Measured and replaced 2026-12-14**: the previous check was `grep -c 'yanked' CHANGELOG.md` with its expectation written as prose — *"finds only the sentence"* — and it returns **`4`**, all four describing what `--against-registry` asserts and none recording a yank. The conclusion was right and came from reading the four lines, not from the count, which is exactly the judgement rule 3 requires a row to declare rather than leave to whoever re-runs it. `yanked in` is the phrase a release entry recording a yank would have to carry, and nothing in the file carries it, so the count is a real `0` rather than an artefact of the pattern. | `0.34.0` |

## 5.2 Added by architect review 173

**`D16`'s id was used once before.** The earlier row — the public-API symbol inventory — was
retired on 2026-12-15 and deleted under rule 6, so `CHANGELOG.md`'s `0.31.0` entries creating and
retiring `D16` are about that item, not this one. See §6, and rule 6's last sentence.

| # | item | why deferred | trigger | closure check | Confirmed |
|---|---|---|---|---|---|
| D15 | **`doc-build`'s failure diagnostics are colour-fragile, though its verdict is not.** `xtask/src/checks/doc_build.rs` filters `stderr.lines()` on `starts_with("error")`, and `failing_crates` looks for `` could not document ` ``. Measured at architect review 173: `CARGO_TERM_COLOR=always cargo doc --workspace --all-features --no-deps` emits escapes on **13** lines, so in coloured CI a failing doc build reports *"cargo doc failed; no crate name was reported"* instead of naming the crate. **And CI is always coloured**: the pinned `dtolnay/rust-toolchain` action runs a step named *"enable colors in Cargo output"* that sets `CARGO_TERM_COLOR=always` when it is unset, observed in the `published-identity` run at the `0.30.2` post-release commit. So this is not a possibility but the standing condition — which is why the row exists rather than being dismissed. | The **verdict is `output.status.success()`**, so no gate result is wrong and nothing ships differently — only the message a developer reads in a failure that has not occurred. Fixing it now would be a second instance of N7's fix written for a path with no observed failure; N7 itself was worth fixing because it made a *correct* tree go red. Enumerated and measured rather than left unknown: `cargo tree` emits **0** escapes, so `supply-chain`'s parsing is safe, and `published-metadata` reads `cargo metadata`'s JSON. | **`condition:`** the first time `doc-build` actually fails, or the first slice that edits `xtask/src/checks/doc_build.rs`. Whichever comes first makes the diagnostic load-bearing. | `grep -c 'CARGO_TERM_COLOR' xtask/src/checks/doc_build.rs` is `0` ⇒ unpinned and the row stands; `1` ⇒ the row is retired. | `0.34.0` |
| D16 | **A machine-readable rendering of the door's report.** RFC 073 §4. The door prints one format; `docs/src/cli.md` §6 no longer promises another. | Permanent, unwithdrawable public surface on a door `0.29.0` deliberately narrowed — the same objection `D2` records and declined three times. `rfcs/destination-sequence.md` ends at Phase VI and never names machine-readable output. A format's version field cannot be decided later than its first byte, so shipping it is the one irreversible step in RFC 073. Demand for it is **unmeasured**: RFC 073 §2 shows the prose is genuinely fragile, which is a reason the request would be legitimate, not evidence that anyone has made it. | **`event:`** a script author or downstream consumer asks for machine-readable output, **naming what they parse today**. That request is the only evidence the prose is actually being parsed; until it arrives this project would be asserting a stranger's need on their behalf. Modelled on `D2`'s own `event:` form, for the same reason and on the same door. | `grep -c 'no machine-readable output' docs/src/cli.md` returns `0` ⇒ the promise is gone and the row is the only place the capability is tracked; a non-zero count means `docs/src/cli.md` re-acquired a promise this row exists to replace. | `0.34.0` |

## 6. What is **not** in this register, and why

- **Anything scheduled.** RFC 068's items A-E are authorized work, not deferrals: the identity
  instruction (A), the mechanism that fires it (B), R3's closure (C), `ROADMAP.md`'s `Next` section
  (D), and the deletion of F23's stale note (E).
- **Anything closed.** F23 is closed and its note is item E precisely so that no row is needed.
- **Anything this project does not claim.** `check-public-api` keeps no symbol inventory, and
  **the symbol-inventory row was retired on 2026-12-15 rather than scheduled**
  (`rfcs/handoffs/post-0.31.0-scope/scope-and-decision-points.md` §8 decision 2, Option C). That
  row carried the id `D16`, which architect review 173 later reused for an unrelated item — the
  live row in §5.2. **The id is not the item**: a reader who meets `D16` in `CHANGELOG.md`'s
  `0.31.0` entries, where it is created and then retired, is reading about the symbol inventory
  and not about the door's report. The mechanism that would hold the claim —
  `rustdoc`'s JSON output or `cargo public-api` — needs a nightly channel beside the stable one this
  project pins: measured 2026-12-15, `cargo rustdoc -p loeres -- -Z unstable-options
  --output-format json` is real exit **101** on `rustc 1.100.1`. The cheap alternative is a
  hand-maintained inventory, which is what D6 already records this project's view of. So the claim
  is **not made**: `docs/src/verification.md` states what the gate asserts and that no gate records
  which symbols a published crate exposes. That is the same disposition RFC 066 §2.6 took on yank
  state, which D14 records working. A row whose item is a decision not to claim something is a dead
  row, and rule 6 deletes it.
- **Anything undiscovered.** This register controls deferrals, not unknowns. A defect nobody has
  measured is not deferred; it is undetected, and that is what the gates are for.
