# Implementation handoff — the door refuses what it cannot solve

**Architect handoff, 2026-12-14.** Two slices and one version bump, in that order. Governing record:
`rfcs/accepted/071-a-door-that-refuses-what-it-cannot-solve.md`, **design frozen 2026-12-14**.
**Read its `## 0.1 Amendment 1` before §3's assertion table** — it strikes and restates the fourth
row, which named evidence the binary cannot produce.

**Authorization chain, so you do not have to reconstruct it.** The scope was authorized
2026-12-14 ("Yes. Proceed.") at `rfcs/handoffs/release-0.31.0/scope-and-decision-points.md` §8
decision 1, including the shape. The design was frozen 2026-12-14 ("Yes."), which also authorized
**RFC 047 Amendment 3** (§6 below). Nothing in this handoff needs a further word from the owner;
the **tag and the publication do**, and neither is yours (`docs/src/development.md:574` and
`:238-242`).

**Scope.** `crates/loeres-cli`, one doc comment in `crates/loeres`, `xtask`'s `doc-currency` gate,
the door chapter, two READMEs, `rfcs/accepted/047-the-state-worth-aiming-at.md`, and the version
bump. **RFC 047 property F:** nothing reaches `loeres-backend-static`, `loeres-backend-std` or
`loeres-device`, and the one `loeres` change is a comment.

## 0. Why this slice exists

The door answered problems the project does not solve and called them `solved`. Measured
2026-12-14 with the release binary built from `2613723`, real exit `0` every time: a symmetric
indefinite `Q` returns a saddle as `status = 0 (solved)`, the same file with a different `initial`
returns a point a unit lower — also *solved* — one minus sign in `quadratic_diag` gets that
coordinate's **maximum** reported as solved, and an asymmetric `Q` is answered rather than refused.
RFC 071 §1 holds the table; do not re-derive it, and do not delete the files you build to check it
until §9's proofs are done.

**Say it precisely in anything you write.** The library is unchanged and remains opt-in: RFC 047
§2.2's *"neither checked by default"* is still true after this slice. What changes is that the
**door** now asks on its user's behalf, because the door's audience has no place to ask.

## 1. Pre-measured facts, so you re-derive none of them

Measured 2026-12-14 at `13c4d62`. **Do not trust this table at execution time** — it is here so you
start from facts, not so you skip verification.

| fact | value |
| --- | --- |
| the seam in `crates/loeres-cli/src/solve.rs` | `shape()` at `:154`, `suggested_step_scale()` at `:161` |
| the Hessian accessor | `BorrowedProgram::hessian()`, `crates/loeres-cli/src/solve.rs:97` |
| `require_symmetric` | `crates/loeres/src/access/matrix.rs:112`, no workspace, double loop |
| `require_positive_semidefinite` | `:228`, `WorkspaceTooSmall` if `workspace.len() < n*n` |
| the order, and why it is forced | the function's own doc comment, `:171-173` |
| the refusal variant already mapped to exit `3` | `SolverError::UnsupportedProblemStructure`, `crates/loeres/src/error.rs:193-209` |
| the detail-string precedent | `ALL_ZERO_OBJECTIVE_DETAIL`, `crates/loeres-cli/src/solve.rs:24` |
| the public contract module, and its own count | `crates/loeres-cli/src/contract.rs`, *"Exactly these twelve"* |
| the door's real-binary tests | `crates/loeres-cli/tests/exit_statuses.rs`, helpers `write_problem` / `run` / `output` |
| the chapter's status-`3` row | **already asserted** by `door_exit_status_findings`, `xtask/src/checks/doc_currency.rs:1763-1790` |
| the gate-assertion precedent to copy | `check_identity_reader_commands_documented` / `check_fenced_block_claim`, `:992-1018` |
| a corpus fixture is not a door file | `crates/loeres-cli/src/read.rs:153-157` refuses `[expected]`, `fixture_id`, `fixture_contract`, `conformance_groups` |
| the accept-side matrix, with its rationale | `Q = [[1,1],[1,1]]`, eigenvalues `2` and `0`, exact second pivot `0` — `conformance/smoke/qp-linear-2d-psd-singular-discriminator-001.toml` |
| the version placeholder now on `main` | `0.30.3` (`Cargo.toml:36`, `CHANGELOG.md:14`, **seven** apex fields — see the correction below) |

