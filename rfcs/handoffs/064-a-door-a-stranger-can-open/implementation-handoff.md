# Implementation handoff — RFC 064, a door a stranger can open

**From.** architect.
**Date.** 2026-12-07.
**Authorization.** The owner accepted `rfcs/accepted/064-a-door-a-stranger-can-open.md` on
2026-12-07. Implementation is authorized from `accepted/` under RFC 000's five-folder variant.
**Target.** `main`, landing as **`0.28.0`** — a minor, because this adds functionality a caller can
call. **The version bump is part of this slice**, not of a post-release commit: `main` carries
`0.27.3` as a placeholder and `docs/src/development.md` lines 369-382 put the bump on the first
slice that earns it.
**Read first.** RFC 064 in full, including `## 0.1 Amendment 1`, which was written after the RFC
was accepted and changes §3.1.

## 0. What this slice is, in one paragraph

A new published crate `loeres-cli` installs a binary named `loeres` that reads a TOML problem file,
solves it, prints the answer and every setting used, and exits with one of six statuses. RFC 064
settles the design; this document carries the order, the anchors, and what each item must prove.
**If you believe any item contradicts RFC 064, stop and say so rather than reconciling it** — the
RFC is frozen and an amendment is cheaper than a divergence.

## 1. Pre-measured facts

Measured at `e750cde` on 2026-12-07. **Check any you rely on; do not trust this table at execution
time.** Three of RFC 064's own §9 measurements changed its design, and one more defect surfaced
while this document was being written, which is recorded as the RFC's Amendment 1.

**The solve entry point.** `crates/loeres-cluster/src/solve/constrained.rs:627`:

```text
pub fn solve_constrained_projected_first_order_dyn<P, S>(
    problem: &P, step_scale: S, x: &mut DenseVector<S>,
    workspace: &mut ClusterConstrainedWorkspace<S>,
    config: &ConstrainedProjectedConfig<S>, ctx: &ClusterExecutionContext,
) -> Result<ConstrainedSolveRecord<S>, SolverError>
where P: QuadraticProgram<S>, S: FiniteScalar + MetricScalar + DivisibleScalar
```

Re-exported from `crates/loeres-cluster/src/lib.rs:63`. `step_scale` is a **parameter**, which is
the mechanical form of `suggested_step_scale`'s *"nothing calls this on the caller's behalf"*. `x`
is in/out and is the initial point.

- `ConstrainedProjectedConfig<S>` — `crates/loeres-cluster/src/solve/constrained.rs:80`. Four
  fields: `max_iterations: u32`, `tolerance: S`, `projection_max_sweeps: u32`,
  `projection_tolerance: S`. **`#[derive(Clone, Copy, Debug)]` and no `Default`** — the door's
  defaults are the door's own, per RFC 064 A1.3.
- `ConstrainedSolveRecord<S>` — same file, `:211`. `report: SolveReport`,
  `projection_cap_hits: u32`, `max_constraint_violation: S`, `infeasibility_evidence: bool`,
  `checked_scope: ValidationScope`, `finite: ProjectedFirstOrderFiniteEvidence`.
- `SolveReport` — `crates/loeres/src/solver.rs:114`. Its fields are **private**; use the accessors.
- `suggested_step_scale` — `crates/loeres/src/problem.rs:310`. Returns
  `SolverError::NumericalDomain` for an all-zero `Q`, **by design**.
- `SolverError` — `crates/loeres/src/error.rs:16`, `#[non_exhaustive]`, **13** variants.
  `error_code_to_str` at `:100`, `refusal_vocabulary_case` at `:135`, both `pub use`d at
  `crates/loeres/src/lib.rs:37`.
- Workspace members — `Cargo.toml:3-10`, currently six entries. `rust-version = "1.85"` at `:37`.
- `clap` minimal — `default-features = false`, features `std, help, usage, error-context`: **4**
  crates (`clap`, `clap_builder`, `clap_lex`, `anstyle`), all `MIT OR Apache-2.0`, both in
  `deny.toml`'s allow-list at `:34-42`. **No `deny.toml` change is needed.**
- **MSRV margin is zero.** `clap_builder` and `clap_lex` both declare `rust-version = "1.85"`,
  exactly the workspace's. A future patch raising either to 1.86 breaks the `msrv` workflow. §2 I2
  says what to do about it.
- `PUBLISHED_CRATES` — `xtask/src/checks/published_metadata.rs:111`, a hardcoded 5-element list,
  with a `.len()` assertion at `:168`.
- `zero-bleed`'s `FORBIDDEN` — `xtask/src/checks/zero_bleed.rs:10-27`, pairwise edges over exactly
  those 5 crates.
