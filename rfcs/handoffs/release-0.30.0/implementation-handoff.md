# `0.30.0` — implementation handoff

**Status.** Architect handoff, 2026-12-10. **Authorized by the owner on 2026-12-10.**

**What is authorized.** The five slices of
`rfcs/handoffs/post-0.29.1-scope/scope-and-decision-points.md` §6, as `0.30.0`, with §8's
decisions 2 through 5 as recommended there. **RFC 066
(`rfcs/accepted/066-an-artifact-a-stranger-can-check.md`) is the design for slices 4 and 5 and is
normative**; slices 1, 2 and 3 are specified here and nowhere else.

**Nothing outside these five slices is in scope.** The scope document's §7 lists what was
deliberately left out and the cost of leaving it; do not fix those in passing.

## 0. Order, and the one thing that changes mid-release

Commit order is **1, 2, 3, 4, 5**. They do not interact except through the version.

**Slice 1 performs the version bump**, because it is the first slice whose content forces it
(`docs/src/development.md:376-380`: *adds functionality a caller can call* → a minor, bumped by the
first such slice). So:

- **before slice 1 lands:** every slice runs `cargo xtask release-gate --intended-tag 0.29.2`;
- **from slice 1 onward:** `cargo xtask release-gate --intended-tag 0.30.0`.

`cargo xtask check` must pass on **every** commit, not only at the end.

## 1. Slice 1 — the door reports its version

**What is wrong.** `loeres --version` and `loeres -V` both exit **2** with
`error: unexpected argument '--version' found`, and a second line reading
`tip: to pass '--version' as a value, use '-- --version'` — which, followed, makes the door look for
a file named `--version`. `crates/loeres-cli/src/cli.rs:30-37` never calls `.version(...)`, and
`Cargo.toml:63` pins `clap` without the `version` feature. The flag is named **nowhere** in RFC 064,
RFC 065 or `docs/src/cli.md` — including its §6, *"What this door does not do"*
(`docs/src/cli.md:121-130`), which lists three other absences. So it was never decided.

**Exit `2` itself is correct and must not change.** `docs/src/cli.md:112` documents `2` as *"usage
— the command line itself was wrong"*, decided by *"the argument parser"*. This slice adds a
capability; it does not touch the status table.

### 1.1 The change

1. `Cargo.toml:63` — add `"version"` to `clap`'s feature list. Nothing else on that line moves.
2. `crates/loeres-cli/src/cli.rs` — `command()` gains `.version(env!("CARGO_PKG_VERSION"))`.
   **Use `env!`, never a literal.** The claim is then structurally the workspace version rather than
   a copy of it, so there is nothing for a gate to catch and nothing to update at the next bump.
3. `docs/src/cli.md` §1 — one sentence after the existing *"You type the project's name, not
   `-cli`"* paragraph, saying that `loeres --version` prints the version you installed.
   **Do not add a fenced output block for it.** A fence would pin a version literal into the
   chapter and need editing every release, which is the hand-maintained copy this project removes
   rather than adds.
4. `crates/loeres-cli/tests/exit_statuses.rs` — one test, using the `output(&["--version"])` helper
   already at line 29: exit code `0`, and stdout equal to
   `format!("{} {}\n", cli::BIN_NAME, env!("CARGO_PKG_VERSION"))` — `clap` prints
   `<command name> <version>`. Assert the whole string, not a `contains`.

### 1.2 The bump, in the four gated places

`docs/src/development.md:382-392` enumerates them; all four move in this slice:

1. the workspace version at `Cargo.toml:36` **and the six `[workspace.dependencies]` pins** at
   `Cargo.toml:45-50` — seven occurrences of `0.29.2` become `0.30.0`, and
   `published-metadata` fails closed if any is missed;
2. **all eight lockfiles** — `git ls-files '*Cargo.lock'`. Relock by running `cargo update
   --workspace` in each of the eight workspace directories; the diff must be **version strings
   only**, and the request back must state the count and that nothing else changed;
3. the apex `This tree` field in all seven apex documents, `0.29.2` → `0.30.0`.
   `Last reconciled repository release` **stays at `0.29.1`** — RFC 024's inequality is strict and
   the release has not happened;
4. `CHANGELOG.md:14` — `## [0.29.2] — unreleased` becomes `## [0.30.0] — unreleased`, **keeping the
   `**Release status:** unreleased` line directly beneath it.** That line is not optional: a
   placeholder without it leaves `main` unable to pass its own release gate, which happened twice
   and is recorded in `rfcs/handoffs/release-0.28.0/cut-plan.md`'s F22 retraction note.

### 1.3 Two costs to measure, not assume

