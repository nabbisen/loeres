# `0.30.1` — implementation handoff

**Status.** Architect handoff, 2026-12-11. **Authorized by the owner on 2026-12-11.**

**What is authorized.** The four slices of
`rfcs/handoffs/post-0.30.0-scope/scope-and-decision-points.md` §6, as `0.30.1`. **RFC 067
(`rfcs/accepted/067-an-identity-a-stranger-can-finish-checking.md`) is the design and is
normative, including its Amendment 1.** This handoff adds concrete values and order; where it and
RFC 067 differ, the RFC wins and the difference is a defect in this file — report it.

**Read `rfcs/handoffs/release-0.30.1/philosophy-test.md` before starting.** It is why two details
of the RFC changed after the freeze, and it records one gap (§2 there) that is deliberately left
open — do not close it in passing.

**Nothing outside these four slices is in scope.** The scope document's §7 lists what was left out
and the cost of leaving it. In particular: do not touch the `published-metadata` escape clause's
absolute-literal blind spot, `device-size-reference`, the probe-B residual, or
`rfcs/destination-sequence.md`'s phase-state question.

## 0. Order, and the version that does not move

Commit order is **1, 2, 3, 4**. Slices 1-3 are one chain; slice 4 is independent and may be done
first or last.

**No slice bumps the version.** `main` carries `0.30.1` and that is the release
(`docs/src/development.md:371-377`: *fixes a defect, or only measures or documents* → the patch
already on `main`, and nobody bumps). **Every slice runs
`cargo xtask release-gate --intended-tag 0.30.1`** from the first commit to the last.

**If any slice finds it needs a new public item on a published crate, stop and send the request
back.** RFC 067 §6 makes "no new public item" load-bearing: it is what keeps this release a patch,
and a slice that adds one has left the RFC. `cargo xtask check-public-api` is the gate that notices.

## 1. Slice 1 — `docs/src/verification.md` states the invariant that actually holds

**The defect.** `docs/src/verification.md:117-119` reads: *"Both are recorded in the release's own
`CHANGELOG.md` entry, the only file this project never rewrites, and `--check` re-derives and
compares them from a checkout of that release's tag."* The clause **"the only file this project
never rewrites"** is false. Measured: commit `7768fa4` changed `CHANGELOG.md` by **36 insertions
and 7 deletions**, all inside the `0.30.0` entry — this file said 108 and 1 until 2026-12-11, a
figure the architect took from `git diff 0.29.1..7768fa4` and stated as a commit's, corrected on
architect review 165 A1 after the implementer measured it; commit `1169833` added `0.29.1`'s
identity block after that release had shipped and been published.

**The replacement must state RFC 067 §2's three clauses** and must not simply delete the clause.
Deleting it removes a false statement and also removes the stated reason the record is trustworthy
(RFC 067 §11). The three clauses, as the RFC fixes them:

1. a released entry's **heading, date and body claims are fixed at the cut**, and are what the
   release page carries;
2. its **status line and identity block are completed once, afterwards**, because neither fact can
   exist before the release;
3. a **body claim is corrected only when a later event falsifies it**, in place and dated.

**Say which of the three a gate holds, and do not imply the others are held.** Clause 2 is asserted
— `doc-currency` requires a released-and-published entry to carry exactly one
`**Published artifact identity.**` block (RFC 066 §2.4). Clauses 1 and 3 are not asserted by
anything, and the philosophy test's §2 explains why no gate is being added. **Do not add one.**

**Proofs.** Quote `git show --stat 7768fa4 -- CHANGELOG.md` in the request back. `cargo xtask check`
real exit `0`, 21 summary lines, two near-miss citations and no third.

## 2. Slice 2 — `published-identity --against-registry`

**New subcommand mode on the existing `published-identity`**
(`xtask/src/checks/published_identity.rs`), not a new subcommand file, and **not added to
`cargo xtask check`**.

### 2.1 The constant Amendment 1 requires

The sparse-index URL layout lives in **one** place, in `xtask`, and both this slice and slice 3 read
it. Measured layout, six of six crates: `https://index.crates.io/<a>/<b>/<name>`, where for a name
of four characters or more `<a>` is its first two characters and `<b>` its next two — so
`lo/er/loeres` and `lo/er/loeres-cli`. **Every name in `PUBLISHED_CRATES` is at least four
characters, measured**, so the shorter-name cases crates.io also defines (`1/`, `2/`, `3/<c>/`) are
**not** in scope: do not implement branches no name in this workspace reaches, and say so in a
comment rather than carrying them. If a future crate name is shorter, the constant's own assertion
must fail rather than silently mis-route — make that a unit test.