- RFC 058 S4's grammar binding lives in `xtask/src/checks/conformance.rs` —
  `fixture_contract_of` at `:299`, `FixtureContract` at `:296`.
- Device baseline — `device-size-reference` `.text+.rodata` = **10 728 bytes** against a pinned
  10 736, delta 0.1%, bound 10%.
- `xtask/src/checks/refusal_vocabulary.rs` is **`#![cfg(test)]` and not a gate**; it says so at
  line 5. Do not add a gate-path assertion there.
- The corpus — **65** fixtures: 5 `baseline`, 10 `cache`, 53 `constrained`. Its `[problem]` tables
  use exactly the nine keys RFC 064 §3.1 names and no others.
- The book — `docs/src/SUMMARY.md`, with a `# Users & Integrators` section.

## 2. Items, in this order

### I1 — `refusal_class` in `loeres`, first because everything else depends on it

`pub const fn refusal_class(err: SolverError) -> RefusalClass`, with
`RefusalClass = Scope | Precision | Operational`, exported beside `refusal_vocabulary_case`.

**Exhaustive, no wildcard arm.** That is the whole point: `SolverError` is `#[non_exhaustive]`, so
this cannot live in `loeres-cli` — RFC 058 A5.1 recorded an implementer discovering that with
`E0004`. The assignment of all 13 variants is RFC 064 §3.3's table; copy it from there rather than
deriving it from `refusal_vocabulary_case`'s strings, and read §3.3's paragraph on why those
strings cannot be the input.

**Prove the two cannot drift.** A test **inside `crates/loeres`** asserting `refusal_class` and
`refusal_vocabulary_case` agree variant by variant. Both are exhaustive there, which is what makes
the test total rather than a list someone must remember to extend.

No `alloc`, no `std`, no panic. §4 states what must be re-measured because of this item.

### I2 — the crate, and nothing in it yet

`crates/loeres-cli`, added to `Cargo.toml`'s `members`. `[[bin]] name = "loeres"` — the crate and
the command differ deliberately (RFC 064 §3.4 and D-b), and that is documented exactly once, in the
install snippet.

`clap` goes in `[workspace.dependencies]` with the four features measured above, and
`loeres-cli` writes `clap = { workspace = true }`.

**On the zero MSRV margin:** pin `clap` in `[workspace.dependencies]` no looser than the minor —
`version = "4.6"` — and state in a comment beside it that `clap_builder` and `clap_lex` declare
`rust-version = "1.85"`, equal to this workspace's, so a dependency bump can break the `msrv`
workflow and the lockfile is what holds it. Do **not** pin an exact patch: that trades a gate we
have for a maintenance burden we would have to remember.

Land this item building and empty. `cargo xtask check` must be green with a crate that does
nothing, so that any later failure belongs to a later item.

### I3 — the reader

RFC 064 §3.1 is the specification. The parts that are easy to get wrong:

1. **`n` and `m` are derived, never declared.** `n` is `lower.len()`, which must equal
   `upper.len()`; `m` is `constraint_rhs.len()`, and `constraint_matrix.len()` must be `m·n`. There
   is no `dimension` key and no `constraints` key. Disagreement is `SolverError::DimensionMismatch
   { lhs, rhs }`, which already carries both numbers.
2. **The two objective forms are mutually exclusive**, and a file carrying both is refused, not
   reconciled (RFC 058 S1). The sugar form is the common one — §9 M3 measured it in 61 fixtures
   against the general form's 4 — so it is not a fallback path to write last.
3. **Unknown keys are refused, naming the key.** A silently dropped typo answers a question the
   user did not ask.
4. **A conformance fixture is recognised and refused by name.** `[expected]`, `fixture_id`,
   `fixture_contract` or `conformance_groups` present ⇒ a refusal saying this is a fixture rather
   than a problem file, and naming what to remove. RFC 047 §3.1 predicted this collision in
   writing; do not let a user meet it as a puzzling unknown-key error.
5. **`initial` defaults to the clamp of zero into `[lower, upper]` and need not satisfy
   `Ax ≤ b`.** §9 M4 measured that 16 of the 52 constrained fixtures ship an equally infeasible
   start and 12 of those converge. Do not add a feasibility check and do not warn.

### I4 — the solve, and the output

Call the entry point in §1. Build the `[config]` from RFC 064 A1.3's defaults where keys are absent.

**The output contract, all of it normative:**

- Every setting used, including `step_scale` **and where it came from** — the file, or
  `suggested_step_scale`. A user must never have to guess which step produced their answer.
- `max_constraint_violation` on **every** run, success included. It is the user's evidence that the
  answer satisfies the constraints they wrote (RFC 064 A1.2).
