# Command-Line Door

This is the door RFC 064 built: a binary that reads a problem file, solves
it, and prints the answer and every setting it used. It is the first chapter
a stranger meets, because it is the first one that needs no Rust and no
clone of this repository.

## 1. Install

```sh
cargo install loeres-cli
```

The crate is `loeres-cli`; the binary it installs is named `loeres`. You type
the project's name, not `-cli`.

`loeres --version` prints the version you installed. `loeres --help` prints what
is solved, a problem file that solves and the exit statuses.

## 2. Write a problem file

The door solves one kind of problem:

minimize `½ xᵀQx + cᵀx` subject to `lower ≤ x ≤ upper` and, if given,
`constraint_matrix · x ≤ constraint_rhs`. With `quadratic_diag` and `center`,
minimize `½ Σ quadratic_diag[i] · (x[i] − center[i])²`. `Q` must be symmetric
positive semidefinite, and every bound finite.

The file is two TOML tables, and nothing else at the top level. This one
solves, and names every key; `loeres --help` prints the same statement and the
same file:

```toml
[problem]
lower = [0.0, 0.0]                # one entry per variable: n is this length
upper = [1.0, 1.0]
quadratic = [3.0, 1.0, 1.0, 2.0]  # Q, n x n entries, row by row
linear = [-1.5, 0.0]              # c
# quadratic_diag = [3.0, 2.0]     # instead of quadratic and linear,
# center = [0.5, 0.0]             # these two together
constraint_matrix = [1.0, 1.0]    # optional, m x n entries, row by row
constraint_rhs = [10.0]           # its m entries
# initial = [0.0, 0.0]            # optional: where to start

[config]                          # optional, and so is each key
max_iterations = 5000
tolerance = 1e-10
# step_scale = 0.25               # computed from the problem if absent
projection_max_sweeps = 100000
projection_tolerance = 1e-10
```

- `lower`, `upper` — required, equal length. That length is `n`, the number
  of variables: there is no separate `dimension` key. Both empty is a file
  describing no variables at all, refused rather than answered (status
  `3`; see §5):
  - `[problem]` describes zero variables, so there is nothing to solve

  Every `lower[i]` must be no greater than the matching `upper[i]`; a file
  that violates this is refused rather than answered too (status `3`; see
  §5):
  - `lower` is greater than `upper` for at least one variable, so the box
    this file describes contains no point at all — a transposed pair of
    bound arrays is the commonest cause

  This also names the first `i` whose `lower[i]` and `upper[i]` disagree,
  with both values, because an array is not something you can eyeball for
  the one entry that is wrong.
- The objective is written one of two ways, never both:
  - the general form, `quadratic` (`Q`, flat row-major, `n²` entries) with
    `linear` (`c`, `n` entries); or
  - the sugar form, `quadratic_diag` (`n` entries) with `center` (`n`
    entries), under the translation `Q = diag(quadratic_diag)`,
    `c = -(quadratic_diag ⊙ center)`.

  The sugar form's derived linear term can be unrepresentable even when
  `quadratic_diag` and `center` are themselves both finite — their product
  can overflow. This is refused differently from a plain non-finite value
  (below), because nothing in the file itself is non-finite (status `4`;
  see §5):
  - every value in this file is finite, but the linear term this door
    derives from them is not: `c = -(quadratic_diag ⊙ center)` overflowed,
    so the problem cannot be represented even though the file can
- `constraint_matrix` with `constraint_rhs` — both or neither. `m`, the
  number of linear inequalities, is `constraint_rhs`'s length; there is no
  separate `constraints` key. Every row must constrain something: a row
  that is all zero is refused rather than answered (status `3`; see §5):
  - a row of `constraint_matrix` is all zeros, and this door's projection
    needs every row to have a direction; a row that constrains nothing is
    removed rather than written as zeros

  This also names the row's index. A row can also be unrepresentable
  without being all zero, if its entries' squares sum past what a number
  can hold (status `4`; see §5):
  - every value in this file is finite, but the squared norm of one
    `constraint_matrix` row is not: its entries' squares sum past what a
    number can hold, so the projection cannot use that row

  This also names the row's index. The opposite fault is a row that is not
  zero and is so small that the sum of its squares is below the smallest
  normal number (status `4`):
  - every value in this file is finite, but one `constraint_matrix` row is so
    small that the sum of its entries' squares rounds to zero or loses its
    digits, so the projection cannot use that row; multiply the row and its
    `constraint_rhs` entry by the same large number, which leaves the
    constraint as it is

  This also names the row's index.
