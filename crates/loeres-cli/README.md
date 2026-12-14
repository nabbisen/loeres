# loeres-cli

The command-line front door to the Loeres family (RFC 064). Reads a
quadratic program from a TOML file, solves it, and prints the answer and
every setting used.

- **Environment:** `std`. Depends on `loeres`, `loeres-cluster` and
  `loeres-backend-std`.
- **Status:** Active (RFC 064, v0.28.0).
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

The file is two TOML tables, `[problem]` and an optional `[config]`, and
nothing else at the top level. The full grammar, the `[config]` defaults
and the six exit statuses are documented in the book's
[Command-Line Door](https://github.com/nabbisen/loeres/blob/main/docs/src/cli.md)
chapter.

**One precondition this door does not check.** The problem class requires
`Q` symmetric and positive semidefinite, and the door verifies neither. A
`Q` outside that class is solved as written and can be reported as status
`0` at a point that is not a minimum — a single sign error in
`quadratic_diag` is enough. Checking `Q` is the caller's until the door
refuses it; the chapter's *What this door does not do* says what the door
itself can and cannot tell you.

## Features

This crate declares no optional features.

See the workspace [README](https://github.com/nabbisen/loeres), the
[Command-Line Door](https://github.com/nabbisen/loeres/blob/main/docs/src/cli.md)
chapter, and the [RFC index](https://github.com/nabbisen/loeres/blob/main/rfcs/README.md).

Licensed under Apache-2.0.
