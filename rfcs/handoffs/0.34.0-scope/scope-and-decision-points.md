# `0.34.0` — scope

**Architect, 2026-12-26.** Created by the post-release commit of `0.33.0`, which has to create it
(`docs/src/development.md` §"Bumping after a release"). It records where the cycle starts. The
release plan, with its ranking and slices, goes to the owner for authorization before any design
starts.

**Already decided.** The owner authorized on 2026-12-23 that `0.34.0` takes the meaning of
`tolerance` and the usability of the API (`../0.33.0-scope/release-plan-proposal.md` §1, §6.1).

**The plan is `release-plan-proposal.md` beside this file**, authorized by the owner the same day,
with the test for `converged` replaced by its §8.1. It adds findings that §3 below does not list.

**Cut trigger — `0.34.0` is cut when each slice of the release plan the owner authorizes for it is
reviewed Go, and the revision's `ci` runs and the release gate pass.**

**Why the tree reads `0.34.0` and not the next patch.** The number is already authorized. One name
in the manifest, the apex blocks, the changelog heading and this directory is easier to read than a
`0.33.1` placeholder beside a `0.34.0` directory.

## 1. The deferral register — all 14 rows re-read

Measured 2026-12-26 on the post-release tree. **Each value matches the one its row states, and no
trigger is known to have fired.** The repository had no issue and no pull request to fire an
`event:` trigger.

| row | state |
|---|---|
| `D1` | Phase V still deferred: the check returns **1** |
| `D2` | Phase VI still deferred: the check returns **1** |
| `D3` | the corpus is **68** files |
| `D5` | **4** prefixed door traits, equal to `DOOR_EXIT_TRAITS`' members |
| `D6` | `DOOR_EXIT_TRAITS` has **4** members |
| `D7` | `published-metadata` passes |
| `D8` | **0** `#[test]` items in `device-size-reference` |
| `D9` | the `-v<version>` suffix is still generated: **1** |
| `D10` | the fixed publication line is still emitted: **1** |
| `D12` | **19** non-table lines over 100 characters in `CHANGELOG.md` |
| `D13` | **2** `review-evidence` near-misses |
| `D14` | **0** release entries record a yank |
| `D15` | `doc_build.rs` still unpinned: **0**. The file did not change in `0.33.0` |
| `D16` | the retired machine-readable promise has not returned: **0** |

## 2. Where the cycle starts

| fact | value |
|---|---|
| newest released | `0.33.0`, tagged and distributed 2026-12-25 |
| newest published | `0.33.0`, six crates, 2026-12-26 |
| this tree | `0.34.0`; `Last reconciled` `0.33.0` |

## 3. Carried into this cycle

Scheduled work, not deferrals, so it has no register row. Grouped by what a user meets. The order
inside the release plan is still to be decided.

**Results that can mislead**

- `converged` can be far from the optimum, on a badly scaled problem or with nearly parallel
  constraints. This is the convergence criterion, and the most serious item carried.
- The definiteness check has a tolerance, so a slightly indefinite `quadratic` passes.
- The projection's stopping test; a violation that rounding hides.
- Steps that would converge are refused.

**Messages and names that send a user the wrong way**

- "The numbers are too large" for a constraint row that is small beside its right-hand side.
- An overflowed gradient over floats reaches the user as `NonFiniteInput`.
- A box step lands on the bound when `α·gᵢ` alone overflows.
- `BatchItemOutcome::Solved` names an item that may not have converged.
- A `NotApplicable` record satisfies no required scope.

**Usability of the API**

- `loeres-device` without `owned-arrays` offers no solve kernel and no message that says why.
- Time budgets that stop a running job; `max_parallelism` defaulting to one thread under
  `Parallel`.
- First-solve ergonomics: constructors, a ready-made problem type, missing derives and accessors.
- Inert features and dead public surface; crate pages with tested examples.
- The device kernels accept a zero tolerance that the cluster kernels refuse.
- Rustdoc links to feature-gated items with default features; the `loeres` binary and library
  share one documentation path.

**What holds the project to its claims**

- No gate asserts the absence of `alloc` (REL-002, AC-016).
- No per-item elapsed time on the observed batch path.
- `watch-runs` does not read `.yaml` workflow files.
- A slice before each cut that reads the release for what it promises.
- From `../0.33.0-scope/scope-and-decision-points.md` §3: an RFC index row's prose is unchecked,
  and the publication date is ungated in both documents that state it.

## Amendment, 2026-12-31

**D17**, born in the S5 reviews (RFC 081 §5): over fixed point, a clearly empty set can return an
overflow error where `infeasible` is wanted. Not in this release; its row in
`../../deferral-register.md` carries the trigger.

**Carried to the next device handoff** (S5's last review, one sentence, before the cut): the rustdoc
of the device `solve_constrained` says results under `ConstantIteration` may differ from early exit;
it should also say the mode can end in an error where early exit converged.
