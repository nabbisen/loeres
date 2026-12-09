# `0.29.0` — implementation handoff

**Status.** Dispatched 2026-12-09. Scope and rationale:
`rfcs/handoffs/release-0.29.0/scope-and-decision-points.md`. Three items, independent of one
another. **Item A is the only one that changes published API**, and it is why this release is a
minor.

**Do not take any claim in this file on trust.** Every figure below was measured on `87245d4`, and
each item names the command that re-measures it. If a figure does not reproduce, **stop and report**
rather than adjusting the code to fit it — a wrong figure here is the architect's defect, and two
previous handoffs carried one.

**No RFC is needed for item A.** Checked, not assumed: `rfcs/done/064-a-door-a-stranger-can-open.md`
is silent on a library target. Item B3 and item C **do** amend RFCs, and those amendments are part
of their own work.

---

## Item A — `loeres-cli`'s published surface becomes the surface we designed

**Why.** `crates/loeres-cli/src/lib.rs` exports `pub mod cli`, `pub mod read`, `pub mod solve`, so
`cargo add loeres-cli` offers a stranger `read::read`, `solve::solve` and `cli::command` as ordinary
public API, disclaimed only in a doc comment the caller never has to read.

**The measurement that sets the shape.** Everything outside the crate consumes **eleven constants,
and zero functions or types**:

| Constant | Declared in | Consumed by |
|---|---|---|
| `PROBLEM_KEYS` | `crates/loeres-cli/src/read.rs` | `xtask/src/checks/conformance/spec_keys.rs`, `xtask/src/checks/doc_currency.rs` |
| `DEFAULT_MAX_ITERATIONS`, `DEFAULT_TOLERANCE`, `DEFAULT_PROJECTION_MAX_SWEEPS`, `DEFAULT_PROJECTION_TOLERANCE` | `crates/loeres-cli/src/read.rs` | `xtask/src/checks/doc_currency.rs` |
| `EXIT_SOLVED`, `EXIT_NOT_CONVERGED`, `EXIT_FILE_NOT_FOUND`, `EXIT_SCOPE`, `EXIT_PRECISION`, `EXIT_OPERATIONAL` | `crates/loeres-cli/src/solve.rs` | `xtask/src/checks/doc_currency.rs` |

Re-measure with:

```sh
grep -rn "loeres_cli::" --include='*.rs' . | grep -v '^./target'
```

**Steps.**

1. In `crates/loeres-cli/src/lib.rs`, change `pub mod cli; pub mod read; pub mod solve;` to
   `mod cli; mod read; mod solve;`.
2. Add `pub mod contract;` to `crates/loeres-cli/src/lib.rs` and create
   `crates/loeres-cli/src/contract.rs`, re-exporting **exactly** those eleven constants and nothing
   else:
   `pub use crate::read::{DEFAULT_MAX_ITERATIONS, DEFAULT_PROJECTION_MAX_SWEEPS, DEFAULT_PROJECTION_TOLERANCE, DEFAULT_TOLERANCE, PROBLEM_KEYS};`
   and `pub use crate::solve::{EXIT_FILE_NOT_FOUND, EXIT_NOT_CONVERGED, EXIT_OPERATIONAL, EXIT_PRECISION, EXIT_SCOPE, EXIT_SOLVED};`
   Its module doc must state **why** the module is public: these are the door's own contract values —
   the `[problem]` grammar, the `[config]` defaults and the six exit statuses — and `xtask` asserts
   the book against them rather than against a resemblance (RFC 047 §3.1, RFC 064 I6 item 3).
   **This is now designed public surface, so it needs a reason stated in the file, not in this
   handoff.**
3. Move the body of `crates/loeres-cli/src/main.rs` into the library as **`pub fn run() -> ExitCode`**
   — the current `main`'s four statements become `run`'s. Move `print_settings`, `render_slice` and
   `render` with it, all private. Put them wherever reads best; a new private module is fine.
   **Name collision, measured:** `main.rs` already declares `fn run(path: &Path) -> i32`. Rename that
   one — `solve_file` is the suggestion, the choice is yours — and keep `run` for the public entry,
   because `run()` is the name a reader expects for "run the door".
