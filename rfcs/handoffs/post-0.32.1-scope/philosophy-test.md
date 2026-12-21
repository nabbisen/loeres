# The two carried decisions, tested against the project's philosophy

**Status.** Architect analysis, 2026-12-21, at `248fedb`. **Not a scope document and not a
schedule. Nothing here authorizes work.** Written because the owner asked for each of the two
carried decisions to be reviewed against the philosophy rather than re-presented with its costs
restated.

The philosophy is used from its canonical statement at
`rfcs/handoffs/post-0.28.0-carry-forward/philosophy-test.md` §1 — P1 clean, P2 safe and secure,
P3 robust, P4 sophisticated design, P5 APIs and UI/UX that do not confuse or mislead — with
Consequence 1 (**P5 ranks by reach**) and Consequence 2 (**P1 and P5 collide on disclaimers**).
It is not restated here, because a restatement is a paraphrase and the owner asked for the test,
not the text.

## 0. What this file changes

**Both decisions were put to the owner with costs that measurement does not support, and both
framings are the architect's own.** The corrections are §2.2, §2.3, §2.4 and §3.1. Decision 1's
"cost of fixing" turns out to be close to zero; decision 2's "housekeeping" turns out to contain a
user-reachable falsehood. **Neither decision should be answered on the wording it was given.**

## 1. Decision 1 — E1, the digest the release page publishes

### 1.1 What the page says, and what the value names

`xtask/src/checks/release_gate/package.rs:659-673` renders, beneath the anchor and its command:

> **GitHub's own "Source code (zip)" and "Source code (tar.gz)" downloads on this page are not
> that identity.** … For the record, this build's compressed archive hashed `{archive}`, and that
> value is not expected to reproduce elsewhere.

`{archive}` is the `.tar.gz` the gate wrote **inside its own evidence directory** — measured this
cycle at
`.git-exclude/release-evidence/c2881787cf88bb68a19676521dd69a788bc57773-v0.32.1/loeres-v0.32.1.tar.gz`.
It is never attached: `gh release view 0.32.1 --json assets` returns **`[]`**.

**Measured on `0.32.1`'s own page:** the live page states
`7a74609fff1dd534ff2eb62cf3a2a0be8788abe595e2e14b39812cebcefda376`; the same sentence rendered
from the same tag on the architect's machine states
`d88a37791855d5b619f96baff2efc1dc105496fdc7ae57ed21595665d7614c1c`. **Two renderings of "this
build's compressed archive" that disagree, neither naming anything a reader can fetch.**

### 1.2 Neither governing RFC requires the sentence — this is the finding

**RFC 056 §S3 fixes the page's substance as four items** (`rfcs/done/056-…:229-236`), read in full
rather than recalled:

1. the uncompressed-tar SHA-256 named as the RFC 028 anchor, with the command that reproduces it;
2. **one** sentence that GitHub's auto-generated assets are not that anchor, and why;
3. the tool versions the gate recorded;
4. what is not claimed — that the release is on crates.io.

**The compressed-archive digest is not among them.** And RFC 028 §11 item 2 places the archive
digest in **`EVIDENCE.md`**, not on a page — where it still has a live purpose, because the file
it names sits beside it in the same directory.

**So the sentence is required by neither RFC, and removing it from the page restores the page to
what RFC 056 already specifies.** It needs **no RFC amendment**: RFC 028 §12's rejected
alternative *"Drop the archive digest — it still verifies that downloaded bytes are the bytes CI
produced"* is **not** being accepted, because the digest is not dropped. It keeps the one surface
where its stated reason holds and loses the one where it cannot.

**This corrects `rfcs/handoffs/post-0.32.1-scope/…:§3.1` and `post-0.32.0-scope/…:§2`, both the
architect's**, which said the remedy *"is an amendment to RFC 028 retiring §12's alternative on the
record, not a template edit"*. Measured against where the artifact actually lives, it is a template
edit, and RFC 028 is untouched.

### 1.3 The convention that has ranked this for three cycles is not a convention

E1 has been held since `0.31.1` on *"release machinery must not change in the release that uses
it"*. **Searched, not assumed:** that sentence occurs in `rfcs/done/056-…:19` and its own
implementation handoff — both stating **RFC 056's own scheduling rationale** — and in four
architect scope or cut documents citing it as *"the convention"*. It appears **zero** times in
`docs/src/development.md`, **zero** times in RFC 021, and **zero** times in RFC 000.