- `quadratic` (and, by construction, the sugar form's `Q = diag(quadratic_diag)`)
  must describe a symmetric, positive semidefinite `Q` — the class this
  project solves. A file that fails the check is refused rather than answered
  (status `3`; see §5), with whichever of these two details applies:
  - `quadratic` is not symmetric, and this project solves only problems where
    it is — a transposition typo, or a row and a column swapped, is the
    commonest cause
  - `quadratic` (or `quadratic_diag`) is not positive semidefinite, and this
    project solves only problems where it is — outside that class a solve can
    stop at a point that is not a minimum and report it as converged;
    a single sign error is the commonest cause

  The first of the two also names the first `(row, col)` whose two entries
  disagree, because a flat row-major array is not something you can eyeball.
  The second check has a tolerance: a `Q` indefinite by less than it passes,
  and can be `converged` far from its minimum. The tolerance does not cover the
  diagonal: an entry there below zero is refused however small, and where it is
  rounding noise the fix is to write `0`.

  Even a symmetric, positive semidefinite `quadratic` can be unrepresentable
  in two further ways, both involving the step size this door suggests when
  `[config].step_scale` is absent (status `4`; see §5):
  - every value in this file is finite, but the curvature bound this door
    derives from `quadratic` is not: one row's sum of absolute values
    overflows, so no step size can be derived from it
  - every value in this file is finite, but `quadratic`'s curvature is so
    small that the step this door would suggest — `1` divided by that
    curvature bound — is not representable; supply `step_scale` in
    `[config]`

  Supplying `step_scale` yourself avoids both: this door never derives
  `quadratic`'s curvature bound when the file already states a step.
- `initial` — optional. Its default is `0`, moved inside `[lower, upper]`
  for each variable. The default need not satisfy
  `constraint_matrix · x ≤ constraint_rhs`; the solve's projection is what
  makes an infeasible start feasible.

Every number in `[problem]`, and in `[config]`'s three floating-point keys
(`tolerance`, `projection_tolerance`, `step_scale`), must be finite. A file
with a non-finite value anywhere is refused rather than answered (status
`4`; see §5). This is judged right after the keys, types and lengths, before
any test of what the values are — bounds in order, symmetry, a count of zero
— so a file with both faults is refused for the entry:

- this project solves only problems whose data is finite, and a value in
  this file is not

This also names the offending key, in the file's own vocabulary (`lower`,
`upper`, `quadratic`, `quadratic_diag`, `center`, `linear`, `initial`,
`constraint_matrix`, `constraint_rhs`, or a `[config]` key) — never the
kernel's, so a file written with `quadratic_diag` and `center` is never
told about `quadratic` or `linear` — and, for an array, the first
offending index.

Even a file where every one of those numbers is finite, and so is
everything this door derives from them, can still be refused: a badly
scaled problem can make a value computed **during** the solve itself
overflow, which this door refuses rather than let run to a meaningless
answer (status `4`; see §5):

- every value in this file is finite, and so is everything this door
  derives from it, but a value computed during the solve is not: this
  problem's numbers are too large for this door's arithmetic to carry
  through an iteration — scale the problem down, or narrow `lower` and
  `upper`

This one names no key and no index: the solve's own iteration state is
gone by the time it refuses, so there is nothing left to point at beyond
the file as a whole. Scaling the problem — the variables, the bounds, or
both — is the fix, not a different key.

A number this door cannot hold as written is refused, not changed (status `3`),
naming the key and, in an array, the index: a float that is not written as zero
but would be read as `0`, such as `1e-400`, and an integer that `f64` cannot
hold exactly, such as `9007199254740993`.

