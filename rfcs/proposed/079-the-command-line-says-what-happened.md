# RFC 079: The Command Line Says What Happened

**Status.** Proposed.
**Author.** Architect, 2026-12-24.
**Governing scoping.** `rfcs/handoffs/0.33.0-scope/release-plan-proposal.md`, slice S4, authorized by
the project owner on 2026-12-23.
**Amends.** RFC 064 (the door's messages and limits) and RFC 073 (its printed format).

## 1. Summary

The command line is where a stranger meets this project. Seven places leave them with a wrong
belief, or with nothing to act on. One rule for all of them:

> **What is printed is true of this run, in the words of the file the user wrote.**

## 2. The defects

All are in `0.32.1` unless noted. "Run" means run on this tree by the architect.

| | what happens | evidence |
|---|---|---|
| U1 | A value of `3e-7` prints as `x = [0.000000]`. | run |
| U2 | An infeasible problem that stopped after 1 iteration is told that the outer loop did not stabilize within `max_iterations` = 5000. | run |
| U3 | A sugar-form file of about 500 KB asks for 20 GB and the process aborts, outside the six documented statuses. | read |
| U4 | `--help` and the crate README do not say how to write a problem file. | read |
| U5s | A shape error says `length 3 does not match the expected 4`, not where the 4 comes from. | read |
| U6 | A `NaN` off the diagonal of `quadratic` is refused as *not symmetric* (review 218). | read |
| U7 | **With default settings, `status = 0 (solved)` is printed 100 away from the minimum.** | run |

U7 in full: `quadratic_diag = [1, 1e-12]`, `center = [0, 100]`, bounds `±1000`. The minimum is
`(0, 100)`. The first step moves `1e-10`, which meets the default `tolerance`, and the output is
`x = [0.000000, 0.000000]`, `status = 0 (solved)`.

## 3. Design

### 3.1 `converged`, not `solved` (U7)

Status `0` is labelled **`converged`**. It is what was checked: the point stopped moving within
`tolerance`, satisfies every constraint within `projection_tolerance`, and the last projection
finished. The book's status table and `--help` add one sentence:

> `converged` is not a proof that the point is the minimum. On a badly scaled problem the point can
> stop moving far from it.

The exit number stays `0`. The criterion itself is `0.34.0`'s work.

### 3.2 Numbers are printed in full (U1)

`x` and `initial` use the rule every other number already uses (RFC 072): the shortest text that
reads back as the same value, in exponent form outside `1e-4 ..= 1e6`. Nothing is rounded to zero.
The book's example changes from `x = [0.500000, 0.000000]` to `x = [0.49999999997089617, 0]`.

### 3.3 The status line names what stopped the run (U2)

The report already says why the loop ended, so this is a change of wording only.

- **The iteration cap** (`IterationCap`): the point was still moving after `max_iterations`.
- **The point stopped** (`NoProgress`): `the point stopped moving after K iteration(s), but is not
  accepted:` followed by what failed, the constraint violation, the sweep cap on the last
  projection, or both. **`max_iterations` is not mentioned**: raising it changes nothing. Where a
  constraint is violated it adds that no setting helps if the constraints admit no point.

### 3.4 A stated size limit (U3)

| | limit |
|---|---|
| variables, `n` | 4096 |
| constraint coefficients, `m × n` | 16,777,216 |
| the problem file | 64 MiB |

Each is checked before anything is allocated from it. A file over a limit is status `3`, naming the
limit, the file's figure, and the library as the way to solve it. The limits are the door's, not the
library's.

Measured on this tree, unconstrained, release build: `n = 4096` takes 16 s and 259 MiB, `n = 2048`
takes 1.6 s and 67 MiB. They bound memory. Time also depends on `max_iterations` and
`projection_max_sweeps`, and no limit here bounds it.

### 3.5 A shape error says where the number comes from (U5s)

`` `quadratic` has 3 entries and needs 4: n × n, where n = 2 is the length of `lower` `` — and
likewise for every length the door checks.

### 3.6 Finiteness is judged first (U6)

Every number in the file is checked finite before anything else judges the data. A non-finite entry
is always named as that, with status `4` as before.

### 3.7 `--help` is enough to write a file (U4)

`--help` ends with a complete problem file that solves, one line for each key of `[problem]` and
`[config]`, and the exit statuses. `-h` stays short. The README carries the same file. A test runs the
example taken from `--help` and finds status `0`, and finds every key named.

## 4. What changes for a user

`0.33.0`, each in the changelog:

1. The status `0` line says `converged`, not `solved`. A script matching the word changes; the exit
   status does not.
2. `x` and `initial` print in full.
3. The text of status `1` and of shape errors changes.
4. A problem over the limits of §3.4 is refused.

## 5. Alternatives

- **U7, keep `solved` and document it.** No output changes, and the word goes on claiming what was
  not checked.
- **U1, round to 10 significant digits.** `x = [0.5, 0]` reads better. It is a second number rule,
  and rounds what a script reads.
- **U3, refuse only when allocation fails.** No chosen number, and the operating system can grant the
  memory and then kill the process, with no status.
- **U4, a `loeres --example` command.** Convenient, and a second surface to keep true.

## 6. Exit criteria

1. Each row of §2 has a test that fails before and passes after; U3's are at each limit and one past.
2. `docs/src/cli.md`, the README and `--help` agree with the binary, and the existing gates assert it.
3. No exit status changes for any file accepted or refused today, except files over the limits.
4. The conformance corpus and float baseline are unchanged: nothing here touches a kernel.

## 7. Out of scope

A machine-readable format (RFC 073), a time limit, reading from standard input, the convergence
criterion, and the library's API.
