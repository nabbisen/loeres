# RFC 062 - Gates That Fire Where They Claim To

**Status.** Accepted (design frozen 2026-12-05)

**Author tier.** `architect`.

**Governing scoping.** Authorized by the owner on 2026-12-05 ("Authorized."), on
[`rfcs/handoffs/release-0.27.0/scope-and-decision-points.md`](../handoffs/release-0.27.0/scope-and-decision-points.md)
§4 decisions 2 and 3. RFC 061 is `0.27.0`'s reason; this RFC is the rest of `0.27.0`.

**Target release: `0.27.0`.** Every change here is in `xtask`, whose `Cargo.toml:10` is
`publish = false`, or in documentation. **Semver 2.0.0 clause 7** makes new private-code
functionality a **MAY**, not a MUST, so these ride the minor RFC 061 forces rather than needing one
of their own — RFC 059's own precedent for `0.26.0`.

## 1. The defect class

RFC 047's anti-goal **B** is *no claim without a gate*. The dual failure is a gate whose **name or
`PASS` line claims more than it checks**, and it is worse than an ungated claim, because an ungated
claim is visibly ungated while an overstating gate looks like evidence.

Five sites in `xtask` are in that state, and one document is: `docs/src/documentation-convention.md`
enumerates the project's assertions and **no gate reads it**. Architect review 145 §3 found one of
its ten rows had been false since RFC 060 shipped, with all 21 gates green.

**One of the five is mine** (§2.2), flagged by architect review 142 §4.1 and left for this release.

## 2. S1-S5 — the five overstating sites

### 2.1 S1 — `IMPLEMENTED` and the dispatch `match` are not asserted symmetric

`xtask/src/main.rs:14` declares `IMPLEMENTED`, the list of commands, used at `:91`. Nothing asserts
it against the dispatch `match`. A command can be **in the list and unroutable**, or **routable and
unlisted**, and `check` passes either way.

**Assert both directions**, by the method RFC 058 S4 and RFC 060 proof 4 established: a key-set
comparison that fails with the offending names, plus an asserted **count** so a symmetric pair of
mistakes cannot cancel.

### 2.2 S2 — `workflow_files_are_required_inputs` fires only under `release-gate`

`xtask/src/checks/release_gate.rs:229` is the only call site, so a developer running
`cargo xtask check` passes on a tree `release-gate` would refuse. The check is cheap, reads
`.github/workflows`, and has nothing release-specific about it.

**Move it so it fires in `check` as well.** It must remain in `release-gate`'s path — a release must
not depend on someone having run `check` — so the requirement is that it runs in **both**, from one
definition.

**This placement was mine**, and architect review 142 §4.1 recorded it as mine to revisit rather
than the implementer's to fix. §5 proof 2 therefore asserts the call sites by count.

### 2.3 S3 — S4's spec-vs-corpus assertion is `#[cfg(test)]`

`xtask/src/checks/conformance/spec_keys.rs`'s `#[cfg(test)]` module begins at `:181`, and
`the_baseline_specification_matches_the_real_corpus_both_directions` (`:189`) and
`the_cache_specification_matches_the_real_corpus_both_directions` (`:198`) live inside it. Nothing
outside calls in, so **`[conformance] PASS` does not cover them**. They run under `cargo test`.

That is placement, not a hole — the assertions exist and are real. But `[conformance] PASS` reads as
a statement about the corpus, and a reader is entitled to take it that way.

**Move the assertion into the `conformance` run path**, keeping the tests. Measured cost
(`release-0.27.0/scope-and-decision-points.md` §6.1): `corpus_keys()` re-reads a **100K** corpus, so
there is **no measurable gate cost** and the concern raised when this was scoped is withdrawn.
**One note for the implementer:** it re-reads rather than sharing what `conformance` already parsed.
That is fine at 100K and would not be at ten times it; do not refactor the sharing in this slice,
and do not claim it was done.

### 2.4 S4 — a test name that outruns its predicate

`xtask/src/checks/conformance.rs:1550`:

```rust
fn every_fixture_in_the_corpus_has_the_symmetry_coverage_its_objective_form_implies()
```

Architect review 144 §6.1 found the body **counts forms** and never evaluates coverage. The name
claims an implication the test does not check.

**Either the body is strengthened to check the implication, or the name is narrowed to what it
does.** The implementer chooses, with one constraint: **do not leave a name that outruns its
body.** If the body is strengthened, the invariant is RFC 058 A6.5's — every diagonal-sourced
fixture `NotApplicable`, every general-form one `Checked` — asserted per fixture, not as a total.

### 2.5 S5 — general-form fixtures get no finiteness check

In the `(false, true)` objective branch of `xtask/src/checks/conformance/constrained.rs`, general
`quadratic`/`linear` fixtures are length-checked only, while the diagonal sugar path gets
`is_finite() && > 0` (`:470`).

**Add the finiteness half to the general branch.** **The positivity half must not be copied**: a PSD
`Q` may carry negative off-diagonals — `[[2,-1],[-1,2]]` is positive definite — so a `> 0` test on
general entries would refuse ordinary Hessians. **Only finiteness transfers**, and RFC 061 §4 is
where definiteness is now checked instead.

## 3. S6 — a gate over the document that lists the gates

`docs/src/documentation-convention.md:134-143` is a ten-row table, each row claiming a named gate
checks a named thing. The file is **outside `doc_currency.rs:20-28`'s seven `APEX_DOCS`**, so no
gate reads it, and `:137` was false from RFC 060's merge until architect review 145 found it.

**Prose cannot be machine-checked against behaviour, so this gate must not claim to.** What is
checkable is a **citation**: each row names the source site implementing its claim, and the gate
asserts every citation **resolves**. It does not prove a row's wording is accurate; it **fails when
the underlying assertion is renamed, moved or deleted** — exactly how `:137` went stale.

