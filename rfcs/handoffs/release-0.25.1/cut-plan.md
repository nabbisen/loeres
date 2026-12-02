# Release 0.25.1 — cut plan

**Author tier.** `architect`. **Date:** 2026-12-01.
**Status.** Executed 2026-12-01 — cut, tagged, signed and distributed. **Published to crates.io 2026-12-03**, from a worktree at the tag (`671e6ce`), all five crates. §6's reconciliation landed the same day.
§3's decision was taken before step 1 after all, by the owner's acceptance of the revised
recommendation, rather than after step 10 as this plan expected. §5.1 records what the first
live render found. The two items that were the owner's are both **decided 2026-12-03**:
`0.25.1` is published to crates.io, and its Release page **keeps CI's own rendered file** rather
than being re-rendered locally and re-uploaded — the page then stays the artifact the gate run
produced, which is the whole point of RFC 056's anchor, and no hand-made body can diverge from it.
§6's reconciliation commit has landed.
**Batch record.** `rfcs/handoffs/release-0.25.1/batch-handoff.md`.
**Evidence.** Architect reviews 133-137. RFC 056 accepted at review 130; reviews 134-137 carry
the conventions, the gate corrections and the push protection this release records.

**Whose file this is: the architect's.** A pre-flight for an irreversible procedure, written
before execution rather than recalled during it.

**What is unusual about this one.** `0.25.1` is the release that first *uses* the machinery it
ships. RFC 056 was deliberately sequenced after `0.25.0` because release machinery must not
change in the release that uses it — so the tagged run of this cut is the **first live exercise**
of `RELEASE_NOTES.md` and of the `github-release` job. Both are gate-held at every slice, so the
risk is a red tag run, not a bad page; §7 prices it.

## 1. The position is `0.25.1`, and no bump is due

`docs/src/development.md`'s table: *only measures or documents* → the patch already on `main`.
Nothing in this release adds callable functionality or breaks a caller, so **§5 contains no bump
step** — step 4 is a check.

Verified on `b5e03ac`: workspace `0.25.1`; the five internal pins `0.25.1`; all seven apex
`This tree: 0.25.1`; `Last reconciled: 0.25.0`, which RFC 024's strict inequality requires until
§6; exactly one `## [0.25.1]` CHANGELOG heading.

## 2. Scope — one RFC, amended

| RFC | moves to `rfcs/done/` | why |
| --- | --- | --- |
| 056 a release page that states the anchor | **yes** | implemented (S1-S3 verified in the tree: `package.rs:497` writes `RELEASE_NOTES.md`, `release.yml:72-115` carries the job), Amendment 1, plus reviews 136 and 137 |
| 047 the state worth aiming at | no | a destination; its phases live in `rfcs/destination-sequence.md`, II-VI `deferred` |

Its Status line, exactly — `check-rfcs` requires a `done/` RFC's Status line to name its
amendments and `doc-currency` forbids the clause while Accepted, so this edit is correct **only**
as part of the move:

```text
**Status.** Implemented (v0.25.1). Amendment 1 was made while Accepted, under RFC 000's in-place-amendment rule.
```

### 2.1 The apex scope

`rfcs/done/` then holds 001-046 and 048-056, so `implemented_scope` renders:

```text
Implemented scope: **RFCs 001-046, 048-056**.
```

Byte-identical in all seven `APEX_DOCS`, or `check_apex_currency` reports `APEX MISMATCH`.
047's gap persists and still costs nothing.

### 2.2 The Accepted table keeps exactly 047

After the move, `## Accepted RFCs` holds one row. `## Proposed RFCs` keeps `None currently.`

## 3. The one decision left to the owner: publish, or distribute only

RFC 021 §7 makes publication separately authorized, and it is irreversible: a version can be
yanked, never replaced. **The procedure is the same under either answer up to step 10** — a tag
is pushed, the tagged `release-gate` job is watched, and only then can publication happen at all.
So this decision does not block the cut and is better answered at the green light than now.

**I recommended distribute-only when the cut was proposed, and that recommendation understated
its cost. It is withdrawn.** What it missed: three sentences in this repository state the
never-published set, and **no gate holds any of them.**

1. `xtask/src/checks/release_gate/package.rs`'s `render_release_notes` prints, as the last line
   of every release page it will ever render: *"five releases of this project were distributed and
   never published."* Distribute-only makes that **six**, and the first page to carry the sentence
   would be `0.25.1`'s own — a release page wrong about itself, in a literal that this project's
   tests assert and no gate can recount.