## 2. S2 first — one word, independent of everything else

`crates/loeres/src/access/matrix.rs:159` calls `require_positive_semidefinite` *"`O(n²)` `LDLᵗ` with
symmetric diagonal pivoting"*. The body at `:266-324` is `for k in 0..n` containing
`for i in (k+1)..n` containing `for j in (k+1)..n`: **`O(n³)` time**, with `n*n` as its *space*.
The sibling line `:100` says `O(n²)` of `require_symmetric`, where it is correct — that is almost
certainly where the figure came from.

**Correct the time figure and name the space separately**, so the two are not confusable again.
Touch nothing else in that comment, and change no code. This lands as its own commit: a false claim
in a published crate's API reference is what property **B** exists for, and it earns its own
changelog line (RFC 071 §4).

## 3. S1 — the door calls both checks

### 3.1 The two calls

Between `shape()` and the `step_scale` selection in `solve()`, in this order and no other:

```text
let shape = program.shape()?;              // existing, unchanged
require_symmetric(program.hessian())                        // new
require_positive_semidefinite(program.hessian(), &mut ws)   // new
let (step_scale, origin) = ... suggested_step_scale() ...   // existing, unchanged
```

**After `shape()`** so a wrong-length `quadratic` is still refused as a dimension problem rather
than as a class problem. **Before `suggested_step_scale()`** because RFC 064 §3.2 proves that
function's `1/U ∈ (0, 2/λ_max)` bound *for symmetric positive semidefinite `Q`*: after this slice
the step the door picks rests on a precondition the door has established rather than assumed.
**Symmetry first** because `require_positive_semidefinite`'s own doc comment forbids the other
order — `LDLᵗ` over an asymmetric matrix is meaningless.

The workspace is `n*n` scalars, from `shape.variables`. `loeres-cli` is `std` and already
allocates; one `vec![0.0; n*n]` on this path is not a new kind of cost.

### 3.2 The two refusal strings

Two `pub const` detail strings, following `ALL_ZERO_OBJECTIVE_DETAIL`'s shape, re-exported from
`crates/loeres-cli/src/contract.rs` because the gate in §5 compares the chapter against the
constant and not against a second copy of the sentence. **The module's own doc comment says
*"Exactly these twelve; nothing is re-exported here for convenience"* — it becomes fourteen, and
that sentence is part of the change.** A count left at twelve is the same defect class as the
`doc_currency` comment corrected this cycle.

Both refusals carry `SolverError::UnsupportedProblemStructure`, which `refusal_class` already maps
to `RefusalClass::Scope` and the door already maps to exit **`3`**. **No new error variant, no new
exit status, no new public type, and no new exit-status row in the chapter.**

**The symmetry refusal names the first offending `(i, j)`.** `require_symmetric` returns a bare
variant — payload minimalism, `crates/loeres/src/access/matrix.rs:109-112` — so the door scans for
the first `Q[i][j] != Q[j][i]` **on the refusal path only**, where the verdict is already decided.
A flat row-major array is not something a person can eyeball, and *"`quadratic` is not symmetric"*
over 25 numbers is a refusal the reader cannot act on. **The detail string is a `&'static str`, so
the index is not part of it** — decide how the index reaches stderr and say which mechanism you
chose; the constant the gate asserts must stay a constant.

**The semidefiniteness refusal names no index**, deliberately: the check returns a verdict and not
a factor (RFC 061 Amendment 2 A2.4 discards the permutation), so the matrix is indefinite as a
whole and there is no offending entry to report. Say what a reader can do instead.

### 3.3 The chapter and the two READMEs

The interim disclosure added 2026-12-14 is **replaced, not supplemented** (RFC 071 §6): prose
saying the door does not check, left beside a door that does, is a false claim in the one chapter a
stranger reads.

1. `docs/src/cli.md` §6 — the two bullets at the head of *What this door does not do* come out. What
   replaces them belongs in that section only if it is still a limitation; what the door now
   **does** is not. State the refusal where a reader meets it.
2. `crates/loeres-cli/README.md` — the paragraph beginning *"One precondition this door does not
   check"* comes out, same reason.
3. **Do not touch the chapter's `## 2` or `## 3` fences.** They must byte-equal
   `crates/loeres-cli/tests/door/problem.toml` and `…/expected-stdout.txt`; `door_fixture_findings`
   compares them byte for byte.

