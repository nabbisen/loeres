# Scope and decision points — the cycle after `0.32.0`

**Architect, 2026-12-20.** Created at the post-release bump, which is where it now has to be
created: since `0.32.0`'s slice 4, `check_deferral_register_confirmed_this_cycle` fails when the
newest scope directory names an older version than the newest released one, and RFC 068 S6 fails
once per register row this document does not name. **Both of those were measured, not assumed —
architect reviews 191 §2 and 192 §3.**

**Strategic content grows in later commits that edit this file in place.** What could not wait past
the bump is §1.

## 0.1 Amendment 1 (2026-12-20) — the strategic content, and two corrections

Added when the owner asked for the next cycle to be scoped. It does three things: it **finishes
§1**, running the eight closure checks that commit left owed; it **retracts §5**, which was wrong;
and it adds §6-§12, the scope itself.

**§5 was false and is retracted in place rather than deleted.** It claimed the register's
closure-check column *"cannot be read mechanically"*. It can. The cells escape their pipes as
`\|`, which is GFM's own escape, and a parser that honours it reads all fifteen rows correctly —
**measured by rendering the file's real bytes through `mdbook`: 15 of 15 rows render with their
table's column count and every `Confirmed` cell reads `post-0.32.0`.** The architect's parser
split on bare `|` and blamed the document for its own defect, then built a render test from a
retyped row instead of the file's bytes, which reproduced the non-existent fault. **No work is
owed on the register's format.**

## 1. The register, re-confirmed row by row

**15 rows.** `D16` opened during `0.32.0` when RFC 073 was accepted. Every row is named bare below,
because the gate requires it and a range names none of them.

| row | state 2026-12-20 |
|---|---|
| `D1` | Phase V still deferred — its own check returns `1`, **re-run** |
| `D2` | Phase VI still deferred — its own check returns `1`, **re-run**. The auditor event has not occurred |
| `D3` | corpus is **68** files, the figure the 28-file decision rested on — **re-run**, matching
| `D5` | `grep -o 'loeres::[A-Za-z]*' … \| wc -l` is **4**, equal to `DOOR_EXIT_TRAITS`' four members — **re-run**
| `D6` | **5** references — **re-run**, row stands; but the row's own citation is wrong, see §8 E4
| `D7` | `cargo xtask published-metadata` real exit **0** — **re-run**, no instance exists
| `D8` | **0** `#[test]` in `device-size-reference` — **re-run**, matching
| `D9` | the generator still emits the `-v` suffix, **1** — **re-run**, row stands
| `D10` | the fixed string is still emitted, **1** — **re-run**, row stands
| `D11` | `docs/src/development.md:166` is **87** characters — **re-run**, matching
| `D12` | `CHANGELOG.md`'s >100-character non-table line count is **19**, **re-run** and matching |
| `D13` | the `review-evidence` near-miss count is **2**, **re-run** and matching |
| `D14` | `grep -c 'yanked in' CHANGELOG.md` returns **0**, **re-run** — no release entry records a yank |
| `D15` | `grep -c 'CARGO_TERM_COLOR' xtask/src/checks/doc_build.rs` returns **0**, **re-run** — still unpinned, row stands |
| `D16` | `grep -c 'no machine-readable output' docs/src/cli.md` returns **0**, **re-run** — the promise is gone and this row is now the only place the capability is tracked |

**All fifteen are now re-run and named with their measured values.** Seven were run at the bump;
the remaining eight were run under Amendment 1, and **every one matched the value its row already
recorded. No trigger has fired.** `docs/src/development.md` requires the row-by-row
re-confirmation at the bump, and a row whose check was not run is not re-confirmed — so the eight
were owed, and §3 is now discharged rather than carried.

## 2. C12 — carried in from `0.32.0`, and now triggered

`rfcs/handoffs/post-0.31.1-scope/scope-and-decision-points.md` §3.8 deferred C12 — the release page
prints a digest of a file nobody can download — **until the first cycle after `0.32.0` ships.**
`0.32.0` shipped on 2026-12-20. **The trigger has fired, and this is that cycle.**

