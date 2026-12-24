# RFC 079: The Command Line Says What Happened

**Status.** Implemented (v0.33.0). Design frozen 2026-12-24. Amendments 1 and 2 were made while Accepted, under
RFC 000's in-place-amendment rule.

**Design approval.** The project owner accepted this RFC on 2026-12-24 (*"Yes. Accepted. Verify
carefully it matches my fundamental philosophy."*). That verification, run against the built binary,
failed parts of the accepted text, which Amendment 1 corrects. The owner had not seen Amendment 1 when
accepting, and approved it the same day (*"Yes. Approved."*), including the 8 MiB file limit and the
new status lines. The test is
`rfcs/handoffs/079-the-command-line-says-what-happened/philosophy-test.md`.

**Author.** Architect, 2026-12-24.
**Governing scoping.** `rfcs/handoffs/0.33.0-scope/release-plan-proposal.md`, slice S4, authorized by
the project owner on 2026-12-23.
**Amends.** RFC 064 (the door's messages and limits) and RFC 073 (its printed format).

## 0.1 Amendment 1 — what running it showed (2026-12-24)

The body below is the amended design. **Changes to what was accepted:**

1. **§3.4: the file limit is 8 MiB, not 64.** Reading a file takes about 105 times its size in
   memory, so 64 MiB could take nearly 7 GiB. The `m × n` limit is removed: every coefficient is
   written in the file, so the file limit bounds it.
2. **§3.1, §3.3: the status lines.** Status `0` says on its own line that it is not proof of a
   minimum. The label `converged, but refused`, which the accepted text missed, would have sat beside
   `converged`; it and the stopped-but-failing case are now `not accepted`.
3. **§3.1: status `0` also requires that no projection was cut off**, which the text omitted.

**Added, found by running it:**

4. **§3.8, a regression on `main`:** an overflow during a solve prints a bare `overflow` (U8). The
   kernels have reported `Overflow` there since RFC 077, and the door had no sentence for it.
5. **§3.7: nothing told a user what is minimized** (U9).
6. **§3.9: Rust names in messages** (U10).
7. **§6: the third exit criterion was false.** A file with two faults can change exit status.

## 0.2 Amendment 2 — the reading figure was too low (2026-12-24)

Amendment 1 said reading takes up to about 105 times the file's size. Only files of numbers had been
measured. Long dotted keys take about 360 times: **2.9 GiB for an 8 MiB file** (review 219). §3.4 is
corrected. The design is unchanged: the limit bounds memory, at a higher figure. No problem file
someone would write is near it.

## 1. Summary

The command line is where a stranger meets this project. Several places leave them with a wrong
belief, or with nothing to act on. One rule for all of them:

> **What is printed is true of this run, in the words of the file the user wrote.**

## 2. The defects

In `0.32.1` unless noted. "Run" means run by the architect on this tree.

| | what happens | evidence |
|---|---|---|
| U1 | A value of `3e-7` prints as `x = [0.000000]`, and one of `1e308` as some 300 digits. | run |
| U2 | An infeasible problem that stopped after 1 iteration is told that the outer loop did not stabilize within `max_iterations` = 5000. | run |
| U3 | A sugar-form file of about 500 KB asks for 20 GB and the process aborts, with exit status `134`. | run, memory capped |
| U4 | `--help` and the crate README do not say how to write a problem file. | run |
| U5s | A shape error says `length 3 does not match the expected 4`, not where the 4 comes from. | run |
| U6 | A `NaN` off the diagonal of `quadratic` is refused as *not symmetric* (review 218). | run |
| U7 | **With default settings, `status = 0 (solved)` is printed 100 away from the minimum.** | run |
| U8 | On `main` only: an overflow in the box correction prints `refused (an unrepresentable precision): overflow`. | run |
| U9 | Neither the book, the README nor `--help` of the door says that it minimizes `½xᵀQx + cᵀx`. | read |
| U10 | Messages name `u32`, `suggested_step_scale` and `clamp`. | `u32` run, the others read |

U7 in full: `quadratic_diag = [1, 1e-12]`, `center = [0, 100]`, bounds `±1000`. The minimum is
`(0, 100)`. The first step moves `1e-10`, which meets the default `tolerance`, and the output is
`x = [0.000000, 0.000000]`, `status = 0 (solved)`.

## 3. Design

### 3.1 `converged`, not `solved` (U7)

```text
status = 0 (converged): the point stopped moving; this does not prove it is the minimum
```

Status `0` is what was checked: the last step moved within `tolerance`, every constraint holds within
`projection_tolerance`, and **no projection was cut off** by `projection_max_sweeps` (RFC 064, kept).
The book and `--help` add that on a badly scaled problem the point can stop moving far from the
minimum. The exit number stays `0`. The criterion itself is `0.34.0`'s work.

### 3.2 Numbers are printed in full (U1)

`x` and `initial` use the rule every other number already uses (RFC 072): the shortest text that
reads back as the same value, in exponent form outside `1e-4 ..= 1e6`. Nothing is rounded to zero.
The book's example changes from `x = [0.500000, 0.000000]` to `x = [0.49999999997089617, 0]`.

### 3.3 The status `1` line names what stopped the run (U2)

The report already says why the loop ended (`termination`), so this is a change of wording only.
Status `1` has two labels:

| label | when | the line begins |
|---|---|---|
| `not converged` | the iteration cap was reached (`IterationCap`) | `the point was still moving after [config].max_iterations = N iterations` |
| `not accepted` | the point stopped, and a check failed | `the point stopped moving after K iteration(s), but` |

Each then lists every check that failed:

- a violated constraint, with the amount and `projection_tolerance`, adding that no setting helps if
  the constraints admit no point;
- projections cut off, with their number and `projection_max_sweeps`.

**`max_iterations` is not mentioned under `not accepted`**: raising it changes nothing.

### 3.4 A stated size limit (U3)

| | limit |
|---|---|
| variables, `n` | 4096 |
| the problem file | 8 MiB (8,388,608 bytes) |

Each is checked before anything is allocated from it: the file is read through a bounded reader, and
`n` is checked before the sugar form builds `n × n`. A file over a limit is status `3`, naming the
limit, the file's figure, and the library as the way to solve it. The limits are the door's, not the
library's.

A dense `quadratic` reaches the file limit first: at about 800 variables with numbers of 12 bytes,
and 2000 with one-digit ones. Larger dense problems are the library's.

Measured, release build. Reading a file of numbers takes about 105 times its size, so under 850 MiB
at the limit; the worst shape tried, long dotted keys, takes 2.9 GiB. An unconstrained problem takes 259 MiB and 16 s at `n = 4096`. **These bound memory, not
time**, which also depends on `max_iterations` and `projection_max_sweeps`.

### 3.5 A shape error says where the number comes from (U5s)

`` `quadratic` has 3 entries and needs 4: n × n, where n = 2 is the length of `lower` `` — and
likewise for every length the door checks.

### 3.6 Finiteness is judged first (U6)

Keys, types and shapes are checked first, as today. Then every number is checked finite, before any
test of what the values are: bounds in order, symmetry, definiteness. A non-finite entry is named as
that, with status `4`.

### 3.7 `--help` is enough to write a file (U4, U9)

`--help` states what is solved:

> minimize `½ xᵀQx + cᵀx` subject to `lower ≤ x ≤ upper` and, if given,
> `constraint_matrix · x ≤ constraint_rhs`. With `quadratic_diag` and `center`, minimize
> `½ Σ quadratic_diag[i] · (x[i] − center[i])²`. `Q` must be symmetric positive semidefinite, and
> every bound finite.

Then a complete problem file that solves, one line for each key of `[problem]` and `[config]`, and
the exit statuses. `-h` stays short. The book and the README carry the same statement and file. A
test runs the example taken from `--help`, finds status `0`, and finds every key named.

### 3.8 No refusal is a bare code (U8)

An `Overflow` during a solve, with no cause in the setup, gets the sentence a non-finite value during
a solve already gets. Any error left without a sentence says that it is a bug in this project and asks
for the file. A test covers the file that found U8, and another every error code the door can receive.

### 3.9 No Rust names (U10)

A step size the door computed is `(computed from the problem; set [config].step_scale to choose your
own)`. The default start is `0, moved inside [lower, upper]`. A count out of range says `must be a
whole number from 1 to 4294967295`.

## 4. What changes for a user

`0.33.0`, each in the changelog:

1. The status `0` line says `converged`, and what that does not prove. A script matching `solved`
   changes; the exit status does not.
2. `x` and `initial` print in full.
3. The status `1` label `converged, but refused` is now `not accepted`, as is a run that stopped and
   failed a check. Other message texts change.
4. A problem over the limits of §3.4 is refused.
5. A file with a non-finite entry, which is also refused for what its values are, is refused for the
   entry, with status `4`.

## 5. Alternatives

- **U7, keep `solved` and document it.** No output changes, and the word goes on claiming what was
  not checked.
- **U7, say it only in the book.** A shorter line, and a user who reads output and not books is left
  believing it.
- **U1, round to 10 significant digits.** `x = [0.5, 0]` reads better. It is a second number rule,
  and rounds what a script reads.
- **U3, a 16 MiB file.** Twice the room, and 1.7 GiB to read it.
- **U3, refuse only when allocation fails.** No chosen number, and the operating system can grant the
  memory and then kill the process, with no status.
- **U4, a `loeres --example` command.** Convenient, and a second surface to keep true.

## 6. Exit criteria

1. Each row of §2 has a test that fails before and passes after; U3's are at each limit and one past.
2. `docs/src/cli.md`, the README and `--help` agree with the binary, and the existing gates assert it.
3. Exit statuses change only for a file over a limit, and for a file that has a non-finite entry and
   is also refused for what its values are.
4. The conformance corpus and float baseline are unchanged: nothing here touches a kernel.

## 7. Out of scope

A machine-readable format (RFC 073), a time limit, reading from standard input, the convergence
criterion, and the library's API.
