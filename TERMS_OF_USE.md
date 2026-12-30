# Terms of Engineering Use

This document states the engineering limitations of Loeres for integrators
evaluating it in real systems. It complements — and does not replace or modify —
the warranty disclaimer and limitation of liability in the
[Apache License 2.0](LICENSE), sections 7 and 8. It is engineering guidance, not
legal advice.

An integrator evaluating Loeres may be considering edge or control-adjacent
work — robotics, model-predictive control, industrial controllers, medical IoT.
Those domains carry qualification obligations, and **Loeres makes no claim of
fitness for any of them.** This document records precisely what the project does
and does not establish, so that an integrator can tell the difference.

## No safety certification

Loeres holds **no** safety certification and has not been assessed against any
functional-safety or medical-device standard, including but not limited to
IEC 61508, ISO 26262, IEC 62304, EN 50128, and DO-178C.

No artifact in this repository — no test result, verification gate, release
evidence bundle, or conformance fixture — constitutes evidence of compliance
with any such standard. Producing certification evidence is the integrator's
responsibility and requires work this project has not performed.

## Panic-averse is not panic-free

The project engineers against panics and mechanically checks for them: the
`no_std` production crates are scanned for `unwrap`, `expect`, `panic!`,
`todo!`, and `unimplemented!`, the core forbids `unsafe`, and public solve paths
use fallible access rather than indexing.

These are **panic-averse evidence, not a proof of panic freedom.** The project
states this deliberately and repeatedly (RFC 010, RFC 011, requirements
PANIC-004, ADR-014). No entrypoint in Loeres is documented as formally proven
panic-free, and no such claim may be inferred from a passing gate.

## Determinism is target-scoped

Bounded iteration counts, caller-owned workspaces, and fixed memory footprints
are real properties of the device path. **Bit-for-bit numerical reproducibility
across targets is not.**

Target evidence is classified as mandatory, advisory-installed, or
documented-only (RFC 011). A profile appearing in the manifest does not mean it
was executed. Passing the mandatory profiles does not establish universal
cross-target numerical identity, worst-case execution time, or panic freedom.
Any timing or reproducibility claim an integrator needs must be re-established
on that integrator's target, toolchain, and compiler settings.

Constant-iteration mode stabilizes iteration count. It is **not** cryptographic
constant-time execution and must not be relied on for side-channel resistance.

## Narrow numerical scope

The implemented solver breadth is **one** projected-first-order family, on both
the device and cluster paths, in two forms: over a box, and over a box together
with linear inequalities `Ax <= b` (a quadratic program, RFC 027). `loeres::problem`
defines a storage-agnostic quadratic-program contract. No SOCP contract exists,
and no LP, SOCP, interior-point, or ADMM solver ships. The limits of the
constrained (quadratic-program) kernels are:

- **LP is expressible (`Q = 0`), without a convergence guarantee, and a
  `Converged` result need not be optimal.** `Converged` says that the returned
  point passed a test of each variable alone: no single variable is more than
  `tolerance` from its best value, the others held, with each constraint at its
  limit priced into that judgement (RFC 081). Along a nearly flat edge of a
  linear program such a point can be far from the optimum.
  Convergence is not guaranteed, for two distinct reasons
  distinguishable by `projection_cap_hits`: the projection's sweep cap can bind
  (`projection_max_sweeps`, nonzero `projection_cap_hits`), or — since a linear
  objective has no curvature to bound the step from above — a fixed step must
  traverse the whole distance to the optimum, so a wide feasible region with a
  small step scale exhausts `max_iterations` with **zero** cap hits. The remedy
  for the second is to scale the step to the problem's extent.
- **Infeasibility is not detected as a status — there is a heuristic hint, and it
  is wrong in both directions.** A polyhedron with no point that meets every row
  within `projection_tolerance` is reported as `NotConverged`, with a positive
  `max_constraint_violation` that does not shrink as the projection cap is
  raised. **One that is empty by less than that can read `Converged`.** It can
  also end in an **error**: the projection's multipliers grow at every sweep, and
  the solve returns an error if a value leaves the scalar's range. Over `Q32`
  that happens at a large enough cap; over `f32` and `f64` it takes extreme
  magnitudes.
  The solve record additionally carries `infeasibility_evidence`, set only at an
  outer step within `tolerance` whose final projection hit its sweep cap, when the cap is
  at least 64 sweeps, the largest Hildreth multiplier at the final sweep is at
  least 1.9 times its midpoint value, and the violation is not shrinking and
  exceeds `projection_tolerance` (RFC 034). Measured on random problems: it is
  **set on about 3 in 100,000** feasible near-parallel problems and **2 in
  10,000** feasible thin slivers, which are wedges whose projection needs far more
  sweeps than the cap and which nothing computed inside the cap can tell from an
  infeasible system; and it **misses** most weakly infeasible ones (set for 15% of
  random infeasible polytopes at a cap of 100 sweeps, 45% at 3000, and about 86%
  of the strongly infeasible ones at 3000). **Do not use it for control flow.**
  The batch path carries this too (RFC 042), for an item whose problem had
  linear inequalities, under the same warning — never for control flow, wrong
  in both directions.
  `Converged` on a constrained solve is a test of the returned point: no
  constraint is broken, **as computed**, by more than `projection_tolerance`,
  and each variable passes the test above. A constraint counts as at its limit
  when it is within `projection_tolerance + tolerance ×` its smallest non-zero
  coefficient of it. A projection that was cut off does not refuse a point that
  passes. A solve that does not pass reports `NotConverged` and still returns its
  last iterate.
