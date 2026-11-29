# The local machine is part of the budget

**Author tier.** `architect`. **Date:** 2026-11-29.
**Governing text.** Architect review 134. The owner reported on 2026-11-29 that the local CPU is
held at almost 100% occasionally, with thermals to match — a running-cost and hardware-damage
risk — and asked that the work respect that budget.
**Base.** `4f138f5` — the `0.25.0` post-release commit.
**Release.** `0.25.1`. **No version bump**, no crate source, no gate, no public surface.

Two items: the convention text to land in `docs/src/development.md` (§1), and the procedure change
it records, which takes effect immediately and is **not** waiting for the slice (§2).

**Nothing about what must be verified changes.** Every gate still runs, the clean-extraction phase
still runs, and the evidence block still accounts for all five suite commands — it cites them from
the `release-gate` log instead of running them a second time.

## 0. The measurement, so the change is not folklore

`cargo xtask release-gate` runs **one suite of five commands, twice** —
`release_gate.rs:49` on the source tree and `release_gate/package.rs:148` on the clean extraction:

```text
cargo +stable fmt --all -- --check
cargo +stable clippy --workspace --all-features --all-targets -- -D warnings
cargo +stable test --workspace --all-features
cargo +1.85.0 check --workspace --all-features
cargo +stable xtask check            # the whole 20-gate aggregate
```

Every review request in this sequence runs those five by hand **first**, then `release-gate`. That
is **three** passes of clippy, of the test suite, of the MSRV check and of the 20-gate aggregate
per slice, on a 16-core / 32-thread machine where cargo defaults to `-j 32` and nothing in the
repository caps it.

**The hand-run pass is exact duplication of the source-tree phase.** The clean-extraction pass is
not, and stays — RFC 019 exists to show that the packaged artifact builds and passes from a clean
extraction.

## 1. The section to land in `docs/src/development.md`

Place it beside `### An accepted slice is pushed; a tag is not the implementer's
(architect review 110)`, which it sits beside in kind — **the slice placed it before that section
rather than after, and architect review 135 §1 keeps that order**: how work is run reads ahead of
how a slice is closed, and this section's closing paragraph flows into the push convention — both are conventions about how work is
run rather than about what the code must be. Text, verbatim:

```markdown
### The local machine is part of the budget (architect review 134)

`cargo xtask release-gate` runs its five-command suite **twice**: once on the source tree
(`release_gate.rs:49`) and once on a clean extraction (`release_gate/package.rs:148`). The suite
is `fmt`, `clippy --workspace --all-features --all-targets`, `test --workspace --all-features`,
the MSRV `check`, and `cargo xtask check` — the whole 20-gate aggregate. On a 16-core machine
cargo defaults to `-j 32`, and nothing here caps it.

**So running those five commands by hand and then running `release-gate` is three passes of
everything, and the first is exact duplication.** Four rules follow.

1. **When `release-gate` is run, do not also run the five commands by hand.** Cite the
   release-gate log, which records each one by name. The evidence is the same; the heat is a
   third less.
2. **Run `release-gate` once per slice, at the end.** It is the most expensive command in this
   repository by a wide margin, and it verifies a packaged artifact — a property that does not
   change between iterations of a draft.
3. **Iterate with the gate the slice touches, not the aggregate.** `cargo xtask doc-currency` is
   seconds; `cargo xtask check` is minutes. The aggregate belongs at the end of the slice, not
   in the edit loop.
4. **Cap concurrency locally.** Two environment variables reach every build and test the gates
   run, including inside the clean-extraction phase, because each is a shelled-out `cargo`:

   ```sh
   export CARGO_BUILD_JOBS=8     # compilation concurrency
   export RUST_TEST_THREADS=8    # test execution; CARGO_BUILD_JOBS does not cover this
   ```

   **Neither can change a result.** `-j` is cargo's build concurrency, not `codegen-units`, so
   the emitted code is byte-identical — which is why a cap cannot perturb the `size-budget`
   measurement (neither variable is in `cargo_in_declared_env`'s cleared set either). A test
   whose outcome depended on `RUST_TEST_THREADS` would be a defect in itself.

   When the concern is heat rather than occupancy, a cgroup quota bounds the duty cycle rather
   than the thread count, and holds package power down even when the capped threads boost:

   ```sh
   systemd-run --user --scope -p CPUQuota=50% -p CPUWeight=20 \
     cargo xtask release-gate --intended-tag <version>
   ```

   **`nice` does not help.** It lowers scheduling priority under contention; on an otherwise idle
   machine the work still runs flat out and the package still draws the same power.

**This is a convention, not an assertion.** No gate can check that a human ran cooler, and none
is added for it. The numbers in rule 4 are a trade against the developer's own wall-clock on
their own machine; they are **not** set repo-wide, because a cap in `.cargo/config.toml` would
also slow CI, where the parallelism is free and no hardware is at stake.
```

## 2. The procedure change, effective now

**It does not wait for §1 to land.** From your next request:

- **Evidence block:** list the five suite commands with `→ see release-gate.log` (naming the
  label `release-gate` prints for each: `fmt`, `clippy`, `test`, `msrv`, `architecture`) rather
  than running them separately. Keep quoting `cargo xtask check`'s own `PASS, 20 gates` line
  **only when you ran the aggregate without `release-gate`** — a slice that does not reach a
  release-gate run still needs it.
