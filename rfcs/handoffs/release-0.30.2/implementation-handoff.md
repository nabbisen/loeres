# `0.30.2` — implementation handoff

**Status.** Architect handoff, 2026-12-12. **Authorized by the owner on 2026-12-12.**

**What is authorized.** The six slices of
`rfcs/handoffs/post-0.30.1-scope/scope-and-decision-points.md` §6, as `0.30.2`. **RFC 068
(`rfcs/accepted/068-the-verification-a-reader-can-run.md`) is the design and is normative,
including its Amendment 1 (§0.1).** This handoff adds concrete values and order; where it and
RFC 068 differ, the RFC wins and the difference is a defect in this file — report it.

**Read RFC 068 §0.1 before starting.** It replaced the trigger in §3 and reversed a failure mode,
after the owner refused the first design. Do not implement §3's first draft; §0.1 is what holds.

**The version does not move.** `0.30.2` is already `main`'s workspace version
(`Cargo.toml:36`). By `docs/src/development.md:371-377` a release that fixes a defect, or only
measures or documents, ships the patch already on `main`. **Nobody bumps anything in these
slices.**

**Nothing outside these six slices is in scope.** `rfcs/deferral-register.md` holds all fourteen
items this project has deliberately deferred, each with a trigger. **Do not close a register row
in passing** — in particular D4 (phase claims in prose), D5 (probe-B), D7 (the escape clause's
blind spots), D8 (`device-size-reference`), and D14 (no yank procedure). If you believe a row
should move, say so in the request back; do not act on it.

## 0. Order

**S2's code, then S1, then S2's workflow, then S3, S4, S5, S6.** S1 documents what S2 makes
possible, so S2's version-keying must land first; S4, S5 and S6 are independent and may be done
in any order or first if that suits you.

## 1. S2 — `--against-registry` keys on the published version

**The defect.** `xtask/src/checks/published_identity.rs:538` reads
`let version = match workspace_version()`. On `main` the workspace version is the *next* patch, so
the command looks for a block that does not exist and fails. What it compares — a recorded block
against the registry — depends on neither the tree's version nor the tree's commit.

**The change.** `run_against_registry()` (`published_identity.rs:536`) resolves its version from
`newest_published_version` instead.

- `newest_published_version` is at `xtask/src/checks/doc_currency.rs:2376` and is **private**. Make
  it `pub(crate)`. **Do not copy the derivation** — it already fails closed on an unrecognized
  publication clause, which its own test at `doc_currency.rs:4751` pins, and a second copy would be
  a second source of truth.
- It returns `(Option<String>, Vec<String>)`. The `Vec` is its findings; propagate them rather than
  discarding them, and fail closed when the `Option` is `None`.

**Do not touch `published_identity.rs:55`.** That is `run()` and `--check`'s own version
resolution, and `--check` **must** keep keying on the workspace version: it repackages, so it needs
the tagged commit, and RFC 068 §1 records why that cannot be changed. **Two call sites read
`workspace_version()`; exactly one of them changes.**

## 2. S1 — each digest's audience, and the reader's two forms

### 2.1 What is false today, with its exact sites

- `docs/src/verification.md:126-129` — *"`--check` re-derives and compares the two digests from a
  checkout of that release's tag."* A reader who does exactly that gets real exit **1**: the tag
  carries no identity block for its own version.
- `docs/src/development.md:287-295` — *"`cargo xtask published-identity --check` must run **before**
  the bump, because the block does not exist before it and `cargo package` refuses a dirty manifest
  after it."* **The stated reason is wrong**, which matters because it is the reason someone will
  trust the window: the obstacle is not a dirty manifest. Every package embeds
  `.cargo_vcs_info.json` recording the workspace **HEAD sha1**, so in the pre-bump `main` tree all
  twelve digests mismatch. Measured at the `0.30.1` publication, and
  `rfcs/handoffs/release-0.30.1/cut-plan.md` §10 carries the figures.
- **Three** released `CHANGELOG.md` entries carry *"reproduces both from this same tag"*.
  Enumerated with `grep -n 'from this same tag' CHANGELOG.md`: `:153` (`0.30.1`), `:242` (`0.30.0`)
  and `:291` (**`0.29.1`**, written retroactively after RFC 066 shipped in `0.30.0`, so its
  instruction was false from the day it was added). **Line numbers in `CHANGELOG.md` move with
  every release — re-run that `grep` rather than trusting these three.**

