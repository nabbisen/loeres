# `0.29.1` — implementation handoff, RFC 065

**From.** Architect, 2026-12-10. **Authorized by the owner on 2026-12-10**: RFC 065 accepted, and
items 1 and 3 of `rfcs/handoffs/release-0.29.1/scope-and-decision-points.md`.

**Design.** `rfcs/accepted/065-what-the-door-prints-and-where-it-leads.md`. Read **§0.1 Amendment
1**, §2, §3, §5 and §7 before starting. **§7 holds seven measurements taken before the freeze; two of them changed the
design and one corrected the scope document.** Where this handoff and the RFC disagree, the RFC
governs — **report the disagreement rather than resolving it.**

## 1. No version bump — measured, not assumed

`docs/src/development.md:365-397` requires a slice that moves the release's position to bump the
version **before** the cut, in four gated places. **This slice does not move it.** Every change is
a test or documentation; `xtask` is untouched by S1's mechanism and nothing a caller can call
moves, so the first row of that section's table applies — *"nobody; the placeholder was right."*

Measured today, all three already correct, so **you change none of them**:

| place | current value |
| --- | --- |
| `Cargo.toml:36` workspace version | `0.29.1` |
| `docs/src/specifications.md:17` apex | `This tree: **0.29.1**.` |
| `CHANGELOG.md:14` heading | `## [0.29.1] — unreleased` |

**This section exists because the architect omitted it last cycle** and the implementer had to
catch it (review `157` N1) — itself a repeat of the RFC 042 error named in `development.md:397`.
If your work somehow makes a callable surface move, **stop and report**: the release becomes
`0.30.0` and four places need bumping before any gate can run.

## 2. S1 — assert the door's printed output

**New file:** `crates/loeres-cli/tests/door_chapter.rs`.

Model it on `crates/loeres-cli/tests/exit_statuses.rs`, which already runs the real binary
(`:30`, `Command::new(env!("CARGO_BIN_EXE_loeres"))`) and writes scratch files via `write_problem`
into `std::env::temp_dir()`.

**What it does.**

1. Resolve the chapter as `env!("CARGO_MANIFEST_DIR")` joined with `../../docs/src/cli.md`.
   `exit_statuses.rs` reads no repository file, so there is **no precedent in this crate** for the
   path — this is the one part of the mechanism with no model to copy.
2. Extract the `[problem]` input from §2's ```` ```toml ```` fence and the expected output from
   §3's ```` ```text ```` fence. **Parse by fence delimiters and section, not by line number** —
   line numbers rot on the next edit, which is why RFC 062 forbade them as citations.
3. Write the input to a scratch file; run the binary on it.
4. Assert **stdout equals the `text` fence in full** — all ten lines, byte for byte — and that the
   **exit status is `0`**.

**It must fail closed.** If the chapter cannot be read, or either fence cannot be located, the test
**fails**. It must not pass, and must not skip. RFC 063's implementer hit exactly this: a real-tree
test passed root `"."` while `cargo test`'s working directory is the package's, so it walked zero
files and reported success. A fence-locating test that silently matches nothing is that defect
wearing this slice's name, and §5 requires you to prove it cannot happen.

**Do not embed the expected output in the test.** The whole design is that the chapter is the
single source: its problem file exists nowhere else in the repository, so input and expectation
cannot drift from each other or from the binary. A copy in the test re-creates the drift this
slice removes.

**The line ranges, as of 2026-12-10 — and deliberately not the content.** The input fence is
`docs/src/cli.md:21-29` (content `:22-28`, seven lines) and the output fence is `:61-72` (content
`:62-71`, **ten lines**). **This handoff does not reproduce either block, on purpose.** RFC 065 §2
records that the chapter's problem file exists nowhere else in the repository, and a copy here
would make that measured claim false the moment it was written — as well as creating exactly the
second source the slice exists to prevent. Read both fences from the chapter.

**The architect ran this end to end on 2026-12-10**: extracting the input fence, building
`loeres-cli`, running `target/debug/loeres` on it and `diff`ing against the chapter gave
**byte-identical output, 10 of 10 lines, exit 0**. So the mechanism works and **the claim is true
today** — which is why a green test is not evidence and §5 requires mutation.

