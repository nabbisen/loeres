# RFC 065 - What The Door Prints, And Where It Leads

**Status.** Implemented (v0.29.1). Amendment 1 was made while Accepted, under RFC 000's in-place-amendment rule.

**Author tier.** `architect`.

**Governing scoping.** RFC 047 property **B** — *"Every claim a user can read is asserted by a gate
— the install command, the version pin, the usage snippet, the printed output, the supported
scope"* — whose **fifth item has no assertion**, and property **E**, whose map is gated but
invisible to the user it exists for. Scoped in
`rfcs/handoffs/release-0.29.1/scope-and-decision-points.md` and tested limb by limb against the
owner's philosophy in `rfcs/handoffs/release-0.29.1/philosophy-test.md`, which **changed three of
that document's five recommendations**. The owner authorized both slices on 2026-12-10.

Target `0.29.1`: every change is a test, documentation, or `xtask`-free, so nothing a caller can
call moves and the placeholder on `main` is right (`docs/src/development.md:377-381`).

**The owner accepted this RFC on 2026-12-10.** It was drafted in `rfcs/proposed/` with §7's seven
measurements **already taken**, so the design is frozen with its facts measured rather than frozen
first and amended afterwards — the practice RFC 064 followed and RFC 058 did not. Two of those
measurements changed this RFC's own specification before acceptance (M4 and M7), and one corrected
the scope document that produced it (M4).

## 0.1 Amendment 1 — §2's single-source claim was false, and the search is why

**Made 2026-12-10, while Accepted, under RFC 000's in-place-amendment rule.** The conclusion of §2
stands; one of its two supporting sentences does not.

**This amendment is not named in the Status line, and must be when this RFC moves to `rfcs/done/`.**
`doc_currency.rs:1208`'s `parse_design_freeze` requires an Accepted RFC's status to be exactly
`Accepted (design frozen YYYY-MM-DD)` — `strip_suffix(')')` admits nothing after the parenthesis —
so naming the amendment here fails `doc-currency` with `RFC ACCEPTED: … lacks complete matching
YYYY-MM-DD design-freeze metadata`, which is how this constraint was found. But
`check_done_rfc_amendments_are_named_by_status` in `xtask/src/checks/check_rfcs.rs:187` requires
every `0.N Amendment` heading in a `done/` RFC to be named by its Status line. **So the
finalization revision must write a Status line naming Amendment 1**, in the form RFC 064 carries,
or `check-rfcs` fails at the move. Recorded here because the two gates pull in opposite directions
across the folder boundary, and nothing else would remind the cut of it.

§2 asserted that the chapter's problem file *"exists nowhere else in the repository"*. **It does.**
`crates/loeres-cli/src/read/tests.rs:6` is a test named `the_rfc_064_example_reads` which embeds
the chapter's `[problem]` table as a string literal.

**The search was narrower than the claim it supported.** It ran with
`--include=*.toml --include=*.md`, so it never looked at Rust sources — while the claim it was
offered as evidence for was about the whole repository. This is the same defect as M5's false
negative one measurement earlier in the same RFC: there, a single-line grep missed a re-export
spanning two lines. **Both were caught; neither was caught by the search that produced them.**

**What this does not change.** The design holds: reading the chapter and running the real binary is
still one source for the *assertion*, and S1 is still the right mechanism. The P4 argument is
narrowed from "no copy exists" to "S1 introduces no new copy, and makes one existing copy
redundant for the purpose its name claims".

**What it adds — a drift surface this RFC would otherwise have left in place.** A test named for
RFC 064's example **does not read RFC 064's example**: if the chapter's example changes, that test
goes on passing against the old copy, and its name says otherwise. That is RFC 062's subject — a
name claiming more than its body checks — found inside the crate this RFC is about.

**Specified as S3**, small and proportionate:

- **Rename it to describe what it does** — it is a parser test over a general-form problem, not an
  assertion about the chapter. S1 now covers "the chapter's example works" end to end, through the
  real binary, so the unit test's job is genuinely narrower than its current name.
- **Sharing the extraction helper with it is rejected.** `read/tests.rs` is a `#[cfg(test)]` module
  *inside* the crate and cannot import from `tests/`, so sharing would mean either a second copy of
  the helper or putting it in the crate's `src/`, adding non-test surface to a published crate for
  a test's convenience. That is the shape of the option §2 already rejected twice.
