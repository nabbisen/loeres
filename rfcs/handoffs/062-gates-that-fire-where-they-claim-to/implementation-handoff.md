# RFC 062 implementation handoff — gates that fire where they claim to

**From.** architect. **Date.** 2026-12-05. **RFC.** [`rfcs/accepted/062-gates-that-fire-where-they-claim-to.md`](../../accepted/062-gates-that-fire-where-they-claim-to.md) (Accepted, design frozen 2026-12-05).

**Scope.** `xtask` and one `docs/src/` page. **No published crate is touched.** RFC 061 is the other
half of `0.27.0` and is independent of this one — they may land in either order.

## 0. Measured facts — re-derive none of these

Each was measured on 2026-12-05 at `bbefe31`. **Check any you rely on; do not trust this table at
execution time.** That instruction is not boilerplate: `release-0.26.0/cut-plan.md` §6 was wrong
four times because its steps were read rather than checked.

1. `xtask/src/main.rs:14` declares `IMPLEMENTED`; it is used at `:91`.
2. `xtask/src/checks/release_gate.rs:229` is the **only** call site of
   `workflow_files_are_required_inputs`, defined at `release_gate/package.rs:88`.
3. `xtask/src/checks/conformance/spec_keys.rs`: `#[cfg(test)]` begins at `:181`;
   `the_baseline_specification_matches_the_real_corpus_both_directions` is at `:189` and
   `the_cache_specification_matches_the_real_corpus_both_directions` at `:198`. `corpus_keys()` is
   at `:143` and re-reads the corpus with `fs::read_to_string` per fixture.
4. The whole conformance corpus is **100K** (`conformance/smoke` holds 25 files). This is why §2.3's
   cost concern is withdrawn.
5. `xtask/src/checks/conformance.rs:1550` is
   `every_fixture_in_the_corpus_has_the_symmetry_coverage_its_objective_form_implies`.
6. `xtask/src/checks/conformance/constrained.rs:470` is the sugar path's
   `"quadratic_diag must be finite and > 0"`.
7. `docs/src/documentation-convention.md:134-143` is the ten-row claim table. The file is **not** in
   `doc_currency.rs:20-28`'s seven `APEX_DOCS`.
8. `cargo xtask check` currently prints **21** PASS lines (20 named gates plus the aggregate) and
   exits 0.
9. `xtask/Cargo.toml:10` is `publish = false`.

## 1. S1 — assert `IMPLEMENTED` against the dispatch

Assert **both directions** and assert a **count**. A set comparison alone passes when one command is
added to the list and a different one is added to the dispatch; the count is what catches that.

Report offending names, not just a boolean.

## 2. S2 — make `workflow_files_are_required_inputs` fire in `check` too

It must run in **both** `check` and `release-gate`, from **one** definition. A release must not
depend on anyone having run `check`, so do not move it out of `release-gate`'s path — add it to
`check`'s.

**This placement was mine, not a mistake of yours to inherit silently** (architect review 142 §4.1).
Proof 2 asserts the call-site count so the fix cannot regress.

## 3. S3 — move S4's spec-vs-corpus assertion into the `conformance` run path

Keep the tests. Add the assertion to the gate so **`[conformance] PASS` covers what a reader takes
it to cover**.

**Do not refactor the corpus sharing.** `corpus_keys()` re-reads rather than reusing what
`conformance` already parsed. At 100K that is correct-and-wasteful, which is acceptable; at ten
times it, it would not be. **Do not fix it here, and do not report that you did.**

## 4. S4 — `conformance.rs:1550`'s name outruns its body

The body counts forms; the name promises an implication. **Your choice which end moves**, under one
constraint: **do not leave a name that outruns its body.**

If you strengthen the body, the invariant is RFC 058 A6.5's — every diagonal-sourced fixture
`NotApplicable`, every general-form one `Checked` — asserted **per fixture**, not as a total. A total
is what A6.5 replaced, because a total passes when two fixtures move in opposite directions.

State in your report which option you took and quote the final name beside the predicate.

## 5. S5 — the general-form objective branch needs a finiteness check

In `constrained.rs`'s `(false, true)` objective branch, general `quadratic`/`linear` fixtures get
length checks only. **Add finiteness.**

**Do not copy the positivity half.** `:470`'s `> 0` is correct for `quadratic_diag`, which is a
diagonal of a PSD matrix. It is **wrong** for general entries: `[[2,-1],[-1,2]]` is positive
definite with negative off-diagonals, so a `> 0` test would refuse ordinary Hessians. Definiteness
is RFC 061 §4's job, not this branch's.

