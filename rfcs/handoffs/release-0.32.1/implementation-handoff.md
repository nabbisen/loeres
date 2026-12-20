# Implementation handoff — `0.32.1`, the repair cycle

**Architect, 2026-12-20.** Authorized by the owner on 2026-12-20: the repair cycle, no feature, so
**`0.32.1`** (`rfcs/handoffs/post-0.32.0-scope/scope-and-decision-points.md` §10 and §12 decision 1).

**Scope: four items — E2's gate, E3, E4, E5.** Two scope items are deliberately **not** here. **E1**
(the release page's false digest) waits on §12 decision 2, which is the owner's and is open. **E6**
(C9, C10) waits on §12 decision 4. **Do not start either.**

**Every figure below was measured on `dad3c09`, not recalled.** Where a line number is given it was
read at that revision; re-read it before editing, because this cycle has already produced one stale
citation (E4 is that defect).

## 0. What is already done, so nobody redoes it

**E2's visible half is closed.** `0.32.0`'s published release page was corrected on 2026-12-20 with
`gh release edit 0.32.0 --notes-file …`: its heading now reads `## [0.32.0] — 2026-12-20 — …` and
`unreleased` occurs **0** times. The tag, the title, the draft state, the asset list and the body's
every other byte are unchanged — verified against the live page. **Nothing in this handoff touches
the published page.** What remains is the gate, S1.

## S1 — `release-gate` must refuse a release whose CHANGELOG heading says `unreleased`

**The defect.** `0.32.0` was tagged while `CHANGELOG.md`'s heading read
`## [0.32.0] — unreleased — …`, and the release page renders from the tagged tree, so it published
that word. **Measured: 1 of 64 tags.** Only `0.32.0`. The gate had the heading line in hand and
returned **real exit 0**.

**Where.** `require_single_changelog_heading` at `xtask/src/checks/release_gate.rs:328`, called from
`release_preflight` at `:268`. The function already locates the one `## [{version}]` line.

**The one design constraint, and it is the whole of the difficulty.** During a cycle the heading
*correctly* says `unreleased` — that is what an unreleased version's entry should say. So the check
must fire **only when the run is about a real tag**, never on a developer slice. Key it on the
`CandidateRef` the gate already computes (`:498`):

| `CandidateRef` | when | must the check fire? |
|---|---|---|
| `LocalDryRun` | every developer run of `release-gate` with no arguments | **no** |
| `IntendedTag(_)` | the architect's pre-cut `--intended-tag X` | **yes** — this is where `0.32.0` escaped |
| `Tag(_)` | CI on an actual tag push | **yes** |

`reference` is resolved at `release_preflight:269-272`, so the assertion goes **after** that, not
inside `require_single_changelog_heading`, whose current call site runs before the mode is known.
**A check placed in the existing function would fail every slice in the cycle.** That is the
failure mode to avoid, and it is the reason this item is not a one-liner.

**Proof obligation, both directions, on a real tag-shaped run.**
1. With `CHANGELOG.md`'s `0.32.1` heading reading `unreleased`, `cargo xtask release-gate
   --intended-tag 0.32.1` **must fail**, real exit non-zero, with a finding naming the heading.
2. With the heading dated, the same command returns **real exit 0**.
3. `cargo xtask release-gate` with **no arguments** returns **real exit 0 in both states** — this
   is the slice path and the regression this item could introduce.
4. `cargo xtask check` real exit **0**, 21 gate lines, 2 near-miss, 0 `DEFERRAL`.

**State the real exit status, never a printed line** — and show that the check fires before
claiming it passes.

## S2 — the closed-pipe tests accept the outcome that means nothing was tested

**The defect.** `crates/loeres-cli/tests/exit_statuses.rs:1506` and `:1528` both assert membership
in `{0, 5}`. **`0` is `EXIT_SOLVED`: the outcome in which the pipe never broke.** Both arms pass
when they have tested nothing, and cannot tell a door that survives a closed pipe from one that was
never asked to. The arms say so themselves and name the seam they are waiting on.

**The seam is open and was measured.** `print_solved<W: Write>` at `crates/loeres-cli/src/lib.rs:311`
and `print_settings<W: Write>` at `:361` both take `out: &mut W`; `solve_file` passes
`&mut io::stdout().lock()` at `:97`. The mapping under test is `lib.rs:52`:
`solve_file(...).unwrap_or(solve::EXIT_OPERATIONAL)` — **any** `io::Error` out of `solve_file`
becomes `5`.

**The constraint that decides the shape.** `print_solved` is **private**, and
`tests/exit_statuses.rs` is an integration test, which reaches only `pub` items. There are exactly
**2** `pub` items in `lib.rs` and this cycle must not add a third: a `pub` seam opened for a test is
permanent public surface on a published crate, which is P1 inverted.

**So the deterministic assertion goes in a `#[cfg(test)]` module inside
`crates/loeres-cli/src/lib.rs`**, where private items are reachable and no surface is added. Give it
a writer whose `write` returns `Err(io::ErrorKind::BrokenPipe)` and assert `print_solved`
**propagates that error rather than panicking** — the panic is what C11 was, and propagation is a
total function with no race in it.

**Then answer, with a measurement, whether either integration arm still earns its place.** This is a
P1 question and the architect is not pre-deciding it. The mid-write arm at `:1528` does break a real
pipe (measured 54 of 60 at review 189 §4) and exercises the true process path; the before-any-write
arm at `:1506` relies on an ordering review 191 B3 measured as a race — **1 failure in 3
full-workspace runs**. Report what each arm actually exercises once the unit test exists, and
recommend keeping or removing each. **Removal is a legitimate answer and needs no apology; so is
keeping one, if you can say what it covers that the unit test does not.**

## S3 — `D6`'s row cites a file that does not define its subject

**Measured.** The row reads *"`DOOR_EXIT_TRAITS` is hand-maintained
(`xtask/src/checks/doc_currency.rs:1110-1122`)"*. The constant is defined at
**`crates/loeres-cli/src/contract.rs:33`** with **four** members (`QuadraticObjective`, `BoxBounds`,
`LinearInequalities`, `QuadraticProgram`). `doc_currency.rs` only *imports* it, at line **16**, and
the cited range now holds `check_fenced_block_claim`, unrelated code.

**The closure check cannot observe its subject.**
`grep -c 'DOOR_EXIT_TRAITS' xtask/src/checks/doc_currency.rs` returns **5** — references in the
*consumer*. Delete the definition and it still returns 5 and the row still reads *unchanged*. This
is the class D9 and D10 were corrected for twice, on rule 3: *the command whose result decides*.

**The fix is to the register row, not to any code.** Correct the citation, and replace the check
with one that reads the definition. Two candidates, both run on `dad3c09`:

| candidate | returns |
|---|---|
| `grep -c 'pub const DOOR_EXIT_TRAITS' crates/loeres-cli/src/contract.rs` | **1** |
| `grep -A 5 'pub const DOOR_EXIT_TRAITS' crates/loeres-cli/src/contract.rs \| grep -c '^    "'` | **4** |

**The second is the better check and the architect recommends it**: the row's subject is a
hand-maintained *list*, so the member count is what a change would move, and `D5`'s own check
already compares against *"`DOOR_EXIT_TRAITS`' member count"* — today that cross-reference is a
number no row measures. Pick one, justify the pick, and **escape the pipe as `\|`** as every other
cell does.

**Do not touch D5's value.** It is `4` and it matched this cycle.

## S4 — the identity gate does not print the identity

**Measured.** `published-identity --against-registry` prints, at
`xtask/src/checks/published_identity.rs:669`:

> `  {name}: registry cksum matches recorded package digest, yanked=false`

A `grep -oE '0\.3[0-9]\.[0-9]+'` over the whole 56 KB job log of run `50554711568` — the first
firing in which the newest published version was `0.32.0` — returns **nothing**, while all six match
lines are present. A reader of that log cannot tell which release's digests were compared.

**The asymmetry is the argument.** Every failure branch in that same loop names the version
(`:643`, `:658`, `:662-663`). Only the success branch omits it, and `version` is already in scope.
**One interpolation.**

**Proof obligation.** Run `cargo xtask published-identity --against-registry` and show the six lines
naming `0.32.0`, with the command's **real exit status**.

## What must not change

- **No new `pub` item in `crates/loeres-cli`.** The count is **2** and `check-public-api` holds it.
- **No change to the door's printed output, its exit statuses, or any published crate's API.** This
  cycle is a patch and §10 says so on that basis; a surface change falsifies the version.
- **No change to `CHANGELOG.md`'s `0.32.0` entry**, which is published history.
- **RFC 047 property F** — nothing new reaches `loeres`, `loeres-backend-static` or `loeres-device`.
- **Do not create a tag and do not publish.** Both are the architect's and the owner's
  (`docs/src/development.md:238-242` and `:574`).

## Before you request review

`cargo xtask check` real exit **0**, and `cargo test --workspace --all-features` — **the workspace
figure is 18 result lines and was 1043 at `0.32.0`'s cut, not the 519 that `-p xtask` alone
reports.** Review 191 B1 was a substitution at exactly that level and it hid a real failure; review
194 §5 was the same substitution one level down. **Report the number you ran and the command that
produced it.**

**Each of S1-S4 is independently reviewable. S1 and S3 are the two whose checks must be proved to
fire before their passes mean anything.**
