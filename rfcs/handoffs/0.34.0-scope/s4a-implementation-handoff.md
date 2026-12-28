# Implementation handoff — `0.34.0` slice S4a: convexity

**Architect, 2026-12-28.** RFC 081 §7 and Amendments 1 and 2.
**In force: the owner approved Amendments 1 to 3, the last on 2026-12-29.**

S4 is split. S4a refuses a problem that is visibly not convex. S4b changes what `converged` means and
adds the bound, and has its own handoff after S4a.

**No computed number changes.** `record.txt` is not written again.

## 1. Carried from S3b, first

One commit each.

1. **Two sentences are false.** `projection_cap_hits` does not tell a cut-off projection from an
   outer loop that ran out: `suggested_step_scale` (`crates/loeres/src/problem.rs`, "tells them
   apart") and `docs/src/cli.md` §4 ("which tells apart") still say it does. `termination()` tells
   them apart; in the tool, the status line does.
2. **The cluster root** also exports what `ClusterValidationPolicy::resolve` names:
   `ValidationState`, `ValidationCoverage` and the three coverage enums.

## 2. The method

`Objective` gains one provided method, which the blanket implementation for quadratics overrides:

```rust
/// Refuse an objective that is visibly not convex, before the first step, and
/// say what was checked.
fn check_convexity(
    &self,
    trusted: ValidationScope,
    scratch: &mut [Self::Scalar],
) -> Result<ValidationScope, SolverError>
```

with what bounds the scalar needs as a `where` clause. The provided body checks nothing and returns
the empty scope. For a quadratic:

| step | when | refusal |
|---|---|---|
| `Q` is `n × n` | always | `DimensionMismatch` on the quadratic matrix |
| every entry of `c`, then of `Q`, is finite | `trusted` does not contain `FINITE` | `NonFiniteInput`, at the entry |
| no diagonal entry is negative | always | `InvalidInput`, `Negative`, at the entry |
| symmetric | `scratch` holds `n × n`, and `trusted` lacks `SYMMETRY` | `InvalidInput`, `NotSymmetric`, at the entry |
| semidefinite | `scratch` holds `n × n`, `trusted` lacks `POSITIVE_SEMIDEFINITE`, and the type has the check | `InvalidInput`, `NotPositiveSemidefinite` |

It returns the scopes it checked.

- **New faults:** `NotSymmetric` (*not symmetric*), `NotPositiveSemidefinite` (*not positive
  semidefinite*) and `TooLargeToCheck` (*too large for the convexity check*).
- `require_symmetric`, `require_positive_semidefinite` and `require_positive_semidefinite_fixed`
  return the first two, naming a matrix; the method renames them to the quadratic matrix. Their
  tolerance is as it is, except that both semidefiniteness helpers refuse any diagonal entry below
  zero, as `NotPositiveSemidefinite` **at that entry**, judged on the matrix as given (Amendment 3).
- Where `trusted` contains `FINITE` and a check meets an entry that is not finite, it judges nothing
  and returns neither scope. The loop reports it, as today.

How generic code reaches a check that only `f32` and `f64` have is yours to design: a provided method
on a scalar trait is one way. Say what you chose and why.

- Every wrapper in the workspace forwards it, `CacheableBoxProblem` first. Without that, a cached
  solve loses the check and nothing says so.
- Its documentation says that a custom objective need not write it, and what is lost by a wrapper
  that forwards `Objective` and not this.

## 3. Where the kernels call it

The order of checks is S3a's, with two entries added:

cancellation, config, sizes, finite values, **the diagonal**, step size, bounds' order, rows,
**symmetry and semidefiniteness**, the problem's `validate`.

- **Every kernel** calls it once with an empty `scratch` after the finite values, passing the finite
  scope where the policy trusts or has cached it, or where the kernel has scanned them already, so
  that nothing is read twice. For a box solve this is where `Q` is first seen.
- **The cluster calls it again after the rows**, with `n × n` scratch, **unless the caller vouched
  for every check the type has.** A caller vouches by the scope of `TrustedByCaller`, or by the scope
  of the cached evidence a solve accepts; each of `SYMMETRY` and `POSITIVE_SEMIDEFINITE` counts for
  itself. This holds under every policy.
- **Above 4,096 variables it starts neither check.** A caller who has not vouched is refused,
  `InvalidDimension` on the variables, `TooLargeToCheck`, before anything is allocated. The limit is
  a named constant and not a setting; the solve's documentation states it and how to vouch.
- The scratch is the workspace's: allocated at the first solve that needs it, kept after, and
  `InvalidDimension` on the workspace where it cannot be.
- `checked_scope` gains `SYMMETRY` and `POSITIVE_SEMIDEFINITE` where each was checked, or stood for by
  cached evidence. Trust is not recorded as a check.
- Both sides name the same thing for the same broken value: add the diagonal and a non-finite `Q` to
  the order tests, box and constrained.

## 4. The tool

It already checks symmetry and semidefiniteness, with messages of its own. It must not check twice:
after its own checks it solves under trust in those two scopes and no other, so the kernel still scans
finiteness. It reads the library's refusals, which change with §2. **Every line, error code and exit
status stays as it is**, but for Amendment 3's one case; compare before and after, as in S3a.

## 5. What the documentation says

Every place that says `Q`'s symmetry or semidefiniteness is unchecked now says what is true of each
side, each number type and each policy. Search for them all; `problem.rs`, the crate pages, the
READMEs and both user guides have them. The limit of Amendment 2 is on the cluster solves: what the
check costs, where it stops, and how to vouch.

Say also that the tolerance does not cover a negative diagonal entry, and that vouching does not
skip that check. Where the entry is rounding noise, the fix is to write zero.

## 6. Acceptance

- `Q = [-1]` is refused by all four solves. An asymmetric and an indefinite `Q` with a non-negative
  diagonal are refused by the cluster under `ValidateAllInputs` and under trust in `FINITE` alone,
  accepted where the caller vouched, and accepted on a device, where the documentation says it is the
  caller's promise.
- A sparse problem of 50,000 variables is refused at once by the cluster, and solved when vouched for.
- A `NaN` in `c` and one in `Q` are named the same by all four solves.
- A `Q32` cluster solve records `SYMMETRY` and not `POSITIVE_SEMIDEFINITE`.
- A semidefinite `Q` that is singular is accepted.
- `record.txt` and the conformance fixture unchanged. Tests of the library's checks now expect §2's
  errors.
  **If any other expected value changes, stop and report it**: a test of ours may hold a matrix that is not symmetric.
- Changelog: the behaviour changes, the new method, and the way out for a large problem.
- `no-std`, `panic-audit`, `public-api`, MSRV and `size-budget` pass. Report the device size before
  and after, and reset the pin.

## Order and running it

§1; then the method; the kernels; the tool; the documents. Each commit green, `doc-build` among the
checks.

The local rule holds: `fmt`, then `clippy` and tests of the changed crates, build jobs and test
threads at half the cores or fewer, lowest priority, under the heat guard. Check the load first.
A temporary worktree takes its own target directory, removed afterwards: sharing this tree's leaves
programs here that point at the removed one.

## Not in this slice

The test for `converged`, prices, the bound, `max_objective_gap`, rounding allowances (all S4b);
`infeasible` (S5); steps per variable (S6).

## Review request

`.git-exclude/review-requests/0.34.0-S4a/REVIEW_REQUEST.md`. If something here cannot be done as
written, stop and report it.