### 2.2 What replaces it

Each recorded digest gets its **audience** and the reader's command.

- **package SHA-256** — what a consumer's own `cargo` verifies. Two reader forms: the sparse-index
  `cksum` comparison already at `docs/src/verification.md:138-152`, kept, and `sha256sum` over the
  downloaded `.crate`.
- **content SHA-256** — the cross-environment identity (RFC 066 §7.2-7.3). Reader form: extract,
  build the manifest, hash it.

**The content form is measured and works** — RFC 068 §11 M3. Over the extracted
`loeres-cluster-0.30.1`, these four lines produced
`a9538f5093be9aa3d0f1973b1eee9bffb9773bd1ca998c8f8c6e12ff7d130c77`, equal to the recorded content
digest, across **60** files:

```sh
tar -xzf loeres-cluster-0.30.1.crate
cd loeres-cluster-0.30.1
find . -type f | sed 's|^\./||' | LC_ALL=C sort \
  | while IFS= read -r f; do printf '%s  %s\n' "$(sha256sum "$f" | cut -d' ' -f1)" "$f"; done \
  | sha256sum
```

**Run it yourself before documenting it, on a crate you download**, and report the crate, the file
count and both digests. Do not transcribe the block above as proof; it is this architect's
measurement, and §5 proof 1 asks for yours.

### 2.3 `--check` moves, and the fixed point is stated

`--check` is the architect's pre-publication reproduction. It leaves
`docs/src/verification.md` entirely and is documented in `docs/src/development.md`, replacing the
false clause at `:287-295`, with **the window and the reason**:

- the window is a tree that is the **tagged commit** with the released entry's block applied, which
  is **not any commit** — of every commit in history exactly one carries `0.30.1`'s block, and its
  workspace version is `0.30.2`;
- the reason is a **fixed point**: both digests cover `.cargo_vcs_info.json`, which is inside the
  package (`tar -tzf <crate> | grep -c cargo_vcs_info` is `1`), so writing the block into the
  tagged commit changes that commit's hash, which changes the sha1 the packages embed, which
  changes the digests the block states.

**State the fixed point explicitly.** Without it the next person "fixes" this by moving the block
into the cut commit, which cannot work, and they will spend a release finding that out.

### 2.4 Both reader forms are fenced and asserted

A documented command this project does not assert is the defect this release exists to remove, so
S1 must not add one. Follow the precedent RFC 067 Amendment 1 set for the sparse-index URL:
`check_sparse_index_url_documented` in `xtask/src/checks/doc_currency.rs` — **wired at `:715`,
defined at `:801`, doc comment from `:793`, all measured today** — where the URL layout is one
`xtask` constant and the chapter's fence is the asserted copy. **Cite that function by name, not by
line.** `xtask/src/checks/doc_currency.rs` gained checks in `0.30.1` and every line number carried
into this cycle from an earlier document was stale, including two in this handoff's first draft and
one in RFC 068's.

- Put each reader command's text in an `xtask` constant.
- `doc-currency` compares the chapter's fence against the constant and fails naming the file and
  the line.
- **The constant is the source and the chapter is the asserted copy**, not the reverse.

## 3. S3 — a corpus run must prove it ran the corpus

**One place.** `run_and_assert_corpus_command` at `xtask/src/checks/conformance.rs:200`, called at
`:186` (device) and `:191` (cluster). Both crates route through it, so one assertion closes both.

**What it already asserts**, and why R3 still passes: real exit `Some(0)` at `:208`, and a
**non-zero** passed count via `passed_count` (`conformance.rs:256`) at `:210-215`. A coordinated
edit to `cargo test -p loeres-device --lib` satisfies both — it runs **10** tests, none of them the
twenty fixtures.

**What to add.** The command's combined output must name the corpus's own test target path. RFC 068
§11 M2 measured the distinguishing strings:

| command | its `Running` line |
| --- | --- |
| `cargo test -p loeres-cluster --test conformance_smoke` | `Running tests/conformance_smoke.rs (…)` |
| `cargo test -p loeres-device --lib` | `Running unittests src/lib.rs (…)` |

