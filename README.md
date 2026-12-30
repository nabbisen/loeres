# Loeres

Loeres is a Rust workspace of optimization kernels for constrained quadratic programs (`min ½xᵀQx + cᵀx`), with a hard compile-time boundary between two execution environments.

- **Two paths, one contract.** A cluster path with dynamic sizes, heap, threads and batching; a device path that is `no_std`, has no `alloc`, bounds its iteration and takes caller-owned workspaces.
- **Box and linear-inequality QPs.** Projected first-order solves over a box, and over a box with `Ax ≤ b` (RFC 027).
- **Honest status.** Non-convergence is a status returned in `Ok`; rejected input is an error. A constrained solve answers `infeasible` only with weights that prove it, and what it cannot prove reads `not converged`.
- **Checked, not asserted.** A conformance corpus and a randomized differential test against exact answers gate `cargo xtask check`.

## Command-Line Door

A command-line front door: install it, point it at a TOML problem file, get the answer — no Rust, no clone of this repository.

```sh
cargo install loeres-cli
```

This installs a binary named `loeres`, not `loeres-cli`. Details: [Command-Line Door](docs/src/cli.md).

## Quick Start

Add the dependency for your path, then solve a problem.

Choose the crates by where the solve runs:

| You are building | Use | Storage | Threads |
|---|---|---|---|
| an embedded controller with bounded time | `loeres-device` + `loeres-backend-static` | fixed-size, caller-owned | none |
| a server, batch or scheduler | `loeres-cluster` + `loeres-backend-std` | heap, dynamic sizes | optional (`parallel-rayon`) |

The dependency snippet for each:

```toml
# Cluster / server user
loeres                = { version = "0.33" }
loeres-cluster        = { version = "0.33", features = ["parallel-rayon"] }
loeres-backend-std    = { version = "0.33", features = ["dense"] }
```

```toml
# Device / edge user
loeres                = { version = "0.33", default-features = false }
loeres-device         = { version = "0.33", default-features = false, features = ["owned-arrays"] }
loeres-backend-static = { version = "0.33", default-features = false, features = ["owned-arrays"] }
```

At `0.y`, the minor is the compatibility unit, so this requirement names one deliberately rather than accepting the next.

A device-side control step, copied from [`examples/device-mpc-step`](examples/device-mpc-step/src/main.rs). Run the whole example with `cargo run --manifest-path examples/device-mpc-step/Cargo.toml`:

```rust
/// One sample: plan from the measured state and return the first move, or
/// `None` if the plan did not converge, in which case no move is trusted.
fn plan_move(state: f64, workspace: &mut BoxWorkspace<f64, N>) -> Result<Option<f64>, SolverError> {
    let plan = MpcPlan::new(state);
    let mut config = BoxConfig::new(Step::Uniform(plan.step_scale), 1e-9);
    config.max_iterations = 20_000;
    let timing = TimingMode::EarlyExitAllowed;
    let mut moves = FixedVector::from_array([0.0; N]);
    let report = solve_box(&plan, &mut moves, workspace, &config, timing)?;
    match report.status() {
        SolveStatus::Converged => Ok(Some(moves.get(0)?)),
        // `SolveStatus` is `#[non_exhaustive]` downstream: every status other
        // than `Converged` is treated as untrusted, so a future variant is held.
        _ => Ok(None),
    }
}
```

The problem type `MpcPlan` and the `main` that calls this function are in that file.

## Building from source

Build and check from source. The toolchain, components and bare-metal target come from `rust-toolchain.toml`.

```sh
cargo check --workspace --all-features
cargo xtask check        # developer aggregate; not release approval
cargo xtask examples     # builds and runs each example, checks its dependency isolation
```

## Reading a result

A solve returns `Ok` with a status even when it did not converge. Read the status first, then the figures:

- `Converged` means the returned point passed a test: the constraint violation as computed is within `projection_tolerance`, and no single variable is more than `tolerance` from its best value, the others held (RFC 081). It does **not** mean the point is a minimum: see [Terms of Engineering Use](TERMS_OF_USE.md).
- `Infeasible`, of a constrained solve, means that no point within your bounds meets every row within `projection_tolerance`, and the workspace holds weights that prove it (RFC 081). The iterate is not a solution.
- `NotConverged` is a result to handle, not an exception. Check the termination reason and the constraint violation before acting on the iterate. It does **not** say that a point meeting the constraints exists.

## Examples

Each example names the problem it solves in its first paragraph.

| Example | Problem | Path |
|---|---|---|
| [`device-mpc-step`](examples/device-mpc-step/) | model-predictive control of a process with an actuator limit | device |
| [`device-box-pfo`](examples/device-box-pfo/) | fixed-size box-constrained solve with a reused workspace | device |
| [`cluster-capacity-dispatch`](examples/cluster-capacity-dispatch/) | production units dispatched against a demand floor | cluster |
| [`cluster-qp-constrained`](examples/cluster-qp-constrained/) | constrained QP, status beside the constraint violation | cluster |
| [`cluster-batch-solve`](examples/cluster-batch-solve/) | batch of dynamic box problems with per-item outcomes | cluster |
| [`cluster-counted-work`](examples/cluster-counted-work/) | counted work of a constrained solve, against size and conditioning | cluster |

## Design Notes

- **Five library crates, one contract.** `loeres` (`no_std`, no `alloc`) defines the scalar, vector, solver-outcome, validation, error and problem contracts. `loeres-backend-std` and `loeres-backend-static` own storage; `loeres-cluster` and `loeres-device` own the solve paths. The dependency graph is acyclic and environment-separated.
- **Narrow solver scope.** Box and `Ax ≤ b` QPs are solved. LP is expressible as `Q = 0`, without a convergence guarantee, and a converged result need not be optimal (`tolerance` judges each variable alone, and does not bound the distance to the optimum): the projection's sweep cap or, for a wide box and a small step scale, the outer iteration cap (zero projection cap hits in that case) can bind first; no SOCP contract exists. `Q` must be symmetric positive semidefinite. Every solve refuses a `Q` with a negative diagonal entry, however small (where it is rounding noise, write zero); the cluster solves and the command also check symmetry and semidefiniteness, and the command exits `3`. On a device, and over fixed point for semidefiniteness, it is the caller's promise. The semidefiniteness check has a tolerance, which does not cover the diagonal: a `Q` indefinite by less than it elsewhere passes. Above 4,096 variables a cluster solve runs neither check and refuses a caller who has not vouched for both. Device and cluster agree within tolerance, not bitwise. The full statement is in [Terms of Engineering Use](TERMS_OF_USE.md).
- **Caller-owned workspaces on device.** No hidden allocation; the memory footprint is reviewable before execution.
- **Bounded server integrations.** Observability is metadata-only, the gateway is mock-only, and validation caching is process-local. No concrete native adapter or persistent or distributed cache ships.

## More Detail

- Start here: [Getting Started](docs/src/getting-started.md) — clone the repository, solve one problem, read the result.
- Book: [`docs/src/`](docs/src/) — introduction, architecture, threat model, and the maintainer bridge to the specifications (mdBook).
- Specifications: [`docs/specs/`](docs/specs/) — requirements, external design, roadmap and milestones.
- RFCs: the [RFC index](rfcs/README.md) lists every RFC by state.
- Release currency: [release currency](docs/src/specifications.md#release-currency) — which release carries which RFCs, and the publication status.
- Contributing: [`CONTRIBUTING.md`](CONTRIBUTING.md), and the [documentation convention](docs/src/documentation-convention.md) that governs this file and the examples.
- Roadmap and status: [`ROADMAP.md`](ROADMAP.md).

## License

Licensed under the Apache License, Version 2.0. See [`LICENSE`](LICENSE) and [`NOTICE`](NOTICE).