### 2.2 What the mode does

For each crate in `PUBLISHED_CRATES` (`xtask/src/checks/published_metadata.rs:113-120`), at the
workspace version:

1. fetch that crate's index entry, built from §2.1's constant, by shelling out to `curl`;
2. select the line whose `vers` equals the workspace version; **fail naming the crate and the
   version** if there is none;
3. compare its `cksum` to the **package** SHA-256 that `CHANGELOG.md`'s identity block records for
   that version, located through `published_identity::PUBLISHED_ARTIFACT_IDENTITY_MARKER` — the
   existing `pub(crate)` constant, not a second parser;
4. **fail naming both values** on mismatch;
5. assert `yanked` is `false`; **fail naming the crate** if it is not.

**No new dependency.** Parse the response in Rust. `grep -rn 'reqwest\|ureq' xtask/` must stay
empty, and `git diff` over `xtask/Cargo.toml` and `Cargo.lock` must show no new package. An HTTP
client would make `cargo xtask check`'s offline property depend on nobody calling it.

### 2.3 Where it runs in the release process

The window is the one `--check` already occupies: **after the post-release commit writes the
identity block, before that commit's version bump.** The block does not exist at publication, and
`--check` cannot run after the bump — measured both ways in
`rfcs/handoffs/release-0.30.0/cut-plan.md` §9. Update `docs/src/development.md`'s publication
section so the step reads as two assertions in one window, not two steps.

### 2.4 Proofs

- **Fires on a wrong digit.** Mutate one character of one recorded package digest, **assert the
  mutation applied** (a `grep -c` for the mutated string, not a `sed` exit status), run the mode,
  record **real exit 1** naming both values, restore, record real exit `0`.
- **Fires on a missing version.** Run at a version the registry does not hold; record the finding
  naming the crate and the version.
- **Offline `check` is unaffected.** `cargo xtask check` real exit `0`, 21 summary lines.

## 3. Slice 3 — the reader's form, as a documented convenience

**RFC 067 §4 and Amendment 1 A1.1 are normative here.** The authority is the recorded block plus
slice 2's assertion; the reader's command is a convenience that **reproduces** that assertion.
Write it that way: a command presented as the only thing standing between a user and a wrong byte
is the shape `rfcs/done/046-pinned-tools-installed-by-identity.md:34` rejects.

**What `docs/src/verification.md` gains**, in the paragraph that already describes the two digests:

- which digest the registry can confirm — the **package** digest, against the index `cksum`, because
  that is the value `cargo` itself verifies on download;
- that the **content** digest has no index counterpart, and is checked by downloading the `.crate`
  and hashing a manifest over its extracted files;
- a **fenced** command built from §2.1's constant, and one sentence stating it reproduces
  `--against-registry` rather than substituting for it.

**The gate Amendment 1 requires.** A `doc-currency` clause asserts the fenced command matches §2.1's
constant — an offline string comparison between a constant and a fence, the shape the door chapter
already uses. **Prove it fires:** change one character of the fenced URL, assert the change applied,
record the gate at real exit `1` naming the file and line, restore, record `0`.

**Also run the command as written**, against the live index, for all six crates, and compare its
output to the recorded block: **six of six**, in the request back.

## 4. Slice 4 — the conformance corpus runs from a published package

**RFC 067 §5 and Amendment 1 A1.2/A1.3 are normative. The file set is settled — do not re-derive
it, and do not widen it.**

### 4.1 The file set, measured

`conformance/smoke` only, and **each crate carries exactly what it can assert**:

| carrying crate | group it asserts | files | bytes |
| --- | --- | ---: | ---: |
| `loeres-cluster` | `cluster-reference-smoke`, and `trusted-cache-smoke` | **28** | **41,227** |
| `loeres-device` | `device-reference-smoke` | **20** | **34,178** |

`trusted-cache-smoke`'s **9** files are among `loeres-cluster`'s 28, all 9 of 9, so that group needs
no second carrier. **Eight of the 28 carry no device group**: putting them in `loeres-device` would
ship fixtures an edge crate's package cannot run, and that is the reason the two sets differ.

### 4.2 The mechanism

`conformance/` stays the **single source**. Each carrying crate holds its copy under its own
`tests/`, located from `CARGO_MANIFEST_DIR` with **no climb** — the shape
`crates/loeres-cli/tests/door/problem.toml` already uses.

**Do not relocate the existing runner.** Measured: `xtask/src/checks/conformance.rs:359-367` tries
`PathBuf::from("conformance")` and then
`Path::new(env!("CARGO_MANIFEST_DIR")).parent().expect("xtask has a workspace parent").join(...)`.
Both branches fail inside an extracted `.crate`: the extraction root has no `conformance/`, and
there is no workspace parent.

