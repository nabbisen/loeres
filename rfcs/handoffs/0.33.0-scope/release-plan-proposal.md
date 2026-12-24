# `0.33.0` — scope and release plan

**Architect, 2026-12-23. Status: authorized by the owner, 2026-12-23**, with §6's three
recommendations. `scope-and-decision-points.md` beside this file records the authorization in its
Amendment 5 and states the cut trigger in force.

## 1. Summary

**Theme: `Converged`, `checked` and `solved` mean what they say.**

The previous scope found no work queued under `crates/`, and that was true of what had been
written down. It was not true of the code. An audit of all six published crates against the owner's
two tests — clean, safe, secure, robust, sophisticated; and no user confused or misled — found
places where the library or the binary reports success, or records a check, that is not so.
`crates/` is unchanged since `0.32.1`, so **every finding below is in the newest published release**.

`0.33.0` fixes those. It does not add breadth. A second cycle, `0.34.0`, takes the meaning of
`tolerance` and the usability of the API.

## 2. Findings that define the scope

**Evidence:** *run* = reproduced by the architect with a probe or the built binary; *read* =
confirmed in source; *reported* = found by a delegated audit and not yet re-checked.

### 2.1 A success or a check is claimed and is false

| # | what happens | where | evidence |
|---|---|---|---|
| F1 | A `Q32<24>` constrained solve starting **at the optimum** returns `Converged` at objective `25.9`; the optimum is `0`. An intermediate sum saturates. `Q = 100·vvᵀ`, `v = (1,1,-1,-1)`, box `[-1,1]`, step `0.004`. | `QuadraticObjective::gradient_into` | run |
| F2 | `require_positive_semidefinite` returns `Ok` for indefinite matrices: `[[0,.003],[.003,0]]` in `Q32<16>`; `[[0,1e-200],[1e-200,0]]` and `[[inf,0],[0,-5]]` in `f64`. It also accepts `[[NaN]]`. | `require_positive_semidefinite` | run |
| F3 | The device box solve returns `Converged` for a box with no points (`lo = 5`, `hi = -5`) when the problem's `validate_boundary` returns `Ok`. The cluster and constrained kernels check this themselves. | `solve_projected_first_order` | run |
| F4 | `ValidationCoverage::new(ValidationScope::ALL, …)` records positive semidefiniteness as checked. No check ran. | `ValidationCoverage::new` | run |
| F5 | `Q32` curvature bounds saturate, so the "provably convergent" suggested step is divergent (`100·ones(4)`: bound `128`, true `400`). | `curvature_bounds` | run |
| F6 | `Q32::from_f64(NaN)` is `0`. | `Q32::from_f64` | run |
| F7 | `TimingMode::ConstantIteration` promises timing stability; the inner projection still stops early, so work depends on the data. | `dykstra_project` | read |
| F8 | After a cancelled constrained solve, `x` holds an unprojected intermediate point that can be far outside the box. | constrained kernels, both paths | read |
| F9 | Supplied cache evidence skips a scan even under `ValidateAllInputs`. | `model_finite_cache_from_options` | reported |

### 2.2 The command-line tool and first contact

| # | what happens | evidence |
|---|---|---|
| U1 | A solution of `3e-7` prints as `x = [0.000000]`, `status = 0 (solved)`. | run |
| U2 | An infeasible problem that stopped after **1** iteration is told "the outer loop did not stabilize within `max_iterations` = 5000", sending the user to the wrong setting. | run |
| U3 | A sugar-form file of about 500 KB asks for 20 GB and the process aborts, with an exit status outside the documented six. | read (audit ran it) |
| U4 | `--help` and the crate README do not let an installed user write a problem file. | reported |
| U5 | The `README.md` Quick Start dependency snippets omit `loeres`, which the code beneath them imports; the device snippet also omits `owned-arrays`, without which there is no solve kernel. Fixed in S1. | built |

### 2.3 One finding this plan documents rather than fixes

**`Converged` can be far from the optimum.** `tolerance` bounds how far the iterate moved in one
step, not the distance to the answer. `Q = diag(1, 1e-8)` at tolerance `1e-6` returns `Converged`
after one iteration at `(0, 1e-6)`; the optimum is `(0, 100)` (run). RFC 006 decided this criterion,
and no document a user reads says what it means. `0.33.0` says so on every `tolerance` field and in
both user guides. Changing the criterion is `0.34.0`'s design question.

## 3. What is in `0.33.0`

