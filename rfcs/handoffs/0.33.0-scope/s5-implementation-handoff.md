# Implementation handoff — `0.33.0` slice S5

**Architect, 2026-12-24. In force.** The last slice before the cut. It has no RFC: it is the S5 row
of `release-plan-proposal.md`, which the owner authorized on 2026-12-23, with four small items from
review 219.

**No kernel behaviour, exit status or public signature changes in this slice.**

## Order — one commit each, each leaving the trunk green

### 1. What `tolerance` means (release plan §2.3)

`tolerance` bounds how far the point moved in the last outer step. It does **not** bound the
distance to the minimizer or the objective gap. A smaller value stops later and is still no bound.

The example to use, checked by a test on **both** paths, so the sentence cannot go stale:
`Q = diag(1, 1e-8)`, `c = (0, -1e-6)`, box `±1000`, start `(0, 0)`, step `1.0`, tolerance `1e-6`.
It is `Converged` after 1 iteration at `(0, 1e-6)`; the minimizer is `(0, 100)`.

Say it at:

- `SolveStatus::Converged`, `crates/loeres/src/solver.rs`;
- every `tolerance` field: `ProjectedFirstOrderConfig` (`loeres-cluster/src/model.rs`),
  `ConstrainedProjectedConfig` (`loeres-cluster/src/solve/constrained.rs`), `DeviceSolveConfig`
  (`loeres-device/src/config.rs`), `ConstrainedSolveConfig`
  (`loeres-device/src/solve/constrained.rs`);
- the two `projection_tolerance` fields: what the code checks against it, and nothing more;
- `docs/src/device-user-guide.md` and `docs/src/cluster-user-guide.md`.

Add one changelog line. The command line already says it (RFC 079).

### 2. Crate documentation that is false

Known:

- `loeres-cluster/src/lib.rs`: *"the batch seam carries the status only."* A `Solved` item carries
  the solution, the report and the constrained detail.
- `loeres/src/lib.rs`: *"Defines contracts only."* It also ships `Q32` (under
  `fixed-point-hooks`) and the symmetry and definiteness checks.

Then read every `//!` block of the six `lib.rs` files sentence by sentence against the code.
Correct what is false. Do not add new material: tested crate pages are `0.34.0`'s.

### 3. Stale sentences

- `conformance/README.md`: *"`cargo xtask check` still run smoke only."* It runs the adversarial
  suite against its pin; a bare `cargo xtask conformance` runs smoke only.
- `xtask/src/checks/conformance.rs`, the comment on `run_adversarial_pinned`: it names the wrong
  caller.
- `docs/src/development.md`: *"The three crates under `examples/`"* (there are more; better give no
  count), and the layout block omits `loeres-cli`.
- `CONTRIBUTING.md`: the RFC folder list omits `accepted/`.

### 4. `watch-runs` refuses what it cannot classify

Today a bare `push:`, `push:` with only `branches-ignore`, `on: [push]` and `on:` at another indent
each yield no watched workflow and no error (review 212 N1). Each workflow is one of: a push to
branches (watched); a push to tags only, or no push trigger (not watched); **or refused, by name**.
Test each form over literals. The classification of the workflows in the tree does not change.

### 5. From review 219, the command line

- The size refusal gives the file's size only when that size is over the limit; otherwise *"more
  than 8388608 bytes"*. `/proc` files report `0`. Test the choice without reading `/proc`.
- Move `tests/door/problem.toml`, which the binary includes, under `crates/loeres-cli/src/`; point
  the tests and the book gate at it.
- `= 1 iteration`, not `iterations`.
- A blank line in the crate README before *"The file is two TOML tables"*.

## Stop and ask

A sentence can be made true only by changing what the code does; a kernel, an exit status or a
public signature would change; a new dependency.

## Review request

`.git-exclude/review-requests/0.33.0-S5/REVIEW_REQUEST.md`. For item 2, list each sentence changed,
with what in the code shows it was false. Run `cargo xtask check` on the final commit.
