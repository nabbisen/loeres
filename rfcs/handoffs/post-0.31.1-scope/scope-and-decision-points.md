# Scope and decision points — the cycle after `0.31.1`

**Architect, 2026-12-19.** Prepared at `00d69c5`, with `0.31.1` released, published and verified
from the registry.

## 0. The naming, corrected before anything else

**The owner has asked twice for `0.32` to be scoped, and the measurement has twice answered
`0.31.x`.** The first time, `rfcs/handoffs/post-0.31.0-scope/scope-and-decision-points.md` §5 took
the instruction *"scope 0.32"* and found that the authorized content moved no status and added no
public surface, so the honest version was the patch already on `main`; it shipped as **`0.31.1`**,
carrying RFC 072. **That scope was done carefully and is now executed.** What does not exist is a
scope for the cycle *after* it — this document.

So the answer to *"have you already scoped `0.32`?"* is: **the work asked for under that name was
scoped and has shipped; the next cycle is scoped here for the first time, and §5 again finds that
its content decides the number rather than the other way round.** The number is not the plan. It is
stated last here for that reason.

## 1. The position, measured 2026-12-19 at `00d69c5`

| fact | value |
| --- | --- |
| released, published, verified | `0.31.1`, all six crates on `index.crates.io`, `yanked=false`, twelve digests recorded and compared against the registry's own `cksum` |
| `main` carries | `0.31.2`, the placeholder |
| `rfcs/done/` | **70** files; apex `Implemented scope` `RFCs 001-046, 048-068, 071-072` |
| `rfcs/accepted/` | **three**: `047`, `069`, `070` |
| `rfcs/proposed/` | none |
| the register | **14** rows, every `Confirmed` cell ``post-`0.31.1` `` as of this document |
| the gate suite | **21** gates, real exit `0`, two known `review-evidence` near-misses (D13) |
| the suite | 1020 tests at the tag |
| authorized and unstarted | slices **A**, **B**, **C** of `rfcs/handoffs/post-0.31.0-scope/implementation-handoff.md`, plus **D** added 2026-12-16 |
| owner-raised and triggered | **H2** the `CHANGELOG` restructure, **H3** the documentation audit, **H4** the archive anchor — §8.2 of the previous scope document |

## 2. The five enumeration sources, all run

1. **RFC 047's properties A-G.** Two are unmet and both are named by the properties' own words. C1
   lands on **B**, whose list includes *"the printed output"*. C2 lands on **C**, which says the
   identity anchor *"covers what users receive, not only what this project archives"* — which is
   the defect in one line.
2. **The phases.** Nothing scheduled; both deferred phases remain event-gated (D1, D2, D3) and are
   re-read in §7.
3. **The register.** 14 rows, every closure check run (§7). **No trigger fires this cycle** —
   D7's condition was measured at **0** occurrences, D11's region was not edited, and D12 and D13
   hold at 19 and 2. D2's own trigger is now an event (*an auditor asks to run this project's
   gates*) and no such request exists.
4. **A search of tracked documents for items forwarded to a future scope.**
   `grep -rniE 'a (later|future) (scope|slice|cycle|release)|candidate for a later|recorded for a
   later'` over `rfcs/`, `docs/`, `README.md`, `ROADMAP.md` and `CHANGELOG.md` hits **18** files,
   up from 12 last cycle. The six new ones are this cycle's own review and handoff documents, which
   forward nothing but what §3 already carries.
5. **Run the product as a stranger would.** The **installed `0.31.1` binary from crates.io**, over
   the 35-file corpus plus six new files written for a stranger's ordinary mistakes. **It produced
   C1**, and C1 is this cycle's user-facing substance.

## 3. Candidates

### 3.1 C1 — the door prints `0e0`, having just written down that `0` is right

The chapter's own §3 worked example — the first output any reader sees — ends:

```text
max_constraint_violation = 0e0
```

and a real non-converged run prints `max_constraint_violation = 2e0` with *"the terminal violation
`2e0`"* in its status line. Meanwhile, seventy-five lines below in the same file,
`render_f64_second_clause`'s doc comment states the rule RFC 072 `## 0.5` settled: *"`{}` for `0`
and for any magnitude in `1e-4 ..= 1e6` — a reader's own `2.0` comes back as `2`, not `2e0`."*

