# Scope and decision points — post-`0.32.2`

**Architect, 2026-12-22.** Derived at `01c09eb`, the `0.32.2` cut commit. **Every closure check in
§1 was re-run at this tree, and every figure in §3 and §4 was measured.** Written because the
owner asked for `0.33` to be scoped against the project's fundamental philosophy; §5 is that test.

## 0.5 Amendment 5 — `0.33.0` has a scope, and the owner authorized it (2026-12-23)

`release-plan-proposal.md` beside this file is the scope of `0.33.0`: **`Converged`, `checked` and
`solved` mean what they say.** §0.4.5 found no work queued under `crates/`. An audit of the code,
which §0.4.5 did not make, found results claimed that are not so.

**Authorized by the owner on 2026-12-23**, with all three decisions of that document's §6 as
recommended: correctness in `0.33.0` and usability in `0.34.0`; `Q32::from_f64` returns a `Result`;
the command line's printed number format changes.

**Cut trigger — `0.33.0` is cut when slices S2 to S6 of the release plan are each reviewed Go, and
the revision's `ci` runs and the release gate pass.**

S6 was added on 2026-12-24, authorized by the owner, after the verification before the cut (RFC 080).

It replaces the condition of §0.3 and §0.4.6, the first tracked change under `crates/`, which would
have fired at S2 and released part of the theme. RFC 075 §4.1 is unchanged: a candidate whose
`crates/` tree has not moved is still refused.

## 0.4 Amendment 4 — `0.33.0` cannot be cut, and the reason is in this document (2026-12-23)

**Measured at `2b0fe6f`, after RFC 076's last slice was reviewed.** The architect went looking for
the next cycle's work and found none queued. Three defects came out of that search. **All three are
this document's or RFC 075's. None is the development team's**, and none was introduced by any slice
they implemented.

### 0.4.1 Defect A — RFC 075 §4.1 rests on a rule this document had already retired

**§4.1's refusal has no override, and its stated reason is a premise.** It reads, verbatim:
*"Under T1 there are no repository-only releases, so an escape hatch would exist only to permit the
thing this RFC removes."*

**T1 was replaced before that RFC was accepted.** The commit times:

| commit | time | what happened |
| --- | --- | --- |
| `5bc8df3` | 23:14 | RFC 075 proposed, §4.1 written against T1 |
| `fde32d3` | 23:20 | §0.2 of this document replaces T1 with the three categories |
| `f310138` | 23:26 | the tree declares `0.33.0` |
| `31c29b6` | 23:30 | RFC 075 **accepted**, §4.1 unchanged |

**§4.1's text is byte-identical between `5bc8df3` and `HEAD`** — diffed, not assumed. RFC 075 names
T1 on **seven** lines, one of them inside §1, whose heading is *"What is already decided, and is not
reopened here"*. It contains the string `categor` **zero** times: the rule that replaced T1 ten
minutes before acceptance is not engaged anywhere in the RFC that cites its predecessor as settled.

**The mechanism is not what is wrong here.** §4.1 refuses a candidate whose `crates/` diff is empty,
and that refusal is correct and is working. What is stale is the sentence that justifies having no
override, because it appeals to a rule that no longer exists.

### 0.4.2 Defect B — category 2 gives a semver position to change that semver does not govern

**§0.2 of this document created a middle category and assigned it a minor:** *"Additive change to
what the project enforces or asserts — a newly enforced rule, a new check that refuses what used to
pass, a changed release artifact. **A minor.**"*

**§0.1 of this same document contains the argument that refutes it**, quoted there from the
specification rather than from memory: *"§1 requires that software using this scheme 'MUST declare a
public API', and every position is defined against that API."* A newly enforced gate is not additive
to the declared public API. It is additive to what this repository refuses, which the specification
does not position. **§0.2 borrowed the word "additive" from a clause scoped to the public API and
applied it to something outside that scope** — which is answering a definition from recollection, the
failure the owner corrected three times in this cycle.

**The consequence is live and is why nothing can be cut.** `0.33.0`'s content is wholly category 2;
§4.1 refuses any candidate whose `crates/` tree has not moved; and §0.3's T3 resolves the deadlock by
waiting for a change that is **not** what the number would describe. A release triggered by one
change and described by another is the defect RFC 075 exists to remove, reintroduced one level up by
the amendment written to enforce the trigger.