- **The dependency count.** `Cargo.toml:59` records the `clap` chain as *"4 crates (clap,
  clap_builder, clap_lex, anstyle), none pulling `derive`"*. Re-measure it after the feature
  addition and **state the number in the request back**. If it moved, stop and say so.
- **MSRV margin is zero.** `Cargo.toml:60-62` records that `clap_builder` and `clap_lex` both
  declare `rust-version = "1.85"`, equal to this workspace's. Run the `+1.85.0` check and report
  its real exit status.
- **`--help` output gains a line.** `clap` will add `-V, --version` under `Options:`. Check whether
  any assertion reads `--help`'s text, and report what you found either way — an absence claim
  needs the search that produced it.

## 2. Slice 2 — `ROADMAP.md` stops claiming an answered question is open

**What is wrong, quoted.** `ROADMAP.md:69-71`: *"**T4, a benchmark harness, is the open theme.** The
owner's fourth visitor question, 'how effective or powerful', is the one RFC 035 §4 deferred, and it
is still unanswered."* And `ROADMAP.md:74-75`: *"The themes still open are T4, T5 (LP) and T6's
three closed items."*

**Measured against the tree:** `rfcs/done/037-measuring-effectiveness-and-cost.md:3` reads
**Implemented (v0.22.2)**; `docs/src/effectiveness.md` is 132 lines titled *"How Effective and How
Powerful"* and is in the book at `docs/src/SUMMARY.md:13`; the harness is
`xtask/src/checks/bench.rs` (976 lines), `bench_baseline.rs` (599), `throughput.rs` (379) and
`lp.rs` (601), reachable as four `cargo xtask` subcommands at `xtask/src/main.rs:66-69`; RFC 039
S4's decision is recorded at `CHANGELOG.md:1253-1254`. `ROADMAP.md` **never cites** RFC 037, the
chapter or any of the four subcommands, and its own cited authority
`docs/specs/loeres-roadmap-milestones-v1.md` contains zero occurrences of `benchmark`, `effective`,
`how powerful` or `unanswered`.

**Corrected 2026-12-10, by the implementer, and the error was the architect's.** This sentence read
*"`ROADMAP.md` contains **zero** occurrences of `037`, `effectiveness` or `bench`"*, which is false
as written: that grep returns **2** hits at `98fc008`, because `benchmark` contains `bench` and
`effectiveness` appears there as ordinary prose. The substantive claim — no *citation* of RFC 037,
the chapter or the subcommands — held, and is what the sentence now says. The same false form is at
`rfcs/handoffs/post-0.29.1-scope/scope-and-decision-points.md:214`, left in place as a dated record
with this correction as its pointer. An absence claim needs the search that produced it, and the
search has to be the one the claim makes.

### 2.1 What the replacement must say, and must not

**Must say:** that the question is answered, where (`docs/src/effectiveness.md`), that the harness
exists and how it is invoked, that T5's dedicated-algorithm decision was taken on evidence and
where it is recorded, and that T6's three items are what remains closed-until-a-consumer.

**Must not say:** that throughput is checked. `docs/src/effectiveness.md`'s own table marks
throughput *"**no**: unchecked, and marked as such"*, and the replacement must carry that limit
rather than round it off. Nor may it restate the implemented RFC scope or the release list — that is
the hand-maintained copy RFC 048 deleted from seven documents and RFC 053 found still in this file.

**Do not edit the paragraph's history.** `ROADMAP.md`'s architecture-recovery notice shows the house
style: a dated statement, kept. State that the claim was restated as current at `3a2f8ca`
(2026-10-31), 24 days after the chapter answering it shipped, so the correction records why it was
needed rather than appearing to have always been there.

## 3. Slice 3 — a `scheduled` phase may not name an RFC that does not exist

**RFC 053 Amendment 3.** `phase_rfc_findings` (`xtask/src/checks/doc_currency.rs:2383`) constrains
a `scheduled` phase two ways today: at least one named RFC, and at least one not yet in
`rfcs/done/`. **Both are satisfied by a number that names nothing.**

**Measured, each spelling run against the gate with the mutation asserted applied first:**

| Phase IV as | `cargo xtask doc-currency` |
|---|---|
| `deferred`, `**RFCs.** —` | real exit 0 |
| `scheduled`, `**RFCs.** —` | real exit 1, *"is `scheduled` but names no RFC"* |
| `scheduled`, `**RFCs.** 028` | real exit 1, *"should be `shipped`"* |
| `scheduled`, `**RFCs.** 066` **before RFC 066 existed** | **real exit 0, zero findings** |

