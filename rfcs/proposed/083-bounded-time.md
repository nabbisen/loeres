# RFC 083: Bounded Time

**Status.** Proposed

**Design approval.** Pending: the project owner.

**Author.** Architect, 2026-12-26.
**Governing scoping.** `rfcs/handoffs/0.34.0-scope/release-plan-proposal.md`, slice S7 (findings A5
and B3).
**Depends on.** RFC 082 (reports, batch outcomes) and RFC 081 (the bound, the price refinement, the
convexity check).
**Supersedes, on acceptance.** The named part only. RFC 008 where a batch `timeout` is observed only
between items, and ends an item as `Cancelled`. RFC 064 gains one option on a command that takes only
a file.

## 1. Summary

- **`timeout` stops a running solve**, not only the next one.
- A cluster solve can be given a **deadline** or a **work limit**.
- A solve stopped by a limit reports **`not converged`, naming the limit**, with the last completed
  point.
- The tool has a **work limit**, so no problem file can keep it running without end. It is counted,
  not clocked: the same file gives the same answer on every machine.

## 2. What is wrong

**`timeout` (read in source).** `ClusterSolveConfig::timeout` is looked at before each item starts.
The solve itself is never told of it, so an item that has started runs to its end. A direct call has
no time limit at all: only a token cancelled from another thread, which returns an error.

**The tool (measured on the `0.33.0` binary).** A projection costs sweeps times size, and a file
chooses the sweeps and the iterations, each up to 4,294,967,295. With 1,000 variables and one row, a
10 KB file, a sweep takes 2.6 µs. One iteration at the largest sweep count is then about three hours
(computed from that figure), with no output while it runs.

## 3. Design

### 3.1 Two limits, on the cluster side

```rust
let context = ClusterExecutionContext::new(token, 0, policy)
    .with_deadline(Instant::now() + Duration::from_millis(100))
    .with_work_limit(10_000_000_000);
```

Both are unset by default. They belong to the execution context, not to the config, because the
config is shared with the device, which has no clock and needs no limit (§3.6). The deadline is an
instant, so solves that share a context share it. The work limit is for each solve. Both can be read
back, by a job written outside the crate.

### 3.2 Work

Work is counted from the problem's size and from what ran, with `n` variables and `m` rows:

| step | units |
|---|---|
| one gradient | `n·n + 10` |
| one projection sweep | `(2m + 1)·n + 10` |
| one price refinement pass (RFC 081) | `2·m·n + 10` |

A unit is about one multiply-and-add. The count does not look at how sparse a matrix is, or at what a
custom objective does inside its gradient: it is a measure that a caller can compute, not a timing.
On nine shapes, from 1 to 2,000 variables and up to 1,000 rows, one unit took 0.4 to 1.2 ns on the
build host, under other load.

### 3.3 Reaching a limit

It is **a report, not an error**, as the iteration cap is:

- status `NotConverged`, with `TerminationReason::TimeLimit` or `WorkLimit`;
- `x` holds the last completed iterate. A projection cut short is discarded, as RFC 078 does after
  an error;
- the report's violation, and RFC 081's bound, describe that `x`. The bound uses the prices the
  workspace holds: any non-negative prices give a true bound, so it may be looser, never wrong.
  **With no iteration completed there is no bound**, and `x` is the caller's start.

A stop someone else asks for, the cancellation token, stays `Err(SolverError::Cancelled)`, and comes
before either limit. An iteration that completes and passes the test for `converged` reports
`converged`, however late. Input errors are reported before any limit is looked at.

### 3.4 When the limits are looked at

Before each step of the table. **No step starts once the count has reached the work limit**, so where
a solve stops depends only on the problem, the config and the limit, and it passes the limit by less
than one step.

The clock is read before the first step, and then before the next step whenever 100,000 units have
run since it was last read. That does not depend on `cancellation_poll_interval`, which can be set
large. With no deadline set, the clock is never read.

