# `0.29.1` — scope and decision points

**Status.** Architect scope, second attempt, 2026-12-10. **Nothing here is authorized.**
Supersedes the first attempt in this file (`2178f79`), which the owner rejected as hasty.

**Amended 2026-12-10** by `rfcs/handoffs/release-0.29.1/philosophy-test.md`, which tested each of
§8's recommendations against the philosophy at the owner's request: **three of five changed.** The
amended passages are §4.1's mechanism, §4.3, §5's statement of cost, and decisions 2, 4 and 5.

## 0. What the first attempt got wrong

The owner's instruction was *"do not take a hasty way"* and *"scope with my fundamental philosophy
kept in mind."* The first attempt was written in one pass and had **four measured defects**, each
an instance of a failure class this project has already recorded.

1. **"`check_door_contract` extends exactly three check sets ... none reads the printed output."**
   True of that one function, **false of the gate suite**: `door_grammar_findings()` is a fourth
   door check, in a different module — `xtask/src/checks/conformance/spec_keys.rs:241`. It asserts
   `loeres_cli::contract::PROBLEM_KEYS` against RFC 058's constrained specification. Searching one
   file and reporting on the suite is the *absence claim without a search* class.
2. **"The gate must build and run a binary, which it does not do today."** Wrong. `xtask` already
   shells out to cargo throughout, and `xtask/src/checks/util.rs:122` is `cargo_stdout`, which
   captures a cargo subcommand's stdout and is already used by `zero-bleed`. `xtask` also already
   links `loeres_cli` as a library (`spec_keys.rs:244`). **The item is materially cheaper than it
   was costed**, and the cost was the main argument for its placement.
3. **The philosophy section was written after the item was chosen.** It justified a conclusion
   instead of producing one — the exact error the `0.28.0` carry-forward cycle caught, where four
   of five positions were wrong because the ordering came from reading a document top to bottom.
   `rfcs/handoffs/post-0.28.0-carry-forward/philosophy-test.md` exists because of that.
4. **It examined two of RFC 047's seven properties.** A, D, E, F and G were never measured, so the
   claim that the printed-output gate was the highest-value next item rested on an unmeasured field.

**This attempt inverts the order:** measure every property first (§2), apply the philosophy to what
the measurement found (§3), and only then scope (§4).

## 1. One near-miss, recorded before its conclusion is used

Measuring property **E** turned up that no document in `docs/src/` or `docs/specs/` names a map
from the newcomer's problem file to the integrator's traits: `quadratic_diag` appears in exactly
one chapter (`docs/src/cli.md`), and that chapter names zero traits. `rfcs/destination-sequence.md:51`
marks Phase III `shipped` with `**Properties.** A, D, E`. **The architect was one step from
reporting a `shipped` phase as carrying an unmet property.**

It is not. RFC 047 §3.1 (`rfcs/accepted/047-the-state-worth-aiming-at.md:183-205`) defines E's
content: a declarative description *"known to be small, sufficient and already gated, and its keys
map onto `BoxBounds` and `LinearInequalities` directly."* **E is the structural map, and it is
gated** — by `door_grammar_findings` binding the door's grammar to RFC 058's specification. Phase
III's `shipped` is correct and the architect's reading was wrong.

What survives is narrower and is **not** a property gap: **E's map is never shown to a user.** RFC
047 names the two traits; the door chapter names neither. §4.3 carries that as an option, correctly
labelled.

## 2. The measured state of all seven properties

Every claim below has the search that produced it beside it. Table source:
`rfcs/accepted/047-the-state-worth-aiming-at.md:167-173`.

| | property | measured | evidence |
| --- | --- | --- | --- |
| **A** | stranger solves their own problem, no Rust, no clone | **met**, for the stated subset | `cargo install loeres-cli`, `docs/src/cli.md`; Phase III `shipped` on publication |
| **B** | every claim a user can read is asserted by a gate | **4 of 5** | see below |
| **C** | published artifact is the reviewed deliverable; anchor covers what users receive | **unmet** | RFC 028 anchors `git archive` of the tree, not the `.crate` users install; Phase IV, `**RFCs.** —` |
| **D** | scope in the user's vocabulary, refusal first-class | **met** | `xtask/src/checks/refusal_vocabulary.rs:8` names *"RFC 047 Property D ... three cases"* and cross-checks real refusal paths; plus `door_exit_status_findings` |
| **E** | graduating costs a translation, not a rewrite | **met** (§1) | RFC 047 §3.1; `door_grammar_findings` |
| **F** | device path's guarantees survive the front door | **met** | `xtask/src/checks/zero_bleed.rs:1` — *"assert no forbidden internal crate dependency edge exists"* — plus the `no-std` gate |
| **G** | the destination's own claims are subject to B | **substantially met** | `xtask/src/checks/doc_currency.rs`, built out across `0.25`–`0.29` |

