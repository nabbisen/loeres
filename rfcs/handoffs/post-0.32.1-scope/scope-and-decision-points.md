# Scope and decision points — the cycle after `0.32.1`

**Architect, 2026-12-21.** Created at the post-release bump, which is where it has to be created:
`check_deferral_register_confirmed_this_cycle` fails when the newest scope directory names an older
version than the newest released one, and RFC 068 S6 fails once per register row this document does
not name.

**Strategic content grows in later commits that edit this file in place**, as `0.32.0`'s equivalent
did under its Amendment 1. What cannot wait past the bump is §1. **The ranking and the version
recommendation are deliberately not here yet** — they are written when the owner asks for the cycle
to be scoped, because a ranking produced before that request is a ranking nobody asked a question
of, and this project has already paid once for re-ranking a settled question to no effect
(`D1`'s retired `release:` trigger).

## 1. The register, re-confirmed row by row

**15 rows**, every one named bare below, because the gate requires it and a range names none of
them. Measured 2026-12-21 at the post-release tree, after `0.32.1` was published.

| row | state 2026-12-21 |
|---|---|
| `D1` | Phase V still deferred — its own check returns **1**, re-run. The packager/consumer event has not occurred |
| `D2` | Phase VI still deferred — its own check returns **1**, re-run. The auditor event has not occurred |
| `D3` | the corpus is **68** files, the figure the 28-file decision rested on — re-run, matching |
| `D5` | `grep -o 'loeres::[A-Za-z]*' docs/src/cli.md \| wc -l` is **4**, equal to `DOOR_EXIT_TRAITS`' four members — re-run, matching |
| `D6` | the constant has **4** members — re-run against the **corrected** check, which `0.32.1` S3 pointed at the definition rather than at an importer. First cycle in which this row's check reads the thing the row controls |
| `D7` | `cargo xtask published-metadata` real exit **0** — re-run, no instance of either blind path exists |
| `D8` | **0** `#[test]` items in `device-size-reference` — re-run, matching |
| `D9` | the generator still emits the `-v` suffix unconditionally, **1** — re-run, row stands |
| `D10` | the fixed `not performed or authorized` string is still emitted, **1** — re-run, row stands |
| `D11` | `docs/src/development.md:166` is **87** characters — re-run, matching |
| `D12` | `CHANGELOG.md`'s >100-character non-table line count is **19** — re-run and matching. **`0.32.1`'s own entry inherited none**: its longest line is 98 |
| `D13` | the `review-evidence` near-miss count is **2** — re-run and matching |
| `D14` | `grep -c 'yanked in' CHANGELOG.md` returns **0** — re-run; no release entry records a yank |
| `D15` | `grep -c 'CARGO_TERM_COLOR' xtask/src/checks/doc_build.rs` returns **0** — re-run; still unpinned, row stands |
| `D16` | `grep -c 'no machine-readable output' docs/src/cli.md` returns **0** — re-run; the promise is gone and this row is the only place the capability is tracked. **RFC 073 §4 is held here** |

**All fifteen re-run at this commit, every one matching the value its row records, and no trigger
has fired.** Thirteen were measured directly; `D7` is a gate's real exit status and `D13` is read
from `cargo xtask check`'s own near-miss count, both captured at this tree.

## 2. The position, measured 2026-12-21

| fact | value |
|---|---|
| newest released | `0.32.1`, tagged and distributed 2026-12-21 |
| newest published | `0.32.1`, six crates, **six** index `cksum` comparisons, six matches, `yanked=false` on all six |
| this tree | `0.32.2`, all seven apex documents |
| `Last reconciled` | `0.32.1`, all seven apex documents |
| tags | **65** |
| `Implemented scope` | RFCs `001-046, 048-068, 071-072` |
| stranger path | `cargo install loeres-cli --version 0.32.1 --locked` into an empty root, real exit **0**; `loeres --version` prints `loeres 0.32.1` |

## 3. What is carried into this cycle

Each item below was already enumerated, is still open, and is named here with its current
measurement rather than with the measurement it was written against.

### 3.1 E1 / C12 — the release page publishes a digest that matches nothing a reader can download

**This is the only carried item that `0.32.1` made worse by shipping.** It is now measured on
`0.32.1`'s own page, which is the fourth instance:

- the live page states the build's compressed archive hashed
  `7a74609fff1dd534ff2eb62cf3a2a0be8788abe595e2e14b39812cebcefda376`;
- the same sentence rendered from the same tag on the architect's machine gives
  `d88a37791855d5b619f96baff2efc1dc105496fdc7ae57ed21595665d7614c1c`;
- the release's `assets` list is **empty**, so neither digest names an object any reader can
  download.

So the two renderings of *"this build's compressed archive"* do not agree with each other, and
neither describes anything reachable. **The remedy is an amendment to RFC 028 retiring §12's
alternative on the record, not a template edit**, because what changes is a decision two accepted
RFCs share. **RFC 056 §0's convention — release machinery does not change in the release that uses
it — is what ranks it**, and the owner's decision on that ordering (cut plan §8 decision 2) is
still open. **It ships again in every release until it is answered.**

### 3.2 E6 — C9 and C10, triggered since `0.31.1`, now through a third cycle

C9 is the `CHANGELOG.md` restructure to keepachangelog 1.1.0 (**4719** lines, **64** entries at the
time of measurement) and C10 is the documentation audit (**3066** lines across `docs/src/`). Both
were triggered by `0.31.1` shipping. Neither has begun, and `0.32.1` is the second cycle to pass on
the fired trigger. Cut plan §8 decision 3.

### 3.3 E7 — the pointer that was never written

One sentence pointing `docs/src/development.md`'s post-release section at the cut plan's §6
derivation (review 193 §3). **Measured again at this commit: `grep -c 'cut.plan'
docs/src/development.md` returns `0`.** It was dropped from the `0.32.1` handoff after being ranked
*"with E2"*, which was the architect's own enumeration mistake and is recorded as such.

### 3.4 The publication date is ungated, and the same reconciliation row failed twice

`0.32.1`'s cut repaired `docs/src/specifications.md`'s false publication date for `0.32.0`
(2026-12-19 for an event on 2026-12-20 JST). **While writing this cycle's row 4 the architect found
the same reconciliation had failed a second way in the same paragraph**: the rolling narrative that
leads *"What is on crates.io."* skipped `0.32.0` entirely, so a reader was told the newest published
version's number and nothing about what it does. That is repaired in this commit alongside
`0.32.1`'s own sentence.

`release_table_crates_io_paragraph` (`xtask/src/checks/doc_currency.rs:3320`) asserts the lead
sentence's version and the `RFCs` list. It reads neither the date nor whether the narrative names
the release. **Two defects in two cycles, in the same paragraph, both invisible to the gate that
owns it** — which is the case for gating it, and the reason a gate is not a patch-release change is
the only reason it was not written at the cut.

### 3.5 RFC 073 sits in `rfcs/accepted/` with `0.32.0` having implemented all but §4

`D16` holds §4. No gate objects: `status_matches_folder` is satisfied. Whether a partly-deferred
RFC moves to `rfcs/done/` is a governance question no document answers, and it is not urgent — it
reaches a maintainer editing a governance folder, never a user typing a command.

## 4. Decision points

Three of the `0.32.1` cut plan's four decisions were answered by the cycle itself. **Two remain
open and are carried here unchanged**, because neither was blocking and both are the owner's:

1. **E1's ordering against RFC 056** — §3.1. **Cost of landing it in `0.32.2`:** the convention
   *"release machinery must not change in the release that uses it"* breaks once, knowingly, on a
   change that only deletes output. **Cost of holding it again:** one more release page ships a
   digest matching nothing, and the count of instances goes from four to five.
2. **E6 — C9 and C10** — §3.2. **Cost of waiting again:** a fourth cycle passes on a fired trigger.
   **Cost of including them:** 4719 and 3066 lines of restructuring in a cycle whose other
   candidates are small.
