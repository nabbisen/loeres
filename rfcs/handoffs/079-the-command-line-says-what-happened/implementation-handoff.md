# Implementation handoff — RFC 079 (`0.33.0` slice S4)

**Architect, 2026-12-24. Not in force until the owner accepts RFC 079** and it has moved to
`rfcs/accepted/`. If it is still in `rfcs/proposed/`, stop.

**Read first:** the RFC whole; `docs/src/cli.md`; RFC 064; RFC 072 §2 and its amendments (the
refusal details); RFC 073 §3. All changes are in `crates/loeres-cli`, the book and the changelog.

## Order — one commit each, each leaving the trunk green, each with its failing test

1. §3.1, the label. `StatusLabel::Solved` prints `converged`; the status table, `--help` and the
   sentence of §3.1. The test is the RFC's U7 file.
2. §3.2, numbers. `render` and `render_slice` use `render_f64_by_magnitude`. One function, not two.
3. §3.3, the status line. Branch on `report.termination()`: `IterationCap` or `NoProgress`.
4. §3.6, finiteness first. One scan over every number of `[problem]` and `[config]`, before the
   symmetry check. Keep the derived-overflow refusals (sugar `linear`, curvature, step) where they
   are. Then remove the `NonFiniteInput` arm added for RFC 078, and whatever of
   `diagnose_non_finite_input` can no longer be reached. Name each removed path in the request.
5. §3.4, limits. Read the file with a bounded reader, not `read_to_string`: a device file must not be
   read without end. Check `n` and `m × n` in `read.rs` before the sugar form builds `n × n`, with
   checked multiplication. The three limits are constants in `contract`, asserted against the book by
   the gate that asserts the other defaults; update that module's stated count.
6. §3.5, shape messages.
7. §3.7, `--help` and the README. `after_long_help`, not `after_help`. One example, held in one
   place, which the README test and the run test both read.
8. `CHANGELOG.md`, the four items of RFC §4; the book throughout.

Before pushing: `panic-audit`, and clippy over `xtask`.

## Stop and ask

An exit status changes for a file the RFC does not name; a change is needed outside
`crates/loeres-cli`, the book, the changelog or the gate that reads `contract`; a new dependency.

## Review request

`.git-exclude/review-requests/0.33.0-S4/REVIEW_REQUEST.md`. Include the binary's output for U1, U2,
U6 and U7, and the time and peak memory of a run at `n = 4096`.