**Property B, item by item.** Its enumeration is *"the install command, the version pin, the usage
snippet, the printed output, the supported scope."*

| item | gate |
| --- | --- |
| install command | `door_install_findings` (`xtask/src/checks/doc_currency.rs:773`) |
| version pin | `check_readme_requirements` + `release_table_crates_io_paragraph` |
| usage snippet | `door_config_defaults_findings` (`:841`), `door_grammar_findings` (`spec_keys.rs:241`) |
| supported scope | `door_exit_status_findings` (`:862`), `refusal_vocabulary.rs` |
| **printed output** | **none** |

**The absence, with its searches.** The block is `docs/src/cli.md:61-72`, ten lines. `0.500000` —
which only that block prints — appears in **no** `.rs` or `.toml` file in the repository outside
`target/`. Nothing in `xtask/` reads `step_scale = ` or `max_constraint_violation` from the chapter.
**One of the five items property B enumerates has no gate, and it is the one a stranger reads most
literally.**

**It is currently a manual check.** The architect ran that comparison **four times on 2026-12-09**
— `0.28.0`'s published install, `0.29.0`'s local install, `0.29.0`'s published install, and the
registry probe — by hand, 10 of 10 lines by `diff` each time.

**The documented output is correct today**, checked independently rather than assumed: for
`Q = [[3,1],[1,2]]`, `c = [-1.5, 0]` on `[0,1]²`, holding `x₂` at its lower bound gives `3x₁ = 1.5`,
so `x₁ = 0.5`; and `∂f/∂x₂ = x₁ + 2x₂ + c₂ = 0.5 > 0` confirms `x₂ = 0` is optimal. `x = [0.500000,
0.000000]` is the exact optimum and the inactive constraint's `0e0` violation is right. **So a gate
introduced here passes immediately, which is precisely when its firing must be proved by mutation**
(§6).

## 3. The philosophy applied to what §2 found

Three properties are not fully met: **B**'s fifth item, **C**, and nothing else. E's visibility is
an option, not a gap.

- **P5 — users must not be confused or misled; P5 ranks by reach.** **B's printed output has the
  widest reach of anything outstanding**: every user who runs the door compares what they see to
  that block, and nothing stops the two from diverging. **C** reaches every user who installs, but
  its risk is identity, not confusion. E's visibility reaches only users who outgrow the door.
- **P2 — safe and secure.** **Only C engages it.** The first attempt said "P2 is engaged by nothing
  in this scope," which was true but self-fulfilling: P2 was absent *because C had been excluded*.
  Stated plainly here instead: **§5 excludes the only P2 content, and the reason is cycle size, not
  that P2 ranks low.** That is the owner's to overrule.
- **P1 — remove, do not suppress.** The gate **removes** a manual step rather than documenting one.
  A check that lives in the architect's habit is the weakest form of the vacuous assertion
  `0.29.0` item B was about.
- **P3 — robust.** Converts "someone remembers to run a `diff`" into a mechanism.
- **P4 — sophisticated design.** The strongest point, and it came out of §2's measurement: the
  chapter's problem file **exists nowhere else in the repository** — searching
  `quadratic = [3.0, 1.0, 1.0, 2.0]` finds only `docs/src/cli.md` and
  `rfcs/done/064-a-door-a-stranger-can-open.md`. So **the chapter is the fixture**: the gate takes
  the input from the chapter's `toml` fence and the expectation from its `text` fence, and the two
  cannot drift from each other or from the binary. No fixture to maintain in parallel, and no
  second implementation of the door's formatting anywhere.

