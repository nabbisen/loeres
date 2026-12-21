# Scope and decision points — the cycle after `0.31.1`

**Architect, 2026-12-19.** Prepared at `00d69c5`, with `0.31.1` released, published and verified
from the registry.

## 0.3 Correction — 2026-12-21, §0.2 item 3's sentence count was wrong

**Found by architect review 198 §3 (N3), raised against the architect's own document, and
corrected here on 2026-12-21 with the owner's authorization.**

§0.2 item 3 read *"Seventeen new printed sentences and one genuine fix."* **The measured figure is
fifteen**, and it is the figure the gated documents carry:

- `docs/src/specifications.md:84-85` states the derivation — *"**fifteen** new sentences, eighteen
  in all, measured by counting the door's own detail constants at each tag (`0.31.0` carried
  three)"*. 18 − 3 = 15.
- `cargo xtask doc-currency` measures the total today:
  `docs/src/cli.md: 18 precondition-refusal detail string(s) agree with loeres_cli::contract
  verbatim`.
- `docs/src/specifications.md:65` says *fifteen* as well.

**Nothing downstream moved.** The conclusion of item 3 — that `0.31.1` was mis-numbered and should
have been a minor — does not depend on whether the count is fifteen or seventeen, and the
version-convention table named in §0.2 was corrected on its own merits. The figure is the only
wrong thing, and **`0.32.1`'s S4 paragraph used fifteen**, so no user-facing document ever carried
the architect's number.

**Why it is corrected rather than left as a record.** A closed cycle's reasoning is a record and
stays; a measured quantity inside it is a claim, and this one was false. Leaving it would have left
two tracked documents disagreeing about one measurement with no marker saying which is right.

## 0.2 Decision and second correction — 2026-12-19, by the owner

**The owner authorized `0.32.0` to start now** — *"No. 0.31 lines have been too long. Start 0.32
now."* — and then corrected the reasoning behind the recommendation it overrode: *"You must
understand what semver is. What patch version means."*

**The correction is upheld, and it invalidates §5's test rather than only §6.3's ordering.** The
specification's clauses, fetched and quoted rather than recalled:

> Patch version Z (x.y.Z | x > 0) MUST be incremented if only backward compatible bug fixes are
> introduced. **A bug fix is defined as an internal change that fixes incorrect behavior.**

> Minor version Y (x.Y.z | x > 0) MUST be incremented if new, backward compatible functionality is
> introduced to the public API. … **It MAY include patch level changes.**

Three consequences, in the order they matter:

1. **A patch is an *internal* change that fixes *incorrect* behaviour.** §5 asked *"adds public
   surface? breaks a caller?"* and answered *patch* for anything that added no Rust item. But
   printed output is the product's interface — RFC 047's property **B** names *"the printed
   output"* itself — so **C4a is additive and forces a minor on its own**, and so does any slice
   that puts a sentence on the terminal that was not there before.
2. **A minor *"MAY include patch level changes."*** This is the clause the recommendation ignored.
   §6.1 and §6.2 were posed as alternatives — C3 *or* the patch-shaped work — on the unstated
   assumption that bundling fix-shaped slices pulls the number down. It does not. **The trade-off
   in §6.3 did not exist**, and the owner's instruction and the measurement do not conflict: one
   minor cycle carries all of it.
3. **`0.31.1` was mis-numbered.** Fifteen new printed sentences (§0.3 corrects this figure,
   which read *seventeen* until 2026-12-21) and one genuine fix, released as
   a patch; under the corrected test it was a minor and should have been `0.32.0`. Earlier release
   titles show the same shape — clearest are **`0.21.1` — *"Constrained quadratic programming"***
   and **`0.6.3` — *"`loeres-core` renamed to `loeres`"***, a published crate renamed under a patch.
   **Blast radius:** the artifacts are correct and nothing is yanked or withdrawn; what was wrong is
   the signal. It reaches any consumer who reads a patch number as *"I need not read the
   changelog"*, which is the whole reason the number exists.

**The root cause is corrected where it governs**, not only here: the version-convention table at
`docs/src/development.md` now tests the four surfaces a user can observe — printed output, exit
status, file-format key, public item — and carries a row for a mixed slice, with the reasoning and
the cost recorded under *"What a patch means, and what this table got wrong until 2026-12-19"*. A
full pass over the release table is left to C10, the documentation audit.

