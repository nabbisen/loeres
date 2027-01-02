# loeres-cli

The command-line front door to the Loeres family (RFC 064). Reads a
quadratic program from a TOML file, solves it, and prints the answer and
every setting used.

- **Environment:** `std`. Depends on `loeres`, `loeres-cluster` and
  `loeres-backend-std`.
- **Library surface:** this crate also exposes a library target, but only
  so this repository's own gates can assert its strings and defaults
  against the real code. It is **not** a supported library API; the
  binary is the crate's entire purpose.

## Install

```sh
cargo install loeres-cli
```

The crate is `loeres-cli`; the binary it installs is named `loeres` — you
type the project's name, not `-cli`.

## Usage

```sh
loeres path/to/problem.toml
```

## What is solved

minimize `½ xᵀQx + cᵀx` subject to `lower ≤ x ≤ upper` and, if given,
`constraint_matrix · x ≤ constraint_rhs`. With `quadratic_diag` and `center`,
minimize `½ Σ quadratic_diag[i] · (x[i] − center[i])²`. `Q` must be symmetric
positive semidefinite, and every bound finite.

## A problem file

This one solves, and names every key:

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

`loeres --help` prints the same statement and file, and the exit statuses.

`--max-work <N>` stops each solve after `N` units of work, about one entry of `Q` or `A` read each;
the default is `100000000000`. A solve it stops is `not converged`.

Without `step_scale`, a file that does not converge with one step is solved a second time, with a
step for each variable, which is what variables written in different units need. A run can then take
as long as two solves at the file's limits.

The file is two TOML tables, `[problem]` and an optional `[config]`, and
nothing else at the top level. The full grammar, the `[config]` defaults
and the six exit statuses are documented in the book's
[Command-Line Door](https://github.com/nabbisen/loeres/blob/main/docs/src/cli.md)
chapter.

## Features

This crate declares no optional features.

See the workspace [README](https://github.com/nabbisen/loeres), the
[Command-Line Door](https://github.com/nabbisen/loeres/blob/main/docs/src/cli.md)
chapter, and the [RFC index](https://github.com/nabbisen/loeres/blob/main/rfcs/README.md).

Licensed under Apache-2.0.
