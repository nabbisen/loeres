# RFC 063 - Claims Held Where They Are Made

**Status.** Implemented (v0.27.1). Amendments 1-3 were made while Accepted, under RFC 000's in-place-amendment rule.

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

## 0.1 Amendment 1 (2026-12-05)

**§3's decision point is struck. It should never have been one, and the owner said so.**

Asked what the decision was *for* — "Any issue, concern or risk?" — I measured the render
behaviour I had been describing from the GFM spec, and found two distinct failure modes where §1.3
had implied one:

| Mode | Shape | Renders |
|---|---|---|
| **A** | header cell count ≠ delimiter cell count | **no table at all** — a paragraph of literal pipes |
| **B** | a body row has more cells than the header | table renders, row **cut mid-content** |

Measured through `mdbook` (the renderer this repository ships its book with), not reasoned from the
spec. `docs/src/effectiveness.md:86`, `rfcs/done/034:181` and `rfcs/done/061:124` are mode A;
`rfcs/done/006:253` and `061/corrections-handoff.md:80` are mode B, where `done/006`'s row loses
the convergence criterion mid-expression — `Convergence on iterate change, \`max_i` and the
`<= tolerance` is gone.

**What this changed.** One site is user-facing: `docs/src/effectiveness.md` is a published book
page, and the accuracy table backing this project's own effectiveness claims renders as a line of
pipes. **It needs no decision**, is not in `done/`, and A1.3 fixes it. The three `done/` sites reach
no user, no shipped artifact and no gate.

**A1.1 The resolution, which needs no rule narrowed.** S3 is scoped to **current-facing** markdown,
excluding `rfcs/done/`. This is the check's natural domain rather than an exemption: `doc-currency`
asserts that current documents are current, and a frozen historical record makes no claim about the
present. The precedent cuts this way rather than against it — `doc_currency.rs:1922-1923`
deliberately **includes** `done/` for phase references, because a phase reference claims something
must exist *now*, and exempting `done/` would have exempted the citations that motivated RFC 053. A
table's own rendering claims nothing about now. **Different axis**, so including `done/` there does
not oblige including it here.

`rfcs/done/000-rfc-lifecycle-policy.md:235` is therefore untouched, un-narrowed and uninterpreted,
and §3's options A, B and C are all withdrawn.

**A1.2 The residual risk, stated rather than dissolved.** Three `done/` tables stay degraded on
GitHub, and the sharpest case is `done/061`: its destroyed table is the simulation evidence for why
the struck predicate was rejected — the justification for what `0.27.0` shipped. The mitigation is
that §0.1 now records all five sites **with their correct notation spelled out**, so the content is
recoverable from a tracked file. Escaping those bars stays available as a later owner decision; this
scoping does not foreclose it.

**A1.3 S3's in-scope fixes.** Two sites are in scope and are fixed by S3 in the same slice as the
assertion, because the assertion fails until they are: `docs/src/effectiveness.md:86` (mode A,
user-facing, the reason this amendment exists) and
`rfcs/handoffs/061-…/corrections-handoff.md:80` (mode B). A handoff is historical but is **not** an
RFC in `done/`, so 000:235 does not reach it.

**A1.4 The error worth recording, which is mine.** I parked a question answerable from the source
and asked the owner to interpret his own rule, when the charter of the gate I was specifying
already answered it. **This is the second time in this release cycle** — `0.27.0` §6.1 recorded the
first. The pattern both times: I reached for the owner's authority where a measurement or a doc
comment was sufficient. The owner's reply, "Understood. Fix it. Then proceed.", treats the
escalation as the defect, which is the correct reading.

S1, S2, S3 and S4 are now **all** authorized, and the implementation handoff is unblocked in full.

## 0.2 Amendment 2 (2026-12-06) — fact 7 was measured with too weak an instrument

**Implementation was authorized on 2026-12-06 ("Authorized."). Re-running the detector before
handing off falsified two of §0's own figures.** The scratchpad copy had been cleared overnight, so
it was rebuilt — and rebuilt to A1's specification, which §1 item 6 requires: it now flags **mode
A**, a header whose cell count disagrees with its delimiter row, as its own finding. The original
did not. The corrected measurement:

| | Fact 7 said | Actually |
|---|---|---|
| Files | 5 | **6** |
| Distinct defect sites | 5 | **6** |
| Rows reported | 14 | **5 findings**, one per cause |

**A2.1 A sixth site, missed entirely, and in scope.**
`rfcs/handoffs/044-a-frac-bits-a-caller-cannot-get-wrong/implementation-handoff.md:168` holds
`⇒ \`max|λ|\`` in an indented table's header — mode A, so **the whole table is destroyed**, and it
is a handoff rather than an RFC in `done/`, so A1.1's scoping puts it **in scope**. Fixed in this
commit. Fact 3 and the handoff's fact 4 are corrected accordingly.

**A2.2 `rfcs/done/061` has two sites, not one.** §0.1 named only the header. The second is
`:239`, a mode-B row: `| A2.2's \`dᵢ ≥ −(n·ε·max|Qᵢᵢ|)\` | **ACCEPT** |`, 4 cells against a
2-cell header, so its verdict column is cut. It remains out of scope under A1.1.

**A2.3 §0.1's line number for `done/061` was wrong: the header is at `:123`, not `:124`.** The old
detector reported the *rows downstream* of the bad header (`:125`-`:127`) and not the header
itself, which is also why fact 7's row count was inflated — 7 of the 14 were `done/034`'s single
header defect counted once per following row. One finding per cause is the correct behaviour, and
architect review 123 F1 already established it in this repository when a stray numeral produced
994 individually-true findings for one cause.

**A2.4 What this does and does not change.** No conclusion moves: the defect class, A1.1's
scoping, the user-facing site and the resolution all stand. What moves is the arithmetic in a fact
table the implementer was told to rely on — which is the failure mode
`release-0.27.0/cut-plan.md` §6.1 recorded, now caught before handoff rather than after. **The
lesson is about the instrument, not the firing:** the original detector was proved to fire and its
positives were all genuine, yet its *scope* silently excluded mode A, so its clean verdict on 198
files was weaker than it read. A detector that is proved to fire can still be proved to fire on the
wrong class.

**A2.6 The detector does produce one class of false positive, and the specification's own example
produced it.** Fact 7's "zero detector false positives" held for the 203-file scan but is **not a
property of the check**: applying it to the implementation handoff flagged two rows inside §5.1's
fenced example vectors. GFM renders no table inside a fence, so both were false. S3's specification
gains a seventh requirement — **skip fenced code blocks** — and the handoff records that the only
false positive ever observed came from a document *showing* an example table, which any
documentation-currency check will meet. This is the third defect found by applying the check to the
document that specifies it; the first two are in §0.1 and A2.1.

**A2.5 Fact 4 holds again at this commit**, re-measured after A2.1's fix: exactly **3** malformed
files, all in `rfcs/done/`, which A1.1 scopes out.

## 0.3 Amendment 3 (2026-12-06) — architect review 150's findings, in tracked form

**RFC 063's implementation is accepted at `44cb87a` by architect review 150 (Go).** Every one of
the report's eight proofs was re-measured rather than read and all held: 818 workspace tests
(132/22/23/146/84/411), 21 PASS at `rc=0`, `fmt` and `clippy -D warnings` clean, and all of S4's
arithmetic exact to the printed digit — N1's crossover `2.580956827951785e-4` at `n = 3`,
`max|Qᵢᵢ| = 10000`; N2's identity `d₁·d₂ = −tolerance` bit-for-bit with margin exactly
`120.33333333333333`; N3's exact determinant `−1/70368744177664 = −2⁻⁴⁶`. A second, independently
rebuilt detector reports the same four findings at the same four lines and modes as the Rust one.

**A3.1 Why these findings are written here and not only in the review.** Review 150 lives at
`.git-exclude/reviewed/150-rfc063-implementation-architect-review-2026-12-06.md`, which
`.gitignore:24` excludes. **163 review documents exist on the architect's disk; 0 are tracked; 150
index rows name them.** The corpus being private is deliberate (RFC 020 §11.1: historical/private
review input, not a public normative source), and the obligation that creates is that *actionable*
findings must be migrated into a tracked document or they reach nobody. Review 149's N1-N3 became
§1.4 and §2.4 of this RFC, which is why they were implemented; review 150's equally need a tracked
home. **Recorded at the owner's prompting**, who asked whether project members could be confused in
future — they could, and the three items below are the ones that would have been lost.