**The door now has two rules for rendering the same quantity**, and the one that applies to every
successful run is the one the project has written down as wrong.

**Measured 2026-12-19.** `crates/loeres-cli/src/lib.rs:162`, `:198-200`, `:223`, `:225` print with
`{:e}` unconditionally; `git show 0.31.0:crates/loeres-cli/src/lib.rs` shows the same at `:121`, so
**this is pre-existing and was not introduced by RFC 072** — what RFC 072 introduced is the written
rule that contradicts it.

**Not a one-liner.** `tolerance = 1e-10` and `projection_tolerance = 1e-10` are **correct** under
the magnitude rule, so the repair is not *"stop using `{:e}`"*; it is one rule for the whole door,
applied to the report as well as to refusals, with the chapter's §3 block and the `[config]`
defaults table following it. Both are gate-asserted, so the gate moves with it.

**Reach.** Every run, solved and non-converged alike — not only the runs where a person made a
mistake. Under Consequence 1 that is the widest surface open.

### 3.2 C2 — the identity anchor does not cover what users receive (H4)

Property **C** in its own words. Measured at the `0.31.1` cut and recorded with its three digests
at `rfcs/handoffs/release-0.31.1/cut-plan.md` §9.1: the recorded anchor is the **no-prefix** form,
the only archive a reader can fetch is GitHub's **prefixed** source tarball, and RFC 028 §64 tells
that reader to compare them. Pre-existing at `0.30.2` and `0.31.0`; `0.21.0`'s recorded value
matches neither form today, which is a separate question and stays separate.

**It does not reach the published crates** — their digests are recorded, recomputed and matched
against the registry. It reaches exactly the reader RFC 028 was written for, in the release whose
own theme was *"what you can verify with nothing but a download."*

### 3.3 C3 — there is no machine-readable output

`docs/src/cli.md` §6: *"It prints one format, this one. There is no machine-readable output yet."*
A script author parses prose, and `0.31.1` just changed that prose in eighteen places — which is
precisely the fragility the disclaimer admits and does not remove (Consequence 2).

**But it adds public surface**, which forces a minor and reopens a door `0.29.0` deliberately
narrowed. It is the largest candidate here and the only one whose shape is not yet decided.

### 3.4 C4 — infeasibility is not a status

Property **D**. An infeasible polyhedron returns status `1` with a violation that does not shrink;
the chapter says so, and the status line names the violation and both caps, so the reader is not
misled — but *"not converged"* and *"no point satisfies these constraints"* are different answers
and the door gives one for both. **Numerical work inside `loeres-cluster`, so property F applies**
and the slice is not small.

### 3.5 C5-C8 — the four authorized slices, still unstarted

**A** (the register's cycle key against the newest *released* version), **B** (RFC 047 Amendment 4,
plus bringing its Status line into RFC 000 condition-3 compliance and extending
`check_done_rfc_amendments_are_named_by_status` to `accepted/`), **C** (the verification chapter's
gate table asserted against a single-source table in `release_gate.rs`), **D** (`review-evidence`'s
summary line naming the findings that did not decide the verdict). Verified unstarted by
measurement, not memory: RFC 047's Status line carries no amendment clause, and `release_gate.rs`
holds no gate-table constant.

**Slice A is now overdue in a visible way**: this document's own creation forces all 14 `Confirmed`
cells to ``post-`0.31.1` ``, and the gate it answers to still keys on the newest **scope directory**
rather than the newest released version.

### 3.6 C9, C10 — H2 and H3, already triggered

The `CHANGELOG` restructure (4638 lines, 62 entries) and the documentation audit (15 pages, 2964
lines). The owner's split decision of 2026-12-19 triggers both on `0.31.1` being released,
published and verified — **which it now is**.

## 4. Ranking against the philosophy

| candidate | P5 reach | P1/P4 | rank |
| --- | --- | --- | --- |
| **C1** | every run, solved and failed, and the book's own first example | the project has written the right rule down and does not follow it — P4 exactly | **1** |
| **C2** | the reader who verifies a download with nothing else | property C's own words; a sentence is not a fix (Consequence 2) | **2** |
| **C5-C8** | maintainer-facing except B's RFC-000 compliance | authorized; A is overdue and the others are small | **3** |
| **C9/C10** | a reader of the changelog and the book | triggered by the owner, and C10's deliverable is a wider gate | **4** |
| **C4** | a reader with an infeasible problem, who is told something true but incomplete | real, but property F makes it a cycle of its own | **5** |
| **C3** | script authors, who are a real audience | the largest, adds surface, forces a minor | **6** |