**No count.** Review 168 rejected a count-based fix for the adjacent claim because it recreates a
hand-maintained figure that drifts. A path moves only when the test file moves.

**RFC 068 §13 records the accepted risk**: `Running …` is cargo's text, not a stable interface. If a
future cargo changes it the gate fails loudly for no defect, and the fix is one string. Do not
"harden" this by also accepting other shapes — that would restore the hole.

## 4. S4 — `ROADMAP.md` stops promising a future it does not hold

`README.md:114` sends every reader to `ROADMAP.md` as *"Roadmap and status"*. Its
`## Next (approved 2026-09-12)` heading is at `ROADMAP.md:42` and contains **only finished work**;
the newest release its narrative names is `0.22.2`, against a `0.30.2` workspace.

- Rename the section to the history it contains.
- `## Current status` (`ROADMAP.md:107`) answers the forward question **by pointer**, to
  `rfcs/destination-sequence.md` and `rfcs/deferral-register.md`.
- **Do not write a new forward plan there.** RFC 048 deleted hand-maintained copies of release
  facts from seven documents and RFC 053 found more still there; a hand-maintained future is the
  same defect in a new column.
- `doc-currency` asserts **positively** that `ROADMAP.md` links both files. A gate that tried to
  detect a heading promising a future it lacks would have to read intent, which is the shape
  property **G** condemns.

The capability claims in `## Current status` were checked and are **correct** — *"Infeasibility is
not detected as a status"* agrees with `docs/src/cli.md:125`. **Do not edit them.**

## 5. S5 — delete the deferral note that outlived its item

`rfcs/handoffs/release-0.28.0/cut-plan.md:527-538` records **F23** and defers it *"for a future
slice"*. F23 was closed in `0.29.0`: `paragraph_states_newest_published`
(`xtask/src/checks/doc_currency.rs:2419-2425`) reads the lead as a **prefix**, with a negative test
named `paragraph_states_newest_published_is_not_satisfied_by_a_mention_elsewhere`.

Delete the paragraph. In its place name the function and the test that closed it, so the record
stays a record. `grep -c 'future slice' rfcs/handoffs/release-0.28.0/cut-plan.md` must return `0`.

## 6. S6 — the register's mechanism

`rfcs/deferral-register.md` exists and holds **fourteen** rows. Add the gate:

- `doc-currency` finds the newest scope document under `rfcs/handoffs/post-*-scope/` and asserts
  that it **names every register row** (`D1` … `Dn`), and that each row's `Confirmed` cell is that
  document's own cycle.
- **Fail closed when no such directory matches.** RFC 068 §13 names this: a test that walked zero
  files and passed is the defect RFC 063's implementer hit.
- **Rule 1 is not mechanized, and the register says so** (`rfcs/deferral-register.md` §1). Do not
  add a check that recognises deferral language — that is a phrase blocklist and property **G**
  exists to condemn one. If you think rule 1 can be mechanized without reading prose, say so in the
  request back rather than implementing it.

## 7. Proofs owed in the request back

RFC 068 §9 is normative and has **twelve** items. Every one states an **observed value**, not only
an exit status: architect review 165 measured a `cargo test` that satisfied *"real exit 0"* while
running **zero** tests. Beyond the RFC's list, this handoff requires:

1. **Each mutation proof asserts the mutation applied.** One missing backtick once made a `sed`
   match nothing, and the test passed against an unchanged file, nearly recording a working fix as
   broken. Show the mutated line, not only the gate's verdict.
2. **Every exit status is the command's own.** Never a pipeline's — `cmd | grep` reports `grep`'s
   status. Capture to a file, then read `$?` from the command itself.
3. **S6's two branches are shown separately** (RFC 068 §9 proof 10): an unnamed row, and a stale
   `Confirmed`. A condition that strengthens another can silently replace it — RFC 064's A1.2 was
   implemented as the whole test and let the door call a non-converged solve `0`.
4. **S2's workflow fires on the event and only on it** (proof 6): a commit touching
   `CHANGELOG.md` runs it; a commit touching nothing else does **not**. A path filter matching
   everything looks exactly like one that works.
