# Release 0.27.2 — scope and decision points

**From.** architect.
**Date.** 2026-12-06.
**Tree.** `09e905c`, clean, 21 PASS, CI green on all three workflows.
**Status.** Proposed. Nothing here is authorized; §5 holds the one question that is the owner's.

## 0. How to read this

Every fact in §1 was measured at `09e905c` today, not recalled. Two candidates I carried into
this scoping were **falsified by measuring them**, and they are recorded in §3 rather than
quietly dropped, because a scope that lists only what survived hides the work that made it
shorter.

The owner's standing tests, applied to each candidate below: does it make the tree *cleaner*
(no dead code, no unused vocabulary); *safer and more secure*; *more robust* (an invariant held
by a gate, not by discipline); and does it stop a user being *confused or misled*? A candidate
that passes none of these is noise, however cheap it looks.

## 1. Measured facts

| # | Fact | Where |
|---|---|---|
| F1 | `0.27.1` released, distributed 2026-12-06, **not** published to crates.io | `CHANGELOG.md` |
| F2 | `This tree` is `0.27.2`; `Last reconciled` is `0.27.1`, in all 7 apex docs | the 7 apex docs |
| F3 | Six phases exist; **exactly one** is stale | `rfcs/destination-sequence.md` |
| F4 | Phase III says `State. deferred` and `RFCs. —`, while a **frozen** RFC claims it | `rfcs/destination-sequence.md` |
| F5 | RFC 058 is `Implemented (v0.26.0)`; its **Governing scoping** names Phase III and the same properties A, D, E | `rfcs/done/058-a-format-that-can-state-the-class-we-claim.md` line 8 |
| F6 | RFC 058 says the door itself is **not** shipped: "the door in Phase III's remaining half" | `rfcs/done/058-a-format-that-can-state-the-class-we-claim.md` line 612 |
| F7 | Frozen RFCs cite Phase IV (`056` three times, `058` once) and Phase V (`053` twice, `058` once) | `rfcs/done/` |
| F8 | The sequence file is **deliberately not an RFC**, "revised as each is measured", needing no amendment | `rfcs/destination-sequence.md` lines 9-10 |
| F9 | Precedent: Phase II went `deferred` to `shipped` in one step, with no intermediate state | commit `e046c2b` |
| F10 | `scheduled` is an allowed state used by **zero** phases, in the file's entire 3-commit history | `rfcs/destination-sequence.md` |
| F11 | The phase-RFC check returns early for any phase whose state is not `shipped` | `xtask/src/checks/doc_currency.rs` lines 2148-2152 |
| F12 | `forbid(unsafe_code)` is declared by **2 of 5** published crates; all five contain **zero** `unsafe` | the five `crates/*/src/lib.rs` |
| F18 | `unsafe-audit` scans `crates/` and `xtask/` but **does not enforce**: `ok` is set false only on a read error, so it PASSES with findings (measured: 20 rose to 22, still exit 0) | `xtask/src/checks/unsafe_audit.rs` line 36 |
| F19 | Only **one** RFC in `rfcs/done/` names a phase in its `Governing scoping` field, and that field is **wrapped across two lines** | `rfcs/done/058-a-format-that-can-state-the-class-we-claim.md` lines 7-8 |
| F13 | There is no `[workspace.lints]` section and no `missing_docs` setting anywhere | `Cargo.toml`, `crates/` |
| F14 | A doc comment states "five of this project's own releases were distributed and never published"; the measured count is now **six** | `xtask/src/checks/doc_currency.rs` line 1789 |
| F15 | Three `{B}` placeholder strings remain in tracked markdown, all on one line, all of them prose *describing* the defect | `rfcs/handoffs/release-0.27.1/cut-plan.md` line 43 |
| F16 | RFC 058's own summary says it landed **three of the four** elements Phase III lists, including this phase's own "asserted by a gate rather than resembled" | `rfcs/done/058-a-format-that-can-state-the-class-we-claim.md` lines 606-609 |
| F17 | RFC 053 fixes the three state literals but **defines none of their meanings** | `rfcs/done/053-a-sequence-the-repository-holds.md` line 164 |

## 2. Candidates

### S1 — Phase III's record is stale, and no gate can catch the class

