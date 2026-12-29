# Loeres External Design Specification v1

Status: Accepted v1
Layer: External Design  
Source baseline: `loeres-requirements-v0.2.md`, `loeres-external-design-v0.1.md`, and v0.1 review notes  
Audience: Rust library users, crate maintainers, RFC authors, integration engineers

> **Release currency metadata.**
> This tree: **0.34.0**.
> Last reconciled repository release: **0.33.0**.
> Implemented scope: **RFCs 001-046, 048-068, 071-072, 074-080**.
>
> The current cluster surface includes dynamic dense/CSR storage, bounded
> orchestration, one dynamic box/bound-constrained projected-first-order kernel,
> metadata-only observability, a safe mock gateway seam, and process-local
> validation evidence caching. It does not ship broad dynamic LP/QP/SOCP model
> builders, a concrete native solver adapter, a persistent/distributed cache, or
> broad throughput/large-N/multi-tenant stress evidence. Target and conformance
> evidence are scoped as described below. RFC 024 retired the RFC 021
> conditional apparatus after `0.20.2` shipped; RFC 019 release packaging now
> uses the ordinary steady-state form.

---

## 0. Purpose and Scope

This document defines the external design of the Loeres optimization library family. It is the bridge between the requirements specification and the upcoming RFC sequence.

The purpose of this document is to define what downstream developers can see, depend on, import, configure, and reason about. It intentionally does **not** define private numerical kernels, solver loops, factorization algorithms, sparse traversal internals, SIMD layouts, or concrete implementation macros.

Loeres is not a single solver crate. It is a Cargo workspace composed of separated crates that share mathematical contracts while refusing to merge server-side and edge-side execution assumptions.

The central design rule is:

> Loeres shares mathematical contracts, not storage, allocation, execution runtime, or operating-system assumptions.

This document therefore fixes public boundaries and crate topography before implementation-level RFCs begin.

This v1 document incorporates the reasonable public-boundary consequences from two architecture reviews of the earlier external design. It absorbs semver-safe error extensibility, explicit workspace lifecycle semantics, runtime configuration placement, cluster batch partial-failure semantics, validation-state policy, and static-view feature clarification. It intentionally does not freeze private solver algorithms or exact trait method bodies.

### 0.1 Normative Language

The words **must**, **must not**, **should**, **should not**, and **may** are used in their ordinary engineering-policy sense.

- **Must** means required for the external design to be accepted.
- **Should** means strongly preferred unless a later RFC records a justified exception.
- **May** means permitted but not required.

### 0.2 Design Level

This document is external design, not internal design.

It may define:

- crate boundaries;
- public module families;
- public type categories;
- public configuration concepts;
- public feature gates;
- dependency direction;
- developer workflows;
- validation and failure semantics.

It must not define:

- concrete solver loop bodies;
- numerical factorization algorithms;
- private storage layout optimizations;
- full trait method signatures where RFCs still need room to decide;
- private macros or code-generation schemes;
- exact benchmark thresholds.

Where this document shows Rust-like names, they define public design intent. Exact method signatures remain subject to Milestone RFC review.

### 0.3 Review Disposition Incorporated into v1

The v0.1 reviews were treated as design feedback, not implementation orders. The following points are accepted into this external design because they affect the public boundary:

| Review point | Disposition in v1 | Reason |
|---|---|---|
| Public error and diagnostic enums should remain semver-extensible | Accepted | Public enum growth can otherwise break downstream exhaustive matches |
| Error and diagnostic payloads must be size-budgeted | Accepted as an external constraint; exact byte caps deferred to RFC 003 | This affects device ABI and stack pressure, but exact numbers require RFC-level measurement |
| `loeres::linalg` may imply heavy kernels | Accepted by renaming the core module category to `loeres::access` | Core exposes storage access contracts, not BLAS-like operations |
| Public validation should avoid repeated O(N) rescans where input is already validated or trusted | Accepted with explicit validation-state policy | This is needed for large cluster workloads and for device loops with prevalidated static state |
| Device workspace failure state must be explicit | Accepted through workspace lifecycle semantics | Reuse after success, failure, or non-convergence must be governed by a documented lifecycle and verified by tests |
| Device execution configuration should not be const-generic by default | Accepted | Const generics are reserved for dimensions and memory layout to avoid monomorphization bloat |
| Cluster batch solve must support per-item failure | Accepted | One bad model must not collapse an entire multi-tenant batch by default |
| `static-views` feature overlaps with baseline borrowed-view wording | Accepted and clarified | Baseline contiguous views and advanced strided/submatrix views are separate concepts |

The following points are deliberately not over-specified here:

- exact error byte-size caps;
- exact diagnostic field layout;
- exact `ValidatedInput` / `TrustedInput` wrapper signatures;
- exact workspace type-state implementation;
- exact unsafe policy, if any, for bypassing validation.

Those belong to the RFC sequence.

### 0.4 Normative Authority, Paths, and Conflicts

For a repository release, the release-local normative paths are
`loeres-requirements-v1.md`, this document,
`loeres-roadmap-milestones-v1.md`, and scope-specific implemented RFCs in
`../../rfcs/done/`. Accepted RFCs in `../../rfcs/accepted/` are frozen
implementation contracts but are not shipped truth; proposed RFCs in
`../../rfcs/proposed/` are review contracts only. The detailed roadmap governs
sequencing and status but cannot override requirements or an implemented RFC.
Code and tests are implementation evidence, not automatic authority.

When current normative artifacts conflict, work in the affected boundary must
stop. The project must classify stale prose, implementation divergence, or
intentional supersession; apply the later approved scope-specific RFC without
silently weakening higher-level requirements; reconcile all affected normative
documents atomically; and record the resolution and evidence. Neither code nor
old apex prose silently wins.

---

## 1. Workspace & Integration Topography

### 1.1 Workspace Layout

The Loeres repository must expose the following workspace structure:

```text
loeres/
├── Cargo.toml
├── LICENSE
├── NOTICE
├── README.md
├── CHANGELOG.md
├── ROADMAP.md
├── docs/
│   ├── src/
│   │   ├── introduction.md
│   │   ├── architecture.md
│   │   ├── cluster-user-guide.md
│   │   ├── device-user-guide.md
│   │   ├── threat-model.md
│   │   └── verification.md
│   └── book.toml
├── rfcs/
│   ├── draft/
│   ├── proposed/
│   ├── accepted/
│   ├── done/
│   └── archive/
├── crates/
│   ├── loeres/
│   ├── loeres-backend-std/
│   ├── loeres-backend-static/
│   ├── loeres-cli/
│   ├── loeres-cluster/
│   └── loeres-device/
├── examples/
│   ├── cluster-batch-solve/
│   ├── cluster-qp-constrained/
│   └── device-box-pfo/
├── xtask/
│   └── src/
└── .github/
    ├── workflows/
    │   ├── ci.yml
    │   ├── no-std.yml
    │   ├── msrv.yml
    │   └── release.yml
    ├── SECURITY.md
    ├── CONTRIBUTING.md
    └── ISSUE_TEMPLATE/
```

The `examples/` directory must be split by execution environment. A device example's resolved dependency graph must not reach `loeres-cluster`, `loeres-backend-std`, `tokio`, `rayon`, or `tracing`; the `examples` gate asserts this on the resolved graph. An example is a host program and may use `std` in its own binary — that does not weaken the edge crates' `no_std`/no-`alloc` guarantee, which the `no-std` gate proves separately (RFC 023 §11.2, reconciling the earlier wording that forbade `std`/`alloc` to the example itself). Requirements §4.1 names `cluster-batch-solve/`, `cluster-qp-constrained/` (RFC 027) and `device-box-pfo/`; `cluster-capacity-dispatch/`, `cluster-counted-work/` and `device-mpc-step/` stand beside them. A separate `device-static-workspace/` example was removed as redundant with `device-box-pfo/`, which already demonstrates caller-owned workspace reuse.

The `xtask/` crate may use `std` because it is a repository automation tool. It must never become a dependency of any library crate.

### 1.2 Required Crates

| Crate | Layer | Environment | Public responsibility | Forbidden from public surface |
|---|---:|---|---|---|
| `loeres` | 1 | `#![no_std]`, no `alloc` | Mathematical contracts, scalar capability families, vector/matrix access contracts, problem contracts, solver state categories, allocation-free errors | `Vec`, `Box`, `String`, `HashMap`, async runtime types, logging framework types, backend storage types, FFI handles |
| `loeres-backend-std` | 2 | `std` | Dynamic dense/sparse storage adapters, heap-backed model storage, server math adapter modules | Must not be depended on by `loeres-device` or `loeres-backend-static` |
| `loeres-backend-static` | 2 | `#![no_std]`, no `alloc` | Fixed-size owned storage, borrowed static views, dimension-bearing wrappers, typed workspace storage blocks | `std`, `alloc`, logging frameworks, async runtime types, server adapters, FFI handles |
| `loeres-cluster` | 3 | `std` | Server-side solving interface, dynamic model construction, batch execution, cancellation, parallelism, observability, optional native gateways | Must not be depended on by edge-facing crates |
| `loeres-device` | 3 | `#![no_std]`, no `alloc` | Deterministic edge-side solver entrypoints, bounded execution configuration, caller-owned typed workspace lifecycle | `std`, `alloc`, `dyn`-required baseline APIs, background threads, async runtimes, logging frameworks, FFI gateways |
| `loeres-cli` | 4 | `std` | The `loeres` command (§3.9) | A supported library API; no library crate depends on it |

