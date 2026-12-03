# Release 0.25.2 — cut plan

**Author tier.** `architect`. **Date:** 2026-12-03.
**Status.** Planned, not executed, and **blocked on §0** — not on anything of mine.
**Evidence.** Architect reviews 138, 139, 140. RFC 057 Accepted 2026-12-01 with Amendment 1;
its implementation accepted at review 140 on commit `51b5261`.
**Scope record.** `rfcs/handoffs/057-the-release-run-is-the-gates-verdict/implementation-handoff.md`
and that slice's `corrections-handoff.md`.

**Whose file this is: the architect's.** A pre-flight for an irreversible procedure, written
before execution rather than recalled during it. The schedule is mine; the authorization and the
publication are the owner's.

## 0. The one precondition, and why I am not working around it

**Resolved 2026-12-03 — this precondition is now met.** The owner authorized publication. All
five crates are on crates.io at `0.25.1`, published from a worktree at the tag (`671e6ce`) rather
than from `main`, so the published packages are the tagged artifact and not a twelve-commit
descendant of it. `0.25.1`'s reconciliation landed in the same cycle carrying the literal
`; published to crates.io`, so the count **stays five** and none of the three sentences below
became false. The analysis is kept as written: it is the record of why the order was publish →
reconcile → cut and not the reverse.

**`0.25.1`'s post-release reconciliation commit must land first**, exactly as
`rfcs/handoffs/release-0.25.1/cut-plan.md` §6 specifies it. It sets the workspace version to
`0.25.2` and creates the `## [0.25.2] — unreleased` heading that `release-gate`'s **first**
preflight requires; without it there is nothing to cut.

That commit's status literal depends on whether `0.25.1` is published, and **recording it as
distributed-and-unpublished is not available.** Measured, not recalled — three unqualified,
present-tense sentences assert the count **five**:

| where | what it says |
| --- | --- |
| `xtask/src/checks/release_gate/package.rs:597` | *"five releases of this project were distributed and never published"* — **rendered onto every future Release page**, `0.25.2`'s own included |
| `rfcs/done/056-a-release-page-that-states-the-anchor.md:237` | *"five of this project's releases were distributed and never published"* |
| `CHANGELOG.md:531` | *"since five of this project's own releases were distributed and never published"* |

The true count becomes **six** the moment `0.25.1` is recorded as distributed and not published.
Two of the three could be corrected in that same commit. **The third is in a `rfcs/done/` RFC,
which RFC 000 forbids amending** — so that sentence would simply be false, permanently, and the
first page to carry the error would be `0.25.2`'s own.

**So the sequence is: publish `0.25.1` → reconcile once → cut `0.25.2`.** This is the same cost
that made me withdraw the distribute-only recommendation before the `0.25.1` cut; it applies
unchanged to reconciling ahead of publication.

**The cost of that sequence, stated rather than hidden — and now paid.** From 2026-12-01 to
2026-12-03, `CHANGELOG.md`'s `0.25.1` status line read `**Release status:** unreleased` for a
release that had been tagged, signed and distributed on 2026-12-01. That line was wrong for two
days, and `0.25.2` was blocked behind it. The alternative traded one stale line for three false
sentences, one of them unfixable, on a page a stranger reads first. **One stale line was the
cheaper wrong thing**, which is why this plan waited rather than proceeding. It now reads
`released (tagged 2026-12-01, distributed 2026-12-01); published to crates.io` at
`CHANGELOG.md:31`; `CHANGELOG.md:16` is now `0.25.2`'s own `unreleased`, which is correct.

## 1. Position facts to check at execution, not assume (measured 2026-12-03 at `27ab3f7`)

1. `origin/main` == local `HEAD` == `27ab3f7`, tree clean, nothing unpushed. `ci`, `msrv` and
   `no-std` all `completed success` on that commit.
2. Workspace version `0.25.1` with the five internal pins at `0.25.1` (`Cargo.toml:35`, `:44-48`).
   The reconciliation commit moves all six to `0.25.2`; this cut does not.
3. All seven `APEX_DOCS`: `This tree` **0.25.1**, `Last reconciled` **0.25.0**,
   `Implemented scope` **RFCs 001-046, 048-056**, byte-identical.
4. Tags present: `0.25.0`, `0.25.1`. No `0.25.2`, local or remote.
5. **`release page` is registered `active` by GitHub** at `.github/workflows/release-page.yml`
   (`gh workflow list --all`, 2026-12-03). GitHub parsed the file and accepted it, which is the
   nearest thing to a runnability check available without a tag. **No gate asserts this** — it is
   a fact measured once, and it does not touch §4's residual.
6. `.github/workflows/release.yml` declares **one** job; `grep -c` for `github-release`,
   `contents: write` and `gh release` → **0, 0, 0**.

