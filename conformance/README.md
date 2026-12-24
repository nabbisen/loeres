# Loeres Conformance Corpus

This directory contains host-side conformance fixtures. Runtime crates do not
parse these files and do not depend on the fixture schema.

The enforced suite is `smoke/`, covering the shared projected-first-order box
quadratic path across `loeres-device` and `loeres-cluster`.

RFC 013 fixtures use `fixture_contract = "baseline"` for baseline device/cluster parity.
RFC 017 fixtures use `fixture_contract = "cache"` for validation-cache conformance:
cache hit/miss, insufficient scope, stale/wrong evidence rejection,
current-iterate scan retention, hot-loop numerical-domain retention, and
reusable-cache insertion rejection cases.

The `trusted-cache-smoke` fixture group is a corpus-local review tag, not an RFC
011 target-profile group. `pfo-cache-match-001` covers the reusable-cache hit
path only; the provided-evidence happy path remains covered by RFC 015 unit
tests and is later-work conformance scope.

## Difficulty reporting (RFC 031)

Beside each fixture the runner prints, per solve path, the **outer iterations
executed against the configured cap** and, for the constrained kernels, the
**`projection_cap_hits`** and the terminal **`max_constraint_violation`**; each
suite ends with an aggregate (total iterations, the largest fraction of a cap
used, the projection cap-hit rate, the largest violation). This is **reporting
only**. A fixture passes or fails exactly as it did before, and no figure has a
threshold or a budget: measuring comes first.

## Extended and adversarial suites (RFC 031)

`cargo xtask conformance --suite extended` (and `--suite adversarial`) run
schema-3 fixtures above the smoke corpus, and report them. A bare
`cargo xtask conformance` runs smoke only. `cargo xtask check` runs smoke and
then the adversarial suite against a pin of its known failures: a new failure, or
a pinned one that passes, fails the gate. It does not run the extended suite.

`extended/` holds the same geometry at larger sizes than smoke's `n <= 3`,
`m <= 3`: dimensions 4 to 12 and up to six halfspaces, on both kernels wherever
the device kernel has an instantiation for the shape, and on the cluster kernel
alone otherwise (the device kernel is instantiated per shape, so a cluster-only
fixture is how a runtime dimension the smoke corpus never uses is covered).
Outside smoke, `quadratic_diag` may be any positive diagonal.

**Every expected value comes from an independent exact reference, never from a
kernel.** Each fixture's comment states its derivation: an active-set enumeration
over the constraint rows **and** the box faces in `Q`'s metric, in exact rational
arithmetic. A test in `xtask` re-derives every value with a second implementation
on each `cargo test`. An infeasible fixture carries a Farkas certificate
(`infeasibility_certificate`) that proves the rows inconsistent without running a
kernel and bounds the violation from below; the same test checks it.

## Constrained kernels (RFC 027)

