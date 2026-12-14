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

`loeres --version` prints the version you installed.

## 2. Write a problem file

Two TOML tables, and nothing else at the top level:

```toml
[problem]
lower = [0.0, 0.0]
upper = [1.0, 1.0]
quadratic = [3.0, 1.0, 1.0, 2.0]
linear = [-1.5, 0.0]
constraint_matrix = [1.0, 1.0]
constraint_rhs = [10.0]
```

- `lower`, `upper` — required, equal length. That length is `n`, the number
  of variables: there is no separate `dimension` key.
- The objective is written one of two ways, never both:
  - the general form, `quadratic` (`Q`, flat row-major, `n²` entries) with
    `linear` (`c`, `n` entries); or
  - the sugar form, `quadratic_diag` (`n` entries) with `center` (`n`
    entries), under the translation `Q = diag(quadratic_diag)`,
    `c = -(quadratic_diag ⊙ center)`.
- `constraint_matrix` with `constraint_rhs` — both or neither. `m`, the
  number of linear inequalities, is `constraint_rhs`'s length; there is no
  separate `constraints` key.
- `initial` — optional. Its default is the componentwise clamp of the zero
  vector into `[lower, upper]`. The default need not satisfy
  `constraint_matrix · x ≤ constraint_rhs`; the solve's projection is what
  makes an infeasible start feasible.

An unknown key is refused, by name, rather than silently ignored. A file
that looks like a conformance fixture (carrying `[expected]`, `fixture_id`,
`fixture_contract` or `conformance_groups`) is refused by name too, rather
than parsed as an ordinary problem.

## 3. Solve it

```sh
loeres problem.toml
```

prints every setting used, including where `step_scale` came from, and the
solution:

```text
step_scale = 0.25 (from `suggested_step_scale` (no `step_scale` in `[config]`))
max_iterations = 5000
tolerance = 1e-10
projection_max_sweeps = 100000
projection_tolerance = 1e-10
initial = [0.000000, 0.000000] (from the default: clamp(0, lower, upper))
max_constraint_violation = 0e0
x = [0.500000, 0.000000]
iterations_executed = 17
status = 0 (solved)
```

`max_constraint_violation` is printed on every run, success included: it is
your evidence that the answer satisfies the constraints you wrote.

## 4. `[config]`, and its defaults

`[config]` is optional, and every key in it is optional. Each default below
is this door's own claim — sourced from the corpus, not invented, and not
inherited from the library (`loeres-cluster`'s `ConstrainedProjectedConfig`
has no `Default` impl):

| key | default |
|---|---|
| `max_iterations` | `5000` |
| `tolerance` | `1e-10` |
| `projection_max_sweeps` | `100000` |
| `projection_tolerance` | `1e-10` |
| `step_scale` | not a number: `suggested_step_scale`, computed from the problem |

`step_scale` is a convergence knob a newcomer has no basis to choose. When
it is absent, the door calls `suggested_step_scale` and prints the number
together with the fact that it was computed, not supplied. If your
objective has no curvature (a purely linear `quadratic`/`quadratic_diag` of
all zeros), there is no safe step to suggest, and the door refuses, naming
`step_scale` as the key to supply.

**A default is legitimate only because of this rule:** status `0` requires
`projection_cap_hits == 0` and `max_constraint_violation <=
projection_tolerance`. An inadequate `projection_max_sweeps` becomes a
refusal (status `1`) rather than a wrong answer. On status `1`, the door
also prints `projection_cap_hits`, which tells apart a projection that
needed more sweeps from an outer loop that needed more iterations.

## 5. Exit statuses

| status | meaning | decided by |
|---|---|---|
| `0` | solved, and the convergence claim holds | the solve |
| `1` | not converged — a first-class answer, not a failure of the tool | the solve |
| `2` | usage — the command line itself was wrong, or `FILE` names no file | the argument parser, or this binary for a missing `FILE` |
| `3` | out of scope | the error's classification |
| `4` | unrepresentable precision | the error's classification |
| `5` | operational | the error's classification |

A script that treats every nonzero status as failure will call a
legitimate "no answer exists here" an error. Check for `1` specifically if
you want to tell non-convergence apart from a refusal.

## 6. What this door does not do

- **It does not check that `Q` is symmetric, or that it is positive
  semidefinite.** The problem class this project solves requires both. The
  door reads your `Q` as written, and if it is outside that class the solve
  can stop at a point that satisfies the first-order condition without being
  a minimum — reported as status `0`, which qualifies what the status `0`
  row above means. A single sign error in `quadratic_diag`, or a transposed
  entry in `quadratic`, is enough.
- **Until it does, verifying `Q` is yours.** Symmetric, and every eigenvalue
  `≥ 0`. The door itself can give you one hint and no more: solve the same
  file from two different `initial` vectors. If `x` moves, either your `Q`
  is outside the class or your problem has more than one minimum, and the
  door cannot tell those two apart. If `x` does not move, you have learned
  nothing — an out-of-class `Q` can be stable from every start you try.
- It does not detect infeasibility as a status. An infeasible polyhedron is
  reported as status `1`, with a `max_constraint_violation` that does not
  shrink as `projection_max_sweeps` is raised.
- It prints one format, this one. There is no machine-readable output yet.
- It reads a **stated subset** of this project's native format, not the
  conformance corpus's own file shape: a corpus fixture is not a valid door
  file, by design (its `[expected]` table is the thing you came to find
  out).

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
