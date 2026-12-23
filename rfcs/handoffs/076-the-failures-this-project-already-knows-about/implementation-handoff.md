# Implementation handoff — RFC 076

**Architect, 2026-12-23.** Design frozen 2026-12-23, Amendment 1 the same day.
**RFC:** `rfcs/accepted/076-the-failures-this-project-already-knows-about.md`.
**Philosophy test:** `rfcs/handoffs/076-the-failures-this-project-already-knows-about/philosophy-test.md`
— read it, because Amendment 1 exists only because of it and it states what the gate line must say.
**Base:** `92db5e6`. **Tree declares `0.33.0`; do not cut, do not tag.**

Two slices and their proofs. **The gate count stays 21** — this extends the existing `conformance`
gate, it does **not** add a new one.

## 0. Before any code

**0.1 — Prove each check fires before trusting a clean result**, as in RFC 075's handoff: construct
the defect, read the **real exit status** directly (never through a pipe, never inferred from a
printed line), confirm the finding names the right site, restore, and show the tree is byte-identical
by `diff`.

**0.2 — No `path:line` citation** in anything landing in a document RFC 074 put in scope.

**0.3 — `grep -c` exits 1 at a count of zero** and short-circuits an `&&` chain; **zsh does not
word-split**, so an unquoted `$var` holding several arguments is one word and the loop silently does
nothing.

## 1. S1 — pin the expected failures, per (fixture, category)

**The unit is the (fixture id, category) pair, not the fixture.** This is measured, not assumed:

| Fixture id | `status_match` | `solution_within_tolerance` | `feasibility_within_tolerance` |
|---|---|---|---|
| `qp-adv-parallel-angle-e0p001-001` | pass | **FAIL** | **FAIL** |
| `qp-adv-parallel-angle-e0p002-001` | pass | **FAIL** | **FAIL** |
| `qp-adv-parallel-angle-e0p004-001` | pass | **FAIL** | **FAIL** |
| `qp-adv-parallel-angle-e0p005-001` | pass | **FAIL** | **FAIL** |
| `qp-adv-parallel-angle-e0p01-001` | pass | pass | **FAIL** |

**Nine pinned pairs: five feasibility, four solution.** `e0p01` is the reason a per-fixture pin would
be wrong — it returns a solution **within tolerance of the exact optimum** that is nonetheless **not
feasible within tolerance**. Pin it per fixture and that category could start failing with nothing to
notice.

**Suite totals at this base**, for your own cross-check: `status_match` 31 passed / 0 failed;
`solution_within_tolerance` 24 passed / 4 failed / 3 not-applicable; `feasibility_within_tolerance`
26 passed / 5 failed. Real exit **1**.

**The pin refuses a difference in either direction.** A new failing pair fails the gate. **An
unexpected pass fails it too** — that is deliberate, per RFC 076 §4: a kernel improvement must narrow
the pin under review rather than let it drift. Say so in the finding text, so whoever hits it knows
it is good news and what to do.

**Do not soften a fixture, a tolerance or a reference to make anything pass.** The corpus README
forbids it in terms, and the expected values come from an exact rational active-set reference, never
from a kernel.

## 2. S2 — run the suite in `cargo xtask check`, and say so in the gate line

**The adversarial suite runs inside `cargo xtask check`.** Pinned pairs do not fail the gate; the
gate line names them in **this project's existing qualified-pass form**, not a bare `PASS`. The
precedent to copy is `review-evidence`, which prints `PASS (2 near-miss)` today.

**This is the whole point of Amendment 1 and the one thing not to get wrong.** A bare `PASS` would
reintroduce the defect the amendment removed: a maintainer reading a green `check` would conclude the
nearly-parallel geometry works. The gate line must state the gap.

**The extended suite stays reported, not enforced.** It has no pinned failures to hold, so running it
in `check` buys nothing. Change nothing about it.

**Measured cost, so you can confirm you have not made it worse: the adversarial suite takes about 12
seconds**, against the smoke suite's 1 second for a comparable fixture count — the hard geometry
drives the solvers to their iteration caps. If your wiring makes `check` materially slower than that
increment, something is running twice.

**Check that it is not running twice.** `conformance` already runs smoke in `check`; adding
adversarial must not re-run smoke.

## 3. S3 — proofs

1. **The pin fires on a new failure:** make a sixth pair fail — the cheapest honest way is to tighten
   one pinned fixture's tolerance in a scratch copy, not to edit the corpus — real exit non-zero,
   finding names the pair. Restore, `diff`-confirm.
2. **The pin fires on an unexpected pass:** remove one pair from the pinned set so a real failure is
   unexpected, and separately confirm the opposite direction — a pinned pair that starts passing is
   refused. Both are findings; show each.
3. **Scope:** the other 26 adversarial fixtures and all 28 smoke fixtures produce **zero** findings,
   so the pin discriminates rather than firing always.
4. **The gate line:** show the actual text `cargo xtask check` prints for `conformance`, and that it
   names the pinned count. A screenshot of a passing run is not a proof; paste the line.
5. **Gate count:** `cargo xtask check` still prints **21** gate lines.
6. **Full battery:** `cargo xtask check` real exit 0, `cargo test --workspace --all-features`, `fmt`,
   `clippy --workspace --all-targets --all-features -- -D warnings`, and `D12` and `D13` re-measured.
   **Measure `D12` in characters, not bytes** — this file is full of em dashes and `awk 'length>98'`
   counts bytes, which produced a false 197 against the real 19 during the architect's own work.

## 4. What must not change

- **No record** — nothing under `rfcs/handoffs/`, `rfcs/done/`, `rfcs/archive/`, and **no released
  `CHANGELOG.md` entry**. The unreleased `0.33.0` entry is the one you add to.
- **No new gate.** 21 before, 21 after.
- **No kernel change.** RFC 076 §8.2 decides the five are pinned, not fixed: the threshold is a
  conditioning limit of the geometry, and filing it as a bug would schedule work against mathematics.
- **No change to RFC 013's two placeholder categories.** Both premises were re-verified at `0.33.0`
  and hold; §8.1 keeps them.
- **No tag, no publication, no version bump.** Per `T3`, `0.33.0` is cut on the first tracked change
  under `crates/` — and this work touches none, so it does not trigger a cut.

## 5. If a step's result disagrees with this handoff

**Say so and stop.** A handoff's steps are claims too. In the last cycle the architect's own handoff
carried a wrong amendment ordinal and a finding count that omitted the RFC's own text, and both were
caught by the implementer measuring instead of complying. In this one, the architect's first two
readings of this very suite were wrong — a corpus undercounted by extension filter, and a `D12`
figure measured in bytes.