So the only spelling of "authorized, design not yet written" the gate accepted was a reference to
nothing — the vacuous-claim class `0.29.0` spent a release removing from three other places. The one
precedent makes it concrete: `git show 7878a0a:rfcs/destination-sequence.md` has Phase III
`scheduled` with `**RFCs.** 058` while RFC 064, the RFC it was waiting for, did not exist at that
commit.

### 3.1 The clause

Add to the `scheduled` branch: **every named RFC must resolve to a file under `rfcs/`**, in any
lifecycle folder — not merely fail to be in `rfcs/done/`. Derive the set of all RFC numbers the
same way `done_numbers` is derived, by `numbered_rfc_file`'s own filename grammar, but over the four
folders `check_rfcs.rs`'s `RFC_DIRS` names rather than `done/` alone. **Do not re-derive it from
`implemented_scope`'s rendered range** — that is a different question, and the existing doc comment
at `xtask/src/checks/doc_currency.rs:2371-2382` says why.

Finding text, in the module's existing voice:

```text
PHASE STATE: rfcs/destination-sequence.md's Phase IV is `scheduled` but names RFC 099, which
does not resolve to a file under rfcs/
```

### 3.2 The amendment itself

`rfcs/done/053-a-sequence-the-repository-holds.md` gains `## 0.3 Amendment 3`, and its **Status
line must name it** — `check_done_rfc_amendments_are_named_by_status`
(`xtask/src/checks/check_rfcs.rs:187`) requires every `0.N Amendment` heading in a `done/` RFC to be
named there. The current line is the model: *"Amendment 1 was made while Accepted; Amendment 2 was
made while Implemented; both under RFC 000's in-place-amendment rule."* Amendment 3 is also made
while Implemented.

The amendment must record **why the old clause was not enough**, with the measured exit `0` above,
and that the practice it makes mechanical is the one Phase IV followed on 2026-12-10: the phase
moves to `scheduled` in the commit that adds its RFC.

### 3.3 Proofs

- The new clause fires: Phase IV with `**RFCs.** 099` → **real exit 1** with the finding above.
- It does not fire on the tree as it stands: RFC 066 is in `rfcs/accepted/`, so Phase IV passes.
- The two existing clauses still fire: re-run the second and third rows of §3's table.

## 4. Slice 4 — RFC 066 S1, the identity of what users receive

**RFC 066 §2 is the specification.** It is normative; this section gives sites and the traps.

- **Subcommand** — `cargo xtask published-identity [--check]`, dispatched in
  `xtask/src/main.rs` beside the existing arms. Crate list and order:
  `PUBLISHED_CRATES` at `xtask/src/checks/published_metadata.rs:113-120`.
- **It needs the registry and must not join `cargo xtask check`.** RFC 066 §2.2, on §7.1's
  measurement: at an unpublished workspace version five of six crates exit **101**. The subcommand
  must say so in its own error when packaging fails, naming the tag-checkout requirement, rather
  than printing cargo's resolver output alone.
- **Two digests per crate**, defined in RFC 066 §2.1. The content digest's definition is exact and
  must be implemented as written: `sha256  path` lines over every file in the extracted package,
  sorted bytewise, with the `<name>-<version>/` root prefix stripped, then one SHA-256 over that
  text.
- **Block placement** — the released version's `CHANGELOG.md` entry, written by the post-release
  commit (RFC 066 §2.3). The block names the cargo version that produced the package digests.
- **`doc-currency` asserts shape, not values** — RFC 066 §2.4, four clauses, offline, over the
  newest published version only.
- **`docs/src/verification.md`** — the new paragraph, and the narrowing at `:98-102` that RFC 066
  §2.5 requires. The existing sentence claims the gates are proven *"against what a consumer would
  actually receive"*; that is true of the source archive and false of `cargo install`.

**This release cannot record a block for `0.30.0` before `0.30.0` is published.** The slice
delivers the command, the gate clauses and the chapter; the block for this release is written at the
post-release commit, which is the cut plan's work and not yours.

## 5. Slice 5 — RFC 066 S2, every test in a published crate runs from the package

**RFC 066 §3 is the specification.** Sites:

- **`crates/loeres-cli/tests/door/problem.toml`** — byte-identical to the chapter's `## 2` TOML
  fence content (today `docs/src/cli.md:22-28`, 7 lines).
- **`crates/loeres-cli/tests/door/expected-stdout.txt`** — byte-identical to the `## 3` text fence
  content (today `docs/src/cli.md:62-71`, 10 lines). Mind the trailing newline: the current test
  compares stdout against `format!("{expected}\n")`, so the file holds the fence content **plus one
  trailing newline** and the new test compares stdout against the file verbatim.