2. `docs/src/specifications.md`'s *"`0.21.0` through `0.22.0` were tagged and distributed but never
   published, and they stay that way"* would understate the set, and the set would no longer be a
   contiguous range, so the sentence must be reworded rather than extended. RFC 052 §4 left this
   paragraph's non-currency claims out of the assertion deliberately, so nothing catches it.
3. The same section's *"the registry and this tree describe the same library"* becomes false.

**Recommendation: publish, after the tagged run is green.**

- *Cost of publishing.* One version number spent irreversibly on a release whose substance is
  conventions, evidence rendering and CI hardening.
- *Gain.* The one registry-visible change actually reaches registry users: `loeres-device` no
  longer pulls `loeres-backend-static` unless `owned-arrays` is enabled. That is a strict
  improvement to a dependent's graph, semver-clean as a patch — the feature set is unchanged at
  five, measured with `cargo metadata` before and after — and it is the only change here that a
  crates.io consumer can observe at all. Publishing also keeps registry equal to tree, which is
  the state every one of the three sentences above is written around.
- *Cost of distribute-only.* The three hand-written corrections above, none gate-held, in exchange
  for withholding a change that cannot break anything.

## 4. What is different at this cut

1. **First live render of `RELEASE_NOTES.md`,** and first run of the `github-release` job. The
   notes are rendered from `CHANGELOG.md`'s `0.25.1` section, so step 3's edits are what the
   release page will say.
2. **The README does not move.** `check_readme_requirements` binds its advertised requirement to
   the `MAJOR.MINOR` of `Last reconciled`; §6 moves that `0.25.0` → `0.25.1`, same minor, so
   `README.md` is untouched — unlike `0.25.0`, which moved four lines.
3. **One CHANGELOG omission to repair, not merely a date** (step 3 item 2).
4. **An amended RFC moves** (§2) — a form `check-rfcs` enforces only at the move.

## 5. The cut, in order

1. **RFC 056 `accepted/` → `done/`**, with §2's Status line, and its index row in `rfcs/README.md`
   moved to the Done table with `Implemented (v0.25.1)`.
2. **Apex `Implemented scope` → `RFCs 001-046, 048-056`** in all seven `APEX_DOCS`,
   byte-identical.
3. **`CHANGELOG.md` — two edits:**
   - date the heading and add the subtitle:

     ```text
     ## [0.25.1] — 2026-12-01 — A release page that states its anchor, a push gated by a hook, and one dependency that became optional
     ```

   - **the `workflow_dispatch` change is in the tree and in no entry.** `b5e03ac` added
     `workflow_dispatch:` to `ci.yml`, `msrv.yml` and `no-std.yml` after `ci` produced **no run at
     all** for `bfcca08` while `msrv` and `no-std` both ran and passed on the same push — three
     workflows active, trigger blocks byte-equivalent, cause not established on our side. The
     actionable gap was that a run GitHub never created could not be asked for. Record it in the
     pre-push paragraph, which is where the *read the `ci` run* half already sits; no gate asserts
     that a change is recorded, which is why it is written here.

   Keep `**Release status:** unreleased` — §6 sets it.
4. **Check, do not edit:** §1's five facts.
5. `cargo xtask check` → **20 gates PASS**, on the gate's own exit status, never through a pipe.
6. `cargo xtask release-gate --intended-tag 0.25.1` → PASS. Whole stream to a file; commit first,
   the gate refuses on a dirty tree. **Read the rendered `RELEASE_NOTES.md` in the evidence bundle
   before tagging** — it is the page users will read, and this is its first render.
7. Commit, push `main`. The pre-push hook runs the four document gates; `ci` is read after.
8. **Recompute the RFC 028 anchor by hand** at the revision to be tagged, three ways: the archive
   bytes, `gunzip -c <archive> | sha256sum`, and `git archive --format=tar <rev> | sha256sum`. The
   last two must agree; that value is the cross-environment identity, and it is the value the
   release page now states.
9. **Tag `0.25.1`** annotated, confirm it peels to the intended revision, push it.
10. **Wait for the tagged CI `release-gate` job** with `gh run watch` before any `distributed`
    claim (RFC 021 §7). A polling loop without a delay does not wait. **Then confirm the GitHub
    Release exists and its body is the rendered notes** — new at this cut — and only then put §3
    to the owner.