### 0.4.3 Defect C — §4.3's cut-trigger check does not read T3

**Proven against the real gate, not against a reading of it.** Of this document's 137 bold spans,
three satisfy `is_cut_trigger_span`:

- `What changed about this project's trigger discipline.` — a section label
- `T3 is the first trigger this project cannot forget` — a claim *about* T3
- `T1 — the corrected trigger. The crate version moves only when 'crates/' moves.` — the **retired**
  trigger

**T3's own statement is not among them**, because the predicate requires the literal word `trigger`
and T3's sentence never uses it.

**The mutation.** The three spans above were reworded to drop that word, each substitution asserted
to match exactly once (3/3), **leaving T3's sentence untouched**. `cargo xtask doc-currency` then
returned real exit **1**:

`CUT TRIGGER: rfcs/handoffs/post-0.32.2-scope/scope-and-decision-points.md does not state a cut
trigger as a condition, while an unreleased entry exists in CHANGELOG.md (RFC 075 §4.3)`

The file was restored from a `cp` backup and re-measured byte-identical by `sha256sum`
(`c209361e…`), the working tree clean, `doc-currency` back to real exit **0**.

**So the check that exists to stop a missing cut trigger is satisfied by prose that is not a trigger,
and is not satisfied by the trigger.** A scope document stating exactly one correct trigger and
nothing else would be refused. This is the vacuity class RFC 076 was created to hunt, sitting inside
RFC 075's own mechanism, and the earlier claim in §0.3 that the check "discriminates" was established
by removing a span without establishing which of the three was load-bearing.

### 0.4.4 What is **not** wrong, having been checked

- **§4.1's mechanism.** Correct, enforcing, and the reason `0.33.0` is refused today.
- **The three categories as a description of work.** The taxonomy is sound; §0.2's error is the
  version *position* it hands the middle one, not the observation that the category exists. §0.2 was
  right that "a fix or nothing" was a missing category, and right to correct it.
- **This document's claim that the book is not deployed.** `.github/workflows/release.yml` does
  install mdbook, which reads at first glance as a contradiction. Checked: it installs it for
  `doc-build` inside `release-gate`, and **no workflow builds or deploys the book as an artifact** —
  no `gh-pages`, no `deploy-pages`, no `upload-pages` anywhere under `.github/workflows/`. The
  load-bearing half of the claim holds and is not filed as a defect.

### 0.4.5 The forward plan, measured

| source | state |
| --- | --- |
| `rfcs/destination-sequence.md` | Phases I–IV `shipped`; V and VI `deferred`, both on `event:` triggers waiting for an outside request |
| `ROADMAP.md` "Open design rounds" | **14** rounds, **14** resolved |
| `rfcs/deferral-register.md` | 14 rows, none fired, **none of which produces work under `crates/`** |
| `crates/` diff `0.32.2..HEAD` | **0** files |
| `ROADMAP.md` forward plan | by pointer to the two documents above, and to nothing else |

**T3's condition has no identified cause inside this project.** It is not a delay — it is an open
question about direction, and the register's remaining rows each wait on a stranger.

### 0.4.6 Decision 0.4 — what `0.33.0`'s number rests on, which is the owner's

When this was written, `0.33.0` was to be cut at the first tracked change under `crates/`, and not
before. **T3 as set in §0.3 stands under each option below.** Amendment 5 has since replaced that
condition. None of the options below changed T3, and none delayed anything a user was waiting for:
the published crates were at `0.32.1`, with source identical to the tree's. What was in question was
only what the tree might **assert** in the meantime.

**Option A — the number is a placeholder; the claim that category-2 work earns it is withdrawn.**
The manifest, the seven apex blocks and the eight lockfiles keep `0.33.0`. The changelog entry keeps
its heading and `**Release status:** unreleased`, and its lead paragraph stops saying *"which is why
the number is a minor rather than a patch"* — the position is decided at the cut, by the `crates/`
change that permits it. §0.2's category 2 is downgraded from a version event to work that is
recorded and does not itself move the number.
*Cost:* a numbered heading still stands over a cycle whose position is provisional, and a hurried
reader may take `0.33.0` as settled. The existing release-status line is the only thing against that,
and it is already gated. *Buys:* no churn, T3 untouched, RFC 075 §4.1 untouched, and nothing in the
tree asserts a semver position it has not earned.