- **Deleting it is rejected**: the parser assertion is real and S1 does not replace it — S1 runs the
  whole binary, which is a coarser instrument than a unit test over `read`.

## 1. What is wrong

Property B enumerates five claims. Four are asserted: the install command by
`door_install_findings` (`xtask/src/checks/doc_currency.rs:773`), the version pin by
`check_readme_requirements` and `release_table_crates_io_paragraph`, the usage snippet by
`door_config_defaults_findings` (`:841`) and `door_grammar_findings`
(`xtask/src/checks/conformance/spec_keys.rs:241`), the supported scope by
`door_exit_status_findings` (`:862`) and `xtask/src/checks/refusal_vocabulary.rs`.

**The printed output is asserted by nothing.** `docs/src/cli.md:61-72` is a ten-line fence showing
exactly what the door prints. `0.500000`, which only that block prints, appears in **no** `.rs` or
`.toml` file in the repository outside `target/`; nothing in `xtask/` reads `step_scale = ` or
`max_constraint_violation` from the chapter.

**It is asserted by a person instead.** The architect ran that comparison by hand four times on
2026-12-09 — `0.28.0`'s published install, `0.29.0`'s local install, `0.29.0`'s published install,
and a registry probe. A claim held by someone's memory is the weakest form of the vacuous
assertion RFC 062 exists to prevent, one level up: not a gate claiming more than it checks, but a
claim with no gate at all, kept true by diligence.

**And it is the claim a stranger reads most literally.** A user runs the door and compares what
they see to the book. If a `[config]` default, a format string, or the iteration count moves, the
book lies and nothing in this repository notices.

## 2. S1 — assert the printed output against the real binary

A test in `crates/loeres-cli/tests/`, beside `exit_statuses.rs`:

1. read `docs/src/cli.md`;
2. extract the `toml` fence of §2 and the `text` fence of §3;
3. write the input to a scratch file and run `env!("CARGO_BIN_EXE_loeres")` on it;
4. assert stdout equals the `text` fence, **in full**, and that the exit status is `0`.

**The chapter is the fixture.** Input and expectation come from **one source**, so neither can
drift from the other or from the binary, and there is no second implementation of the door's
formatting anywhere.

~~Measured: the chapter's problem file exists nowhere else in the repository — searching
`quadratic = [3.0, 1.0, 1.0, 2.0]` finds only `docs/src/cli.md` and
`rfcs/done/064-a-door-a-stranger-can-open.md`.~~ **False. Corrected by Amendment 1** — the search
behind it was narrower than the claim, and a parallel copy of the example exists in
`crates/loeres-cli/src/read/tests.rs`.

**It is a test, not a gate, and that is the design.** The first scoping asked where to place a new
`xtask` gate and was wrong on the mechanism:

- **A new `xtask` gate is rejected.** It adds machinery — a check module, a summary line, a
  twenty-second gate — to assert behaviour the door's own crate can assert with the mechanism it
  already uses. `exit_statuses.rs:30` already runs the real binary.
- **Recomputing the solve in `xtask` and formatting it there is rejected.** A second
  implementation of the door's formatting is a resemblance check — RFC 047 §3.1's *"two TOML
  formats that look alike and differ subtly"*, the confusion property D forbids — and the reason
  `loeres_cli::contract` exists.
- **Exposing the door's formatting through `contract` is rejected.** It widens the published
  surface `0.29.0` item A deliberately narrowed, for a test's convenience.

A test is asserted by **every `cargo test`, every CI run, and `release-gate`**
(`xtask/src/checks/release_gate.rs:93` runs `cargo +stable test --workspace --all-features`),
rather than only at a cut. It is therefore strictly more robust than the gate placement the first
scoping recommended, and costs ~nothing, because that command already builds bin targets.
`xtask/src/checks/basic.rs:7` runs only `cargo check --workspace`, which performs no codegen —
which is what would have made a `check` placement genuinely expensive, and is why the cost had to
be measured rather than assumed.

**Nothing announces it.** That is already this project's pattern for assertions of this class:
`xtask/src/checks/refusal_vocabulary.rs:5` — *"**Not a gate, and not a reported command.**
`#[cfg(test)]`-only"* — is how property **D** is asserted today.