**No `..` and no `parent()` in the new test code.** `published-metadata`'s escape clause forbids a
quote followed by `..`, or `../` anywhere, under a publishable crate's `tests/`. It does **not** see
a `parent()` climb — that is a disclosed residual, not permission. A climb here would be the defect
the clause exists to stop, standing where the clause cannot look.

**The forbidden design, so nobody rediscovers it.** One crate carrying everything would need
`loeres-cluster` to reach `loeres-device`. A **dev**-dependency would do it and `zero-bleed` would
not see it: `FORBIDDEN` bars that edge (`xtask/src/checks/zero_bleed.rs:37`) and the tree is
resolved `--edges normal,build`. **That design is rejected on principle.** If something makes the
two-crate shape impossible, send the request back — do not add the edge.

### 4.3 The equality gate

A gate asserts **byte equality** between each source fixture under `conformance/smoke/` and its
packaged copy, so a copy cannot rot into a second truth. **Prove it fires:** change one byte of one
packaged copy, assert the change applied, record real exit `1` naming the file, restore, record `0`.
RFC 067 §11 makes this proof the condition on the two-copy shape: if the gate cannot be made to fire
on a one-byte change, the shape must be withdrawn and the request sent back.

### 4.4 What can and cannot be proved before publication

**Before publication**, the proof is the packaged file set: `cargo package -p loeres-cluster --list`
and `cargo package -p loeres-device --list` show the fixtures, and a copy of each packaged set in a
**fresh empty directory** runs the cases. **After `0.30.1` is published**, the real proof is
`cargo test` inside each extracted `.crate` — that is the architect's publication step, not this
slice's, and RFC 067 §7 proof 7 records it there.

## 5. Proofs owed in the request back

1. Slice 1's two commits quoted, and the three clauses present in the chapter. 2. Slice 2 fires on a
  wrong digit — exit `1` naming both values — with the mutation asserted applied. 3. Slice 2 fires
  on a missing version, naming the crate and the version. 4. No new dependency: `git diff` over
  `xtask/Cargo.toml` and `Cargo.lock`. 5. Slice 3's gate fires on a one-character URL change,
  naming file and line. 6. Slice 3's documented command run live, six of six digests. 7. Slice 4's
  equality gate fires on a one-byte change, naming the file. 8. Slice 4's packaged file sets
  listed, with the counts from §4.1 — 28 and 20 — and the cases run from a copy in a fresh empty
  directory. 9. `cargo xtask check` real exit `0`, **21** summary lines, **2** near-miss citations
  and no third. 10. `cargo test --workspace --all-features` real exit `0`, **16** `test result:`
  lines, and the passing count, which is **889** before this release's new tests. 11. `cargo xtask
  release-gate --intended-tag 0.30.1` real exit `0`. 12. `cargo xtask check-public-api` real exit
  `0`, and a sentence confirming no public item moved.

**Every exit status above must be the real one.** Do not report a status read from a pipeline —
`$?` after a pipe is the last command's. This has cost this project a review round before.

## 6. Traps measured in advance

- **`cargo xtask check` has 21 summary lines and 2 near-misses today.** A third near-miss means new
  prose introduced a citation-shaped token near the word *review*; it is reported, not blocking, and
  it is still a defect in the prose.
- **`published-identity --check` cannot run after a version bump.** Both directions measured in
  `rfcs/handoffs/release-0.30.0/cut-plan.md` §9. If a slice needs it, run it before the bump — and
  no slice in this release bumps anything.
- **A `0.1 Amendment` heading in an Accepted RFC must not be named in its Status line.**
  `parse_design_freeze` requires the status to end with `)`; `check_done_rfc_amendments_are_named_by
  _status` only applies to `rfcs/done/`. RFC 067's Amendment 1 records this, and the naming is owed
  when the RFC moves to `done/` — which is the architect's step at the cut, not a slice's.
- **Do not add a phrase blocklist anywhere.** Property **G** exists because one was once mistaken
  for a currency check.

## 7. After the slices — two findings that hold the cut (architect review 166, 2026-12-12)

The four slices are done and architect reviews 165 and 166 closed their findings N1-N4. Two further
items, both introduced while closing N1 and N3, hold the cut. Both are one gate clause. The full
measurements are in architect review 166; this section is the tracked record of what is owed.

**N5 — `docs/src/verification.md`'s fixture counts are asserted by nothing.** The new paragraph
states *"all 28 for `loeres-cluster`, the `device-reference-smoke` subset of 20 for
`loeres-device`"*. `corpus_drift_findings` now ties `CLUSTER_SMOKE_FIXTURES` and
`DEVICE_SMOKE_FIXTURES` to `conformance/smoke/` itself, so the lists can no longer drift from the
corpus — but nothing ties the chapter's two numerals to the lists.
`grep -rn 'CLUSTER_SMOKE\|DEVICE_SMOKE\|device-reference-smoke\|conformance_groups'
xtask/src/checks/doc_currency.rs` returns no hits. The same counts also sit in
`xtask/src/checks/published_metadata.rs:78` and `:185`.

So the first legitimate corpus change leaves the chapter saying *"all 28"* of a package carrying 29,
with every gate green. **Assert the two numerals against the two list lengths**, on the precedent of
the `doc-currency` clause slice 3 added for `docs/src/verification.md:143`'s sparse-index URL — the
same shape, a document literal against a computed value. Either assert the two `xtask` doc comments
the same way or stop naming counts in them.

**N6 — no gate or workflow runs the command that proves N1 is fixed.** `cargo test -p loeres-device
--test conformance_smoke` with no features is the only invocation that compiles
`conformance_smoke_requires_owned_arrays`: every workspace-wide build unifies `owned-arrays` on, and
`.github/workflows/ci.yml:23` runs `--workspace --all-features`. So restoring the file-level
`#![cfg(feature = "owned-arrays")]`, or deleting the guard test, leaves `cargo xtask check`,
`release-gate` and all three workflows green while N1 returns unchanged. The command inside the
panic message is unasserted too, so renaming the test target silently stales the text a
stranger is told to type.

