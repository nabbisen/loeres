# Implementation handoff — `0.34.0` slice S1: safety fixes

**Architect, 2026-12-26. Passed review 2026-12-27.** It has no RFC: it is the S1 row of `release-plan-proposal.md`,
which the owner authorized on 2026-12-26. Line numbers are at `0b1d189`.

**No solve result, kernel behaviour or exit status of a run that solves changes in this slice.**
Public changes are exactly those in items 4 and 6.

One commit for each item, each leaving the trunk green. For each, write the test first and see it
fail. Each gets one changelog line under `0.34.0`.

## 1. Text from the user's file cannot shape the tool's output (A3)

Reproductions:

```toml
[problem]
"a\nstatus = 0 (converged): forged" = 1
```

prints a line that begins `status = 0 (converged)` inside the refusal. A line holding a raw `ESC [2K`
and a carriage return is echoed as bytes by the TOML parser's excerpt, and erases what precedes it.
A very long line is echoed whole.

Every string the tool did not write (a key name, the parser's message, a file path) is printed so
that:

- no control character reaches the terminal except the tool's own newlines. Escape them
  (`\n`, `\r`, `\u{1b}`), and also the bidirectional controls (`U+061C`, `U+200E`, `U+200F`,
  `U+202A`–`U+202E`, `U+2066`–`U+2069`) and `U+2028`, `U+2029`;
- every line of a refusal after the first begins with two spaces;
- a key name is cut at 64 characters and marked `…`; a line of the parser's message at 200; the
  message at 12 lines. A path is escaped and not cut.

The test states this as a property over several hostile files: the whole of standard error is under
4 KiB, has no control character but `\n`, and no line after the first starts in column 0. Sites:
`ReadError::detail` (`crates/loeres-cli/src/read.rs`), and `cannot read {path}`
(`crates/loeres-cli/src/lib.rs`). Check for any other.

## 2. A number that cannot be held is refused, not changed (A4)

`1e-400` is read as `0`. With `quadratic_diag = [1.0, 1e-400]`, `center = [1.0, 50.0]`, box
`[0, 100]`, the tool exits `0` at `x = [1, 0]`. The integer `9007199254740993` is read as
`9007199254740992`.

Refuse, with the other refusals' exit status, for every numeric key of `[problem]` and `[config]`:

- a float literal that has a non-zero digit in its mantissa and reads as zero;
- an integer literal that `f64` cannot hold exactly.

The message names the key, and the position for an array element. `1e400` is already refused by the
parser; pin that with a test. `0.0`, `-0.0`, `0e10` and ordinary decimals are accepted. The check
needs the literal's source text; `toml_edit` is already in the lockfile. **Add no package to it.**

## 3. `--help` and `--version` report a failed write (A6)

`loeres --help >/dev/full` exits `0`. Use `try_get_matches`; when printing help or the version
fails, including on a closed pipe, exit with the operational status (`5`). Usage errors keep `2`.

## 4. A telemetry label that says what it counts (A7) — breaking

`IterationsBucket::Maxed`, label `maxed`, means *more than 1,000 iterations*, converged or not.
Rename to `OverThousand`, label `over_1000` (`crates/loeres-cluster/src/observe.rs`). Say in the
changelog that both the variant and the label changed.

## 5. The thread pool is bounded (B1)

`execute_parallel` builds `max_parallelism` threads (`runtime/executor.rs:85`). Build
`min(max_parallelism, jobs.len(), available_parallelism())`, **and never less than 1**: rayon reads
`0` as "one per core", which an empty batch would otherwise get. If `available_parallelism` fails,
use 1.

Say on `max_parallelism` that it is an upper limit, and that jobs must not wait on one another. If an
existing test needs more threads than a machine may offer, report it in the review request.

## 6. A batch survives its observer and its caller (B2, B4) — additive

- **Observer.** A panic in `observer.observe` discards the finished report
  (`observe.rs:420`). Catch it around each call, so that the report is returned and the other events
  are still delivered. Say so on `SolveObserver`, and that it cannot hold under `panic = "abort"`.
  Test with an observer that panics on the first item. Check that this is the only such call.
- **Workspaces.** `ClusterConstrainedWorkspace::new(usize::MAX / 2, 0)` panics. Reserve with
  `try_reserve_exact` and return `SolverError::InvalidDimension`, for both dimensions, there and in
  the box workspace (`model.rs:75`).
- **Async.** `solve_batch_async` panics when polled outside a Tokio runtime. Return
  `ClusterError::ExecutorInit`, and document it. Say there too that dropping the future does **not**
  stop the batch, and that the cancellation token does.

## 7. Crate documentation describes what the crate does now (C7)

The `//!` blocks of the six `lib.rs` files and the crate READMEs narrate releases (*"RFC 007
(v0.11.0) populates `dense`"*, *"Public surface (v0.11.0)"*). Rewrite in the present tense, each
sentence checked against the code; the READMEs are what crates.io shows. Keep an RFC number only
where it helps a reader find a design. No examples yet: those are S9.

## Not in this slice

Error types and messages of the library (S2), configs and traits (S3), anything about what
`converged` means (S4), time limits (S7).

## Review request

`.git-exclude/review-requests/0.34.0-S1/REVIEW_REQUEST.md`: for each item, the commit and the test's
failure before the change.
