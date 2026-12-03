# RFC 057 - The Release Run Is The Gate's Verdict

**Status.** Implemented (v0.25.2). Amendment 1 was made while Accepted, under RFC 000's in-place-amendment rule.

**Author tier.** `architect`.

**Governing scoping.** RFC 047 property **B** — *no claim without a gate* — and property **D**,
*this project's own documents must not confuse their reader*. Occasioned by the `0.25.1`
distribution on 2026-12-01, whose tagged run `46644975124` finished **failure** with its
`release-gate` job **success**. Architect review 138 is the measurement. The owner ratified §3 and
authorized this direction on 2026-12-01.

**Target release: `0.25.2`.** It changes no public surface and forces no position: a patch.

## 0.1 Amendment 1 (2026-12-01)

Made while Accepted, under RFC 000's in-place-amendment rule, before any implementation handoff.
**This amendment must be named in the Status line when the file moves to `rfcs/done/`.**

§4.3 named three mechanics as assumed and unmeasured. They are measured here. Two hold, one
**changes the design for the better**, and one residual is recorded rather than closed.

### A1.1 Cross-run artifact download — holds, and verifies more than S1 asked for

Read from the manifest of the exact pinned revision this repository uses,
`actions/download-artifact@9000827ccba6bdab643e8b6fd33ac0654aef8333` (v8.0.2, `using: node24`):

- `github-token` — *"required when downloading artifacts from a different repository **or from a
  different workflow run**"*;
- `run-id` — *"the id of the workflow run where the desired download artifact was uploaded from.
  If `github-token` is specified, this is the run that artifacts will be downloaded from"*;
- `digest-mismatch` — defaults to **`error`**, so the download **verifies the artifact's digest**
  and fails closed on a mismatch. S1 did not ask for this and gets it: the page is rendered from a
  bundle whose bytes are checked against what the gate uploaded.

Also demonstrated empirically, not only read: `0.25.1`'s bundle was downloaded from run
`46644975124` by a different process than the one that uploaded it, and all four files arrived
intact — including those uploaded under the hidden `.git-exclude/` path with
`include-hidden-files: true`. **Hidden-ness is an upload-side concern only.**

The downstream workflow needs `actions: read` to reach another run's artifact. That is a
**permission S1 did not name** and §4.1 now requires alongside `contents: write`.

### A1.2 The tag name — holds, and the guard it implies is tighter than S1's

Measured on this repository's own three most recent tagged release runs:

```text
run 46644975124  event=push  head_branch=0.25.1  conclusion=failure
run 45389343021  event=push  head_branch=0.25.0  conclusion=success
run 41185317460  event=push  head_branch=0.24.2  conclusion=success
```

`head_branch` carries **the tag name**, which is the documented semantic — it holds the triggering
run's `ref_name`, a branch name for a branch and a tag name for a tag.

**But the `workflow_run` payload carries no `ref` or `ref_type`,** so nothing in it distinguishes a
tag from a branch. S1's guard was going to be the existing `if: startsWith(github.ref,
'refs/tags/')`, and that cannot survive the move, because `GITHUB_REF` in a `workflow_run` context
is **the default branch** (documented), not the triggering ref.

**The refinement.** `.github/workflows/release.yml` triggers on `push` only for
`tags: ["[0-9]+.[0-9]+.[0-9]+"]`, plus `workflow_dispatch`. So a `workflow_run` from it can arise
in exactly two ways, and they are separable without an API lookup:

```yaml
if: >-
  github.event.workflow_run.event == 'push' &&
  github.event.workflow_run.conclusion == 'success'