- On status `1`, `projection_cap_hits`, and the names of the two keys that bound it.
- **`infeasibility_evidence` is not printed, not reported, and not mapped to a status.** Its own
  doc comment says *"not a status and not a proof"* and *"wrong in both directions"*. RFC 064 A1.4.
- An all-zero `Q` is refused, naming `step_scale` (RFC 064 D-c). Do not invent an extent rule.

### I5 — the exit statuses

RFC 064 §3.3's table: `0` solved, `1` not converged, `2` usage, `3` scope, `4` precision, `5`
operational.

**Status `2` is `clap`'s own and is inherited, not set.** Do not override it to match an earlier
draft of the table — the table was renumbered precisely so that no override is needed, and an
override is one more thing to forget.

**Status `0` requires `projection_cap_hits == 0` and `max_constraint_violation <=
projection_tolerance`** (RFC 064 A1.2). A converged `SolveReport` is not sufficient on its own.

A test per status, driven by a real file through the real binary. Six statuses, six cases, and the
`0` case must include one that would have been `0` under the old rule and is `1` under A1.2's, or
the success condition is asserted by nothing.

### I6 — the gates, because no claim without a gate

1. `PUBLISHED_CRATES` 5 → 6, and the `.len()` assertion at `published_metadata.rs:168`.
2. `zero-bleed`: `loeres-cli` added to the forbidden list of **every** other crate — nothing may
   ever depend on the door.
3. **The book's exit-status table is asserted equal to `refusal_class`'s mapping**, and the install
   snippet, the usage line and the `[config]` defaults are asserted against the code. This is
   property **B** applied to the first text this project publishes that a user acts on. Put it in
   `doc-currency`.
   **Assert our strings, not `clap`'s formatting.** §9 M1 measured that every *claim* in `--help`
   is a string we author while `Usage:`, `Arguments:` and `Options:` are `clap`'s, and that the
   usage line's program name comes from `argv[0]` — so do not pin a name your test harness supplied.
4. The door's grammar asserted against the corpus grammar, extending RFC 058 S4's binding in
   `xtask/src/checks/conformance.rs`. The direction is one-way: the door's format is a subset of
   what RFC 058 specified; a fixture need not be a valid door file.
5. **The suite stays at 20 named gates.** Every assertion above extends a gate that exists. If you
   find yourself adding a twenty-first, stop and say so — that is a design question, not an
   implementation detail.

### I7 — the documentation

A per-crate `README.md` for `loeres-cli` opening with purpose and usage, which is Phase I's own
standard. A book chapter under `# Users & Integrators` in `docs/src/SUMMARY.md`, placed **first** in
that section, since it is now the entry a stranger meets. `getting-started.md` links to it.

Every claim added by this item is covered by I6 item 3. **A sentence here that no gate asserts is
the defect RFC 047 §1.1 describes**, in the one place a user is most likely to read.

## 3. Not in scope

- **No change to any kernel.** The door calls the existing public API. `refusal_class` is a
  classification of errors, not a change to how any solve behaves.
- **No new `[problem]` or `[config]` key** beyond RFC 058 S1's. If the door seems to need one,
  raise it — it is a finding about RFC 058.
- **No machine-readable output**, no second format. RFC 064 §6.
- **No change to the corpus**, and no change to `rfcs/destination-sequence.md` — the map moves in
  the cut, not here.
- **No publication.** The owner authorized publishing `0.28.0` (D2), and the act is still
  separately authorized at the moment of release under RFC 021 §7.
- **Do not touch `xtask/src/checks/refusal_vocabulary.rs`'s gate status.** It is `#![cfg(test)]` by
  design.

## 4. Verification before handing back

- `cargo xtask check` exits **0** with **21 PASS** lines. Report the exit status, not a transcript
  line that looks like success.
- `cargo test --workspace` passes; state the count and the number of test binaries.
- **The device path, as numbers rather than verdicts.** I1 adds a public symbol to `loeres`, so
  report `device-size-reference`'s `.text+.rodata` against the 10 728 bytes measured at `e750cde`,
  and the `no-std`, `panic-audit` and `zero-bleed` outcomes. RFC 058 A5.1 set this standard for its
  own two new `loeres` symbols; a verdict alone is not the measurement.
- **For I1 and I5, state which assertion you made fire and how** — not that the tests are green. A
  detector whose clean result has not been earned is not evidence.
- **Firing proof for I6 item 3**, on the real tree: change one number in the book's exit-status
  table, confirm `cargo xtask check` **fails**, confirm that assertion is the reason, restore, and
  confirm green. Report all three observations.
- `cargo xtask release-gate --intended-tag 0.28.0` is **not** part of the handback. The cut is a
  separate authorization.
- If any item in §2 proved wrong, say which and what you did instead. Four of this cycle's handoff
  facts were falsified by the people implementing them, and every one was credited.
