# Implementation handoff — RFC 069 §4 item 2, the cross-machine measurement

**Architect handoff, 2026-12-13.** One slice. The governing scope document is
`rfcs/handoffs/post-0.30.2-scope/scope-and-decision-points.md`, which is still the newest and still
governs — `0.30.3` has not shipped, so this work extends the current cycle rather than opening one.

## 0. What this slice is, and what it is emphatically not

**It is a measurement.** RFC 069 defines a binary's release identity as the triple (RFC 028 source
anchor, exact `rustc` version, target triple) bound to a recorded digest, and §4 item 2 says that
definition has no evidence of being satisfiable here until **cross-machine** reproducibility is
measured. This slice produces that evidence, either way.

**It is not a gate.** Nothing here may block anything. The outcome is unknown, and property **B**
requires a gate for a claim a user can read — there is no such claim yet. Wiring an unknown result
into `check` or `release-gate` would assert what we are trying to find out.

**It is not the toolchain pin.** RFC 069 §4 item 1 — making `rust-toolchain.toml`'s
`channel = "stable"` exact — is a separate decision with a different audience, because it would
change every contributor's build. **Do not touch `rust-toolchain.toml`.** Doing so would also
conflate the two variables this measurement exists to separate.

**It ships nothing to users.** No `crates/`, no `docs/`, no `README.md`, so the release condition in
`CHANGELOG.md`'s `0.30.3` entry stays unmet and no cut follows from this slice.

## 1. The design, which is fixed here so it is not guessed

**A new workflow file, `.github/workflows/reproducibility.yml`, triggered by `workflow_dispatch`
only.** No `push:`, no `schedule:`, no `cron:`.

- **Dispatch-only because the result is not yet a fact about any commit.** A push trigger would
  make it part of every commit's expected run set, which is the next point.
- **The exact toolchain comes from the command, not the repo.** Use `cargo +1.100.1`, not a change
  to `rust-toolchain.toml`. `1.100.1` is the version that produced the local reference digest
  recorded in RFC 069 §3; any other version measures the wrong thing.
- **Pin both actions by SHA**, copied from `.github/workflows/published-identity.yml:20-21`:
  `actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1` and
  `dtolnay/rust-toolchain@4be7066ada62dd38de10e7b70166bc74ed198c30`. Give the toolchain action
  `toolchain: 1.100.1` so the runner has it to invoke.

## 2. What the job must do, in order

1. Check out the repository at the dispatched ref.
2. Install `1.100.1` and print `rustc +1.100.1 --version --verbose`.
3. `cargo +1.100.1 build --release -p loeres-cli`. **No `--all-features` and no `--features`**:
   `crates/loeres-cli/Cargo.toml` declares `default = []`, so the default build is unambiguous and
   any feature flag changes what is being compared.
4. Print, each on its own line and each labelled, so the result is attributable and machine-readable:
   - the commit SHA the job built (`git rev-parse HEAD`);
   - the full `rustc` version string;
   - the host target triple;
   - the binary's **size in bytes**;
   - the binary's **SHA-256**.

The binary is `target/release/loeres` — note the name is `loeres`, not `loeres-cli`;
`crates/loeres-cli/Cargo.toml` sets `[[bin]] name = "loeres"`.

## 3. Traps

1. **Do not add the file to `REQUIRED_FILES`** in `xtask/src/checks/release_gate/package.rs`. That
   list is release *inputs*; a measurement is not one. The check is a subset test
   (`require_release_inputs` errors only on a missing required path).

   **Corrected 2026-12-13 at architect review 174: this trap was wrong, and the implementer was
   right to deviate from it.** `xtask/src/checks/release_gate/package.rs` holds **two** checks
   over that directory in opposite directions. I read `require_release_inputs` at `:45`
   (required ⊆ present) and stopped before `workflow_files_are_required_inputs` at `:104`
   (present ⊆ required), which reads the real directory and rejects **any** `.yml` absent from
   `REQUIRED_FILES`, unconditionally, with its own fail-closed test. Then I wrote that I had
   verified it. **The file must be listed.** The unit to enumerate was *every check over the
   workflows directory*, not one function of two.
2. **`xtask/src/checks/watch_runs.rs:310` derives the expected CI run set from the workflow files**
   ("RFC 059 A1.3: the expected set is a fact about the workflow files"). A `workflow_dispatch`-only
   workflow must leave the **push**-triggered expectation unchanged. Prove it; do not assume it.
3. **No `schedule:` or `cron:` anywhere.** The repository has none, by the owner's standing
   instruction that a datetime window is not a trigger. A dispatch is an event; a clock is not.
4. **The digest in RFC 069 §3 was measured at a specific commit.** Do not compare against it from a
   different commit. The job prints its own SHA so the architect can rebuild locally at exactly that
   SHA; that comparison is the architect's step, not yours.
5. **Report the result whatever it is.** A mismatch is a *successful* measurement and the outcome
   RFC 069 §6 names as possible. Do not try to make the digests agree.

## 4. Proofs owed with the submission

1. **The workflow is dispatch-only.** `grep -c 'schedule:\|cron:\|push:' .github/workflows/reproducibility.yml` is `0`.
2. **The push-expected run set is unchanged**, per trap 2, shown by whatever `watch_runs` exposes.
3. **`cargo xtask check` real exit `0`**, with the PASS and FAIL counts quoted — not a status
   printed through a pipe, the command's own exit status.
4. **`rust-toolchain.toml` is untouched**: `git diff --name-only <base>..HEAD` does not list it.
5. **One actual dispatched run**, with its printed block quoted verbatim: commit SHA, `rustc`
   version, target triple, size and SHA-256. A workflow that has never run is not a measurement.

## 5. What happens after you hand it back

The architect rebuilds `loeres` locally at the SHA your run printed, with `cargo +1.100.1`, and
compares digest and size. **Both outcomes are useful and neither is a defect in your work:**

- **Identical** — RFC 069 §4 item 2 is satisfied, D1's trigger fires, and the remaining obligations
  (items 1, 3 and 4) become scopable.
- **Different** — the definition stands and yields the answer RFC 069 §6 names: this project cannot
  honestly enter a binary channel, and `rfcs/destination-sequence.md`'s Phase V closes rather than
  waits. Recording *that* is worth as much as the other result.

Either way the measured facts go into RFC 069 by in-place dated amendment under RFC 000's rule, and
D1's row is updated to match.