## 3. S2 — the exit onward, as a new §7 of the door chapter

`docs/src/cli.md` is **130 lines** and §6, *"What this door does not do"*, runs to the end of the
file. Add a new **§7** after it.

**Measure the map first, and report it before writing the text.** RFC 065 §3 and M7 are explicit:
RFC 047 §3.1 names `BoxBounds` and `LinearInequalities` because it was describing the constraint
structure, but the root re-export list (`crates/loeres/src/lib.rs:40-43`) also carries
`QuadraticObjective`, `QuadraticProgram`, `CurvatureBounds` and `ProgramShape`, and the door's
objective keys (`quadratic`, `linear`, `quadratic_diag`, `center`) plausibly map onto one of them.

So: **measure the correspondence from `loeres_cli::contract::PROBLEM_KEYS` to the traits that
actually carry those values, and name what you find.** If it is not two traits, that is the answer.
**Report it rather than making it fit §3** — the architect's scope documents have been wrong three
times this cycle about what a hit list contains, and the standing instruction is to report rather
than decide alone.

**The audience constraint is the point of the slice, not decoration.** This chapter's reader is
explicitly someone with *"no wish to write Rust at all"* (`docs/src/getting-started.md:11-14`
sends them here on exactly that basis). §7 is an **exit** — "if you outgrow this door, here is
where the same problem is expressed in Rust" — placed after the limitations. **A trait pointer
among the door's instructions would add confusion to the readers this chapter serves**, which
would make the slice a regression dressed as an improvement. Keep it short: a pointer, not a
tutorial. If the measured map needs real explanation, **stop and report** — §7 becoming a tutorial
is outside a patch release.

**The assertion is the compiler.** Add to `door_chapter.rs`:

```rust
use loeres::{BoxBounds, LinearInequalities /* plus whatever the measurement names */};
```

so renaming or removing a named trait **fails to build**. `crates/loeres-cli/Cargo.toml:24`
already depends on `loeres`, and the traits are re-exported at the crate root, so `loeres::BoxBounds`
is the user-facing path and the one the chapter must print.

**Do not use `public_api.rs` for this.** `xtask/src/checks/public_api.rs:208` is a token scan that
matches `pub trait ` and cannot assert a named trait exists; RFC 062 §6 recorded ~339 unasserted
`pub` items across five published crates. The scope document claimed it "already tracks" these
traits — **that was wrong**, and M4 is why the mechanism changed.

## 3.1 S3 — rename a test that claims to read the chapter and does not

**Added by RFC 065 Amendment 1, which corrects a false claim in the RFC you were handed.**

`crates/loeres-cli/src/read/tests.rs:6` holds `the_rfc_064_example_reads`, which embeds the
chapter's `[problem]` table as a **string literal**. So a test named for RFC 064's example does not
read RFC 064's example: if the chapter's example changes, that test keeps passing against the old
copy while its name says otherwise. That is RFC 062's subject — a name claiming more than its body
checks — inside the crate this slice is about.

**Rename it to describe what it actually does**: a parser test over a general-form problem. S1 now
covers "the chapter's example works" end to end through the real binary, so this test's job is
genuinely narrower than its name.

**Two alternatives are rejected in the RFC, so do not implement them**: sharing S1's extraction
helper with it (a `#[cfg(test)]` module inside the crate cannot import from `tests/`, so it would
mean a second copy of the helper or new non-test surface in a published crate), and deleting it
(the parser assertion is real, and running the whole binary is a coarser instrument than a unit
test over `read`).

**Do not change what it asserts.** This is a rename.

## 4. Must not change

- **No new gate, no 22nd summary line.** `cargo xtask check` must still report **21**. The whole
  point of the chosen mechanism is that it adds no `xtask` machinery; adding a gate anyway would
  reverse the decision acceptance settled (RFC 065 §8 point 1).
- **No change to `loeres`' public surface** — no new re-export, no rename. S2 names what exists.
- **No change to the door's behaviour or its printed format.** This slice asserts the output; it
  does not adjust it. If the real output and the chapter disagree, that is a finding — report it,
  do not edit either side to match.
- **No `[config]` added to the chapter's example.** The documented run deliberately shows
  `step_scale` sourced from `suggested_step_scale` with no `[config]` present; that provenance line
  is part of what is asserted.