## 2. Scope

**RFCs 001-046, 048-057.** RFC 057 is the only addition since `0.25.1`. RFC 047's Phases II-VI
stay `deferred`, and its Phase II audience question is still the owner's.

## 3. RFC 057 `accepted/` → `done/`

Status line, exactly:

```text
**Status.** Implemented (v0.25.2). Amendment 1 was made while Accepted, under RFC 000's in-place-amendment rule.
```

`check-rfcs` requires a `done/` RFC's Status line to name its amendments; `doc-currency` forbids
that clause while the RFC is Accepted, so the two edits are one edit. **The body is not touched**
— a `done/` RFC is never amended, and RFC 057's own Amendment 1 is part of its record.

`rfcs/README.md`: the 057 row moves to the Done table as `Implemented (v0.25.2)`, keeping the
review-140 acceptance sentence already in its Notes cell and gaining the two handoff links.

## 4. What is different about this cut: it is the first to exercise RFC 057

- **The tag push runs `release.yml` at the tag**, and at `0.25.2` that file is the one-job
  version. So the run conclusion **is** the gate's verdict, which is what RFC 021 §11 clause 6
  reads and what `0.25.1` could not deliver. That is the whole of what this RFC bought.
- **The page comes from a different workflow**, `release page`, triggered by that run's
  completion and executing **the default branch's** copy of itself — so a fix for it would reach
  a re-run at an already-pushed tag (RFC 057 §2.4).
- **Read the downstream run's JOB, not the run.** On a gate that fails, the `workflow_run` event
  still fires and the one job **skips**. I have not verified what GitHub reports as the *run's*
  conclusion when its only job skips, and will not create a throwaway tag to find out, so the
  step reads the job:

  ```sh
  gh run list --workflow 'release page' --limit 5 \
    --json databaseId,event,status,conclusion,createdAt \
    --jq '.[] | [.databaseId,.event,.status,(.conclusion // "none"),.createdAt] | @tsv'
  gh run view <page-run-id> --json jobs --jq '.jobs[] | [.name,.conclusion] | @tsv'
  ```

  Expect `github-release  success`. **Do not filter by `headSha`:** whether a `workflow_run` run
  carries the tag's commit or the default branch's head is unverified here, and a filter on an
  unverified field is a check that can report nothing and look clean.
- **If no `release page` run appears at all**, that is RFC 057 A1.3's inference failing, and it
  is the signal to look for. **Fallback:** post the page by hand from CI's rendered
  `RELEASE_NOTES.md`, exactly as `0.25.1`'s was, and record it in this file during execution.
- **Do not re-point or re-push the tag** under any failure. The tag selects the revision a
  release is cut from.

## 5. The cut, in order

1. **RFC 057 `accepted/` → `done/`** per §3, with its `rfcs/README.md` row moved.
2. **Apex `Implemented scope` → `RFCs 001-046, 048-057`** in all seven `APEX_DOCS`,
   byte-identical. `This tree` and `Last reconciled` are the reconciliation commit's, not this
   step's.
3. **`CHANGELOG.md`:** date the `0.25.2` heading and add its subtitle. Proposed:

   ```text
   ## [0.25.2] — <date> — The release run is the gate's verdict
   ```

   Keep `**Release status:** unreleased` — §6 sets it. **Read the entry as a release page would
   render it**, not only as a CHANGELOG section: `render_release_notes` copies it verbatim, and a
   deictic self-reference that is correct here is wrong there (`release-0.25.1/cut-plan.md` §5.1,
   the defect that only a hand-read caught).
4. **Check, do not edit:** §1's six facts.
5. **Refresh what `supply-chain` reads, then** `cargo xtask check` → **20 gates PASS**, on the
   gate's own exit status, never through a pipe.

   ```sh
   cargo deny fetch all
   cargo deny --version
   ```

   `cargo deny`'s yanked and advisory checks read the crates.io index and the advisory database,
   so a local PASS is only as current as those are. Measured: on 2026-12-03 a local aggregate
   passed at exit 0 on a stale index while `ci` failed commit `3e95fc0` with
   `error[yanked]: detected yanked crate` on `pin-project-lite 0.2.17`. This step runs
   immediately before a tag, and the tagged run's conclusion is now the release predicate
   (RFC 057 S1), so a stale local PASS here buys a red tagged run. Record the tool version this
   step ran under, because §8's finding means nothing else does.
6. `cargo +stable xtask release-gate --intended-tag 0.25.2` → PASS. Whole stream to a file;
   commit first, the gate refuses on a dirty tree. **Read the rendered `RELEASE_NOTES.md`** in
   the evidence bundle before tagging.
7. Commit, push `main`. The `pre-push` hook runs the four document gates and is silent on
   success; read the three runs afterwards rather than inferring them.
