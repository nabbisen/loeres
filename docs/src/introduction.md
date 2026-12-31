# Introduction

> **Release currency metadata.**
> This tree: **0.34.0**.
> Last reconciled repository release: **0.33.0**.
> Implemented scope: **RFCs 001-046, 048-068, 071-072, 074-080**.
>

Loeres is a Rust workspace of mathematical-optimization crates. Its defining
property is not the solvers it provides, but the boundary it preserves: a hard,
compile-time separation between two fundamentally different execution worlds.

- **Cluster / server optimization** — dynamically allocated, parallel,
  server-side computation.
- **Device / edge optimization** — deterministic, allocation-free,
  panic-averse computation for code that cannot allocate.

**Who this is for, and what is not claimed.** Loeres is for engineers writing
Rust who already have a model. The device path is `#![no_std]`, without `alloc`,
panic-averse, bounded in its iterations by caps the caller sets, deterministic
for a given target, and free of external dependencies. `cargo xtask check`
asserts only part of that: that the crates build without `std`; that with
default features off they have no external dependency; and that their sources
carry no `unwrap`, `expect` or `panic!`, which is evidence and not proof. **No
gate asserts the absence of `alloc`, or determinism.** Wall-clock throughput is
not claimed; solver breadth is one projected-first-order family; and no
application domain is named as one this library is fit for.
`docs/specs/loeres-requirements-v1.md` §2 is the normative statement, and
`TERMS_OF_USE.md` and the threat model record what the project does and does not
establish.

Loeres is deliberately *not* a single runtime that switches between these worlds
at run time. The separation is encoded in crate boundaries, dependency
direction, feature policy, CI gates, public APIs, and release procedures.

The core design principle is:

> **Share mathematical contracts, not execution assumptions.**

`loeres` defines the shared vocabulary — scalar capabilities, vector and
matrix access contracts, solver outcome/status and validation categories,
dimensions, and allocation-free error/diagnostic topology. Its `problem`
namespace defines a storage-agnostic quadratic-program contract; LP is
expressible as `Q = 0`, without a convergence guarantee (see below), and no SOCP
contract exists.
Implemented PFO problem contracts belong to the device and cluster
execution crates. `loeres` is `#![no_std]` and does not depend on `alloc`.
Backends provide storage; execution crates provide solve paths. A cloud service
may use heap allocation, threads, and tracing without contaminating an embedded
controller that depends only on the edge crates, and the reverse can never
happen because edge-facing crates cannot depend on server-facing crates.

This book summarizes the architecture and threat model. The authoritative,
detailed design lives in the specifications under `docs/specs/` and in the RFC
set under `rfcs/`.

Current solver breadth is one projected-first-order family on device and
cluster, over a box and, in the `0.21.1` release (RFC 027), over a box with
linear inequalities `Ax <= b`. LP (`Q = 0`) is expressible, without a
convergence guarantee. A converged result need not be optimal: it says no single
variable is more than `tolerance` from its best value, the others held, and
variables that nearly cancel pass that far from the optimum. The projection's sweep cap can bind, or, for a wide box and a small step scale, the
outer iteration cap can, with zero projection cap hits in that case; the remedy
is to scale the step to the problem's extent (RFC 039). A constrained solve
answers `Infeasible` only when it holds a proof that no point within the bounds
meets the rows within `projection_tolerance`; what it cannot prove reads
`NotConverged` (RFC 081 §5). The gateway is mock-only, validation caching is
process-local, and conformance is a bounded smoke corpus.