This is the property **B** shape Amendment 1 struck from S3 — a reader-facing command no gate
asserts — re-entering through S4's own fix. **Run the no-feature invocation in a gate and assert
real exit `101` *and the panic message***, plus the feature-on invocation at real exit `0` with a
non-zero test count. Matching the message matters: a gate that accepts any non-zero status would be
satisfied by a compile error, which is the same defect in miniature. Prove it fires two ways —
restore the file-level `cfg` and record real exit `1`; separately break the binary's compilation and
show the gate still fails for the right reason.

**Neither is a correctness defect and nothing false ships today.** The cut is held because `0.30.1`
exists to repair a false sentence in this chapter, and a repair nothing watches repeats the shape of
the original defect.

## 8. N5 and N6 closed; one finding left (architect review 167, 2026-12-12)

Reviews 165, 166 and 167 closed N1-N6. One finding holds the cut. Full measurements are in
architect review 167; this is the tracked record.

**N7 — `device_feature_guard_findings`'s message-match cannot fail.** The gate extracts the command
from the guard test's own `panic!` message and then asserts the no-feature run's output *contains*
that command. The output **is** that message, so the assertion holds by construction whenever the
guard fires, whatever the command says. Measured: editing only the command text inside the message
to `--features banana` — a command that exits with *"none of the selected packages contains these
features"* — leaves `cargo xtask conformance --suite smoke` at real exit **0**, PASS. The feature-on
run the gate performs is hardcoded (`xtask/src/checks/conformance.rs:143-151`), so the command the
message names is never executed and never checked.

The function's doc comment also claims *"a renamed test target or an edited message must fail this
gate"*. The first half holds — renaming gives real exit `1`, `cannot read …`. **The second half is
false.** And its cited precedent, `check_sparse_index_url_documented`, compares a **document**
literal against a value **computed in code** — two independent sources, which is why that clause can
fail. Here both sides are one string from one file. The analogy is inverted.

**The fix is the mechanism, not the comment.** Run the **extracted** command for the feature-on
case instead of the hardcoded argument list: then the message must name a command that works, which
is the independent source the comparison lacks. Pass it as an argument vector, never through a shell
— `run_cargo` already takes `&[&str]`; split on whitespace and drop the leading `cargo`. Keep
asserting the non-zero passed count, so a command that compiles and runs nothing still fails. The
no-feature run and its `101` stay hardcoded: that is the stranger's bare invocation by definition.
Correct the doc comment as well, but a corrected comment alone is a disclaimer, and prose saying a
gap exists does not close it.

**Part of this is the architect's.** Review 166 §8.2 asked for "the panic message" to be matched and
did not say against what; a reviewer who asks for a comparison owes both sides of it.

**Nothing false ships today** — the command in the message is correct, measured. The cut is held
because the owner, asked on 2026-12-12 whether to ship with cheap findings open or close them
first, chose to close them first, and this is the same trade-off at the same scale.

