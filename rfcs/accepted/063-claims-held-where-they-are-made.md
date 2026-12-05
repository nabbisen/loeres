# RFC 063 - Claims Held Where They Are Made

**Status.** Accepted (design frozen 2026-12-05)

**Author tier.** `architect`.

**Governing scoping.** Authorized by the owner on 2026-12-05 ("Proceed on the next."), on the
scope recorded in `rfcs/handoffs/release-0.27.1/scope-and-decision-points.md`. That document's
§5 left two measurements open and required them taken before this RFC was drafted; both are
taken and recorded in §0 below, and **one of them changed this RFC's shape** — S3 was scoped to
the RFC index and is now scoped to every markdown file the repository renders, because the
measurement found the defect in four more files, one of them user-facing.

This is a **patch** release. Nothing here adds, removes or changes anything a caller can call:
S1 edits a `publish = false` crate's page renderer, S2 moves an existing assertion into the path
that runs it, S3 adds a gate assertion, and S4 corrects a test's tolerance formula, a fixture
header and a doc comment. The public API is untouched, so `0.27.1` is a patch by
`docs/src/development.md:370-382`'s own rule.

## 0. Pre-measured facts

The implementer re-derives none of these. Each was measured on `3399771` (`main`, clean, 21 PASS)
unless stated.

| # | Fact | Where measured |
|---|---|---|
| 1 | The unpublished-release count is **5** (`0.21.0`-`0.21.3`, `0.22.0`), so `0.27.0`'s page is currently true | `CHANGELOG.md`, parsed |
| 2 | `unpublished_released_count` is called at `xtask/src/checks/release_gate/package.rs:650`, its sentence emitted at `:665` | read |
| 3 | The `0.27.0` release page is live and states 5; **no hand edit is needed or proposed** | `gh release view` |
| 4 | The conformance corpus is **65 fixtures / 107 551 bytes** across `smoke` (28 / 39 794), `extended` (6 / 11 920), `adversarial` (31 / 55 837) | `wc -c` |
| 5 | The `conformance` gate runs in **243-266 ms** (3 runs, steady 243-244) | `date +%s%N` either side |
| 6 | So S2's re-read is **~1%** of the gate. `0.27.0` §6.1's "tens of kilobytes" understated the corpus **~2.7x** by counting `smoke` only; the conclusion survived, the figure did not | 4 and 5 |
| 7 | **14 malformed table rows across 5 files**, tracing to **5 unescaped-bar sites**, with **zero detector false positives** | detector, all 203 tracked `.md` |
| 8 | Of 203 tracked `.md`, **145 contain a table row**, so the check has real coverage rather than scanning mostly prose | `grep -qE '^\|'` per file |
| 9 | `link_audit::collect_md` (`xtask/src/checks/link_audit.rs:110`) already walks markdown, skipping `.git`, `.git-exclude` and `target`; `doc_currency.rs:2161` already calls it | read |
| 10 | So S3 needs **no new gate and no new traversal** | 9 |
| 11 | `mask_code_spans` must **not** be reused by S3: a bar inside a code span still splits a GFM table cell, so masking code spans would hide the real defect | RFC 061's own index row, 0.27.0 |
| 12 | No gate would object to editing a `done/` RFC: `check-rfcs` inspects amendment **headings** only, and escaping a bar adds none | `check_rfcs.rs`, read |

### 0.1 The five defect sites

| Site | Kind | What renders |
|---|---|---|
| `docs/src/effectiveness.md:86` | **header** holding `largest \|solver iterate − exact optimum\|` | 6 cells against a 4-cell separator, in a **user-facing book page** |
| `rfcs/done/006-deterministic-solver-kernel.md:253` | row `max_i \|x_next[i] - x[i]\|` | 4 cells against a 2-cell header; tail dropped |
| `rfcs/done/034-infeasibility-detection.md:181` | **header** holding `max\|λ\|` and `max\|Δλ\|` | 7 cells against a 3-cell separator |
| `rfcs/done/061-a-precondition-a-stranger-cannot-violate-silently.md:124` | **header** holding `-ε·maxᵢ\|Qᵢᵢ\|` | 7 cells against 5-cell rows |
| `rfcs/handoffs/061-…/corrections-handoff.md:80` | row holding `tolerance · max\|Qᵢᵢ\|` | 5 cells against a 3-cell header |

Three are the architect's own (`061` twice, and `034`'s header predates but was cited in 061's
lineage). The pattern is **always** absolute-value notation, which is unsurprising in a numerical
project and is the reason a gate is the right remedy rather than care.

