# Release `0.27.0` — scope and decision points

**Author tier.** `architect`. **Date:** 2026-12-05. **Status.** Awaiting owner decisions at §4.
**Requested.** *"Scope 0.27 carefully with my fundamental philosophy kept in mind."*

**Nothing here is authorized.** `0.26.0` is released and published; the tree is at `0.26.1`
(`rfcs/handoffs/release-0.26.0/cut-plan.md` §7.1 is closed).

## 0. The philosophy, applied as a test rather than quoted

The owner's standing objective: **finally clean, safe and secure, robust and sophisticated**, and
**APIs and UI/UX such that users are not confused or misled**. Used here as four tests each
candidate must pass, and it **cuts against two candidates**, which is the point of applying it
rather than citing it:

- It **admits** PSD (§1.1) on *safe and secure*, over a real objection from *not confusing*.
- It **admits** §1.2 and §1.3 on *robust* and *clean*, cheaply.
- It **rejects** a public-API snapshot in this release (§2.1) — the only sound mechanism costs a
  moving toolchain dependency, which fails *clean* worse than the gap fails *robust*.
- It **rejects** scope-by-accumulation: the long-parked set is not swept in because a release
  carrying everything cheap is not a careful release (§2.3).

## 1. Proposed scope

### 1.1 S1 — the PSD precondition *(the release's reason)*

**Fully scoped already** in `rfcs/handoffs/psd-precondition/scope-and-decision-points.md`; not
duplicated here. Four decisions stand at that file's §4 and this release's shape depends on them.

**Why it is the reason for a minor.** After `0.26.0`, symmetry is checked on request and **PSD is
checked nowhere**. A caller hands the solver a symmetric `Q` with a negative eigenvalue; the
problem has no minimum; the kernels iterate, hit a box face or the cap, and **return a confident
answer to a question with no answer**. RFC 047 §2.2 states the precondition and calls it
*unverified*, so nothing is being hidden — but a documented precondition that a stranger cannot be
stopped from violating is the weakest form of *safe and secure* available.

**The philosophy's objection, stated rather than waved past.** PSD needs a factorization, so it
needs `O(n²)` mutable scratch, which a `no_std` crate without an allocator cannot conjure. The
signature stops being a parallel of `require_symmetric(&M)` and gains a workspace parameter. **That
is a genuine *users-not-confused* cost**: one idea, two API shapes.

**Why safety wins here.** The confusion cost is **bounded and nameable** — one extra parameter, in
a crate that already has `WorkspaceTooSmall` and `MatrixAccessMut` for exactly this idiom. The
safety cost is **unbounded and silent** — a wrong answer with no diagnostic. And the alternative
that preserves the clean signature (a cheap sufficient test) was **measured** to refuse ordinary
correlation matrices, so it buys the clean API by making the library wrong for real problems. That
trade is the opposite of the owner's objective.

**This is also why PSD's decision 2 matters more than it looks.** Taking `ε` as a caller parameter
would be a second confusion cost *and* a safety hole — it lets a caller tune a bad problem into
acceptance. Naming `ε` normatively keeps one concept and one answer.

### 1.2 S2 — assertions that fire where they claim to

Five items, one theme, all small. Property **B** is *no claim without a gate*; each of these is a
gate or a test whose **name or PASS line claims more than it checks**.

| # | Site | What it claims vs. does | Source |
|---|---|---|---|
| 1 | `xtask/src/main.rs:14` `IMPLEMENTED`, used `:91` | the list and the dispatch `match` are not asserted symmetric, so one can gain a command the other lacks | RFC 059 deferred |
| 2 | `release_gate.rs:229` `workflow_files_are_required_inputs` | fires **only** under `release-gate`, never under `check`, so a developer's `check` passes on a tree it would refuse | review 142 §4.1 — **my placement** |
| 3 | `spec_keys.rs:189,198` S4's spec-vs-corpus tests | live in `#[cfg(test)]`, so **`[conformance] PASS` does not cover them** | review 143 §6.3 |
| 4 | `conformance.rs:1550` the corpus-wide symmetry test | its name says "has the symmetry coverage its objective form implies"; the body counts **forms** and never evaluates coverage | review 144 §6.1 |
| 5 | `constrained.rs` the `(false, true)` objective branch | general-form fixtures get length checks only; diagonal ones get `is_finite() && > 0` | review 144 §6.2 |