## 9. N7 closed; one clause left (architect review 168, 2026-12-12)

N1-N7 are closed. One finding holds the cut, and **review 168 §2 enumerates every claim in
`docs/src/verification.md:154-167` and what holds it**, so this is the complete remaining list for
that paragraph rather than another single item found by reading it again. Full measurements are in
architect review 168.

**N8 — the chapter's own two commands are asserted by nothing.** `docs/src/verification.md:165-167`
fences `cargo test -p loeres-cluster --test conformance_smoke` and
`cargo test -p loeres-device --features owned-arrays --test conformance_smoke`.
`grep -rn 'conformance_smoke' xtask/src/checks/doc_currency.rs` returns **no hits**. Rename either
test target, or the `owned-arrays` feature, and the shipped book tells a stranger to run a command
that errors, with every gate and workflow green. **Both commands work today** — measured, `5 passed`
and `3 passed` — so this is drift risk, not a live falsehood. Reach is why it ranks above the
guard's panic message: the message is read only by someone who already ran the wrong command; the
chapter is what a stranger reads first.

**R1 — the guard gate accepts a working-but-wrong command.** Replacing the message's command with
`cargo test -p loeres --lib` leaves `cargo xtask conformance --suite smoke` at real exit **0**,
PASS: the gate proves the command *works*, not that it runs *this corpus*. **Do not fix this with an
expected passed count.** A hardcoded `3` is the N5 defect two rounds old, and the first device
fixture added would make it false.

**One clause closes both: one source of truth for these commands.** Assert the chapter's two fenced
lines against the command `device_feature_guard_findings` extracts and runs, and against the cluster
invocation the gate can run the same way. Then the chapter is gated, the message is gated, and the
commands are proved to work by being run — **with no count anywhere**. R1 dissolves, because a
working-but-wrong command would no longer match the chapter.

**R2 — one phrase.** The corrected doc comment's *"an edited message fails it too"* is
unconditional, and R1 is its exception. Once the unification lands it becomes true as written; if it
lands differently, the phrase needs its condition.

**Where the changes go.** The new clause in `xtask/src/checks/doc_currency.rs`, beside
`check_sparse_index_url_documented`, which is its precedent and its shape. The cluster invocation it
compares against, and the R2 doc-comment phrase, in `xtask/src/checks/conformance.rs` —
`device_feature_guard_findings`, whose hardcoded feature-on argument list at `:143-151` became the
extracted command in `1197aae`. The asserted text itself is `docs/src/verification.md:165-167`. No
other file is in scope: this round's diff should touch those three and `CHANGELOG.md`.

**The drip is the architect's, and it stops here.** Review 166 N5 examined this paragraph and
asserted its two numerals without looking at the two commands beside them; review 167 examined the
guard's message and not the chapter it points at. §2 of review 168 is the enumeration that was owed
two rounds ago.

## 10. Closed — N1 through N8, R1 and R2 (architect review 169, 2026-12-12)

**Nothing further is owed by the dev team for `0.30.1`.** Architect review 169 verified N8, R1 and
R2 closed, with six probes re-run independently, and gave Go on the work and on the cut.

**Review 169 §1 is the enumeration this thread kept not having**: all **eight** ways the
documented-command mechanism could be green while wrong, each measured. Seven are held. The eighth
is R3.

**R3 — disclosed residual, not owed.** A **coordinated** edit of both
`docs/src/verification.md:167` and `crates/loeres-device/tests/conformance_smoke.rs:97`'s message to
another working `loeres-device` command — measured with `cargo test -p loeres-device --lib`, which
runs 10 tests and none of the twenty fixtures — leaves `doc-currency` and `conformance` both at real
exit **0**. Every *drift* mode is caught; this one needs a deliberate edit to two files in two
places, visible in any diff touching both the chapter and a test file. Both commands are correct at
`a99ac1c`, measured.

**Its closure, for the next cycle, in one line and with no count:** assert that each corpus run's
output names the corpus's own test path — `owned_arrays::` for the device run, the cluster
equivalent for the cluster run. A module rename then fails loudly, which is right; a fixture added
changes nothing, which is why this is not review 165 N3's hardcoded-count defect returning.

**Why the architect stopped here rather than asking for it now.** Review 168 §4 set the closure
criterion for N8 and R1, and this round met it exactly. R3 is a new idea of the architect's, found
after the brief was written; a sixth blocking round against a standard raised after the fact is a
moving target, not a review. Recorded in `rfcs/handoffs/release-0.30.1/cut-plan.md` §7.3 so it
reaches the next scope rather than only the review corpus.