**The defect.** F4 against F5 and F6: the single definition of where this project is going says
Phase III is deferred and names no RFC, while a frozen RFC is governed by that phase and
reports landing most of it. Measured against Phase III's own four listed elements (F16), RFC 058
landed three: the refusal vocabulary, the grammar bound to the corpus by one gate — which is
Phase III's own wording — and the format that states the class. Only the exit statuses and the
door remain. So `deferred` is not an understatement, it is **false**: a reader following the map
is told no work has begun on a phase that is three-quarters landed. One of them is wrong, and the map
is the document a newcomer meets first.

**Why no gate caught it.** F11: the check validates only phases claiming to be `shipped`. It
catches a phase that *overstates* and is structurally blind to one that *understates*. This is
RFC 053's own defect class recurring in the file RFC 053 created.

**Shape.** The record correction is prose in a non-RFC file (F8), so it needs no amendment and no
authorization. Closing the blind spot is a new clause in an unpublished crate.

**Recommendation.** Take both. The assertion is the durable half: without it this is the second
recurrence and there will be a third.

**Not available, and why.** Splitting Phase III into two numerals is **foreclosed by F7** — it
would renumber IV to V, falsifying citations inside `rfcs/done/`, which is never amended. I
checked this before proposing it, not after.

### S2 — three published crates do not forbid unsafe code

**Measured.** F12. `loeres` and `loeres-device` declare `forbid(unsafe_code)`;
`loeres-backend-static`, `loeres-backend-std` and `loeres-cluster` do not. All five contain zero
`unsafe` today, so **there is no live defect** — this is an unenforced invariant, not a
vulnerability, and it does not reach users as a bug.

**The retraction printed here earlier was itself wrong, and is withdrawn (architect review 151
N1).** I first wrote that three crates "could acquire `unsafe` and no gate would object", then
retracted that on finding `unsafe-audit` and asserted "the invariant is enforced today". The
second statement is the false one. `xtask/src/checks/unsafe_audit.rs` assigns `ok = false` at
exactly one place, line 36, inside the `Err` arm of reading a file; findings are counted at line
45, printed, and never consulted by the verdict. **The gate reports. It does not enforce.**

Measured in both directions rather than argued. With a real `unsafe` block injected into
`crates/loeres-cluster/src/lib.rs` and the attribute removed — the pre-I2 state —
`unsafe-audit` findings rose from 20 to 22 and it printed **PASS** at exit **0**. Restoring only
the attribute, with the same `unsafe` still present, makes `cargo check -p loeres-cluster` fail:
"error: usage of an `unsafe` block". The injected code was reverted and the tree verified clean.

So the original claim stands and this item is **stronger** than the retraction left it: adding
the attribute is the only thing in the tree that makes `unsafe` in those three crates fail rather
than merely print.

**What is actually left, measured.**

1. `forbid(unsafe_code)` is a **compiler** guarantee; `unsafe-audit` is an advisory token scan
   whose findings do not fail it. Two published crates have the guarantee and three have only the
   advisory. That is the whole of the gain, and it is not thin.
2. **The 2-of-5 asymmetry is itself a confusion.** A reader cannot tell why `loeres` and
   `loeres-device` declare the attribute and the other three do not; nothing records a reason,
   so it reads as an oversight whether or not it is one.
3. A measured scope note, benign: `unsafe-audit` walks only `crates` and `xtask`, so
   `device-size-reference/` is outside it, and that crate does contain `#[unsafe(no_mangle)]` at
   `device-size-reference/src/lib.rs` line 111. It is `publish = false`, so it reaches no crates.io
   consumer, and the attribute is deliberate for a size-reference binary.

**Shape.** Three lines in three `lib.rs` files, plus — per F13, since there is no lints table —
the choice of whether to centralize it. Patch-shaped: it adds nothing a caller can call.

**Recommendation.** Take it, on reason 1: three lines that convert an advisory scan into a
compile error for the three published crates that lack it, and incidentally make all five say the
same thing about themselves. Do **not** express this as a `[workspace.lints]` entry: `xtask`
legitimately contains `unsafe` tokens in `unsafe_audit.rs`'s own key list and
`device-size-reference` uses `#[unsafe(no_mangle)]`, so a workspace-wide lint would have to be
unset again in exactly the places it would newly bite.