**Ranking: B's fifth item first, and the order is documented rather than preferred.** RFC 064's own
non-goals (`rfcs/done/064-a-door-a-stranger-can-open.md:390-393`) defer a machine-readable output
and add: *"A second format doubles the text property B requires a gate to assert."* Gating the one
existing format is therefore a **prerequisite** for the door's next feature; doing it in the other
order creates two ungated formats. Phase VI's text (`rfcs/destination-sequence.md:102-103`) also
claims *"Properties B and C completed"*, which cannot be reached while an item of B is unasserted.

## 4. Scope

### 4.1 Item 1 — gate the printed output (completes property B)

Asserts `docs/src/cli.md:61-72` against the real binary's real output. **Needs an RFC**, written in
this cycle as RFC 064 was in `0.28.0`'s: it adds a gate, and gates here come from RFCs (052, 062,
063, 064).

**The design question the RFC settles, with the costs §2 corrected.**

- **(a) Extract the chapter's `toml` fence, run the installed-shape binary on it, `diff` stdout
  against the chapter's `text` fence.** *Recommended.* Asserts the artifact's own behaviour, with
  one source for input and expectation. *Cost:* the gate builds and runs `loeres-cli`, which adds
  build time to whichever command carries it; `cargo_stdout` returns `None` on non-zero exit, so
  the documented `status = 0` run is fine but the helper's failure mode must be distinguished from
  a mismatch, or a broken door reports as a missing gate rather than a failure.
- **(b) Recompute the solve in `xtask` and format it there.** **Rejected:** a second
  implementation of the door's formatting is a resemblance check — what RFC 047 §3.1 calls *"two
  TOML formats that look alike and differ subtly ... the confusion property D forbids"*, and the
  reason `loeres_cli::contract` exists.
- **(c) Expose the door's formatting through `contract` so the gate calls it.** **Rejected:**
  widens the published surface `0.29.0` item A deliberately narrowed, for a gate's convenience.
  Named so it is refused on the record rather than by silence.

**Mechanism — amended, and it is no longer a gate.** The first version of this section asked
where to place a new `xtask` gate: `check` (every developer pays the build) or `release-gate`
(cheaper, but the claim is then unasserted between releases). **Both were the wrong mechanism.**
`crates/loeres-cli/tests/exit_statuses.rs:30` already runs the real binary through
`env!("CARGO_BIN_EXE_loeres")`, so the door's own crate already holds the idiomatic way to assert
the door's observable behaviour.

**Recommended: an integration test beside it**, reading `docs/src/cli.md`, extracting both fences,
running the binary and comparing. It adds **no gate, no 22nd summary line and no `xtask`
machinery** (P1); it is asserted by **every `cargo test`, every CI run and `release-gate`** rather
than only at a cut (P3, strictly better than the gate placement recommended before); and it costs
~nothing, because `xtask/src/checks/release_gate.rs:93` already runs `cargo +stable test
--workspace --all-features`, which builds bin targets. `xtask/src/checks/basic.rs:7` runs only
`cargo check --workspace`, which performs no codegen — which is what made the `check` placement
genuinely expensive and is why that cost had to be measured rather than assumed.

A test is not a reported summary line, so nothing announces it. That is already the pattern for
assertions of this class: `xtask/src/checks/refusal_vocabulary.rs:5` — *"**Not a gate, and not a
reported command.** `#[cfg(test)]`-only"* — is how property **D** is asserted today.

### 4.2 Item 2 — close item D by measurement

`0.29.0` shipped item A, so `loeres-cli` exposes no supported library API and ED-001's *"five
public crates"* in `docs/specs/loeres-external-design-v1.md` should now be plainly correct.
**Measure and record; edit only if the measurement says to.** The architect already retracted one
wrong reading of this line, so the measurement goes in the handoff rather than the conclusion.

### 4.3 Item 3 — optional: make E's map visible

**Amended: recommended in, having been wrongly recommended out.** The first version deferred
this because it *"adds a second gated claim to a release whose point is finishing the first"* —
cycle coherence, which is P4, ranked above P5. The philosophy ranks the other way.

Add a short "graduating" pointer to `docs/src/cli.md` naming `BoxBounds` and
`LinearInequalities` — the traits RFC 047 §3.1 says the keys map onto, both verified present at
`crates/loeres/src/problem.rs:121` and `:136` before being recommended as text.