**§5 and §6 below are superseded by §6.4.** They are kept unedited, because they are the record of
the error.

## 0.1 Correction — 2026-12-19, after the owner asked for `0.32` a third time

**§3.4 was wrong in two ways, and both were found by measuring rather than re-reading.** It is
struck and replaced by §3.4a. The original text said *"Numerical work inside `loeres-cluster`, so
property F applies"* and treated infeasibility-as-a-status as open work.

**Error 1 — the wrong crate.** Property **F** names `loeres`, `loeres-backend-static` and
`loeres-device`. **`loeres-cluster` is not among them.** The sentence cited a convention whose scope
I had not re-read, which is the error this project has now paid for often enough to have a rule
about. Property F *is* engaged by a status change — `SolveStatus` is at
`crates/loeres/src/solver.rs:37`, inside the first crate F protects — but the reason given was not
that one.

**Error 2 — the decision was already made, and the mechanism already exists.** Measured at
`crates/loeres-cluster/src/solve/constrained.rs`:

- RFC 034 Amendment 2 settled it, and the code says so in the doc comment above
  `stationary_report`: *"the status is **never** `Infeasible` — there is no such status — and it
  does not depend on the evidence below."* Scoping it as open work would have reopened a decision
  the project made in `0.22.0` **with its reasons recorded**.
- The kernel already computes the five-condition discriminant of RFC 034 §0.1.2 in
  `has_infeasibility_evidence` and publishes the result as `pub infeasibility_evidence: bool` on
  `ConstrainedSolveRecord`.
- **The door is already holding that field.** `crates/loeres-cli/src/solve.rs:380` reads
  `pub record: ConstrainedSolveRecord<f64>`, and `crates/loeres-cli/src/lib.rs:162` prints
  `max_constraint_violation` from that very record.
- **`crates/loeres-cli/src/` mentions `infeasib` exactly zero times.**

So the candidate is not *"add a status"*. It is **C4a** below, and it is the strongest item in this
document.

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
   identity anchor *"covers what users receive, not only what this project archives."* **That
   mapping was retracted on 2026-12-19** (§3.2a): the anchor does cover what a reader can
   reproduce, and C2 is a documentation defect, not a property-**C** breach.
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

### 3.2 C2 — struck. The claim was wrong; see §3.2a and the retraction at
`rfcs/handoffs/release-0.31.1/cut-plan.md` §9.2.

### 3.2a C2 — the book tells a reader to verify a download that does not exist

**Restated 2026-12-19 after the original was retracted.** The retraction is at
`rfcs/handoffs/release-0.31.1/cut-plan.md` §9.2 and names its cause: **the architect stated what
RFC 028's instruction requires without reading which artifact it names.** The measurements were
sound; the conclusion was not.

**What is true.** `xtask/src/checks/release_gate/package.rs:180-189` builds the archive with
**no `--prefix`**, the anchor is the uncompressed digest of that exact file, and the release notes
publish the matching command `git archive --format=tar <version> | sha256sum` **while stating in
bold that GitHub's own source downloads are not that identity**. Reproduction works, and property
**C** is not violated: the anchor covers what a reader can reproduce.

**What is wrong.** `docs/src/verification.md:229` reads *"To verify a download or a rebuild, run
`gzip -dc loeres-vX.Y.Z.tar.gz | sha256sum`…"*. **The rebuild half is served by the notes'
command. The download half names a file distributed nowhere** — `loeres-v<version>.tar.gz` is the
gate's own artifact inside the untracked evidence bundle, and `0.31.1`'s release page carries
**`assets: 0`**, measured. A reader following the book hunts for a file that was never published.

**And P1 makes it a question rather than a typo.** RFC 028 §61-62 gives the compressed **archive
SHA-256** a stated purpose: *"integrity of this build's bytes, for verifying a download of this
exact file."* **Nobody can download that file**, so the digest is recorded every release and serves
no reachable purpose. Under P1 — *remove what is unused rather than disclaim it* — that is dead
weight with a sentence defending it, which is Consequence 2 in miniature.

**So the repair is one of two, and the choice is the owner's** because it decides whether this
project distributes a source asset at all:

| | what it does | what it costs |
| --- | --- | --- |
| **(a) distribute the archive** | attach `loeres-v<version>.tar.gz` to the release page, making the download half true and giving the archive digest the purpose RFC 028 wrote for it | a `release` workflow change, an asset hosted per release, and a new distribution surface this project has never had — P1 is against new surface, and it cannot be withdrawn quietly once readers rely on it |
| **(b) say there is no download** | reword `:229` to cover rebuild only, state that no source asset ships, and point at the notes' `git archive` command | one paragraph, no new surface — but it leaves the archive SHA-256 recorded with no reachable use, so P1 then asks whether that digest should stop being published |

**The architect recommends (b)**, with the archive-digest question answered in the same slice rather
than left: either the digest keeps a stated use a reader can reach, or it stops being advertised to
readers while remaining in the evidence bundle, where it does verify the bundle's own file.


Property **C** in its own words. Measured at the `0.31.1` cut and recorded with its three digests
at `rfcs/handoffs/release-0.31.1/cut-plan.md` §9.1: the recorded anchor is the **no-prefix** form,
the only archive a reader can fetch is GitHub's **prefixed** source tarball, and RFC 028 §64 tells
that reader to compare them. Pre-existing at `0.30.2` and `0.31.0`; `0.21.0`'s recorded value
matches neither form today, which is a separate question and stays separate.

**It does not reach the published crates** — their digests are recorded, recomputed and matched
against the registry. It reaches exactly the reader RFC 028 was written for, in the release whose
own theme was *"what you can verify with nothing but a download."*

### 3.3 C3 — there is no machine-readable output, and "yet" is a promise with no trigger

`docs/src/cli.md` §6: *"It prints one format, this one. There is no machine-readable output yet."*
A script author parses prose, and `0.31.1` changed that prose in eighteen places — which is exactly
the fragility the sentence admits and does not remove.

**Read against the owner's own rule on deferrals, the word to look at is `yet`.** The standing
instruction is that everything deferred *"should be controlled with relation to the schedule —
when, what trigger or what condition"*. Every deferral this project carries obeys that, in a
register with fourteen rows and a gate. **`yet` is a deferral with no row, no trigger and no
condition, sitting in the document users actually read.** That is the one place the rule is not
being kept, and it is the place with the most reach.

**What P4 asks before any flag is written.** The door would then have two print paths over the same
facts — which is what C1 *is*, measured and still unrepaired. The right mechanism is **one
structured report that the door renders two ways**, not a second renderer bolted beside the first.
That is a design question, so this candidate's first deliverable is an RFC, not code.

**What P1 asks.** Published output shape cannot be withdrawn. `0.29.0` narrowed this door on
purpose, and D2 records that the only remaining Phase VI shape *"adds public surface to a door
`0.29.0` deliberately narrowed"*. A JSON envelope is a compatibility obligation for every release
after it, and P3 adds that it is unversionable without a version field decided up front.

**This is the only candidate in this document that makes the cycle a minor.**

### 3.4 C4 — struck. See §0.1 and §3.4a.

### 3.4a C4a — the kernel says "this looks infeasible" and the door does not pass it on

Property **D**. **Measured 2026-12-19 through the real door**, by building the CLI with one
`eprintln!` added beside the existing `max_constraint_violation` line, in a detached worktree that
was removed afterwards — not by a hand-built kernel call, and not by reading the code:

```text
max_constraint_violation = 2e0
SCRATCH-MEASUREMENT infeasibility_evidence=true
status = 1 (not converged): the outer loop did not stabilize within ...
```

The file is `.git-exclude/door-probe/files/g-infeasible.toml`, a two-variable box with
`x0 + x1 <= -1` and `-x0 - x1 <= -1` — a system with no solution. **The kernel decided there is
evidence of infeasibility, handed it to the door on the same struct the door prints from, and the
door said nothing about it.** Across the whole probe corpus, four files reach a solve and the flag
is set on exactly one: the infeasible one.

**This is RFC 072's mechanism (c), again, on the one remaining outcome it did not cover.** RFC 072
took eighteen refusals that printed a bare code and made each name the class the kernel had already
decided. This takes the one *accepted* outcome where the kernel decides something the door discards.
No new status, no new public surface, no change to `loeres`, **property F untouched**, and the
plumbing is already there.

