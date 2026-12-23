# Implementation handoff — `0.33.0` slices S0 and S1

**Architect, 2026-12-23.** **Plan:** `release-plan-proposal.md` beside this file, authorized by the
owner. **No RFC:** neither slice needs one. **Nothing under `crates/` changes.**

**Read first:** that plan's §1 to §4; `docs/src/development.md` §*"The local machine is part of the
budget"*; `docs/src/documentation-convention.md` §4.

## 1. S0 — tooling

### 1.1 `watch-runs` reports a false FAIL and reads no result

**Measured on `ae1dec9`:** `ci`, `msrv` and `no-std` succeeded. `watch-runs` printed
`FAIL: … never registered within 120s: published-identity` and printed no conclusion for any run.

Two causes, both in `xtask/src/checks/watch_runs.rs`:

- `expected_push_workflow_names` reads `on.push.branches` and not `on.push.paths`.
  `published-identity.yml` runs only when a push changes `CHANGELOG.md`.
- `watch` returns at the registration deadline, before the completion loop.

This is why `ci` stayed red on `main` without the tool showing it. RFC 059 S5 says to derive the
expected set from the workflow files; the derivation reads half of the trigger.

**Required behaviour:**

1. **Each run that registered has its conclusion printed**, whatever else is wrong. A missing
   required workflow fails the verdict after the completion wait, not instead of it.
2. **A path-filtered workflow is required when the watched commit itself changes a listed path**
   (compare against its first parent). That commit is in the pushed range, so GitHub matched it.
3. **Otherwise it is not required.** If a run for it registered all the same, it is watched and must
   succeed: an earlier commit of the same push may have matched.
4. **Say which of 2 or 3 applied**, and why.
5. **Fail closed** on a filter this tool does not read: `paths-ignore`, or a glob in `paths`. Also
   fail closed if the commit's changed files cannot be listed.

**State in the module comment what is not detected:** a multi-commit push in which an earlier commit
matched the filter and GitHub created no run.

In the same change, `docs/src/development.md`'s sentence *"All three workflows carry
`workflow_dispatch:`"* is stale: there are four.

**Proofs:** tests over literals in the existing style for 2, 3 and 5; one real run against a pushed
commit that does not touch `CHANGELOG.md`, output pasted.

### 1.2 A tagless checkout blames the repository

`require_crates_changed_since_previous_tag_agrees_with_a_real_git_diff_against_head` panics with
*"this repository has at least one real tag below 0.99999.0"* when the checkout simply has no tags.

Make it fail with the cause and the remedy first, as `release_gate_needs_a_full_checkout` already
words them. **It must fail, not skip.** Proof: run that one test in a `--depth 1 --no-tags` clone
under a scratch directory and paste the message.

## 2. S1 — documents a user or contributor follows

1. **`README.md` Quick Start:** add `loeres` to both dependency snippets, with the same version
   requirement as its neighbours. All four examples depend on it. Mirror the two lines in
   `docs/specs/loeres-external-design-v1.md` §1.4, which RFC 051 keeps in step with the README.
   **Proof:** each snippet's crates and features cover the matching example's `Cargo.toml`
   (`device-mpc-step`, `cluster-capacity-dispatch`); say how you compared them.
2. **`docs/src/verification.md`, the `conformance` row:** it says the adversarial suite is not
   enforced in the aggregate. Since RFC 076 the aggregate pins its known failures and fails on any
   change to them. Describe what the gate does now.
3. **`docs/src/development.md`:** `extended` and `adversarial` are called placeholder suites, and
   `cargo xtask check` a *"20-gate aggregate"*. Correct both against the tree.

The requirements specification's command-line sentence and the absence of `loeres-cli` from the
three specifications are **the architect's**, not part of this handoff.

## 3. Delivery

- One commit per slice, on `main`. Leave `CHANGELOG.md` alone.
- Run `doc-currency`, `check-rfcs`, `link-audit` and `review-evidence`, and for S0 `fmt`, `clippy`
  and tests of `xtask`.
- After each push, confirm the runs with `gh run list --commit <full-sha>`; until S0 lands,
  `watch-runs` cannot be trusted.
- Review request: `.git-exclude/review-requests/0.33.0-S0-S1/REVIEW_REQUEST.md`.

**Stop and ask** if 1.1's required behaviour cannot be met without a new dependency, or if a gate
refuses the README change for a reason other than line count.