The defect is visible on `0.32.0`'s own release page, which carries *"For the record, this build's
compressed archive hashed `7c40cdc1...`, and that value is not expected to reproduce elsewhere."*
RFC 028 §61-62 justifies that digest as verifying a download of a file RFC 056 §1 attaches nowhere,
and RFC 028 §12 rejected dropping it on a ground RFC 056 made vacuous. **The remedy is an amendment
to RFC 028 retiring §12's alternative on the record, not a template edit**, because what changes is
a decision two accepted RFCs share. RFC 056 §0's convention also holds: the change lands in a
release that does not use it.

## 3. The eight unverified register rows

**Discharged 2026-12-20 under Amendment 1, before the scope was written rather than at the next
cut.** All eight checks were run and all eight matched; §1 carries each measured value. The
obligation below is kept on the record because the reasoning is what made it a row and not a note.

**Original condition:** before the next release is cut, every row in §1 marked *"not re-run this
commit"* has its closure check run and its measured value recorded here. **Trigger:** the next cut
plan's §1, which is where measured facts belong and which has held correct across three cycles
while §4 and §6 did not.

**Why this is a row-shaped obligation and not a note.** `0.32.0` spent three review rounds on
exactly this failure — a register that attests to a cycle on nobody's measurement. Recording eight
rows as re-confirmed without running their checks would be that same defect, committed by the
person who reviewed it.

## 4. A second finding — the identity gate does not print the identity

`published-identity --against-registry` reports, per crate:

> `loeres: registry cksum matches recorded package digest, yanked=false`

**It never names the version.** Measured on `0.32.0`'s own post-release CI run (`50554711568`):
`grep -oE '0\.3[0-9]\.[0-9]+'` over the whole 56 KB job log returns **nothing**, while the six
match lines are all present. The same is true of the local run.

**So the log cannot answer the one question the gate exists to answer.** A reader seeing six
matches cannot tell whether the digests compared were `0.32.0`'s or the previous release's, and
this run is precisely the case where that distinction matters: it is the first firing in which
`newest_published_version` reads `0.32.0`.

**What this does and does not put in doubt.** `0.32.0`'s publication *is* verified — the six
`index.crates.io` `cksum` values were fetched directly and compared against the six package digests
recorded in `CHANGELOG.md`'s `0.32.0` block, six for six, `yanked=false` on all six. **That is an
independent measurement and it stands.** What does not stand is reading the workflow's own log as
evidence of *which* version it checked; the architect asserted that from the mechanism and the log
does not carry it.

**Candidate for this cycle:** the line names the version. One field, in the gate whose subject is
identity.

## 5. One finding from running §1


> **RETRACTED 2026-12-20 under Amendment 1. The claim below is false.** The cells escape their
> pipes as `\|`, GFM's own escape; a parser that honours it reads every row correctly, and
> rendering the file's real bytes through `mdbook` gives **15 of 15 rows at their table's column
> count, every `Confirmed` cell reading `post-0.32.0`**. The fault was in the architect's parser,
> which split on bare `|`. The text is kept so the error is legible, and because it names five
> rows that are in fact the five that parse cleanly — the claim was not merely wrong, it was
> exactly inverted. **No work is owed here, and the P3 candidacy is withdrawn.**

**The register's closure-check column cannot be read mechanically.** Several cells contain shell
pipelines, and their `|` characters are indistinguishable from the table's own delimiters — so
splitting a row on `|` puts `D6`, `D7`, `D10`, `D11` and `D13`'s `Confirmed` value where the check
should be. **Measured while trying to extract all fifteen checks to run them.**

This is why seven rows were re-run and eight were not: the seven are the ones whose checks could be
read unambiguously. **A register whose entire purpose is mechanical control has a column no machine
can parse**, which is a P3 problem and a candidate for this cycle.

## 6. The position, measured 2026-12-20 at `0633b2e`

| fact | value |
|---|---|
| workspace version | `0.32.1` (bumped at `d7223fd`) |
| newest released, distributed, published | `0.32.0`, 2026-12-20, six crates, `yanked=false` |
| `cargo xtask check` | real exit **0**, 21 gate lines, 2 near-miss, 0 `DEFERRAL` |
| register | **15 rows**, all re-run, all matching, **no trigger fired** |
| tags | **64** |
| published anchor | `2c80023b…`, reproduces from `git archive --format=tar 0.32.0` |

## 7. The five enumeration sources, run