**The honest sentence is one-directional, and that is the design.** RFC 034's own doc comment says
the discriminant *"misses most weakly infeasible systems"*. So set means evidence; unset means
nothing. The printed wording must carry that asymmetry — *evidence of infeasibility*, never
*infeasible* — which is precisely what Amendment 2 decided and what a status variant could not
have expressed.

**And it falsifies a current line in the book.** `docs/src/cli.md:261` reads *"It does not detect
infeasibility as a status."* True as written, and it misleads by omission: the project **does**
detect evidence, and has since `0.22.0`. Under Consequence 2 that line is a disclaimer standing in
for a missing sentence.

### 3.7 C11 — the door panics under a pipe, and exits a status it does not document

**Added 2026-12-19, found during architect review 188 while reading slice 2's output through
`head`.** Not slice 2's: measured against the door chapter's own **feasible** fixture, a file that
never reaches slice 2's new line.

```text
$ loeres crates/loeres-cli/tests/door/problem.toml | head -1
thread 'main' panicked at library/std/src/io/stdio.rs:
failed printing to stdout: Broken pipe (os error 32)
trials=30  nonzero-exit=19  (all 101)
```

Roughly two runs in three. `grep -cE '^\| `101`' docs/src/cli.md` returns **0**: the chapter
documents `0`-`5` and §5 tells a script to *"check for `1` specifically"*. **`101` is not in the
contract**, and what the reader gets instead of a status is a Rust panic trace.

**Reach.** Under Consequence 1, `loeres problem.toml | head` is about as ordinary a command as
exists, and the exit statuses are the whole of this door's machine-facing contract. RFC 047
property **D** makes refusal a first-class answer; a panic is the opposite of one.

**Why it is scheduled inside this cycle rather than after it.** **C3 is the reason.** Slice 6's
entire purpose is output a script consumes, where `| jq -e .x` closing the pipe early is the normal
case and not an accident. **A machine-readable mode whose primary consumer makes it panic would be
broken at birth**, and the envelope RFC cannot be written honestly without deciding what the door
does when its reader goes away.

**Trigger:** **before slice 5's envelope RFC is written** — a condition inside this cycle, not a
date. **The closing condition:** `loeres FILE | head -1` exits inside the documented set over a
repeated trial, and whatever it exits with is in `docs/src/cli.md` §5. If the answer is that a
closed pipe is an operational condition, then `5` already exists for it and the chapter says so.

### 3.8 C12 — the release page still prints a digest of a file nobody can download

**Split out of C2 on 2026-12-19 by the philosophy test the owner required**, which moved it out of
this cycle. C2's documentation half shipped; this half did not, for a reason C2 itself did not see.

**What it is.** `xtask/src/checks/release_gate/package.rs:666-671` has every release page print
*"this build's compressed archive hashed `X`, and that value is not expected to reproduce
elsewhere."* RFC 028 §61-62 gives that digest its purpose — *"integrity of this build's bytes, for
verifying a download of this exact file"* — and **RFC 056 §1 attaches no file**: *"No artifact is
attached. Attaching one is a channel, and no channel without verifiable artifact identity is an
anti-goal."*

**So two Done RFCs disagree, and that is the finding.** RFC 028 §12 lists *"drop the archive
digest"* among its rejected alternatives, on the ground that *"it still verifies that downloaded
bytes are the bytes CI produced"* — a reason that was true when written and that RFC 056 later made
vacuous by deciding to attach nothing. **Neither RFC is wrong on its own terms; the pair is
inconsistent.** Under P1 the clause defending a value no reader can use is the documentation
analogue of `#[allow(dead_code)]` — Consequence 2 exactly — but the remedy touches a decision two
accepted RFCs share.

**Why it is not in `0.32.0`.** RFC 056 §0 states the convention in its own words: **"release
machinery must not change in the release that uses it,"** which is why RFC 056 itself targeted
`0.25.1` rather than `0.25.0`. Editing the notes template during `0.32.0` would have `0.32.0`'s own
release page produced by machinery changed in that release. **The philosophy test caught this; the
original C2 did not, and would have shipped it.**