`fixture_contract = "constrained"` fixtures (`problem_class =
"box_quadratic_linear_inequalities"`) run `m >= 1` polyhedra at dimension 2 and 3
with 1-3 halfspaces through **both** the constrained device kernel and the
constrained cluster kernel, against closed-form optima (each derived and
KKT-checked in the fixture's own comment). Every closed form is a Euclidean
projection, so the effective quadratic term must be the identity matrix.
`variant = "infeasible"`
fixtures assert `NotConverged` with `NoProgress` (`Converged` needs the violation
within tolerance, RFC 027 Amendment 5, and an uncapped final projection, RFC 033),
`projection_cap_hits > 0` and a violation that does **not shrink** when the sweep
cap is raised tenfold; they must not be reshaped to avoid
exactly-cancelling geometry (RFC 027 section 0.3.4). A `trusted-by-caller` fixture
is cluster-only and also checks that the record says finiteness was trusted.

### The objective, in either of two mutually exclusive forms (RFC 058 S1)

`[problem]` states `f(x) = ½xᵀQx + cᵀx` in one of two forms, never both:

- **General** — `quadratic` (`Q`, flat row-major, `dimension²` entries, the same
  row-major convention `constraint_matrix` already uses) and `linear` (`c`,
  `dimension` entries).
- **Sugar** — `quadratic_diag` and `center`, for the common diagonal-separable
  case `f(x) = ½ Σ qᵢ(xᵢ − centerᵢ)²`, translated normatively into the general
  form as `Q = diag(quadratic_diag)`, `c = −(quadratic_diag ⊙ center)`.

A file carrying both forms, or neither, is **refused**, naming the keys
involved — a reader that silently preferred one form would answer a different
problem than half its readers expect. `linear` and `center` are deliberately
different spellings: `c` is a coefficient vector, `center` is a minimiser, and
the two coincide only when `Q = I`.

**A sugar file's reported objective value differs from the hand-computed
`½ Σ qᵢ(xᵢ − centerᵢ)²` by the constant `+ ½ Σ qᵢ centerᵢ²` that the translation
drops; the minimiser is identical.** No `objective_constant` key exists to
state that constant — nothing in this conformance slice compares an objective
value (`objective_abs` is pinned to `not-applicable`), so it would be format
surface no kernel reads.

### Symmetry (RFC 058 S2)

A general-form `quadratic` (`Q`) is checked for symmetry only where a caller
opts in — `loeres::require_symmetric`, `O(n²)`, allocation-free, `no_std`, and
unreachable from `loeres-device` or either backend (RFC 058 §4.5 item 3: the
validation types it would need are already forbidden to `loeres-device` by
`zero_bleed.rs`). It is not run inside any solve loop and nothing in this
corpus or in `loeres-cluster`'s production solve paths calls it today. A
sugar-form (`quadratic_diag`-sourced) fixture reports symmetry coverage
`NotApplicable`, never `Checked` — asymmetry is unrepresentable in that form,
so there is nothing to check. 61 of the 62 real fixtures in this corpus are
`NotApplicable`; the one exception is `qp-linear-2d-general-q-001.toml` (RFC
058 Amendment 6), the one real fixture using the general form, which is
`Checked` (RFC 058 §4.5 item 5, as Amendment 6 restates it: every
diagonal-sourced fixture `NotApplicable`, every general-form fixture
`Checked`, and the general-form set has exactly one member).

An optional `[expected] infeasibility_evidence` asserts the kernels' heuristic hint
(RFC 034 Amendment 2) on every path. A fixture states it only where the geometry makes the
answer unambiguous: `true` for the exactly-cancelling infeasible systems, `false` for the
nearly-parallel and barely-feasible families; absent means unasserted. It is a hint, wrong in
both directions, never a status. The runner reports on how many constrained paths it was set.

A new `m0_identity` category runs every schema-1/2 solve fixture through the
constrained cluster kernel with `m = 0` and the fixtures' own oracle, and requires
the result to be identical to RFC 016's up to the sign of zero: numeric equality
plus a NaN check, never raw `to_bits()` (RFC 027 Amendment 4, section 0.4.1).
Under `TrustedByCaller` the error categories must also match; under
`ValidateAllInputs` an RFC 016 failure only requires the constrained kernel to
fail closed too, because it additionally scans `Q` and `c` (RFC 027 section 11.5).

A `feasibility_within_tolerance` category asserts that a feasible fixture's
returned point satisfies its own constraints.

## Refusal vocabulary (RFC 047 Property D / RFC 058 S3)

Refusal is first-class, named once, in seven cases:

1. a non-converged solve — reported as `SolveStatus::NotConverged`, never a
   `SolverError`;
2. an out-of-scope file;
3. an unrepresentable precision;
4. equality rows — **absent from the design, not unimplemented**;
5. free variables — **absent from the design, not unimplemented**;
6. both objective forms present in one file (RFC 058 S1);
7. an asymmetric `Q` (RFC 058 S1/S2).

Cases 2, 3, 6 and 7 are error-shaped and asserted exhaustively against
`SolverError` inside `crates/loeres/src/error.rs`
(`loeres::refusal_vocabulary_case` — exhaustiveness is enforced by the
compiler there, since it is written inside the crate that defines
`SolverError`; the same match cannot be made exhaustive from an external
crate, because `SolverError` is `#[non_exhaustive]`). Cases 6 and 7 share
`UnsupportedProblemStructure`, but are caught at different layers: case 6 is a
*format-level* refusal (`ConstrainedFixture::validate`'s `Result<(), String>`,
before any problem reaches a kernel), while case 7 is a *kernel-level* one
(`require_symmetric`'s real `SolverError`). Case 1 names a status rather than
an error and is not part of that exhaustive match; cases 4 and 5 name no code
path at all, by design — there is nothing to refuse because there is nothing
to parse. `xtask/src/checks/refusal_vocabulary.rs` names the full seven cases
and proves, by exercising real refusal paths rather than only constructed
`SolverError` values, that cases 6 and 7 are each producible as claimed.

## Fixture contract specification (RFC 058 S4)

For each contract — `baseline`, `cache`, `constrained` — the keys "the
specification" defines are exactly the keys its real fixtures use, both
directions: a key cannot enter the specification without a fixture of that
contract exercising it, nor can a fixture carry a key the specification does
not define for its contract (RFC 058 §4.4, amended to be keyed by contract
rather than globally per Amendment 1.2). `xtask/src/checks/conformance/spec_keys.rs`
measures the real corpus's key set per contract and asserts it against a
hand-maintained specification list in both directions. `problem.quadratic`
and `problem.linear` (RFC 058 S1's general objective form) entered the
`constrained` specification under RFC 058 Amendment 6, once
`qp-linear-2d-general-q-001.toml` became the one real fixture exercising
them.

**Superseding RFC 017 §11.4, as to the key's name and spelling only (RFC 058
A3.2).** RFC 017 froze `schema_version = 2` for the cache contract and RFC 013
used `schema_version = 1` for baseline; both documents sit in `rfcs/done/`,
which RFC 000 forbids amending, and their sentences remain accurate
descriptions of what shipped before RFC 058. RFC 058's Option A′ renames the
discriminator to `fixture_contract` (a named enum, not a version number) and
relaxes nothing else. RFC 017's freeze of the cache contract's shape, and its
six parser rejections, remain in force, re-expressed per contract name:

1. `fixture_contract = "baseline"` with `evidence_state`, `execution_mode`, or
   `[evidence]`;
2. `fixture_contract = "cache"` without a valid `evidence_state`;
3. unknown evidence states;
4. unknown execution modes;
5. `execution_mode = "cache-insert"` with status/solution comparisons marked
   as enforced;
6. contradictions between `evidence_state`, `execution_mode`, and
   `[evidence]`.

A reader arriving at RFC 017 §11.4 first: this section, and the mechanism
above it, is where that freeze now lives.