### 1.3 Dependency Direction

The dependency graph must remain acyclic and environment-separated:

```mermaid
graph TD
    Core[loeres\nno_std / no_alloc]

    StdBackend[loeres-backend-std\nstd / dynamic allocation]
    StaticBackend[loeres-backend-static\nno_std / no_alloc]

    Cluster[loeres-cluster\nserver / std]
    Device[loeres-device\nedge / no_std / no_alloc]

    Cli[loeres-cli\ncommand line]

    StdBackend --> Core
    StaticBackend --> Core
    Cli --> Core
    Cli --> StdBackend
    Cli --> Cluster
    Cluster --> Core
    Cluster --> StdBackend
    Device --> Core
    Device --> StaticBackend
```

Forbidden edges:

```mermaid
graph TD
    Device[loeres-device]
    StaticBackend[loeres-backend-static]
    Core[loeres]
    Cluster[loeres-cluster]
    StdBackend[loeres-backend-std]

    Device -. forbidden .-> Cluster
    Device -. forbidden .-> StdBackend
    StaticBackend -. forbidden .-> StdBackend
    StaticBackend -. forbidden .-> Cluster
    Core -. forbidden .-> StaticBackend
    Core -. forbidden .-> StdBackend
    Core -. forbidden .-> Cluster
    Core -. forbidden .-> Device
```

The public API must make the forbidden edges unnecessary. For example, a device-facing error type must not need a server-only diagnostic type, and a core problem trait must not mention a concrete static or dynamic matrix type.

### 1.4 Public Import Model

The intended downstream import model is below. It fixes the crates and the
features each user imports; the version requirement each user writes is in the
repository's `README.md`, where `doc-currency` holds it against the last
reconciled release.

#### Cluster user

```toml
[dependencies]
loeres = {}                                         # version: see README.md
loeres-cluster = { features = ["parallel-rayon"] }  # version: see README.md
loeres-backend-std = { features = ["dense"] }       # version: see README.md
```

Cluster users normally import:

- dynamic problem builders from `loeres-cluster`;
- dynamic vector/matrix adapters from `loeres-backend-std`;
- shared error and status categories from `loeres`.

#### Device user

```toml
[dependencies]
loeres = { default-features = false }                                              # version: see README.md
loeres-device = { default-features = false, features = ["owned-arrays"] }          # version: see README.md
loeres-backend-static = { default-features = false, features = ["owned-arrays"] }  # version: see README.md
```

Device users normally import:

- fixed-size storage types or views from `loeres-backend-static`;
- deterministic solver entrypoints from `loeres-device`;
- shared error and status categories from `loeres`.

Device users must not need to import `loeres-cluster` or `loeres-backend-std` to solve a fixed-size problem.

### 1.5 Public Module Topography

The following module families define the public topography. Exact submodule names may change only through RFC review.

#### `loeres`

```text
loeres::scalar      // stratified scalar capability traits
loeres::access      // storage-agnostic vector/matrix access contracts; no heavy kernels
loeres::problem     // LP/QP/SOCP/model interface categories
loeres::solver      // solver status, step status, convergence categories
loeres::validation  // validation-state vocabulary: coverage scope, trust, recorded state
loeres::error       // allocation-free error topology
loeres::diagnostic  // compact diagnostic code/value categories, no logging output
loeres::dimension   // dimension descriptors and dimension mismatch categories
```

`loeres` must be usable by both cluster and device users without feature-selected environment changes. The `access` module name is intentional: it defines shape, indexing, borrowing, and fallible access contracts. It must not be interpreted as a required linear-algebra kernel module.

#### `loeres-backend-std`

```text
loeres_backend_std::dense       // heap-backed dense vectors/matrices
loeres_backend_std::sparse      // heap-backed sparse storage adapters
```

Any third-party numerical adapter added later must be feature-gated, so the baseline public surface never requires a third-party type.

#### `loeres-backend-static`

```text
loeres_backend_static::array      // owned fixed-size vector/matrix wrappers
loeres_backend_static::view       // borrowed fixed-size views over caller storage
loeres_backend_static::workspace  // typed workspace storage blocks
loeres_backend_static::dimension  // static dimension markers and descriptors
```

The static backend may provide both owned fixed arrays and borrowed views. Borrowed views are important for embedded integration because many users already own memory in peripheral buffers, DMA-safe regions, or statically allocated control-loop state.

#### `loeres-cluster`

```text
loeres_cluster::model             // dynamic PFO model, workspace, config, finite-evidence record
loeres_cluster::solve             // PFO kernel, cached path, batch entrypoints, ClusterJob seam
loeres_cluster::batch             // per-item batch outcome contract
loeres_cluster::runtime           // config, cancellation, timeout, dispatch, validation policy
loeres_cluster::observe           // metadata-only observer/event categories and redaction boundary
loeres_cluster::gateway           // safe mock gateway categories; no native adapter
loeres_cluster::validation_cache  // model identity/epoch evidence cache; process-local only
```

`loeres-cluster` is allowed to be ergonomic, dynamic, and integration-rich.
The implemented `model` surface is limited to the projected-first-order family;
the broader LP/QP/SOCP builders described in §3.2 remain design targets. The
`0.21.1` release (RFC 027) adds the constrained kernel over the
`loeres::problem` quadratic-program contract; it is consumed through the typed
entrypoint, not a builder.

#### `loeres-device`

```text
loeres_device::problem      // fixed-size problem wrappers and supported problem families
loeres_device::solve        // deterministic solve entrypoints
loeres_device::config       // iteration caps, tolerances, timing modes, safety policy
loeres_device::workspace    // solver-specific typed workspace aliases and lifecycle
```

`loeres-device` must remain intentionally small.

### 1.6 Feature Flag Matrix

Feature flags must not collapse the server/edge boundary. In particular, no feature of `loeres-device`, `loeres-backend-static`, or `loeres` may enable `std`, `alloc`, async runtime types, logging framework types, or server numerical backends.

#### 1.6.1 `loeres`

| Feature | Default | Public meaning | Constraints |
|---|---:|---|---|
| _none_ | yes | Baseline `no_std` / no-`alloc` contract surface | Must compile on all supported device targets |
| `libm` | no | Enables optional no-`std` implementations for advanced scalar capability adapters where needed | Must not enable `std` or `alloc` |
| `fixed-point-hooks` | no | Exposes `scalar::Q32<FRAC_BITS>`, an `i32` fixed-point scalar (RFC 041) whose single operations saturate and over which the kernels return `Overflow` for a value that does not fit (RFC 077), and `require_positive_semidefinite_fixed` | No external fixed-point crate; `no_std`, no `alloc` |

No `loeres` feature may change core error layout in a way that breaks device ABI expectations inside the same semver line.

Current posture: `libm` is a reserved, inert hook. `fixed-point-hooks` ships `Q32` and keeps its
earlier name; the primitive scalar baseline depends on neither.

#### 1.6.2 `loeres-backend-static`

| Feature | Default | Public meaning | Constraints |
|---|---:|---|---|
| _none_ | yes | Minimal contiguous storage adapters and baseline trait implementations; may include simple borrowed slice adapters needed to satisfy core access contracts | No `std`, no `alloc`; no advanced slicing API |
| `owned-arrays` | no | Enables owned fixed-size wrappers around arrays | No heap allocation |
| `static-views` | no | Enables advanced borrowed view types such as row views, column views, sub-matrix views, and strided views | No heap allocation; must not require runtime reflection |
| `diagnostic-snapshot` | no | Enables compact numeric diagnostic snapshot structs | No strings, no logging framework |

`owned-arrays` and `static-views` may be enabled together. Baseline borrowed adapters are limited to contiguous, simple access. Advanced view construction belongs behind `static-views`. The RFC for the static backend must define whether any advanced view should become default after v0.x experience.

Current posture: `owned-arrays` is implemented. Advanced `static-views` and
richer `diagnostic-snapshot` behavior remain reserved/deferred.

#### 1.6.3 `loeres-device`

| Feature | Default | Public meaning | Constraints |
|---|---:|---|---|
| _none_ | yes | Minimal deterministic solve entrypoints | No `std`, no `alloc` |
| `owned-arrays` | no | Forwards `loeres-backend-static/owned-arrays`; gates the concrete projected first-order kernel surface (`problem` / `solve`), whose primal and gradient work vectors are `FixedVector<S, N>` | No heap allocation |
| `constant-iteration` | no | Exposes timing-stabilized solve modes that run a configured iteration count even after convergence has been detected | Must not claim cryptographic constant time |
| `diagnostic-snapshot` | no | Exposes compact numeric diagnostic output through result/state types | No strings, no logging framework |
| `panic-gate` | no | Enables release-gate instrumentation or attributes used by CI to detect panicking paths | Must be treated as tooling gate, not formal proof |

`constant-iteration` changes timing behavior and may change energy/runtime cost. It must be opt-in.

> **Implemented (Milestone 2).** As of v0.10.1 the `loeres-backend-static` and
> `loeres-device` module families above are implemented: `array` / `view` /
> `workspace` / `dimension` (RFC 004/005) and `problem` / `solve` / `config` /
> `workspace` / `diagnostic` (RFC 005/006). The kernel surface (`problem` / `solve`)
> compiles under `owned-arrays`; `constant-iteration` gates the `TimingMode::ConstantIteration`
> variant. `static-views`, the richer `diagnostic-snapshot` content, and `panic-gate`
> instrumentation remain available for later RFCs (the `panic-audit` gate is already
> implemented in `xtask`, independent of the `panic-gate` feature).