- **`crates/loeres-cli/tests/door_chapter.rs`** — reads the two fixture files from
  `CARGO_MANIFEST_DIR`, fails closed if either is missing, runs the real binary, compares. Keeps the
  compiler-direction `where`-bound function. **Loses `chapter_path`, `read_chapter`,
  `section_after`, `fenced_block_after` and `loeres_identifiers_named_in`** — those move to
  `doc-currency`, and nothing may be left behind unused.
- **`crates/loeres-cli/src/contract.rs`** — `DOOR_EXIT_TRAITS`, the four names currently in
  `TRAITS_SECTION_7_MUST_NAME` (`crates/loeres-cli/tests/door_chapter.rs:157-162`). The `where`
  bound must bound exactly those four, as it does today.
- **`xtask/src/checks/doc_currency.rs`** — two new door checks beside the existing four
  (`door_install_findings` at `:773`, `door_config_defaults_findings` at `:841`,
  `door_exit_status_findings` at `:862`, and `door_grammar_findings` in
  `xtask/src/checks/conformance/spec_keys.rs:241`): the fence/fixture byte equality, and §7's
  identifier set against `loeres_cli::contract::DOOR_EXIT_TRAITS`.
- **`xtask/src/checks/published_metadata.rs`** — RFC 066 §3.4's class clause: no file under a
  publishable crate's `tests/` may resolve a path outside its package root.

**Check the packaged file set after adding the fixtures.** `cargo package -p loeres-cli --list
--offline --allow-dirty` returns 17 paths today; state the new count and the two new paths in the
request back.

## 6. Proofs owed

**RFC 066 §5's eight items are owed in full for slices 4 and 5**, including item 6 — build
`loeres-cli`'s `.crate`, extract it into **its own empty directory**, run `cargo test` there, and
show that every test target passes. That is the assertion C1 failed and the one a user will make.

Additionally:

- **Slice 1:** the four commands `loeres --version`, `loeres -V`, `loeres --help` and `loeres` with
  no argument, each with its **real** exit status and first line; the dependency count; the
  `+1.85.0` check's real exit status.
- **Slice 2:** no proof beyond `cargo xtask check`; it is a document correction. State the searches
  that confirm the replacement's claims rather than restating this file's.
- **Slice 3:** §3.3's three proofs.

**Every proof is a real exit status, never a printed one, and never a pipeline's.** Before reading
any mutation proof's exit status, assert the mutation applied: `git status --short` shows the
expected file modified, and a `grep -c` of the mutated token returns the expected count. A `sed`
that matched nothing and a test that passed is how a working fix nearly got recorded as broken one
release ago.

## 7. What the request back must contain

1. Per slice, the commit SHA and the real exit status of `cargo xtask check` and
   `cargo xtask release-gate --intended-tag <version>` at it — with the correct intended tag for
   that slice's position (§0).
2. The three figures §1.3 asks for, stated as measurements.
3. The `--version` quartet of §6, verbatim first lines.
4. The lockfile diff summary: changed-line count, and the result of a filter for any changed line
   that is **not** a version string.
5. The mutation proofs of §3.3 and of RFC 066 §5 items 2, 3, 4, 5 and 7, each with its mutation
   assertion and its real exit status.
6. RFC 066 §5 item 1 and item 6 in full, with the commands and their output.
7. The packaged file-set count and the two new paths (§5).
8. Anything you found that this handoff is wrong about. **Say it rather than working around it** —
   three of this release's five slices exist because a previous document's claim was measured and
   failed, and one slice's design moved twice on the day it was written.

## 8. Traps measured in advance, so nobody pays for them twice

- **`include` cannot reach outside a package root, and does not say so.** With
  `include = [..., "../../docs/src/cli.md"]` in `crates/loeres-cli/Cargo.toml`,
  `cargo package --list` gives **real exit 0, nothing on stderr, and the same 17 paths**. If you
  reach for that mechanism, this is what you will see.
- **Five of six crates cannot be packaged before publication.** Real exit **101**,
  *"candidate versions found which didn't match: 0.29.1, 0.29.0, 0.28.0"*, `location searched:
  crates.io index`, with and without `--offline`. Only `loeres` packages, having no workspace
  dependency.
- **The package digest moves with the cargo version.** `b871daf8…` under cargo 1.100.1 and
  `3a0ceae6…` under 1.85.0, for byte-identical content. Do not treat a digest mismatch across
  toolchains as a defect; RFC 066 §2.1 is why there are two anchors.
- **A `scheduled` phase naming a nonexistent RFC passes today.** That is slice 3's whole subject;
  do not "fix" the destination sequence instead of the gate.
- **The placeholder's status line.** §1.2 item 4. It has been dropped twice.