5. **Property F** with the range you used, and a justification for any path named under
   `crates/loeres`, `crates/loeres-backend-static` or `crates/loeres-device`.

## 8. Traps measured in advance

1. **Two call sites read `workspace_version()`; one changes.** §1. Changing
   `published_identity.rs:55` would break `--check`'s only working window.
2. **`CHANGELOG.md` line numbers move every release** — the file grows at the top. The three block
   line numbers in §2.1 were measured today; re-run the `grep`. This is register row **D12**'s
   subject, and it has already produced one wrong figure in a tracked document.
3. **Line numbers in `xtask/src/checks/doc_currency.rs` are stale on arrival.** The file grew in
   `0.30.1`. Three citations carried into this cycle were wrong — `door_exit_status_findings` is at
   `:1234`, not the `:862` the previous scope document gave, and this handoff's own first draft put
   the sparse-index check 1 and 9 lines off. Grep for the symbol; do not trust a line, including
   the ones above.
4. **`grep -c` counts lines, not occurrences.** Writing the register, a closure check used
   `grep -c 'loeres::' docs/src/cli.md`, which returns `3` where the chapter names **four** door
   traits across three lines. It would have fired falsely every cycle. Use `grep -o … | wc -l` when
   the unit is occurrences.
5. **In zsh an unquoted `$var` is one word.** Eight `cargo update` commands once went through one
   and seven silently did nothing at real exit `0`. Write commands out literally.
6. **Do not close a register row in passing.** §0's list. Four of the fourteen sit in files these
   slices touch.
7. **The content-digest pipeline needs `LC_ALL=C sort`.** The algorithm says *bytewise*; a locale
   collation produces a different order and a wrong digest that looks like a mismatch in our record.

## 9. What this release is for, in one paragraph you can check against

Before it, both commands this project documented for checking the recorded digests **failed from
every commit in the repository**, and three released entries told readers to run one of them. After
it, a reader verifies the artifact they downloaded with `sha256sum` and `tar`,
`published-identity --against-registry` runs from `main`, a corpus command must prove it ran the
corpus, the roadmap stops promising a future it does not hold, a three-release-old deferral note is
gone, and every remaining deferral has a trigger tied to this schedule. If a slice you implement
does not move one of those sentences, it is not this release's work.

## 10. Findings that hold the cut (architect review 170, 2026-12-12)

**No-Go.** `cargo xtask check` is real exit `0` after the architect's own commit `27221ed`, which
resolved the D14 escalation — **the green gate is not a Go.** Five findings below; N1's design half
and the D14 answer are already written and are not yours to carry.

Every figure here was measured in a detached worktree at `08d1e3c`. Each probe is given so you can
reproduce it before fixing, and each must become a **test in the suite**, not a working-tree
mutation.

### 10.1 N6 — six new checks, zero new tests (root cause; fix this first)

`git diff 34675d1..08d1e3c -- xtask/` adds **0** test functions, and the suite total is **904** —
identical to the pre-release baseline. Every negative behaviour in the request was proven by a
working-tree mutation that leaves nothing behind, so none of it can be re-run and nothing stops the
next edit from reopening it. **P3**: it must hold without a person remembering.

The standard is this project's own, and your own request cites it: F23 was closed by
`paragraph_states_newest_published` **plus**
`paragraph_states_newest_published_is_not_satisfied_by_a_mention_elsewhere`.

**Required.** A negative test per new check, asserting it **fires** on the defect it exists for.
N2, N3 and N4 are each what one such test would have caught at authoring time.

### 10.2 N2 — a bolded row id removes a deferral from the gate entirely

`deferral_register_rows` (`xtask/src/checks/doc_currency.rs:1058`) accepts a row only when the
first cell is bare `D<digits>`.

**Probe.** Change `| D14 |` to `| **D14** |` in `rfcs/deferral-register.md` — bold, in a file whose
other cells already use bold. `cargo xtask doc-currency` → real exit **`0`**, **zero** DEFERRAL
findings. The row leaves *both* halves of the check, its citation requirement and its `Confirmed`
cycle.

