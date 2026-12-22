# Implementation handoff — RFC 075

**Architect, 2026-12-22.** Design frozen 2026-12-22, Amendment 1 the same day.
**RFC:** `rfcs/accepted/075-what-a-version-number-says-and-what-holds-us-to-it.md`.
**Base:** `31c29b6`. **Tree declares `0.33.0`.**

**Six mechanisms, S1-S6, then S7's proofs.** Every check lives **inside an existing gate**: §4.1 in
`release-gate`, the rest in `doc-currency`. **The gate count stays 21** — `cargo xtask check` must
still print 21 summary lines when you are done, and that is a check on your work, not a hope.

## 0. Three constraints before any code

**0.1 — Nothing you write may contain a `path:line` citation if it lands in a document RFC 074 put in
scope**: `docs/src`, `docs/specs`, `rfcs/accepted`, `ROADMAP.md`, `README.md`,
`rfcs/deferral-register.md`, `rfcs/destination-sequence.md`, and the **unreleased** `CHANGELOG.md`
entry. Cite a section or a symbol. If a line number is genuinely needed, it goes in
`CITATION_FORM_REGISTRY` with a written reason — never as a bare exception.

**0.2 — Prove each check fires before trusting a clean result.** A new check that passes on a tree
with no defect has demonstrated nothing. For each of S1-S6, construct the defect, show the gate's
**real exit status** is non-zero and the finding names the right site, then restore and show the
tree is byte-identical. **Read exit status directly**; never infer it from a printed line, and never
through a pipe — `$?` after a pipe is the last command's.

**0.3 — Two shell traps this project has paid for.** `grep -c` **exits 1 when the count is zero**, so
it short-circuits `&&` chains and reads as failure. And **zsh does not word-split**: an unquoted
`$var` is one word, so a loop over a variable holding several arguments silently does nothing. Run
multi-argument commands literally, one per line.

## 1. S1 — §4.1, the version event (in `release-gate`)

**`release-gate` refuses a candidate tag whose `crates/` diff against the previous tag is empty.**

- The previous tag is the **newest existing tag in version order**, not `git describe` on the
  candidate — at candidate time the candidate's tag does not exist yet. **No code in
  `release_gate.rs` derives a newest tag today**; this adds that.
- The predicate is `git diff --name-only <previous tag>..HEAD -- crates/` being empty.
- **No override, per §4.1.** Under §9's absolute decision an escape hatch would exist only to permit
  what the RFC removes.
- `release_gate::git_output` already exists and is `pub(crate)`. Use it rather than a second way to
  call git.

**The environment hazard, already measured — do not re-derive it, but do re-verify it.** This gate
reads **tags**, and a checkout without tags makes `git tag` succeed empty, which is how `main` went
red earlier today with 64 false findings. **Verified at this base:** `release.yml` carries
`fetch-depth: 0`, and `release-page.yml` has **no checkout at all** — its two `release-gate`
mentions are comments — so it runs no gate. **Confirm both before you rely on them**, and if you add
any workflow path that reaches this gate, it needs `fetch-depth: 0`.

**Edge case you must decide and record:** the first tag in a repository has no previous tag. State
what the predicate does then and why; do not leave it to a `None` that silently passes.

## 2. S2 — §4.2, the publication claim

**A current-facing statement naming the newest *published* version must agree with the clause
`is_published` reads.** The changelog's publication clause is already the single source of truth.

The defect this prevents: the architect read `docs/src/specifications.md`'s release **table**, which
lists releases and not publications, and reported `0.30.2` as published. Its status line says
otherwise. **Nine entries carry `not published to crates.io`.**

**The final `"; "`-separated clause is what decides**, never a substring — `not published to
crates.io` contains `published to crates.io`.

## 3. S3 — §4.3, the cut trigger

**While an unreleased `CHANGELOG.md` entry exists, the newest `rfcs/handoffs/post-*-scope/`
scope document must state a cut trigger as a condition.**

A date or an interval is **not** an acceptable value: the owner has ruled that a *"'daily'-like
datetime window is useless for this project"*. The check asserts a trigger is stated; it cannot
judge whether the condition is a good one, and must not pretend to.

