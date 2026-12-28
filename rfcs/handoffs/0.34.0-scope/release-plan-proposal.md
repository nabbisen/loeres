# `0.34.0` — scope and release plan

**Architect, 2026-12-26. Status: authorized by the owner the same day. The test for `converged` in
§6.1 failed verification; the owner approved its replacement, in §8.1, the same day.**

## 1. Summary

**Theme: an answer you can check, from an API you cannot easily misread.**

`0.33.0` made the documents say what `converged` does not mean. It did not let anyone find out
whether a particular answer is right. With every setting at its default, the released binary still
prints `converged` and exits `0` for a plainly wrong one:

```toml
[problem]
lower = [0.0, 0.0]
upper = [100.0, 100.0]
quadratic_diag = [1e6, 1e-6]
center = [0.5, 50.0]
```

It returns `x = [0.5, 1e-10]`. The minimum is `[0.5, 50]`.

`0.34.0` closes that gap by **checking the returned point instead of trusting the iteration**, fixes
the safety faults found while looking, and gives the library one consistent shape.

## 2. The findings that define the scope

**Evidence:** *run* = reproduced by the architect with the published binary or a probe; *read* =
confirmed in source by the architect; *reported* = from one of two delegated audits of the published
crates, not re-checked.

### 2.1 A user is told something that is not so

| # | what happens | evidence |
|---|---|---|
| A1 | `converged`, exit `0`, for a wrong answer: variables on different scales (above), a small `step_scale`, or a linear program. | run |
| A2 | `ValidateAllInputs` does not check `Q`; `Q = -1` returns `Converged` at the maximum. | reported |
| A3 | A problem file can print a fake `status = 0 (converged)` block inside its own refusal, and raw terminal escapes can erase the word `refused`. | run |
| A4 | `1e-400` is read as `0`; the tool then advises removing the constraint the user wrote. | run |
| A5 | `timeout` does not stop a running solve: one reported batch with `100ms` took 62 s. | reported |
| A6 | `--help` and `--version` exit `0` when the output cannot be written. | run |
| A7 | The telemetry label `maxed` covers any solve over 1,000 iterations, converged or not. | read |
| A8 | `BatchItemOutcome::Solved` holds points that did not converge and points that break constraints. | reported |

### 2.2 The program can be made to misbehave

| # | what happens | evidence |
|---|---|---|
| B1 | `max_parallelism` creates that many threads, per batch; the audit saw 20,001 for 20,000. | read |
| B2 | A panic in an observer discards the whole finished batch. | read |
| B3 | A 7 KB file needs about a second per iteration, so about 85 minutes at the default 5,000 (extrapolated), with no progress output. | reported |
| B4 | A huge dimension panics in a constructor that returns `Result`; `solve_batch_async` panics outside a Tokio runtime. | reported |

The safety audit reported nothing critical or high.

### 2.3 The API costs a newcomer more than it should

| # | what happens | evidence |
|---|---|---|
| C1 | **Three problem descriptions.** The device box kernel, the cluster box kernel and the constrained kernels each take a different trait. Adding one inequality to a box solve is a rewrite. | read |
| C2 | `SolverError` and `ClusterError` implement neither `Display` nor `Error`, so `?` fails in an ordinary `main`. | read |
| C3 | Errors do not say which input: an infinite bound, a `NaN` cost and a bad start all read `NonFiniteInput`. | reported |
| C4 | The documented "no constraints" form, a zero-row matrix, is rejected by the dense backend. | read |
| C5 | No crate page has a code example, and the examples the READMEs point to are not in the published crates. | read |
| C6 | Configs have no defaults although the tool has them; batches run on one thread by default even with `parallel-rayon`. | read |
| C7 | Device kernels accept a zero tolerance that cluster kernels refuse; crate pages still narrate `v0.13.0`. | read |

## 3. The central design: check the answer

For a convex problem, the returned point and the multipliers the projection already computes give
**an upper bound on how far the objective is above the minimum**. It costs one pass over the data.
It does not depend on how the solve went: a stalled, capped or badly stepped solve still gets a true
bound.