**Required.** Normalise the first cell (strip `*`, `` ` ``, whitespace) before the id test. Test:
a bolded id is still seen as a row.

### 10.3 N3 — the corpus guard is crate-blind; R3's class is still open

`CORPUS_TEST_TARGET_LINE` (`xtask/src/checks/conformance.rs:206`) is
`"Running tests/conformance_smoke.rs"`, a filename **both** crates' corpora use, so the assertion
cannot tell them apart.

**Probe.** Replace `docs/src/verification.md:201` with
`cargo test -p loeres-cluster --test conformance_smoke`. The chapter then names `loeres-device` in
**zero** fences. `cargo xtask conformance` → real exit **`0`**, **PASS** — the cluster corpus runs
twice and not one of the twenty device fixtures executes.

**Required.** Pass the expected crate into `run_and_assert_corpus_command` (called at `:186` for
device, `:191` for cluster) and assert the command names it; keep the `Running` assertion. Two
tests: the `--lib` drift you already proved, and this cross-crate drift.

### 10.4 N4 — this release's own entry breaks the block count at publication

`0.30.2`'s `CHANGELOG.md` entry quotes `**Published artifact identity.**` inside a code span, and
the block detector counts occurrences of that literal.

**Probe.** Flip `0.30.2`'s status to `released … published to crates.io` and insert a real identity
block. `cargo xtask doc-currency` → real exit **`1`**:
`IDENTITY: '## [0.30.2]'s entry carries 2 '**Published artifact identity.**' blocks, not exactly`
one. **So the post-release commit of this release fails on a defect already in the tree.**

**Required.** Detect the block as a **line-leading** marker — the real block starts a line, the
quoted mention does not — exactly as `paragraph_states_newest_published` reads its lead as a
prefix. Test: a quoted mention mid-line is not a block. **Do not reword the entry to dodge it**;
that leaves the detector fragile and loses a true account of what the command used to print.

### 10.5 N1 — the range form is withdrawn (the design half is already done)

One sentence, `Rows D1-D14 are all deferred.`, took `doc-currency` to real exit `0` with zero
findings, D14 included — fourteen deferrals discharged by one token. Measured over the document as
it stood: **5** rows named individually, **8** resting on the range, **1** nowhere.

**The range form was the architect's, not yours**, and your doc comment said so correctly. RFC 068
**Amendment 2** withdraws it and narrows S6's claim; the scope document now names all fourteen rows
individually and the range is gone from it.

**Required of you, code only.** `scope_document_named_row_ids`
(`xtask/src/checks/doc_currency.rs:1098`) recognises **bare `Dn` only** — delete the range branch.
Test: a `D1-D14` token satisfies **nothing**.

### 10.6 N5 — the chapter presents two different assurances as one

New prose in `docs/src/verification.md`: *"A second form reproduces the same value without
downloading the crate at all…"*. `sha256sum <download>` proves **your bytes** match our record;
the index `cksum` proves **the registry's claim** matches our record and says nothing about any
download. A reader who runs only the second may believe they verified the file they have. **P5**,
user-facing, and this is the slice whose point is that each digest has an audience.

**Required.** One clause on each form stating what it establishes. Assert nothing new — the fences
are already pinned to their constants.

### 10.7 Your three judgment calls, ruled

- **§8.1 D14 — answered, and not by any of your three options.** Rule 7 of
  `rfcs/deferral-register.md` §1: *a row born after the newest scope document froze is cited by a
  dated in-place amendment to that document.* Written as `## 7.1` of
  `rfcs/handoffs/post-0.30.1-scope/scope-and-decision-points.md`. Your refusal to invent a
  citation was correct and the escalation was right; only the conclusion that no honest home
  existed was wrong — an amendment that *introduces* a subject is not fabrication. Note that
  option 3 was never available: a red `doc-currency` propagates to `release-gate`, and no tag may
  be cut against a red gate.
- **§8.2 yank seam — no.** Do not add a mock seam to `published_identity.rs`: surface existing only
  to make a once-per-release proof convenient is what **P1** rejects. Instead **record the probe
  method** — the canned index line, the assertion, the revert-and-`git diff` confirmation — in your
  next request back, so it is reproducible by someone who is not its author.
- **§8.3 and §8.4 — accepted as disclosed.** No action from you. The trigger's first real exercise
  is the architect's to verify at the post-release commit.

### 10.8 Credit

The `git checkout --` near-miss in §2 was caught and reported rather than quietly repaired; narrow
`sed` reversals confirmed by `git diff --stat` are now the method on both sides of this handoff.
`development.md`'s fixed-point text, including that moving the block into the cut commit only
relocates the problem, is written better than it was asked for. And `--against-registry` genuinely
runs from `main` at real exit `0` across six crates — this cycle's lead finding is closed.

## 11. N7 — the cut is held: CI is red on the cut commit (architect review 172, 2026-12-12)

**The cut plan's step 3 did its job.** The cut commit `27cfd4d` is pushed and **no tag exists**
(`git tag -l 0.30.2` → `0`). Of its four runs, `msrv`, `no-std` and `published-identity` succeeded
— the last being that workflow's first real firing on GitHub — and **`ci` failed**: run
`48983435494`, job `gates`, step `Run cargo xtask check`, `[conformance] FAIL`.

**The corpus is fine.** The same log reports `fixtures: 28 total / 28 passed / 0 failed`. What
failed is the gate's assertion *about* the run.

### 11.1 The defect

Slice 3's `CORPUS_TEST_TARGET_LINE` match is **colour-fragile**. The child emits

```
\x1b[1m\x1b[92m     Running\x1b[0m tests/conformance_smoke.rs (…)
```

so the literal `Running tests/conformance_smoke.rs` occurs **zero** times — an ANSI reset sits
between the two words. The finding message even prints the output it says lacks the line.

**Reproduce it:**

```sh
CARGO_TERM_COLOR=always cargo xtask conformance --suite smoke   # real exit 1, two guard findings
cargo xtask conformance --suite smoke                           # real exit 0
```

Counting literals in the **child's** own output under colour: `Running tests/conformance_smoke.rs`
→ **0**; `test result:` → **1**; `test result: ok.` → **1**.

**Nothing in `.github/workflows/` sets `CARGO_TERM_COLOR`.** The runner colourises on its own, so
the gate cannot assume an uncoloured child — and a contributor whose terminal colours cargo gets a
red gate on a clean tree.

### 11.2 Scope — one of four assertions, enumerated

| assertion | reads | affected |
| --- | --- | --- |
| `CORPUS_TEST_TARGET_LINE` present | the child's **cargo** output | **yes** |
| non-zero passed count | `test result:`, from the **test harness** | no — measured intact |
| `-p`/`--package` names the expected crate | the **command string** | no |
| real exit `Some(0)` | the **exit status** | no |

Do not "fix" the other three. Enumerated here so a second instance cannot survive the round.

### 11.3 Required

1. **Pin the child's environment, not the command string**: set `CARGO_TERM_COLOR=never` on the
   spawned process. **Do not append `--color=never`** — the gate runs the command the chapter
   documents byte for byte and `doc-currency` asserts that equality, so an extra flag would make the
   gate run something it does not document, which is the drift slice 3 exists to prevent.
2. **Strip ANSI escapes from captured output before matching**, so the assertion survives a future
   cargo that colours anyway.
3. **A unit test whose sample output is coloured**, asserting `corpus_command_findings` is silent on
   `"\x1b[1m\x1b[92m     Running\x1b[0m tests/conformance_smoke.rs"`. **Assert the escape is
   present in the fixture string** — a sample that lost its escapes in editing proves nothing, which
   is the same trap as a `sed` that matches nothing.
4. Report **both** real exit statuses: with `CARGO_TERM_COLOR=always` and with it unset.

### 11.4 Why review 171's teeth-test missed it, so the next one does not

Review 171 reverted this fix and watched the right test fail — **locally**, where cargo
auto-disables colour for a non-TTY. The 25 tests feed synthetic `(command, status, output)`
triples and **not one contains an escape sequence**. A local pass is not an environment-independent
pass; when a check parses a subprocess's human-readable output, the fixture must include what the
environment can add to it.

### 11.5 What not to redo

The cut commit's five parts are correct — **the fix lands on top of `27cfd4d`, not instead of it.**
Do not touch the RFC move, the apex scope line, the coverage pin, the README row or the CHANGELOG
heading. The anchor and the release-evidence directory are commit-scoped and die with the new
commit; recomputing them is the architect's step, not yours.