### 5.1 What the first live render found (recorded during execution, 2026-12-01)

Step 6's hand-read is why it exists. Two self-references in the RFC 056 paragraph are correct in
`CHANGELOG.md` and **wrong on the page that paragraph describes**, because `render_release_notes`
copies the entry verbatim:

- *"correct on this record, absurd on a release announcement"* — on the page, *this record* **is**
  the release announcement.
- *"whether a version is on crates.io is still stated only in this file"* — on the page, *this
  file* reads as the page, the opposite of what it means. The anchor block forty lines below
  states the same fact correctly, naming `CHANGELOG.md`.

Both now name the file instead of pointing at it, and the entry says why. **Neither architect
review 136 nor 137 caught this**, because both read the entry and the renderer's tests, and
neither read a rendered page: the defect exists only after the copy. The general form — *a
document that is quoted into another context cannot refer to itself deictically* — is not held by
any gate, and a term list could not hold it without catching legitimate prose. It belongs with the
citation convention in `docs/src/documentation-convention.md` and is carried to §8.

## 6. The post-release commit

1. `CHANGELOG.md` `0.25.1` → `released (tagged 2026-12-01, distributed 2026-12-01)`, plus
   `; published to crates.io` **only if §3 chose publish** — the phrase must equal one of the two
   literals `is_published` compares, or it fails closed.
2. A new `## [0.25.2] — unreleased` section, or `release-gate`'s **first** preflight refuses.
3. `docs/src/specifications.md`: the row `| \`0.25.1\` | 2026-12-01 | 001-046, 048-056 |`, and the
   `What is on crates.io.` paragraph moved to `0.25.1` **if published** — RFC 052 clause 5 binds it
   to the newest *published* version. **If distribute-only, §3's three sentences are corrected
   here instead**, including the literal in `package.rs`.
4. All seven apex documents: `Last reconciled` → `0.25.1`, `This tree` → `0.25.2`.
5. The workspace version and the **five** internal `[workspace.dependencies]` pins, or
   `published-metadata` fails closed.
6. **All eight lockfiles, each with `--workspace`.** Unscoped, `cargo update` relocks every
   third-party dependency the ranges permit. Then verify: every changed line a version string on
   this workspace's own five crates. `0.24.2` and `0.25.0`'s bumps each came out at **27 lines**.
7. `README.md` is **not** touched (§4 item 2).

**Advisory drift at cut time is normal maintenance, not an emergency** (RFC 045 Amendment 1); the
fix pattern is a **scoped** `cargo update -p <crate>`, never a bare one.

## 7. Risks

- **Functional — Low.** No solve path, no numerical behaviour, no error mapping, no public API
  changed. The only manifest change makes a dependency optional behind the feature that already
  gated every use of it.
- **Business — Low.** Nothing a caller compiled against moves. A caller that reached
  `loeres-backend-static` *through* `loeres-device` without `owned-arrays` must name it directly —
  stated in the entry, and reachable only by someone depending on an undeclared path.
- **Operational — Medium, and concentrated in one place.** The tagged run exercises
  `RELEASE_NOTES.md` and the `github-release` job for the first time. Both are held by
  `release-gate` on every slice and by `needs: release-gate`, so a failure is a red tag run before
  any page exists, not a wrong page — but step 6 reads the rendered notes by hand anyway, because
  a gate asserts the shape of that file and not whether it reads well. Secondary: `ci` silently
  produced no run for one push three days ago; `workflow_dispatch` is now the recourse and step 7
  reads the run rather than assuming it.
- **Security — Low.** No trust-root or channel change. The `github-release` job holds
  `contents: write` alone, after the twenty-gate job, on a tag ref only, and attaches **no
  artifact** — the anti-goal is no channel without verifiable artifact identity. Publication, if
  authorized, ships source whose packaged file set `published-metadata` asserts per commit.

## 8. Open after `0.25.1`

- **The reproducibility question, owner-facing and still unowned** (reviews 128 §2.1, 129 §4,
  130 §4, 136 §4): `rust-toolchain.toml` pins a moving `channel = "stable"` in a project whose
  central claim is evidence a stranger can reproduce. **Five data points** from this sequence.
- **Branches and pull requests, owner-facing** (review 137 §4): whether to adopt them so CI gives
  feedback before review and a required check makes a red `main` structurally impossible rather
  than hook-dependent. Two red pushes to `main` are the measurement; the hook is a mitigation, not
  the structure.