#### 1.6.4 `loeres-backend-std`

| Feature | Default | Public meaning | Constraints |
|---|---:|---|---|
| `dense` | yes | Heap-backed dense storage adapters | Server-only |
| `sparse` | no | Heap-backed sparse storage adapters | Server-only |
| `serde` | no | Serialization support for dynamic models and storage metadata | Server-only |
| `parallel-rayon` | no | Parallel storage kernels where appropriate | Server-only |
| `adapter-ndarray` | no | Adapter module for `ndarray`-style storage | Server-only, optional dependency |
| `adapter-nalgebra` | no | Adapter module for `nalgebra`-style storage | Server-only, optional dependency |
| `native-linalg` | no | Adapter point for BLAS/LAPACK-like native libraries | Server-only; must not be pulled by default |

Adapter features may coexist unless a later RFC records an incompatibility.

Current posture: default `dense` and opt-in `sparse` are implemented. `serde`,
`parallel-rayon`, `adapter-ndarray`, `adapter-nalgebra`, and `native-linalg` are
reserved/inert; `view`, `batch`, and `adapter` modules remain placeholders.

#### 1.6.5 `loeres-cluster`

| Feature | Default | Public meaning | Constraints |
|---|---:|---|---|
| `parallel-rayon` | no | Rayon-backed parallel batch execution (internal; no Rayon type in the public surface) | Server-only |
| `async-tokio` | no | Tokio-backed async solve entrypoint `solve_batch_async` (internal; no Tokio type in the public surface) | Server-only |
| `observability-tracing` | no | `tracing` span integration | Server-only |
| `observability-metrics` | no | Metrics sink integration | Server-only |
| `serde` | no | Model/config serialization | Server-only |
| `ffi-gateway` | no | Explicit opt-in gateway to native or legacy solvers | Server-only; audited boundary required |

The baseline synchronous batch path is **unconditional** — there are no named `sync` / `batch` features (RFC 008 / D6). `ffi-gateway` must never be a default feature.

Current posture: `parallel-rayon` and `async-tokio` execute implemented batch
paths. The observability feature names are reserved because the bounded observer
API is dependency-neutral. `serde` is inert. `ffi-gateway` is a reserved
activation seam; the safe mock gateway is dependency-free and no native adapter
ships.

### 1.7 Mutually Exclusive Configurations

The following configurations are invalid by design:

| Invalid configuration | Reason |
|---|---|
| `loeres-device` depending on `loeres-cluster` | Collapses compile-time environment isolation |
| `loeres-device` depending on `loeres-backend-std` | Pulls server storage assumptions into edge path |
| `loeres-backend-static` depending on `loeres-backend-std` | Violates no-`std` / no-`alloc` static backend rule |
| `loeres` depending on any backend crate | Core must define contracts, not storage |
| Any device-facing feature enabling `std` or `alloc` | Violates edge baseline |
| Device baseline requiring `dyn Trait` | Violates monomorphized zero-cost design goal |
| `ffi-gateway` on edge crates | Violates edge safety and audit boundary |

These invalid configurations must be enforced by workspace dependency rules, CI, and compile-fail tests where practical.

### 1.8 Target Triple Profiles

Loeres must define explicit target profiles. These profiles are not marketing claims of complete platform support; they are design-test anchors.

#### Cluster baseline targets

| Profile | Target triple | Purpose |
|---|---|---|
| Linux server baseline | `x86_64-unknown-linux-gnu` | Primary CI and release target for cluster crates |
| Linux portable server | `x86_64-unknown-linux-musl` | Optional static-linking oriented target |
| ARM Linux server | `aarch64-unknown-linux-gnu` | Cloud ARM and edge gateway servers |
| Windows server/dev | `x86_64-pc-windows-msvc` | Development and service integration target |
| macOS dev | `aarch64-apple-darwin` | Development and CI smoke target |

Cluster crates may use `std`, dynamic allocation, threads, async runtimes, and observability integrations.

#### Device reference targets

| Profile | Target triple | Purpose | Notes |
|---|---|---|---|
| Reference hardware-float MCU | `thumbv7em-none-eabihf` | Primary `no_std` / no-`alloc` edge design-test target | Reference profile for early floating-point behavior documentation |
| Software-float MCU | `thumbv7em-none-eabi` | Verifies that device code does not assume hardware FPU by accident | Performance may be unsuitable for some solvers |
| RISC-V embedded candidate | `riscv32imac-unknown-none-elf` | Portability candidate for `loeres` and static backend | Solver support may be staged |
| WASM bare target candidate | `wasm32-unknown-unknown` | Optional no-`std` portability smoke target | Not a real-time target by itself |

Device documentation must distinguish:

- compile support;
- reference-target behavior;
- timing characterization;
- bit-for-bit reproducibility claims.

No v0.x device API may claim bit-for-bit reproducibility across all target triples unless a later verification document proves that claim.

RFC 011 classifies `cluster-linux-host` and
`device-thumbv7em-hardfloat` as **mandatory**, installed soft-float and RISC-V
profiles as **advisory-installed**, and WASM/AArch64 profiles as
**documented-only**. A listed profile is not necessarily executed evidence.
These classes scope determinism, portability, and panic-averse claims; none is
formal proof of panic freedom or universal numerical identity.

### 1.9 Verification Targets and Repository Automation

The repository must include `xtask` commands or equivalent CI jobs for:

| Check | Required scope |
|---|---|
| `no_std` compile check | `loeres`, `loeres-backend-static`, `loeres-device` |
| no-`alloc` dependency check | `loeres`, `loeres-backend-static`, `loeres-device` |
| dependency graph check | All crates |
| forbidden feature check | Edge-facing crates |
| panic-averse release gate | Device public solve entrypoints |
| target profile check | Baseline cluster and device target profiles |
| docs examples check | Cluster examples and device examples separately |

`cargo xtask check` is the developer aggregate. The RFC 019 candidate
`cargo xtask release-gate` is a distinct package/readiness command and remains
fail-closed until RFC 021's exact finalization sequence provides intended-tag
preflight, clean-extraction, tagged-revision evidence, architecture decisions,
owner authorization, and successful distribution. Passing the developer
aggregate does not establish release approval. Checks report enforced,
advisory/reporting, documented-only, or owner-RFC-hook status as applicable.

---

## 2. Core Trait Architecture: The Abstract Interface

### 2.1 Core Design Objective

`loeres` is the abstract backbone of the ecosystem. It defines the public mathematical vocabulary shared by all crates.

It must not know whether a vector is:

- a stack-owned array;
- a borrowed embedded control-loop buffer;
- an `ndarray`-style heap array;
- a sparse server matrix;
- a third-party adapter.

It must only know the contracts that such storage must satisfy.

### 2.2 Stratified Scalar Concept

`loeres` must use stratified scalar capabilities rather than a monolithic `Scalar` trait.

The external scalar families are:

| Scalar family | Purpose | Examples of capability category | Baseline? |
|---|---|---|---:|
| `BaseScalar` | Minimal arithmetic representation | copyable value, equality category (no ordering), zero/one category, addition/subtraction/multiplication/negation category | yes |
| `OrderedScalar` | Ordering and extrema for projection, comparison, and box constraints | ordering category, `min` / `max` / `clamp` (NaN-propagating for floating-point) | opt-in; implied by `MetricScalar` |
| `FiniteScalar` | Boundary validation for hostile or broken inputs | finite/NaN/infinite checks or equivalent domain-validity checks | required by public solve boundaries that accept floating-like values |
| `DivisibleScalar` | Algorithms that need guarded division or inverse-like operations | checked division, denominator validation, reciprocal category | opt-in |
| `MetricScalar` | Tolerances, residuals, convergence metrics | absolute magnitude, epsilon/tolerance comparison, norm component category; names the type's semidefiniteness check, where it has one (RFC 081) | opt-in by convergence-checking solvers |
| `AdvancedNumericalScalar` | Expensive or specialized numerical functions | square root, logarithm, exponential, powers, barrier-method support | strictly opt-in |
| `AccumulateScalar` | Sums of products with no lost intermediate value, and overflow reported rather than clamped (RFC 077) | wide accumulator; narrowing to within, above, or below the range; no default implementation | required by solve kernels, gradient evaluation, and curvature bounds |
| `FloatScalar` | Marks a scalar whose step is relative to magnitude, for error analysis that assumes it (RFC 077) | marker | required by the floating-point semidefiniteness check |
| `FixedPointScalar` | Fixed-point integration category | scale metadata, saturation/checked conversion category | optional extension |

The base scalar family must not require ordering, division, square root, logarithms, exponentials, powers, heap allocation, or string formatting. Ordering, extrema, and `clamp` live on `OrderedScalar`.

This stratification is a public design commitment. Current trait method names and blanket implementations are governed by the implemented Milestone 1 RFCs; future changes require an accepted RFC amendment or superseding RFC.

### 2.3 Scalar Opt-In Rules

A solver family must state the minimum scalar capability family it requires.

Examples:

| Solver or operation category | Minimum scalar capability category |
|---|---|
| Basic affine residual evaluation | `BaseScalar` |
| Box/bound projection or order comparison | `OrderedScalar` (implied by `MetricScalar`) |
| Public floating-point input validation | `BaseScalar + FiniteScalar` |
| Residual tolerance comparison | `BaseScalar + MetricScalar` |
| Algorithms requiring division | `BaseScalar + DivisibleScalar` |
| Box-constrained projected first-order kernels | `FiniteScalar + MetricScalar + AccumulateScalar` |
| Linear-inequality constrained kernels | `FiniteScalar + MetricScalar + DivisibleScalar + AccumulateScalar` |
| Floating-point semidefiniteness check | `FloatScalar` |
| Interior-point-style barrier families | `BaseScalar + DivisibleScalar + MetricScalar + AdvancedNumericalScalar` |

`loeres` must not force every backend to implement `AdvancedNumericalScalar` just because one future algorithm may need it.

### 2.4 Storage-Agnostic Vector and Matrix Bindings

`loeres::access` must define public contracts for vectors and matrices without exposing storage or implying heavy linear-algebra kernels.

The public vector design must cover:

- dimension query;
- immutable element access;
- mutable element access or fallible write access where applicable;
- borrowed view compatibility;
- dimension mismatch reporting;
- no hidden allocation;
- no required virtual dispatch.

The public matrix design must cover:

- row count and column count query;
- immutable element access;
- mutable element access or fallible write access where applicable;
- storage-layout neutrality;
- dense and sparse backend compatibility;
- static and dynamic dimension compatibility;
- no commitment to row-major or column-major as a core-level rule.

Core must not define a required method that assumes one storage layout is always efficient. Specialized kernels such as row dot products, sparse traversal, triangular solves, preconditioner application, or factorization entrypoints must be optional extension traits or backend-owned kernel traits.

### 2.5 Static Dispatch Rule

The baseline core and device-facing abstractions must be compatible with monomorphization through generics and associated types.

Device-facing APIs must not require:

- `dyn Trait`;
- plugin registries;
- trait-object solver lists;
- boxed closures;
- allocator-backed callback chains.

Server-only crates may provide dynamic dispatch as an ergonomic convenience, but this must be isolated to `loeres-cluster` and must not leak into `loeres` contracts required by device code.

### 2.6 Dimension Model

`loeres::dimension` must provide public dimension categories that can represent both dynamic and static contexts.

The external design requires at least these categories:

| Category | Purpose |
|---|---|
| `VariableCount` | Number of decision variables |
| `ConstraintCount` | Number of constraints |
| `RowCount` / `ColumnCount` | Matrix shape reporting |
| `StaticDimension` marker category | Compile-time dimension-bearing types in static backend |
| `DynamicDimension` value category | Runtime dimensions in std backend |
| `DimensionMismatch` error context | Compact mismatch reporting without strings |

Dimension metadata must be representable without allocation.

### 2.7 Problem Families

`loeres::problem` must define public problem-family contracts, but not concrete modeling DSLs.

Initial public problem families:

| Family | Core public role | Cluster role | Device role |
|---|---|---|---|
| LP | Linear objective and linear constraints category | Dynamic models may support broad LP construction | Device support optional and bounded |
| QP | Quadratic objective with linear constraints category | Server may support dynamic dense/sparse QP | Primary candidate for fixed-size device solver |
| SOCP | Second-order cone category | Server may support dynamic conic models | Device support limited and staged |
| First-order structured problem | Objective/residual/gradient-like category | Useful for large approximate server solvers | Useful for capped deterministic kernels |

> **Implemented (RFC 027, `0.21.1` release).** The QP row is realized as a
> contract in `loeres::problem` (`QuadraticObjective`, `BoxBounds`,
> `LinearInequalities`, `QuadraticProgram`) with constrained kernels on device and
> cluster. The LP row is contract-only: expressible as `Q = 0`, not solved. The
> SOCP row is unchanged and unimplemented.
>
> **Convexity (RFC 081 §7).** `Objective::check_convexity` refuses, before the
> first step, what a solve can see is not convex: every solve a negative diagonal
> entry of `Q`; the cluster solves also an asymmetric `Q` and, over `f32` and
> `f64`, an indefinite one, up to 4,096 variables unless the caller vouches.

Mixed-integer programming, nonlinear symbolic modeling, and expression parsing are outside the device baseline.

### 2.8 Error Topology

`loeres::error` must expose allocation-free error enums.

The public error topology must cover:

| Error category | Meaning |
|---|---|
| `DimensionMismatch` | Input and storage shapes are incompatible |
| `InvalidInput` | Input violates declared domain or problem contract |
| `NonFiniteInput` | NaN, infinity, or equivalent invalid finite check failure |
| `SingularMatrix` | Matrix is singular under the selected solver family |
| `IllConditioned` | Problem exceeds declared conditioning or stability threshold |
| `WorkspaceTooSmall` | Provided workspace cannot hold required solver state |
| `UnsupportedProblemStructure` | Problem shape is valid but unsupported by selected solver |
| `NumericalDomain` | Operation would leave a solver's valid numerical domain |
| `InternalInvariantViolation` | A non-user-facing invariant was violated; must be rare and auditable |

Non-convergence at a bounded iteration cap is **not** a `SolverError`. It is a solver status, represented under RFC 014 by `SolveStatus::NotConverged` with `TerminationReason::IterationCap`. `PanicGateViolation` is likewise not a runtime error category; panic-gate findings are CI/release-gate results owned by the verification tooling (RFC 010).

Error values must not require heap allocation, string ownership, backtraces, or formatting support.

Public error enums in `loeres` should be semver-extensible. The external design therefore requires public error enums to be designed as non-exhaustive categories unless a later RFC proves that a closed enum is required for device ABI reasons. Downstream users must not be encouraged to rely on exhaustive matching over all future error categories.

Error values on device-facing result paths must be size-budgeted. The exact byte-size limit is an RFC 003 decision, but the public design must avoid embedding large diagnostic snapshots directly into common `Result<T, E>` error variants. Large or optional diagnostic detail must live behind explicit diagnostic snapshot types or feature-gated result metadata.

### 2.9 Diagnostic Topology Without Logging

`loeres::diagnostic` may expose compact diagnostic categories that are data-only.

Examples of allowed diagnostic information:

- iteration count;
- last residual magnitude category;
- last objective value category;
- conditioning estimate category;
- active failure phase code;
- dimension pair that failed validation;
- workspace layout identifier.

Examples of forbidden core/device diagnostic mechanisms:

- `String` messages;
- `Vec` of events;
- logging framework handles;
- tracing spans;
- heap-allocated report objects.

This resolves the device diagnostic dilemma by allowing structured numeric diagnostics while avoiding logging frameworks in edge crates.

Public diagnostic enums and compact snapshot categories should also be semver-extensible unless a later RFC records a closed representation for ABI stability. Diagnostic payloads must be size-budgeted separately from error payloads. A public solve entrypoint should not force every result to carry a large diagnostic structure when diagnostics are disabled or when only a compact status code is needed.

### 2.10 Solver State and Step Outcome Categories

`loeres::solver` must define public status categories shared by server and device crates.

Required outcome categories:

Under RFC 014 these are split into step-level outcomes, terminal status, and terminal reason; boundary rejection and fail-safe failure are `SolverError`, not status categories:

| Category | Kind | Meaning |
|---|---|---|
| `StepOutcome::Continue` | step | Solver may continue under its configured cap |
| `StepOutcome::Converged` | step | Convergence criterion met at this step |
| `StepOutcome::NoProgress` | step | Step made no usable progress |
| `SolveStatus::Converged` | terminal status | Convergence criterion met within the cap |
| `SolveStatus::NotConverged` | terminal status | Bounded run ended without convergence (not an error) |
| `TerminationReason::{ConvergenceCriterion, IterationCap, NoProgress}` | terminal reason | Why the bounded loop stopped |

Boundary-validation rejection and fail-safe failure are reported as `SolverError` (RFC 014 §5.1), not as terminal status categories.

The exact form may be enum-based or struct-based by RFC. It must remain allocation-free in core.

---

## 3. Cluster Developer Interface

Through v0.20.0, the shipped cluster surface includes RFC 008 orchestration,
RFC 016's dynamic box/bound-constrained projected-first-order model and kernel
(extended to linear inequalities by RFC 027 in the `0.21.1` release),
RFC 009 metadata-only observation and safe mock gateway seam, and RFC 015's
process-local validation evidence cache. The broader model and solver categories
below remain design targets unless explicitly identified as implemented.

### 3.1 Cluster Design Objective

`loeres-cluster` is the server-side developer interface. It may optimize for ergonomics, dynamic problem sizes, high throughput, integration with service runtimes, and observability.

Unlike device crates, cluster crates may use:

- `std`;
- heap allocation;
- dynamic models;
- async runtimes through feature gates;
- parallel execution libraries through feature gates;
- logging and tracing through feature gates;
- optional FFI gateways through audited feature gates.

Cluster convenience must not create dependencies from edge-facing crates back into cluster crates.

### 3.2 Dynamic Problem Construction

Cluster users need runtime model construction. The public interface should provide builder-style or model-object APIs for:

- dynamic variable counts;
- dynamic constraint counts;
- dense matrix inputs;
- sparse matrix inputs;
- objective vectors and matrices;
- bounds;
- constraint metadata;
- batch model groups.

The model construction API may own heap-backed storage. It may also borrow user storage when useful.

The external design requires public model categories such as:

```text
loeres_cluster::model::DynamicLp
loeres_cluster::model::DynamicQp
loeres_cluster::model::DynamicSocp
loeres_cluster::model::ModelBuilder
loeres_cluster::model::BatchModelSet
```

