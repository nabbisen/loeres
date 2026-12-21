# Implementation handoff — the repair after `0.32.1`

**Architect, 2026-12-21.** Authorized by the owner after
`rfcs/handoffs/post-0.32.1-scope/philosophy-test.md`. **Every value below was measured at
`37170f5`, not recalled.**

**Five slices, S0-S4.** **S0 lands first** — it creates the heading the others write into. S1 is
independent of the rest. S2 and S3 share `CHANGELOG.md` and must land in that order, because S3's
gate reads what S2 writes.

## 0.1 No tag, no publication, and the number is decided later

**The first draft of this handoff called the work `0.32.2`. That was wrong, and the owner caught
it.** The question is not patch-versus-minor. It is that **no slice here changes one byte of any
published crate.**

Measured at `37170f5`:

| fact | value |
|---|---|
| `.md` files packaged, each of the six crates | **1** — `README.md`, and no slice touches it |
| `CHANGELOG.md` packaged | **no** |
| `docs/` packaged | **no** |
| `xtask/`, which S1 and three gates live in | `publish = false` (`xtask/Cargo.toml:10`) |

So publishing `0.32.2` would put six crates on crates.io whose content is **identical to
`0.32.1`'s** apart from a version string and a lockfile. Semver's patch clause, quoted rather than
recalled, is *"MUST be incremented if only backward compatible bug fixes are introduced. **A bug
fix is defined as an internal change that fixes incorrect behavior.**"* **These are not internal
changes to the software.** They fix incorrect statements in documents no package carries.

**It would be the `0.31.1` defect inverted.** There a number understated what shipped; here it
would announce a change to every reader and deliver none — a signal with no content, which P5
rejects and P1 calls carried surface.

**Where the work does reach readers, measured.** `CHANGELOG.md` and `docs/src/` are read from the
repository — there is no Pages deployment, `mdbook` appears in `.github/workflows/release.yml` only
as a build gate — so **S2, S3 and S4 are live the moment they are on `main` at the authoritative
remote**, which is the only `main` a reader can see; a commit on the architect's disk reaches
nobody. S1 changes a template that renders at a tag, so its effect appears on **the next release
page**, whichever release that is.

**Therefore, approved by the owner 2026-12-21: these four slices land on `main`, nothing is tagged
and nothing is published, and the next release's number is decided when that release has content.**
The apex `This tree: 0.32.2` stays what it already is — the label of the next release, not a
promise to cut one.

**Folding the work into a named `0.33` was considered and rejected on measurement.** Everything that
could make a minor is held behind an **event** trigger nobody can schedule: `rfcs/accepted/` holds
047 (the standing destination document), **069 and 070** — Phase V, held by `D1`'s *a packager or
consumer asks* — and **073 §4**, held by `D16`'s *a script author asks, naming what they parse*.
`rfcs/proposed/` is empty. Naming the repair `0.33` would put it behind a feature with no trigger,
which is the carried-thing-that-justifies-nothing this project has paid for twice.

## 0.2 What this work is

Three carried defects and one carried finding, all of them things a reader can meet and no gate
holds:

- **S1** — the release page publishes a digest of a file no reader has.
- **S2** — two published versions have no changelog entry, and one entry names a version that was
  never released.
- **S3** — all 34 of the changelog's version links are dead.
- **S4** — nothing a user reads says that version numbers before 2026-12-19 were assigned under a
  test that did not count printed output.

**What this cycle is not.** The `CHANGELOG.md` restructure into Keep a Changelog's six categories
is **declined on measurement**, not deferred — `philosophy-test.md` §2.2. S2 and S3 fix what is
broken; nothing re-buckets an entry.

## 0.3 S0 — first, the heading this work accumulates under

**`main` has no heading for the version it says it is.** `grep -n '^## \[0\.32\.2\]'
CHANGELOG.md` returns nothing, while all seven apex documents say `This tree: 0.32.2`. **The
`0.32.0` post-release commit created its successor's placeholder — `d7223fd` added `## [0.32.1] —
unreleased` — and the `0.32.1` post-release commit did not.** That omission is the architect's, and
**no gate noticed**, which is why it is S0 rather than a footnote.

Add, immediately beneath the preamble and above `## [0.32.1]`:

```text
    ## [0.32.2] — unreleased

    **Release status:** unreleased
```

(indented by four spaces here only so that this handoff carries no bare changelog-heading line of
its own; write it unindented.)

`0.32.2` matches the apex `This tree`, which is the existing convention; **if the next release turns
out to carry a feature and becomes `0.33.0`, renaming the heading is a cut step**, and the cut plan
must carry it — a renamed placeholder inherits its body, which has cost this project a release page
once already.

**Then write each slice's bullets into that entry as the slice lands**, rather than at the end. An
entry assembled at a cut is an entry nobody reviewed.

## 1. S1 — the page stops publishing a digest of a file nobody has

### What is wrong

`xtask/src/checks/release_gate/package.rs:669-671`, inside `render_release_notes`, renders:

> project anchors the uncompressed tar instead. For the record, this build's
> compressed archive hashed `{archive}`, and that value is not expected to
> reproduce elsewhere.

`{archive}` is the `.tar.gz` the gate wrote inside its own evidence directory. **It is never
attached** — `gh release view 0.32.1 --json assets` returns `[]` — so no reader can compare it
with anything. Measured on `0.32.1`: the live page says
`7a74609fff1dd534ff2eb62cf3a2a0be8788abe595e2e14b39812cebcefda376` and the same sentence rendered
from the same tag locally says `d88a37791855d5b619f96baff2efc1dc105496fdc7ae57ed21595665d7614c1c`.
**Two values for one phrase, neither naming anything fetchable.**

### What to change

1. **Delete the sentence** from the format string — the text after `project anchors the
   uncompressed tar instead.` up to and including `reproduce elsewhere.`, leaving that paragraph
   ending at `instead.`
2. **Delete the now-unused format argument** `archive = digests.archive,` at
   `package.rs:676`.
3. **Replace the positive assertion with a negative guard.**
   `package.rs:1121` currently reads
   ```rust
   assert!(notes.contains(&format!("hashed `{}`", "c".repeat(64))));
   ```
   Remove it and assert instead that the page carries **no** archive digest — the `"c".repeat(64)`
   value must not appear anywhere in `notes`, while `"d".repeat(64)` (the uncompressed anchor)
   still must.

### Constraints, measured

- **`ArchiveDigests.archive` stays.** It is still used at `package.rs:705` for `EVIDENCE.md`, where
  the file it names sits in the same directory and RFC 028 §11 item 2's stated purpose holds.
  **Do not remove the field and do not touch the `EVIDENCE.md` template.** `D10`'s closure check
  reads that template.
- **No RFC amendment.** RFC 056 §S3 (`rfcs/done/056-a-release-page-that-states-the-anchor.md:
  229-236`) fixes the page's substance as four items and this digest is not among them; the change
  restores the page to its own specification. Say so in the commit message, and do not open an RFC.
- **The paragraph's remaining work is correct and stays**: the bolded sentence that GitHub's own
  downloads are not the identity, and the `git archive --format=tar <tag> | sha256sum` command.

### Why the guard is required, not optional

`grep -n 'compressed archive hashed' xtask/src/checks/release_gate/package.rs` returns **only the
format string** — **no test asserts the sentence today**, which is why it survived four releases.
The precedent for the guard is eleven lines below the line you are deleting:
`release_notes_state_no_unpublished_release_count` (`package.rs:1133`), whose own doc comment says
*"A deletion with no guard is a deletion that comes back."* **Follow that shape.**

### Proof required

- The two new/changed unit tests pass, and a **mutation proof**: restore the deleted sentence, show
  the negative guard **fails**, then restore the fix. Assert the mutation applied — a `sed` that
  matched nothing passes silently.
- `cargo xtask release-gate` on a local dry run, real exit `0`, and the generated
  `RELEASE_NOTES.md` read directly: `grep -c 'compressed archive' RELEASE_NOTES.md` returns `0`,
  and the uncompressed anchor and its command are both still present.

## 2. S2 — the two published versions with no entry, and the one entry that is not a version

### What is wrong, measured