**It is one RFC's reason for its own target release, quoted by the architect as if it were a
project rule.** A real convention of this project is written where conventions are written.

### 1.4 And it was already broken, in `0.32.1`, by a change the architect designed

`0.32.1` S1 added `require_changelog_heading_is_dated` to **`release-gate`** — release machinery by
any reading — and `0.32.1`'s own cut ran it: step 4 of the cut plan is *"this step now also proves
step 1 was done"*. **Measured:** `git show 0.32.1:xtask/src/checks/release_gate.rs | grep -c
require_changelog_heading_is_dated` returns **3**; the same command at `0.32.0` returns **0**.

So the convention was not merely unwritten; it was set aside one release ago, knowingly, for a
change that made the release safer — and the architect, who recommended that, then quoted the
convention as a cost against E1 in the same document. **The cost of "breaking it once, knowingly"
cannot be charged to E1 when it was already spent.**

### 1.5 The test

- **P1 — decisive, and this is Consequence 2's textbook case.** The value is carried surface whose
  stated purpose (*"verifying a download of this exact file"*, RFC 028 §11 item 2) **cannot be
  served on a page with no file**, and it is kept in place by a disclaimer — *"not expected to
  reproduce elsewhere"* — which is exactly the documentation analogue of `#[allow(dead_code)]`.
  Prose saying the value is not reproducible does not make a reader able to use it.
- **P5 — by reach, the highest of anything currently carried.** Reach is every reader of every
  release page — **16** pages exist, the oldest `0.25.1`, and every release from now on adds one.
  Worse than useless: the sentence sits two lines
  under a bolded warning about GitHub's `Source code (tar.gz)`, so a reader's most natural reading
  of *"this build's compressed archive"* is the asset they can actually see on that page. **The
  one place the page tries hardest to prevent a misunderstanding is where it creates one.**
- **P4 — the mechanism is wrong, not merely unused.** A digest exists to let someone compare. The
  page gives a digest with nothing to compare it to, while the paragraph around it already gives
  the reader the right mechanism: the anchor and `git archive --format=tar <tag> | sha256sum`.
- **P3 — neutral.** Nothing depends on the value; removing it cannot break a consumer, because no
  consumer can have used it.
- **P2 — neutral.** No security claim rests on it.

**Risk of the change: Low.** One format-string block and the unit test asserting it; no gate
verdict depends on the sentence; the page's remaining content is RFC 056 §S3 verbatim. **Risk of
continuing to carry it: Medium**, and it is the only carried item that worsens with every release.

### 1.6 Recommendation

**Fix it in `0.32.2`.** The ordering question that held it does not exist: there is no project
convention to break, the sentence belongs to neither governing RFC, and the only change is a
deletion inside the renderer. This is the smallest, highest-reach P1/P5 item on the board, and it
has been deferred three times on a cost the architect invented.

## 2. Decision 2 — E6, C9 and C10

### 2.1 C9 is not housekeeping — measured, 2026-12-21

`CHANGELOG.md` is **4774** lines and **64** entries against **65** tags and **48** published
versions. Tested against Keep a Changelog 1.1.0's own guiding principles — fetched from
`https://keepachangelog.com/en/1.1.0/`, not recalled — three of its seven are breached, and the
breaches are not stylistic:

- **"There should be an entry for every single version."** `0.7.2` and `0.8.0` have **no entry**,
  and **both are published on crates.io** — a user can install either today. The file's own first
  sentence is *"All notable changes to Loeres are recorded here."* **For two published versions
  that sentence is false.**
- **"Versions and sections should be linkable."** There are **34** link definitions, all of the
  form `releases/tag/v<version>`, and **no tag in this repository carries a `v` prefix** —
  measured, `git tag | grep -c '^v'` is **0**. Spot-checked over HTTP with a generic agent:
  `…/releases/tag/v0.8.0` → **404**, `…/releases/tag/0.32.0` → **200**. **All 34 are dead**, and
  two of them (`[0.7.2]`, `[0.8.0]`, lines 4761-4762) define links for entries that do not exist.
  **No gate sees this:** `xtask/src/checks/link_audit.rs:59` skips external targets by
  `external_or_anchor`, read rather than inferred.