- **State the caps you used**, as you already state `rustc -vV`. If you ran with
  `CARGO_BUILD_JOBS` or `RUST_TEST_THREADS` set, say so and say to what; a reader comparing two
  slices' timings needs it, and it is the one new thing a request should carry.
- **Report anything the caps expose.** A test that fails only under a reduced thread count, or a
  gate that times out, is a finding and not something to work around by removing the cap.

## 4. CI is available when running a task there is reasonable (the owner, 2026-11-30)

The owner authorized §1-§2 and added that **CI may be used whenever running a task there is good
and reasonable enough**. Measured, that turns out to be most of it.

### 4.1 CI already runs almost the whole suite, on every push

`.github/workflows/ci.yml` triggers on push to `main` **and on `pull_request`**, and runs:

```text
cargo fmt --all --check
cargo clippy --workspace --all-features --all-targets -- -D warnings
cargo check --workspace --all-features
cargo test --workspace --all-features
cargo xtask check                        # the whole 20-gate aggregate
```

`msrv.yml` runs the MSRV `check --workspace --all-features`; `no-std.yml` runs
`cargo xtask no-std`.

**So four of `release-gate`'s five suite commands, plus the aggregate, already run on a runner for
every push.** Counting §0's three local passes, the standard set runs **four** times per slice
today, and the fourth is free.

### 4.2 `release-gate` can be dispatched instead of run locally

`.github/workflows/release.yml` carries `workflow_dispatch`, and its gate step is
`cargo +stable xtask release-gate` with **no** arguments — which `parse_release_mode`
(`release_gate.rs:249-258`) accepts as `ReleaseMode::Normal`. So a dispatch produces full
non-publishing candidate evidence **without creating or validating a tag**:

```sh
gh workflow run release --ref <ref>
gh run watch <id> --exit-status
```

**This is the single biggest offload available**, because `release-gate` is two full passes of the
suite and the most expensive command in the repository. Prefer it to a local run whenever the
slice needs candidate evidence rather than a tag.

**Two caveats, and both have bitten this project before:**

1. **Compare the uncompressed-tar anchor, never the archive bytes.** RFC 028 exists because the
   archive SHA-256 differed between CI and local over identical content; only
   `git archive --format=tar <rev> | sha256sum` reproduces across environments. A CI bundle's
   `Archive SHA-256` **will not** match a local one, and that is expected, not a finding.
2. **The evidence artifact expires in 14 days** (`release.yml`, `retention-days: 14`) and needs a
   GitHub account to download — which is the gap RFC 056 exists to close. Quote the anchor into
   your request rather than relying on the artifact surviving.

### 4.3 What a request may cite from CI, and what it must still carry

**May cite**, with the run id and conclusion in place of a local log: `fmt`, `clippy`, `test`,
`msrv`, `no-std`, and `cargo xtask check` — all of them run on a clean checkout with pinned tools,
which is stronger evidence than a local run, not weaker.

**Must still carry, in the request itself:**

- the **uncompressed-tar anchor**, quoted, with the three-way agreement if a local run was also
  made (§4.2 caveat 1 explains why only two of the three ways can agree across environments);
- any **figure the slice measured**, not a pointer to a log that expires;
- the **caps you ran under**, per §2 — and `CI` where a step ran on a runner, since a runner is
  uncapped and its timings are not comparable to a capped local run.

### 4.4 The one thing CI cannot give you under the current convention

`ci.yml` triggers on push to `main` or on a `pull_request`, and this project's convention pushes
**only accepted slices** (`docs/src/development.md`'s "An accepted slice is pushed; a tag is not the implementer's"). So there is no CI feedback *before*
review without either pushing unaccepted work to `main` or adopting branches and pull requests.

**Do not resolve this yourself.** Adopting a branch-and-PR flow would change how every slice is
delivered and reviewed, and that is the owner's decision, not a convention item. Until it is taken,
the shape is: iterate locally with the single relevant gate, run `cargo xtask check` once locally
before the request, dispatch `release-gate` to CI when the slice needs candidate evidence, and let
the post-acceptance push's `ci`/`no-std`/`msrv` runs be the confirming pass.

## 3. Verification

1. `cargo xtask doc-currency` → PASS, and `cargo xtask link-audit` → PASS. §1 adds prose with
   inline code and no links, so these two are the ones that can object.
2. `cargo xtask release-gate --intended-tag 0.25.1` → PASS, **once**, at the end — and this slice
   is the first to be run under the new rules, so note in your request whether §2 changed what you
   actually executed.
3. A `CHANGELOG.md` entry under `## [0.25.1] — unreleased`, stating the convention and that no
   gate enforces it.
4. **§4 lands in `development.md` too**, as a subsection of §1's new section rather than a second
   section: CI offload is part of the same convention, not a separate one. Write it from §4.1-§4.3,
   measured figures included, and **leave §4.4 out of the tracked document** — it names an open
   decision that is the owner's, and a convention document is not where an open question belongs.
5. The review request at
   `.git-exclude/review-request/conventions-cpu-budget/REVIEW_REQUEST.md`, stating which steps you
   ran locally and which on CI, with run ids for the latter.

**Not yours:** the numbers in rule 4 are the owner's dial, not a value to tune in this slice;
`.cargo/config.toml` is not edited; no gate is added; and `release-gate`'s own two-phase structure
is not changed — the duplication being removed is the hand-run pass, never the clean extraction.