## 4. What no gate asserts, stated rather than implied

Nothing here asserts that the **checks themselves** are correct. That is RFC 058 S2's and RFC 061's
business and both carry their own proofs. This slice asserts that the door **calls** them and that
the chapter **says so**.

## 5. The gate — one new assertion, and one you must not duplicate

**Add one**, in `xtask/src/checks/doc_currency.rs`: `docs/src/cli.md` contains both refusal detail
strings **verbatim**, read from the `loeres_cli::contract` constants. Follow
`check_identity_reader_commands_documented`'s precedent (RFC 068 S1) and reuse
`check_fenced_block_claim` or the line-claim helper as the shape of the text decides — the point is
that the asserted copy is the constant, not a resemblance of it.

**Add nothing for the status-`3` row.** `door_exit_status_findings` already asserts that the
chapter's `| `3` |` row says *"out of scope"*, and it reads `EXIT_SCOPE` from the door's own
constant. RFC 071 §3's second row is therefore satisfied by a gate that exists. P1: do not assert
it twice.

**Do not add a gate name to `release_gate.rs`'s list. The count stays 21.**

## 6. RFC 047 Amendment 3 — in the SAME COMMIT as S1

**This is the one coupling in this handoff that must not be split**, and the reasoning is
RFC 061 S4's, verbatim in shape: amending early describes a door that does not check, and RFC 047
is `rfcs/accepted/` and current-facing, where property **G** turns property **B** on this project's
own documents; amending late leaves §2.2 silent about a door that has already started refusing.

**The text is fixed verbatim at RFC 071 `## 7.3.1`. Transcribe it; do not paraphrase it** — it is
normative text, which is to say design, and this project has paid before for prose rewritten in
transit. Add it as a new paragraph in `## 2.2`, immediately after the block quote and before the
*"`Q` is a general `n × n` matrix"* paragraph, together with an `## 0.3 Amendment 3` block in
RFC 047's own amendment style (defect/change/reason, then a scope sub-section).

**Amendment 3 strikes nothing.** Amendments 1 and 2 were repairs; this one adds an obligation never
stated. The problem class does not change, no property is restated, no anti-goal is touched, and no
other RFC 047 section is edited.

## 7. The version bump — with S1, not before it

S1 **breaks a caller**: a script reading exit `0` from an out-of-class file now reads `3`. Under
`docs/src/development.md:400-407` that makes the next release a **minor**, and the first such slice
bumps it. **`0.30.3` is a placeholder and was retired by the `0.31.0` scope** — the release is
`0.31.0`.

Follow `docs/src/development.md:408-448` rather than this document for the mechanics: the four
gated places, the eight `cargo update --workspace --offline` commands exactly as written there, and
the **seven** apex `This tree` fields. `Last reconciled repository release` **stays** where it is.
Two values this cycle: the version is `0.31.0`, and `CHANGELOG.md:14`'s heading becomes
`## [0.31.0] — unreleased`.

**Do not reorder.** The bump in a commit before S1 claims a minor for a tree that broke nothing yet;
the bump after S1 leaves `release-gate`'s first preflight check failing on `main` in between.

## 8. Traps

1. **An all-zero `Q` must keep the behaviour it has today, on both paths.** A zero matrix is
   symmetric and every pivot is zero, so both new checks **accept** it and the existing
   `ALL_ZERO_OBJECTIVE_DETAIL` refusal from `suggested_step_scale` still decides — but note that
   refusal only fires when `[config].step_scale` is absent. With `step_scale` supplied, today's
   behaviour is a solve, and it must stay a solve. Prove both paths; do not assume the order alone
   covers it.
2. **Singular-but-PSD must still be accepted.** This is the regression that would be worse than the
   defect, because it refuses correct work. RFC 061 scales the pivot tolerance by `n` precisely for
   this. The proof is a **door file**, not a corpus fixture — see §9 item 2 and RFC 071 A1.1.
3. **`require_positive_semidefinite` mutates nothing of the caller's, but it needs `n*n`.** A
   workspace sized `n` returns `WorkspaceTooSmall`, which `refusal_class` maps somewhere the user
   should never see. A wrong workspace size is a bug that looks like a refusal.
