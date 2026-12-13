# Implementation handoff 4 — measure the pinned-container build across machines

**Architect handoff, 2026-12-14.** One slice, one file. Governing records:
`rfcs/handoffs/post-0.30.2-scope/scope-and-decision-points.md` §13 (the local measurement, the
digests, and why the cheaper remedy was ruled out), and
`rfcs/accepted/069-the-release-identity-of-a-binary-artifact.md` §0.2 Amendment 2 (what the build
environment contains and why a pinned linker is required).

## 0. Why this slice exists

Two recipes have now failed across machines: gnu, because the host's C toolchain reaches the bytes,
and musl, because the **host linker's** layout does. The owner authorized pursuing a pinned build
container, which pins the linker along with everything else. §13.3 measured it locally and it
repeats on this machine. **This slice is the cross-machine half, and it is still a measurement, not
a gate.**

## 1. The change

**Extend `.github/workflows/reproducibility.yml` again** — a third labelled block, appended after
the musl block. Do not add a workflow and do not add a job.

- **Use a `docker run` step inside the existing job.** Do **not** use a job-level `container:` key:
  that would run *every* step inside the image, including the gnu and musl blocks, which are the
  controls this slice is compared against. Destroying the controls makes the result unreadable.
- Pin **by digest, never by tag**:
  `docker.io/library/rust@sha256:6a8589f7477584a6dc4e8a573a3469fd8ce973e6c8124089da5bf37820d1c780`
  (`rust:1.100.1-slim`, amd64 linux, resolved in §13.2).
- Mount the checkout **read-only** at `/src`, set `-w /src`, and send output to a writable mount
  outside the workspace with `-e CARGO_TARGET_DIR=/out`. The container must not be able to alter
  the workspace, and must not disturb the host `target/` the earlier blocks wrote.
- Build `cargo build --release -p loeres-cli`. No `--target`, no features — this measures the
  ordinary gnu build inside a pinned environment.
- Print a **third labelled block** (`ctr-*`), leaving the gnu and musl blocks untouched: commit SHA,
  the **image digest actually used**, `rustc --version` **from inside the container**, size, and
  SHA-256. Also print the binary's `.comment` section via `readelf -p .comment`, since that is what
  identifies which producers reached the bytes.

## 2. The reference to compare against

Measured locally at commit `a5fa979`, and it repeated:

```
sha256: 689da62602024a34d2ba1218ccdd36748632007462248a26306dcc98afa43023
size:   1476320 bytes
```

Same rule as last round: **print your run's commit SHA and do not compare against this yourself if
your run is at a different commit.** The architect rebuilds locally at the printed SHA and compares.

## 3. Traps

1. **`RUSTUP_TOOLCHAIN=1.100.1` must be set on the container run.** This is the sharpest trap in the
   slice. `rust-toolchain.toml` pins `channel = "stable"`, that file is still read inside the
   container, and without the override rustup fetches whatever stable is **on the day** — giving a
   recipe that looks pinned, passes, and is not. The local measurement set it; a run without it may
   still succeed and would be worthless.
2. **Digest, not tag.** `rust:1.100.1-slim` is a moving target; `rust@sha256:6a85…` is not. A tag
   would reintroduce exactly the variance this slice exists to remove.
3. **No job-level `container:`** — see §1. The controls must stay host-built.
4. **The binary is at `/out/release/loeres`**, not `target/release/loeres`, because
   `CARGO_TARGET_DIR` is `/out`. On the runner side that is whatever host path you mounted there.
5. **Do not touch `rust-toolchain.toml`**, including its `targets` list, and do not touch the gnu or
   musl blocks.
6. **Still dispatch-only**: `grep -c 'schedule:\|cron:\|push:'` on the file must stay `0`, comments
   included. The file is already in `REQUIRED_FILES`, so no `package.rs` change is needed —
   confirm it, do not assume it.
7. **The runner's container runtime is `docker`; the local measurement used `podman`.** That
   difference is deliberate and is part of what this measures (see §5). Do not try to install podman
   to make the two match — if the runtime reaches the bytes, this slice should reveal it, not hide
   it.

## 4. Proofs owed

1. **One actual dispatched run**, all three blocks quoted verbatim, including the `.comment` lines.
2. **The gnu and musl digests unchanged** from run `49176700745`'s blocks at the same commit, or a
   statement that your run is at a different commit so the comparison is the architect's. This is
   what proves traps 3 and 5 were honoured.
3. The image digest printed by the run **matches** the digest in §1 — this proves trap 2.
4. `rustc --version` from inside the container reads `1.100.1` — this proves trap 1.
5. `grep -c 'schedule:\|cron:\|push:' .github/workflows/reproducibility.yml` is `0`.
6. `git diff --name-only <base>..HEAD` lists **one** file.
7. `cargo xtask check` real exit `0` with PASS and FAIL counts; suite passed and failed counts
   (expected unchanged at **935**, this slice adds no Rust); `fmt` and `clippy` real exit `0`.
8. **Property F**: no `crates/` file touched.

## 5. What the result means, either way

- **Identical to the local digest** — a nameable recipe reproduces across machines *and* across two
  container runtimes. RFC 069's triple becomes sufficient once the recipe names the image digest,
  D1's condition is met, and Phase V's blocker is solved rather than deferred.
- **Different** — report it plainly with the `.comment` lines, which is what let review 176 identify
  the musl cause in one step. **This is not a failed slice**; it is the third recipe measured, and
  each one has narrowed the question.

**Do not add a gate in this slice either way.** Property B forbids asserting a claim no measurement
supports, and a passing measurement is not yet a claim the project makes to a reader. The gate is
RFC 069 §4 item 3 and is a separate decision.
