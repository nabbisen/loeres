# `0.29.0` — scope and decision points

**Status.** Architect scope, 2026-12-09. The owner authorized the recommendations in
`rfcs/handoffs/post-0.28.0-carry-forward/philosophy-test.md` §8 and required that this scope be
reviewed against the project's philosophy before it is scheduled. **One substitution below needs the
owner's word before implementation starts** (§2). Everything else is scoped and awaits dispatch.

## 1. What was authorized, exactly

| Decision | Authorized | Note |
|---|---|---|
| **1a** — is removing the door's disclaimed modules breaking? | the mechanical reading: **yes**, so **`0.29.0`** | sets the version |
| **1b** — Item A's mechanism | **A13, narrow the surface** (substituted for A1 on the owner's word, 2026-12-09) | §2 is why |
| **3** — Item B3, the apex field | **reword RFC 024's description** to match what it asserts | not a new gate |
| **2** — Item C's shape | *nothing to authorize* — the architect offered two options and recommended neither | resolved in §4 |
| **4** — what `0.29.0` carries | *nothing to authorize* — no recommendation was given | resolved in §5 |

**Decisions 2 and 4 are not treated as authorized.** A choice with no recommendation attached cannot
be covered by a blanket authorization, and the owner's standing instruction is that an option is
never presented without its cost. §4 and §5 resolve both by measurement and recommend; both remain
the owner's to refuse.

## 2. The authorized mechanism is not the best one — measured after authorization

**What was never measured before `1b` was recommended: what the gate actually consumes.** It is
**eleven constants, and zero functions or types**:

- `loeres_cli::read::` — `PROBLEM_KEYS`, `DEFAULT_MAX_ITERATIONS`, `DEFAULT_TOLERANCE`,
  `DEFAULT_PROJECTION_MAX_SWEEPS`, `DEFAULT_PROJECTION_TOLERANCE` (5), in
  `xtask/src/checks/conformance/spec_keys.rs` and `xtask/src/checks/doc_currency.rs`.
- `loeres_cli::solve::` — `EXIT_SOLVED`, `EXIT_NOT_CONVERGED`, `EXIT_FILE_NOT_FOUND`, `EXIT_SCOPE`,
  `EXIT_PRECISION`, `EXIT_OPERATIONAL` (6), in `doc_currency.rs`.

**So `read::read`, `solve::solve` and `cli::command` — the functions cut plan §7.4 says a stranger
is offered — are consumed by nothing outside the crate.** They are public purely as a side effect
of `pub mod`. Nobody checked this before choosing a mechanism to hide them.

**And A1 has a cost that was not stated.** A declared feature of a published crate is forced by
`features_section_check` into that crate's own README features table, and must not be inert per
`inert_feature_check`, both in `xtask/src/checks/published_metadata.rs`. So A1 **removes a module
tree from the default surface and adds a documented feature flag in its place** — a new row in
`crates/loeres-cli/README.md` telling users about an internal feature, and `cargo add loeres-cli
--features internal` available to anyone who reads it.

### A13 — narrow the surface instead of hiding it

Measured as feasible: `crates/loeres-cli/src/main.rs` is 186 lines of orchestration (`main`, `run`,
`print_settings`, `render_slice`, `render`), and the only cross-module reference in the crate is
`solve.rs`'s `use crate::read::{Config, Problem}`, which stays valid inside the library.

- `lib.rs` declares `mod cli; mod read; mod solve;` — **private**.
- The body of `main.rs` moves into the library as **`pub fn run() -> ExitCode`**.
- `main.rs` becomes a shim: `fn main() -> ExitCode { loeres_cli::run() }`.
- The eleven constants are re-exported as **`pub mod contract`**, whose doc comment states what they
  are: the door's own contract values, which the gate asserts the book against. RFC 055 is satisfied
  because the module declares items.
- `xtask`'s three import sites move to `loeres_cli::contract::`.

**Published surface after: one function and eleven constants. Before: three whole modules.**

| | A1 (authorized) | A13 (proposed) |
|---|---|---|
| Default `cargo add` surface | nothing | `run()` + 11 contract constants |
| New feature flag | **yes**, and a README row documenting it | none |
| Compilation | three modules **twice** | once |
| `read::read`, `solve::solve`, `cli::command` | public under a feature | **private** |
| **P1 — remove, don't suppress** | hides the surface behind a flag | **removes it** |
| **P4 — right mechanism** | a flag standing in for a boundary | **the boundary is the boundary** |
| **P5 — don't mislead** | default clean; a feature to misread | default clean; surface is small and self-describing |

**A13 dominates A1 on every limb and costs less.** It is still the mechanical reading of 1a — public
items are removed, so it is still breaking, so it is still `0.29.0`.

**Authorized 2026-12-09.** The owner substituted A13 for A1 after this section was put to them.
A1 is not implemented and is retained above only as the rejected alternative.