The precedent for the shape is the existing cycle check, which derives the cycle from the newest
`post-*-scope` directory. Reuse that derivation rather than writing a second one.

## 4. S4 — §4.4, the amendment ordinal

**An `Amendment N` claim about a numbered RFC is compared against that RFC's own amendment headings
and its Status line.** Ordinals only.

**§5 is explicit that a gate cannot compare prose against prose.** Do not extend this to a row's
summary of an RFC's argument, and do not report a finding that implies you have.

## 5. S5 — §4.6, an index row's table

**A row's table must agree with its own link directory**: `proposed/` in the proposed table,
`accepted/` in the accepted table, `done/` in the done table, `archive/` in the archived table.

`check_readme_index` already parses the link. The headings are already the document's structure. **No
new input is read** — if your implementation needs to read something new, stop and say so.

**This defect occurred during RFC 075's own acceptance:** the row moved from the proposed table into
the **done** table, and `check-rfcs` and `cargo xtask check` both passed at real exit `0`. Use that as
your first mutation in S7.

## 6. S6 — §4.5, the quoted clauses

**`docs/src/development.md`'s *"What each position means"* gains Semantic Versioning 2.0.0 §6 and §4
quoted verbatim, including §6's `x > 0` scoping, and a check asserts those quotations are present and
exact.**

The exact text to carry:

- §6: *"Patch version Z (x.y.Z | x > 0) MUST be incremented if only backward compatible bug fixes are
  introduced. A bug fix is defined as an internal change that fixes incorrect behavior."*
- §4: *"Major version zero (0.y.z) is for initial development. Anything MAY change at any time."*

**The `x > 0` scoping is the point.** An architect answered this project's version question from
memory three times and was wrong each time; the first correction then **overstated** it as a rule
violation, which §6's scoping refutes because this project is `0.33.0` and `x = 0`. The quotation
exists so the next reader meets the scoping without remembering it.

**§4.5 is the weak member and the RFC says so.** Do not describe it in code comments or findings as
though it enforced judgement.

## 7. S7 — proofs, after the gate passes and not before

1. **Six mutation proofs, one per mechanism**, each in isolation: construct the defect, real exit
   non-zero, the finding names the right site, restore, tree byte-identical (`diff`-confirmed, not
   assumed).
2. **Scope proof for §4.6 and §4.4**: a correct row and a correct ordinal must produce **zero**
   findings, so the checks are shown to discriminate rather than to fire always.
3. **S1 in both directions**: a candidate with a `crates/` change passes; one without is refused.
   Tested retrospectively by the architect, `0.31.0` through `0.32.1` allowed and `0.32.2` refused —
   **reproduce that, do not take it from here.**
4. **Unit tests** for each predicate as a pure function, including S1's first-tag edge case.
5. **Full battery**: `cargo xtask check` real exit `0` with **21** summary lines, `cargo test
   --workspace --all-features`, `fmt`, `clippy --all-targets --all-features -D warnings`, and `D12`
   and `D13` re-measured.

## 8. What must not change

- **No record** — nothing under `rfcs/handoffs/`, `rfcs/done/`, `rfcs/archive/`, and **no released
  `CHANGELOG.md` entry**, `0.32.2`'s included. Its residual exposure is recorded in RFC 075 §9.8 and
  is deliberately left as it is.
- **No new gate.** 21 before, 21 after.
- **No weakening of any predicate** and no per-file exemption to make a tree pass.
- **No tag, no publication, no version bump.** The tree declares `0.33.0` already, and **§8.1 of the
  RFC decides that §4.1 does not ship in the release it governs** — it lands on `main` and first
  governs the next cut.
- **`0.32.2` is not touched.** Not its tag, not its page, not its entry.

## 9. If a step's result disagrees with this handoff

**Say so and stop.** A handoff's steps are claims too. This cycle alone, two of the architect's were
wrong — an amendment ordinal taken from the wrong row, and a finding count that omitted the RFC's own
text — and both were caught by the implementer measuring rather than complying.