**This table's own first draft carried a second failure mode**, found by applying §2.3's detector
to this file: four rows nested escaped backticks inside code spans, and a backslash does **not**
escape inside a code span, so each span closed early. The **cell counts were correct**, so S3's
check as specified would not have caught it. Recorded here rather than quietly fixed, because it
bounds what S3 buys: S3 asserts that a row has the cells it claims, **not** that its inline markup
is well formed. The remaining exposure is stated as a non-goal in §4.

## 1. What is wrong

Four places where the repository states something that nothing holds true where it is stated.

### 1.1 S1 - a page claim the renderer cannot keep true

`package.rs:665` renders, into every release page, a sentence counting the releases "distributed
and never published". The count is correct **when the page is rendered** and goes stale the moment
any later release is published, because the page is immutable and the count is not. `0.27.0`'s
page is true today only because the owner chose to publish `0.27.0`; the next release that waits
reproduces the defect, and **that is precisely the release where someone would be weighing whether
to publish**. A claim that pressures a decision by going false is worse than no claim.

The fix is to **drop the sentence**. `0.27.0` §6.4's addendum established that re-sequencing the
render is **circular** — `distributed` is defined by the run that produces the page — so there is
no ordering that makes the sentence durable, and no other fix is non-circular.

### 1.2 S2 - an assertion outside the path that runs

`xtask/src/checks/conformance.rs:1562`'s
`every_fixture_in_the_corpus_has_the_symmetry_coverage_its_objective_form_implies` is
`#[cfg(test)]`-only. It encodes RFC 058 A6.5's invariant — every diagonal-sourced fixture
`NotApplicable`, every general-form one `Checked` — and it does not run when the `conformance`
gate runs. The invariant is therefore held by `cargo test`, not by the gate whose name claims to
check conformance, which is RFC 062's own subject recurring inside RFC 062's own gate.

### 1.3 S3 - a rendering defect no gate catches

Fact 7: 14 malformed rows, 5 sites, one in a user-facing page. GFM truncates a row to the header's
column count and **drops the rest silently** — no warning, no broken layout a writer would notice,
just missing content. `0.27.0` found one instance by accident while fixing something else; the
measurement this RFC required found four more. Nothing in 21 gates reads a table.

### 1.4 S4 - a formula, a coincidence and a plural

From architect review 149, which judged all three "take or leave". One is more than that:

- **N1 is a latent formulation error, not a nit.** `crates/loeres/src/access/tests.rs` computes
  `(N as f64) * f64::EPSILON * 1.0` then `.sqrt()`, which is `√(n·ε·max)`. **The documented bound
  is `√(n·ε)·max`.** They coincide only at `max|Qᵢᵢ| = 1`, which is what the test uses, so the
  test cannot distinguish the formula it means from the formula it wrote. This is the class the
  project has already named: a fixture at `M = 1` hides a formulation error.
- **N2** - the fixture header prints the band and `d₁·d₂` as two figures that are **identically
  equal by construction** (`d₂ = −2ε` makes `d₁·d₂ = −tolerance` exactly), inviting a reader to
  conclude the fixture sits on the acceptance boundary. It does not: the margin is ~120x.
- **N3** - "there is no single 'the' f64 determinant" conflates the **exact** determinant of the
  stored matrix, which is unique at `−1/70368744177664`, with the plural set of computed
  approximations.

## 2. What this RFC does

### 2.1 S1 - delete the sentence

Remove the "releases distributed and never published" sentence from `package.rs`, and with it the
now-unused `unpublished_released_count` **if and only if** no other caller remains — the owner's
standing rule is that unused code is removed, never `#[allow(dead_code)]`-ed. The implementer must
**measure** whether a caller remains rather than assume; if one does, the function stays and only
the sentence goes.

Add an assertion that the rendered page body contains no release-count claim, so the sentence
cannot return without a test failing. A deletion with no guard is a deletion that comes back.

### 2.2 S2 - move the assertion into the run path

Move the symmetry-coverage implication into `conformance`'s `run()` so the gate asserts it. Cost
is measured at ~1% of a 250 ms gate (facts 4-6). The assertion must keep failing **by fixture
name**, which is what makes it diagnostic rather than a boolean.

### 2.3 S3 - assert that a table renders what it says

In `doc_currency`, reusing `link_audit::collect_md` (fact 9), assert for every markdown file that
each table row's unescaped-bar cell count equals its header's. Required properties, each a
consequence of something already measured:

1. **Count unescaped bars only.** `\|` is one cell wall, not two. A naive `split('\|')` miscounts;
   `0.27.0` shipped that mistake twice in one afternoon.
