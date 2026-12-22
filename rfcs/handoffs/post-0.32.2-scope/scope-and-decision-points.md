# Scope and decision points — post-`0.32.2`

**Architect, 2026-12-22.** Derived at `01c09eb`, the `0.32.2` cut commit. **Every closure check in
§1 was re-run at this tree, and every figure in §3 and §4 was measured.** Written because the
owner asked for `0.33` to be scoped against the project's fundamental philosophy; §5 is that test.

## 0.3 Amendment 3 — `0.33.0`'s cut trigger, now enforced rather than written (2026-12-23)

RFC 075 S1-S6 landed in `817ae2c` and the architect reviewed it as Go. One consequence is
scheduling, which is the architect's to record.

**T3 — `0.33.0` is cut when the first tracked change lands under `crates/`, and not before.**
Measured at `817ae2c`: **zero** files under `crates/` have changed since `0.32.2`, against 26
elsewhere — 7 `docs/`, 6 `examples/`, 5 `rfcs/`, 3 `xtask/`, and the manifest, lockfile, roadmap and
changelog. §4.1 would therefore refuse a `0.33.0` candidate today, which is the mechanism working
rather than a fault.

**This is not a delay imposed on anything a user is waiting for.** The crates on crates.io are at
`0.32.1` and their source is identical to what this tree carries; the work accumulated in this cycle
is tooling and documentation, which a reader of the repository already has at `main`. Nothing is
withheld by waiting, and under RFC 075 §9's absolute decision there is nothing to publish while the
crate source has not moved.

**What changed about this project's trigger discipline.** Two scope documents in a row omitted a cut
trigger, the second after a cut plan had named the hole in writing. **T3 is the first trigger this
project cannot forget**, because `release-gate` refuses the candidate rather than a reader noticing
the omission — and §4.3 independently refuses a tree that carries an unreleased entry with no trigger
stated. The architect verified §4.3 discriminates: with an unreleased entry present and this
document's trigger intact it reports nothing, and with the trigger span removed it names this file.

**The number does not move.** The additive change already accumulated claims the minor, so a bug fix
arriving under `crates/` as the triggering change does not reduce `0.33.0` to a patch; it ships
inside it.

## 0.2 Amendment 2 (2026-12-22) — `0.33.0` exists, and §4 was wrong to say otherwise

**The owner ordered a `0.33` scope several times. This document answered *"there is no `0.33.0`"*
and presented the refusal as a measured finding.** That answer was wrong, and §4 is corrected here
rather than defended.

**The error was a missing category.** §4 reasoned that nothing user-observable was added, therefore
everything in sight was patch-shaped. That framework has two boxes — **a fix**, and **nothing** —
and the work this cycle actually produced sits in neither. RFC 074's enforced citation rule, the
changelog-link check, the claim table's disposition, the release page's changed output: none is a
bug fix, and none is nothing. **It is additive change to what this project enforces and asserts,
and semver puts additive change in the minor.** The same architect who wrote §4 cut `0.32.2` and
then documented that its patch number described nothing — the contradiction was in one cycle's own
output and went unnoticed until the owner named it.

**Measured.** `0.32.1` → `0.32.2` touched **12** paths under `rfcs/`, **8** under `docs/`, **3**
under `xtask/`, one workflow, one `ROADMAP.md`, and **zero** under `crates/`. Over the same span the
documentation convention's claim table went from **6** enforced rows to **7**, and two checks began
refusing input that previously passed. Nothing in any published package changed; what changed is
what the project holds itself to.

**Corrected rule, replacing §0.1's T1.** Three categories, not two:

- **A change under `crates/`** — a version event, its position decided against the published API by
  the rules `docs/src/development.md` already states.
- **Additive change to what the project enforces or asserts** — a newly enforced rule, a new check
  that refuses what used to pass, a changed release artifact. **A minor.** Not a patch, because no
  incorrect behaviour was fixed; not nothing, because what the project guarantees moved.
- **A correction to a false or stale statement** — not a version event on its own. It reaches every
  reader from `main`, measured: no workflow builds or deploys the book.

**`0.32.2` mixed the second and third categories, so it was a minor wearing a patch number.**

**What `0.33.0` contains.** RFC 075's mechanisms and §3's three claims, all of which are the second
category: each makes a gate refuse what it used to accept. **The tree should declare `0.33.0`, not
`0.32.3`** — `check_apex_currency` is satisfied either way, since both strictly exceed `0.32.2`, so
the choice is a statement about what comes next and not a constraint.

**What this amendment does not decide, because it is outward-facing and the owner's.** `0.32.2` is
tagged, its release page is public, and crates.io never received it. This project already has a
mechanism for a version that should not stand — **`withdrawn candidate`**, carried today by `0.10.2`
and `0.20.1` — so the number is recoverable in principle. §7 decision 0.2 states both options with
their costs. **The architect's recommendation is to withdraw it**, because leaving a spent number
explained by a disclosure paragraph is the documentation analogue of `#[allow(dead_code)]`, which
P1 refuses, and because a reader can still open that page and watch `cargo add loeres@0.32.2` fail.