**It must fail closed.** The test resolves the chapter from `env!("CARGO_MANIFEST_DIR")` joined
with `../../docs/src/cli.md`, because `exit_statuses.rs` embeds its problems as literals and never
reads a repository file, so no precedent for the path exists in that crate. **If the chapter, the
`toml` fence or the `text` fence cannot be found, the test must fail, not pass.** This is the
failure mode this project has already hit: RFC 063's implementer's first real-tree test passed
root `"."` while `cargo test`'s working directory is the package's, so it walked zero files and
reported success. A fence-locating test that silently matches nothing is the same defect wearing
this RFC's name.

## 3. S2 — the exit onward, so property E's map is visible

`docs/src/cli.md` is 130 lines and ends with §6, *"What this door does not do"*, which lists
limitations and **no path onward**. Meanwhile `docs/src/getting-started.md:11-14` already points
*into* the door for a reader who does not want to write Rust. **The book points in and never out.**

RFC 047 §3.1 says the door's keys *"map onto `BoxBounds` and `LinearInequalities` directly"*, and
`door_grammar_findings` gates the grammar that makes it so. **So the map is real, asserted, and
invisible to the person it is for** — which is property E satisfied in the tree and unsatisfied for
the user.

Add a short **§7** naming where the same problem is expressed in Rust.

**Two constraints, and the first is the reason this slice is small.**

- **Placement is an exit, not an instruction.** The chapter's audience is explicitly someone with
  *"no wish to write Rust at all"*. A trait pointer inside the door's instructions would **add**
  confusion to the readers it serves. It belongs at the end, after the limitations, as "if you
  outgrow this door, here is where to go" — a P5 improvement only if placed as one.
- **The map is measured, not transcribed.** RFC 047 names two traits because it was describing the
  constraint structure; the door's objective keys map onto something else. The implementer
  **measures the mapping from `loeres_cli::contract::PROBLEM_KEYS` to the traits** and names what
  they find. If the result is not two traits, that is the answer — **report it rather than making
  it fit this section.** The architect's scope document has already been wrong three times this
  cycle about what a hit list contains.

**The assertion is the compiler.** The test from S1 adds `use loeres::{BoxBounds,
LinearInequalities, /* whatever S2 measures */};`, so renaming or removing a named trait **fails to
compile**. `crates/loeres-cli/Cargo.toml:24` already depends on `loeres`, and the traits are
re-exported at the crate root (`crates/loeres/src/lib.rs:40-43`), so `loeres::BoxBounds` is the
user-facing path and the one the chapter must print.

**`public_api.rs` cannot do this job**, and the scope document said it could. Measured: it is a
token scan (`xtask/src/checks/public_api.rs:208` matches `pub trait `), and RFC 062 §6 recorded
that no gate records a published crate's public API — ~339 `pub` items across five published
crates are unasserted. A compile-time reference is exact where that scan is not.

## 4. Non-goals

- **A machine-readable output format.** RFC 064 §6 deferred it, and its reasoning is this RFC's
  schedule: *"A second format doubles the text property B requires a gate to assert."* Gating the
  one format that exists comes first; this RFC does not design the second.
- **Asserting the other chapters' printed output.** Only the door's is in property B's
  enumeration, and only the door has a binary a test can run.
- **Property C / Phase IV.** `rfcs/destination-sequence.md:106-107` calls Phases IV and V *"the
  expensive half and the half with standing obligations"*. Out of this release by the owner's
  decision 3; this RFC does not depend on it.
- **Re-exporting or renaming anything in `loeres`.** S2 names what exists.
- **A gate over `docs/src/cli.md`'s section structure.** S2 adds a §7; the implementer must verify
  the existing door checks still pass, but this RFC adds no assertion about section numbering.

## 5. Proofs required of the implementation

- **S1 must be proved by mutation, on more than one line.** The claim is **true today**: §7's M2
  ran the real binary on the chapter's own input and got byte-identical output. **So a green test
  proves nothing by itself.** Perturb a documented line — a digit of `x`, then separately the
  `step_scale` provenance text — see the test fail each time, restore, see it pass. Four entries in
  the architect's error record are detectors trusted before they were made to fire, and RFC 063
  A2.4 records a detector that fired correctly and still had the wrong scope: **a one-line
  perturbation would pass a test asserting only a prefix.**
- **The fail-closed path must be proved too.** Point the test at a missing path and show it
  **fails**. A test that cannot find the chapter and reports success is the defect in §2.
- **S2's map must be reported as measured**, with the key-to-trait correspondence stated, before
  the text is written. If it differs from `BoxBounds` and `LinearInequalities`, say so.
