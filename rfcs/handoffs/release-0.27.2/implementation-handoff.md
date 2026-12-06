# Implementation handoff — 0.27.2

**From.** architect.
**Date.** 2026-12-06.
**Authorization.** The owner authorized
`rfcs/handoffs/release-0.27.2/scope-and-decision-points.md` on 2026-12-06.
**Target.** `main`, landing as `0.27.2`. **No tag, no release, no publication** is in scope; the
scope document recommends not cutting until a user-visible change joins these.

## 0. Why there is no RFC for this slice

`docs/src/development.md` lines 463-465 require an RFC for **new public-boundary work**. None of
the items below is public-boundary: I1, I3, I4, I5 and I7 are in `xtask`, which is
`publish = false`; I2 adds a crate attribute that nothing can call; I6 edits a comment inside a
fixture that ships in the release archive. Four of the seven (I4, I5, I6 and the retraction behind I2) are follow-through
on findings already recorded in `rfcs/done/063-claims-held-where-they-are-made.md` Amendment 3,
so their design record exists.

If you believe any item below changes a public boundary, stop and say so rather than widening it.

## 1. Pre-measured facts

Measured at `f05cca7` on 2026-12-06. **Check any you rely on; do not trust this table at
execution time.**

- The gate suite is 20 named gates plus one aggregate line: **21 PASS**.
- `phase_rfc_findings` is at `xtask/src/checks/doc_currency.rs` line 2148 and returns early for
  any phase whose state is not `shipped`.
- `parse_destination_phases` treats an `RFCs.` value of an em dash as empty and otherwise splits
  on commas, so that field must stay numeric.
- **Exactly one** RFC in `rfcs/done/` names a phase in its `Governing scoping` field:
  `rfcs/done/058-a-format-that-can-state-the-class-we-claim.md`. That field is **wrapped across
  its lines 7 and 8**, with the phase numeral on line 8.
- `rfcs/destination-sequence.md` Phase III now reads `State. deferred` with `RFCs. 058`. The
  architect corrected that record in the commit preceding this handoff; **do not re-edit it**.
- `unsafe-audit` (`xtask/src/checks/unsafe_audit.rs`) is a named gate scanning `crates/` and
  `xtask/`, but it **reports rather than enforces**: its verdict turns false only on a read
  error, so findings do not fail it. All five published crates contain zero `unsafe`.
- `forbid(unsafe_code)` is declared by `crates/loeres/src/lib.rs` and
  `crates/loeres-device/src/lib.rs`, and by neither of the other three published crates.
- The coverage-assertion pattern to copy is `xtask/src/checks/conformance.rs` line 1667:
  `assert_eq!(visited, 52, ...)` placed **before** the emptiness assertion.

## 2. Items, in this order

### I1 — assert the reverse direction: an RFC's claimed phase must name it

**The defect this closes.** `phase_rfc_findings` validates one direction only, phase to RFC, and
only for phases claiming `shipped`. A phase that *understates* what landed is invisible to it.
That is how `rfcs/destination-sequence.md` Phase III sat for two releases saying no work had
begun while RFC 058 reported landing three of its four elements.

**Specification.**

1. For every file in `rfcs/done/`, read its `Governing scoping` field. If that field names
   `rfcs/destination-sequence.md` and a phase numeral, the phase it names must list that RFC's
   number in its own `RFCs.` field.
2. The rule applies **whatever the phase's state is**. Do not reuse
   `phase_rfc_findings`'s early return; the whole point is that `deferred` and `scheduled`
   phases are in scope.
3. **Join continuation lines before matching.** The only field of this shape in the tree is
   wrapped, with the numeral on the second line. A line-at-a-time matcher finds nothing here and
   the check passes while asserting nothing. Prove the joining works with a literal whose field
   is wrapped exactly as RFC 058's is.
4. **Prove it fires.** A literal pair where a `done/` RFC claims Phase N and Phase N's `RFCs.`
   field omits that number must produce exactly one finding. A check whose clean result has not
   been earned is not evidence.
5. **State the coverage.** The real-tree test must assert the number of RFCs the scan actually
   examined before asserting the findings are empty, in the shape of
   `xtask/src/checks/conformance.rs` line 1667. Today that number is **1**. Writing it down is
   the point: it tells the next reader how few sites this check guards, so nobody mistakes a
   passing gate for broad coverage. **Falsified at implementation:** the real figure is **2** —
   RFC 054 writes its phase numeral before the path, which this table's author missed. The item
   stands; only the number was wrong.
6. One finding per cause. Report the RFC's path, the phase numeral, and what the phase's `RFCs.`
   field actually holds.