The same multipliers, through their growth, can **prove that no point satisfies the constraints**.

Both were prototyped on a copy of the kernel's iteration, against exact rational solutions:

| measured | result |
|---|---|
| bound below the true error | never, in over 1,000 random problems |
| bound on good solves, tolerance `1e-10`, boxes of `±1` | at most about `4e-10` |
| the recorded linear-program failure | caught; the bound equals the true error |
| the units example in §1 | caught: bound `5e-3`, true error `1.25e-3` |
| infeasible systems proved | 257 of 258 random, 300 of 300 near-parallel |
| feasible systems "proved" infeasible | none in 942 |

For comparison, today's `infeasibility_evidence` flag is documented as catching 15% to 45% of weakly
infeasible systems and about 86% of strongly infeasible ones, and as sometimes wrong on feasible
ones.

**What the bound does not do.** These are limits of the method and must be stated wherever it is:

- It bounds the **objective**, not the distance to the best point. On a flat objective the point
  can be far off while the bound is honestly tiny.
- Over `f32` and `f64` it is computed in rounded arithmetic, so it needs a stated margin. Over
  `Q32` it can be rounded upward. RFC 081 settles both.
- It assumes `Q` is convex. On a non-convex `Q` it can certify a maximum (A2), so the design has to
  settle what happens when convexity was not checked.
- It cannot see what the constraint tolerance buys. A recorded case breaks a row by `1e-11` and
  lands `1` away from the exact answer; the bound does not notice.
- **It grows with the width of the box.** Where the point has stopped moving it is about tolerance
  times width. On 40 four-variable problems with a box of `±1e6`, every one needed further
  iterations to reach `1e-6`, up to 4,526. At `±1e9` with two constraints, 31 of 40 had not after 20,000.

The last limit is the design risk. A user who writes `±1e9` to mean "no bound" could be refused a
good answer. RFC 081 must measure that on realistic problems before it is accepted.

### 3.1 A check that refuses needs a way to succeed

On the units example, the bound alone turns a wrong `converged` into an honest `not converged`, and
leaves the user stuck. **Giving each variable its own step** solves it. Tested by rescaling each
variable by the square root of its diagonal entry in `Q`, on 20 problems of four variables, without
and again with two constraints. *Solved* means `converged` with the bound at most `1e-6`, within
5,000 iterations.

| units differ by | one step for all | a step per variable |
|---|---|---|
| nothing | 20 of 20; median 222 and 135 iterations | 20 of 20; median 134 and 78 |
| 100 or 10,000 | **0 of 20** | **20 of 20**; median 134 and 78 |

This is the favourable case: the difficulty in these problems came only from units. It will not help
where variables are strongly coupled. *Corrected after approval:* rescaling a **variable** leaves the
bound unchanged, but writing the **objective** in smaller units shrinks it, and a fixed threshold then
passes the wrong answer (§8).

## 4. Proposed content

| slice | design | content |
|---|---|---|
| S1 | none, lands first | **Safety fixes:** A3, A4, A6, A7, B1, B2, B4; the stale version narration in C7. |
| S2 | RFC 082 | **Errors:** `Error` and `Display`, naming the input at fault (C2, C3). |
| S3 | RFC 082 | **One problem description** for every kernel, with matching config and report shapes on device and cluster; zero rows accepted; one rule for zero tolerance; documented defaults; a truthful name for `Solved` (C1, C4, C6, C7, A8). |
| S4 | RFC 081 | **The per-variable check** (§8.1), which is what `converged` then means, and **the objective bound** reported on every solve (A1, A2). |
| S5 | RFC 081 | **Proof of infeasibility**, replacing the heuristic flag. |
| S6 | RFC 081 | **A step per variable** (§3.1): the tool's default when it chooses the step; opt-in in the library, so existing library results do not move. |
| S7 | RFC 083 | **Bounded time:** `timeout` checked inside a solve; a stated work limit in the tool (A5, B3). |
| S8 | RFC 081 | **The command-line report:** print the bound and the proof; name the entry when a negative diagonal refuses a file (RFC 081 Amendment 3). |
| S9 | none | **Documents:** a compiled example on each crate page; "which entry point"; convexity and finite-bound rules on the traits (C5). |
| S10 | none | **Before the cut:** a gate for the absence of `alloc`, and an independent reading of what the release promises. |