**Claiming more than that would commit §1's defect inside the gate built to fix it.** The gate's
name and its finding text must both say *citation resolves*, not *claim verified*.

**Feasibility is measured, not assumed** — all ten rows resolve to a real non-test function
(`release-0.27.0/scope-and-decision-points.md` §6.2):

| Row | Site |
|---|---|
| `:134` README length | `doc_currency.rs:966 readme_length_findings` |
| `:135` Quick Start byte-for-byte | `doc_currency.rs:978 readme_example_findings` |
| `:136` marked region under 20 lines | `doc_currency.rs:1016 marked_region` |
| `:137` newest **published** minor | `doc_currency.rs:1065 check_readme_requirements` |
| `:138` table and paragraph agree | `doc_currency.rs check_release_table` |
| `:139` book-internal links | `link_audit.rs:52 book_boundary_findings` |
| `:140` no stale release phrases | `doc_currency.rs:837 stale_phrases_in` |
| `:141` examples build and isolate | `examples.rs:344 example_findings` |
| `:142` captured output matches | `examples.rs:268 captured_output_findings` |
| `:143` registered example has a block | `examples.rs:225 captured_blocks` |

**That table was measured twice, and the first pass was wrong.** It searched invented names and
reported four rows with no function; all four exist under other names. **Treat any row you cannot
resolve as my error before the tree's**, and report it rather than inventing a site to make the gate
pass.

**Line numbers must not be the citation.** They rot on the next edit. Cite the **function name**,
which is what the gate resolves; the numbers above are navigation aids for the implementer and
belong in no asserted string.

## 4. What must not change

- **No published crate.** Every code change is in `xtask` (`publish = false`).
- **No gate is weakened**, and no finding text is deleted. S4 may narrow a **name**; it may not
  narrow an assertion.
- **`docs/src/documentation-convention.md` does not join `APEX_DOCS`.** It carries no apex currency
  block, and adding one would couple it to `Last reconciled` and the release table for no reason
  (RFC 024 Amendment 1's equality guard). S6 is a **separate, narrow** gate.
- **The 21 PASS lines.** If S6 lands as a new named gate, the count becomes **22** and every place
  asserting 21 moves in the same commit. If it lands inside `doc-currency`, the count stays 21.
  **Either is acceptable; a tree where the number and the assertion disagree is not.**

## 5. Proofs the implementation must produce

1. **S1:** both directions asserted, plus the command **count** as a number.
2. **S2:** `workflow_files_are_required_inputs` is reachable from **both** `check` and
   `release-gate`, asserted by **call-site count in non-test code**, the method architect review 145
   used to verify RFC 060 S2 structurally rather than from a report.
3. **S3:** the spec-vs-corpus assertion runs in the `conformance` path — demonstrate by making a
   fixture key disagree and showing **`[conformance] FAIL`**, not a failing unit test.
4. **S4:** state which option was taken, and quote the final name beside the predicate it now
   checks.
5. **S5:** a general-form fixture with a non-finite entry is refused; a general-form fixture with a
   **negative off-diagonal is accepted** — the trap §2.5 names.
6. **S6:** every citation resolves, asserted as a **count of ten**, and a deliberately broken
   citation produces a finding naming the row.
7. **The gate count** is 21 or 22 consistently everywhere, and `cargo xtask check` exits 0 with
   that many PASS lines.

## 6. Open items this release does not close

Recorded so they do not evaporate.

1. **No gate records a published crate's public API.** `public_api.rs` is a token scan;
   **~339 `pub` items** across five published crates are unasserted, and `0.26.0` widened `loeres`
   by two symbols with every gate green. Excluded from `0.27.0` deliberately
   (`release-0.27.0/scope-and-decision-points.md` §2.1): a rustdoc-JSON snapshot is **nightly-only**,
   measured, and `rust-toolchain.toml` pins `stable`, while a source-level approximation would
   commit §1's defect in the gate guarding semver. **First open item after `0.27.0`**, and it needs
   a design before it needs a release.
2. **`MetricScalar::epsilon()`'s provisional name — CLOSED 2026-12-05, not open.** Architect
   review 146 measured that both implementors return machine epsilon (`<$t>::EPSILON`) or its ULP
   analogue (`Q32` → `Self(1)`), so RFC 001 §3.6's condition — users confusing it with *primitive
   machine epsilon* — **cannot be triggered**: the name is accurate. **Not renamed**; the
   `default_tolerance()` recommendation is withdrawn as it would have made the name less truthful.
   What *is* wrong is `scalar.rs`'s doc comment claiming "not necessarily primitive machine
   epsilon", false for every implementor, and its correction belongs to **RFC 061** (Amendment 2
   A2.1), not here. Recorded because the deferral was announced in this list and must not read as
   still owed.
3. **The long-parked set**, `release-0.26.0/cut-plan.md` §9 item 6, eleven items. Strongest
   candidates for `0.28.0`: the **moving `channel = "stable"` pin**, which sits oddly beside RFC
   046's SHA-pinned tools, and **`Carries RFCs` unverified**, another property-B gap in the release
   table.
4. **RFC 049's `done/` text** describes a clause-1 source RFC 060 superseded. Nothing is owed —
   `done/` is never amended and RFC 060 records the supersession — noted so it is not rediscovered
   as a defect.

## 7. Non-goals

- **No published crate changes**, no new public symbol, no behaviour change for any caller.
- **No new gate beyond S6**, and no new `APEX_DOCS` member.
- **No refactor of `conformance`'s corpus parsing** (§2.3), however tempting while in the file.
- **Nothing from §6** is attempted here.