**Philosophy.** *Robust*, and directly property B: a `PASS` line that overstates its coverage is
the one defect class this project's whole machinery exists to prevent, and item 2 is **mine**.
Items 1-4 change no behaviour, only where an assertion runs and what its name says. Item 5 adds a
finiteness check; note the sugar rule does **not** generalise — a positive-definite `Q` may have
negative off-diagonals, so only the finiteness half transfers.

**Cost:** small, and no public API moves. **Risk:** item 3 may reveal that moving S4 into the gate
path lengthens `conformance`; measure before committing to it.

### 1.3 S3 — the document that lists the assertions is itself unasserted

`docs/src/documentation-convention.md:134-143` is a **ten-row table**, each row claiming a named
gate checks a named thing. **No gate reads that file** — it is outside `doc_currency.rs:20-28`'s
seven `APEX_DOCS`. Architect review 145 §3 found row `:137` had been false since RFC 060 S1 shipped,
with every gate green.

**The mechanism, and why a weak one is right here.** Prose cannot be machine-checked against
behaviour. What *can* be checked is a **citation**: each row names the source site that implements
its claim, and a gate asserts every citation resolves. That does not prove a row's wording is
accurate; it **fails when the underlying assertion is renamed, moved or deleted**, which is exactly
how `:137` went stale. Claiming more than that would repeat S2's defect in a new place.

**Philosophy.** *Clean*, and property **G** — property B turned on this project's own
current-facing documents. A document whose entire purpose is to enumerate the project's assertions
is the last place a silent falsehood should be able to live.

## 2. Deliberately excluded, with reasons

### 2.1 A public-API snapshot — **excluded, and this is the hard call**

**The gap is real and I have measured it** (architect review 143 §6.2 raised it). `public_api.rs` is a **token scan** —
`FORBIDDEN_PUBLIC_TOKENS`, `FORBIDDEN_ERROR_TOKENS` — not a record of the public surface. Across
the five published crates there are **~339 `pub` items** (`loeres` 112, `loeres-cluster` 138,
`loeres-device` 35, `loeres-backend-static` 31, `loeres-backend-std` 23) and **no gate enumerates
any of them**. `0.26.0` widened `loeres` by two symbols with all 21 gates green; it was correctly
released as a minor **by my judgement, not by any assertion**.

**Why it is excluded anyway.** The sound mechanism is a rustdoc-JSON snapshot, and I measured that
it is **nightly-only**:

```text
$ cargo +stable rustdoc -p loeres -- -Z unstable-options --output-format json
error: the option `Z` is only accepted on the nightly compiler
```

`rust-toolchain.toml` pins `channel = "stable"`. So this gate would introduce a **nightly
dependency** — a moving toolchain — into a project that pins `cargo-deny` by **verified SHA-256**
precisely to avoid moving tools (RFC 046). A source-level approximation in `xtask` avoids that but
cannot see through re-exports, generics and trait impls, so it would **claim to record the public
API while recording some of it** — S2's defect, newly minted, in the gate that guards semver.

**So the philosophy rejects both available mechanisms**, and the honest position is that this needs
a design before it needs a release. Carried as the **first open item after `0.27.0`**, not buried.

### 2.2 RFC 047 Phases IV-VI, and any front door

Unchanged non-goals. RFC 058 §6 settled "contract only, no front door" for `0.26.0` and nothing
since reopens it. PSD is deliberately scoped to **not** need one (§1.1).

### 2.3 The long-parked set