4. `crates/loeres-cli/src/main.rs` becomes a shim: `fn main() -> ExitCode { loeres_cli::run() }`.
5. Re-point `xtask`'s three import sites from `loeres_cli::read::` / `loeres_cli::solve::` to
   `loeres_cli::contract::`, in `xtask/src/checks/doc_currency.rs` (two `use` blocks) and
   `xtask/src/checks/conformance/spec_keys.rs` (three sites, one of them inside a test asserting
   `PROBLEM_KEYS.len() == 9`).

**What must not change, and each is a way this item could go wrong.**

- **The binary stays `loeres`**, from crate `loeres-cli`. `crates/loeres-cli/Cargo.toml`'s
  `[[bin]] name = "loeres"` is untouched.
- **No subcommand and no flag.** `CHANGELOG.md`'s `0.28.0` entry promises *"There is no subcommand
  and no flag to learn — the usage is `loeres <FILE>`"*. Nothing here may add one. A
  `--dump-contract`-style flag was considered at scope time and **rejected for exactly this reason**.
- **No new Cargo feature.** The rejected alternative added one; a declared feature would be forced
  into `crates/loeres-cli/README.md`'s features table by `features_section_check` in
  `xtask/src/checks/published_metadata.rs`.
- **The gate keeps asserting real values.** After step 5 it still reads the constants the door
  actually carries. If any assertion ends up comparing against a literal copied into `xtask`,
  that is the failure this surface exists to prevent — stop and report.
- **The eleven are a ceiling as well as a floor.** `contract` must not re-export a twelfth item for
  convenience.

**Verification.**

1. `cargo xtask check` — exit 0, 21 summary lines.
2. `cargo xtask release-gate` — it runs the test suite; `cargo xtask check` does not.
3. **The stranger path, on a packaged artifact rather than the workspace:**
   `cargo publish --dry-run -p loeres-cli` must pass, then
   `cargo install --path crates/loeres-cli --root <a scratch dir>` and run the installed binary on
   the problem file in `docs/src/cli.md` §2. Its output must still equal that chapter's documented
   output **exactly** — 10 lines, `x = [0.500000, 0.000000]`, `iterations_executed = 17`,
   `status = 0 (solved)`. This is how `0.28.0`'s publication was verified and it is the check that
   proves the refactor did not change behaviour.
4. **Prove the surface actually shrank**, rather than asserting it: in a scratch crate outside this
   workspace that depends on `loeres-cli` by path, `use loeres_cli::read::read;` must now **fail to
   compile**, and `use loeres_cli::contract::EXIT_SOLVED;` must compile. A refactor that leaves the
   modules reachable passes every gate above and fails this item's entire purpose.

**CHANGELOG.** State the removal plainly, naming `cli`, `read` and `solve` and the eleven constants
that replace them. A reader must not have to infer a breaking change from the version number —
`docs/src/development.md:349-361` says the version does not signal breakage and points the reader at
the entry instead.

---

## Item B — an assertion must not read stronger than it checks

### B1 — the crates.io paragraph's version clause (F23)

`release_table_crates_io_paragraph` in `xtask/src/checks/doc_currency.rs` tests
`paragraph.contains("`<newest published>`")`. The paragraph is a running history that deliberately
names every recent release, so the clause is satisfied by **any** mention anywhere in it.

**Measured, during `0.28.0`'s F20 proof:** with the paragraph's lead sentence reverted to `0.27.0`,
this clause **still passed**; only the `RFCs` clause fired. The masking is not permanent — the
`RFCs` clause only differs when the RFC range moves, and `0.27.1` and `0.27.2` carry the same range.

**Step.** Replace containment with a predicate over the sentence that *states* the newest published
version — the same correction `is_published` already carries, where the value is read as the final
`"; "`-separated clause rather than as a substring, because `not published to crates.io` contains
`published to crates.io`.

**Required order of work — this one is not optional.** Write the failing case **first**: revert only
the lead sentence, confirm the new predicate **fires**, then restore and confirm it passes. A clean
result on this item is worth nothing unless the detector has been seen to fail. Record both runs.