RFC 082 is designed first, because the fields RFC 081 adds belong in the new report types.

**Not in `0.34.0`:** accelerated iteration methods; equality constraints; new problem classes; a
sparsity-aware cluster kernel (its dense cost gets documented in S9). The smaller tooling items in
`scope-and-decision-points.md` §3 ride along only if a slice already touches the file.

## 5. Philosophy test

- **Clean.** One problem description where there were three. The heuristic flag is removed, not
  kept beside the proof.
- **Safe and secure.** A claim is made only about what was checked, which is RFC 078's rule
  carried to the result itself. A3, B1 and B2 are closed.
- **Robust.** The check holds when the iteration misbehaves, which is when it is needed.
- **Sophisticated.** A certificate at the cost of one pass, usable on a device: no allocation, and
  at most a buffer or two more in the workspace.
- **Not confused or misled.** `converged` and `infeasible` become statements a user can rely on,
  with their limits said beside them.

**Cost, stated plainly.** This is a larger release than `0.33.0` and it breaks most callers' code:
traits, configs, reports and errors all change. Below `1.0` that is what a minor is for, and doing
it in one release means a user migrates once.

## 6. Decisions for the owner

**6.1 What `converged` means.** *Replaced by §8.1.*
*Recommended:* **the objective is checked to be within a stated tolerance of the minimum**, and the
solve continues until that holds or the iteration cap is reached. *Cost:* breaking; more
iterations on wide boxes; some good answers reported `not converged`. *Condition:* if RFC 081's
measurement shows that happening often on realistic problems, I return with the alternative before
it is accepted.
*Alternative:* keep today's meaning and only report the bound. Nothing breaks, and a user who reads
only the status is still misled.

**6.2 An `infeasible` status.**
*Recommended:* add it, issued only with a proof; the tool keeps exit status `1` with its own label,
so scripts keep working.
*Alternative:* a new exit status `6`, clearer to scripts and a change to the documented set.

**6.3 One release or two.**
*Recommended:* one `0.34.0` as in §4.
*Alternative:* `0.34.0` with S1, S4, S5, S6 and S8, and `0.35.0` with the API shape. The wrong answers are
fixed sooner, and users migrate twice.

**6.4 A patch release for the safety faults first.**
*Recommended:* no. None is critical, and a patch needs a branch from the tag now that `main` reads
`0.34.0`. *Corrected after approval:* this said the exit status stays non-zero in A3 and A4. It does
for A3. For A4 it need not: `quadratic_diag = [1.0, 1e-400]` exits `0` (§8).
*Alternative:* `0.33.1` with S1 only.

**6.5 A step per variable.**
*Recommended:* include it (S6). Without it, the units mistake is only reported, not solved.
*Alternative:* leave it for later and document rescaling by hand. A smaller release.

## 7. Order and exit criteria

1. **Authorize** this plan.
2. **S1** goes to the development team at once.
3. **Design:** RFC 082, then 081, then 083. Each is accepted before its slices start.
4. **Implement** in the order S2 to S10, one reviewed slice at a time.
5. **Cut** when every slice is reviewed Go and the revision's `ci` runs and the release gate pass.
   This is the cut trigger already stated in `scope-and-decision-points.md`.

**Each slice's exit:** its finding's reproduction fails before and passes after, as a test; device
and cluster agree; no result changes on the existing corpus unless the slice names it.

No dates, per this project's calendar policy.

## 8. Authorization, and the verification the owner asked for

The owner approved the plan and all five recommendations on 2026-12-26, and asked that each be
checked against the project's philosophy. Each was attacked with prototypes (Python, on a copy of the
kernel's iteration) and with the published `0.33.0` binary.