## 0.1 Amendment 1 (2026-12-22) — what a version number describes, and when the next one is cut

**Two defects, the second larger than the first and found by the owner.**

**Defect 1 — no cut trigger was stated.** §4 said the next version is `0.32.3` and never said what
causes it to be cut. **Second cycle running with the same hole**, and
`rfcs/handoffs/release-0.32.2/cut-plan.md` §0 named it in the *previous* scope document before this
one repeated it. Scheduling is the architect's role.

**Defect 2 — `0.32.2`'s patch number describes nothing.** `docs/src/development.md`'s
*"What each position means"* states semver correctly: **patch is for backward-compatible fixes**.
`0.32.2` fixed nothing in any crate — `crates/` is unchanged from `0.32.1` line for line — so the
patch position moved with nothing for it to describe. **The architect proposed that number**, and
when the owner asked what a patch version means, answered that a documentation-only change is a
patch.

**Read against the specification itself rather than from memory**, which is what the owner
required. Semantic Versioning 2.0.0 §6 reads *"Patch version Z (x.y.Z | **x > 0**) MUST be
incremented if only backward compatible bug fixes are introduced. A bug fix is defined as an
internal change that fixes incorrect behavior."* §4 reads *"Major version zero (0.y.z) is for
initial development. Anything MAY change at any time."* **This project is `0.32.x`, so `x = 0` and
§6's `MUST` does not apply to it. No rule was broken, and an earlier draft of this amendment
claiming otherwise was wrong.**

**The defect is what the number communicates, not a rule it breaks.** §1 requires that software
using this scheme *"MUST declare a public API"*, and every position is defined against that API —
a bug fix is *"an internal change that fixes incorrect behavior"*. `0.32.2` changed no behaviour,
incorrect or otherwise. **Nothing in the specification obliges a release to carry a version bump
at all**, so numbering a repository-only state is a choice this project made, not a requirement it
met. The architect's answer was wrong in substance — a documentation-only change is not what any
position describes — while being defensible as a rule, and presenting it as a rule violation would
have been a second error on top of the first.

**The disclosure paragraph was the wrong remedy, by this project's own philosophy.** Writing *"no
crate source changed in this version"* into the entry does not make a version number asserting a
fix true. **Prose that says "this is not what it looks like" does not remove the surface** — the
documentation analogue of `#[allow(dead_code)]`, which P1 refuses. The architect measured the zero
and treated it as something to disclose rather than as the reason not to cut.

**Measured cost, which is not new and not small.** **66** tags; **48** published versions of
`loeres`; **18** tags no published crate carries — `0.1.0`-`0.7.1` from early development, then
`0.21.0`-`0.22.0`, `0.27.1`, `0.27.2`, `0.30.2`, and now `0.32.2`. Four of the recent five are
releases that changed the repository and not the package. **crates.io will never carry `0.32.2`**:
the number is spent. A user comparing the repository to the registry sees two sequences that
diverge further with every repository-only release.

**T1 — the corrected trigger. The crate version moves only when `crates/` moves.**
A change under `crates/` is a version event; **nothing else is**. Repository-only corrections land
on `main`, accumulate in the unreleased entry, and wait — they already reach every reader from
`main`, measured: no workflow builds or deploys the book, and `README.md` points a reader at
`docs/src/` in the repository. **T2 collapses into T1:** if `crates/` changed, the release is
published, because publishing is what a package version is for.

**This makes `0.32.2` the last of its kind rather than a precedent.** The release-page digest fix,
the one item that needed a real release to exercise, is exercised and verified on `0.32.2`'s page;
nothing is owed there.

**What this does not decide, and must not be decided by an amendment.** The repository's release
machinery — `release.yml`'s tag filter, RFC 028's source anchor, RFC 066's identity, the evidence
directories — is built on unprefixed semver tags, so *"tag a repository state without moving the
crate version"* has no mechanism today. **One number currently serves two purposes**: the package's
API version, which semver governs, and the repository's release identity, which it does not. That
is a design question, it is now §7 decision 1, and it outranks §3's three items on reach — every
user who compares crates.io to this repository meets it.

**`0.32.3` remains a forced placeholder.** `check_apex_currency` rejects a tree whose `This tree` is
not strictly greater than `Last reconciled`, so the manifest had to declare something above
`0.32.2`. **A bumped manifest promises no release**, and under T1 there is no `0.32.3` until
`crates/` changes.

## 0. Where this cycle starts