1. **RFC 047's properties A-G** (`rfcs/accepted/047-the-state-worth-aiming-at.md:237-243`). Two are
   breached, and by the same artifact. **B** — *"every claim a user can read is asserted by a
   gate"* — and **G** — *"no current-facing document may state a version … that the workspace
   contradicts, and that is asserted mechanically rather than by review discipline."* The release
   page breaches both: §8 E1 and E2. **C** is breached by E1 as well, since the anchor is meant to
   cover *"what users receive"*.
2. **The phases.** Nothing scheduled. D1, D2 and D3 remain event-gated and were re-run (§1).
3. **The register.** 15 rows, every closure check run, **every value matching, no trigger fired.**
   This is the first cycle in which that is true of all fifteen at scoping time.
4. **A search of tracked documents for forwarded items.** The §2 grep now hits **19** files, up
   from 18. The one new file is this cycle's own handoff, which forwards nothing §8 does not carry.
5. **Run the product as a stranger would.** `cargo install loeres-cli --version 0.32.0 --locked`
   into an empty root: real exit **0**, `loeres --version` prints `loeres 0.32.0`. **The install
   path is clean.** The defect a stranger meets is not in the binary — it is on the page that
   tells them how to trust it, which is E1.

## 8. Candidates

### 8.1 E1 — the release page publishes a digest that matches nothing a reader can download

`xtask/src/checks/release_gate/package.rs:669-671` renders, into every release page:

> For the record, this build's compressed archive hashed `<archive>`, and that value is not
> expected to reproduce elsewhere.

**Measured.** The only compressed archive reachable from that page is GitHub's auto-generated
*Source code (tar.gz)*. Downloaded and hashed for three releases, against the page's own claim:

| release | page claims | the download actually hashes | |
|---|---|---|---|
| `0.31.0` | `9535133d8485…` | `7ddc8e2c6b64…` | **mismatch** |
| `0.31.1` | `51d7793bda31…` | `4f305d98cb14…` | **mismatch** |
| `0.32.0` | `7c40cdc1414b…` | `69307cc7d6ab…` | **mismatch** |

**Three of three.** The page states a SHA-256 next to two download buttons, and it matches neither.
A reader who does the obvious thing — download, hash, compare — gets a mismatch on a signed
release, and the most security-conscious reader is the one most likely to do it.

**This is C12, and it is worse than `post-0.31.1-scope` §3.8 recorded.** That row called it *"a
digest of a file nobody can download"*. The file **is** downloadable; the digest is simply wrong
about it. The defect is not an orphaned value, it is a false one.

**Why the hedge does not save it.** *"not expected to reproduce elsewhere"* explains the mismatch
to a reader who already understands gzip determinism, and does nothing for one who does not. It is
**the documentation analogue of `#[allow(dead_code)]`** — the owner's own Consequence 2, which says
prose asserting a thing is unsupported does not remove the unsupported surface. Under P1 the
remedy is removal.

**Remedy.** Delete the two-line sentence from `render_release_notes`, keeping the uncompressed
anchor, the reproduce command, and the warning that GitHub's downloads are not that identity —
which is the part that is both true and useful. Plus an amendment to RFC 028 retiring §12's
rejected alternative, which rejected dropping the digest on a ground RFC 056 made vacuous; the
decision is shared by two RFCs, so it changes on the record, not by a template edit.

**Cost.** RFC 056's own convention binds the schedule: *"release machinery must not change in the
release that uses it."* This is release machinery.

### 8.2 E2 — `0.32.0`'s page says a shipped release is `unreleased`

`https://github.com/nabbisen/loeres/releases/tag/0.32.0` opens with:

> `## [0.32.0] — unreleased — One report, and the promises the book stopped making`

**Measured across every tag in the repository: 1 of 64.** Only `0.32.0`. At `0.29.1`, `0.30.0`,
`0.31.0` and `0.31.1` the tagged `CHANGELOG.md` already carried a date.

**The cause is the architect's, in this cycle's cut plan.** The release date was derived as row 1
of the *post-release* commit (`§6`), so the tag was created while the heading still read
`unreleased`, and the page is rendered from the tagged tree. `d7223fd` fixed `main`; the page was
already published and does not regenerate.

**This is property G's own story repeated.** G exists because a review found
`docs/src/threat-model.md` claiming `v0.20.0` against a `0.24.1` workspace *"and all twenty gates
passing"*. Here a release page claims `unreleased` against a published release, with 21 gates
passing.