`release-0.26.0/cut-plan.md` §9 item 6 lists eleven items — the moving `channel = "stable"` pin,
branches with a required check, the deictic self-reference class, `T4`-`T7`'s definitional home,
`Carries RFCs` unverified, `CAPTURED_EXAMPLES`/`PUBLISHED_CRATES` completeness, the silent
`pre-push` hook, and the rest. **None is swept in.** Several are cheap, which is exactly the
temptation: a release that carries everything cheap is an accumulation, not a decision, and the
`0.26.0` cut has just demonstrated what happens when a plan carries lines nobody re-derived.

Two of them deserve naming as the strongest candidates for `0.27.1`: **the moving `stable` pin**,
which sits oddly beside RFC 046's SHA-pinned tools, and **`Carries RFCs` unverified**, which is
another property-B gap in the release table.

## 3. What this release does *not* change

- **No published crate's behaviour**, except PSD's new opt-in refusal. S2 and S3 are `xtask` and
  documentation; `xtask` is `publish = false`.
- **No kernel change.** PSD's check never runs inside a solve loop, exactly as `require_symmetric`
  does not.
- **The device path.** Per RFC 058 A4.3's measurement, an opt-in check the device path never calls
  contributes **zero bytes** to `device-size-reference`; headroom is 1081 bytes of an 11809 limit if
  that ever changes.

## 4. Decisions, each the owner's

> **AUTHORIZED 2026-12-05.** The owner authorized all four as recommended. Resolved:
> **(1)** PSD's four decisions as recommended — recorded against each one at
> `rfcs/handoffs/psd-precondition/scope-and-decision-points.md` §4; **(2) S2 rides along**;
> **(3) S3 rides along**, in §1.3's citation-resolving form and no stronger;
> **(4) the public-API snapshot stays excluded** — §2.1's exclusion is accepted, so it is **not**
> in `0.27.0` and remains the first open item after it.
>
> **Decision 4 was the one I offered to have overruled, and it was not.** The gap in §2.1 is
> therefore known, accepted and unguarded for at least one more release: no gate records a published
> crate's public surface, so the next minor's semver correctness again rests on review rather than
> on an assertion. That is the standing risk this authorization accepts, stated here so the next cut
> inherits it rather than rediscovering it.


1. **PSD's four decisions**, at `rfcs/handoffs/psd-precondition/scope-and-decision-points.md` §4.
   My recommendations there: **option B**, a **scaled tolerance with `ε` named normatively**,
   **amend RFC 047 §2.2 at implementation**, and **`0.27.0`**.
2. **Does S2 ride along?** Recommend **yes** — five small items, one theme, and item 2 is a defect
   of my own placement. **Semver 2.0.0** clause 7 — the external specification's MINOR
   clause, which ends "It MAY include patch level changes." — lets patch-level repairs ride
   a minor, and RFC 059:12 is this project's own precedent for doing so in `0.26.0`. It is not
   a project document: nothing under `docs/` defines a "clause 7".
3. **Does S3 ride along?** Recommend **yes**, in the citation-resolving form of §1.3 and no
   stronger.
4. **Is excluding the public-API snapshot (§2.1) accepted?** This is the one exclusion I would
   want overruled if the owner disagrees, because the gap is real and semver-relevant. Overruling it
   means accepting a nightly toolchain in CI, or accepting an approximate gate that names itself
   honestly as partial.

## 5. What I will measure before drafting any RFC

- **PSD:** `LDLᵗ` versus Cholesky for the `no_std` scalar family (`sqrt` avoidance), the value of
  `ε`, and the first singular-PSD fixture — the corpus has none, since `constrained.rs:470`
  requires `quadratic_diag > 0`.
- **S2 item 3:** whether moving S4 into the `conformance` run path measurably lengthens the gate.
- **S3:** whether all ten rows can carry a resolvable citation, or whether some claims have no
  single site — in which case the row, not the gate, is what needs rewriting.

## 6. Measured 2026-12-05, after authorization and before any RFC

### 6.1 S2 item 3 costs nothing measurable