**No RFC is required for item A, and this was checked rather than assumed.** `rfcs/done/064` is
**silent on a library target** — every occurrence of *library* in it means the `loeres` kernel, not
`loeres-cli`. So nothing normative ever promised this surface; it was an implementation choice,
accepted in architect review 152 §9 on two conditions that were met, and declared *"not a supported
library API"* in `crates/loeres-cli/src/lib.rs` from its first commit. G-008 and ADR-016 bind API
**stabilization**, not reduction. Reviews 152 and 153 stay as the record of the earlier decision and
are not reopened; what this change owes a user is a plain statement in the CHANGELOG, not an RFC.

## 3. Scope

### A — the door's published surface becomes the surface we designed

Per §2, pending the owner's choice of A13 or A1. Breaking: removes public items from a published
crate. Touches `crates/loeres-cli/{src/lib.rs,src/main.rs,src/cli.rs,src/read.rs,src/solve.rs}`,
`xtask/src/checks/doc_currency.rs`, `xtask/src/checks/conformance/spec_keys.rs`, and under A1 also
`crates/loeres-cli/{Cargo.toml,README.md}` and `xtask/Cargo.toml`.

### B — an assertion must not read stronger than it checks

- **B1 (F23).** `release_table_crates_io_paragraph`'s version clause is
  `paragraph.contains("`<version>`")` over a paragraph that names every recent release. Replace
  containment with a predicate over the sentence that *states* the newest published version, the way
  `is_published` was fixed to read the final `"; "` clause rather than a substring.
  **Must be proved by making it fail first**: revert the lead sentence only, as `0.28.0`'s F20 proof
  did, and the version clause must fire where today it passes.
- **B2 (review 155 N4).** Swap the vacuous bin-name assertion for the `docs/src/cli.md` presence
  assertion on the root README source.
- **B3 (authorized).** Reword RFC 024's description of `Last reconciled repository release` so it
  states what the field actually asserts — the release whose post-release commit last moved it —
  rather than implying a content audit that no gate performs. **No new gate.** RFC 024 is in
  `rfcs/done/`, so this is an in-place amendment under RFC 000's rule and needs a Status-line
  amendment entry, which `check-rfcs`'s `check_done_rfc_amendments_are_named_by_status` asserts.

### C — the phase-state literals get meanings, without a new literal

Resolved in §4. Amends RFC 053 to define the three existing literals in terms of each phase's own
RFC set, and extends `phase_rfc_findings` in `xtask/src/checks/doc_currency.rs`, which today
**skips every phase that is not `shipped`** — so `scheduled` and `deferred` are unconstrained and
the literals mean nothing to the gate.

### Not in scope

- **E, the §6 plan-structure item.** See §5 — it is executed *by* this release's cut plan rather
  than scoped as work in it.
- **D, the external design's crate inventory.** Downstream of A. Under A13 or A1, `loeres-cli`
  offers no supported library API, so ED-001's "five public crates" stays correct and needs no edit.
  Re-check after A lands; do not pre-emptively edit.
- **`1.0` in any form.** Reserved to the owner by REL-008 and AC-017.

## 4. Decision 2, resolved — and the dichotomy was false

The architect offered: define the three literals, **or** define them and add a fourth for
part-landed phases. **Both options accept that the phase literal must carry partness. It does not
have to, and that is why neither was recommended — the recommendation was missing because the
framing was wrong.**

**Measured.** Each phase in `rfcs/destination-sequence.md` names its RFCs (`**RFCs.** 058, 064`),
and every RFC's completion is already machine-readable from whether its file is in `rfcs/done/`.
`phase_rfc_findings` already uses exactly that for `shipped`. So "partly landed" is **derivable**
and does not need a word.

**Recommended — 2c: define the three literals against the RFC set, and give the definitions teeth.**

- `deferred` — not authorized as the next step. No constraint on its RFCs.
- `scheduled` — authorized as the next step, and **at least one named RFC is not yet in
  `rfcs/done/`**.
- `shipped` — **every named RFC resolves in `rfcs/done/`**, which is what the gate already asserts.

A part-landed phase is then simply `scheduled` with some RFCs resolved, and the fact is **read off
the RFC list** instead of explained in prose. Phase III needed three compensating paragraphs
because the literal was trying to carry what the RFC list already knew; two of those paragraphs went
stale and F21 would have shipped one of them.

**Cost of 2c:** an RFC 053 amendment, and `phase_rfc_findings` grows a `scheduled` branch — so a
phase that claims `scheduled` with every RFC already in `done/` becomes a finding, which is the
honest signal that it should be `shipped`. **Cost of the fourth literal instead:** a new word in a
frozen state set, a new `PHASE_STATES` entry, and the same prose-rot risk one state further along.
**Cost of defining the three alone:** the compensating prose returns at the next part-landed phase,
which is the defect, not the fix.

## 5. Decision 4, resolved — what `0.29.0` carries