An unknown key is refused, by name, rather than silently ignored. A file
that looks like a conformance fixture (carrying `[expected]`, `fixture_id`,
`fixture_contract` or `conformance_groups`) is refused by name too, rather
than parsed as an ordinary problem.

### Size limits

| limit | value |
|---|---|
| variables, `n` | `4096` |
| the problem file | `8388608` bytes (8 MiB) |

Each is checked before anything is allocated from it. A file over a limit is
refused (status `3`; see §5), naming the limit and the file's figure:

- this door reads at most 8388608 bytes (8 MiB); solve a larger problem with
  the `loeres` library
- this door takes at most 4096; solve a larger problem with the `loeres`
  library

These are the door's limits, not the library's. A dense `quadratic` reaches
the file limit first: at about 800 variables with numbers of 12 bytes, and
about 2000 with one-digit ones. The limits bound memory, not time, which also
depends on `max_iterations` and `projection_max_sweeps`.

## 3. Solve it

```sh
loeres problem.toml
```

prints every setting used, including where `step_scale` came from, and the
solution:

```text
step_scale = 0.25 (computed from the problem; set `[config].step_scale` to choose your own)
max_iterations = 5000
tolerance = 1e-10
projection_max_sweeps = 100000
projection_tolerance = 1e-10
max_work = 100000000000 (default)
initial = [0, 0] (from the default: 0, moved inside [lower, upper])
max_constraint_violation = 0
x = [0.49999999997089617, 0]
iterations_executed = 17
status = 0 (converged): no single variable is more than the tolerance from its best value, the others held; this does not bound the distance to the best point
```

`max_constraint_violation` is printed on every run that returns a point, success included. It is how
far the answer breaks the constraints you wrote, in each row's own units, as
computed in `f64`: a violation that is small beside a row's terms can round away.
With `x₁ + x₂ <= 1e9` at `(1e9, 1e-8)` it prints `0`.

**A problem with no answer.** Where the door holds a proof that no point within your bounds meets
your constraints, it says so, and prints the proof:

```text
status = 1 (infeasible): no point within your bounds meets the constraints within `[config].projection_tolerance`
infeasibility_weights = [...]
```

There is no `x` and no `max_constraint_violation`: there is no point to report. The weights are one
for each constraint, none negative. Multiply each constraint `a·x <= b` by its weight and add them:
over every point within your bounds, the left side of the sum stays above the right side by more
than `projection_tolerance` times the sum of the weights. You can check that with the numbers in your
file.

**Not every problem with no answer is proved to have none.** One that is not reads status `1` as
`not accepted` or `not converged`, with a `max_constraint_violation` above zero, and that is not a
statement that an answer exists. Give real bounds: bounds far wider than your values, such as `±1e9`
meaning no bound, hide small contradictions.

## 4. `[config]`, and its defaults

`[config]` is optional, and every key in it is optional. Each default below
is this door's own claim, sourced from the corpus, not invented. The library's
`ConstrainedConfig` has no `Default` impl: its `new` takes the step and both
tolerances, and fills in the same two caps:

| key | default |
|---|---|
| `max_iterations` | `5000` |
| `tolerance` | `1e-10` |
| `projection_max_sweeps` | `100000` |
| `projection_tolerance` | `1e-10` |
| `step_scale` | not a number: computed from the problem |