- **RFC 047's Phases II-VI** stay `deferred`; **Phase II's audience question** is the owner's, and
  Phase III waits on it. The `Accepted` table holds 047 alone, so the next release's scope is
  **unsourced** until that question is answered or a new RFC is proposed.
- **A self-reference survives into a context that makes it false** (§5.1): `RELEASE_NOTES.md`
  copies a `CHANGELOG.md` section onto a release page, so *this file* and *this record* change
  referent. Found by hand at the first live render, missed by two reviews that read the source and
  the tests. Candidate for `docs/src/documentation-convention.md` §4, beside the rule that a
  citation names a section rather than a line; **no gate can hold it**, which is the reason to
  write it down.
- **The `pre-push` hook is silent on success** (added 2026-12-02), so its absence of output is
  indistinguishable from its not having run. Confirmed functional by direct invocation during
  this cut — exit 0, 0.49 s — and deliberately not modified mid-release. Same class as the `ci`
  run that was never created: a mechanism whose working cannot be observed has to be asked for
  explicitly.
- **A tracked `cargo xtask watch-runs <sha>`** (added 2026-12-02). Five hand-written versions of
  the same post-push check in two days, each wrong differently: a chained `&& push` with the
  status printed instead of gating; a subset of gates instead of the aggregate; `gh`'s Go
  template rendering run IDs as `4.6644345546e+10`; zsh not word-splitting an unquoted `$ids`;
  and a listing taken before all three runs had registered, which the count assertion caught.
  Two of the five reported success for total failure. The argument is the `pre-push` hook's own
  — a machine holding the claim rather than a person remembering it — and the cost is one more
  `xtask` subcommand with its tests. **Not built during a release**, and owner-facing because of
  that cost.
- **The themes `T4`-`T7`** still have no definitional home (RFC 053 §2.3); **`Carries RFCs`** is
  bounded and ordered, not verified (RFC 052 §0.1); and the `0.25.0` scope file's §1.1
  linear-objective step is **unimplemented**.

## 9. The publication, as executed (2026-12-03)

**Revision: the tag, not `main`.** Published from a detached worktree at `0.25.1` (`671e6ce`),
twelve commits behind `main` at the time. The written procedure
(`docs/src/development.md:238-282`) gives the order and the pre-checks but **not which revision
to publish from**, because publication has always happened while `main` still stood at the tag;
the two-day deferral is what made the question appear.

**Why the tag.** `git diff --stat 0.25.1..HEAD -- crates/` was empty, so no crate source differed
— but `Cargo.lock` is inside all five packages and it *had* changed (the `pin-project-lite`
unyank, `0.2.17` → `0.2.19`). Publishing from `main` would therefore have shipped packages that
are not the tagged artifact the Release page's anchor identifies. The worktree's anchor was
re-verified equal to the tag's, `7762576c…c5dc58`, before and after packaging.

**The cost of that choice, which is real.** `loeres-cluster-0.25.1`'s packaged `Cargo.lock` pins
`pin-project-lite 0.2.17`, which upstream yanked *after* this tag was cut. Cargo kept it rather
than re-resolving, which is the fidelity that was wanted, so the published lockfile names a
yanked crate. Nothing breaks: a yank blocks new resolution, not download, and a consumer taking
these crates as dependencies resolves against its own lockfile and never reads this one. It is
the only one of the five affected — `loeres`'s packaged lockfile does not contain the crate at
all. The tagged tree would now fail this repository's own `supply-chain` gate for the same
reason, which is post-tag upstream drift, not a defect in the artifact.

**Order and evidence.** Published in the documented order, each verifying against the registry
rather than the path — `loeres-backend-static`'s verify build logged `Downloaded loeres v0.25.1`:

| crate | index checksum (first 16) |
| --- | --- |
| `loeres` | `6e37a3092b46d20d` |
| `loeres-backend-static` | `102ed6c98766e068` |
| `loeres-backend-std` | `21aa56e4593f9a4f` |
| `loeres-device` | `fec90dcca50ed5b4` |
| `loeres-cluster` | `09006acdfc92daf0` |

Pre-checks at the tag before the first upload: `published-metadata` PASS; packaged `src` counts
20 / 9 / 6 / 12 / 25, which differ from the `0.24.1` snapshot by exactly the four public paths
RFC 055 removed; the index confirmed `0.25.1` absent and `0.25.0` present for all five; and a
`cargo publish -p loeres --dry-run` completed its verify build and aborted at upload.