**Proof 5 requires a general-form fixture with a negative off-diagonal to be accepted.**

## 6. S6 — a gate over `docs/src/documentation-convention.md`

Each of the ten rows gains a citation naming the **function** that implements its claim, and the
gate asserts every citation **resolves**.

**Cite function names, never line numbers.** Line numbers rot on the next edit, and a gate that
fails on unrelated edits gets disabled.

**The gate's name and its finding text must say *citation resolves*, not *claim verified*.** It
cannot check prose against behaviour, and claiming it can would commit RFC 062 §1's defect inside
the gate built to fix it.

**The ten sites, measured** — but see the warning below:

| Row | Claim | Site |
|---|---|---|
| `:134` | README length 100-200 lines | `doc_currency.rs readme_length_findings` |
| `:135` | Quick Start equals the marked region byte-for-byte | `doc_currency.rs readme_example_findings` |
| `:136` | marked region under 20 lines | `doc_currency.rs marked_region` |
| `:137` | README names the newest **published** minor | `doc_currency.rs check_readme_requirements` |
| `:138` | table and crates.io paragraph agree | `doc_currency.rs check_release_table` |
| `:139` | a `docs/src/` link resolves inside `docs/src/` | `link_audit.rs book_boundary_findings` |
| `:140` | no stale release phrases | `doc_currency.rs stale_phrases_in` |
| `:141` | each example builds and is isolated | `examples.rs example_findings` |
| `:142` | captured output matches the run | `examples.rs captured_output_findings` |
| `:143` | every registered example has a marked block | `examples.rs captured_blocks` |

**This table was measured twice and the first pass was wrong.** It searched for invented names
(`readme_quick_start`, `stale_release`, `captured_example`) and reported four rows as having no
function. All four exist under the names above. **If a row will not resolve, treat it as my error
before the tree's and report it** — do not invent a site to make the gate pass, and do not delete a
row to make it resolve.

**`docs/src/documentation-convention.md` must not join `APEX_DOCS`.** It carries no apex currency
block, and adding one would couple it to `Last reconciled` and the release table for no reason —
RFC 024 Amendment 1's equality guard is the hazard (architect review 036 B3).

## 7. Proofs — numbers, not prose

1. **S1:** both directions asserted; the command **count** stated as a number.
2. **S2:** `workflow_files_are_required_inputs` reachable from **both** `check` and `release-gate`,
   proven by **non-test call-site count**. State the number. (Architect review 145 verified RFC 060
   S2 this way rather than from a report.)
3. **S3:** break a fixture key deliberately and show **`[conformance] FAIL`** — not a failing unit
   test. Paste the finding line.
4. **S4:** which option you took, and the final name quoted beside its predicate.
5. **S5:** a general-form fixture with a non-finite entry is **refused**, and one with a **negative
   off-diagonal is accepted**. Both asserted.
6. **S6:** every citation resolves, asserted as a **count of ten**; a deliberately broken citation
   produces a finding that names the row.
7. **The gate count** is **21 or 22 consistently everywhere**. Either is fine. A tree where the
   number and the assertion disagree is not. If it becomes 22, every site asserting 21 moves in the
   **same commit**.

## 8. What must not be swept in

- **No published crate.** If a change wants to touch `crates/`, stop and ask.
- **No gate is weakened.** S4 may narrow a **name**; it may not narrow an assertion.
- **No corpus parsing refactor** (§3).
- **Nothing from RFC 062 §6's open items** — in particular **not** the public-API gap, which is
  excluded by measurement, not by oversight.
- **No new `APEX_DOCS` member.**

## 9. Verification

- `cargo xtask check` exits **0** with **21 or 22** PASS lines, consistent with whatever §7 item 7
  settled. **Gate on the exit status, and assert the PASS count as a number** — do not paste a
  status line as evidence.
- Full workspace tests pass. State the per-crate counts.

## 10. Report back

1. Each slice: what changed, and the proof number it satisfies.
2. §7's seven proofs, as asserted numbers.
3. S4's choice and the reasoning.
4. The gate count, and every site you moved if it changed.
5. Anything you could not resolve in §6's table.
6. **Anything in this handoff or in RFC 062 that you believe is wrong.** This is not a courtesy
   item: the implementer has found a real architect defect in each of the last four rounds — RFC 058
   A6.4's overstatement, RFC 060 S3's impossible `None` reason, RFC 060 proof 1's collision with the
   tree, and RFC 059's `epsilon` misapplication. **If something here reads as overstated, say so
   rather than transcribing it.**