`comm -23 <(git tag | sort) <(grep -o '^## \[[^]]*\]' CHANGELOG.md | sed 's/^## \[//; s/\]$//' |
sort)` returns **`0.7.2`** and **`0.8.0`**. Both are **published on crates.io** — confirmed against
the sparse index. `CHANGELOG.md`'s first sentence is *"All notable changes to Loeres are recorded
here."* **For two installable versions that sentence is false.**

The file jumps from `## [0.9.0]` (`CHANGELOG.md:3881`) to `## [0.7.1]` (`:4023`). The content is
not lost — it was **filed under the wrong version**: `0.9.0`'s entry records RFC 004 as
*Implemented (v0.8.0)* at `:3975` and names the mirror release as `v0.7.2` at `:4010`. A reader
looking up `0.8.0`, the release that added the static storage engine, finds no heading for it.

The mirror defect: **`## [0.10.2]`** (`:3765`) names a version that is **neither tagged nor
published** — `git tag` does not list it and the index does not carry it.

### What to change

1. **Write `## [0.8.0]` and `## [0.7.2]`**, in descending order between `0.9.0` and `0.7.1`.
   - Source material, measured: `0.7.1..0.7.2` is one commit, `b2dc248 In-repo spec mirror caught
     up to v0.7.0 (docs only)`; `0.7.2..0.8.0` is one commit, `411e153 Static storage engine
     (RFC 004); Milestone 2 underway`.
   - **`0.7.2` has an exact structural precedent**: `## [0.6.4] — 2026-06-27 — In-repo spec mirror
     caught up to v0.6.3 (docs only)` at `:4130`. Follow its shape and length; do not invent a
     richer entry for an older release than its neighbours carry.
   - Dates come from the tags, not from today: use `git log -1 --format=%ad --date=short <tag>`.
   - **Neither entry carries a `**Release status:**` line.** The preamble states status lines run
     *"from `0.20.2` onward"*, and these are older. Do not break that statement to satisfy a
     uniformity nobody asked for.
   - Say what the release did, in the voice the surrounding entries use. **Do not re-describe it
     from `0.9.0`'s entry and do not edit `0.9.0`'s entry** — its sentences are true, and rewriting
     a shipped entry is out of scope.
2. **Mark `0.10.2`.** Add `**Release status:** withdrawn candidate` beneath its heading.
   `withdrawn candidate` is already one of the three values `CHANGELOG_STATUS_VALUES`
   (`xtask/src/checks/doc_currency.rs:232`) accepts, so this needs no parser change — **check that
   constant before writing the line.**
3. **One preamble clause.** The sentence *"Release-status lines from `0.20.2` onward say which of
   the two hold."* gains a clause naming the one earlier entry that carries one and why — because
   `0.10.2` names a candidate that was never tagged.

### Constraints

- **`D12` must still return 19.** `awk '!/^\|/ && length($0)>100' CHANGELOG.md | wc -l`. Three new
  entries' prose must inherit no line over 100 characters. Re-measure, do not assume.
- **Four gates read this file**: `doc-currency`, `published-metadata`, `release-gate` and `D12`.
  Run the full battery, and state in the request that you did.
- **No existing entry's content changes in meaning.** That is the one invariant this slice cannot
  break.

## 3. S3 — all 34 version links are dead, and a gate that would have said so

### What is wrong, measured

`grep -c '^\[0\.[^]]*\]: ' CHANGELOG.md` returns **34**, and every one points at
`releases/tag/v<version>`. **No tag in this repository carries a `v` prefix** — `git tag | grep -c
'^v'` returns **0**. Checked over HTTP with a generic agent:
`https://github.com/nabbisen/loeres/releases/tag/v0.8.0` → **404**;
`https://github.com/nabbisen/loeres/releases/tag/0.32.0` → **200**.

**All 34 are dead**, and two of them — `[0.7.2]` and `[0.8.0]` at `:4761-4762` — define links for
entries that did not exist until S2. **No gate sees any of this**:
`xtask/src/checks/link_audit.rs:59` skips external targets via `external_or_anchor`, read rather
than inferred.

### What to change

1. **Drop the `v` from all 34 definitions**, so each reads
   `[<version>]: https://github.com/nabbisen/loeres/releases/tag/<version>`.