- **The door checks must still pass.** `cargo xtask check` with its 21 summary lines, and the
  chapter's existing `door_*` assertions, after §7 is added.
- **S3 (Amendment 1) needs no proof beyond the suite**: it is a rename. State the test's name
  before and after, and confirm the test count did not fall.

## 6. Where this RFC may be wrong

- **The chapter-as-fixture design couples a test to prose formatting.** Re-wrapping a paragraph in
  §3 or changing the fence's language tag would break the test. That is mostly the point — the
  coupling is the assertion — but a brittle fence parser would make routine editing painful. The
  implementer should parse by fence delimiters and section, not by line number, and say so if that
  proves unreliable.
- **Byte equality may be too strict in CI.** M2 was measured on one machine with a debug build.
  If the printed floats differ across targets or optimization levels, byte equality is the wrong
  predicate and the RFC is wrong, not the test. **Report it rather than loosening the comparison
  quietly**, because a tolerant comparison of a documented output is a resemblance check.
- **S2 may be the wrong size.** If the measured map needs real explanation rather than a pointer,
  §7 becomes a tutorial, which is not what a patch release should carry. Stop and report.

## 7. Measurements taken before the freeze

- **M1.** The output fence is `docs/src/cli.md:61-72`, content on lines 62-71 — **ten lines**. The
  input fence is `:21-29`, content `:22-28`.
- **M2.** **The real binary's output is byte-identical to the chapter's.** Extracting the input
  fence, building `loeres-cli`, running `target/debug/loeres` on it and `diff`ing against lines
  62-71: no differences, **10 of 10 lines**, exit status `0`, on 2026-12-10. The mechanism in §2
  therefore works end to end, and the claim it asserts is true today.
- **M2.1.** The documented optimum was checked independently rather than trusted: for
  `Q = [[3,1],[1,2]]`, `c = [-1.5, 0]` on `[0,1]²`, holding `x₂` at its lower bound gives
  `3x₁ = 1.5`, so `x₁ = 0.5`, and `∂f/∂x₂ = x₁ + 2x₂ + c₂ = 0.5 > 0` confirms `x₂ = 0` is optimal.
  `x = [0.500000, 0.000000]` is exact, and the inactive constraint's `0e0` violation is right.
- **M3.** `crates/loeres-cli/tests/exit_statuses.rs:30` runs `env!("CARGO_BIN_EXE_loeres")`;
  `write_problem` writes scratch files to `std::env::temp_dir()`. It reads **no** repository file,
  so S1's path resolution has no precedent in that crate and is specified in §2 instead.
- **M4.** `xtask/src/checks/public_api.rs:208` is a token scan and **cannot** assert that a named
  trait exists; RFC 062 §6 recorded ~339 unasserted `pub` items. The scope document's claim that it
  *"already tracks"* the traits was wrong, which is why S2's assertion is the compiler.
- **M5.** Both traits are re-exported at the crate root, `crates/loeres/src/lib.rs:40-43`, so
  `loeres::BoxBounds` is the user-facing path. **Recorded with its method**: a single-line
  `grep "pub use .*BoxBounds"` returns **nothing**, because the names sit on line 41 while
  `pub use problem::{` is on line 40. The false negative was caught by reading the lines. Had it
  not been, this RFC would have specified a wrong path **into user-facing documentation**.
- **M6.** `docs/src/cli.md` is **130 lines**; §6 runs to the end of the file, so S2's section is a
  new §7 rather than an insertion.
- **M7.** The root re-export list also carries `QuadraticObjective`, `QuadraticProgram`,
  `CurvatureBounds` and `ProgramShape`, so the door's objective keys plausibly map onto a trait RFC
  047 §3.1 does not name. **This is why S2 measures the map rather than transcribing it.**

## 8. Decision points, settled by acceptance

1. **The mechanism is a test in the door's own crate, not an `xtask` gate** (§2). Accepting this
   RFC accepts that property B's fifth item is asserted without a twenty-second gate and without a
   summary line, and that nothing in `cargo xtask check`'s output will announce it.
2. **Byte equality is the predicate** (§2), with §6's reservation: if it proves target-dependent,
   the implementer reports rather than loosens.
3. **S2's text names what the implementer measures**, not what §3 guesses (§3, M7).
4. **`0.29.1`, not `0.30.0`** — no callable surface moves. If S2's measurement somehow requires a
   re-export, the release becomes a minor and the four gated bump sites in
   `docs/src/development.md:383-397` apply before the cut.