Each of these five keys also carries a range this door enforces, refusing a
file outside it (status `3`; see §5) rather than running a solve that
cannot converge or can diverge: `max_iterations` must be at
least `1`; `projection_max_sweeps` must be at least `1`; `tolerance` must
be greater than `0`; `projection_tolerance` must be greater than `0`;
`step_scale`, when given in `[config]`, must be greater than `0` and
small enough that `step_scale` times `quadratic`'s largest diagonal entry
stays under `2` (RFC 032) — a `step_scale` that is positive but too large
for the problem's own curvature is refused, the same as one that is zero
or negative. (A non-finite `tolerance`, `projection_tolerance` or
`step_scale` is refused differently; see §5. `max_iterations` and
`projection_max_sweeps` are integers, so a non-finite value in either is
refused as a type error instead, by this door's own reader.) Each refusal
names what is wrong:

- `` `[config].max_iterations` is `0`, so the solve is asked to stop before
  it takes a step; omit the key for this door's default of `5000` ``
- `` `[config].projection_max_sweeps` is `0`, so each projection is asked
  to stop before it takes a sweep; omit the key for this door's default of
  `100000` ``
- `` `[config].tolerance` is not positive, and a convergence test against a
  non-positive tolerance can never be met; omit the key for this door's
  default of `1e-10` ``
- `` `[config].projection_tolerance` is not positive, and a projection is
  converged only when the iterate's change, the multipliers' change, and
  the terminal constraint violation are all within it in the same sweep;
  omit the key for this door's default of `1e-10` ``
- `` `[config].step_scale` is not positive, and a step of zero or less
  cannot make progress; omit the key to let this door compute one from the
  problem ``
- `` `[config].step_scale` is at or above `2` divided by the largest
  diagonal entry of `quadratic` (or `quadratic_diag`). A step that large can
  diverge, so this door refuses it, even where a bound would have held it
  (RFC 032); omit the key to let this door compute one from the problem ``

  This last one also names `step_scale` and `quadratic`'s largest diagonal
  entry, raw — the two numbers a reader needs to decide which one to
  change, not their product.

`step_scale` is a convergence knob a newcomer has no basis to choose. When
it is absent, the door computes one from `quadratic` and prints the number
together with the fact that it was computed, not supplied. If your
objective has no curvature, the door refuses rather than guess a step,
naming what is wrong: this objective has no curvature (`quadratic` or
`quadratic_diag` is all zero), so there is no safe step to suggest; supply
`step_scale` in `[config]`.

**A second solve can follow.** One step for all has to suit the stiffest variable, so variables
written in different units can fail to converge. Without `step_scale`, where the solve ends
`not converged` or `not accepted`, the door solves the file once more, from the same starting point,
with the same limits and tolerances, with a step for each variable computed from the problem. The
second solve is reported only where it is `converged` or `infeasible`: every line is then its own,
and in place of the `step_scale` line is

```text
step = per variable (computed from the problem; one step for all did not converge)
```

Otherwise the first solve is reported, and an error from the second is not shown. Each of the two
has its own `max_iterations` and `projection_max_sweeps`, so a run can take as long as two solves at
those limits, and far longer than the first alone where the first gave up early. Stating
`step_scale` means there is one solve, with that step.

**A default is legitimate only because of this rule:** status `0` requires that
the point returned passes the test of §5, with every constraint, as computed,
within `projection_tolerance`. A `projection_max_sweeps` too small for the
problem cannot make a point pass that does not; the status line says how many
projections were cut off.

**The work limit.** `loeres --max-work <N> problem.toml` stops a solve after `N` units of work, a
whole number of at least `1`; without it the limit is `100000000000`. A unit is about one entry of
`Q` or `A` read, so the same file stops at the same place on every machine, though what a unit counts
may change between releases. It is an option of the command and no key of the file, and it is for each
solve: a second solve has the whole of it. A solve it stops says so:

```text
status = 1 (not converged): stopped at the work limit, 7, after 0 iteration(s), the first projection unfinished; --max-work raises it
```

With no iteration completed there is no `x` and no `max_constraint_violation` to print. Where the
second solve is the one stopped, the first is reported, and its status line ends
`a second solve, with a step per variable, stopped at the work limit; --max-work raises it`.

## 5. Exit statuses

| status | meaning | decided by |
|---|---|---|
| `0` | converged: the point passed the test below | the solve |
| `1` | not converged, not accepted, or infeasible — a first-class answer, not a failure of the tool | the solve |
| `2` | usage — the command line itself was wrong, or `FILE` names no file | the argument parser, or this binary for a missing `FILE` |
| `3` | out of scope | the error's classification |
| `4` | unrepresentable precision | the error's classification |
| `5` | operational | the error's classification |

Status `0` is what was tested, and no more. Every constraint, as computed,
holds within `projection_tolerance`, and no single variable is more than
`tolerance` from its best value, the others held. A constraint counts as at its
limit when it is within `projection_tolerance + tolerance ×` its smallest
non-zero coefficient (in size) of it, and the test weighs how hard it pushes.

`projection_tolerance` bounds how far a constraint may be broken, and how far
short of its limit one that the projection holds may stop. It is absolute, in the
units of the row: where values are near `1e4` or more, raise it and `tolerance`.
Constraints close to parallel (within about 1%) are slow to project, and such a
problem mostly ends without converging.

**It does not bound the distance to the best point.** Each variable is judged
alone: where variables nearly cancel, each can be right and the point is not.
With `quadratic = [1, k, k, 1]`, `k = 0.999999999999`, `linear = [-3e-12, 3e-12]`,
a box of `±5` and a tolerance of `1e-8`, the door answers `converged` beside
`(0, 0)`, and the minimum is `(3, -3)`. The slope is judged as `f64` computes
it, so a tolerance finer than that ends without converging. Where `quadratic` is
zero for a variable, a constraint's price that balances its slope is accepted to
the rounding of that balance, and where a linear program is nearly flat that can
be some way from its optimum.

Status `1` has three labels. `infeasible` means that the constraints are proved to
have no common point within your bounds (§3). `not converged` means `max_iterations`, or the work
limit, came before the point passed the check of each variable. `not accepted` means the point
stopped moving without passing it, so raising `max_iterations` changes nothing: a
constraint it breaks or a projection cut off is named, and where there is
neither, `tolerance` may be finer than the arithmetic resolves, or `step_scale`
may be too small.

A script that treats every nonzero status as failure will call a
legitimate "no answer exists here" an error. Check for `1` specifically if
you want to tell non-convergence apart from a refusal.

Status `5` also covers a reader that stops listening: `loeres FILE | head`
is ordinary, and if `head` closes the pipe before this door finishes
writing, that is an operational condition, the same as any other failed
write — not a crash, and not a seventh status. `--help` and `--version` report a
failed write the same way; a usage error stays `2`.

## 6. What this door does not do

- It does not decide every case of infeasibility. It answers `infeasible` only with a proof (§3).
  A problem with no point that meets every constraint and no proof is reported as status `1`,
  `not accepted` or `not converged`; one that is empty by less than `projection_tolerance` can be
  status `0`; and one whose numbers are extreme enough to overflow the projection is status `4`.
- It prints one format, this one, and that format is specified in this
  chapter and checked by a gate. A machine-readable rendering is **not
  planned**. If you need one, say what you are parsing today — that turns
  it from a guess about demand into a decision.
- It reads a **stated subset** of this project's native format, not the
  conformance corpus's own file shape: a corpus fixture is not a valid door
  file, by design (its `[expected]` table is the thing you came to find
  out).
- Every refusal this door can reach from a problem file names what is
  wrong, not just the class it belongs to. No file is known to reach an
  error the door has no sentence for; if one does, the line names the
  error's code and then says:
  - this door has no explanation for it, which is a bug in this project:
    please report it, with the problem file that produced it

## 7. If you outgrow this door

This file's `[problem]` table is not an informal shape of its own: its
keys map onto the `loeres` crate's traits. The objective keys
(`quadratic`/`linear`, or the sugar form that translates into them) are
`loeres::QuadraticObjective`; `lower` and `upper` are `loeres::BoxBounds`;
`constraint_matrix` and `constraint_rhs` are
`loeres::LinearInequalities`. Implement all three and you get
`loeres::QuadraticProgram` for free — it is never implemented by hand.
`initial` has no trait of its own: it is the solve's starting point, not
part of the program's shape.

If you want this same problem expressed in Rust, with your own storage,
the [Device User Guide](device-user-guide.md) and the
[Cluster User Guide](cluster-user-guide.md) start from exactly these
three traits.