2. **Add a definition for every entry that lacks one**, so all 64 headings are linkable — Keep a
   Changelog's *"Versions and sections should be linkable"*, which is the principle this slice
   serves. Measured: definitions currently stop at `0.19.0`.
3. **Add the gate.** It asserts, for `CHANGELOG.md`:
   - every `## [<version>]` heading has exactly one `[<version>]:` definition, and the reverse;
   - every definition's URL is exactly `releases/tag/<version>` for its own version — **no `v`**;
   - every linked version **is a tag in this repository**, except an entry whose release status is
     `withdrawn candidate`, which must **not** be.

**The gate must not touch the network.** `git tag` is local and decides the same question; a gate
that fetches a URL would fail offline and in a clean checkout. **Put it where the other
`CHANGELOG.md` assertions live** (`doc_currency.rs`), not in `link_audit`, whose charter is
repository-internal Markdown links.

### Proof required

**A mutation proof per clause** — the gate must be shown to fail when: a definition keeps its `v`;
a heading has no definition; a definition has no heading; a linked version is not a tag; and
`0.10.2` is linked without its `withdrawn candidate` status. **Five mutations, five failures, each
restored.** A gate proved to fire on one clause is not proved on the others: firing earns trust in
its negatives, never in its coverage, and this project has paid for that distinction twice.

## 4. S4 — what a version number meant before 2026-12-19

### What is wrong

`post-0.31.1-scope/scope-and-decision-points.md` §0.2 item 3 records that releases were numbered
under a test that asked *"adds public surface? breaks a caller?"* and did not count **printed
output** — so `0.31.1` (seventeen new printed sentences), `0.21.1` (*"Constrained quadratic
programming"*) and `0.6.3` (a published crate renamed) all shipped as patches. The owner corrected
the test on 2026-12-19.

**The correction is recorded only at `docs/src/development.md:410`**, which is maintainer-facing.
Nothing a user reads says it. A version number is the most-read signal this project emits, and the
reader it misleads is the one who reads `0.31.1` as *"a patch, I need not read the changelog."*

### What to change

One short paragraph in `docs/src/specifications.md`, beneath the release table, stating that
version numbers for releases **before 2026-12-19** were assigned under a narrower test that did not
count printed output; that `0.31.1`, `0.21.1` and `0.6.3` are the clearest cases; and that the
artifacts are correct — nothing is yanked or withdrawn — so what was wrong is the **signal**, not
the release. **Do not renumber anything and do not edit the table's rows.**

**Then gate the paragraph**, in `doc_currency.rs` beside `release_table_crates_io_paragraph`: the
three version numbers and the date must be asserted, because a paragraph of prose with no gate is
the exact defect class RFC 047 property **B** exists for — and this release is about checks that
did not check what they claimed.

## 5. What must not change

- **Property F.** `git diff --name-only -- crates/loeres/ crates/loeres-backend-static/
  crates/loeres-device/` must be **empty** at every commit.
- **`loeres-cli` has exactly two `pub` items.** `check-public-api` asserts it.
- **No printed output of the `loeres` binary, no exit status, no public API, and no packaged
  file.** If a slice seems to need one, **stop and say so** — it would mean the work belongs to a
  release rather than to `main`, and §0.1's whole basis would have to be re-decided.
- **The `0.32.1` entry and the identity block are finished.** Do not touch them.
- **No tag, and nothing published** — not merely unauthorized here, but not wanted: §0.1. Both
  remain the architect's and the owner's in any case.

## 6. Before you request review

State, with each value read as a real exit status rather than from a printed line:

- `cargo xtask check` — real exit, the summary gate-line count, the near-miss count, the
  `DEFERRAL` count;
- `cargo test --workspace --all-features` — passed, failed, result-line count;
- `cargo fmt` and `cargo clippy --workspace --all-features --all-targets -- -D warnings`;
- **`D12` re-measured**, and the register row untouched otherwise;
- the **mutation proofs**: S1's one and S3's five, each naming what failed and that the mutation
  applied;
- that property F is empty and `check-public-api` passed;
- that no tag was created and nothing was published.