```

`event == 'push'` **is** the tag test, because that workflow's only push trigger is a tag glob —
and it excludes a dispatched run, which RFC 056 already required must not create a Release. This
is tighter than a string test on a ref and needs no tags-API call. **Do not use `workflow_run`'s
`branches:` filter** for this: it filters the *triggering* workflow's branches, and tags are not
branches.

**One consequence to state rather than discover.** With the page outside the gated workflow, *no
Release can exist for a revision whose gate failed* no longer rests on `needs:`; it rests on the
`conclusion == 'success'` condition above. That is a weaker mechanism than a job dependency — a
condition can be edited to nothing, where a removed `needs:` is conspicuous — so the workflow
assertion in S2 must cover **that condition's presence**, not only `GH_REPO`.

### A1.3 Residual: that `workflow_run` fires at all for a tag-pushed upstream run

**Documented and confirmed:** `workflow_run` only triggers when the downstream workflow file
exists **on the default branch**. That is the property §4.1 point 3 wants, and it is the fix for
§2.4.

**Not documented, and therefore not closed:** no source states that an upstream run triggered by a
*tag* push produces the event. The semantics in A1.2 presuppose it, and no mechanism is apparent by
which GitHub would treat a tag-triggered run differently, but that is an inference.

**Why this is acceptable without a probe.** The cheap probe is a throwaway tag, and this
repository's release tag glob would match it and run the full twenty-gate suite, leaving a junk tag
on the authoritative remote — a cost out of proportion to the question. The failure mode is benign
and now observable: **no downstream run appears at all**, which is exactly the signal this release
cycle taught us to look for, and `docs/src/development.md` already records the rule to read the run
after pushing. If it fails at `0.25.2`'s tag, the fallback in §4.3 applies and the page is posted
by hand once, as `0.25.1`'s was.

**A second, unrelated caveat found while measuring, recorded because it is cheap to record:**
pushing **more than three tags at once** (`git push --tags`) creates no event for them, so the gate
itself would never run. This project pushes exactly one tag per release, and the convention is
already that a tag is pushed deliberately.

## 1. Summary

RFC 056 added a second job to `.github/workflows/release.yml` to post a GitHub Release. RFC 021 §7
states that **GitHub release creation is not part of `D_release`**, the distribution bundle — and
RFC 021 §11 clause 6 binds the effective release state to *"the exact triggered workflow run
reach[ing] successful terminal conclusion."* Putting an excluded action inside the gated workflow
therefore made an action the release predicate excludes able to **falsify the run conclusion that
predicate reads**. Before `0.25.1` the two could not disagree, because the workflow had one job.

This RFC moves the Release page out of the gated workflow so that **`release.yml`'s run conclusion
is the gate's verdict and nothing else**, fixes the precondition that made the page step fail,
adds the assertion that would have caught it, and records which of the repository's two
definitions of *distributed* governs.

## 2. The defect, measured

### 2.1 Two definitions, divergent for the first time

| text | predicate | verdict on `0.25.1` |
| --- | --- | --- |
| RFC 021 §7 `D_release` clause 4; the apex `Publication status` block in all seven `APEX_DOCS`; `CHANGELOG.md`'s *"Two words, two facts"* | the **`release-gate` job** succeeds | distributed |
| RFC 021 §11 clause 6, with §9 and §14's failure table | the **triggered run** reaches successful terminal conclusion | `P` false; incident review |

Both are in a `done/` RFC, which RFC 000 forbids amending in place.

Measured: at tag `0.25.0`, `release-gate` is the **only** job in `release.yml`, so run conclusion
*was* job conclusion. The `0.24.2` and `0.25.0` tagged runs are both `completed success` as runs
and as jobs. **The contradiction is older than `0.25.1`; what `0.25.1` added was the first
revision at which it is decidable.**

Also measured: **no code in this repository reads a workflow run's state.** Searching all of
`xtask/src/` for `conclusion`, `workflow_run`, `run_id` and `actions/runs` returns one unrelated
comment. So neither definition has ever been enforced by a gate, in either direction.

### 2.2 What a reader sees, which is why this is property D and not bookkeeping

The repository's Actions tab shows a **failed release run for a sound release**. Nothing on that
page distinguishes *"the gate rejected this revision"* from *"the gate passed and a Release page
could not be posted."* Those are opposite facts rendered identically, on the page a stranger
checks first.

### 2.3 Why the page step could not have worked, and why no assertion said so

`gh` resolves its target repository from git remotes. The `github-release` job deliberately does
not check the repository out — it needs only the downloaded evidence — so every `gh release` call
failed with `failed to run git: fatal: not a git repository`. `gh release view` failed inside the
`if` condition, where `bash -e` does not abort, so the `else` branch ran `gh release create` and
exited 1.

Architect reviews 136 and 137 and the job's tests all read the workflow's **text**: `needs:`, the
tag guard, the job-scoped `contents: write`, SHA pinning, and — after review 137 F1 — that those
assertions are anchored to the right job, proven with a decoy. **Every one of those passes on a
job that cannot run.** Runnability is not a property of a workflow's text, and this repository
asserts no part of it.

### 2.4 The second-order defect: a fix cannot reach a tag already pushed

A `push`-triggered run uses the workflow file **at the pushed ref**. Re-running the failed job of
run `46644975124`, or dispatching `release` at ref `0.25.1`, both execute the file as it exists at
that tag — the broken one. So `0.25.1`'s page could never be posted by CI, at any later date, and
`0.25.1`'s page was created by hand from CI's own rendered notes instead (review 138 §4). **Any
design that leaves the page's workflow file pinned to the tag inherits this.**

## 3. What governs *distributed* (ratified 2026-12-01)

**The job-based definition governs.** The argument, recorded so it can be re-examined rather than
recalled:

- RFC 021 is a **release-specific** RFC. It names `0.20.2` **28 times**; §7 defines *Intended tag
  (`T`)* as *"Canonical unprefixed tag `0.20.2`"* and the finalization revision as the tree
  *"intended for the eventual `0.20.2` source artifact"*. Its **§3 Scope** excludes *"generalizing
  conditional lifecycle state beyond release finalization."* §11 is the execution sequence for
  that one corrective release, written when `release.yml` had one job.
- The **generalized** definition is the apex `Publication status` block's — machine-held,
  byte-identical across seven documents, cross-checked by `check_apex_currency` — and it cites
  **§7**, the job clause.
- No gate reads a run's conclusion (§2.1), so nothing in the tree has ever depended on the other
  reading.

**`0.25.1` therefore stands as distributed**, and this RFC does not reopen it. What this RFC
changes is that after S1 the question cannot arise again: the gated run's conclusion *is* the
gate's.

## 4. Design

### 4.1 S1 — the page leaves the gated workflow

`.github/workflows/release.yml` keeps **one job**, `release-gate`, at `contents: read`, so its run
conclusion is the gate's verdict, which is what RFC 021 §11 assumes and what the apex definition
describes. A new workflow owns the page, triggered by the gated workflow's **completion** rather
than by the tag, so that:

1. the page cannot colour the gated run;
2. the page runs only after a successful gate, enforced by a condition on the triggering run's
   conclusion rather than by `needs:`;
3. **the workflow file used is the default branch's**, not the tag's — which is what repairs
   §2.4: a later fix applies to a re-run for an already-pushed tag.

Point 3 is the reason this is a `workflow_run` trigger and not a second `push: tags:` workflow. A
tag-triggered workflow would start in parallel with the gate and would again be pinned to the
tag's copy of itself.

### 4.2 S2 — the precondition, and the assertion that holds it

`GH_REPO: ${{ github.repository }}` in the step's `env`, beside `GH_TOKEN`. **No checkout**: the
`contents: write` job keeps holding only the notes file, never the source tree.

The assertion added to `release_gate.rs`'s workflow test: the job that calls `gh release` either
checks the repository out **or** sets `GH_REPO`. It is a text assertion and it does not close the
class (§2.3) — it closes the one instance, and names the class where a reader will find it.

### 4.3 What must be measured before design freeze

This section is the reason the RFC is `Proposed` and not `Accepted`. Three mechanics are **assumed
and not yet measured**, and each would change S1 if it fails:

1. **That `actions/download-artifact` can read the gate run's artifact from a different run**, with
   the triggering run's id and a token, and that `include-hidden-files` uploads remain readable
   that way — the evidence bundle lives under a hidden directory.
2. **That the tag name is recoverable in a `workflow_run` context.** GitHub reports a tag push's
   ref in `workflow_run.head_branch`, which is a documented quirk rather than an obvious field,
   and `--verify-tag` needs the exact tag.
3. **That `workflow_run` fires for a run triggered by a tag push at all**, and that its own
   `GITHUB_REF` being the default branch does not defeat the idempotent *edit-else-create* logic.

If (2) or (3) does not hold, the fallback is a tag-triggered workflow that polls the gate run —
which reintroduces §2.4 and must then be stated as a known cost, not discovered later.

## 5. What must not be swept in

- **`continue-on-error` on the page step.** It would buy a green run by making a failure silent.
  The other finding of this release cycle is a hook that is silent on success; silence is what is
  being removed, not added.
- **Re-pointing or re-pushing tag `0.25.1`.** The tag selects the revision a release is cut from;
  moving it changes the anchor and the release's identity.
- **Re-rendering `RELEASE_NOTES.md` outside the gate.** RFC 056 S1's whole point is that the notes
  are the gate's output. `0.25.1`'s page carries CI's rendered file unmodified.
- **Attaching assets.** *No channel without verifiable artifact identity* is unchanged.

## 6. Non-goals

- Asserting workflow **runnability** in general (§2.3). No mechanism available to a gate can do it;
  the class is named, not closed.
- Amending RFC 021. It is `done/`. §3 records which of its sentences governs; it does not rewrite
  either.
- Reopening `0.25.1`'s status, or the publication decision, which is the owner's and separate.
- The reproducibility question (`rust-toolchain.toml`'s moving `channel = "stable"`), still open
  and untouched here.

## 7. Risks

- **Functional — Low.** No crate source, no public API, no gate's verdict changes. `release.yml`
  loses a job and gains nothing.
- **Business — Low.** The page's content and guarantees are unchanged; only who posts it moves.
- **Operational — Medium until §4.3 is measured, then Low.** The failure mode of a wrong answer in
  §4.3 is a page that is not posted, on a release whose gate passed — recoverable by hand, as
  `0.25.1` was, and no longer able to redden the gated run.
- **Security — Low, and slightly improved.** `contents: write` moves into a workflow that holds
  only the notes file and is reachable only after a successful gate, and the gated workflow returns
  to `contents: read` throughout.

## 8. What I could be wrong about

- **§3 may be the wrong reading.** If RFC 021 §11 is meant to govern every release, then `0.25.1`
  is an incident and not a release, and S1 is still correct but insufficient — the record for
  `0.25.1` would need to say `withdrawn candidate`, a status `CHANGELOG_STATUS_VALUES` already
  permits and `0.20.1` already used.
- **A `workflow_run` trigger may be the wrong primitive** if §4.3's mechanics fail, and the
  fallback is worse in a way this RFC prices but has not experienced.
- **The assertion in S2 may create false confidence.** It proves one precondition is declared, and
  a reader may take it as proving the job runs. §2.3's sentence exists to prevent that, and prose
  is a weak instrument against it.