**Remedy, two parts.** The page body is correctable now with `gh release edit 0.32.0
--notes-file …`, which changes no tag and no history. Structurally,
`require_single_changelog_heading` at `xtask/src/checks/release_gate.rs:328` already reads the
heading line and already receives the intended tag; it must also refuse a heading whose suffix is
`unreleased`. **The gate returned real exit 0 at this cut with that heading in hand** — that is
measured, from the cut itself, not inferred.

**Why a gate and not a procedure paragraph.** This cycle already tried prose for a cut-plan defect:
review 191 B2 added a procedure paragraph to `docs/src/development.md`, and review 192 B2 measured
that following it literally **still failed**, 14 findings. Prose has been falsified for this class.

### 8.3 E3 — the closed-pipe tests accept the outcome that means nothing was tested

`crates/loeres-cli/tests/exit_statuses.rs:1506` and `:1528` both assert membership in `{0, 5}`.
**`0` is `EXIT_SOLVED` — it is the outcome in which the pipe never broke.** Both arms therefore
pass when they have tested nothing, and cannot distinguish a door that handles a closed pipe from
one that was never asked to.

The arms say so themselves, and name the fix: *"`0.32.0` slice 6 opened the `W: Write` seam this
arm is waiting on."* **The seam exists now.** Injecting a writer that fails on write makes the
assertion exact — `5`, every run, no race. Under P4 this is the mechanism being right rather than
passing; under P3 it is the difference between a test and a formality.

### 8.4 E4 — `D6`'s row cites the wrong file, and its check cannot detect what it controls

The row reads *"`DOOR_EXIT_TRAITS` is hand-maintained (`xtask/src/checks/doc_currency.rs:1110-1122`)"*.
**Measured:** the constant is defined at `crates/loeres-cli/src/contract.rs:33`, with four members;
`doc_currency.rs` only imports it, at line 16, and the cited range now holds
`check_fenced_block_claim`, unrelated code.

The closure check — `grep -c 'DOOR_EXIT_TRAITS' xtask/src/checks/doc_currency.rs` returns `≥2` —
counts **references in the consumer**, not the definition. Delete the definition and the grep still
returns 5, and the row still reads *unchanged*. **A control that cannot observe its subject.**

This is the class D9 and D10 were already corrected for, twice, on rule 3 — *"the command whose
result decides"*. D6 was missed in that pass.

### 8.5 E5 — the identity gate does not print the identity

Carried from §4, unchanged and still a candidate: `published-identity --against-registry` reports
six cksum matches and never names the version it matched.

### 8.6 E6 — C9 and C10, triggered since `0.31.1` and still unstarted

The `CHANGELOG.md` restructure to keepachangelog 1.1.0 (**4719** lines, **64** entries) and the
documentation audit (**3066** lines across `docs/src/`). Both were triggered by `0.31.1` shipping
and neither has begun. C10 owes three findings, one of which — the `yet` sentence — slice 7 closed.

### 8.7 E7 — decision 3, never answered

One sentence pointing `docs/src/development.md`'s post-release section at the cut plan's §6 (review
193 §3). **Measured: `grep -n 'cut.plan' docs/src/development.md` returns nothing** — it was never
added. E2 is the case for it: the one artifact the cut plan's §6 governs just shipped wrong.

## 9. Ranking against the philosophy

**Consequence 1 orders this cycle, and it orders it unusually clearly.** *"A defect a user can meet
by typing a command outranks one a maintainer meets while editing a governance file."*

| | candidate | who meets it | principle | rank |
|---|---|---|---|---|
| **E1** | a published digest that matches nothing | **any reader verifying a release** | P5, P1, P2 | **first** |
| **E2** | a shipped release labelled `unreleased` | **any reader of the release page** | P5, P3 | **second** |
| **E3** | tests that pass having tested nothing | maintainer; protects a user-facing status | P3, P4 | third |
| **E4** | a register control that cannot observe its subject | maintainer, governance | P3, P4 | fourth |
| **E5** | the identity gate's missing version field | maintainer reading CI | P5, low reach | fifth |
| **E7** | the cut plan pointer | architect | P3 | with E2 |
| **E6** | C9, C10 | reader of the book and the log | P5, broad but not acute | own cycle |

