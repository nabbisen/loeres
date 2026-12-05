# RFC 063 implementation handoff — claims held where they are made

**RFC.** `rfcs/accepted/063-claims-held-where-they-are-made.md`, Accepted (design frozen
2026-12-05), Amendment 1 same day. **All four slices are authorized.** No decision is outstanding.

**Release.** `0.27.1`, a patch. Nothing here may change anything a caller can call.

**Order. S3 → S1 → S2 → S4** (RFC 063 §6, revised by A1). S3 first because its defect class was
live on a published page; S1 second because its consequence arrives at the next release that waits
before publishing.

## 0. Facts already measured — re-derive none of these

RFC 063 §0 carries twelve. These are the ones you will reach for, plus what changed after the
freeze.

| # | Fact |
|---|---|
| 1 | `link_audit::collect_md` (`xtask/src/checks/link_audit.rs:110`) walks markdown already, skipping `.git`, `.git-exclude`, `target`. `doc_currency.rs:2161` already calls it. **Use it. Add no traversal.** |
| 2 | Two render failure modes, measured through `mdbook`: **mode A**, header cell count ≠ delimiter cell count, renders **no table at all**; **mode B**, a body row with excess cells renders truncated mid-content |
| 3 | **Both in-scope defect sites are already fixed** on `main` — `docs/src/effectiveness.md:86` and `rfcs/handoffs/061-…/corrections-handoff.md:80`. The tree is clean for S3 |
| 4 | Exactly **three** malformed files remain, all `rfcs/done/` (`006`, `034`, `061`), which A1.1 scopes **out** |
| 5 | A bar inside a code span **still splits a table cell**. Do **not** reuse `mask_code_spans` |
| 6 | A backslash does **not** escape inside a code span. Never write a nested `` \` `` to show a bar; put the escaped bar inside one plain code span, as `effectiveness.md:86` now does |
| 7 | Escaping is needed **only inside tables**. `corrections-handoff.md:16` holds the same notation in a list item and is **correct unescaped** — a blanket replace is a defect |
| 8 | Corpus: **65 fixtures / 107 551 bytes** — `smoke` 28/39 794, `extended` 6/11 920, `adversarial` 31/55 837 |
| 9 | `conformance` gate runs in **243-266 ms**; S2's re-read is ~1% |
| 10 | `unpublished_released_count` is called at `release_gate/package.rs:650`; its sentence is emitted at `:665` |
| 11 | `xtask` is `publish = false`. Nothing in S1 or S3 reaches a user of the library |

## 1. S3 — assert that a table renders the cells it writes

In `doc_currency`, over `link_audit::collect_md`, **excluding `rfcs/done/`** (A1.1 — this is the
check's domain, not an exemption; say so in the doc comment so a later reader does not "tidy" it
into a blanket scan).

For each file, for each table, compare every row's unescaped-bar cell count against that table's
header. Required, each from something measured:

1. **Count unescaped bars only** (fact 5/6). `split('|')` is wrong; `0.27.0` shipped that error
   twice in one afternoon.
2. **Do not mask code spans** (fact 5). Masking would pass the exact defect that motivated this.
3. **Header = the row immediately preceding a delimiter row, per table.** A file with several
   tables must never compare one table's rows against another's header.
4. **Report path, line, expected count, actual count, and the row text.** The `0.27.0` index defect
   was invisible precisely because dropped content leaves no trace.
5. **Prove the detector fires before any clean result is believed.** A test with a deliberately
   malformed row, asserting a finding **by count** (`assert_eq!(findings.len(), 1)`, not
   `contains`), is required. This is not optional politeness: `0.27.0` produced two checks that
   examined nothing and reported zero.
6. **Also assert mode A specifically** — a header/delimiter mismatch. It is the mode that destroys
   the whole table and the mode that reached a user, and a check that only catches mode B would
   have passed `effectiveness.md`.

**What S3 does not do** (RFC 063 §4): it does not validate inline markup. §0.1 records a real
defect with **correct cell counts** that this check passes by design. Do not widen it; that is a
linter, declined.

## 2. S1 — delete the page's release-count sentence

Remove the "releases distributed and never published" sentence from `release_gate/package.rs` (fact
10). The page is immutable and the count is not, so the sentence goes false the moment a later
release publishes; `0.27.0` §6.4 established that re-sequencing the render is **circular** because
`distributed` is defined by the run that produces the page.

Then **measure** whether `unpublished_released_count` has any caller left. If none, delete it — the
owner's standing rule is that unused code is removed, never `#[allow(dead_code)]`-ed. If a caller
remains, keep the function and remove only the sentence. **Measure; do not assume either way.**

Add an assertion that a rendered page body contains no release-count claim, so the sentence cannot
return silently. A deletion with no guard comes back.

## 3. S2 — move the assertion into the path that runs

`xtask/src/checks/conformance.rs:1562`'s
`every_fixture_in_the_corpus_has_the_symmetry_coverage_its_objective_form_implies` is
`#[cfg(test)]`-only, so RFC 058 A6.5's invariant is held by `cargo test` and not by the gate whose
name claims to check conformance. Move it into `run()`.

It must keep failing **by fixture name**. A boolean here is a regression even if it is green.

## 4. S4 — the three corrections from architect review 149

1. **N1, and it is not a nit.** `crates/loeres/src/access/tests.rs` computes
   `(N as f64) * f64::EPSILON * 1.0` then `.sqrt()` — that is `√(n·ε·max)`, where the documented
   bound is `√(n·ε)·max`. They are equal **only at `max|Qᵢᵢ| = 1`**, which is what the test uses,
   so the test cannot tell the formula it means from the one it wrote. Fix the formula **and add a
   case with `max|Qᵢᵢ| ≠ 1`**, without which the correction stays unexercised. This is the
   project's own named class: a test at `M = 1` hiding a formulation error.
2. **N2.** The fixture header prints the band and `d₁·d₂` as two figures that are **identically
   equal by construction** (`d₂ = −2ε` makes `d₁·d₂ = −tolerance` exactly), which reads as the
   fixture sitting on the acceptance boundary. It does not — the margin is ~120×. One clause naming
   the coincidence as an artifact and stating the margin.
3. **N3.** "there is no single 'the' f64 determinant" conflates the **exact** determinant of the
   stored matrix, unique at `−1/70368744177664`, with the plural set of computed approximations
   (`0.0`, `−1.4211e-14`, `−5.3439e-14`). Distinguish them.

## 5. What to report, as asserted numbers rather than prose

1. `cargo xtask check` exit status **and** PASS-line count, from the status itself — never a piped
   `$?`, which reports the pipe's status (`0.27.0` made this error).
2. The malformed-row count over all tracked markdown: expect **3 files, all `rfcs/done/`** (fact 4).
   If any other file appears, stop and report — it means the scope or the counter is wrong.
3. The deliberate-bad-row test failing **before** the fix and passing after, for both mode A and
   mode B (§1 items 5-6).
4. Whether `unpublished_released_count` survived S1, and the measurement that decided it (§2).
5. The `conformance` gate's wall clock after S2, against the 243-266 ms baseline (fact 9).
6. The public API **byte-identical**: this is a patch.

## 6. Out of scope

The 341-item public-API gap, `watch-runs`'s commit-index lag, any hand edit of `0.27.0`'s live
release page (it is true as rendered), any markdown linter dependency, and the three `rfcs/done/`
tables (A1.1/A1.2 — recoverable from RFC 063 §0.1; escaping them is a later owner decision, not
yours).