- **"The same types of changes should be grouped."** 143 `###` headings in **86 distinct**
  wordings for a specification that names six; **41** entries carry at least one and **23** carry
  none — and the **newest 12 carry none at all**, including every release from `0.27.1` onward.

**`0.10.2` is the mirror defect**: an entry for a version that is **neither tagged nor published**.

**This changes C9's rank.** It was carried as *"housekeeping"* at rank 5 of 6 in
`post-0.31.1-scope` §4. Two published versions undocumented and 34 dead links in the document users
read is a **P5** item with reach second only to E1, plus a **P1** item in the 86 unused heading
forms and the phantom entry.

### 2.2 But the restructure as framed is probably the wrong mechanism — P4

The item reads *"restructure to keepachangelog 1.1.0"*, which is naturally read as bucketing 64
entries into Added / Changed / Deprecated / Removed / Fixed / Security. **The newest 12 entries
deliberately do not use those buckets**, and the reason is visible in them: a bullet like *"the
door survives a reader that stops listening"* is not an `Added` or a `Fixed`, and splitting it
into either loses what a user needs to know. The spec's **first** guiding principle is
*"Changelogs are for humans, not machines."*

So the project did not drift off a convention; **it adopted a better one for its own content and
never said so.** Under P4 the right mechanism is to make the newest form the stated form and fix
what is actually broken — completeness, links, the phantom entry — not to retro-fit 64 narrative
entries into six categories because a checklist names them.

**P1 cuts the same way:** the 86 heading wordings and the 34 dead definitions are the unused
surface; removing or correcting them is the remedy, and a preamble saying the format is *"loosely
based on Keep a Changelog"* is the disclaimer standing in for it.

### 2.3 C10 is one required finding, not three

`post-0.31.1-scope` §6.4 owed C10 three required findings. **Two are already closed**, measured:

- `docs/src/cli.md`'s *"It does not detect infeasibility as a status."* — **gone**; `grep -n 'does
  not detect infeasibility' docs/src/cli.md` returns nothing, and lines 274-280 now state what is
  true. Closed by `0.32.0` slice 2.
- the `yet` sentence — **gone**; `D16`'s own closure check returns **0**. Closed by `0.32.0`
  slice 7.

**What remains is one**: a pass over the release table for the mis-numbering recorded at
`post-0.31.1-scope` §0.2 item 3 — `0.31.1`, `0.21.1`, `0.6.3` and others numbered under a test that
did not count printed output. **The correction is recorded only in `docs/src/development.md:410`,
which is maintainer-facing.** Nothing a user reads says that version numbers before 2026-12-19 were
assigned under the narrower test — and the version number is the single most-read signal this
project emits, to a reader deciding whether to read the changelog at all. **That is a real P5 item,
and it is C10's whole remaining required content.**

### 2.4 The question inside C10 that the owner has never been asked

`post-0.31.0-scope` §8.2 records the architect's reading — *"H3's real deliverable is a wider gate,
not a sweep"* — explicitly **"for the owner to accept or reject when the scope is put to them."**
It never was. **C10's size is undecided, not large**: a sweep over 15 pages and 3078 lines is one
thing; a gate that holds those pages afterwards is a different and smaller-to-state thing with a
much longer life. Presenting C10 as *"3066 lines"* prices the sweep and hides the question.

### 2.5 The test

- **P5** — C9 carries two published versions with no entry and 34 dead links: high reach, a user
  meets both by looking up a version. C10's remaining finding reaches every user who reads a
  version number. Both rank well above *"housekeeping"*.
- **P1** — 86 heading wordings nobody applies, 34 definitions pointing nowhere, one phantom entry.
  Remove or correct; the *"loosely based"* preamble is the suppression.
- **P4** — the stated remedy for C9 (six buckets over 64 narrative entries) is the mechanism that
  passes a checklist rather than the right one. **This is the part to put back to the owner.**
- **P3** — `CHANGELOG.md` is read by `doc-currency`, `published-metadata`, `release-gate` and
  `D12`; any restructure must prove each still fires by mutation, which `post-0.31.0-scope` §8.3
  already requires. That is a real cost and it is the honest one.
- **P2** — neutral.

**Risk: Medium**, concentrated entirely in P3 — four gates read this file, and a 4774-line
restructure moves it under all of them at once. **Risk of a fourth cycle's delay: Low-Medium**: the
defects are static and none worsens with a release, unlike E1.

