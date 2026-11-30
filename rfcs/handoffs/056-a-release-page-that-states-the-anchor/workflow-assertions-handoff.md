# RFC 056 — F1: assert the three properties that make the second job safe

**Author tier.** `architect`. **Date:** 2026-11-30.
**Governing text.** `rfcs/accepted/056-a-release-page-that-states-the-anchor.md` §3.2 —
**unchanged, no amendment.** S4 said no assertion is made about *the Release object*; it did not
say the workflow's structure goes unchecked, and the existing test's precedent is that structure is
checked. Finding is architect review 136 F1.
**Base.** `62c812af0ea202d5f150663889ad7c4681567832` — S1-S4, accepted, not reopened.
**Release.** `0.25.1`. **No version bump.** `cargo xtask release-gate --intended-tag 0.25.1`.

One item, in the test that already reads `release.yml`. **Three assertions, no new test file.**

## 1. The gap

`xtask/src/checks/release_gate.rs`'s workflow test reads `.github/workflows/release.yml` as a
string and asserts that every external action is SHA-pinned, that there are exactly five, and that
the gate step precedes the upload step. **It asserts nothing about the three properties RFC 056
§3.2 argued the second job into existence for:**

| property | what its loss would mean |
| --- | --- |
| `permissions: contents: write` on **`github-release`**, with the workflow level left at `contents: read` | moving that key up two lines gives the twenty-gate job write access — the exact outcome §3.2 split the jobs to prevent |
| `needs: release-gate` on `github-release` | without it the job is independent, and a Release can be created for a revision whose gate **failed** |
| `if: startsWith(github.ref, 'refs/tags/')` | without it a `workflow_dispatch` run creates a Release, which S2 forbids |

All three are a string search away in a test that already does string searches on that file, and
all three are what a later tidy-up removes without noticing. **Nothing in the repository would
object.**

## 2. The correction

In the same test, after the pinning and ordering assertions:

1. the workflow-level `permissions:` block still grants `contents: read`;
2. the `github-release` job declares `needs: release-gate`;
3. the `github-release` job declares both `permissions: contents: write` **and** an `if:` guarding
   on `refs/tags/`.

**Assert on the parsed structure if that is clean to do, and on the text if not** — the file is
read as a string today, so a substring assertion is consistent with what is there, and a
`release.yml` whose YAML you parse by hand in a test is worse than three careful substring checks.
**Say which you chose and why** in your request; I am not fixing the mechanism, only the coverage.

**Each assertion carries its own failure message naming the property and why it matters**, not
`assert!(source.contains(...))` alone. The next reader of a failing assertion needs to know that
the gate-job permission boundary is the thing being protected, not that a string moved.

**Do not** restructure the existing test, rename it, or split it. **Do not** add assertions about
the Release object, the notes' content, or `gh`'s behaviour — S4 deliberately makes none, and
review 136 §3.1 accepts the platform-semantics reasoning for the ordering rather than asking for a
live run.

## 3. Verification

1. `cargo test -p xtask --all-features` → **351 + 0 new test functions**, since these are
   assertions inside an existing test rather than new tests. Say the count and that it did not
   move, so a reader knows no test was added.
2. **Prove each of the three fails when it should.** For each property in turn: make the minimal
   edit to `release.yml` that removes it (move the permission to workflow level; delete `needs:`;
   delete the `if:`), run the test, **quote the failure message**, revert. Then confirm
   `git diff .github/workflows/release.yml` is empty — not only `git status`.
3. `cargo xtask check` → **PASS, 20 gates**, or cite it from `release-gate`'s `architecture` label
   per the CPU-budget convention. **One run, at the end, capped**, and say what you capped at.
4. `cargo xtask release-gate --intended-tag 0.25.1` → PASS once, at the end.
5. The review request at
   `.git-exclude/review-request/RFC-056-workflow-assertions/REVIEW_REQUEST.md`.

**Not yours:** the Node 20 pin update on `actions/checkout` and `actions/upload-artifact` (its own
slice, its own SHA re-verification); moving RFC 056 to `rfcs/done/`; its Status line; the apex
`Implemented scope` field; the release table; any tag; any push; publication; and the first real
Release.