`spec_keys.rs:143 corpus_keys()` re-reads the corpus itself — `fs::read_to_string` per fixture
across `smoke`, `extended` and `adversarial`. The whole corpus is **100K** (25 files in `smoke`), so
moving S4 into the `conformance` run path adds a tens-of-kilobytes read. **No measurable gate
cost**, and the §1.2 concern is withdrawn. Worth one note in the RFC: it re-reads rather than
sharing what `conformance` already parsed, which is fine at this size and would not be at ten times
it.

### 6.2 S3 is feasible — all ten rows resolve to a real site

Every row of `docs/src/documentation-convention.md:134-143` maps to a non-test function:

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

**No row needs rewriting**, which §5 raised as the alternative outcome. The citation-resolving gate
of §1.3 is implementable as specified.

**A caution for the handoff, from how this was measured.** My first pass searched for invented
names (`readme_quick_start`, `stale_release`, `captured_example`) and reported four rows with "NO
FUNCTION FOUND". All four exist under different names. **That near-miss would have become a false
claim in this file** had I not re-run it against the real inventory; the dev team should take the
table above as measured, and anything they cannot resolve as my error before it is the tree's.

### 6.3 `watch-runs` trusts one eventually-consistent index — measured, **not** `0.27.0` scope

Found while verifying `722b020` (review 149's own commit), so the measurement is incidental rather
than sought, and it is **one observation, from which no threshold should be derived**.

**What happened.** `cargo xtask watch-runs 722b020…` reported
`FAIL: the following expected workflow(s) never registered within 120s: msrv`, twice, minutes apart.
The `msrv` run existed throughout: `gh run list --workflow msrv.yml` returned run `47495406368`
with a `headSha` byte-identical to the commit. Timeline, measured:

| Time (UTC) | `gh run list --commit` | `gh run list --workflow msrv.yml` |
|---|---|---|
| `07:42:36` | run created (per the workflow index) | `msrv` queued |
| `07:44`–`07:48`, four checks | `ci`, `no-std` only — **`msrv` absent** | `msrv` queued |
| `07:53:39` | — | `msrv` `in_progress` |
| `07:54:11` | — | `msrv` `completed/success` |
| after completion | all three present | — |

All three workflows concluded `success`. **The commit index caught up; nothing was ever broken in
CI.** `watch-runs`' registration window is `120s` (`xtask/src/checks/watch_runs.rs:30`), against a
commit-index lag that here exceeded **six minutes**.

**It failed in the safe direction, and that must be said before the defect is.**
`missing_registrations` (`watch_runs.rs:236`) treats an absent run as FAIL, never as success, so an
unindexed run **cannot** be read as green. I first wrote this up as reopening the hazard
`parse_sha`'s doc comment attributes to RFC 059 S5.1 point 4 — a failing run read as "nothing
failed". **That was my overstatement and it is withdrawn**: the short-SHA case silently matched
*zero* runs, which reads as success; an omitted run reads as FAIL. Opposite directions.

**So the real cost is narrower.** A release-critical gate emits a FAIL whose text —
"never registered" — asserts something measurably untrue, and the operator's reasonable next step is
a hand-rolled query that **no gate covers**. That is exactly what I did today to verify `722b020`,
and a gate that trains its operator to step around it is a worse failure than a slow one.

**Disposition: not this release.** `0.27.0` is implementation-complete; adding this would reopen a
closed scope for an operational annoyance that did not block the verification it interrupted.
**Candidate for `0.27.1`**, alongside §2.3's long-parked set, and a fair one because it touches the
same release machinery as the `channel = "stable"` pin.

**Not prescribing a remedy.** Two shapes are plausible — cross-check the per-workflow index when the
commit index comes up short, or retry past the window — and choosing between them needs the lag's
distribution, which one observation does not give. **Whoever takes this must measure that first**;
the 120s figure in the table above is a single sample and would be the wrong basis for a new
constant.

### 6.4 The RFC index silently dropped 63% of RFC 061's summary — **my defect, fixed; the gate is `0.27.1`**

Found while deriving this cut's facts from the files rather than from the conversation, which is the
only reason it was found at all.

**The defect.** `rfcs/README.md:94`, RFC 061's index row, contained `max|Qᵢᵢ|` with **unescaped**
bars. The index table's header declares **4** columns (`:32`, `| RFC | Title | Status | Notes |`);
that row parsed as **6**. GitHub-flavoured markdown truncates a row to its header's column count, so
**2829 characters — 63% of the summary — rendered nowhere**, and the visible remainder ended
mid-word at "the right first half".

**Measured scope.** It was the **only** malformed row in the file, and **no row anywhere in the
index used an escaped `\|`** — RFC 061's summary is the first to need one, which is why no
convention existed to follow. Fixed by escaping both bars; the row now parses as 4 cells and the
file has zero malformed rows.

**No gate caught it.** `check-rfcs` validates status lines, index-status agreement, link targets and
amendment headings, and it **passed on every run while this row was broken** — including the runs
that gated RFC 061's own three amendments. The one document whose purpose is to let a reader find
the RFCs is the one not asserted to be readable. That is RFC 062's thesis, found inside the index
itself.

**How this was verified, because the first two attempts were wrong.** My initial check counted cells
with a plain `split("|")`, which counts escaped bars the renderer ignores, and my file-wide scan
used a separator pattern that cannot match `|---:|---|---|---|` — so it reported "0 malformed rows"
**vacuously**, having examined none. The working method **proved the detector fires before trusting
its silence**: it found `(line 94, expected 4, got 6)` on the unfixed file, and only then was its
`0` on the fixed file worth anything. A detector whose negative result has not been earned is worth
less than no detector, because it is believed.

**Disposition.** The row is fixed now — a tracked document rendering wrongly is a defect, not a
scope question. The **assertion** belongs in `check-rfcs` (every table row carries its header's cell
count, counting unescaped bars only) and is scheduled for **`0.27.1`** with §6.3, on the same
reasoning: `0.27.0`'s implementation is accepted and complete, and this is ~10 lines that should go
through the ordinary cycle rather than be swept in after acceptance.

**The interim risk is real and is covered by a cut-plan step, not by hope.** The next edit to this
index is the cut itself, which rewrites both RFCs' rows to move them to `done/` — the exact moment
the defect would recur. **The cut plan therefore carries a step that re-runs the self-tested cell
count after the index is edited**, and that step is not optional.

**Addendum, measured while writing the cut plan.** The `0.27.1` assertion needs two properties my
first detector lacked, both found by running it on the cut plan I had just written:

1. **Per-table scoping with header detection.** A row immediately followed by a separator is its
   own table's header, not a row of the previous table. Without this the detector reported the cut
   plan's `| The slice | Next release |` and `| Risk | Severity | Mitigation |` as malformed — two
   **false positives** out of three findings. A gate with that ratio gets stepped around, which
   §6.3 already names as the worse failure.
2. **Unescaped-bar counting only**, since `\|` is a literal to the renderer.

**And the detector immediately found one real defect in the cut plan itself**: a cell quoting a
release-table row inside double-backtick spans parsed as 7 cells against a 3-column header — the
same mistake as `rfcs/README.md:94`, made again within the hour, in the document whose §5 item 6
warns against it. **That is the measurement that justifies gating this rather than trusting care.**

### 6.5 Correction 2026-12-05 — the deferred items' target is `0.27.1`, not `0.28.0`

§6.3 and §6.4 above scheduled their assertions for "`0.28.0`", written before the next release's
scope existed. That scope (`../release-0.27.1/scope-and-decision-points.md`) adds **no callable**,
so by `docs/src/development.md:370-382` the next release is the **patch already on `main`** —
`0.27.1`. The references are corrected in place; the items themselves are unchanged.

**Why this is recorded rather than silently edited:** naming a future release by guessing its
number is how a document ends up asserting two incompatible things, which is what the next scope
file did in its own §4 until this correction. A deferred item should name **what must be true
before it lands**, not a version number nobody has decided yet.
