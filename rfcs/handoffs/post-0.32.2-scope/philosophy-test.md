# Philosophy test — Decision 0.4 and the direction question

**Architect, 2026-12-23, at `4ba6dc9`.** Written because the owner asked that Decision 0.4 and
§0.4.7 of `scope-and-decision-points.md` be reviewed against the project's fundamental philosophy.
**The test overturned part of what the architect had written and refuted three of its own
hypotheses**, each by measurement against work this project had already done. Those refutations are
recorded here in full, because a philosophy test that only confirms is not an instrument.

## 1. The instrument

- **P1 — clean.** *"I prefer to remove something unused to `#[allow(dead_code)]`."* Remove, do not
  suppress.
- **P2 — safe and secure. P3 — robust. P4 — sophisticated design**: the mechanism is the right one,
  not the one that happens to pass.
- **P5 — APIs and UI/UX such that users are not confused or misled.** *"Very important."*
- **Consequence 1 — P5 ranks by reach.** *"A defect a user can meet by typing a command outranks one
  a maintainer meets while editing a governance file."*
- **Consequence 2 — P1 and P5 collide on disclaimers.** Prose saying *"this is not supported"* does
  not remove unsupported surface; *"a doc comment is the documentation analogue of
  `#[allow(dead_code)]`."*

## 2. Decision 0.4 — what `0.33.0`'s number rests on

### 2.1 Option A against Consequence 2 — tested, and it holds

The objection to put first: Option A keeps `## [0.33.0] — unreleased` standing over a cycle whose
position is provisional, and relies on `**Release status:** unreleased` to stop a reader trusting
the heading. **That is the shape of a disclaimer**, and Consequence 2 refuses disclaimers that stand
in for removing the thing being disclaimed.

**Measured, and the objection fails.** The release-status line is not prose. It is one of **three**
gated values — `unreleased`, `released`, `withdrawn candidate` — parsed by
`parse_changelog_release_status`, and the link gate asserts against it in both directions: an
unreleased heading **must not** be linked, and a heading with a link must name a real tag. A unit
test pins that an unreleased heading with no definition passes and the same heading with one fails.
**A machine-checked field with a closed vocabulary is state, not a disclaimer.** Consequence 2 does
not reach it.

### 2.2 Option A against P4 — the weakness is real, and is not the one the architect named

Option A removes a **false claim** — the lead paragraph's *"which is why the number is a minor rather
than a patch"*. It does not remove the **practice** that produced the claim: naming the number before
the content exists. §0.4.2 of the scope document traced this project's recurring semver disputes to
exactly that practice, so repairing the instance and leaving the practice is, on its face, the
mechanism that happens to pass rather than the one that is right.

### 2.3 The option the architect failed to enumerate, and what it costs

§0.4.6 offered three options. **A fourth exists and was omitted: assign the number at the cut** —
the changelog's accumulating entry carries no version, and the position is decided by the `crates/`
change that permits the release. That is the option that removes the practice rather than the claim,
and it should have been on the list.

**It was measured, and it is not free.**

- **It would silently disable the check repaired this cycle.** `check_cut_trigger` runs only while
  `changelog_unreleased_entry(&changelog)` contains `## [`. A version-less `## Unreleased` heading
  contains no `## [`, so the cut-trigger check would **stop running, with the gate still green** —
  the exact vacuity class this cycle was spent removing, reintroduced by the repair. Choosing this
  option means changing that guard in the same breath, and the guard is one of the two things RFC
  075 §4.3 is.
- **Its benefit is partial.** `Cargo.toml` must carry a version — cargo requires one — and
  `check_apex_currency` requires the tree's declared version to be **strictly greater** than the last
  reconciled release. So the tree must name a number during accumulation no matter what the changelog
  heading says. The option removes the prediction from one of two sites and leaves it at the other.

**So the practice §2.2 objects to cannot be removed by this option — only relocated.** P4 asks for
the right mechanism, and a mechanism that half-removes a practice while switching off a working check
is not it.

### 2.4 Conclusion on Decision 0.4

**Option A stands, and the architect's original reasoning for it was weak.** The recommendation was
argued on cost — no churn. **The reasoning that survives this test is different**: the alternative
that would address §2.2's objection cannot fully address it, because the manifest must name a number
regardless, and it would pay for that partial benefit by re-vacuating `check_cut_trigger`. Option A
is not merely the cheapest; it is the only one of the four whose residue is a machine-checked field
rather than a prediction or a disabled check. **Option B remains refused on P1** — §4.1 names its own
override as the `#[allow(dead_code)]` analogue — and **Option C remains the most expensive and least
warranted**, since it retracts a declaration that is unearned rather than false.

## 3. §0.4.7 — the direction question

### 3.1 The direction the architect nearly recommended, and why it was wrong

`ROADMAP.md` states *"Infeasibility is not detected as a status."* Read against Consequence 1 that
looks like the highest-ranking item in the project: a user types a command, hands the solver an
infeasible model, and is told something other than *infeasible*. **The architect was preparing to
rank it first. It is not a defect, and proposing it would have introduced the confusion P5
forbids.**

**Measured.** `SolveStatus` carries exactly `Converged` and `NotConverged`. Alongside it,
RFC 034 Amendment 2's `infeasibility_evidence` is carried through the cluster and device constrained
solvers, the batch path, and the CLI door, which reads it and prints a line for it. What the
user-facing documents say about that line, verbatim: it is *"a hint worth checking by hand, not a
verdict: it misses most weakly infeasible systems"*; *"an infeasible polyhedron is reported as status
`1`"*; it *"misses most weakly infeasible systems and can still fire on a feasible one"*; and it is
*"a heuristic, wrong in both directions"*, with **no** `Infeasible` status **because a status is a
claim**. The error rate is measured and published — set on an infeasible polytope in **15% / 25% /
38% / 45%** of 600 cases by sweep cap.