**Why it is P5 and not decoration: the asymmetry.** `docs/src/getting-started.md:11-14` already
points *into* the door for a reader who does not want to write Rust. **Nothing points out of it.**
A user who outgrows the door reaches §6, *"What this door does not do"*, which lists limitations
and no path onward — so the map RFC 047 asserts, and `door_grammar_findings` gates, is invisible to
the person it exists for.

**Placement is constrained, and the constraint is itself the P5 finding.** The chapter's audience
is explicitly someone with *"no wish to write Rust at all"*. A trait pointer inside the door's
instructions would **add** confusion. It belongs at the **end of §6, as an exit** — "if you outgrow
this, here is where the same problem is expressed in Rust" — not among what a first-time reader
must understand.

**It still writes a claim a user can read**, so property B wants it asserted: that the two named
traits remain public, which `xtask/src/checks/public_api.rs` already tracks. Small, and the same
cycle that finishes B's fifth item is the coherent place for it after all.

### 4.4 The nit

`docs/src/development.md:166` is 87 characters where its paragraph wraps at 75–79 (review `158`
§4). Include or drop; no argument either way.

## 5. Deliberately out of scope, and the cost of that

**Phase IV / property C.** `rfcs/destination-sequence.md:106-107`: *"Phases IV and V are the
expensive half and the half with standing obligations."* C is the gap the architect met by hand on
2026-12-09 — verifying the published artifact — and recorded in review `157` as something no gate
here can assert.

**Amended — the first version overstated this.** It said the gap *"stays closed only by the
architect remembering to check by hand"*, which reads as *users are exposed*. **Measured:** the
crates.io index entry for `loeres 0.29.0` carries
`cksum 929ad06ecde5e4078429ec2a1259d1a3e60bf3268232630f86154c77f1e888b2`, which cargo verifies on
download. Registry and transport integrity are **already mechanical** and depend on no one
remembering anything.

**What property C actually adds** is provenance and an independent trust root: our own anchor over
what users receive, tied to the reviewed deliverable and verifiable without crates.io as the sole
record. Real, and worth its own cycle — **not a hole admitting an attacker today.** Stating it the
first way was the blast-radius error this project has recorded before: a gap described without
saying what it does **not** reach.

So this release contains no P2 *content*, which is not the same as leaving users exposed. The
argument for excluding it stands: it needs its own RFC, its own cycle and a deliberate
authorization, and item 1 does not depend on it. **Decision 3 is where the owner overrules this.**

**Still recorded, still unscheduled:** `device-size-reference` has no runnable test target
(`publish = false`, outside the main workspace, no gate sees it); the apex-field content gap, where
`0.29.0` item B3 reworded the claim rather than enforcing it, by authorized decision 3.

## 6. Version — `0.29.1`, with a counter-precedent on the record

`docs/src/development.md:377-381`, verified verbatim today rather than cited from memory:

| The slice | Next release | Who bumps |
| --- | --- | --- |
| fixes a defect, or only measures or documents | the patch already on `main` | nobody; the placeholder was right |
| **adds** functionality a caller can call | a minor | the first such slice |

Every item in §4 adds a gate or edits documentation. `xtask` is `publish = false`, so **nothing a
caller can call moves**, and the placeholder `main` already carries is right: **`0.29.1`**. The
on-point precedent is `0.25.2` (2026-12-03), a release whose content was `release.yml`,
`release-page.yml` and one `GH_REPO`, shipped as a patch.

**The counter-precedent, named rather than left to be found.** The same section cites **`0.20.0`** —
*"RFC 017 is implemented as a verification-only conformance hardening release. Runtime crate APIs
are unchanged."* — which shipped as a **minor**. Under the table above it would be a patch. The
section cites it to make a different point (that a minor does not imply breakage), and the table is
the current statement while `0.20.0` (2026-07-04) predates it. **The architect reads the table as
governing and `0.20.0` as history**, and flags it because a later reader comparing the two will find
the tension whether or not this document admits it.

If the owner adds item 3 **and** it exposes anything callable, or pulls in Phase IV work that does,
the release becomes `0.30.0` and the four gated bump sites in `development.md:383-397` apply before
the cut.

## 7. Schedule, measured rather than asserted