| slice | design | content |
|---|---|---|
| S0 | none | **Tooling, not a version event, lands at once.** `watch-runs` must not give up when a path-filtered workflow is correctly absent: it reported FAIL, and read no result, on every push that left `CHANGELOG.md` alone. The tag-dependent test must name a tagless checkout as its cause. |
| S1 | none | **Documents, lands at once.** U5; the requirements specification's statement that there is no command line; `loeres-cli` absent from all three specifications; `verification.md` and `development.md` on the adversarial suite and gate count. |
| S2 | RFC 077 | **Fixed-point arithmetic cannot report success over a saturated value** — F1, F5, F6 and the `Q32` cases of F2. Where an answer cannot be established, refuse. |
| S3 | RFC 078 | **What a kernel and a check may claim** — F2 (`f64`), F3, F4, F7, F8, F9. |
| S4 | RFC 079 | **The command-line report** — U1 to U4, and shape errors that say what to fix; from review 218, a `NaN` in `quadratic` refused as asymmetry. |
| S5 | none | `tolerance` documented (§2.3); crate-level documentation that is false about its own crate. From the S1 review: the stale sentences in `conformance/README.md`, `conformance.rs`, `development.md` and `CONTRIBUTING.md`, and `watch-runs` refusing every `push` trigger it cannot classify (a bare `push:` is skipped silently today). From review 219: four small command-line items. Handoff: `s5-implementation-handoff.md`. |
| S6 | RFC 080, Amendment 1 | **Added 2026-12-24, authorized by the owner.** Claims that promise more than the code does, and two command-line messages; found by the verification before the cut. The cut now waits for S6 (`scope-and-decision-points.md`). Handoff: `../080-guarantees-the-code-does-not-give/implementation-handoff.md`. |

**Out, and where it goes.** To `0.34.0`: the convergence criterion; a `loeres-device` without `owned-arrays` offering no solve kernel and no message that says why; time budgets that stop a running
job; `max_parallelism` defaulting to one thread under `Parallel`; first-solve ergonomics
(constructors, a ready-made problem type, missing derives and accessors); inert features and dead
public surface; crate pages with tested examples; from the RFC 078 philosophy test, the name
`BatchItemOutcome::Solved` for an item that may not have converged, and a `NotApplicable` record that
satisfies no required scope; from review 216, an overflowed gradient over floats reaching the user as
`NonFiniteInput`; from review 217, a box step that lands on the bound when `α·gᵢ` alone overflows.
From review 220: `watch-runs` not reading `.yaml` workflow files; the device kernels accepting a zero
tolerance that the cluster kernels refuse; rustdoc links to feature-gated items with default
features; the `loeres` binary and library sharing one documentation path.
From RFC 080: the projection's stopping test; the definiteness check's tolerance; the refusal of steps
that would converge; a violation that rounding hides.
From the S6 review: the "numbers are too large" message for a row that is small beside its
right-hand side; the absent `alloc` gate (REL-002, AC-016); per-item elapsed time on the observed
batch path; and a slice before every cut that reads the release for what it promises.
Not scheduled: new problem classes. The
destination sequence's own deferred phases keep their triggers. No register trigger has fired.

## 4. Order, roles and exit criteria

1. **Authorize** this plan.
2. **S0 and S1** land on `main`.
3. **Design:** the architect writes RFCs 077, 078 and 079. Each is accepted before its slice starts.
4. **Implement** in the order S2, S3, S4, S5, by the implementation role, one reviewed slice at a
   time. S2 goes first: it holds the worst finding and the only open technical unknown.
5. **Cut and publish**, each authorized by the owner, by the procedure in `docs/src/development.md`.

**Condition for the cut:** `0.33.0` is cut when S2 to S6 are each reviewed Go, and the
revision's `ci` runs and the release gate pass. This replaces "the first change under `crates/`",
which would otherwise fire at S2 and ship part of the theme.

**Each slice's exit:** the finding's reproduction fails before and passes after, as a test; device
and cluster agree; no `Converged` result changes on the existing corpus unless the slice names it.

No dates, per this project's calendar policy.

## 5. Risks

| risk | level | handling |
|---|---|---|
| S2 cannot detect every saturation at acceptable cost | medium | RFC 077 measures first; the fallback is to refuse, or to withdraw the claim for the constrained kernel over `Q32` |
| Inputs that returned `Ok` now return `Err` (F2, F3) | low | they were wrong answers; the minor carries it and `CHANGELOG.md` says so |
| Known defects stay in `0.32.1` until the cut | medium | the entry names affected versions. No yank proposed: the crates work outside these cases |
| Publishing this file discloses the defects before the fix | low | none is remotely exploitable by itself; honesty favours it |
| Scope grows | medium | `0.34.0` exists so that nothing else needs to join `0.33.0` |

**Current state by lens** (Low / Medium / High risk): functional **High** (F1 to F3); business
**Medium** (the project's whole proposition is verifiable claims); operational **Low**; security
**Low** (U3 is a local tool's crash).

## 6. Decisions, each taken as recommended

**6.1 Scope and sequence.** *Recommended:* §3 as written. *Alternative:* one large `0.33.0` with the
usability work too — one publication instead of two, but the wrong answers reach users later.
*Alternative:* hold — no effort, and `Converged` stays wrong in the cases above.

**6.2 One breaking change: `Q32::from_f64` returns `Result`.** *Recommended:* yes. At `0.y` the
minor is where a break goes, and a constructor that turns `NaN` into `0` cannot be made safe by
documentation. *Alternative:* add `try_from_f64` and keep the old one — nothing breaks, and the trap
stays the shortest name. It affects only users of the `fixed-point-hooks` feature.

**6.3 The command line's printed numbers change (U1).** *Recommended:* yes, show magnitude, so a
small answer is never printed as zero. The format is specified and gated (RFC 073), so this changes
output a script may read. *Alternative:* keep six decimals and document it — stable, still misleading.