Exact names are RFC subjects. The categories are required.

**Current limitation.** RFC 016 implements
`ClusterProjectedFirstOrderProblem` and its associated configuration, workspace,
finite evidence, and solve record. It does not implement generic `DynamicLp`,
`DynamicSocp`, or builder categories.

**`DynamicQp` — the trait satisfies the category; the builder is deferred
(RFC 027, `0.21.1` release).** The `DynamicQp` category is satisfied by
the `loeres::problem` contract: any type implementing `QuadraticObjective`,
`BoxBounds` and `LinearInequalities` over dynamic storage — `DenseMatrix`,
`DenseVector`, or a CSR `SparseMatrix` for `A` — is a `QuadraticProgram`, and
`loeres-cluster` solves it with `solve_constrained_projected_first_order_dyn`
(and the `ClusterConstrainedJob` batch adapter, which carries the status together with the
terminal violation, the projection cap-hit count and the heuristic infeasibility hint —
RFC 042).
A `ModelBuilder`-style construction API for it is **deferred**; the shipped
example, `examples/cluster-qp-constrained/`, implements the traits directly. LP
is expressible (`Q = 0`) but not solved, infeasibility is not detected as a status
(post-`0.21.3` trees add only a heuristic `infeasibility_evidence` record field, RFC 034, wrong
in both directions), and the projection is inexact by design (RFC 027 §11.6).

### 3.3 Cluster Storage Binding

`loeres-cluster` should use `loeres-backend-std` as its default storage source.

The public storage flow is:

```mermaid
sequenceDiagram
    participant User
    participant Cluster as loeres-cluster
    participant StdBackend as loeres-backend-std
    participant Core as loeres

    User->>Cluster: build dynamic problem
    Cluster->>StdBackend: store dense/sparse data
    Cluster->>Core: satisfy abstract problem contracts
    User->>Cluster: solve with runtime config
    Cluster-->>User: result + diagnostics + observability events
```

Cluster APIs may expose borrowed and owned variants.

### 3.4 Orchestration and Runtime Control

`loeres-cluster::runtime` must define public configuration categories for:

| Configuration category | Public meaning |
|---|---|
| `ExecutionBudget` | Time budget, iteration budget, or work budget for a solve request |
| `Cancellation` | User-initiated or service-initiated cancellation handle |
| `Parallelism` | Thread count or parallelism policy when enabled |
| `BatchPolicy` | Controls batching, queue limits, fairness, and backpressure |
| `NumericalPolicy` | Tolerances, conditioning thresholds, scaling policy |
| `FailurePolicy` | How non-convergence, invalid input, backend failure, and batch partial failure are reported |
| `ValidationPolicy` | Full validation, cached validation, trusted-input assertion, and validation reuse settings |

Cluster cancellation may be async-aware when `async-tokio` is enabled. The core and device layers must not depend on this cancellation type.

### 3.5 Solve Entrypoints

`loeres-cluster::solve` should expose at least three public solve families:

| Entrypoint family | Purpose |
|---|---|
| Synchronous solve | Direct server or CLI use without async runtime |
| Batch solve | High-throughput processing of multiple dynamic models |
| Async solve | Optional runtime-integrated solve when feature-enabled |

The public result must include:

- solve status;
- objective/solution category where available;
- structured error on failure;
- diagnostics where enabled;
- timing and iteration metadata where enabled.

Batch solve APIs must use per-item outcome semantics by default. A batch containing many models should return an ordered collection of individual outcomes, so that one invalid, ill-conditioned, cancelled, or unsupported model does not force unrelated items to fail. A separate batch-level error may be returned only for failures that prevent the batch from being scheduled or represented at all, such as invalid global configuration, exhausted service budget before dispatch, or catastrophic backend failure.

The implemented numerical path is
`solve_projected_first_order_dyn` (plus its cached variant and
`ClusterProjectedFirstOrderJob` adapter). It is one bounded solver family, not
broad server-solver parity. Non-convergence is an `Ok(SolveReport)` status.
RFC 012/RFC 015 validation evidence may avoid eligible model-owned rescans, but
wrong identity or stale epoch fails closed and current-iterate and hot-loop
numerical-domain checks are never skipped.

### 3.6 Observability Hooks

`loeres-cluster::observe` must define opt-in public integration points for:

- tracing spans;
- metrics counters and histograms;
- structured logs;
- solve lifecycle events;
- backend gateway events;
- input rejection events;
- timeout and cancellation events.

Observability must be server-only. `loeres`, `loeres-backend-static`, and `loeres-device` must not expose public types from `tracing`, `log`, `metrics`, or similar frameworks.

RFC 009 implements a bounded metadata observer API and redacted event
categories. Baseline telemetry excludes model values and tenant identifiers and
requires an explicit sink. This reduces disclosure risk but does not by itself
prove multi-tenant isolation.

### 3.7 FFI Gateway Boundary

`loeres-cluster::gateway` may provide optional adapters to native or legacy solvers.

Rules:

- FFI must be feature-gated behind `ffi-gateway`.
- FFI must not be default.
- FFI must not be reachable from `loeres`, `loeres-backend-static`, or `loeres-device`.
- FFI gateway types must not appear in core problem contracts.
- FFI results must be normalized into Loeres structured result/error categories at the cluster boundary.
- FFI safety requirements must be covered by a later RFC before implementation.

RFC 009 implements gateway policy types and `MockGatewayJob` only. No concrete
native adapter ships. Memory ownership, licensing, thread-safety, native failure
containment, and audit evidence remain activation gates for any future adapter;
enabling `ffi-gateway` alone does not satisfy them.

### 3.8 Cluster Developer UX Example

The intended cluster UX is:

1. Choose dynamic storage features.
2. Build or import a dynamic problem.
3. Configure execution budget and parallelism.
4. Optionally attach observability.
5. Solve.
6. Receive structured result and diagnostics.

Illustrative flow:

```text
User dynamic data
    -> loeres-backend-std dense/sparse storage
    -> loeres-cluster model builder
    -> runtime config: timeout / cancellation / parallelism
    -> solve
    -> result: solution / status / diagnostics / observability
```

This flow is intentionally unlike the device flow. Cluster ergonomics may trade determinism for throughput and integration.

### 3.9 Command-Line Interface

`loeres <problem.toml>` reads a `[problem]` table and an optional `[config]` table, solves on the
cluster path, and prints the answer with the settings used (RFC 064, 065, 071, 072). It declares no
Cargo features. `docs/src/cli.md` states the grammar, the defaults and the exit statuses; they are
public interface, and a change to them is a change to this design.

---

## 4. Device Developer Interface

### 4.1 Device Design Objective

`loeres-device` is the edge-side developer interface. It must optimize for deterministic resource use, no heap allocation, small binaries, bounded iteration behavior, and analyzable public solve paths.

Device APIs must be explicit rather than convenient.

Device crates must not use:

- `std`;
- `alloc`;
- background threads;
- async runtime types;
- logging framework types;
- server storage adapters;
- native FFI gateways;
- baseline virtual dispatch.

### 4.2 Static Type Layout

Device users must be able to declare dimensions and storage at compile time or initialization time.

The public type categories in `loeres-backend-static` must include:

| Category | Purpose |
|---|---|
| Owned fixed vector | Stack/static storage for a vector with known length |
| Owned fixed matrix | Stack/static storage for a matrix with known dimensions |
| Borrowed fixed vector view | View over caller-owned memory with dimension metadata |
| Borrowed fixed matrix view | View over caller-owned memory with row/column/stride metadata |
| Static dimension marker | Type-level or const-level dimension category |
| Typed workspace block | Solver-specific caller-owned scratch state |

The exact representation may use arrays, references, const generics, or dimension marker types. It must not require nightly-only generic const expressions as a baseline requirement.

### 4.3 Owned Arrays and Borrowed Views

The static backend must not force every embedded user to copy data into Loeres-owned arrays.

It should support two integration styles:

#### Owned-array style

Suitable when the application wants Loeres-owned stack/static storage.

```text
FixedVector<N, S>
FixedMatrix<R, C, S>
```

#### Borrowed-view style

Suitable when the application already owns memory.

```text
VectorView<'a, N, S>
VectorViewMut<'a, N, S>
MatrixView<'a, R, C, S>
MatrixViewMut<'a, R, C, S>
```

These names are illustrative. The external requirement is that both owned and borrowed models are supported or explicitly phased by RFC.

Borrowed views must preserve the no-alloc rule.

> **Implemented (RFC 004, v0.8.0).** `loeres-backend-static` provides owned
> `FixedVector<S, N>` and `FixedMatrix<S, R, C>` (scalar-first parameter order;
> `repr(transparent)`; const-assert `N > 0` / `R, C > 0`) behind the `owned-arrays`
> feature, and baseline contiguous static views over caller-owned memory — all
> implementing the RFC 002 access contracts and reporting `DimensionKind::Static`.
> The exact-size row-major matrix-view constructor contract is ADR-020. Advanced
> strided / sub-matrix `static-views` are deferred (RFC 004 §7.2).

### 4.4 Caller-Owned Typed Workspace Paradigm

Device solvers must not allocate hidden scratch memory.

The primary device lifecycle is:

```mermaid
sequenceDiagram
    participant App as Embedded App
    participant Static as loeres-backend-static
    participant Device as loeres-device
    participant Core as loeres

    App->>Static: declare fixed storage and typed workspace
    App->>Device: configure bounded solver policy
    App->>Device: pass problem + &mut workspace + config
    Device->>Core: validate problem contracts and dimensions
    Device->>Device: reset workspace on entry, then execute bounded public solve path
    Device-->>App: result + compact diagnostics
    App->>Device: reuse same workspace on next solve call
```

The public workspace design must include:

| Workspace concept | Requirement |
|---|---|
| Solver-specific type | Workspace type must correspond to a solver family/problem family |
| Caller ownership | Caller constructs and owns the workspace |
| Unique mutable borrow | Solve entrypoint receives workspace by unique mutable reference |
| Lifecycle normalization | Reuse must be governed by reset-on-entry, type-state, or a documented initialization lifecycle |
| Failure-state rule | Any failure-state effect must be explicit; baseline solvers may choose reset-required, always-reusable, or type-state semantics by RFC |
| Size visibility | Workspace memory footprint must be visible through type, associated metadata, or documentation |
| No mid-flight allocation | Solver must not allocate additional hidden buffers |

Raw scratch-buffer APIs may exist only as secondary low-level APIs. They must fail immediately with `WorkspaceTooSmall` or equivalent if the buffer does not satisfy the required layout.

Workspace lifecycle semantics are part of the public device contract. A solver must not silently reuse partially mutated scratch state without a documented initialization rule. The public lifecycle must therefore expose one of the following design patterns by RFC:

- a reset method that transitions or normalizes the workspace before use;
- a type-state style ready/dirty workspace distinction;
- or a documented initialization lifecycle proving that every solve fully overwrites all mutable workspace regions before reading them.

The baseline selected by RFC 005 is the always-reusable pattern: the solve path normalizes required scratch state at entry, so callers do not perform a separate reset step after success, error, or non-convergence.

> **Implemented (RFC 005, v0.9.0).** The selected baseline is the **always-reusable**
> pattern (the third option above): `DeviceWorkspace::reset_for_entry` normalizes the
> workspace at the start of every solve (overwrite-on-use), so the workspace is
> reusable after success, after error, and after non-convergence with no separate
> caller reset step. The lifecycle is `DeviceWorkspace` (reset) plus the
> always-available `DeviceWorkspaceDiagnostic` (compact `DiagnosticSnapshot`), with
> `WorkspaceFor<P>` associating a problem family with its workspace type and
> `required_workspace_bytes` footprint. Size visibility is by `size_of` /
> `required_workspace_bytes` (RFC 006 §7.1). This is verified by reuse-after-error
> and reuse-after-non-convergence tests.

### 4.5 Deterministic Entrypoints

`loeres-device::solve` must expose deterministic entrypoint categories.

The external configuration category space includes:

| Configuration category | Meaning |
|---|---|
| `MaxIterations` | Hard cap for iterative work |
| `TolerancePolicy` | Residual/objective/constraint tolerance categories |
| `ConditionPolicy` | Ill-conditioning threshold categories |
| `TimingMode` | Early-exit vs constant-iteration behavior |
| `InputValidationPolicy` | Boundary validation settings |
| `DiagnosticPolicy` | Compact diagnostics on/off or detail level |

Device solve configuration values such as maximum iteration count, tolerance thresholds, condition thresholds, timing mode, and diagnostic level, when present, should be runtime configuration fields rather than type-level const generics. Const generics are reserved primarily for dimensions, memory layout, and workspace sizing. This avoids compiling separate solver machine code for every ordinary policy value while still preserving static memory bounds.

> **Implemented (RFC 005, v0.9.0).** The baseline runtime config is
> `DeviceSolveConfig<S> { max_iterations: u32, tolerance: S, timing_mode: TimingMode }`
> with a structural `validate` (rejects `max_iterations == 0`, non-finite tolerance,
> and negative tolerance; zero tolerance is allowed). The `MaxIterations`,
> `TolerancePolicy` (single tolerance), and `TimingMode` categories above are
> realized; `ConditionPolicy`, `InputValidationPolicy`, and `DiagnosticPolicy` are
> **not** part of the v0.10.1 baseline — diagnostics flow through the workspace's
> `DeviceWorkspaceDiagnostic` accessor rather than a config policy, and boundary
> validation is the problem's `validate_boundary` plus kernel-side fail-safe checks
> (RFC 006). These remain available for a later config-extending RFC.

Device solve entrypoints must:

- validate public inputs before entering calculation loops;
- respect the configured maximum iteration cap;
- return structured errors rather than panic for expected failure modes;
- avoid hidden allocation;
- avoid required dynamic dispatch;
- avoid background execution;
- avoid server observability hooks.

> **Implemented (RFC 006, v0.10.0/v0.10.1).** `loeres-device::solve` exposes
> `solve_projected_first_order(problem, &mut x, &mut workspace, config) -> Result<DeviceSolveReport, SolverError>`
> for the box/bound-constrained projected first-order baseline (behind `owned-arrays`):
> it validates config, problem boundary, step scale, and iterate/gradient/bound
> finiteness before the loop, respects `max_iterations`, returns structured
> `SolverError` for expected failures, and reports non-convergence as an `Ok` status
> (`DeviceSolveReport` over the RFC 014 `SolveReport`). No hidden allocation, no
> required dynamic dispatch, no background execution.

### 4.6 Timing Modes

Device timing behavior must be explicit.

| Mode | Meaning | Constraint |
|---|---|---|
| Early-exit bounded mode | Solver may stop when convergence is detected before max iterations | Still bounded by maximum iteration cap |
| Constant-iteration mode | Solver runs the configured iteration count and evaluates the convergence criterion at the final iteration | Must not claim cryptographic constant-time |
| Validation-only rejection path | Invalid input exits before calculation loop | Must return structured rejection error |

Constant-iteration mode is useful for timing stabilization and side-channel reduction, but it is not a proof of constant-time execution.

> **Implemented (RFC 005, v0.9.0).** Realized as `TimingMode` (`#[non_exhaustive]`):
> `EarlyExitAllowed` (early-exit bounded mode) is always available;
> `ConstantIteration` (runs the full configured count and evaluates the convergence
> criterion at the final iteration - RFC 029) is gated behind the `constant-iteration` feature. The validation-only
> rejection path is the pre-loop config / boundary / fail-safe validation in the
> RFC 006 kernel, which returns a structured `SolverError`.

### 4.7 Device Diagnostics Without Logging

The device path's diagnostics are the core categories in `loeres::diagnostic` together with the `DeviceSolveReport` and `DeviceWorkspaceDiagnostic` types. They may expose compact diagnostics through result or state types.

Allowed examples:

- number of iterations executed;
- convergence status;
- last residual class;
- conditioning estimate class;
- validation phase failure code;
- dimension mismatch code;
- workspace layout code.

Forbidden examples:

- strings;
- heap-allocated diagnostic reports;
- logging macros as public API;
- tracing spans;
- background telemetry queues.

An optional no-`std` user-provided diagnostic sink may be considered by RFC, but it must be a trait-like data sink that does not require logging frameworks or allocation.

### 4.8 Floating-Point Reference Policy

Device documentation must define a reference target profile for floating-point behavior.

The initial external design reference is:

```text
Reference edge floating-point target:
thumbv7em-none-eabihf
```

Rules:

- A Cargo feature alone must not be described as guaranteeing bit-for-bit determinism across all embedded architectures.
- Target profiles must document FPU assumptions.
- Software-float targets must be treated separately from hardware-float targets.
- Any future bit-for-bit reproducibility claim must be tied to a target profile, compiler settings, scalar family, and solver family.

### 4.9 Device Developer UX Example

The intended device UX is:

1. Select a supported fixed-size problem family.
2. Choose static storage: owned arrays or borrowed views.
3. Construct a typed workspace.
4. Configure max iterations, tolerance policy, and timing mode.
5. Call a deterministic solve entrypoint with `&mut workspace`.
6. Receive structured result and compact diagnostics.
7. Reuse the workspace according to its documented lifecycle. In the v0.10.1 baseline, the next solve normalizes scratch state on entry, so no separate caller reset is required after success, error, or non-convergence.

Illustrative flow:

```text
Caller-owned fixed memory
    -> loeres-backend-static storage/view
    -> loeres-device typed workspace
    -> bounded config: max iterations / tolerance / timing mode
    -> solve with &mut workspace
    -> result: status / solution view / compact diagnostic code
```

This flow is intentionally less dynamic than the cluster flow.

---

## 5. External Threat Validation Rules

### 5.1 Boundary Validation Principle

Public solve entrypoints must validate all externally supplied problem data before entering private calculation loops.

This applies to both cluster and device crates, but the consequences differ:

- Cluster validation protects multi-tenant service availability, data confidentiality, runtime stability, and host resources.
- Device validation protects control-loop availability, bounded execution, memory integrity, and panic-averse behavior.

### 5.2 Public Input Sanitization Policies

Public solve functions must validate the following categories where applicable:

| Validation category | Cluster | Device |
|---|---:|---:|
| Dimension compatibility | required | required |
| Matrix/vector shape compatibility | required | required |
| Finite scalar check for floating-like scalars | required unless skipped through explicit validated/trusted-input policy | required unless scalar family makes it irrelevant, or unless a validated-state wrapper proves prior validation |
| Bounds validity | required where applicable | required where applicable |
| Constraint structure validity | required | required |
| Workspace availability | internal/dynamic or explicit | required before solve loop |
| Iteration cap presence | required for service safety | mandatory |
| Timeout/cancellation budget | recommended/feature-gated | not applicable as runtime mechanism |
| Conditioning threshold | recommended or solver-dependent | required where solver family needs it |
| Unsupported problem family detection | required | required |

