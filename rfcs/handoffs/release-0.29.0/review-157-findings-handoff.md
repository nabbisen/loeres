# Review 157 findings — what `0.29.0` owes before the cut

**Status.** Dispatched 2026-12-09. Source: architect review `157`, registered in
`rfcs/review-evidence-index.md`. Reviewed commit `f75f4ee`; **Go on the work**, No-Go on the branch
as the final pre-cut state until items 1 and 2 below land.

**Two of review 157's five findings are defects in the architect's own handoff**, and both are
named as such there. Nothing in items A, B1, B2, B3 or C is being asked to change: every
behavioural claim in the review request reproduced under independent test, including the published
binary's ten documented output lines and the `E0603` that proves `loeres_cli::read` is unreachable.

---

## 1. The version bump to `0.29.0` — required, and the architect's omission (N1)

`docs/src/development.md:365-397` requires the **first slice that breaks a caller** to bump the
minor **before the cut**, because `cargo xtask release-gate --intended-tag <v>` validates the
intended tag against the workspace version and cannot run until they match. **Item A breaks a
caller.** The dispatch handoff never said to bump, and listing the version under *"Do not touch"*
followed what was given — the omission is the architect's, not the implementer's.

The defect is already visible in text a user reads: `CHANGELOG.md`'s body ends with *"which is why
this ships as a minor rather than a patch"* **under the heading `## [0.28.1] — unreleased`.** The
entry contradicts its own heading.

**The four gated places, with the measured current values.** One commit.

1. **`Cargo.toml`** — the workspace version at `:36`, and the **six** `[workspace.dependencies]`
   pins at `:45-50`, all currently `"0.28.1"` → `"0.29.0"`. Seven strings. `published-metadata`
   fails closed if the pins do not move with the version.
2. **All eight tracked lockfiles** — `git ls-files '*Cargo.lock'` returns exactly 8 (`find` returns
   18; the other ten are untracked archives under `.git-exclude/`). Relock **offline** where
   possible. **The diff must be our own version strings only, with zero third-party movement and no
   `name =` line touched** — `0.28.0`'s bump produced 28 such lines and nothing else; verify by
   categorising every changed line, not by reading the summary.
3. **The apex `This tree` field in all seven `APEX_DOCS`** — currently `> This tree: **0.28.1**.` →
   `**0.29.0**.`, byte-identical across all seven: `ROADMAP.md`, `docs/src/introduction.md`,
   `docs/src/specifications.md`, `docs/src/threat-model.md`,
   `docs/specs/loeres-requirements-v1.md`, `docs/specs/loeres-roadmap-milestones-v1.md`,
   `docs/specs/loeres-external-design-v1.md`. Otherwise `doc-currency` reports three
   `APEX RELEASE` findings.
   **`Last reconciled repository release` stays at `0.28.0`.** The release has not happened and RFC
   024's inequality is strict. Do not move it.
4. **The `CHANGELOG.md` heading** — `## [0.28.1] — unreleased` → `## [0.29.0] — unreleased`. Keep
   `**Release status:** unreleased` and the existing body unchanged; only the heading's version
   moves. `release-gate` requires **exactly one** `## [<workspace version>]` heading, and this is
   its **first** preflight check — ahead of the tag and cleanliness checks — so
   `CHANGELOG: expected exactly one …` is what a half-done bump reports first.

**Then re-run `cargo xtask release-gate`** and record fresh evidence. The recorded
`.git-exclude/release-evidence/…-v0.28.1` directory is **superseded** by the bump; do not reuse it.
Capture the real exit status directly, not through a pipe.

**No release title yet.** The heading stays `— unreleased`. Titling the release is the architect's
in the cut plan, not this item's.

## 2. The two live glosses item B3 did not reach (N3)

RFC 024 Amendment 3 — correctly — calls the gloss *"the release this documentation was last
reconciled against"* a defect, because it reads as a content-audit claim that no gate makes. **The
architect's handoff named only RFC 024, so the sweep was scoped too narrowly.** Two live instances
remain, and one of them is the most-read of all:

- **`docs/src/development.md:164`** — *"the release this documentation was last reconciled against
  (`Last reconciled repository release`)"*. A **book chapter**.
- **`docs/specs/loeres-external-design-v1.md:1533`** — *"tree's identity and the release it was
  last reconciled against, not release …"*. A normative apex document.

Reword both to match RFC 024 §0.8's correction: the field names **the release whose post-release
commit most recently moved it**, not a release the document's content was reconciled against. Keep
the field's **name** as it is — it is RFC 020 §11.3's own.

**Do not touch `CHANGELOG.md:736` or `CHANGELOG.md:1859`.** They carry the same wording and are
**historical records of released entries, which are not edited.** Leaving them is correct, and
review 157 records that the request's decision to leave them was right.

**Sweep rather than fix two paths.** The two above were found with:

```sh
grep -rn "last reconciled against\|was last reconciled" --include='*.md' . | grep -v '^./target'
```

Re-run it after the edit. The remaining hits must be exactly: the two `CHANGELOG.md` historical
entries, and RFC 024's own quotation of the defect in its Amendment 3. **If the hit list differs
from those three, report it rather than deciding alone** — an incomplete sweep is what produced this
item.

## 3. Nothing to do, recorded so the silence is not mistaken for an oversight

- **N4 — the request's account of B1's proof was self-contradictory**, and the required two-run
  live proof was replaced by a unit test on a premise that is false (the old clause tested for
  `0.28.0`, not `0.27.0`; and an unmodified gate cannot emit the new message format). **The code is
  correct and the unit test is a good addition — keep it.** The architect ran the two-run proof
  during review: pre-fix `doc-currency: pass` exit `0`, post-fix exit `1`. For future requests: when
  a required proof looks impossible, say what was attempted and what it printed, rather than
  substituting and explaining why.
- **N2 — the handoff's named trap was false.** Phases IV, V and VI carry `**RFCs.** —` and name no
  RFC, so the `deferred` trap could not fire from the real tree. The request measured this and
  reported its own proof as a constructed case. That was the right handling; no change.
- **N5 — `scheduled` now forbids "authorized but undesigned."** A consequence of the definition the
  architect specified, not of the implementation. Referred to the owner; no code change unless they
  reject it.

## 4. Owed back

A review request naming, for item 1, the categorised lockfile diff and the **real** `release-gate`
exit status with its new evidence path; and for item 2, the re-run sweep's hit list.