- **That does not make the point a minimum, or the projection exact.** The
  projection's stopping test is on how little one sweep moved, on how far a row
  is broken and on how far short of its limit a row it holds stops, so it can be
  met far from the true projection. With `Q = I`, `c = (-1, 0)`, the rows `x₂ <= 0`
  and `1e-11 x₁ <= x₂`, a start of `(1, 0)`, a step of `1` and tolerances of
  `1e-10`, a solve is `Converged` at `(1, 1e-11)`; the minimum is `(0, 0)`.
- **A violation can be hidden by rounding.** Over `f32` and `f64` the row sums
  are rounded to nearest, so a violation that is small beside a row's terms can
  compute as `0`: `x₁ + x₂ <= 1e9` at `(1e9, 1e-8)` does. Over `Q32` each row is
  rounded up. The tolerance is absolute, in the row's own units: where values
  are near `1e4` or more, raise `projection_tolerance` and `tolerance`.
- **The projection is inexact by design.** It converges linearly at a rate set
  by the angles between constraint normals, and nearly parallel constraints can
  make the inner cap bind routinely: a problem with constraints within about 1%
  of parallel mostly ends without converging. A cap hit is not an error: read
  `projection_cap_hits` and `max_constraint_violation` on the typed entrypoint.
  A projection that was cut off can still show a violation of `0`.
- **The step size is bounded, not chosen for you.** For symmetric positive
  semidefinite `Q`, `curvature_bounds()` returns `U = max_i sum_j |Q_ij|`
  (`U >= lambda_max`) and `L = max_i Q_ii` (`L <= lambda_max`), each up to
  rounding over `f32` and `f64`. A step `step_scale < 2 / U` converges, in exact
  arithmetic, **when the projection is exact**: over a box alone it is, and over
  linear inequalities it is not, so **no convergence claim is made there**. A
  step `step_scale >= 2 / L` **can diverge**, and both constrained kernels reject
  it as `InvalidInput`, also where a bound would have held it. The band
  `2 / U <= step_scale < 2 / L` is **accepted and no claim is made** (it holds
  steps that converge and steps that do not). `suggested_step_scale()` returns
  `1 / U`: not tuned to the problem, and **nothing calls it on your behalf**. Both bounds
  are meaningless unless `Q` is
  symmetric positive semidefinite. **None of this applies to an LP (`Q = 0`)**:
  `U = 0`, so `suggested_step_scale()` returns `NumericalDomain` rather than a
  number, correctly — there is no curvature-derived step to offer. That is not
  the same as no safe step existing: see the LP bullet above for the step rule
  that does apply.
- **The rate is stated in form, not as a number.** With an exact projection, `Q`
  positive **definite** and `step_scale` in `(0, 2 / U)`, the iteration contracts
  linearly by `max(|1 - a*lambda_min|, |1 - a*lambda_max|)` (`a` the step). The
  library computes neither `lambda_min` nor `lambda_max`, so it gives no numeric
  rate; for a merely semidefinite `Q` no rate is claimed.
- **`Q` must be symmetric positive semidefinite.** Every solve refuses a
  negative diagonal entry, however small; where it is rounding noise, write
  zero. The cluster solves also check, before the first step,
  that `Q` is exactly symmetric and, over `f32` and `f64`, positive
  semidefinite; they skip a check you vouch for, and above 4,096 variables they
  run neither and refuse you unless you vouch. **On a device, and over fixed
  point for semidefiniteness, it is your promise and is not verified.** The
  semidefiniteness check has a tolerance, which does not cover the diagonal: a
  `Q` indefinite by less than it elsewhere passes.
- **Device and cluster agree within tolerance, not bitwise** (RFC 013).

Conformance evidence is a **bounded smoke corpus** — small, fixed dimension.
It is not broad numerical parity, adversarial-input coverage, large-N
validation, ill-conditioning characterization, or throughput evidence.

## Server-side boundaries

Observability is metadata-only and redacted by default; it reduces disclosure
risk but does **not** by itself establish multi-tenant isolation. No
multi-tenant stress or isolation evidence exists.

The gateway surface is a safe mock only. No native or FFI adapter ships, and
enabling the `ffi-gateway` feature does not provide one or discharge the
memory-ownership, licensing, thread-safety, and failure-containment obligations
a real adapter would require.

Validation evidence caching is process-local. It is neither persistent nor
distributed, and it never skips per-call current-iterate or hot-loop
numerical-domain checks.

Worker-panic containment applies only when the host process uses
`panic = "unwind"`. Under `panic = "abort"`, a panic aborts the process and no
containment is promised.

## Pre-1.0 and unpublished

Loeres is pre-1.0. The public API carries no stability guarantee, and breaking
changes may land in any `0.x` release. A `1.0` release requires explicit
project-owner sign-off and has not occurred.

The version of record is the repository release tag. Repository state alone does
not establish registry publication.

## Integrator responsibility

If you deploy Loeres in a system where failure can cause harm, you are
responsible for hazard analysis, requirements qualification, target-specific
verification, timing characterization, numerical validation against your own
problem set, and any certification evidence your domain requires.

Use the project's own scope statements as a starting point for that work, not as
a substitute for it. Where this document and any other project document
disagree, the more conservative reading governs, and the discrepancy should be
reported as a defect.
