# Implementation handoff — `main` is red: the new gate reads tags a CI checkout does not have

**From:** architect. **Date:** 2026-12-21. **Status:** urgent — `main` is failing its own gate.
**Caused by:** `c72ca29` (S3), approved by architect reviews 198 and 199. **Both missed it.**
**Not a release.** No tag, no publication, no version bump.

## 0. What happened, measured

`18f52e4` is on the remote. Three workflows passed — `msrv`, `no-std`, `published-identity`. **`ci`
failed**, in the `gates` job, at `cargo xtask check`:

- `[doc-currency] FAIL`, with **64** findings, every one of the form
  `` CHANGELOG VERSION LINKS: `[0.1.0]:` links `0.1.0`, which is not a tag in this repository ``.
- Run `50700319249`. `check-test` and `lint` passed; only `gates` failed.

**The findings name the wrong cause.** All 64 versions *are* tags — locally `git tag | wc -l` is
**65**. What is true on the runner is that **the checkout has no tags at all**.

`.github/workflows/ci.yml:35` checks out with no `with:` block, so `actions/checkout` fetches a
single commit and no tags. `local_git_tags()` (`xtask/src/checks/doc_currency.rs:3111-3113`) calls
`git tag`, which **succeeds and returns nothing**, and clause 4 then condemns every link.

**The precedent for the fix is already in this repository.**
`.github/workflows/release.yml:22-24` sets `fetch-depth: 0` **because its gate needs git history**.
The `gates` job does not, and S3's clause is the first gate inside `cargo xtask check` to read git
at all — `grep -rn 'git_output' xtask/src/` outside `release_gate` returns exactly one line, the
one above. **The blast radius is this clause and nothing else.**

**Nothing is wrong with the changelog.** All 64 links were fetched over HTTP during review 198:
zero non-200. The links are correct; the gate cannot see the tags that prove it.

## 1. R1 — the `gates` job must check out with tags

`.github/workflows/ci.yml`, the `gates` job's `actions/checkout` step: add

```yaml
        with:
          fetch-depth: 0
```

matching `release.yml:22-24` exactly, including the comment convention — say *why*, naming the gate
that needs it, so the next person editing this workflow does not drop it again.

**Do not change the other two jobs.** `check-test` and `lint` read no git state, and widening their
checkout buys nothing.

## 2. R2 — the gate must name the real cause, not 64 wrong ones

An empty-but-successful `git tag` means **this checkout has no tags**, not that 64 versions were
never tagged. `check_changelog_version_links` handles `Err` from `local_git_tags()` — git missing
entirely — and does not handle success-with-nothing.

**Required behaviour:** when the tag set is empty, emit **one** finding that names the environment
and the remedy — that `cargo xtask check` needs a checkout with tags, `fetch-depth: 0` for
`actions/checkout` — and **do not run clauses that depend on the tag set**.

**It must fail, not skip.** A gate that quietly stops asserting where it runs is the documentation
analogue of `#[allow(dead_code)]`: it suppresses the warning and leaves the hole. Failing with the
right sentence is actionable; the 64 findings were not, and a skip would have let this land
silently instead of loudly.

**Design is yours**, with one constraint: the empty-set decision must sit somewhere a unit test can
reach it, not only inside the `match` in `check_changelog_version_links`.

## 3. R3 — the requirement must be written where a maintainer reads it

`grep -n 'fetch-depth\|full checkout\|shallow' docs/src/development.md` returns **nothing**.
`cargo xtask check` now has an environment requirement and no document states it. Add it where
`development.md` describes running the gates: **the aggregate needs a checkout with tags, and a
shallow or tagless clone will fail `doc-currency` with the message R2 adds.**

## 4. Proof required

1. **R2 locally, before R1 is pushed.** Clone this repository into the scratchpad without tags —
   `git clone --no-tags --depth 1 file://$PWD <dir>` — and run `cargo xtask doc-currency` there
   with its real exit status captured directly. **Expected: non-zero, with one finding naming the
   checkout, not 64 naming versions.** Record both the count and the text.
2. **The two parts are independent.** In the full local tree (65 tags), `cargo xtask doc-currency`
   must still be real exit **0** — R2 must not weaken the clause where tags exist. Show it.
3. **A unit test for the empty tag set**, asserting one finding and that the per-version clauses
   did not run.
4. **R1 can only be proven on the runner.** After pushing, `gates` must be `success` for the new
   commit — read it from `gh run view`, by job name, not from the workflow's overall colour.
5. The full battery at the final tree: `cargo xtask check` real exit, summary-line count,
   near-miss count, `DEFERRAL` count; `cargo test --workspace --all-features`; `fmt`; `clippy`;
   `D12`; property F; `git tag | wc -l` and `git tag --points-at HEAD`.

## 5. What must not change

- **No link definition, no heading, no status line in `CHANGELOG.md`.** The data is correct; this
  repair is about the checkout and the message.
- **No tag and no publication.** This is not a release and carries no version number.
- The other twenty gates, and `release.yml` — which is already correct.

## 6. Why review missed it

Recorded because the lesson is worth more than the fix. The gate was mutation-proofed four separate
ways, twice by the implementer and twice by the architect, **every time on a machine with 65 tags**.
No proof asked what `git tag` returns somewhere else. A gate that reads the environment has to be
proven in the environment that runs it, and the one that runs this gate on every push is a runner,
not this desk.