| decision | verdict |
|---|---|
| 6.1 what `converged` means | **fails as written** |
| 6.2 an `infeasible` status | holds, with a rounding allowance |
| 6.3 one release | holds |
| 6.4 no patch release | holds |
| 6.5 a step per variable | holds, with a matching projection |

### 8.1 A fixed limit on the objective bound is the wrong test

The bound is in whatever units the objective was written in. The example of §1, written three ways
with the same right answer `[0.5, 50]`; the binary prints `converged` at `x2 = 1e-10` for all three:

| `quadratic_diag` | bound at that point | against a limit of `1e-6` |
|---|---|---|
| `[1e2, 1e-10]` | `5e-7` | **accepted: the wrong answer passes** |
| `[1e6, 1e-6]` | `5e-3` | refused |
| `[1e14, 1e2]` | `5e5` | refused |

It fails the other way too: on 40 well-conditioned problems with the objective multiplied by `1e8`,
it refused 27 correct answers.

**Adopted; the owner approved it on 2026-12-26.** `converged` means: **no variable could be moved by itself to a better value by
more than `tolerance`**, in that variable's own units, with the other variables and the constraint
prices held, and every priced constraint sits at its limit. The bound is still computed and reported,
and a caller may require a largest bound as well.

| 40 problems each | today's rule | bound `<= 1e-6` | per variable |
|---|---|---|---|
| well conditioned, objective x `1e-8`, `1`, `1e8` | 120 right | 93 right | 120 right |
| step 100 times too small | **40 wrong** | 12 right, 0 wrong | 8 right, 0 wrong |

*Right* and *wrong* count `converged` verdicts against exact solutions. The prototype took the prices
from the projection and did not test that priced constraints sit at their limits; RFC 081 must. On
linear programs it also needs an allowance for rounding, without which it refused 7 of 17 correct
answers.

**It is not a proof of distance, and neither is the bound.** With
`quadratic = [1, 0.999999999999, 0.999999999999, 1]`, `linear = [-3e-12, 3e-12]` and a box of `±5`,
the binary stops after one iteration at about `[0, 0]`; the minimum is `[3, -3]`. The objective
differs by `9e-12`, and both tests accept the point. Where variables nearly cancel, the objective is
settled and the point is not. That must be said wherever `converged` is described.

### 8.2 `infeasible` needs an allowance that scales

On 20,000 systems per case built to be feasible or infeasible only by rounding, checked in exact
arithmetic: with no allowance the test "proved" up to 6,014 falsely; with a fixed `1e-10` still up to
5,981, at coefficients near `1e8`; with an allowance proportional to the sizes of the numbers summed,
none. Detection stays high: 166 of 167 random and 200 of 200 near-parallel systems. What the
allowance gives up are systems infeasible only by rounding, which then read `not converged`.
RFC 081 derives the allowance. The message says *no point within your bounds satisfies the
constraints*, because the proof depends on the box.

### 8.3 A step per variable needs the projection to match

- With a step per variable and today's projection, 28 of 29 solves stopped at a **wrong point**. The
  projection must be weighted by the same steps. RFC 081 treats the two as one change.
- `1/(n * Q_jj)` is a safe step for every convex `Q`, needs no square root, and so works on a device.
  It is slower than a row-sum rule that does need one (median 258 against 159 iterations on equal
  units), and more so as `n` grows. A variable with `Q_jj = 0` needs its own rule.
- It does not cure coupling: with units `1,000` apart and correlation `0.99`, about 7,000 iterations
  were needed, above the default `5,000`. The result reads `not converged`, which is honest.

### 8.4 One release, and no patch

6.3 holds: users migrate once, and the safety fixes land first. 6.4 holds: each fault needs a crafted
or absurd input; none runs code or damages data. The underflow case in §6.4 is as wrong with `1e-300`,
which is a representable number and is A1 itself: a patch would not cure it.

One finding is added: the device workspaces' `diagnostic()` is reported to be always empty. RFC 082
decides it.
