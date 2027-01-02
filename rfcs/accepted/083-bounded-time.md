# RFC 083: Bounded Time

**Status.** Accepted (design frozen 2026-12-26). Amendments 1, 2 and 3 are approved.

Amendment 1 was made the same day as the acceptance, under RFC 000's in-place-amendment rule.

**Design approval.** The project owner accepted this RFC on 2026-12-26 (*"Yes. Accepted. Verify
carefully it matches my fundamental philosophy."*), including the tool stopping any solve at the
default work limit unless the person running it raises it. The verification found that the stated
time did not hold for some files, and other gaps; the owner approved Amendment 1, which repairs them
(*"Yes. Approved."*), and Amendment 2 on 2027-01-02 (*"Yes. Verify carefully it matches my
fundamental philosophy."*), and Amendment 3 the same day (*"Yes. Approved."*).

**Author.** Architect, 2026-12-26.
**Governing scoping.** `rfcs/handoffs/0.34.0-scope/release-plan-proposal.md`, slice S7 (findings A5
and B3).
**Depends on.** RFC 082 (reports, batch outcomes) and RFC 081 (the bound, the price refinement, the
convexity check).
**Supersedes.** The named parts only. RFC 008 where a batch `timeout` is observed only
between items, and ends an item as `Cancelled`. RFC 064 gains one option on a command that takes only
a file.

## 0.1 Amendment 1 — verification (2026-12-26)

1. **The stated time was false for a file with many rows.** With one variable a unit took 4.4 ns, so
   the default limit meant about seven minutes, not two, from a 5 KB file. Each row is now charged 16
   units (§3.2).
2. **RFC 081's test of a point costs as much as a sweep and was not counted.** It is (§3.2).
3. **The limit does not cover the checks before the first iteration**, 16 s today at 4,096
   variables. Said (§3.7). RFC 081 puts a semidefiniteness check in the cluster kernels, which the
   tool already makes itself: the S4 handoff must see that it is not made twice.
4. **The text contradicted itself** on a non-convex problem and a passed deadline: input errors
   first, yet the check that finds it can be cut short (§3.4).
5. **An item that never started had no telemetry label** (§3.5).
6. **The async batch would start the clock late**, when a thread took the work up (§3.5).
7. **A job could outlast the batch's deadline** by setting a later one on its copy of the context.
   Limits now only tighten (§3.1).
8. **With no iteration completed**, the tool also leaves out the lines that describe a point (§3.7).
9. RFC 082 says a `Finished` solve ran to its end. One stopped by a limit is `Finished` too (§3.5).

## 0.2 Amendment 2 — checked against the code after S4 to S6 (2027-01-02)

**Approved 2027-01-02.** This RFC was frozen before the proof of `infeasible`, the rules for held
rows and a step per variable were built. Read against the code as it is, five things no longer hold.

**Not tried.** Nothing below has been run: it rests on reading the code. No time was measured; the
build host was busy. The "35 to 90 seconds" of §3.7 is from before S4 to S6, and so are the rates of
§3.2. How long the convexity check and the steps of `PerVariable` take at 4,096 variables is not
known. §6's measurements settle these on the implementation.

### A. Work that is not counted

A projection sweep now reads the rows up to twice more to test itself, a proof of `infeasible` tries
two sets of weights, and one refinement pass reads the rows three times, not once. With a file's
`projection_max_sweeps = 1`, a proof is tried at every projection. So the limit would let through
several times the work it states.

§3.2's table is replaced. With `n` variables and `m` rows:

| | units |
|---|---|
| one gradient, one of a custom test's included, or the sizes of its terms that the bound takes | `n·n + 10` |
| each reading of the rows from end to end | `m·(n + 8) + n + 10` |

A sweep is two readings. Each test of the rows within a sweep, each set of weights a proof tries, and
each reading made by the test of `converged`, the refinement, the bound and the violation is counted
where it is made. **The loop never reads more entries of `Q` and `A` than it counts**, and a test
holds it to that with a matrix that counts its reads. What is read before the first iteration is not
counted, as before.

### B. Where the limits are looked at

Before each gradient, each projection sweep and each refinement pass, in place of "before each step
of the table" (§3.4). A limit met during the refinement ends the refinement; the test is then made
with the prices as they are, and an iteration that passes is `converged`. One that does not pass,
its test cut short, ends as the limit and not as `NoProgress` or the iteration cap. A solve passes
its limit by less than one of those three and the checks and report that follow it.

A projection cut short has overwritten the prices of the last test, and the gradient. The cluster
workspace keeps those prices, one more vector of `m`, and the gradient is computed again, so that
the bound §3.3 promises is the bound of the returned point.

### C. The convexity check cannot be stopped as designed

§3.4 has the check look at the deadline after each column. RFC 081 since put the check behind
`Objective::check_convexity`, which has no way to be told to stop. Both items it goes through are
new in `0.34.0` and unpublished, so their signatures change, and no caller of a release breaks:

- `Objective::check_convexity` takes one more argument, `go_on: &mut dyn FnMut() -> bool`;
- the function `MetricScalar::semidefinite_check` returns takes it too.

A check told to stop answers `Err(SolverError::Cancelled)`; the kernel knows whether it was the token
or the deadline, and reports the second as `TimeLimit`. A custom objective's check may ignore the
argument, and then runs to its end. The device passes one that always says yes.

A cut check ends the solve there. The problem's own `validate`, which may assume convexity, and the
steps of `PerVariable` are not run, so their refusals are not reported then. This narrows §3.3's
"the input checks that are linear in the data come first". The steps of `PerVariable` cannot be
cut short.

### D. The tool solves twice (RFC 081 §6)

- **`--max-work` is for each solve**, as `max_iterations` and `projection_max_sweeps` are. A run can
  take twice the time of §3.7. One limit for the run was rejected: a first solve that uses it all up
  is exactly the case the second exists for.
- The second solve runs whenever the first ends not converged, whatever stopped it.
- **Where the second is stopped by the limit and so is not reported, the status line says it**:
  `a second solve, with a step per variable, stopped at the work limit; --max-work raises it`.
  Without this, the reader could not know that a larger limit may bring an answer.

### E. The device's bound

§3.6's formula is wrong now. Per iteration: two gradients' work (the step's, and the sizes the bound
takes); at most `4 × projection_max_sweeps + 128` readings of the rows; and, for a custom objective,
two gradients for each variable, not one. The rustdoc states it, and the counting test of §A holds the
device to it.

### Acceptance, beside §6

- The counting test, on both cluster kernels and the device, over: a sweep cap of 1; an empty system
  that is proved; held rows not met; and the refinement at every iteration.
- A solve stopped inside a projection has the bound that the prices of its last test give: with a
  `max_objective_gap` of zero, at a point that passes the test and still moves, it is the bound of a
  solve whose `max_iterations` is the count it completed.
- A deadline that passes during the check of a 4,096-variable matrix: the return time is reported.
- The worst shapes of §6 include many rows and many variables together, with a sweep cap of 1.
- §6's "the device's size baseline is unchanged" reads: the two pinned figures move by under 1%.

## 0.3 Amendment 3 — Amendment 2, checked before its handoff (2027-01-02)

**Approved 2027-01-02.** Asked to verify Amendment 2 against their philosophy, the owner's
instruction, the architect tried §A and §B in a copy of the cluster kernels.

**Tried.** 1,500 random constrained problems, with sweep caps from 1, empty systems, linear
objectives, both steps and `max_objective_gap`, each under some 300 work limits: 487,500 limited
solves, and 18,000 of box problems, their objective known as a quadratic and only through its
gradient. The loop never read more than it counted. A limited solve always returned the point of the
same number of iterations without a limit, never claimed more, never a bound below the true gap, and
no new error.

**Not tried:** any time, the deadline and the clock, a check told to stop, batches and the tool.

**Four changes.**

1. **A limit never changes what a solve finds.** A solve that reaches one is the solve without it,
   stopped: the same point after the same number of iterations, and `converged` or `infeasible` only
   where that solve finds it too. So **a refinement cut short has not passed**, in place of §B's "the
   test is then made with the prices as they are". Under §B's rule a lower limit could end
   `converged` where a higher one did not. The trial did not produce it, and nothing ruled it out.
2. §B's "before each gradient" contradicted its judging of a completed iteration, which needs the
   gradient at the new point. The limits are looked at before each iteration, each projection sweep,
   each refinement pass, and each gradient a custom objective's test asks for, and **not before the
   gradient of a completed iteration**.
3. In telemetry an item cut by the deadline would read only `not_converged`, where a timeout reads
   `cancelled` today: timeouts could no longer be counted. An item stopped by the deadline, and one
   not started, take the elapsed bucket `timeout_or_cancelled`.
4. **A count of work holds for one version.** The same file gives the same answer on every machine;
   a later release may count differently, and the documentation says so.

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
back, by a job written outside the crate. **Setting a limit can only tighten it**: of two, the
earlier deadline and the smaller work limit hold. A job may give its solve less than the batch gave
it, never more.

### 3.2 Work

Work is counted from the problem's size and from what ran, with `n` variables and `m` rows:

| step | units |
|---|---|
| one gradient, the test's included | `n·n + 10` |
| one pass over the rows: a projection sweep, a test of a point, a price refinement pass | `m·(2n + 16) + n + 10` |

A unit is about one multiply-and-add; a row costs some 16 more whatever its length. The count does not
look at how sparse a matrix is, or at what a custom objective does inside its gradient: it is a
measure that a caller can compute, not a timing. RFC 081's proof tests, at most about 30 in a
projection, are not counted.

**The limit bounds work, not time.** On the build host, under other load, a unit took 0.34 to 0.87 ns
over shapes from 1 to 2,000 variables and 0 to 1,000,000 rows. Numbers very near zero cost no more
there; some processors are many times slower on them, and a file can hold them. This was not
measured.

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
`converged`, however late. The input checks that are linear in the data come first and report their
errors whatever the limits. The semidefiniteness check can be cut short (§3.4): the solve then
reports `TimeLimit` with no iteration and the check as not done in `checked_scope`, so **nothing is
claimed about the problem, its convexity included**.

### 3.4 When the limits are looked at

Before each step of the table. **No step starts once the count has reached the work limit**, so where
a solve stops depends only on the problem, the config and the limit, and it passes the limit by less
than one step.

The clock is read before the first step, and then before the next step whenever 100,000 units have
run since it was last read. That does not depend on `cancellation_poll_interval`, which can be set
large. With no deadline set, the clock is never read.

**What cannot be cut short:** one call of a custom objective's gradient, and the input checks that
are linear in the data. RFC 081's semidefiniteness check is not linear, about `n³/6` once: it looks
at the token and the deadline after each column, which takes a form of the function in `loeres`, for
floats and for fixed point, that can be told to stop. The check is not counted as work.

So with a deadline a solve returns about one step and 100,000 units late, plus the report. In a
trial on seven shapes it was late by at most 0.06 ms, and by 0.8 ms with 100,000 rows.

### 3.5 Batches

`timeout` becomes the deadline of the context every job receives. It runs from the call: the async
wrapper fixes it before handing the batch to a thread.

- An item running at the deadline stops as in §3.3, and is `Finished` with a report whose
  termination is `TimeLimit`.
- An item that had not started is **`BatchItemOutcome::NotStarted`**, new, counted in
  `BatchSummary`. Today it reads `Cancelled`, though no one cancelled anything.
- Telemetry gains `OutcomeKind::NotStarted`, labelled `not_started`; `cancelled` no longer covers a
  timeout.
- RFC 082's `Finished` means **the solve returned a report**, which says how it ended.
- A gateway's own timeout still reads as `Cancelled`: the gateway has no report to give.
- A `ClusterJob` written outside the crate passes its context to the solve functions and is stopped
  the same way. One that does not look at it cannot be stopped, as with cancellation.

### 3.6 The device

No change and no added code. A device solve is already bounded by counts: in the units of §3.2, at
most

```text
max_iterations × (gradient + (projection_max_sweeps + 18) × pass)
```

for a quadratic, the 18 being RFC 081's tests and refinement; a custom objective's test can add one
gradient for each variable. The rustdoc of the device solves says so. The device has no clock, and a
second limit beside the counts would be two ways to say one thing.

### 3.7 The tool

`loeres [--max-work <N>] FILE`, with a default of `100_000_000_000`.

- On the build host that is **35 to 90 seconds of solving**, by the rates of §3.2. No box problem
  the tool accepts is cut short at its default iterations: the largest, 4,096 variables for 5,000
  iterations, is 8.4e10.
- **It is an option of the command, not a key of the file.** A limit protects the person who runs
  the tool, and a file must not be able to lift it.
- The report states it with the other settings: `max_work = 100000000000 (default)`.
- `status = 1 (not converged): stopped at the work limit, 100000000000, after 37 iteration(s);
  --max-work raises it`. Exit status `1`, as for the iteration cap. A value that is not a whole
  number of at least 1 is a usage error, exit `2`.
- With no iteration completed, no `x`, violation or bound is printed: there is no result to
  describe. The status line says that the first projection did not finish, where that is why.
- **The limit covers the solve, not what comes before it.** Reading and checking the file are bounded
  by the tool's size limits: 16 s in all today at 4,096 variables, the most it takes.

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
- The time for a given limit is measured again on the implementation, on the worst shapes of §3.2
  (one variable with many rows among them), and reported.
- A non-convex problem is refused when no deadline has passed, and with one claims nothing.
- A job that sets a later deadline than its batch's is still stopped at the batch's.
- With no limit set, every result equals the result before this slice, bit for bit, and the
  workspace benchmarks show no change beyond their noise.
- A cancelled solve still returns `Cancelled` when a limit has also passed.
- The device's size baseline is unchanged by this slice.

## 7. What was checked

Both findings, against the source and the built tool. After acceptance, the mechanism was tried in a
copy of the cluster constrained kernel, with a stop standing in for the report:

| | |
|---|---|
| cost, seven shapes, no limit and both limits out of reach | within 4% of the unchanged kernel, which is the noise here |
| results with no limit reached | the same bit for bit |
| deadline of 50 ms | seen 0.03 to 0.8 ms late |
| 1e9 units | 0.34 to 0.78 s |

**Not tried:** the reports, batches, telemetry, the interruptible check and the box kernel. One
processor, an AMD Ryzen 9 9950X. The programs are kept locally under
`.git-exclude/prototypes/rfc083/`, not published.