### 2.6 Recommendation

**Split C9, and do not do the restructure as framed.** The completeness and link defects — two
missing entries, one phantom entry, 34 dead links — are small, bounded, user-reachable and
gate-shaped: a check that every published version has an entry and every version link resolves
would hold them forever and is the kind of mechanism P4 asks for. **That part belongs in `0.32.2`
beside E1.** The bucketing question belongs back with the owner, because the measurement says the
project's current form is the better one and the item as written would undo it.

**C10 should be scoped as a gate with its one remaining required finding**, not as a 3078-line
sweep — and the owner's answer to §2.4 is what decides that, not its line count.

## 3. What the architect got wrong, listed

1. **The RFC-056 "convention"** — quoted as a project rule for three cycles; it is one RFC's
   scheduling rationale and appears in no governance document (§1.3).
2. **"The remedy is an RFC 028 amendment, not a template edit"** — the reverse: RFC 056 §S3 does
   not list the sentence and RFC 028 keeps its digest where the file exists (§1.2).
3. **The convention was already set aside in `0.32.1`**, by S1, which the architect designed and
   did not flag (§1.4).
4. **C9 ranked as housekeeping** — it contains a false sentence about two published versions
   (§2.1).
5. **C10 priced at three findings and 3066 lines** — two findings closed in `0.32.0`, and its size
   turns on an unanswered question from `post-0.31.0-scope` §8.2 (§2.3, §2.4).

## 4. The decisions, restated

1. **E1 — fix in `0.32.2`.** **Cost of fixing:** one deletion in `render_release_notes` and its
   unit test; no RFC amendment; no gate verdict changes. **Cost of holding:** every page from now
   on publishes a digest of a file no reader has, under the paragraph meant to prevent exactly that
   confusion. The ordering objection that held it three times does not exist.
2. **E6 — split it.** **(a)** C9's completeness and link defects, plus a gate that holds them, in
   `0.32.2`: small, bounded, and it makes the file's own opening sentence true. **(b)** The
   keepachangelog bucketing: **the owner's call, and the architect now recommends against it** —
   measurement says the newest form serves readers better than the six categories would, so the
   honest change is to state the current form, not to replace it. **(c)** C10 as a gate rather
   than a sweep, which needs the owner's answer to the question `post-0.31.0-scope` §8.2 asked and
   never received.

## 5. Amendment 1 (2026-12-21) — the two remaining items, tested

Added when the owner asked for each of the two items still open to be reviewed against the
philosophy rather than restated. **Everything below was measured at `7506acc`.**

### 5.1 Item A — the nine unpushed commits

**This is not a two-sided decision, and measurement is what makes it one-sided.**

| fact | value |
|---|---|
| authoritative remote's `main` | **`37170f5`** |
| commits on the architect's disk and nowhere else | **9** |
| `tag/v<version>` definitions in the remote's `CHANGELOG.md` | **34** — every one still 404 |
| published versions with no entry, as a reader sees the file today | **2** (`0.7.2`, `0.8.0`) |
| entries naming a version that never shipped | **1** (`0.10.2`) |
| user-facing statement of what a version number meant before 2026-12-19 | **none** |

**The entire cycle currently reaches nobody.** Every defect S0-S4 fixed is live for every reader
of this repository at this moment, and has been for the whole day the repair took.

- **P5, by reach — decisive.** Consequence 1 ranks by reach, and **a fix on one machine has a
  reach of zero.** `CHANGELOG.md` still tells every reader *"All notable changes to Loeres are
  recorded here"* while two installable versions are absent, and still serves 34 links that 404.
  The repair's whole justification for needing no release was that readers get it from the
  repository; unpushed, that justification is unmet rather than merely delayed.
- **P1.** Nothing is carried that should be removed. Neutral.
- **P3.** Nine commits held off the remote is the only state in which the architect's disk is the
  single copy of a reviewed cycle. Mildly against holding.
- **P2, P4.** Neutral. No tag, no publication, no packaged byte — pushing cannot reach crates.io
  and cannot create a release page.

**Cost of pushing:** none that measurement finds. CI runs `ci`, `msrv` and `no-std`;
`published-identity` additionally, because `CHANGELOG.md` is touched. **Cost of holding:** the
cycle's output stays at zero reach and the three user-facing falsehoods stay live.