### S3 — a doc comment that is false as of today

**Measured.** F14. The comment hardcodes "five"; the count is six, because `0.27.1` was
distributed and not published this afternoon. RFC 063's Amendment 3 item 6 predicted it would go
false "at the next release distributed and not published". That release was today, which is the
cleanest possible demonstration that a count written into prose is a claim with an expiry date.

**Recommendation.** Take it, and fix it by **removing the count**, not by writing "six". The
defect is the hardcoding, not the digit; replacing five with six reinstates the same bug with a
later expiry.

### S4 — the symmetry-coverage detector has no firing proof

RFC 063 Amendment 3 item 2. The gate-path detector added in `0.27.1` is asserted to find nothing,
and nothing proves it *can* find something. Today's second lesson (§3) is exactly why that is not
pedantry. Patch-shaped, test-only.

### S5 — the real-tree table test asserts emptiness without coverage

RFC 063 Amendment 3 item 3. The pattern to copy already exists in this tree:
`xtask/src/checks/conformance.rs` asserts its visited count **before** asserting emptiness.
Patch-shaped, test-only.

### S6 — one word in a distributed fixture header

RFC 063 Amendment 3 item 4. The header says the acceptance comparison is on one pivot; the
predicate tests every pivot. It ships inside a published crate, so a user can read it. Smallest
user-facing truth defect in the list.

### S7 — nothing asserts tracked markdown is free of unresolved placeholders

**The hazard, measured.** F15: a naive check fires on
`rfcs/handoffs/release-0.27.1/cut-plan.md` line 43, where all three occurrences are prose
*documenting* the leak. This is the same self-reference trap as RFC 063's Amendment 2 item 6, and
it is why this candidate needs a real specification rather than a one-line grep.

**A second instance, measured while writing this file.** The script that verifies every path
cited here reports one missing file: `rfcs/done/058-the-front-doors-contract.md`, quoted in §7
precisely because it does not exist. A path checker and a placeholder checker share the defect:
prose that documents a bad string must contain it. Two independent instances in one day is
enough to say the exemption is not an edge case but the **common** case among the files these
checks scan.

**Recommendation.** Defer unless S1's assertion lands cheaply enough to pair with it. The
placeholder leak that reached `main` passed 21 gates and CI, so the gap is real — but a check
that fires on its own documentation is worse than no check, and specifying the exemption is the
larger half of the work.

### S8 — `watch-runs` lags the commit index

Known, unscheduled, and it misreports rather than misbuilds. Defer again unless someone is burned.

## 3. Excluded, with the measurement that excluded it

**The "341-item public-API gap" does not exist.** I carried this in as a candidate. Measured: 341
was a token sweep that counted `pub use` and `pub mod` re-exports and test files. The real figure
is **288** public items, of which **zero** are undocumented. There is no gap to close.

**And my detector for it was wrong twice over.** It first reported one undocumented item,
`crates/loeres/src/access/vector.rs` line 20. Reading the file refuted it: the trait carries five
lines of `///`, separated from its declaration by a plain `//` comment and an `#[allow]`. My
walk-back skipped attributes but not interleaved non-doc comments — a detector with the wrong
*scope*, which is the precise failure RFC 063 was written about, now twice in one day. Recorded
because a false accusation against the code costs more than a missing fact.

**`missing_docs` enforcement (F13)** is therefore a candidate on its own merits — it would hold a
property the tree already satisfies at 288 of 288 — but it is not a defect fix and belongs in a
later scope, not smuggled in on a falsified premise.

## 4. The release's number

Every surviving candidate is patch-shaped: S1, S3, S4, S5 and S7 touch `xtask` or non-RFC
documentation, which changes nothing a caller compiles; S2 adds a lint attribute, which nothing
can call; S6 edits a comment inside a fixture distributed in the release archive. **Not "ships to
nobody"** — every tracked file travels in the release archive, and that phrasing was false once
already, in `0.27.1`'s changelog body, where it was said of documentation that includes the
published book. Nothing adds callable functionality and nothing breaks a caller, so by
`docs/src/development.md` lines 370-382 this is **`0.27.2`**, which is the placeholder already
open.

