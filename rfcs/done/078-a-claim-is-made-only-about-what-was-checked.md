# RFC 078 — A Claim Is Made Only About What Was Checked

**Status.** Implemented (v0.33.0). Design frozen 2026-12-24. Amendments 1 and 2 were made while Accepted, under
RFC 000's in-place-amendment rule.

**Design approval.** The project owner accepted this RFC on 2026-12-24 (*"Yes. Accepted. Verify
carefully it matches my fundamental philosophy."*). That verification failed four parts of the
accepted text, which Amendment 1 corrects. **The owner had not seen Amendment 1 when accepting**, and
on 2026-12-24 approved its two breaking changes (*"Yes. Approved."*). The test is `rfcs/handoffs/078-a-claim-is-made-only-about-what-was-checked/philosophy-test.md`.

**Author.** Architect, 2026-12-24.

**Governing scoping.** `rfcs/handoffs/0.33.0-scope/release-plan-proposal.md`, slice S3, authorized by
the project owner on 2026-12-23.

## 0.1 Amendment 1 — four places where the accepted text fell short (2026-12-24)

Made after acceptance, from the verification the owner asked for. The body below is the amended
design.

1. **§3.3: a record claimed what nobody checked.** `ValidationCoverage::new` reports
   `SymmetryCoverage::NotApplicable`, which means *asymmetry is unrepresentable for this `Q`*, when
   nothing was looked at. The accepted text would have done the same for semidefiniteness. Both
   accessors now return `Option`. **A breaking change, approved after acceptance.**
2. **§3.6: a solve recorded a scan it did not run.** A cache hit was recorded as `Scanned`. It is now
   `Cached`. **A breaking change, approved after acceptance.**
3. **§3.5: kernels disagreed about `x`.** Constrained kernels restored it after an error and box
   kernels could leave it half updated. Now one rule holds for all.
4. **§3.4: constant iteration still skipped work** for a row satisfied past the range.

Two smaller additions: the semidefiniteness check never answers `Overflow` for a finite matrix
(§3.1), and `ValidationScope` prints the names of its bits (§3.3).

## 0.2 Amendment 2 — two statements corrected after implementation (2026-12-24)

No design change. Found in review 218.

1. **§3.4 said results may differ from `EarlyExitAllowed` "in the last digits".** Measured on random
   problems, two answers that both said `Converged` were up to 7.8 times the tolerance apart. Early
   exit stops when its changes are small, which does not bound the distance left to the projection.
   §3.4 now says that.
2. **§3.1's "does not depend on the units" holds for under- and overflow.** It is exact for a factor
   that is a power of two. Another factor rounds the elements, as in any floating-point check.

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
- Under- or overflow caused by the units `Q` is written in never changes the verdict, for any
  finite `Q` (Amendment 2 narrows the wording). Recommended: multiply the workspace by a power of
  two so that the largest magnitude is in `[1, 2)`, then run the factorization of RFC 061 unchanged.
  A power of two is exact, so a matrix that was judged correctly before gets the same verdict.
- A pivot or updated entry that is not finite refuses the matrix.
- For a finite matrix the answer is `Ok` or `UnsupportedProblemStructure`, never `Overflow`. A
  semidefinite matrix cannot overflow the factorization after scaling, so an overflow is a verdict
  (Amendment 1).

### 3.2 The device box kernel checks its own box (F3)

After `config.validate()` and the problem's `validate_boundary()`, and before the first oracle call:
both bound lengths are `N` (`DimensionMismatch`), every bound is finite (`NonFiniteInput`), and
`lo ≤ hi` (`InvalidInput`). The same errors as the constrained kernel.

### 3.3 A coverage record says only what was recorded (F4)

`ValidationCoverage::new` strips `POSITIVE_SEMIDEFINITE` from the scope, as it strips `SYMMETRY`,
and records **nothing** for either. A check that ran, or a property that holds by construction, is
recorded explicitly (Amendment 1):

```rust
pub enum SemidefinitenessCoverage { Checked, NotApplicable }

impl ValidationCoverage {
    pub const fn with_positive_semidefinite(self, value: SemidefinitenessCoverage) -> Self;
    pub const fn symmetry(self) -> Option<SymmetryCoverage>;                  // was not Option
    pub const fn positive_semidefinite(self) -> Option<SemidefinitenessCoverage>;
}
```

`None` is *nothing recorded*. `NotApplicable` keeps its meaning, *the property cannot fail for this
`Q`*, and, as for symmetry today, adds no scope bit. The documentation of
`with_positive_semidefinite` says that the check means something only for a symmetric `Q`.

`ValidationScope`'s `Debug` output names its bits, so that a `MissingCoverage` refusal says which
check is missing.

### 3.4 Constant iteration covers both loops (F7)

Under `ConstantIteration` the constrained kernel runs exactly `projection_max_sweeps` sweeps in
every outer iteration. The convergence criterion is computed, all of it, at the final sweep only,
and a projection is *capped* when it is not met there: RFC 029's rule, applied to the inner loop.

**The claim, as documented:** neither iteration count depends on the data, and every sweep visits
every row and coordinate. It is not a constant-time claim, and an error still returns at once.

No row is skipped in this mode (Amendment 1): a row RFC 077 §4.2 would skip takes a zero shift
instead, with the same result.

**The cost:** every solve in this mode now runs `max_iterations × projection_max_sweeps` sweeps.
**The longest possible run is unchanged; every run is now that long.** A caller who sized the two for
the worst case misses no deadline that was met before. One who timed typical runs will see them
slower, and the changelog says so first. Results may differ from `EarlyExitAllowed` by more than
the tolerance, since early exit stops while the projection may still be moving (Amendment 2), and a
projection that met the criterion and left it again is capped.

### 3.5 One rule for `x` after an error (F8)

> **After any error, every kernel leaves `x` at the last completed iterate, or the initial guess.**

The constrained kernels restore it, cancellation included: the exception in RFC 077 §4.3 is removed.
The box kernels have no buffer to restore from, so a step **checks every value it will use before it
writes any coordinate**: `x`, the gradient and the bounds. It costs one pass of length `N` and no
memory, and changes no result (Amendment 1).

### 3.6 The record says whether this solve scanned (F9)

The cache and supplied evidence skip a scan only under `RespectBackendValidationState`. Supplied
evidence with a wrong identity or epoch remains `InvalidInput` under every policy.

A solve that skipped the model scan on the strength of evidence records
`ProjectedFirstOrderFiniteEvidence::Cached`, not `Scanned` (Amendment 1). Its documentation says that
the evidence is what the caller recorded, which Loeres does not verify. Evidence marked `Scanned` or
`Cached` may be inserted and supplied.

## 4. What changes for a user

`0.33.0`, each named in the changelog with its remedy:

1. A semidefiniteness check that passed may now refuse, or report `NonFiniteInput`.
2. A device box solve with an inverted or non-finite bound is an error. It was never an answer.
3. `ValidationCoverage::new(ALL, …)` no longer records semidefiniteness. A pipeline that requires
   `ALL` refuses until the check is run and recorded with `with_positive_semidefinite`.
4. `ConstantIteration` constrained solves do much more work.
5. The cached entry point scans under `ValidateAllInputs`.
6. After cancellation, or an error part way through a step, `x` is the last completed iterate.
7. `ValidationCoverage::symmetry()` returns an `Option`. *Remedy:* match `Some(Checked)`.
8. `ProjectedFirstOrderFiniteEvidence` gains `Cached`. *Remedy:* handle it in an exhaustive match.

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
   `2^±500` over `f64` and `2^±60` over `f32`, subnormal magnitudes included, and unchanged from
   `0.32.1` on the existing tests and conformance corpus.
3. F7: a test counts sweeps through a matrix that records its reads, and finds the same count for
   two problems that converge at different speeds.
4. `f32` and `f64` results under `EarlyExitAllowed` are bit-identical over the RFC 077 baseline.
5. `no-std`, the panic audit and `size-budget` pass; a moved size figure is stated.
6. For every kernel, a test forces an error part way through and finds `x` at the last completed
   iterate.

## 7. Out of scope

The meaning of `tolerance` (slice S5), the convergence criterion and time budgets (`0.34.0`), and
authenticating cache evidence.