**A correction this item exposed, in the architect's own handoff.** Its §0.1 read *"S2, S3 and S4
are live the moment they are on `main`."* **`main` has two meanings and only one of them reaches a
reader.** The sentence now says *"on `main` at the authoritative remote … a commit on the
architect's disk reaches nobody."* The error mattered: the whole case for not cutting a release
rests on readers getting the fix from the repository, and for a day the work satisfied the
architect's reading of that sentence and not a reader's.

### 5.2 Item B — a destination beyond RFC 047's

The scope's §5.9 put three answers with their costs. **Tested now rather than restated, and one
hypothesis the architect held was measured and is false.**

**The hypothesis: that the event triggers are unobservable, so the register's conditions could
never be met.** `D1`, `D2` and `D16` all wait on a stranger acting — a packager asking for a
binary, an auditor asking to run these gates, a script author asking for machine-readable output
and naming what they parse. If this project had no channel for that stranger, the triggers would
be conditions nobody could satisfy, and **building the channel would be the one thing the project
could do for itself.**

**Measured, and the hypothesis is false.** The channel exists and is complete: issues are enabled,
and `.github/ISSUE_TEMPLATE/` carries `bug_report.yml`, `feature_request.yml`, `question.yml` and
`config.yml`, beside `CONTRIBUTING.md`, `SECURITY.md` and `CODE_OF_CONDUCT.md`. **No work is owed
there.** The absence claim was checked before it was written, which is the only reason it did not
become a scope item.

**What the measurement does show: the channel has never been used.** `gh issue list --state all`
returns **0** — not one issue in the repository's history. And published download counts cannot
settle what that means:

| crate | total | recent |
|---|---:|---:|
| `loeres` | 1728 | 728 |
| `loeres-backend-std` | 1163 | 355 |
| `loeres-backend-static` | 1114 | 282 |
| `loeres-cluster` | 864 | 198 |
| `loeres-device` | 836 | 163 |
| `loeres-cli` | **25** | **25** |

**A download count is not an audience.** It cannot distinguish a person from `docs.rs`, a mirror or
a crawler, and this project has published 48 versions, each of which draws automated traffic. By
this project's own standard — a claim a user can read is asserted by a gate — **"there are N
users" is a claim nothing here can assert**, in either direction. `loeres-cli`'s **25** is worth
stating plainly all the same: the binary property **A** is about has been downloaded 25 times in
its life, every one of them recently.

**So `D16`'s *"demand is unmeasured"* is not a gap in its reasoning. It is a true description of a
project whose audience is itself unmeasured, and which owns no mechanism that could measure it.**

The test:

- **P4 — decisive, and it argues against a new destination.** The mechanism for deciding what to do
  next — properties A-G, the phase sequence, the register's triggers — **is working.** It returns
  *"nothing is owed"*, and a mechanism that correctly returns nothing is functioning, not broken.
  Replacing it because its answer is uncomfortable is the mechanism-that-happens-to-pass, chosen
  for its output rather than its correctness.
- **P1.** RFC 047's properties were **derived from observed defects** — **G** exists because
  `docs/src/threat-model.md` opened with *"the implemented v0.20.0"* against a `0.24.1` workspace,
  in the document a cautious integrator relies on. A successor written now would have no such
  grounding, and a destination document that exists to give work a justification is carried
  surface in the purest sense.
- **P5, by reach.** A new destination reaches **maintainers only**, and users only through whatever
  it eventually causes. Consequence 1 ranks that below anything a user meets by typing a command —
  and today the highest-reach item on the board is item A, which is a `git push`.
- **P2, P3.** Nothing at stake.

**Recommendation, unchanged but now tested rather than asserted: maintenance.** And explicitly not
option 3 — pulling `D16`'s trigger deliberately would be asserting a stranger's need on their
behalf, which is the thing `D16`'s own text refuses in the owner's own words.

**What the test adds to §5.9.** The question *"what should this project build next"* has no answer
inside the repository, because every remaining trigger waits on someone finding the project. **The
only lever that moves any of them is whether anyone does** — and that is not an engineering
decision, so it is not the architect's to recommend. It is named here so that the absence of a
`0.33` is understood as a fact about an audience, not as a shortage of ideas.
