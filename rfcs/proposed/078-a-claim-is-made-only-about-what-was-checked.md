# RFC 078 — A Claim Is Made Only About What Was Checked

**Status.** Proposed.

**Author.** Architect, 2026-12-24.

**Governing scoping.** `rfcs/handoffs/0.33.0-scope/release-plan-proposal.md`, slice S3, authorized by
the project owner on 2026-12-23.

## 1. Summary

Six places where a kernel, a check or a record says more than happened. One rule for all of them:

> **`Ok`, `Converged`, `Checked` and a documented mode mean that the thing was done.** Where it was
> not, the answer is an error or the claim is not made.

## 2. The defects

All are in `0.32.1`. F2 to F4 were run by the architect; F7 to F9 are read in the source.

| | what happens |
|---|---|
| F2 | `require_positive_semidefinite` returns `Ok` over `f64` for the indefinite `[[0,1e-200],[1e-200,0]]` (a square underflows) and `[[inf,0],[0,-5]]` (the tolerance becomes infinite), and for `[[NaN]]`. |
| F3 | The device box kernel returns `Converged` for a box with no points, `lo = 5` and `hi = -5`, when the problem's `validate_boundary` returns `Ok`. The other kernels check this themselves. |
| F4 | `ValidationCoverage::new(ValidationScope::ALL, …)` records positive semidefiniteness as checked. No check ran. The symmetry bit is already stripped for this reason. |
| F7 | `TimingMode::ConstantIteration` promises that run length does not depend on the data. The constrained kernel's inner projection still stops early. |
| F8 | After cancellation inside a projection, the cluster constrained kernel leaves `x` at a candidate that was never projected, possibly far outside the box. |
| F9 | The cached entry point uses supplied evidence to skip a scan under `ValidateAllInputs`, which RFC 015 defines as always scanning. |

## 3. Design

### 3.1 The semidefiniteness check (F2)

- A non-finite element is `NonFiniteInput`. `FloatScalar`, new in this version, gains the
  `FiniteScalar` supertrait for this.
- The verdict does not depend on the units `Q` is written in, for any finite `Q`: nothing may
  underflow or overflow in a way that changes it. Recommended: multiply the workspace by a power of
  two so that the largest magnitude is in `[1, 2)`, then run the factorization of RFC 061 unchanged.
  A power of two is exact, so a matrix that was judged correctly before gets the same verdict.
- A pivot or updated entry that is not finite refuses the matrix.

### 3.2 The device box kernel checks its own box (F3)

After `config.validate()` and the problem's `validate_boundary()`, and before the first oracle call:
both bound lengths are `N` (`DimensionMismatch`), every bound is finite (`NonFiniteInput`), and
`lo ≤ hi` (`InvalidInput`). The same errors as the constrained kernel.

### 3.3 Semidefiniteness is recorded only when recorded (F4)

`ValidationCoverage::new` strips `POSITIVE_SEMIDEFINITE` from the scope, as it strips `SYMMETRY`.
A check that ran is recorded as symmetry is:

```rust
pub enum SemidefinitenessCoverage { Checked, NotApplicable }

impl ValidationCoverage {
    pub const fn with_positive_semidefinite(self, value: SemidefinitenessCoverage) -> Self;
    pub const fn positive_semidefinite(self) -> SemidefinitenessCoverage;
}
```

`NotApplicable` is for a `Q` that cannot be indefinite by construction.

### 3.4 Constant iteration covers both loops (F7)

Under `ConstantIteration` the constrained kernel runs exactly `projection_max_sweeps` sweeps in
every outer iteration. The convergence criterion is computed, all of it, at the final sweep only,
and a projection is *capped* when it is not met there: RFC 029's rule, applied to the inner loop.

**The claim, as documented:** neither iteration count depends on the data. It is not a
constant-time claim, and an error still returns at once.

**The cost is the point to decide:** every solve in this mode now runs
`max_iterations × projection_max_sweeps` sweeps. A caller sizes both for the worst case. Results may
differ from `EarlyExitAllowed` in the last digits, because the projection continues.

### 3.5 Cancellation restores `x` (F8)

The exception for `Cancelled` in the restore of RFC 077 §4.3 is removed. After **any** error a
constrained kernel leaves `x` at the last completed outer iterate, or the initial guess. The box
kernels already do so on cancellation; their documentation will say that after a numerical error `x`
may be partly updated.

### 3.6 Evidence is used only under the policy that allows it (F9)

The cache and supplied evidence skip a scan only under `RespectBackendValidationState`. Supplied
evidence with a wrong identity or epoch remains `InvalidInput` under every policy. The
documentation of `Scanned` will say that on a cache hit it refers to the scan the caller recorded,
which Loeres does not verify.

## 4. What changes for a user

`0.33.0`, each named in the changelog with its remedy:

1. A semidefiniteness check that passed may now refuse, or report `NonFiniteInput`.
2. A device box solve with an inverted or non-finite bound is an error. It was never an answer.
3. `ValidationCoverage::new(ALL, …)` no longer records semidefiniteness. A pipeline that requires
   `ALL` refuses until the check is run and recorded with `with_positive_semidefinite`.
4. `ConstantIteration` constrained solves do much more work.
5. The cached entry point scans under `ValidateAllInputs`.
6. After cancellation, `x` is the last completed iterate.

## 5. Alternatives

- **F7, document that only the outer loop is fixed.** No cost, and the mode then does not deliver
  what a user chooses it for.
- **F7, refuse the mode in the constrained kernel.** Honest and cheap, and removes a feature.
- **F4, make `new` take evidence for every bit.** A larger redesign of a recording type, for no
  further defect.
- **F2, document the range.** It leaves an `Ok` for an indefinite matrix.

## 6. Exit criteria

1. Each row of §2 has a test that fails before and passes after. F2's three matrices are refused.
2. F2: the verdict is unchanged when random semidefinite and indefinite matrices are scaled by
   `2^±500`, and unchanged from `0.32.1` on the existing tests and conformance corpus.
3. F7: a test counts sweeps through a matrix that records its reads, and finds the same count for
   two problems that converge at different speeds.
4. `f32` and `f64` results under `EarlyExitAllowed` are bit-identical over the RFC 077 baseline.
5. `no-std`, the panic audit and `size-budget` pass; a moved size figure is stated.

## 7. Out of scope

The meaning of `tolerance` (slice S5), the convergence criterion and time budgets (`0.34.0`), and
authenticating cache evidence.