**What cannot be cut short:** one call of a custom objective's gradient, and the input checks that
are linear in the data. RFC 081's semidefiniteness check is not linear, about `n³/6` once: it looks
at the token and the deadline after each column, which takes a form of the function in `loeres` that
can be told to stop. A solve stopped there records the check as not done in `checked_scope`. The
check is not counted as work.

So with a deadline a solve returns about one step and 100,000 units late, plus the report.

### 3.5 Batches

`timeout` becomes the deadline of the context every job receives.

- An item running at the deadline stops as in §3.3, and is `Finished` with a report whose
  termination is `TimeLimit`.
- An item that had not started is **`BatchItemOutcome::NotStarted`**, new, counted in
  `BatchSummary`. Today it reads `Cancelled`, though no one cancelled anything.
- A `ClusterJob` written outside the crate passes its context to the solve functions and is stopped
  the same way. One that does not look at it cannot be stopped, as with cancellation.

### 3.6 The device

No change and no added code. A device solve is already bounded by counts: in the units of §3.2, at
most

```text
max_iterations × (gradient + projection_max_sweeps × sweep + 16 × refinement pass)
```

plus RFC 081's tests, which are small beside it. The rustdoc of the device solves says so. The
device has no clock, and a second limit beside the counts would be two ways to say one thing.

### 3.7 The tool

`loeres [--max-work <N>] FILE`, with a default of `100_000_000_000`.

- On the build host that is **40 seconds to 2 minutes**, by the rates of §3.2. No box problem the
  tool accepts is cut short at its default iterations: the largest, 4,096 variables for 5,000
  iterations, is 8.4e10.
- **It is an option of the command, not a key of the file.** A limit protects the person who runs
  the tool, and a file must not be able to lift it.
- The report states it with the other settings: `max_work = 100000000000 (default)`.
- `status = 1 (not converged): stopped at the work limit, 100000000000, after 37 iteration(s);
  --max-work raises it`. Exit status `1`, as for the iteration cap. A value that is not a whole
  number of at least 1 is a usage error, exit `2`.
- With no iteration completed, no `x` is printed: there is no result to show.
- The limit covers the solve. Reading and checking the file are bounded by the tool's size limits.

## 4. Rejected

- **A time limit in the tool.** The same file would converge on one machine and not on another, or on
  one day and not the next. `timeout` is there for a library caller, who asks for exactly that.
- **Refusing a file whose worst case is too large.** At the default iterations and sweeps, 100
  variables and 10 rows have a worst case of about 1e12, ten times the limit, which a run reaches only
  if every projection uses every sweep.
- **A limit reached as an error.** It discards the report: the bound, the violation and how far it
  got.
- **Progress output.** It does not end anything, and the report is the tool's output.
- **Stopping the thread.** There is no safe way.

## 5. Implementation order

One slice, S7, after S6. `TerminationReason` is `#[non_exhaustive]`, so its two variants break no
caller; the batch outcome and summary are already broken by RFC 082 in the same release.

## 6. Acceptance

- A batch with a `timeout` of 100 ms, holding a problem that would run for minutes and two more
  after it, returns promptly: the first `Finished` with `TimeLimit`, the others `NotStarted`.
- A deadline already passed gives no iterations, the caller's start, and no bound.
- A work limit stops at the same iteration on every run, in debug and release builds.
- A 10 KB file like §2's stops at the tool's limit, exits `1`, and prints the same report twice.
- With no limit set, every result equals the result before this slice, bit for bit, and the
  workspace benchmarks show no change beyond their noise.
- A cancelled solve still returns `Cancelled` when a limit has also passed.
- The device's size baseline is unchanged by this slice.

## 7. What was checked

Both findings, against the source and the built tool, and the unit of §3.2 by timing. **No code was
written for this design:** the cost of counting, how late a deadline is seen, and stopping inside a
projection are stated from the design and are not measured. The rate was measured on one machine.