Cadence, from `CHANGELOG.md`: `0.25.1` 12-01, `0.25.2` 12-03, `0.26.0` and `0.27.0` 12-05, `0.27.1`
12-06, `0.27.2` 12-07, `0.28.0` and `0.29.0` 12-09 — **a release every one to two days, twice two in
one day.** RFC turnaround, from `git log --diff-filter=A`: RFCs 062, 063 and 064 were each added and
reached `rfcs/done/` **on the same day**.

So the proposal, against that measured cadence and not an invented one:

| | step | earliest |
| --- | --- | --- |
| 1 | RFC for item 1 — architect writes; **owner authorizes acceptance** | 2026-12-10 |
| 2 | implementation handoff → dev team → architect review | 2026-12-10/11 |
| 3 | cut plan, §6 **derived** from the assertion enumeration again, not copied from `0.29.0`'s | 2026-12-11 |
| 4 | cut, then publication — **authorized separately**, as always | 2026-12-11/12 |

**The architect's one scheduling reservation.** Three releases inside four days is within this
project's own cadence, but `0.28.0` and `0.29.0` both shipped on 12-09 and each consumed a full
review cycle. **Nothing here is urgent**: the gated claim is correct today (§2), so the cost of
waiting is the window in which it could drift unnoticed, not a live defect. If the owner prefers to
let the tree settle, step 1 can stand alone — the RFC is written and accepted, and the release
follows when they choose. That is a real option and not a stalling one, because this time the RFC
has a scheduled release to land in; what the owner rejected was an RFC with none.

## 8. Decisions, the owner's

1. **Authorize item 1 and its RFC?** If no, there is no release: §4.2–4.4 alone do not justify a
   cut and should ride along with whatever comes next.
2. **~~Item 1's placement~~ — dissolved, not answered.** This asked the owner to carry a
   robustness-versus-build-time trade between `check` and `release-gate`. The trade was an artifact
   of the architect's framing: an integration test beside
   `crates/loeres-cli/tests/exit_statuses.rs` is cheaper *and* more robust *and* adds no `xtask`
   machinery (§4.1). **Nothing is left here for the owner to decide**, and the question is recorded
   rather than deleted because it was put to them once.
3. **Phase IV now anyway?** §5 says no and states the cost of that: no P2 content in this release.
   If yes, this document is rewritten and the release is `0.30.0`.
4. **Item 3 (E's visibility) in or out?** **Amended: recommended in** (§4.3). The previous
   recommendation ranked cycle coherence above user reach, which inverts the philosophy. The real
   finding is that the book points into the door and never out of it. Placement is constrained to
   the end of §6 so it does not confuse the audience it serves.
5. **Cadence** — **amended: the architect recommends proceeding on the measured cadence** (RFC
   today, review 12-10/11, cut 12-11/12). The previous version offered two options with no
   position, which failed the division of roles rather than any limb: making the schedule is the
   architect's part. A one-item patch is the low-risk shape — this project's expensive cut errors
   came from complex plans (`0.26.0` cost a tag; `0.27.0`'s §6 omitted six steps) — and deferring
   now buys nothing, since the RFC has a release to land in. The reservation stays and is narrow:
   nothing is urgent, because the claim is correct today, so waiting costs a drift window and not a
   defect.

## 9. Risks

- **The gate passes on introduction** (§2), so a green result proves nothing by itself. **Its
  firing must be proved by mutation** — perturb one documented line, see the gate fail, restore —
  and the handoff must require that proof, as `0.29.0` item B's did. Four entries in the architect's
  own error record are detectors trusted before they were made to fire.
- **A detector proved to fire can still have the wrong scope.** Ten lines are documented; the proof
  must perturb more than one of them, or the gate may assert a prefix.
- **Running the binary inside a gate couples gate success to build success.** `cargo_stdout`
  returning `None` must be reported as a distinct finding from a mismatch, or a door that fails to
  build reads as a gate that found nothing wrong.
- **This document's own method.** §2 corrected three of the first attempt's four defects by
  searching rather than recalling; the fourth (§1) was caught only by reading RFC 047 §3.1 before
  reporting a phase as defective. **The method's failure mode is a property measured against the
  wrong definition** — met in the tree's own sense and reported unmet, which is how a false
  accusation enters a scope document. §1 is in this file so that near-miss is on the record.