**A3.2 Owed: S2's new detector has no proof that it fires.** `symmetry_coverage_mismatches()`
(`xtask/src/checks/conformance.rs:66`) is correctly ANDed into the verdict at `:55`, and its test
asserts `visited == 52` before asserting emptiness — a non-vacuity guard better than S3's. But
**neither of its two tests feeds it a violation.** An inverted comparison would be caught (all 52
would mismatch); a body that never pushes would not, and the gate would print `[conformance] PASS`
as evidence of nothing. The invariant is still double-held by the surviving `#[cfg(test)]`
per-fixture `assert_eq!`, so a real corpus violation still fails `cargo test` — the unproven thing
is the **gate path**, which is the entire point of S2. **This is RFC 062's subject recurring inside
RFC 063's S2**, the irony §1.2 names. Fix, for the next slice touching that file: extract the
per-fixture comparison into a pure function of `(uses_general_objective_form, symmetry_coverage_of)`
and assert all four combinations, two of which must yield a finding. `table_findings_in` is already
factored that way, which is why S3 *could* be proved to fire.

**A3.3 Owed: S3's real-tree test asserts emptiness without asserting coverage.**
`the_real_current_facing_tree_has_no_malformed_table` (`xtask/src/checks/doc_currency.rs:4409`)
resolves the root correctly and asserts `findings.is_empty()`, but never asserts a file was
visited — the failure its own doc comment exists to rule out, and the one it first shipped with. It
is protected **indirectly**, by the sibling `rfcs_done_still_holds_exactly_the_four_known_findings`
asserting 4 findings from the same root derivation; that coupling is real but undocumented, and
rescoping the sibling would silently remove the guard. Fix: assert a positive scanned-file count,
the way S2's test already does. Measured 2026-12-06: **143** current-facing markdown files, **62**
under `rfcs/done/`, **205** total, which equals `git ls-files '*.md'` exactly — the scan's coverage
is the tracked set, with no untracked exposure.

**A3.4 Owed, and it ships: one word in a packaged fixture header.**
`conformance/smoke/qp-linear-2d-psd-singular-negative-pivot-001.toml`'s new N2 block says *"the
actual acceptance comparison is on d2 alone against -tolerance"*. `require_positive_semidefinite`
tests **every** pivot against `-tolerance`; `d₂` is merely the binding one for this instance. The
sentence is defensible as "the comparison that decides this fixture" but reads as a claim about the
predicate's shape. **This is the A6.4 class** — a loose phrase transcribed into a fixture header,
where RFC 058 A6.4's became false about a specific `Q`. The error here is far smaller and the
phrasing is the implementer's own, but the file is packaged in a published crate. "on `d₂` alone"
→ "decided by `d₂` here" closes it.

**A3.5 Not owed, recorded so they are decisions.** `table_row_cells` strips a trailing `|`
without checking whether it is escaped, so a row ending `\|` with no delimiter would mis-split —
no effect on this tree, and such a row is malformed markdown regardless. The review report's
"over 100x" is exactly `√max = 100` by construction, report-only. Neither is worth a commit.