**Trigger:** the first cycle after `0.32.0` is released. **Form:** an amendment to RFC 028 that
retires §12's rejected alternative on the record, since its stated reason no longer holds — **not a
quiet template edit**, because what changes is a decision two accepted RFCs share. **Closing
condition:** the release page prints no digest a reader cannot use, and `EVIDENCE.md` keeps both
digests, where the compressed one does verify the bundle's own file.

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
| **C4a** | a user whose problem has no solution, told only that the loop *"did not stabilize"* while the answer sits in a struct the door is holding | mechanism (c), the one RFC 072 proved; no new surface, property F untouched; and it removes a line that misleads by omission | **1** |
| **C1** | every run, solved and failed, and the book's own first example | the project wrote the right rule down and does not follow it — P4 exactly | **2** |
| **C2** | the reader who follows the book to a file that was never published | **not** property C — see §3.2a; a documentation defect, plus a digest P1 says must find a use or stop being advertised | **3** |
| **C5-C8** | maintainer-facing, except slice B's RFC-000 compliance | authorized; A is overdue, the rest are small | **4** |
| **C9/C10** | a reader of the changelog and the book | triggered by the owner; C10's deliverable should be a gate | **5** |
| **C3** | script authors, who are a real audience, and the only one whose deferral has no trigger | adds unwithdrawable surface to a door narrowed on purpose; needs one report rendered twice, so an RFC first | **6** |

**C4a and C1 share a shape, and it is the shape this project is good at**: the kernel already knows,
the door already holds it, and the only thing missing is the sentence. Both are small. Both reach
every user who meets them. Neither adds surface.

## 5. The version — the direct answer to *"scope 0.32"*

`docs/src/development.md:400-448`: fix / measure / document takes the patch already on `main`;
**add** or **break a caller** takes a minor.

Measured against that rule, candidate by candidate:

| candidate | adds public surface? | breaks a caller? | version it forces |
| --- | --- | --- | --- |
| C4a | no — the field is already `pub` and already in the door's hand | no | patch |
| C1 | no | no — moves no exit status, as RFC 072's eighteen sentences did not | patch |
| C2 | no | no | patch |
| C5-C8 | no | no | patch |
| C9, C10 | no | no | patch |
| **C3** | **yes — an output contract** | no, but it creates one to break later | **minor** |

**So `0.32.0` has exactly one possible content, and it is C3.** Everything else this project has
open is patch-shaped. That is not a reluctance to cut a minor; it is what the tree measures. The
previous two cycles were asked for as `0.32` and were honestly `0.31.1`; **this is the first time
the instruction can be met, and C3 is the only way to meet it.**

## 6. Two schedules, because the instruction and the measurement point different ways

**The owner asked for `0.32`, carefully, with the philosophy.** Carefully is the operative word, so
both readings are scoped rather than one chosen silently.

### 6.1 If `0.32.0` is the instruction — C3, and an RFC before any code

**`0.32.0` = C3, scoped as one report rendered twice.** Four slices: an RFC settling the envelope
(version field, field set, the stability promise and its limits); the internal report type that both
renderers read, which **subsumes C1** because one renderer cannot hold two number rules; the text
renderer re-expressed on it with the chapter's blocks following; the JSON renderer plus gate
assertions over every field. **C1 is absorbed, not displaced** — and that is the honest argument for
doing C3 now rather than later: the second renderer is what makes two number-rendering rules
impossible, instead of merely wrong.

**What it costs.** The largest cycle since `0.29.0`, an unwithdrawable output contract, and C4a and
C2 wait — the two items with the widest reach and the smallest cost in the whole document. P1 is
against it. **P5 is for it**, on the ground that `yet` is the project's only untriggered deferral
and it lives where users read.

### 6.2 If the content decides — C4a, C1, C2 and C5-C8 as `0.31.2`

Six slices, three user-facing, each small, no new surface, property F untouched. It closes the two
properties this project states and does not meet (**C** via C2, **D** via C4a) and repairs the rule
the project wrote down and broke (C1). **It does not answer the instruction's number.**

### 6.3 The architect's recommendation

**§6.2 first as `0.31.2`, then C3 as `0.32.0` with its RFC written during that cycle.**