It is **not** `0.28.0`. The earlier question in this cycle named `0.28`; the content does not
support a minor, and the number follows the content rather than the expectation.

**Worth saying plainly:** `0.27.2` would ship **no user-visible behaviour change** — S6's comment
is the only byte a user could read. That is a legitimate release (it keeps the record true) but a
weak one, and the alternative is to let these land on `main` and cut when something substantive
joins them. That is a scheduling judgment, which is mine to recommend: **I recommend landing S1
through S6 on `main` now and not cutting `0.27.2` until either the front door work (§5) or
another user-visible change joins them.** Truth defects in the record do not need a release to be
fixed; they need a commit.

## 5. The one decision that is the owner's

**Already done, because it was decidable.** Phase III's record now states what RFC 058 landed,
cites that RFC's own summary lines for it, names `058` in the `RFCs.` field, and says in terms
why the phase is not `shipped`. The misleading part was never the word on its own; it was the
word standing alone with the record silent beside it. That silence is gone.

**What is left is one literal.** Phase III's remaining half is the exit statuses and the front
door itself — the thing a user actually calls. The sequence file reserves which phase comes next
to owner authorization (`rfcs/destination-sequence.md` lines 7-9), so:

- **If the remainder is next**, the state becomes `scheduled` — the first use of a literal no
  phase has ever carried (F10), which is itself worth proving works.
- **If it is wanted but not next**, `deferred` stands as written, and nothing changes.
- **If it is cut**, that is a larger statement, because RFC 047's destination assumes the door;
  it would need its own RFC rather than a line in this file.

**Cost of not answering: none now.** The record is true either way, and flipping it later is one
word. This is no longer blocking, which is the difference between asking and having asked.

**A gap this exposed, not scheduled here.** F17: the three state literals have no defined
meanings anywhere, so a phase that is partly landed has no literal that is simply true of it.
Phase III documents its own usage as a workaround. Defining the vocabulary, or admitting a
fourth literal, is a change to the map's design rather than a defect fix, and belongs in its own
scope with the owner's answer above in hand.

## 6. Freeze measurements owed

None. Every figure in §1 is measured at `09e905c` and none is a projection. The three figures
most likely to drift before implementation are F1, F14 and F15, all of which move with the next
release rather than with time.

## 7. One error in this document, recorded

The first draft of §1 cited `rfcs/done/058-the-front-doors-contract.md`. **No such file exists**;
RFC 058 is `rfcs/done/058-a-format-that-can-state-the-class-we-claim.md`. I typed a filename from
memory instead of reading it, which is the failure mode where a wrong identifier costs more than
a missing one: the fabricated path made `sed` print nothing for line 612, and I briefly read that
silence as evidence that my quotation was false, when it was only evidence that the file was not
there.

It also concealed a substantive error. Because the invented title said "the front door's
contract", the draft claimed RFC 058 "implemented that phase's contract". It did not. RFC 058
shipped the **format** the contract requires, and says so at line 10: "Phase III's contract
cannot be written on it." Both are corrected above. The finding itself survives, because it rests
on RFC 058 line 8 and line 612 and on Phase III's own body, all three now read rather than
recalled.

**A third correction, same premise, same cause.** After §1 was written I measured RFC 058's own
summary (F16) and found that the draft *still* understated it: it said RFC 058 shipped "the
format the contract requires", when that RFC reports landing three of Phase III's four listed
elements, one of them quoted from Phase III's own text. Three statements about one RFC in one
day, each closer than the last, and the first two were written without opening the file — the
pattern is not carelessness about a filename, it is answering from the shape of a title instead
of from the document. Corrected in §1, §2 and §5, and the map itself now quotes RFC 058's
summary lines rather than paraphrasing them.

**A fourth, and the pattern behind all four.** S2's rationale asserted that no gate enforced
`unsafe`; `unsafe-audit` does, and has all along. Together with the public-API gap that was a
token-scan artefact, the trait I accused of being undocumented, and RFC 058's title, every one of
today's errors was a claim about something's **absence** — no documentation, no gate, no such
scope — made from recollection rather than from a search. Absence is the one kind of claim a
`grep` settles in a second and memory settles never, so from here an absence claim in a tracked
document carries the command that established it.