2. **Do not mask code spans** (fact 11). A bar inside backticks still splits a cell. Reusing
   `mask_code_spans` here would make the check pass on the exact defect that motivated it.
3. **Identify a header as the row preceding a separator**, per table, not per file. A file with
   several tables must not compare one table's rows against another's header.
4. **Report the file, the line, expected and actual counts, and the row text.** The 0.27.0 index
   defect was invisible precisely because the dropped content left no trace.
5. **The detector must be proved to fire before a clean result is believed.** A test with a
   deliberately malformed row, asserting a finding, is required — the project's standing rule after
   two vacuous checks in `0.27.0`, and the reason fact 7 says "zero false positives" rather than
   "found nothing".

### 2.4 S4 - the three corrections

Fix N1's formula to `(n·ε).sqrt() * max`, **and give the test a `max|Qᵢᵢ| ≠ 1` case**, since
otherwise the corrected formula is still untested. Fix N2's header with one clause naming the
coincidence as an artifact and stating the ~120x margin. Fix N3's sentence to distinguish the
exact determinant from the computed set.

## 3. The open decision, which is the owner's

**Three of the five S3 sites are in `rfcs/done/`**, and
`rfcs/done/000-rfc-lifecycle-policy.md:235` says: *"An RFC in `done/` is never amended in place —
it is superseded by a new RFC."* RFC 025 restates it and `check-rfcs` enforces its accountability
half.

S3 **cannot land** until this is resolved, because the new assertion fails on those three files.
That coupling is real, not rhetorical.

| Option | What it costs | What it buys |
|---|---|---|
| **A. Escape the bars in the three `done/` files** | A precedent that `done/` bytes may change for non-semantic repair. Precedents erode; the next caller of this precedent will argue a wording fix is also non-semantic | Three frozen records render what their text already says. No exemption list. S3 lands clean |
| **B. Exempt `done/` from S3** | Three design records permanently display less than they contain — including RFC 061, the governing document for the PSD check just published — and a standing exemption, which is the debt shape the owner's philosophy rejects | The lifecycle rule stays absolute, with no judgement call about what counts as semantic |
| **C. Supersede them** | Three new RFCs whose entire content is "the table in RFC 00N renders wrong". Ceremony far exceeding the defect; the owner withdrew a tag rather than accept comparable ceremony once already | Literal compliance with 000:235 by its own stated remedy |

**My recommendation is A, and I want to be precise about why it is not simply rule-breaking.**
000:235 forbids *amending* — changing what an RFC says. Escaping a bar changes no claim: the source
text is already correct and complete, and it is the **renderer** that drops content. The edit makes
the display match bytes that are not themselves in question, which is nearer to fixing a mojibake
than to amending a design. Fact 12 records that no gate disagrees.

But 000:235 is the owner's rule, its wording is absolute, and I am not entitled to narrow it by
interpretation. **A is not authorized by this RFC.** S1, S2 and S4 are; S3's implementation waits
on the owner's answer, and `0.27.1` can cut without S3 if the answer is slow.

## 4. Non-goals

- **No public API change.** This is a patch; `check-public-api`'s surface must be byte-identical.
- **No new gate.** S3 extends `doc-currency` (fact 10). The suite stays at **20 named gates**.
- **No hand edit of `0.27.0`'s live release page.** It is true as rendered (fact 3). Editing a
  published artifact is outward-facing and the owner's call, and there is nothing to fix.
- **No fix for the 341-item public-API gap** (`0.27.1` scope §2.1): excluded there for nightly
  coupling, still excluded.
- **No `watch-runs` change** (scope §2.2): the commit-index lag fails safe and its distribution is
  unmeasured.
- **No markdown linter dependency.** S3 is one assertion over a traversal that exists, in a crate
  that does not ship.
- **S3 does not check inline markup.** It asserts a row has the cells it claims and nothing more.
  §0.1 records a real defect with correct cell counts that S3 would pass. Widening it to validate
  code spans, emphasis or link syntax is a linter, which the previous non-goal declines; the
  exposure is accepted and written down rather than left to be discovered.

## 5. Freeze measurements

None open. §5 of the scope document left two and both are closed in §0 (facts 4-6 and 7-8). This
RFC is frozen with **no measurement outstanding**, which RFC 058 could not claim at freeze.

## 6. Implementation handoff

To be written against this RFC once the owner answers §3. Order: **S1 → S2 → S4 → S3**, with S3
last because it is the only slice gated on a decision, and S1 first because it is the one with a
user-visible consequence if the next release waits.