8. **Recompute the RFC 028 anchor by hand** at the revision to be tagged, three ways: the archive
   bytes, `gunzip -c <archive> | sha256sum`, and `git archive --format=tar <rev> | sha256sum`.
   The last two must agree, and that value is what the release page states.
9. **Tag `0.25.2`** annotated and signed, confirm it peels to the intended revision, push it.
10. **Wait for the tagged `release.yml` run** with `gh run watch --exit-status` before any
    `distributed` claim (RFC 021 §7). **Then read the `release page` run's job** per §4. Only
    then is the page's existence a fact rather than an expectation.

## 6. The post-release commit for `0.25.2`

Identical in shape to `release-0.25.1/cut-plan.md` §6, with `0.25.1` → `0.25.2`,
`0.25.2` → `0.25.3`, and the `docs/src/specifications.md` row
`| \`0.25.2\` | <date> | 001-046, 048-057 |`. Two carried cautions:

- **All eight lockfiles, each with `--workspace`.** Unscoped, `cargo update` relocks every
  third-party dependency the ranges permit. Verify afterwards that every changed line is a
  version string on this workspace's own five crates; `0.24.2` and `0.25.0` each came out at
  **27 lines**.
- `README.md` is **not** touched.

## 7. Risks

- **Functional — Low.** No crate source and no public API changed since `0.25.1`. A patch.
- **Business — Low.** Nothing a caller compiled against moves.
- **Operational — Medium, and concentrated in one place.** This is RFC 057's first live exercise.
  Its named residual is unproven and unprovable before this tag: that `workflow_run` fires at all
  for a tag-pushed upstream run. The failure mode is benign and observable — no downstream run —
  with a hand-posted fallback already rehearsed at `0.25.1`. What has *improved* is that a page
  failure can no longer redden the gated run, which is the defect this release ships.
- **Security — Low.** `contents: write` lives in a workflow that holds only the notes file and
  never a checkout, reachable only after a successful gate; the gated workflow is `contents: read`
  throughout, now held by a predicate two mutations prove fires (review 140 §1).

## 8. Open after `0.25.2`, carried forward

Everything in `release-0.25.1/cut-plan.md` §8 stands — the reproducibility question, branches and
pull requests, RFC 047's deferred phases, the deictic self-reference class, `T4`-`T7`'s
definitional home, `Carries RFCs` unverified, the `0.25.0` scope file's linear-objective step, the
silent `pre-push` hook, and the tracked `cargo xtask watch-runs` candidate — plus three from this
slice:

- **`REQUIRED_FILES` is held by nothing and omits `.github/workflows/no-std.yml`** (review 139 F3,
  140 §2). Its own test derives its fixture from the constant under test, so removing an entry
  fails nothing. **Mine to schedule, and deliberately not in `0.25.2`:** this cut already carries
  one release-machinery change whose live behaviour is unproven, and a second unrelated gate
  change in the same tag makes a failure harder to attribute. Proposed for `0.25.3`.
- **The local `cargo deny` is neither pinned nor asserted** (found 2026-12-03, while fixing the
  yank above). `supply_chain.rs`'s `tool_gate` (`:161-170`) accepts **any** runnable
  `cargo deny` — it checks presence, not version. Its own failure message says CI installs *"the
  same version by verified hash, not by version number alone"*, so the intent is plainly that
  both sides run `0.20.2`: `.github/actions/install-pinned-tool/action.yml` holds CI to it by
  hash and `docs/src/development.md` tells a developer to install it. Nothing reads what is
  actually installed. **This machine measured `cargo-deny 0.22.2` on 2026-12-03**, so the local
  `supply-chain` result came from a different tool than CI's. **RFC 058 candidate, beside
  `REQUIRED_FILES`** — both are assertions whose message claims more than the predicate holds.
  **Decided and executed 2026-12-03:** the owner accepted aligning this machine, and
  `cargo-deny 0.20.2` is installed (`cargo install cargo-deny --version 0.20.2 --locked`,
  replacing `0.22.2`). Every local `supply-chain` result from that point, step 5's included, comes
  from the version CI pins. **The gate itself is unchanged and still accepts any version**, so
  this stays an RFC 058 item: the machine was fixed, the assertion was not, and the next machine
  starts where this one did.
- **A hardcoded count has made publication compulsory** (found 2026-12-03, answering the owner's
  question about patch versus minor). RFC 021 §7 makes publication a **separately authorized
  optional** action, but `xtask/src/checks/release_gate/package.rs:597` renders *"five releases of
  this project were distributed and never published"* onto **every future release page**. So any
  release recorded `not published to crates.io` falsifies the page it just produced. An optional
  action that cannot be declined without making your own output false is not optional.
  `0.25.1`'s live page already carries the sentence at line 118, which is why §0's sequence is
  publish-then-reconcile rather than the reverse. The two other copies —
  `rfcs/done/056-a-release-page-that-states-the-anchor.md:237` and the `0.24.1` `CHANGELOG.md`
  entry — are **historical records and may honourably age**; `package.rs` is the one that must
  stop asserting a count, because it speaks in the present tense about releases that do not exist
  yet. **RFC 058 candidate.**
