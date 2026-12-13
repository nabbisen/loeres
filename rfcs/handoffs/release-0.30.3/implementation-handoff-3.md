# Implementation handoff 3 — measure the musl static build across machines

**Architect handoff, 2026-12-13.** One slice, one file. The governing record is
`rfcs/handoffs/post-0.30.2-scope/scope-and-decision-points.md` §12, which measured why this is the
candidate worth testing, and `rfcs/accepted/069-the-release-identity-of-a-binary-artifact.md` §0.1,
which named the remedy without choosing it.

## 0. Why this slice exists

Review 174 measured that the **gnu** release binary is not reproducible across machines: the host's
C toolchain version reaches the bytes. §12 then measured that a **musl static** build links C
artifacts that come from rustup's `self-contained/` objects instead — the local musl binary carries
`GCC: (GNU) 9.4.0` while the host's gcc is `16.2.1`, so that input is named by the exact `rustc`
version rather than by the machine.

**If that holds across machines, RFC 069's triple becomes sufficient again and Phase V's blocker is
a solved problem.** This slice is the test. It is still a measurement, not a gate.

## 1. The change

**Extend `.github/workflows/reproducibility.yml`** — do not add a second workflow. The existing job
already installs `1.100.1` and prints a labelled block; this adds a musl build beside the gnu one so
a single dispatch produces both, at one commit, in one environment.

- Add the target: `rustup target add --toolchain 1.100.1 x86_64-unknown-linux-musl`.
- Build: `cargo +1.100.1 build --release -p loeres-cli --target x86_64-unknown-linux-musl` with
  `RUSTFLAGS="-C target-feature=+crt-static"`. No feature flags (`default = []`).
- The binary is at `target/x86_64-unknown-linux-musl/release/loeres`.
- Print a **second labelled block**, keeping the existing gnu one unchanged, with the same fields:
  commit SHA, full `rustc` version, the **target triple being built** (`x86_64-unknown-linux-musl`,
  not the host triple), size in bytes, SHA-256. Label the two blocks so they cannot be confused.

## 2. The reference to compare against

The local musl digest at commit `0d42a7c`, measured for §12:

```
sha256: 5b09ce537e544850c895f87f49c18e1e9777a008dd12ebe346b8765c50006bdc
size:   1533656 bytes
```

**Do not compare against it yourself if your run is at a different commit** — the same trap 4 as
before. Print your run's SHA; the architect rebuilds locally at that SHA and compares. If your run
happens to be at `0d42a7c`, you may note the comparison, but the architect's rebuild is still the
proof.

## 3. Traps

1. **`REQUIRED_FILES` already lists `reproducibility.yml`.** You are editing an existing workflow,
   not adding one, so no `package.rs` change is needed — and `workflow_files_are_required_inputs`
   will not fire. Confirm it, do not assume it.
2. **Still dispatch-only.** `grep -c 'schedule:\|cron:\|push:'` on the file must stay `0`. Note the
   previous round's lesson: that grep is a blunt substring search and will match those words in a
   comment, so do not write them in prose either.
3. **Do not change `rust-toolchain.toml`**, including its `targets` list. The musl target is added
   by the workflow command, not by the repository pin; pinning it repository-wide would make every
   contributor download it.
4. **Do not touch the gnu block.** Its digest is the control. A slice that changes both halves
   cannot tell you which one moved.
5. **`RUSTFLAGS` must reach only this build.** Set it on the single build step, not job-wide, or it
   will also apply to the gnu build and invalidate the control.

## 4. Proofs owed

1. **One actual dispatched run**, both blocks quoted verbatim.
2. **The gnu digest is unchanged** from run `49117467731`'s block at the same commit, or if your run
   is at a different commit, state that it is and that the comparison is therefore the architect's.
   This is what proves trap 5 was honoured.
3. `grep -c 'schedule:\|cron:\|push:' .github/workflows/reproducibility.yml` is `0`.
4. `git diff --name-only <base>..HEAD` lists **one** file.
5. `cargo xtask check` real exit `0` with PASS and FAIL counts, suite passed and failed counts, and
   `fmt`, `clippy` real exit `0`. The suite total should be unchanged at **935** — this slice adds
   no Rust.
6. **Property F**: no `crates/` file touched.

## 5. What the result means, either way

- **Identical** — the musl recipe's inputs are all named by the triple, D1's condition is met, and
  Phase V's blocker is solved rather than deferred. The container option becomes unnecessary.
- **Different** — the remedy fails and the container option is back on the table, with the
  divergence's cause to be identified as review 174 identified the gnu one. **This is not a failed
  slice.** Report it plainly; §12's reasoning would simply have been wrong, and knowing that is
  worth the run.
