# Release `0.26.0` — cut plan

**Status.** Authorized by the owner 2026-12-04. Not executed.
**Authority.** `rfcs/handoffs/release-0.26.0/scope-and-decision-points.md`;
`docs/src/development.md`; RFC 021 §7; RFC 057.
**Whose file this is: the architect's.** The schedule and the steps are mine; the authorization is
the owner's, and §2.1's one open scope item still is.

## 0. Position — the scope is already implemented

Unlike `0.25.2`, this plan is written **after** its content landed, so there is no precondition to
wait on. Measured at `d8be653`, `main`, clean, CI 3/3:

| Scope file | Delivered by | State |
| --- | --- | --- |
| §1.1 the format states the class | RFC 058 S1 | accepted, review 143 |
| §1.2 symmetry validated | RFC 058 S2 | accepted, review 143 |
| §1.3 refusal vocabulary | RFC 058 S3 | accepted, review 143 |
| §1.4 corpus is the contract | RFC 058 S4 | accepted, review 143 |
| §1.5 `cargo xtask watch-runs` | RFC 059 S5 | accepted, reviews 141-142 |
| §1.6 the five `0.25.2` repairs | RFC 059 S1-S4 | accepted, reviews 141-142 |

**Nothing in §1 is outstanding.** The release is cuttable as soon as §2.1 is settled.

## 1. Position facts to check at execution, not assume

Measured 2026-12-04 at `d8be653`. **Check each; do not trust this table at execution time.**

1. `CHANGELOG.md:14` reads `## [0.25.3] — unreleased`, with `**Release status:** unreleased`
   beneath it.