**E1 and E2 are both on the release page, and that is the point.** Every other artifact this
project ships is gated: the book, the printed output, the published crates, the anchor. The release
page is rendered by code no gate reads, and it is the first thing a stranger sees. **Two
independent defects surfaced there in one scoping pass, on the two properties — B and G — that
exist to prevent exactly this.**

**E1 engages P2, which nothing else here does.** A false verification value on a signed release is
not only confusing; it is the signal a reader would use to detect tampering, and it is already
wrong. That is the only candidate touching *safe and secure*.

**E6 is deliberately not ranked into this cycle.** 4719 lines and 3066 lines are not a slice
alongside release-machinery repair, and the owner has said the `0.31` line ran too long. Splitting
them out is a scheduling judgement, which is the architect's to make and is stated in §11.

## 10. The version — the direct answer to *"scope 0.33"*

**The content in §8 is a patch release. It is `0.32.1`, not `0.33.0`.**

Checked rather than assumed: **no candidate adds, removes or changes public API.** E1 and E2 change
a GitHub page and a gate; E3 changes tests; E4 changes a governance row; E5 changes `xtask` output,
and `xtask` is `publish = false`. The door's printed output, its exit statuses and every published
crate's surface are untouched. Under semver a release of only fixes and internals is a patch, and
`0.32.1` is what this is.

**What would make it `0.33.0`.** New user-facing capability. The only capability on the books is
RFC 073 §4 — a machine-readable rendering of the door's report — and it is held under `D16` on an
`event:` condition that has not occurred: *a consumer asks, naming what they parse today.* **The
architect is not proposing to invent that demand to justify a minor number.**

**So the question behind the instruction is the owner's to answer**, and it is not *"which number"*
— it is *"does this cycle carry a feature at all."* §12 puts it there.

## 11. The schedule

**Recommended: `0.32.1` carrying E1, E2, E3, E4, E5 and E7 — the repair cycle — and C9/C10 as
their own cycle after it.**

Order inside the cycle, and the reason the order is not free:

1. **E2's page correction first**, by `gh release edit`. It is reversible, touches no tag, and
   leaves a wrong public claim standing for the least time.
2. **E2's gate**, then **E7**, together: the gate is the mechanism, the pointer is the procedure
   that failed, and reviewing them apart repeats this cycle's own enumeration mistake.
3. **E4, E3, E5** — independent of each other and of the rest.
4. **E1 last, and alone at the end**, because RFC 056's convention says release machinery must not
   change in the release that uses it. **E1's change will first render on `0.32.1`'s own page**,
   which is precisely what that convention forbids.

**Item 4 is a real constraint and the architect does not have a clean answer to it.** Either E1
lands in `0.32.1` and renders its first page for `0.32.1` — breaking the convention — or it is held
to `0.32.2` and a known-false digest ships on one more release page. **This is a decision, not a
detail, and it is in §12.**

## 12. Decision points

1. **Does this cycle carry a feature, or is it the repair cycle?** §10. Repair-only makes it
   `0.32.1`. Adding capability means opening `D16` without its trigger, which the register exists
   to prevent. **Cost of repair-only:** the two most-exposed defects are fixed fastest and the
   version is honest. **Cost of a feature:** a deferral is opened on the architect's say-so rather
   than a user's request, which is the failure the owner's philosophy test already caught twice.
2. **E1's ordering against RFC 056's convention.** §11 item 4. **Cost of landing it in `0.32.1`:**
   the convention is broken once, knowingly, on a change that only deletes output. **Cost of
   holding it to `0.32.2`:** the convention holds and one more release page ships a digest that
   matches nothing — and `0.32.1` is exactly the kind of small release that page would describe.
3. **E2's page correction — may the architect edit `0.32.0`'s published page now?** It is a
   mutation of a public artifact. **Cost of doing it:** a published page changes after the fact,
   with no record on the page itself. **Cost of not doing it:** `0.32.0`'s page says `unreleased`
   permanently. The tag and history are untouched either way.
4. **E6's cycle.** C9 and C10 have been triggered since `0.31.1` and deferred twice on size. They
   are not in `0.32.1`. **The architect proposes `0.33.0` or `0.32.2` for them as a documentation
   cycle**, and asks the owner to authorize that they keep waiting once more rather than let the
   trigger go unanswered a third time without a decision.

**Each is the owner's because each trades a principle against a cost, and none is decidable from
the tree.**