**What this does not cover, and must not be claimed to.** An RFC that takes a phase's work
without declaring it in `Governing scoping` stays invisible, because nothing connects them. The
measured coverage is one RFC of the twenty-four that carry the field. Say that in the doc
comment; do not write "all phase claims are now asserted".

### I2 — `forbid(unsafe_code)` in the three published crates that lack it

Add `#![forbid(unsafe_code)]` to `crates/loeres-backend-static/src/lib.rs`,
`crates/loeres-backend-std/src/lib.rs` and `crates/loeres-cluster/src/lib.rs`, beside the
existing crate attributes.

**Do not use `[workspace.lints]`.** `xtask` holds `unsafe` tokens in `unsafe_audit.rs`'s own key
list and `device-size-reference/src/lib.rs` line 111 uses `#[unsafe(no_mangle)]`, so a
workspace-wide lint would have to be unset again in the two places it would newly bite.

**Rationale — corrected after implementation, by architect review 151 N1.** This paragraph
first said "this is not closing an unguarded hole — `unsafe-audit` already guards it". That was
false. `unsafe-audit` sets its verdict to failure only when a file cannot be read; its findings
are printed and never consulted, so it PASSES with findings present (measured: injecting a real
`unsafe` into `loeres-cluster` without the attribute took findings from 20 to 22 at exit 0, while
adding the attribute back makes `cargo check` fail outright). This item **is** closing an
unguarded hole, and it is the only thing in the tree that makes `unsafe` in these three crates
fail rather than merely print. The implementation was correct; only the reason recorded here was
wrong.

### I3 — remove a count that has already gone false

`xtask/src/checks/doc_currency.rs` line 1789 says "five of this project's own releases were
distributed and never published". The measured figure is **six** as of 2026-12-06, because
`0.27.1` was distributed and not published.

**Fix it by removing the count, not by writing six.** The defect is that a tally sits in prose
where nothing updates it; a new digit reinstates the same defect with a later expiry date. State
the invariant the comment is there to explain — that distribution and publication are
independent — and let the CHANGELOG hold the arithmetic.

### I4 — prove the symmetry detector can fire

RFC 063 Amendment 3 item 2. `symmetry_coverage_mismatches` is at
`xtask/src/checks/conformance.rs` line 66. Its test at line 1659 asserts the result is empty and
that 52 fixtures were visited, which rules out a vacuous scan but **does not** show the function
can report a mismatch. Add a test that drives it to one finding over literal inputs.

### I5 — assert coverage in the table test

RFC 063 Amendment 3 item 3. `the_real_current_facing_tree_has_no_malformed_table` at
`xtask/src/checks/doc_currency.rs` line 4399 asserts the findings are empty without asserting
the scan examined anything. Pin the file count examined, before the emptiness assertion.

### I6 — one word in a distributed fixture header

RFC 063 Amendment 3 item 4.
`conformance/smoke/qp-linear-2d-psd-singular-negative-pivot-001.toml` line 54 reads "acceptance
comparison is on d2 alone against -tolerance". The predicate tests **every** pivot, not only the
second. Correct the sentence. This file travels in the release archive and the
public repository, so a user can read it. It is in **no** crates.io package: `conformance/`
lies outside every crate directory and no published manifest carries an `include` key.

### I7 — a doc comment that contradicts the assertion three lines below it

Found while writing this handoff. `xtask/src/checks/conformance.rs` line 1657 ends "so this also
pins the visited count to the real 65", while line 1667 asserts `52` and the inline comment at
lines 1665-1666 explains why 52 is correct and 65 is not. Delete the false clause from the doc
comment. This is RFC 063's own defect class inside RFC 063's own implementation, which is worth
one sentence in the commit message.

## 3. Not in scope

- No version bump. `Cargo.toml` already reads `0.27.2` and the apex docs already read
  `This tree: 0.27.2`.
- No tag, no release page, no publication.
- No relock. The eight lockfiles were relocked by `0.27.1`'s post-release commit.
- Do not touch `rfcs/destination-sequence.md`; the architect has already corrected it.
- Do not define the three phase state literals. That gap is real and recorded as F17 in the
  scope document, and it is a change to the map's design, not a defect fix.
- Do not add a placeholder check. The scope document's S7 defers it, and its specification is
  the larger half of that work.

## 4. Verification before handing back

- `cargo xtask check` exits **0** with **21 PASS** lines. Report the exit status, not a
  transcript line that looks like success.
- `cargo test --workspace` passes, and state the test count.
- For I1 and I4, state in the handback **which assertion you made fire, and how** — not that the
  detector is clean.
- Firing proof on the real tree, not only over literals: temporarily set
  `rfcs/destination-sequence.md` Phase III's `RFCs.` field back to an em dash, confirm
  `cargo xtask check` now **fails**, confirm I1's finding is the reason it failed, then restore
  the field and confirm the suite is green again. Report all three observations.