- **`0.25.2` changes nothing inside the published crates.** RFC 057 touches `.github/` and
  `xtask/` only, neither of which ships in the five packages, so `0.25.2`'s packaged bytes differ
  from `0.25.1`'s in version strings alone. Tagging is still justified — RFC 057's fix can only be
  exercised by a tagged run, and the RFC reaches `Implemented (v0.25.2)` only by shipping — but
  **whether to publish it is a real question**, and the item above is what currently prevents it
  from being asked freely.
- **No gate parses a workflow file.** §1 fact 5 was measured by hand. A syntax error in
  `release-page.yml` would still mean no page, silently, and RFC 057 §6 names runnability as a
  class no gate can close — but *parses* is narrower than *runs*, and may be closable.
- **The one-job anchor's trailing-comment residual** (review 139 §4): a decoy job key written
  `  decoy: # x` does not end in `:` and would slip past the assertion. Contrived, recorded.

## 9. Executed 2026-12-03 — what the first live exercise of RFC 057 measured

**The cut.** Commit `6e1f57a`, tag `0.25.2` annotated and PGP-signed, peeling to that commit.
Three runs green on the cut commit before the tag was pushed. `cargo xtask check` exit 0 with 20
gates plus the aggregate, under **`cargo-deny 0.20.2`** after `cargo deny fetch all` — recorded
here because §8's finding means nothing else records it. `release-gate --intended-tag 0.25.2`
PASS, evidence at `.git-exclude/release-evidence/6e1f57af…-v0.25.2`.

**§4's first claim holds.** Tagged run `47005586791`: `completed success`, exit status 0, with
**one** job, `release-gate success`. At `0.25.1` the run said `failure` while its gate job said
`success`; at `0.25.2` the run conclusion **is** the gate's verdict, which is what RFC 021 §11
clause 6 reads. That is the whole of what this RFC bought, and it is now observed rather than
argued.

**RFC 057 Amendment 1's residual is resolved, and it resolved in the direction hoped for.** The
downstream run exists: `47006132440`, event `workflow_run`, `completed success`, job
**`github-release success`**. `workflow_run` *does* fire for a tag-pushed upstream run. The
fallback rehearsed at `0.25.1` was not needed and was not used.

**A new measurement, which keeps §4's warning alive rather than retiring it.** The downstream run
reports `head_branch=main` — the **default branch**, not the tag — and `head_sha=6e1f57a`. At
this cut `head_sha` equalled the tag's commit *only because the tag points at `main`'s head*, so
it did not discriminate. **The warning against filtering a `release page` run by `headSha`
therefore stands unweakened** for any future cut where `main` has moved past the tag; this cut
could not have exposed such a filter as broken.

**RFC 028's claim verified across environments, which no cut had done before.** The live page and
the local evidence bundle differ in exactly three lines, and the difference is the design:

| | CI | this machine |
| --- | --- | --- |
| uncompressed-tar anchor | `a42176ce…0137987` | `a42176ce…0137987` |
| compressed archive | `02c0d9cb…fab53779d` | `cba3de2e…5148b7a6d` |
| `gzip` | 1.14 | 1.15 |
| `sha256sum` | uutils coreutils 0.10.0 | GNU coreutils 9.12 |

The anchor reproduced between a GNU-coreutils machine and a **uutils**-coreutils runner with a
different `gzip`; the compressed hash did not, exactly as the page itself warns. Confirmed by hand
three ways, the last being the command the page gives a reader: `git archive --format=tar 0.25.2 |
sha256sum`.

**Publication.** All five crates published at `0.25.2` from `HEAD`, which **was** the tagged
commit, so `release-0.25.1/cut-plan.md` §9's worktree was unnecessary here — that question only
arises when publication is deferred. `loeres-cluster-0.25.2`'s packaged `Cargo.lock` pins
`pin-project-lite 0.2.19`, so the yanked pin `0.25.1` shipped is **not** carried forward.
Index checksums: `d11bbfd518f722e7`, `a11b4353911327f0`, `3599fadfd87703bb`, `e6223d48737881ab`,
`5183e666a4636bf4`, in the documented order.

**The hardcoded count held.** `package.rs:597`'s *"five releases … distributed and never
published"* is rendered on `0.25.2`'s page and is **still true**, because `0.25.1` was published
first. §0's ordering was the reason; it is not a reason that expires, and the finding below
stands.