**Recommended: A, B and C. E is executed by this release's own cut plan, not scoped into it.**

The four items share one shape — *the claim and the checked thing must be the same*. A makes the
published surface the designed surface; B makes an assertion check what it says; C makes a state
literal mean what it says. That is a legible release, not a bag of chores.

**E is deliberately not a scope item.** Its remedy is to derive §6 of a cut plan from the set of
assertions whose state changes on publication, instead of copying the previous cut's §6. The way to
establish that is to **write this release's cut plan that way and record the derivation in it** —
the method is demonstrated on the first plan that uses it, rather than described in a document and
applied later. Scoping E as work would also mean the method's first use is the plan that scopes it,
which is the weaker order.

## 6. The scope, reviewed against the philosophy

**P5 — users must not be confused or misled.** Served by A, the only item a user meets: after it,
`cargo add loeres-cli` offers a small surface that says what it is for, instead of three modules
disclaimed in a doc comment. B1 serves P5 indirectly — it guards a paragraph users read. **C and B3
do not serve P5 at all**; their readers are the owner and maintainers. Stated plainly so the scope
is not credited with more user benefit than it has.

**P1 — remove, do not suppress.** Served by A under A13 (surface removed, not hidden), by B2 (a
check that cannot fire is deleted rather than kept), and by C (the compensating paragraphs stop
being necessary, so they go). **A1 would serve P1 less well than A13**, which is §2's whole point.

**P3 — robust.** Served by B, which is the limb B exists for: a vacuous pass is worse than no
check. Served by C, which converts a word with no meaning into a gated predicate.

**P4 — sophisticated design.** The test the scope was written against. It is why 2c replaced both
offered options, and why A13 is proposed over the authorized A1: in both cases the first answer
reached for a mechanism (a flag, a new word) where the right answer was to let an existing structure
carry the meaning.

**P2 — safe and secure.** **Not engaged by any item in this scope.** No item touches a security
boundary, input validation, or the kernel. Recorded so the scope does not imply otherwise.

### What this scope does not fix, and the risk of that

- **No gate binds any document's content to the release it claims reconciliation with** (B3 rewords
  the claim instead of enforcing it). The risk after `0.29.0` is unchanged: a stale normative
  document passes while carrying a current `Last reconciled` field. B3 makes the field honest about
  being mechanical; it does not make the documents current. **This is the cheaper of two honest
  answers and was authorized as such, not as the better one.**
- **A removes public items that have existed in exactly one release.** If any third party depended on
  `loeres_cli::read` within days of `0.28.0`, `0.29.0` breaks them. Pre-`1.0` the minor is the
  compatibility unit and `development.md:343` says this is the correct position for it; the
  CHANGELOG entry must state the removal plainly rather than leave a reader to infer it from the
  version.
- **C's `scheduled` branch can fail an existing phase.** Phases IV, V and VI are `deferred` and name
  RFCs; the branch must be written so `deferred` stays unconstrained, or the gate fails on landing.
  To be proved by making it fire before making it pass.

## 6.5 Found during implementation, not in scope — `device-size-reference` has no runnable test target

Disclosed unprompted by the implementer in the review-157 findings request, and **verified
pre-existing** by the architect in review `158` §5: `device-size-reference`'s
`cargo check --all-targets` fails with `error[E0152]: found duplicate lang item 'panic_impl'` on its
**lib test** target, at real exit `101`, reproduced at `dc181f4` before any `0.29.0` work. A plain
`cargo check` passes. Cause: a `no_std` crate's own `#[panic_handler]` colliding with `std`'s under
a test harness.

**Blast radius, measured — because "a crate does not build" reads worse than this is.**
`device-size-reference/Cargo.toml` sets **`publish = false`**, so it reaches no user. It is **not a
member of the main workspace**, carrying its own lockfile, so `cargo test --workspace` never reaches
it — which is why the suite's 15 binaries pass with this present. The only gate that touches it,
`size_budget`, builds it as a size reference and reports `unavailable: …did not build` rather than
failing; the non-test build works, so `size-budget` is unaffected.

**It ships nothing, blocks nothing, and no gate sees it.** The real cost is that the crate has no
runnable test target at all. **Recorded here rather than only in the review**, because a finding
must not live only in the untracked corpus. **Not scheduled**, and not a candidate for `0.29.0` —
it predates the release and fixing it is unrelated to any authorized item.

## 7. Version, and the single open question

**`0.29.0`.** Fixed by decision 1a under either A13 or A1: public items are removed from a published
crate, and pre-`1.0` the minor is the compatibility unit, so a breaking change cannot ship as a
patch (`docs/src/development.md:335-361`). The version does **not** signal severity, and
`development.md:349-361` is the authority a CHANGELOG reader should be pointed at.

**Nothing is open.** A13, B, C and E's execution-by-cut-plan were authorized on 2026-12-09.
Dispatched to the development team in
`rfcs/handoffs/release-0.29.0/implementation-handoff.md`.