Boundary validation may be expensive for large cluster models. The public design must therefore distinguish raw external input from input that has already crossed a validation boundary. The allowed public states are:

| Input state | Meaning | Public consequence |
|---|---|---|
| Raw input | User-provided or deserialized data not yet validated | Full boundary validation required |
| Validated input | Loeres has already validated shape/domain invariants under a recorded policy | Repeated solve calls may reuse validation state if relevant data is immutable or versioned |
| Trusted input | Caller explicitly asserts that data is valid under an application-level trust boundary | Cluster may skip some O(N) scans under explicit policy; device use requires stricter RFC approval |

The exact representation may be wrapper types, builder states, validation tokens, or policy objects. The key external rule is that validation bypass must be explicit, visible in the public API, and impossible to trigger accidentally through a default solve call.

### 5.3 Fail-Safe Semantics

When invalid or adversarial input is encountered, Loeres must fail closed.

Fail-safe behavior means:

- no panic for expected invalid input;
- no infinite loop;
- no hidden allocation attempt in device crates;
- no silent truncation of dimensions;
- no unchecked division by zero;
- no best-effort solve after validation has identified unsupported structure;
- no use of uninitialized workspace regions;
- no fallback from device path to cluster path.

The public result must identify the failure category through a structured error.

For device solvers, fail-safe semantics include workspace state. If a solve fails after mutating its workspace, the workspace must be considered reset-required unless the solver explicitly documents that the failure leaves it ready for immediate reuse. No public device API may silently continue using a poisoned workspace as if it were freshly initialized.

For cluster batch solvers, fail-safe semantics include failure isolation. A bad model inside a batch should produce an item-level failure outcome, not a whole-batch failure, unless the batch itself could not be represented, scheduled, or safely executed.

### 5.4 Cluster Threat Rules

Cluster APIs must treat user-submitted models as potentially hostile.

Public cluster rules:

| Threat | External design response |
|---|---|
| Memory exhaustion | batch limits, model size limits, allocation failure reporting, optional service policy |
| CPU exhaustion | execution budgets, cancellation, timeout, batch fairness |
| FFI compromise | opt-in FFI gateway, audited boundary, default-off native adapters |
| Cross-tenant leakage | no global mutable solver state exposed by default; observability redaction policies by RFC |
| Non-finite adversarial values | boundary validation and structured rejection |
| Ill-conditioned models | solver-specific conditioning policy and structured failure |
| Bad item inside batch | per-item failure outcome by default, not automatic whole-batch failure |
| Repeated expensive validation | explicit validated/trusted input state; never implicit skipping |

### 5.5 Device Threat Rules

Device APIs must treat externally supplied sensor/control data as potentially hostile or corrupted.

Public device rules:

| Threat | External design response |
|---|---|
| Infinite loop trigger | mandatory maximum iteration cap |
| Heap exhaustion | no heap allocation |
| Stack misuse through large copies | borrowed APIs and explicit `&mut` workspace lifecycle |
| Buffer overflow | fallible access contracts and bounded storage wrappers |
| Division-by-zero path | scalar capability stratification and guarded domain validation |
| Timing manipulation | bounded mode and optional constant-iteration mode |
| Non-finite values | finite validation where scalar family supports it |
| Unsupported structure | structured rejection before calculation loop |

### 5.6 Panic-Averse Release Gates

Device public solve entrypoints must be subject to panic-averse release gates.

The external contract is:

- `unwrap` and `expect` must not appear on public device solve paths except in reviewed unreachable proof contexts accepted by RFC.
- Indexing paths must use bounds-aware or statically bounded access patterns.
- Panic-detection tooling may be used in CI.
- Such tooling is a release gate, not a mathematical proof of panic freedom.
- Any known limitation of the gate must be documented.

### 5.7 Error and Diagnostic Disclosure

The public error topology must provide enough information for safe response without leaking internal solver invariants.

Cluster may expose richer diagnostics and observability, subject to privacy policy and feature gates.

Device must expose only compact data-oriented diagnostics.

---

## 6. External Design Decisions

### ED-001: The Crate Workspace Is the Public Boundary

Decision: Loeres publishes five library crates, `loeres`, `loeres-backend-std`, `loeres-backend-static`, `loeres-cluster` and `loeres-device`, and one command-line crate, `loeres-cli` (RFC 064), which sits above them.

Rationale: This makes environment separation visible to downstream developers and enforceable by Cargo dependency direction.

### ED-002: Crate Selection, Not Runtime Mode Selection

Decision: Users choose server or edge behavior by depending on the appropriate crate.

Rationale: Runtime mode switches would hide environment assumptions and risk accidental dependency bleed.

### ED-003: Core Defines Capability Categories, Not Storage

Decision: `loeres` defines scalar, vector, matrix, problem, solver, dimension, error, and diagnostic contracts. It does not define concrete storage.

Rationale: Storage belongs to backends. Core must remain shared and no-alloc.

### ED-004: Scalar Capabilities Are Stratified

Decision: Scalar requirements are split into `BaseScalar`, `OrderedScalar`, `FiniteScalar`, `DivisibleScalar`, `MetricScalar`, and `AdvancedNumericalScalar`. `BaseScalar` excludes ordering; `OrderedScalar` owns comparison, `min`, `max`, and `clamp`. Overflow detection is its own capability, `AccumulateScalar`, and `FloatScalar` marks relative-step scalars (RFC 077). Fixed-point support remains an optional extension, not a baseline scalar tier.

Rationale: Edge solvers should not be forced to support expensive or unavailable numerical operations unless the selected solver requires them. Keeping ordering out of the base tier also lets storage/access contracts use arithmetic values without imposing projection or comparison semantics.

### ED-005: Device Workspace Is Typed and Caller-Owned

Decision: Device solvers use caller-owned typed workspaces as the primary public model.

Rationale: This exposes memory footprint, prevents hidden allocation, and makes solver memory reviewable before execution.

### ED-006: Device Diagnostics Are Data, Not Logs

Decision: Device diagnostics are compact numeric/status data carried by results or state, not logging framework output.

Rationale: Embedded users need debugging signals without pulling in `std`, allocation, formatting, or logging frameworks.

### ED-007: Floating-Point Reproducibility Is Target-Scoped

Decision: The design defines reference target profiles and forbids broad bit-for-bit reproducibility claims in v0.x.

Rationale: Floating-point behavior depends on ISA, compiler, scalar family, FPU availability, and solver design.

### ED-008: FFI Is Cluster-Only and Default-Off

Decision: Native solver gateways may exist only in `loeres-cluster` and server backends behind explicit feature gates.

Rationale: FFI is incompatible with the safety and audit profile of the edge baseline.

### ED-009: Core Access Module Avoids Heavy Linear-Algebra Semantics

Decision: The public core vector/matrix contract module is named and described as an access-contract layer, not a linear-algebra kernel layer.

Rationale: Core must expose shape, indexing, borrowing, and fallible access. Heavy operations such as factorization, BLAS-like multiplication, sparse traversal kernels, and preconditioners belong to backend or solver RFCs.

### ED-010: Public Error and Diagnostic Categories Are Semver-Extensible

Decision: Public error and diagnostic enums should be non-exhaustive unless an RFC records a closed ABI reason.

Rationale: The solver family will grow. New public error categories should not force downstream users to rewrite exhaustive matches in ordinary semver-compatible releases.

### ED-011: Device Workspace Failure Semantics Are Explicit

Decision: Device workspace reuse must be governed by an explicit lifecycle. A solver RFC may choose reset-required, always-reusable, or type-state semantics, but it must document and test the chosen behavior. The Milestone 2 baseline chosen by RFC 005 is always-reusable: `reset_for_entry` normalizes required scratch state at solve entry, so no separate caller reset is required after success, error, or non-convergence.

Rationale: Solver internals may partially mutate scratch regions before detecting singularity, ill-conditioning, or numerical-domain violations. Reuse must be explicit and safe; the current device baseline achieves this by overwrite-on-use normalization and reuse-after-failure tests.

### ED-012: Device Policy Values Are Runtime Configuration, Not Type-Level Solver Identity

Decision: Device execution policy values such as iteration caps and tolerance thresholds should be runtime configuration fields. Const generics are reserved for dimensions and memory layout.

Rationale: Encoding ordinary policy values at type level risks monomorphization bloat and excessive flash usage on microcontrollers.

### ED-013: Cluster Batch Failure Is Per-Item by Default

Decision: Batch solve APIs return individual outcomes for individual models by default.

Rationale: Multi-tenant and high-throughput workloads must isolate failures. One malformed or ill-conditioned model should not invalidate unrelated batch items.

---

### ED-014: Solver Outcome Is a Status/Error Split

Decision: A bounded solve returns `Result<SolveReport, SolverError>`. The `Ok`
side carries a `SolveStatus` (`Converged` / `NotConverged`) with a
`TerminationReason`; the `Err` side carries a `SolverError`. Non-convergence —
including reaching the iteration cap — is a **status**, not an error. (RFC 014.)

Rationale: Boundary rejection and fail-safe conditions are genuine failures and
belong in `Err`; a bounded run that simply did not converge is expected,
recoverable information and belongs in `Ok`. Conflating them forces callers to
treat normal progress as exceptional and bloats the error type.

