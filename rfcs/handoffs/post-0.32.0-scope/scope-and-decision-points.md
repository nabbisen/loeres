# Scope and decision points — the cycle after `0.32.0`

**Architect, 2026-12-20.** Created at the post-release bump, which is where it now has to be
created: since `0.32.0`'s slice 4, `check_deferral_register_confirmed_this_cycle` fails when the
newest scope directory names an older version than the newest released one, and RFC 068 S6 fails
once per register row this document does not name. **Both of those were measured, not assumed —
architect reviews 191 §2 and 192 §3.**

**Strategic content grows in later commits that edit this file in place.** What could not wait past
the bump is §1.

## 1. The register, re-confirmed row by row

**15 rows.** `D16` opened during `0.32.0` when RFC 073 was accepted. Every row is named bare below,
because the gate requires it and a range names none of them.

| row | state 2026-12-20 |
|---|---|
| `D1` | Phase V still deferred — its own check returns `1`, **re-run** |
| `D2` | Phase VI still deferred — its own check returns `1`, **re-run**. The auditor event has not occurred |
| `D3` | waits on the corpus figure the owner's 28-file decision rested on — **not re-run this commit** |
| `D5` | the four door traits are still prefixed — **not re-run this commit** |
| `D6` | carried; condition unchanged — **not re-run this commit** |
| `D7` | carried; condition unchanged — **not re-run this commit** |
| `D8` | carried; condition unchanged — **not re-run this commit** |
| `D9` | carried; condition unchanged — **not re-run this commit** |
| `D10` | carried; condition unchanged — **not re-run this commit** |
| `D11` | carried; condition unchanged — **not re-run this commit** |
| `D12` | `CHANGELOG.md`'s >100-character non-table line count is **19**, **re-run** and matching |
| `D13` | the `review-evidence` near-miss count is **2**, **re-run** and matching |
| `D14` | `grep -c 'yanked in' CHANGELOG.md` returns **0**, **re-run** — no release entry records a yank |
| `D15` | `grep -c 'CARGO_TERM_COLOR' xtask/src/checks/doc_build.rs` returns **0**, **re-run** — still unpinned, row stands |
| `D16` | `grep -c 'no machine-readable output' docs/src/cli.md` returns **0**, **re-run** — the promise is gone and this row is now the only place the capability is tracked |

**Seven of fifteen were re-run and named with their measured values; eight were not, and are marked
so rather than described as confirmed.** `docs/src/development.md` requires the row-by-row
re-confirmation at the bump, and a row whose check was not run is not re-confirmed. **The eight
remain owed, and §3 carries them with a trigger rather than leaving them to a later reader's
goodwill.**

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

**Condition:** before the next release is cut, every row in §1 marked *"not re-run this commit"* has
its closure check run and its measured value recorded here. **Trigger:** the next cut plan's §1,
which is where measured facts belong and which has held correct across three cycles while §4 and
§6 did not.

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


**The register's closure-check column cannot be read mechanically.** Several cells contain shell
pipelines, and their `|` characters are indistinguishable from the table's own delimiters — so
splitting a row on `|` puts `D6`, `D7`, `D10`, `D11` and `D13`'s `Confirmed` value where the check
should be. **Measured while trying to extract all fifteen checks to run them.**

This is why seven rows were re-run and eight were not: the seven are the ones whose checks could be
read unambiguously. **A register whose entire purpose is mechanical control has a column no machine
can parse**, which is a P3 problem and a candidate for this cycle.