2. **Six** `0.25.3` strings in `Cargo.toml`: `:35` (`workspace.package.version`) and `:44`-`:48`
   (the five path dependencies on this workspace's own crates).
3. **Seven** `APEX_DOCS` (`doc_currency.rs:20-28`) each carry `> This tree: **0.25.3**.`
4. The apex currency block reads `Last reconciled repository release: **0.25.2**.` and
   `Implemented scope: **RFCs 001-046, 048-057**.`
5. **Eight** tracked `Cargo.lock` files: the workspace root, `device-size-reference/`, and the six
   `examples/*/`. The eleven under `.git-exclude/` are untracked and are **not** touched.
6. `rfcs/done/`'s highest number is **057**; `058` and `059` are in `rfcs/accepted/`.
7. `rfcs/accepted/` also holds **047**, which is **not** part of this release and must stay.

## 2. Scope

What ships is §1.1-§1.6 as delivered above, plus the mechanical cut. **No new code.**

### 2.1 The one open scope item — a general-`Q` fixture

The owner is deciding whether `0.26.0` also ships **one correlated-`Q` conformance fixture**
(architect review 143 §6.1, RFC 058 Amendment 5 A5.3). My recommendation is **yes**.

**Why it belongs here.** RFC 058 §2.2 stated its defect in two halves and this release closes one:
the **format** can now state a general `Q`, while the **corpus** still cannot — all 48 constrained
fixtures write `quadratic_diag`. Moving RFC 058 to `rfcs/done/` with half its stated defect open
is the kind of claim this project refuses elsewhere. A correlated `Q` is also the **only** thing
that makes S2 meaningful: a diagonal `Q` cannot be asymmetric, so `SymmetryCoverage::Checked` on
one proves nothing.

**Why the risk is lower than it looks.** Every constrained fixture runs through **both** the device
and cluster kernels against its pinned optimum (`conformance/README.md:53-56`). A wrong pinned
optimum is therefore contradicted by both kernels and fails loudly; it cannot ship quietly. The
cost is the derivation's labour, not the chance of publishing a false number.

**Cost if taken:** an exact rational optimum by active-set enumeration over rows and box faces in
`Q`'s metric; one `CONSTRAINED_SPEC` entry for `problem.quadratic` and `problem.linear`; and RFC
058 §4.5 item 5's figure moving from "all 61 `NotApplicable`" to 61 of 62, which needs an
amendment. **Cost if declined:** `rfcs/done/` gains an RFC whose §2.2 defect is half open, and S1's
keys ship with no corpus witness.

**This plan works either way.** If taken, it is a handoff of its own and must be reviewed and
accepted **before** step 1 below. If declined, the plan proceeds from step 1 unchanged, and RFC
058's move to `done/` must carry a sentence saying the corpus half is deliberately deferred.

## 3. The three decision points are settled — and one arrived by a route worth naming

Scope file §3 recorded three owner decisions. All are now answered:

- **§3.1 the objective's user-facing shape — Option A**, settled by RFC 058 S1: general `Q` and `c`
  with `quadratic_diag`/`center` retained as defined sugar. Exactly the recommended option.
- **§3.3 open the door, or settle the contract — contract only**, settled by RFC 058 §6's
  non-goals: no front door, no `[[bin]]`, no sixth published crate.
- **§3.2 where the PSD precondition is enforced — effectively Option C, and it was not chosen
  directly.** RFC 058 §6 makes PSD an explicit non-goal and §8 argues symmetry is the right first
  half. §3.2's recommended Option A was "validate in the front-door path only" — **and §3.3's
  answer removes that option, because there is no front door for it to live in.** Option B
  (kernels) violates property F. So C is what remains, not what was preferred.

**This is worth stating plainly rather than letting it pass as a settled recommendation.** §3.2
flagged C as "the one option that trades directly against 'safe and secure'", because a stranger
can hand the solver a non-PSD `Q` and receive a confident answer to a problem that has no minimum.
After `0.26.0`, **symmetry is checked on request and PSD is not checked at all.** The release notes
and `conformance/README.md` must say so in a user's words, and §9 carries it as the first open item
rather than a loose end. It is not a reason to delay this release: the honest documented
precondition is strictly better than today, where neither half is checkable.

## 4. What is different about this cut: it carries a version bump

`0.25.1` and `0.25.2` were patches, and each was opened by its predecessor's post-release commit at
exactly the version it would release, so neither cut touched a version string. **This one does.**

`0.25.2`'s post-release commit opened the tree at `0.25.3`, a **patch** placeholder. Releasing
`0.26.0` therefore means the cut itself must:

- **rename** `CHANGELOG.md:14`'s heading rather than merely date it;
- bump **six** `Cargo.toml` strings `0.25.3` → `0.26.0`;
- move **seven** apex `This tree` markers `0.25.3` → `0.26.0`;
- relock **eight** lockfiles.

Scope file §0 named this: "the placeholder assumed the cheaper release. Not a defect — a step the
cut plan must carry." It is carried here, in step 2.

## 5. Gate couplings that will bite, measured

Read these before executing. Each is a real failure mode of `doc-currency`, not a caution.

1. **`This tree` must *strictly* exceed `Last reconciled`** — `doc_currency.rs:518-523`, with the
   comment recording that there is "no release-mode exception". So during the cut, with
   `This tree` becoming `0.26.0`, **`Last reconciled` must stay `0.25.2`.** It advances only in the
   post-release commit, and **in the same commit as `This tree` moves to `0.26.1`** — set
   `Last reconciled = 0.26.0` while `This tree` is still `0.26.0` and the gate fails on
   `0.26.0 <= 0.26.0`.
2. **`Implemented scope` is derived from `rfcs/done/`'s filesystem contents** —
   `implemented_scope_at` reads the directory. So moving `058` and `059` into `rfcs/done/` and
   updating the seven apex docs to `RFCs 001-046, 048-059` **must be one commit**. Either half
   alone fails the gate.
3. **`changelog_marks_released` is called on `Last reconciled`, not on the version being cut** —
   so `0.26.0`'s heading may and must keep `**Release status:** unreleased` through the cut, while
   `0.25.2` stays marked released. Step 7 sets `0.26.0`'s status.
4. **`047` stays in `rfcs/accepted/`.** The scope string skips it (`001-046, 048-059`) precisely
   because it is not implemented. Moving it would be a false claim in seven documents at once.

## 6. The cut, in order

1. **RFCs `accepted/` → `done/`, all three in one commit with step 2.** *(Corrected 2026-12-05:
   this step named five amendments and two RFCs. RFC 058 gained Amendment 6 after this plan was
   written, and RFC 060 is new scope — see §7.1.)*
   - `rfcs/accepted/058-a-format-that-can-state-the-class-we-claim.md` → `rfcs/done/`, Status line
     naming **all six** amendments (`Amendments 1-6`) and stating that implementation of the
     amended provisions shipped.
   - `rfcs/accepted/059-assertions-that-hold-what-they-claim.md` → `rfcs/done/`, Status line naming
     **both** amendments (`Amendments 1 and 2`).
   - `rfcs/accepted/060-a-readme-that-names-an-installable-minor.md` → `rfcs/done/`, Status line
     naming **Amendment 1** (`Amendment 1`). *(Corrected 2026-12-05: this step said RFC 060 carries
     no amendments. Architect review 145 added one — see RFC 060 `## 0.1 Amendment 1`.)*
   - All three `rfcs/README.md` rows moved to the Done table.
   - Status spelling becomes `Implemented (v0.26.0).` — **with** the trailing period, unlike an
     `Accepted` line, which must not have one (`parse_design_freeze` strips `)` and nothing else).
   - `check-rfcs` enforces that every `0.N Amendment` heading in a `done/` file is named by that
     file's Status line. **Six plus two plus one is nine** headings to name; miscounting fails the
     gate. The accepted range form (`Amendments 1-6`) is what `amendments_named_in_status` reads.
2. **Apex `Implemented scope` → `RFCs 001-046, 048-060`** in all seven `APEX_DOCS`,
   byte-identical, **and** `This tree` → `0.26.0` in the same seven. `Last reconciled` stays
   `0.25.2` (§5 item 1).
3. **Version strings:** the six in `Cargo.toml` → `0.26.0`.
4. **`CHANGELOG.md`:** rename `## [0.25.3] — unreleased` to the dated `0.26.0` heading with a
   subtitle. Proposed:

   ```text
   ## [0.26.0] — <date> — A format that can state the class we claim
   ```

   Keep `**Release status:** unreleased`; step 7 sets it. **Read the entry as the release page
   would render it**, not only as a CHANGELOG section: `render_release_notes` copies it verbatim,
   so a deictic self-reference that reads correctly here is wrong there
   (`release-0.25.1/cut-plan.md` §5.1 — the defect only a hand-read caught).
5. **Relock all eight lockfiles**, each with `--workspace`. Unscoped, `cargo update` relocks every
   third-party dependency the ranges permit. Afterwards verify **every changed line is a version
   string on this workspace's own five crates**; `0.24.2` and `0.25.0` each came out at 27 lines,
   and this is a minor, so expect the same shape, not the same count.
6. **Check, do not edit:** §1's seven facts, now as post-edit expectations.
7. **Refresh what `supply-chain` reads, then gate on its own exit status**, never through a pipe:

   ```sh
   cargo deny fetch all
   cargo deny --version          # record it; §8 of the 0.25.2 plan means nothing else does
   cargo xtask check             # expect exit 0 and 21 PASS lines
   ```

   `cargo deny`'s yanked and advisory checks read the crates.io index and the advisory database, so
   a local PASS is only as current as those are — on 2026-12-03 a stale local index passed at exit
   0 while `ci` failed `3e95fc0` with `error[yanked]` on `pin-project-lite 0.2.17`. The tagged
   run's conclusion is the release predicate (RFC 057 S1), so a stale local PASS buys a red tagged
   run.
8. `cargo +stable xtask release-gate --intended-tag 0.26.0` → PASS. Whole stream to a file; commit
   first, the gate refuses a dirty tree. **Read the rendered `RELEASE_NOTES.md`** in the evidence
   bundle before tagging.
9. Commit, push `main`. The `pre-push` hook runs the four document gates and is silent on success.
   **Then** `cargo xtask watch-runs "$(git rev-parse HEAD)"` — RFC 059 S5's first live exercise, and
   the first cut where the three runs are read by an asserting command rather than by eye. If it
   disagrees with `gh run list`, believe `gh` and report the gap.
10. **Recompute the RFC 028 anchor by hand** at the revision to be tagged, three ways: the archive
    bytes, `gunzip -c <archive> | sha256sum`, and `git archive --format=tar <rev> | sha256sum`. The
    last two must agree, and that value is what the release page states.
11. **Tag `0.26.0`** annotated and signed; confirm it peels to the intended revision; push it.
12. **Wait for the tagged `release.yml` run** with `gh run watch --exit-status` before any
    `distributed` claim (RFC 021 §7). **Then** read the `release page` run's job. Only then is the
    page's existence a fact rather than an expectation.

**Publication is not in this plan.** `docs/src/development.md` reserves `cargo publish` to the
architect and the owner, run separately from distribution, and it is irreversible — a version can
be yanked, never replaced.

## 7. The post-release commit

Identical in shape to `release-0.25.2/cut-plan.md` §6 with the versions moved, and **one extra
line of care** because this is a minor:

- `Last reconciled repository release:` → `0.26.0` **and** `This tree:` → `0.26.1` in the same
  commit, in all seven apex docs (§5 item 1).
- `CHANGELOG.md`: set `0.26.0`'s `**Release status:**` to its released form, and open
  `## [0.26.1] — unreleased`.
- The six `Cargo.toml` strings → `0.26.1`.
- All eight lockfiles again, `--workspace`, same verification as step 5.
- `docs/src/specifications.md` gains the row `| \`0.26.0\` | <date> | 001-046, 048-059 |`.
- `README.md` is **not** touched — and after RFC 060 that is correct for the reason §7.1
  gives, not by omission: clause 1 keys on the newest **published** version, which stays
  `0.25.2`, so `README.md`'s four `0.25` sites are right both before and after this cut.
  **Read §7.1 before executing §7.** This line and `Last reconciled` → `0.26.0` contradicted
  each other before RFC 060; they no longer do.

**The placeholder question, decided deliberately this time.** `0.26.1` is the honest placeholder:
it claims the smallest possible next release. Opening at `0.27.0` instead would pre-commit to a
minor nobody has scoped. If the next release turns out to be a minor, its cut carries the bump —
which is exactly the cost §4 just paid, and it is the cheaper mistake of the two.

## 7.1 Closed — `0.26.0` distributed and published 2026-12-05, after one withdrawn attempt

**This cut is complete.** `0.26.0` is tagged (`51ff3f0`), distributed, and **published to
crates.io** — all five crates, verified present in the registry index rather than from `cargo`'s
own output. The post-release commit landed in full at `468749b`. Kept as the record of how it got
there, because the route is the lesson.

### 7.1.1 The first attempt, and its withdrawal

Tagged 2026-12-04 at `2a9e3e0`, distributed, then **withdrawn on the owner's instruction** on
2026-12-05: tag `9573e11`, its signature, the remote ref and the release page all deleted, on the
ground that there was no production use. Measured before deleting: the release carried **no
assets**, so no artifact could have been consumed.

**RFC 021's boundary (RFC 019 §:373-378) says a created tag is immutable and that an incident may
not be "repaired by moving the tag"; RFC 000:219 says a created tag "is never moved, rewritten, or
reused."** Reusing `0.26.0` departed from a `done/` RFC. It was an **owner-authorized exception for
a pre-production, pre-1.0 library with no consumers**, recorded here rather than left as a silent
precedent.

**The second cut was far smaller than §6 describes**, because the withdrawal deleted the tag and
page but **not the content commit**. RFCs 058 and 059 were already in `done/`, the six `Cargo.toml`
strings and all eight lockfiles were already at `0.26.0`. Only RFC 060 and the scope string
remained. **Re-deriving the state from the tree rather than from the plan was the whole job.**

### 7.1.2 Why the first attempt's post-release commit could not complete

Three assertions chained, each found by running the gate:

```text
README VERSION: README.md:25 `loeres-cluster` requires `0.25`, expected the released minor `0.26`
RELEASE TABLE: docs/src/specifications.md's last row is `0.26.0`, but the apex block's last
  reconciled release is `0.25.2`
RELEASE TABLE: CHANGELOG.md marks `0.26.0` released, but docs/src/specifications.md's table has
  no row for it
```

Marking a version released forced a table row, which forced `Last reconciled` to name it, which
forced `README.md` to advertise a minor crates.io did not have — the precise failure RFC 049 §3.1
rejected `workspace.package.version` to avoid. **§7's "`README.md` is not touched" and its
`Last reconciled` → `0.26.0` had always contradicted each other**; both were carried from
`release-0.25.2/cut-plan.md`, where the minor did not move, and this was the first minor since
RFC 049 S4 existed, so the coupling had never fired. **The gate caught it; the plan did not.**

### 7.1.3 How it was resolved, and what RFC 060 bought

**RFC 060** rekeyed clause 1 from `Last reconciled` to `newest_published_version`, so the README
names what a user can *install* rather than what the repository has *released*. Then publication
was authorized, and with `0.26.0` on crates.io all three assertions hold at once: `Last reconciled`
`0.26.0`, the table's `0.26.0` row, and a README at `0.26` that resolves.

**RFC 060 still earned its place even though publication followed.** It is why the cut no longer
*depends* on publication in either direction: had the owner declined, the post-release commit would
have completed anyway with the README correctly left at `0.25`. The two were coupled by accident,
not by design.

### 7.1.4 Corrections this cut forced, for the next one to inherit

- **§6 step 1 was wrong three times** — about RFC 058's amendment count (six, not five), about RFC
  060 carrying none (it carries Amendment 1), and about the heading total (nine). It is corrected,
  but the durable lesson is that **§6 and §7 are claims, not bookkeeping**, and §1's
  check-each-at-execution rule should have covered them from the start.
- **The CHANGELOG heading inherited `2026-12-04`** from the withdrawn attempt while the real tag
  and distribution were `2026-12-05`. Heading, status line and the table's `Shipped` cell are all
  `2026-12-05`; `release_table_shipped_is_distributed` checks that cell against the **distributed**
  date, not the tagged one. The posted page, rendered from the tagged tree, carried the stale date
  in its title line and was corrected in place — a one-line edit, anchor untouched.
- **`docs/src/documentation-convention.md:137`** said the README names "the released minor",
  false after RFC 060 S1, in a user-facing page **no gate reads** (it is outside `APEX_DOCS`).
  Corrected; the absence of a gate over it is open for `0.27.0` (architect review 145 §6).

## 8. Risks

- **Functional — Low.** No code changes in the cut. The content was gated and accepted across
  three review rounds (141, 142, 143).
- **Business — Low to Medium.** A caller passing an asymmetric `Q` to `require_symmetric` now gets
  a refusal — intended, and a minor, so Cargo will not hand it to a `"0.25"` requirement unasked.
  Two new public symbols enter `loeres`, which a minor permits.
- **Operational — Medium, and higher than `0.25.2`'s.** This cut carries a version bump the last
  two did not (§4), and four distinct gate couplings can fail it (§5). The mitigation is that each
  coupling fails **loudly at `cargo xtask check`**, before anything is tagged.
- **Security — Low, and improved**, with one honest exception: PSD remains unchecked (§3). The
  release must say so rather than let "symmetry is validated" be read as "the Hessian is
  validated".

## 9. Open after `0.26.0`

1. **PSD.** §3 above. The first open item by weight, not by accident: after this release symmetry
   is checked on request and PSD is not checked at all, and §3.2's Option A has nowhere to live
   until a front door exists.
2. **The corpus half of RFC 058 §2.2**, if §2.1 is declined.
3. **No gate records a published crate's public API** — `public_api.rs` is a token scan, so this
   release widened `loeres` by two symbols with every gate green (RFC 058 A5.4).
4. **RFC 059's two deferred follow-ups:** the `IMPLEMENTED`/dispatch symmetry assertion, and moving
   `workflow_files_are_required_inputs` so it fires in `check` and not only in `release-gate`
   (review 142 §4.1 — my placement to revisit).
5. **S4 runs under `cargo test`, not in the conformance gate's run path**, so `[conformance] PASS`
   does not cover it (review 143 §6.3). Placement, not a hole — CI and `release-gate` both run it.
6. Everything in `release-0.25.2/cut-plan.md` §8 that §1.6 did not take, and the long-parked set:
   the moving `channel = "stable"` pin; branches and pull requests with a required check; RFC 047's
   Phases IV-VI; the deictic self-reference class; `T4`-`T7`'s definitional home; `Carries RFCs`
   unverified; the `0.25.0` scope file's §1.1 linear-objective step; the reproducibility question;
   the silent `pre-push` hook; `CAPTURED_EXAMPLES`'s and `PUBLISHED_CRATES`'s completeness;
   `destination-sequence.md`'s phase-`State` assertion.