---

### ED-015: Core Owns Access Contracts and Simple Contiguous Views Only

Decision: `loeres` owns the storage-agnostic access traits, a simple
contiguous row-major view, and an **optional** contiguous fast-path surface.
Column-major, strided, and sub-matrix views are **not** in core; they belong to
`loeres-backend-static` (the `static-views` feature, RFC 004) and to the dynamic
backend. Access failures map onto the existing `SolverError` set, and core admits
no overlapping mutable views. (RFC 002.)

Rationale: Keeping core to access plus simple contiguous views avoids turning the
shared contract into a storage-layout RFC, while the optional fast path lets a
kernel branch once into contiguous storage without making per-element fallible
access expensive. *(Design finalized in v0.6.1; implemented in v0.7.0.)*

---

## 7. RFC Roadmap Derived from This External Design

RFCs 001-018 were implemented and shipped through v0.20.0. RFCs 019/020/021
are implemented and shipped in `0.20.2`, which released 2026-07-30 under RFC
021's conditional-finalization protocol. The detailed roadmap is normative for
sequencing/status and records historical departures.

| RFC range | Implemented external-design contribution |
|---|---|
| 001-003, 014 | Scalar/access/error/diagnostic/solver contracts and status/error split. |
| 004-006 | Static storage, poison-free caller-owned workspace, and bounded device PFO kernel. |
| 007-009 | Dynamic dense/CSR storage, cluster orchestration, metadata observation, safe mock gateway. |
| 010-011 | Verification command governance and target-profile evidence classes. |
| 012-013 | Validation vocabulary and bounded cross-layer conformance fixtures. |
| 015-017 | Process-local validation cache, one dynamic PFO kernel, and cache/trust conformance. |
| 018 | Cluster solve test maintainability; no public design change. |
| 019-021 | Shipped `0.20.2` finalization: release integrity, normative documentation currency, and fail-closed release sequencing under RFC 021's conditional-finalization protocol. |

### 7.1 Milestone 1: Core and Mathematical Interfaces

| RFC | Scope |
|---|---|
| RFC 001 | Stratified scalar capability model; exact method names; primitive scalar implementations; optional advanced capabilities |
| RFC 002 | Vector/matrix access contracts; dimensions; fallible access; static dispatch; layout-neutral extension traits; `access` module naming and non-kernel guarantees |
| RFC 003 | Allocation-free errors, statuses, state summaries, compact diagnostics, non-exhaustive enum policy, and byte-size budget tests |
| RFC 014 | Core solver outcome/status taxonomy (SolveStatus / StepOutcome / TerminationReason); device and cluster report derivation |

### 7.2 Milestone 2: Static Backend and Device Interface

**Complete (v0.10.1).** RFC 004/005/006 are implemented and in `rfcs/done/`.

| RFC | Scope | Status |
|---|---|---|
| RFC 004 | Const-generic owned storage, borrowed views, dimension markers, stable Rust limitations | Implemented (v0.8.0) — `FixedVector` / `FixedMatrix` (`owned-arrays`) + contiguous static views; ADR-020 |
| RFC 005 | Typed workspace lifecycle, sizing visibility, reset/poison semantics, low-level raw scratch fallback rules | Implemented (v0.9.0) — `DeviceWorkspace` / `DeviceWorkspaceDiagnostic` / `WorkspaceFor`, `DeviceSolveConfig` / `TimingMode`, `WorkspaceFootprint`; always-reusable policy |
| RFC 006 | First device solver family, deterministic entrypoint categories, runtime policy configuration, timing modes, panic-averse gate plan | Implemented (v0.10.0, hardened v0.10.1) — box/bound projected first-order kernel; `panic-audit` gate |

### 7.3 Milestone 3: Dynamic Backend and Cluster Interface

| RFC | Scope | Status through v0.20.0 |
|---|---|---|
| RFC 007 | Dynamic dense/sparse storage adapters and third-party backend adapter boundaries | Dense/CSR implemented; native adapters deferred |
| RFC 008 | Sync/batch/async orchestration, cancellation, timeout, parallelism controls, per-item failure semantics | Implemented |
| RFC 009 | Observability, redaction, and optional FFI gateway policy | Metadata observer and safe mock seam implemented; native adapter and broad isolation evidence deferred |
| RFC 012/015 | Validation vocabulary and process-local identity/epoch evidence cache | Implemented; not persistent/distributed |
| RFC 016 | First dynamic projected-first-order model and kernel | Implemented; one narrow solver family |
| RFC 013/017 | Cross-layer and cache/trust conformance | Enforced bounded smoke fixtures only |

---

## 8. Acceptance Checklist

This external design is accepted only if the following are true:

| Check | Status |
|---|---|
| Defines all six published crates | Required |
| Defines dependency direction and forbidden edges | Required |
| Defines feature matrices for all crates | Required |
| Defines cluster and device target profiles | Required |
| Keeps `loeres` no-`std` and no-`alloc` | Required |
| Keeps device public API no-`std` and no-`alloc` | Required |
| Avoids baseline `dyn Trait` in edge-facing design | Required |
| Uses stratified scalar capability categories | Required |
| Defines storage-agnostic vector/matrix categories | Required |
| Defines allocation-free error topology | Required |
| Defines cluster dynamic problem UX | Required |
| Defines cluster orchestration and observability categories | Required |
| Defines static storage and typed workspace UX | Required |
| Defines deterministic device entrypoint categories | Required |
| Defines external threat validation rules | Required |
| Defines semver-extensible public error/diagnostic categories | Required |
| Defines error/diagnostic size-budget obligation for RFC 003 | Required |
| Clarifies `access` contracts as non-kernel core surface | Required |
| Defines validation-state policy for repeated solve calls | Required |
| Defines workspace reset/poison semantics for device | Required |
| Defines runtime policy configuration rule for device | Required |
| Defines per-item failure semantics for cluster batch APIs | Required |
| Clarifies baseline vs advanced static views | Required |
| Avoids concrete solver implementation details | Required |

---

## 9. Open Questions for RFC Phase

The following questions are intentionally left to RFCs:

1. **(Resolved by RFC 001, v0.6.0.)** The six scalar traits and their method signatures are defined and implemented in `loeres::scalar` (with `f32`/`f64` baseline impls); `AdvancedNumericalScalar` is non-baseline for primitives.
2. **(Resolved by RFC 001, v0.6.0.)** Ordering is split into a dedicated `OrderedScalar` tier: `BaseScalar` requires only `PartialEq` (not `PartialOrd`), and `min` / `max` / `clamp` live on `OrderedScalar` with a pinned NaN-propagating contract for floating-point types.
3. **(Resolved for a baseline by RFC 041.)** `Q32<FRAC_BITS>` ships behind `fixed-point-hooks`.
4. Exact representation of static dimensions without relying on unstable generic const expressions.
5. **(Resolved in design — RFC 002, v0.6.1; ED-015.)** Core owns simple contiguous row-major views plus an optional contiguous fast path; column-major / strided / sub-matrix views belong to `loeres-backend-static`'s `static-views` feature (RFC 004). Implemented in v0.7.0.
6. **(Resolved by RFC 003, v0.4.0.)** `DiagnosticSnapshot { code, iteration, primary_index, secondary_index }` is fixed, `Copy`, and compile-time size-budgeted (≤ 16 bytes).
7. **(Resolved by RFC 003, v0.4.0.)** Public error and diagnostic enums (`SolverError`, `DiagnosticCode`) carry `#[non_exhaustive]`, enforced by the `xtask check-rfcs` source audit.
8. **Resolved for the baseline (RFC 005/006).** Typed workspace is normalized
   on entry and remains reusable after success, failure, or non-convergence.
9. **Partially resolved (RFC 010/011; RFC 019 recovery).** Panic audits and
   target gates provide panic-averse evidence, not formal proof; the package
   release gate remains fail-closed.
10. **Resolved as scoped policy (RFC 011).** Compiler/target assumptions live in
    the profile manifest with mandatory, advisory-installed, and documented-only
    evidence classes.
11. Dynamic dense/CSR adapters ship; exact `ndarray`, `nalgebra`, SIMD, and
    native-library adapter strategy remains open.
12. **Resolved for baseline telemetry (RFC 009), residual for multi-tenancy.**
    Bounded metadata categories and redaction ship; broad tenant isolation
    evidence does not.
13. **Resolved for the implemented cache boundary (RFC 012/015/017).** Identity,
    epoch, scope, and finite evidence are explicit and fail closed; a broader
    bypass/unsafe policy remains future.

These are not omissions. They are intentionally deferred because they belong to RFC-level design.

---

## 10. Summary

Loeres external design establishes a strict public boundary between server and edge optimization. Version 1 consolidates this boundary with semver-safe errors, explicit validation states, workspace reset/poison semantics, runtime policy configuration, and cluster batch failure isolation.

The cluster side is dynamic, observable, parallelizable, and integration-rich.

The device side is static, explicit, bounded, no-alloc, and panic-averse.

The core side is mathematical, storage-free, no-alloc, and capability-oriented.

RFCs 001-018 form the historical shipped v0.20.0 baseline. RFCs 019/020/021
shipped in `0.20.2` under RFC 021's conditional-finalization protocol, which
released 2026-07-30. RFC 024 retires that protocol's apparatus from ordinary
development: the currency block at the top of this specification records this
tree's identity and the release whose post-release commit most recently moved
the lineage field, not release status, so it stays true without a post-tag
edit.