`0.32.2` is **tagged and distributed, and deliberately not published to crates.io** — the owner's
decision, taken on the measurement that `crates/` is unchanged from `0.32.1` line for line. The
tree now declares `0.32.3`. Maintenance was authorized as this project's direction after `0.32.1`
and nothing since has changed it; §4 re-derives that rather than carrying it.

## 1. The deferral register — all 14 rows re-read

**Each row's own closure check, re-run at `01c09eb`. No trigger fired.** Rule 5's escalation clock
therefore resets for all 14; rule 4's `Confirmed` cells become ``post-`0.32.2` `` in the
post-release commit.

| row | what its own closure check says | re-run result |
|---|---|---|
| **D1** | `event:` a packager or consumer asks for a prebuilt artifact | **not fired.** Zero issues ever opened; discussions are disabled, so no channel carries such a request |
| **D2** | `event:` an auditor asks to run this project's gates against a published artifact | **not fired**, same measurement |
| **D3** | `condition:` a fixture group is added outside `conformance/smoke/` | **not fired, and measured rather than assumed.** `conformance/adversarial` (31 fixtures) and `conformance/extended` (6) were both created **2026-07-03**, long before the row was set 2026-12-14, so neither is an addition under it; `smoke` still holds **28** |
| **D5** | `grep -o 'loeres::[A-Za-z]*' docs/src/cli.md \| wc -l` returns `4` | **4** |
| **D6** | the `DOOR_EXIT_TRAITS` members still number four | **4** |
| **D7** | `cargo xtask published-metadata` real exit `0` | **real exit 0** |
| **D8** | `device-size-reference` has no `#[test]` | **0** |
| **D9** | the `-v<version>` suffix is still generated unconditionally | **1** |
| **D10** | `EVIDENCE.md`'s publication line is still a fixed string | **1** |
| **D12** | `CHANGELOG.md`'s long prose lines number 19 | **19**, longest **129** — re-measured after this cycle added a disclosure paragraph and a gate bullet, both wrapped to keep it |
| **D13** | `cargo xtask check` reports exactly `2` citation-shaped near-misses | **2** |
| **D14** | `event:` this project yanks a published version | **not fired.** The sparse index reports `yanked=false` for `loeres` and `loeres-cli`, the first and last of `PUBLISHED_CRATES` |
| **D15** | `condition:` `doc-build` fails, or a slice edits `xtask/src/checks/doc_build.rs` | **not fired.** **0** commits have touched that file since the row was set |
| **D16** | `event:` a consumer asks for machine-readable output, naming what they parse today | **not fired**, same measurement as D1 |

## 2. What `0.32.2` contained

Five corrections and one register retirement, **and no crate source change at all**. The entry says
so in its own paragraph rather than leaving a reader to infer it. This is the project's second
release with zero `crates/` changes and the second not published; `0.30.2` was the first, and the
false claim that it *had* been published is corrected in `rfcs/handoffs/release-0.32.2/cut-plan.md`
§0.4.

## 3. Three claims no gate holds, all three exposed by this cycle

Each is a claim a document already makes, with no check comparing it against the thing it describes.
**None is a correctness defect in the library or the binary.**

**3.1 — An RFC index row's prose is unchecked against the RFC it describes.** `rfcs/README.md`'s
row for RFC 074 stated that RFC 070's citations were re-anchored *"by an Amendment 4"*. RFC 070
carries two amendments, so the re-anchor is **Amendment 3**. The error was the architect's, was
corrected in the RFC's body and in its Design-approval paragraph during implementation, **and
survived in the index until it was read by eye.** `check-rfcs` cross-checks a row's link and
lifecycle; it reads no prose. **Reach: a reader browsing the RFC index.**

**3.2 — The publication date is ungated in both documents that state it.** Carried from
`0.32.1`'s cut plan §7.1 and still true. `release_table_crates_io_paragraph` asserts the version
and the RFC list and **reads the date not at all** — confirmed by reading the function. One wrong
instance has already reached an apex document: `0.32.0`'s publication date was stated as
2026-12-19 for an event 88 seconds after a distribution recorded as 2026-12-20. **Reach: a reader
of the release table.**

**3.3 — The RFC index's table placement is unchecked.** Measured this cycle: a row whose link
reads `done/…` and whose status cell reads `Implemented`, left in the **accepted** table, passes
`check-rfcs` and `doc-currency` both at real exit `0`. The `0.32.2` cut depended on a convention
no mechanism holds. **Reach: a reader scanning the index for what is implemented.** Nothing has
been shipped wrong by it yet.

## 4. Is there a `0.33.0`?