## 5. The version, which the content decides

`docs/src/development.md:400-448`: a slice that **fixes, measures or documents** takes the patch
already on `main`; one that **adds** or **breaks a caller** takes a minor.

- **C1, C2, C5-C8, C9, C10 are all fix/measure/document.** C1 changes printed text, as RFC 072's
  eighteen sentences did, and moves no exit status — the same reasoning that made `0.31.1` a patch.
- **C3 adds public surface. C4 changes what a status means.** Either one forces **`0.32.0`**.

**So the number follows one decision**: whether C3 or C4 is in. Without them this cycle is
**`0.31.2`**, the patch already on `main`. **This is the second cycle running where the instruction
named `0.32` and the measurement named a patch**, and that is worth saying plainly rather than
quietly cutting a third patch under a minor's name.

## 6. Scope recommendation, and the schedule it implies

**Recommended: C1, C2 and C5-C8, as `0.31.2`.** C1 and C2 are the two properties this project
states and does not meet, both measured, both small enough to be one slice each. C5-C8 are already
authorized and A is overdue. That is six slices, two of them user-facing.

**Then C9 and C10 as the cycle after**, with C10 scoped as a gate rather than a sweep. They are
triggered, but putting a 4638-line restructure and a 15-page audit in the same cycle as two
user-facing fixes repeats the mistake the split decision avoided three days ago.

**C3 and C4 are not recommended now** and are not deferred by silence: each is a cycle of its own,
C3 because it adds surface a narrowed door gave up on purpose and C4 because property F puts it in
the kernel. If either is authorized instead, the cycle becomes `0.32.0` and the recommendation
above is what gets displaced, not supplemented.

## 7. The register — every row, re-read 2026-12-19

14 rows, each closure check run, **no trigger firing**. Every row is named bare below, because the
gate requires it and a range like *"D5-D8"* names none of them — `doc-currency` caught exactly that
in this document's first draft, which is the enumeration shortcut this project keeps paying for.

| row | state 2026-12-19 |
|---|---|
| `D1` | the binary-identity question was answered by RFC 069, which is still in `rfcs/accepted/`; the phase remains event-gated |
| `D2` | trigger is now the auditor event — *an auditor asks to run this project's gates* — and no such request exists |
| `D3` | waits on the corpus figure the owner's 28-file decision rested on |
| `D5` | condition not met: the chapter names no door trait without the `loeres::` prefix |
| `D6` | condition not met: no door trait was added or removed |
| `D7` | condition not met, **measured at 0** occurrences of an absolute literal or a `parent()` climb in a publishable crate's tests |
| `D8` | condition not met: `device-size-reference` gained no assertion, and no release needed a figure it does not already report |
| `D9` | non-claim; the evidence directory is still read by the architect alone |
| `D10` | non-claim; no evidence was cited outside the repository |
| `D11` | condition not met: `docs/src/development.md:166`'s region was not edited this cycle |
| `D12` | holds at **19**, re-measured here |
| `D13` | holds at **2**, re-measured here |
| `D14` | non-claim; no yank has been needed, and `0.31.1`'s six crates are `yanked=false` |
| `D15` | non-claim; the verdict is `output.status.success()`, so no gate result depends on it |
 **All 14 `Confirmed` cells are set to ``post-`0.31.1` `` by this
document**, which is what `check_deferral_register_confirmed_this_cycle` requires once this
directory exists — and is itself the evidence for slice A's premise.

## 8. Decision points for the owner

1. **The scope.** §6: C1, C2 and C5-C8 as `0.31.2`. Approving it settles the version; there is no
   separate version question unless decision 2 changes the content.
2. **C3 or C4, in or out.** Either one makes the cycle `0.32.0` and displaces §6 rather than adding
   to it. **The architect's recommendation is out, for now**: both are cycles of their own, and
   this cycle's two user-facing items are the two properties the project already claims.
3. **C9 and C10's cycle.** Recommended next rather than now, for the reason the split decision of
   2026-12-19 gave.

Nothing below §6 is started before an answer.