4. **Do not add a flag or a `[config]` key to skip the checks.** RFC 071 §3.1 rejects it on three
   grounds, one of which is that `rfcs/handoffs/psd-precondition/scope-and-decision-points.md` §4
   already rejected the same shape for a caller-supplied `ε`.
5. **`check-public-api` scans the published crates for forbidden tokens.** Two new `pub const`
   items in `loeres-cli` cross that gate's path; read `xtask/src/checks/public_api.rs` before
   naming them.
6. **The detail strings are user-facing text, and P5 ranks by reach.** A stranger typing a command
   meets these two sentences. They must say what is wrong, in the file's vocabulary — `quadratic`,
   `quadratic_diag`, not `Q` and not `Hessian` — and what the reader can do.

## 9. Proofs owed

Report these as asserted numbers, not prose. A clean result is not earned until the detector is
proved to fire.

1. **The door refuses, three ways, each with its real exit status**: a symmetric indefinite `Q`, an
   asymmetric `Q`, and a `quadratic_diag` with one negative entry. Exit `3` each, with the detail
   string printed, and for the asymmetric case the reported `(i, j)`. Use RFC 071 §1's four files.
2. **The door accepts, and solves**: a door file whose `quadratic` is `[1,1,1,1]` — the
   `Q = [[1,1],[1,1]]` of fact 14, singular and positive semidefinite. Exit `0`. **This is half the
   proof and the half that was missing**; report it beside item 1, not after it.
3. **The all-zero objective, both paths** (trap 1): without `step_scale`, exit `3` and the
   `ALL_ZERO_OBJECTIVE_DETAIL` text unchanged; with `step_scale`, the status it returns today.
4. **The new gate assertion fires.** Mutate a **copy** of the chapter so one detail string differs
   by one character; assert the mutation applied, then assert exactly one finding naming it. Never
   mutate the tracked file.
5. **The real chapter is clean**, with the number of strings compared reported alongside, so a clean
   result is distinguishable from a scan that compared nothing.
6. **`cargo xtask check`** real exit status, the summary block, and PASS/FAIL counts by uppercase
   match. Expect **21** lines and no new gate name.
7. **`cargo test --workspace --all-features`** passed and failed counts.
8. **`cargo fmt --all --check` and `cargo clippy --workspace --all-features --all-targets
   -- -D warnings`** real exit statuses.
9. **Property F**: the count of changed files under `crates/loeres-backend-static/`,
   `crates/loeres-backend-std/` and `crates/loeres-device/` must be `0`.
10. **The version bump landed whole**: `0.30.3` must not appear as this tree's version anywhere —
    report the count of remaining occurrences in `Cargo.toml`, the eight lockfiles, the seven apex
    fields and `CHANGELOG.md`'s unreleased heading.

## 10. What is not in this slice

**No `--json` output, no machine-readable format, no second front door.** RFC 047 Amendment 3 binds
every future door to these two checks; it does not authorize one.

**No binary, no digest block, no channel.** RFC 070 S2 and S3 stay unauthorized and are now gated
on the channel decision, which the `0.31.0` scope answered as *no prebuilt binaries until someone
asks* (`rfcs/deferral-register.md` D1, trigger `event:`).

**No register row is added here.** Whether this slice owes one is the architect's judgement at
review, not yours.

**No tag, and no publication.** Creating a tag is the architect's and the owner's, never the
implementer's (`docs/src/development.md:574`); publishing to crates.io is authorized separately and
is not run by the development team (`:238-242`).

## 11. Correction — 2026-12-15, architect review 180

**This document said "three apex fields" in §1, §7 and §9 proof 10. The number is seven.**
`APEX_DOCS` (`xtask/src/checks/doc_currency.rs:31-39`) holds seven paths and
`check_ordinary_apex_currency` loops over all of them, one finding each, so a missed bump reports
seven `APEX RELEASE` findings. The figure was copied from `docs/src/development.md:413`, which was
correct when written on 2026-10-07 — `APEX_DOCS` then held exactly the three `docs/specs/` files —
and went stale on 2026-10-29 when RFC 048 added the four current-facing documents. Both texts are
corrected; `docs/src/development.md` now carries the measurement and its date.

**The implementer measured rather than transcribed, bumped all seven, and flagged the discrepancy
instead of correcting a document that was not theirs.** That is the right handling of a handoff
whose prose disagrees with the tree, and it is recorded here because the handoff is where the wrong
figure reached them.