- **No tolerant comparison.** Byte equality is the predicate (RFC 065 §8 point 2). If it proves
  target-dependent, **report it** — loosening the comparison of a documented output quietly is a
  resemblance check, the thing this slice exists to avoid.

## 5. Proofs required

A green suite is not evidence here, because **the claim is already true** (§2). Earn it:

1. **Mutate the chapter's output fence on more than one line, separately.** Change a digit of the
   solution line, run the test, see it **fail**; restore. Then change the `step_scale` provenance
   line — the first line of the block, furthest from the last — see it **fail**; restore. **Two separate perturbations in
   different positions**, because RFC 063 A2.4 records a detector that fired correctly and still
   had the wrong scope — a single-line proof would pass a test that only asserts a prefix.
2. **Prove the fail-closed path.** Point the resolution at a path that does not exist, or remove a
   fence, and show the test **fails** rather than passing on zero input. Report the command and
   the failure text.
3. **Report S2's measured map** (§3) before the chapter text is written.
4. **`cargo xtask check`: real exit status, captured from `$?` and not read off a pipe, with the
   21 summary lines.** Then `cargo xtask release-gate --intended-tag 0.29.1`.
5. **State the test count before and after.** The suite was 15 test binaries at `0.29.0`; S1 adds
   one.

## 6. Two things a green suite cannot tell us

Report on both explicitly, because no gate in this repository covers them:

- **Whether the door chapter's existing assertions still pass with a §7 present.**
  `door_config_defaults_findings` reads §4 and `door_exit_status_findings` reads §5; neither should
  care about a new trailing section, but RFC 065 §4 deliberately adds **no** assertion about
  section numbering, so this is checked by running the gate and saying so.
- **Whether §7 reads as an exit rather than an instruction** to someone who does not write Rust.
  That is a judgement, not a measurement. Say what you concluded and why; the architect will
  review it as a P5 question, which is the limb the owner ranks by reach.

## 7. Optional, from the authorized scope — drop both if the owner meant only items 1 and 3

- **§4.2, item D's closure.** After `0.29.0` item A, `loeres-cli` exposes no supported library API,
  so ED-001's *"five public crates"* in `docs/specs/loeres-external-design-v1.md` should now be
  plainly correct. **Measure and record; edit only if the measurement says to.** The architect
  already retracted one wrong reading of that line, so the measurement belongs in your report
  rather than in a conclusion.
- **§4.4, the nit.** `docs/src/development.md:166` is 87 characters where its paragraph wraps at
  75–79 (review `158` §4).

## 8. What to report back

A review request at `.git-exclude/review-request/release-0.29.1-implementation/REVIEW_REQUEST.md`,
with: the commit, the two mutation proofs with their failure text, the fail-closed proof, S2's
measured map, the gate's real exit status and summary-line count, the test count before and after,
your conclusion on §6's two judgements, and **anything in this handoff you found to be wrong.**

The architect's specifications have carried a defect the implementer caught in each of the last two
cycles — the omitted version bump (`157` N1), the `deferred` phases that named no RFCs (`157` N2),
and a sweep scoped to one file when seven sites existed (`157` N3). **Measure what this document
asserts; do not transcribe it.**

## 9. For the cut, not for the implementer

Recorded here so it is not forgotten, because two gates pull in opposite directions across the
`accepted/` → `done/` boundary and only the finalization revision crosses it.

RFC 065 carries **Amendment 1**. While the RFC is in `rfcs/accepted/`, its Status line **must be
exactly** `Accepted (design frozen 2026-12-10)`: `doc_currency.rs:1208`'s `parse_design_freeze`
strips the closing parenthesis as a suffix and admits nothing after it, so naming the amendment
there fails `doc-currency`. But `check_done_rfc_amendments_are_named_by_status`
(`xtask/src/checks/check_rfcs.rs:187`) requires every `0.N Amendment` heading in a `done/` RFC to
be named by its Status line.

**So the finalization revision that moves RFC 065 to `rfcs/done/` must write a Status line naming
Amendment 1**, in the form RFC 064 carries, and must update the `rfcs/README.md` row to match.
Neither gate reports anything until the move, and then `check-rfcs` fails.