**No — re-derived, not carried from last cycle.** A minor version requires something a user can
observe that was not there before. The two candidates that would qualify are both held by an
unfired event: **`D16`** (RFC 073 §4's machine-readable door report, permanent public surface on a
door `0.29.0` deliberately narrowed) and **`D1`** (RFC 047 Phase V's distribution channel). §1
measured both unfired.

Everything in §3 is **patch-shaped**: no public API, no printed output, no exit status changes.
`property F` is empty for this cycle so far. **The next version is `0.32.3`, which the tree already
declares** — a forced placeholder, not a plan, and **what causes it to be cut is §0.1's T1, which
this section originally failed to state**. If `D1`'s or `D16`'s event fires mid-cycle the number
becomes `0.33.0` and the heading is renamed at the cut, as `0.32.2`'s own plan recorded.

## 5. The philosophy test

**P5 — users are not confused or misled, ranked by reach.** 3.1 and 3.2 both put a false statement
in front of a reader; 3.3 has put nothing wrong in front of anyone yet. That ordering is the whole
of the priority question, and it says 3.1 and 3.2 are worth a mechanism and 3.3 is worth one only
because it is nearly free to add beside 3.1.

**P1 — remove rather than suppress.** A gate is not a disclaimer, so none of these is answered by
documenting the gap. But **three new gates for three claims would be gate-proliferation**, which is
the suppression failure wearing a mechanism's clothes. RFC 074's precedent is the answer: its check
lives **inside `doc-currency`**, so the gate count stayed at 21 and no public surface moved. All
three of §3 belong in the same place.

**P4 — the right mechanism, not the one that passes.** This is where 3.1 must be scoped honestly.
**A gate cannot check prose against prose.** What is checkable is narrower and worth stating before
any work begins: an ordinal claim of the form *"Amendment N"* about an RFC, which can be compared
against that RFC's own amendment headings and Status line. A row's summary of an RFC's argument
cannot be checked and must not be claimed to be. **An RFC that promises more than that would be
promising what it cannot deliver** — the defect RFC 074 §5 exists to state rather than hide.

**P2, P3 — safe, secure, robust.** Nothing at stake in any of the three. No input is parsed, no
surface is added, no behaviour changes.

**Deferral is not the conservative choice.** Each of §3's three either gets a mechanism this cycle
or a register row with a named trigger. Carrying one silently is the outcome this test exists to
refuse.

## 6. The recommendation

**One RFC, covering all three, implemented inside `doc-currency`.** The three are the same defect
in three places — a document stating a fact about a release or an RFC with nothing comparing it
against the source of truth — and splitting them across RFCs would cost three design cycles for one
mechanism. Scope it to what is checkable, per §5's P4 test: amendment ordinals, not prose; the
index row's table against its own link; the publication date against the entry that records it.

**Cost:** one design cycle and one implementation slice in a cycle whose direction is maintenance,
on defects that have cost two wrong statements in front of readers and no incorrect behaviour.
**Cost of not doing it:** 3.2 is now two cycles old with one instance already shipped, and 3.1
proved this cycle that review by eye is what catches these — which is exactly the standard RFC 074
was written to replace.

## 7. Decision points for the owner

0.2 **`0.32.2` stands; it is not withdrawn. The next release is `0.33.0`.** Decided, then
   **reversed** after the owner directed a wide view rather than a hasty way — the reasoning is
   RFC 075 §9.7. Withdrawal failed on three counts: `withdrawn candidate` means *never reached
   anyone* and `0.32.2` reached people, so the label would **overload a status value**, repeating
   the defect RFC 075 removes; §4.1 refuses *candidates*, and a rule about future cuts is not
   breached by the history that motivated it; and deleting a public page and a signed remote tag
   would rewrite a record to protect a rule, which this project does not do, while recalling
   nothing from anyone who already fetched it. **The residual** — that page keeps inviting
   `cargo add loeres@0.32.2`, which fails — is recorded in RFC 075 §9.8 rather than papered over,
   because it is the strongest argument for the mechanism. **No authorization is needed; nothing is
   deleted.**
0.1 **What numbers a repository state, now that one number serves two purposes?** Raised by §0.1
   defect 2 and ranked first on reach. **Cost of answering:** a design cycle on release identity,
   touching machinery that works. **Cost of not answering:** every repository-only release spends a
   package version on something semver does not describe, and the two sequences keep diverging —
   18 tags already. **Recommended: an RFC, and it is the one to draft first.**
1. **Does §6's RFC proceed this cycle?** Ranked second, below decision 0. **Cost of yes:** a design-first RFC and a slice, for
   bookkeeping gates rather than anything a user calls. **Cost of no:** §3's three stay held by
   review alone, and the register gains three rows whose trigger would have to be stated — because
   §5 refuses to carry them silently. **Recommended: yes**, scoped as §6 states.
2. **Is maintenance still this project's direction?** §4 measures no `0.33.0` for the second cycle
   running. **Cost of continuing:** feature work still has no home and candidates keep arriving as
   repair items. **Cost of changing:** a destination beyond RFC 047's would have to be stated
   first, and this project does not pick work to fill a version-shaped hole.
