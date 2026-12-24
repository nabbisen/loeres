# Implementation handoff — RFC 079 (`0.33.0` slice S4)

**Architect, 2026-12-24. Not in force until the owner approves Amendment 1.** The owner accepted RFC
079 on 2026-12-24, before that amendment; the RFC is at
`rfcs/accepted/079-the-command-line-says-what-happened.md`. **Read Amendment 1 first.**

**Read first:** the RFC whole; `docs/src/cli.md`; RFC 064; RFC 072 §2 and its amendments (the
refusal details); RFC 073 §3. All changes are in `crates/loeres-cli`, the book and the changelog.

## Order — one commit each, each leaving the trunk green, each with its failing test

1. §3.8, the regression, first. Both branches of `diagnose_overflow` that return nothing take the
   in-solve sentence. An error code with no sentence says it is a bug and asks for the file; test
   every code the door can receive. The file that found it:
   ```toml
   [problem]
   lower = [-1.5e308, -1.5e308]
   upper = [0.8e308, 1.5e308]
   quadratic = [1.0, 0.0, 0.0, 1.0]
   linear = [-0.8e308, -0.5e308]
   initial = [0.8e308, 0.5e308]
   constraint_matrix = [0.0, -1.0, 1.0, -1.0]
   constraint_rhs = [-1.4e308, -1.3e308]
   [config]
   tolerance = 1e302
   projection_tolerance = 1e302
   ```
2. §3.1 and §3.3, the status lines. `StatusLabel` is `converged`, `not converged`, `not accepted`.
   `not converged` is `IterationCap` and nothing else. The tests are the U7 file of RFC §2; an
   infeasible one (`quadratic_diag = [1]`, `center = [0.5]`, bounds `0..1`, row `x ≤ -1`); and a run
   whose first projection is cut off and whose later ones are not: `quadratic_diag = [1, 1]`,
   `center = [0, 0]`, `initial = [100, 100]`, bounds `±1000`, one row `x₀ + x₁ ≤ 10`,
   `projection_max_sweeps = 1`, `step_scale = 0.5`.
3. §3.2, numbers. `render` and `render_slice` use `render_f64_by_magnitude`. One function, not two.
4. §3.6, finiteness first. One scan over every number of `[problem]` and `[config]`, after the
   shape checks and before the first test of a value (bounds in order, symmetry). Keep the derived-overflow refusals (sugar `linear`, curvature, step) where they
   are. Then remove the `NonFiniteInput` arm added for RFC 078, and whatever of
   `diagnose_non_finite_input` can no longer be reached. Name each removed path in the request.
5. §3.4, limits. A bounded reader, not `read_to_string`: a device file must not be read without end,
   and a non-UTF-8 file keeps its present status. Check `n` in `read.rs` before the sugar form builds
   `n × n`. The two limits are constants in `contract`, asserted against the book by the gate that
   asserts the other defaults; update that module's stated count.
6. §3.5 and §3.9, messages.
7. §3.7, `--help`, the book and the README. `after_long_help`, not `after_help`. One example, held in
   one place, which the README test and the run test both read.
8. `CHANGELOG.md`, the five items of RFC §4. In the book also: the status table, the sentence in §2
   that says `solved`, and §4's claim that `projection_cap_hits` is printed by that name, which it
   is not.

Before pushing: `panic-audit`, and clippy over `xtask`.

## Stop and ask

An exit status changes for a file the RFC does not name; a change is needed outside
`crates/loeres-cli`, the book, the changelog or the gate that reads `contract`; a new dependency.

## Review request

`.git-exclude/review-requests/0.33.0-S4/REVIEW_REQUEST.md`. Include the binary's output for U1, U2,
U6, U7 and U8, the time and peak memory of a run at `n = 4096`, and the peak memory of reading an
8 MiB file of numbers.