**Option B — category 2 keeps its minor, and RFC 075 §4.1 gains an override.** `0.33.0` cuts now.
*Cost:* the override re-permits repository-only releases, which is to re-permit `0.32.2` — the
release the owner objected to and the reason RFC 075 exists. It contradicts §9's absolute decision
tying the number to distribution, and §4.1 names such a hatch by name as *"the documentation analogue
of `#[allow(dead_code)]`"*, which P1 refuses. **The architect advises against it** and records it
here so the choice is visible rather than assumed away.

**Option C — withdraw the `0.33.0` declaration until a `crates/` change arrives.**
*Cost:* the highest, and partly unrepresentable. `check_apex_currency` requires `This tree` to be
**strictly greater** than `Last reconciled`, so a tree declaring `0.32.2` would fail its own gate;
Option C therefore needs a gate change before it needs a document change, plus the manifest, seven
apex blocks and eight lockfiles. It also discards a declaration that is not false — only unearned.

**Recommendation: Option A.** It is the only one that removes the false assertion without either
re-permitting the release this cycle was spent refusing, or paying for a gate change to retract a
number that nothing has yet contradicted.

**What each repair waits on, stated precisely rather than bundled.** **Defect C does not wait**: the
check must be satisfied by the trigger itself, and a document stating one correct trigger and nothing
else must pass it. That holds under every option and is scoped as a development-team slice in the
implementation handoff beside this document. **Defect A does wait**, and an earlier draft of this
paragraph said otherwise and was wrong. That §4.1 cites a retired rule is a defect under every
option, but what it should say instead is decided by the option: under A and C the successor rule
restores §4.1's premise, since category 2 stops being a release and *"there are no repository-only
releases"* becomes true again; under B the premise is abandoned and §4.1 changes substantively. The
amendment is the architect's to write once the option is chosen, not the development team's.

**Resolved 2026-12-23 — the owner authorized Option A**, after the philosophy test beside this
document narrowed it on reasoning the architect did not originally have: the alternative that would
address P4's objection cannot fully address it, because `Cargo.toml` must name a number regardless,
and it would pay for that partial benefit by switching `check_cut_trigger` off.

**What the authorization settles.** `CHANGELOG.md`'s unreleased entry no longer claims that this
cycle's enforcement work earns the number's position; it records that none of its items is a version
event and that the position is settled at the cut, against the `crates/` change without which §4.1
refuses the release. The manifest, the seven apex blocks and the eight lockfiles keep `0.33.0` as the
tree's declared version. §4.1, §9.7 and the cut trigger above are unchanged.

**What it does not settle.** §0.2's category 2 stands as the record of a superseded rule, not as a
live one: additive change to what this project enforces is real work, is recorded in the RFCs and the
review index, and **does not itself move the version number**. §0.4.2 is where that correction lives,
and §0.2 is left as written because a control document that rewrites its own history is worse than one
that carries it.

### 0.4.7 The question behind the decision, which is also the owner's

§0.4.5 is the more important finding. **This project has finished what it planned.** Phases I–IV are
shipped, all fourteen design rounds are resolved, and the two remaining phases plus six register rows
each wait on a request from someone outside this project that may never arrive.

**So the honest answer to "what is `0.33.0`" is that its content is not yet chosen, and choosing it
is a direction decision rather than a scheduling one.** Scheduling is the architect's; direction is
the owner's. The architect is not asking for a date and is not proposing a deferral — a register row
here would be the fifth instance of parking a question the tree can already answer. The three shapes
the next cycle could take, with no recommendation attached because the premises are the owner's:

- **Numerical breadth** — the current breadth is one projected-first-order family over a box and over
  a box with linear inequalities; infeasibility is not detected as a status, and LP solves without a
  convergence guarantee. Each of those is a `crates/` change and a real release.
- **Phase V or VI brought forward against their own `event:` triggers** — both were deferred on
  substance, not cost, and bringing one forward means overriding a measured ranking.
- **Nothing** — the project holds, the gates keep it honest, and `0.33.0` waits for a bug report.
  This is a legitimate answer and is the one the current triggers already encode.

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