The reason is P4, not caution. C3's right mechanism is one report rendered twice; C4a and C1 are
each *one sentence the door already has the facts for*. Doing C3 first means designing the envelope
around a text renderer that still carries two number rules and still drops the kernel's
infeasibility evidence — **the JSON schema would be derived from a renderer with two known
defects in it.** Fixing those first costs one patch cycle and makes C3's field set a question with
a correct answer.

**C10 — the documentation audit — should be scoped so that `docs/src/cli.md:261` and the `yet`
sentence are both findings it is required to produce**, which is how an audit earns its keep rather
than reading as a sweep.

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
| `D16` | **opened 2026-12-20** by RFC 073 §6 item 4, on the owner's authorization: holds §4's machine-readable rendering, unshipped, under `D2`'s own `event:` form — a consumer asks, naming what they parse today |
 **All 14 `Confirmed` cells are set to ``post-`0.31.1` `` by this
document**, which is what `check_deferral_register_confirmed_this_cycle` requires once this
directory exists — and is itself the evidence for slice A's premise.

### 6.4 The authorized cycle — `0.32.0`, one minor carrying all of it

Authorized 2026-12-19. **`0.32.0` = C4a, C1, C2, C5-C8 and C3**, sequenced so that the envelope is
designed last, against a renderer that is correct by then. The P4 ordering of §6.3 is kept; what is
dropped is the claim that it needed a separate cycle.

| # | slice | why here |
| --- | --- | --- |
| 1 | **C1** — one number-rendering rule for the whole door | the renderer must hold one rule before a second renderer is derived from it |
| 2 | **C4a** — the door passes on the kernel's infeasibility evidence | the last accepted outcome the door discards; completes the field set C3 must cover |
| 3 | **C2** — the book stops naming a download that does not exist, and the archive digest finds a use or stops being advertised | independent of the renderer; §3.2a, and §8 decision 4 is the owner's |
| 4 | **C5-C8** — the four authorized slices | independent; A is overdue |
| 4b | **C11** — the door survives a closed pipe and exits inside its documented set | §3.7; its trigger is *before slice 5*, because slice 6's primary consumer closes pipes |
| 5 | **C3 RFC** — the envelope: version field, field set, stability promise | written against a renderer that now has one number rule and no discarded outcome |
| 6 | **C3** — one structured report, two renderers, every field gated | the `yet` sentence is retired, not restated |

**The version moves now, not at the cut.** `docs/src/development.md`'s own rule — *a slice whose
content changes which version the next release will carry bumps before the cut, because
`release-gate --intended-tag` validates the intended tag against the workspace version* — applies
from slice 1, since slice 2 alone forces the minor. `main` goes to **`0.32.0`** with this document:
the workspace version and six pins, eight lockfiles, the apex `This tree` in all seven `APEX_DOCS`,
and the `CHANGELOG.md` heading, which `release-gate` checks first.

**What is not in `0.32.0`.** C9 and C10 — the changelog restructure and the documentation audit —
stay next, and C10 is now owed **three** required findings: `docs/src/cli.md:261`, the `yet`
sentence, and a pass over the release table for the mis-numbering in §0.2 item 3.

## 8. Decision points — answered 2026-12-19

1. **Which schedule.** **Answered: `0.32.0` now**, per §6.4. The architect's §6.3 recommendation was
   overridden and its reasoning corrected; §0.2 records why the override was right and why the
   trade-off it rejected was never real.
2. **C3's envelope. Answered 2026-12-20** (*"Yes. Accepted."*). RFC 073 is Accepted at
   `rfcs/accepted/073-one-report-and-the-promise-in-the-book.md`, which answers its own §7 in
   favour of §6: **§3's internal report ships in `0.32.0`, §4's second output format does not,
   `yet` goes from `docs/src/cli.md` §6, and `D16` opens to hold §4.** **No new printed field is
   authorized** — the one irreversible option was (b), and it was not taken. The RFC's finding
   was that C3 was two matters wearing one name, and §2's enumeration of the eleven printed
   fields — three of which are not `key = value` pairs — is what made them separable.
3. **C9 and C10's cycle**, and whether C10 is scoped as a gate with §6.4's three required findings.

Slice 1 begins on this document. **Decision 2 is answered, so slice 6 is authorized as
RFC 073 §3 — the internal report only, with byte-for-byte identical output as its
acceptance condition.**