**A3.6 One finding is the architect's own.** `doc_currency.rs:1790`, documenting the still-live
`newest_published_version`, says *"five of this project's own releases were distributed and never
published."* True as measured today, and **the same hardcoded count, with the same staleness
property, that S1 just deleted from the release page for being unholdable.** It goes false at the
next release distributed and not published. No gate holds it; it is an internal comment in a
`publish = false` crate and reaches no user. §2.1 scoped S1 to the page renderer and never asked
for a sweep, so the implementer correctly did not widen scope — the omission is the architect's.
The honest fix is to delete the clause, not to update the number (RFC 048 S1's remedy).

**A3.7 What review 150 did not find.** Nothing in §0's fact table was falsified, including fact 4,
which Amendment 2 had already corrected once. That is a property of A2 having been forced to
re-measure it rather than of the table having been right at freeze, and it is the first slice this
cycle where re-measurement falsified nothing of the architect's.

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
| 7 | **6 unescaped-bar sites across 6 files**, with **no false positive in that scan** (but see A2.6 — fenced example tables are a real false-positive class the scan happened not to contain). Corrected by Amendment 2; as frozen this row said 14 rows across 5 files, which counted rows downstream of a bad header and missed mode A entirely | detector, all 203 tracked `.md` |
| 8 | Of 203 tracked `.md`, **145 contain a table row**, so the check has real coverage rather than scanning mostly prose | `grep -qE '^\|'` per file |
| 9 | `link_audit::collect_md` (`xtask/src/checks/link_audit.rs:110`) already walks markdown, skipping `.git`, `.git-exclude` and `target`; `doc_currency.rs:2161` already calls it | read |
| 10 | So S3 needs **no new gate and no new traversal** | 9 |
| 11 | `mask_code_spans` must **not** be reused by S3: a bar inside a code span still splits a GFM table cell, so masking code spans would hide the real defect | RFC 061's own index row, 0.27.0 |
| 12 | No gate would object to editing a `done/` RFC: `check-rfcs` inspects amendment **headings** only, and escaping a bar adds none | `check_rfcs.rs`, read |

### 0.1 The six defect sites

**Corrected by Amendment 2**: six sites across six files, not five across five, and
`done/061`'s header is at `:123`. Statuses are as of 2026-12-06.

| Site | Kind | What renders |
|---|---|---|
| `docs/src/effectiveness.md:86` | **header** holding `largest \|solver iterate − exact optimum\|` | mode A in a **user-facing book page** — rendered as a paragraph of literal pipes. **Fixed 2026-12-05**, render-verified |
| `rfcs/done/006-deterministic-solver-kernel.md:253` | row `max_i \|x_next[i] - x[i]\|` | mode B: cut mid-expression, losing `<= tolerance`. Out of scope (A1.1) |
| `rfcs/done/034-infeasibility-detection.md:181` | **header** holding `max\|λ\|` and `max\|Δλ\|` | mode A: whole table destroyed. Out of scope (A1.1) |
| `rfcs/done/061-a-precondition-a-stranger-cannot-violate-silently.md:123` | **header** holding `-ε·maxᵢ\|Qᵢᵢ\|` | mode A: 7 cells against a 5-cell delimiter — **whole table destroyed**. Out of scope (A1.1) |
| `rfcs/handoffs/061-…/corrections-handoff.md:80` | row holding `tolerance · max\|Qᵢᵢ\|` | mode B. **Fixed 2026-12-05.** Its `:16` holds the same notation in a list item and is **correct unescaped** |
| `rfcs/done/061-…:239` | row holding `dᵢ ≥ −(n·ε·max\|Qᵢᵢ\|)` | mode B, **found only by Amendment 2's detector**: 4 cells against 2, verdict column cut. Out of scope (A1.1) |
| `rfcs/handoffs/044-a-frac-bits-a-caller-cannot-get-wrong/implementation-handoff.md:168` | **header** holding `⇒ max\|λ\|` in an indented table | mode A, whole table destroyed. **Missed by the original detector**; in scope, **fixed 2026-12-06** |

Four are the architect's own (`061` three times counting `:239`, and `034`'s header predates but was cited in 061's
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

## 3. Scope: current-facing markdown

**Superseded by Amendment 1, which struck this section's decision point.** S3 asserts over
current-facing markdown and excludes `rfcs/done/`, on the reasoning in A1.1: `doc-currency`'s
charter is currency, and a frozen record makes no claim about the present. The two in-scope defect
sites are fixed by S3 itself (A1.3). `rfcs/done/000-rfc-lifecycle-policy.md:235` is untouched and
unnarrowed, and nothing here awaits an owner decision.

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

`rfcs/handoffs/063-claims-held-where-they-are-made/implementation-handoff.md`. Order:
**S3 → S1 → S2 → S4**, revised by Amendment 1. S3 is now **first**, not last: it is no longer
gated on a decision, and it is the only slice with a defect already live on a published page
(`docs/src/effectiveness.md`, A1.3). S1 follows because its consequence arrives at the next
release that waits before publishing. S2 and S4 are internal and last.