**So the absence of the status is P5 applied correctly, not a gap in it.** A status is a claim the
solver cannot substantiate, the heuristic is offered as a hint with its failure modes in both
directions stated and quantified, and adding the status would hand users a verdict the mathematics
does not support. **This is the clearest instance in the project of P5 being chosen over the
comfortable answer**, and the architect nearly proposed undoing it.

### 3.2 Consequence 1, applied honestly

Looking for what a user meets by typing a command, rather than for what a maintainer meets:

| surface | state, measured |
| --- | --- |
| solver statuses | two, with the third deliberately refused and the refusal explained where users read |
| the infeasibility hint | disclosed as a heuristic, wrong in both directions, with measured rates |
| LP (`Q = 0`) | solves without a convergence guarantee, stated in `ROADMAP.md` and the book |
| adversarial geometry | the five failing fixtures disclosed in the device user guide |
| door refusals | since RFC 072, each names the condition that caused it, not its class |

**Nothing in the product is currently misleading a user.** The architect went looking for a
P5-ranked defect to put above Decision 0.4 and did not find one.

### 3.3 What the philosophy does, and does not, decide here

**It does not select a direction.** None of the three shapes in §0.4.7 repairs a defect, so
Consequence 1 is silent and cannot rank them; the choice is about capability, and its premises —
who this is for and what they need next — are the owner's, not derivable from the philosophy.
**"Hold" is a legitimate answer and is not negligence**, which the measurements above establish
rather than assume.

**It does say one thing about holding, and it should be said plainly.** The last several cycles have
each produced governance: a citation rule, a version-event rule, a pinned failure set, a trigger
marker. Each was justified, and this cycle's three defects show the class was not imaginary. But P4
asks whether the mechanism is the right one, and a project whose every recent cycle hardens the
rules around a product that has not moved is eventually answering a question nobody asked.
**That is an observation for the owner to weigh, not a recommendation**, and the architect declines
to dress it as one: the register's remaining rows each wait on a stranger, and manufacturing a
reason to move would be worse than holding.

## 4. §9.8 re-examined — the one correction that survived

RFC 075 §9.8 records the residual: a reader lands on `0.32.2`'s page and `cargo add loeres@0.32.2`
fails. It says the remedy a reader gets is **`docs/src/specifications.md`'s** *"What is on
crates.io"* paragraph — **a different document from the one the reader is looking at**. Under
Consequence 2 that is close to a disclaimer filed where the confused person will not read it, and
the architect expected this to outrank all of Decision 0.4.

**It does not, and §9.8 understates its own project's work.** The release-notes generator already
emits, on every page it renders:

> This page records distribution, not publication. Whether this version is on crates.io is stated in
> `CHANGELOG.md`.

**Present in the generator since RFC 056 shipped on 2026-11-30, and verified present at both tag
`0.32.1` and tag `0.32.2`** — so `0.32.2`'s own page carries it. The reader is told, where they are
standing, that the page is not a statement about availability and where the statement lives. The
architect was about to recommend building this.

**Two things follow, and only the second is work.**

1. **The residual is smaller than §9.8 says** and does not outrank Decision 0.4. What remains is
   that a reader must follow one pointer, which is an ordinary cost and not a misleading surface.
2. **§9.8's account of the mitigation is incomplete in a tracked, Accepted RFC.** It is not false —
   the `docs/src/specifications.md` paragraph exists and is accurate — but it answers *"what does a
   reader get"* with the farther of two mitigations and omits the nearer one entirely, in the section
   whose whole purpose is to state the residual honestly. An earlier draft of this paragraph called it
   wrong and named the wrong document; that overstated it. Maintainer-facing, so Consequence 1 puts it
   low. **It is the architect's to correct, and it is not the development team's.**

**Why the page cannot simply be regenerated, which §9.8 also did not state.** Correcting an existing
page through the sanctioned path means re-running the gate for that tag, and
`require_crates_changed_since_previous_tag` runs inside `release_preflight` **before** the mode
branch — so it applies to the bare CI form, not only to `--intended-tag`. A re-run at `0.32.2` now
fails with `VERSION EVENT`, and `release-page.yml` posts only on `conclusion == 'success'`.
**§4.1 forecloses repair of exactly the releases it exists to prevent.** §9.8's conclusion was right;
its stated reason was the weaker of the two available, and the stronger one argues for §4.1 rather
than against it.

## 5. What this test does not decide

Decision 0.4 and the direction question remain the owner's. This test narrows the first to Option A
on reasoning the architect did not originally have, and refuses to rank the second.

**One attribution in an earlier draft of this section was wrong and is corrected rather than
quietly dropped.** It said the test converted a paragraph of §0.4.7 into a retraction. §0.4.7
contains no such claim — checked by reading that section alone rather than the file from it to the
end, which is how the wrong answer was reached. **The claim that a user-facing residual outranked
Decision 0.4 was the architect's own, made in conversation and carried into this test as its
opening expectation.** It is retracted here, where it was made, and no tracked document needs
amending for it.

**§9.8's correction is the architect's own work and waits on no condition**: it is a documentation
defect in an Accepted RFC, and it is made in the same commit as this test rather than scheduled.