### B2 — the vacuous bin-name assertion (review 155 N4)

Swap it for the `docs/src/cli.md` presence assertion on the root README source, in
`xtask/src/checks/doc_currency.rs`. The existing assertion cannot fire where it sits — **delete it
rather than keep it alongside**, per the project's standing rule that unused machinery is removed,
not retained.

### B3 — RFC 024's description of the apex field

`rfcs/done/024-post-release-documentation-steady-state.md` describes
`Last reconciled repository release` as *"the release this documentation was last reconciled
against"*, which reads as a claim that the document's **content** was checked. **No gate binds any
document's content to a release**, and the field is in fact moved mechanically for all seven
`APEX_DOCS` by every post-release commit. `0.28.0` made the divergence visible:
`docs/specs/loeres-external-design-v1.md` now reads *"Last reconciled: 0.28.0"* while its ED-001
still enumerates five crates — correctly, as it happens, but not because anyone checked.

**Step.** Reword so the field states what it asserts. **No new gate** — that was considered and is
the larger, un-authorized alternative.

**RFC 024 is in `rfcs/done/`**, so this is an in-place amendment under RFC 000's rule: add the
amendment and **name it in the Status line**, which
`check_done_rfc_amendments_are_named_by_status` in `xtask/src/checks/check_rfcs.rs` asserts and
which emits `AMENDMENT NOT IN STATUS` when it is missing.

---

## Item C — the phase-state literals get meanings, without a new literal

**The gap, measured.** `PHASE_STATES` in `xtask/src/checks/doc_currency.rs` is
`["deferred", "scheduled", "shipped"]` and RFC 053 defines none of them. `phase_rfc_findings` in the
same file **skips every phase whose state is not `shipped`**, so `scheduled` and `deferred` are
unconstrained and mean nothing to the gate.

**The cost already paid.** Phase III of `rfcs/destination-sequence.md` carried three compensating
paragraphs because no literal was simply true of a part-landed phase. Two went stale when the state
moved, one asserting *"the newest published version is `0.27.0`"*, which publication falsified. No
gate reads prose; it was caught by re-reading. That is F21 in
`rfcs/handoffs/release-0.28.0/cut-plan.md` §6.1.

**Steps.**

1. Amend RFC 053 to define the three literals against each phase's **own RFC list**, which is
   already machine-readable from `rfcs/done/`:
   - `deferred` — not authorized as the next step. **No constraint on its RFCs.**
   - `scheduled` — authorized as the next step, and **at least one named RFC is not yet in
     `rfcs/done/`**.
   - `shipped` — **every named RFC resolves in `rfcs/done/`** (what the gate already asserts).
   A part-landed phase is `scheduled` with some RFCs resolved, and that fact is **read off the RFC
   list** instead of written in prose. If RFC 053 is in `rfcs/done/`, the Status-line amendment rule
   in item B3 applies here too.
2. Extend `phase_rfc_findings` with the `scheduled` branch.

**The trap, named because it will fire.** Phases IV, V and VI are `deferred` **and name RFCs**.
`deferred` must stay unconstrained or the gate fails the moment this lands. **Prove the new branch
fires before making it pass**: construct a `scheduled` phase whose every RFC is already in
`rfcs/done/`, see the finding, then check the real tree is clean.

---

## Not in scope, and not oversights

- **E, the §6 plan-structure item** — executed *by* `0.29.0`'s cut plan, whose §6 will be derived
  from the assertions whose state changes on publication rather than copied from `0.28.0`'s §6. The
  architect writes that plan; it is not dev-team work.
- **D, the external design's crate inventory** — downstream of item A. After A, `loeres-cli` offers
  no supported library API, so ED-001's *"five public crates"* stays correct. **Do not edit it.**
- **`1.0` in any form** — reserved to the project owner by REL-008 and AC-017.

## Owed back to the architect

A review request per the usual route, naming for each item the measurement that licenses it, and in
particular: B1's **two** recorded runs (failing, then passing), C's **fired** `scheduled` finding,
and item A's **compile-failure** evidence that `loeres_cli::read` is no longer reachable. For item A
also state the eleven re-export list as implemented, so it can be diffed against the table above.
