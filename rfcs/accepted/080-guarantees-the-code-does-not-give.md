# RFC 080: Guarantees the Code Does Not Give

**Status.** Accepted (design frozen 2026-12-24). Amendment 1 was made while Accepted, under RFC 000's
in-place-amendment rule. Implementation, Amendment 1 included, is authorized.

**Design approval.** The project owner accepted this RFC on 2026-12-24, as *"A Converged Linear
Program Is Not a Proven Optimum"*, and authorized the cut of `0.33.0` (*"Yes. Accepted. Verify
carefully it matches my fundamental philosophy."*). The verification found the same defect in many
more places, and an error in this RFC. The owner had not seen Amendment 1 when accepting, and approved it
the same day (*"Yes. Approved."*), with slice S6 and the `0.33.0` tag once S6 passes review. The
test is `rfcs/handoffs/080-guarantees-the-code-does-not-give/philosophy-test.md`.

**Author.** Architect, 2026-12-24.
**Governing scoping.** `rfcs/handoffs/0.33.0-scope/release-plan-proposal.md`, slice S6.
**Supersedes.** The claims of §2 where a shipped RFC required them: RFC 039 §2.2 (the first caveat),
RFC 033 (*exact* projection), RFC 032 (*provably* convergent and divergent, for a problem with
bounds or constraints). The rest of each stands.

## 0.1 Amendment 1 — verification found more of the same (2026-12-24)

1. **This RFC's own reason was wrong.** It said a step that moves nothing is at an optimum, and the
   `0.33.0` documents now say so. It is false in floating point and with an inexact projection (G2).
2. **Added G3 to G13 and two messages.** The first text corrected one claim; there are more.
3. **Retitled.**

## 1. Summary

Documents and two command-line messages promise more than the code does. Each is corrected to what
the code does. **No result, exit status or signature changes.** The numerical weaknesses behind some
of them are `0.34.0`'s.

## 2. The claims

"Run" means reproduced on the built program by the architect; "read" means confirmed in source.

| | the claim | the case | |
|---|---|---|---|
| G1 | A `Converged` linear program is optimal. | `Q = 0`, `c = (-1e-6, -1e-6)`, box `±1000`, step `1`, tolerance `1e-6`: `Converged` at `(1e-6, 1e-6)`; the optimum is `(1000, 1000)`. | run |
| G2 | A point a step leaves where it was is optimal. | `Q = 0`, `c = -1e-20`, box `[0, 1000]`, start `1`, step `1`: `1 + 1e-20` is `1`, so `Converged` at `1`; the optimum is `1000`. | run |
| G3 | The final projection is **exact**; `Converged` means feasible and *stationary*. | `Q = I`, `c = (-1, 0)`, rows `x₂ ≤ 0` and `1e-11·x₁ ≤ x₂`, start `(1, 0)`, step `1`, default tolerances: `Converged` at `(1, 1e-11)`; the optimum is `(0, 0)`. | run |
| G4 | A step below `2/U` is **provably convergent**, and the suggested one *always safe*. | The same case: the step is `1`, below `2`. | run |
| G5 | A step at or above `2/L` is **provably divergent**. | `Q = 1`, `c = -10`, box `[0, 1]`, step `3`: refused with that reason; the iteration would go to `1` and stay, which is the optimum. | run (refusal) |
| G6 | A `Q` that is not positive semidefinite is refused. | `[[1,0,0],[0,0,2e-8],[0,2e-8,0]]`, bounds `±1e10`: `converged` at `0`; the objective reaches `-2e12`. The check has a documented tolerance. | run |
| G7 | An infeasible polyhedron is `NotConverged`. | `x ≤ 0` and `x ≥ 5e-11`: empty, and `converged`. | run |
| G8 | A violation is *never understated*; status `0` means every constraint holds. | bounds fixing `x = (1e9, 1e-8)`, row `x₁ + x₂ ≤ 1e9`: violation printed `0`, true `1e-8`, tolerance `1e-10`. | run |
| G9 | A projection cut off shows a non-zero violation. | one half-space, cap `1`: violation `0`, cut off. | run |
| G10 | The scan of the current iterate is never skipped. | `TrustedByCaller` skips it. | read |
| G11 | Dense ingestion has a *memory limit*. | It checks a `Vec` the caller has already allocated. | read |
| G12 | Determinism and freedom from panics are *each asserted by a gate*. | No gate asserts determinism; `panic-audit` scans source. | read |
| G13 | Two stale sentences: the command line *refuses an all-zero objective*; *no engineering-use disclaimer exists*. | With `step_scale` it solves one; `TERMS_OF_USE.md` is the disclaimer. | run, read |
| M1 | A constraint row too small to square is refused as **"numbers are too large … scale the problem down"**. | rows `[1e-200, 0]`. The advice is the opposite of the remedy. | run |
| M2 | The refusal of a step says *provably divergent*. | G5. | run |

## 3. Design

Each sentence says what the code checks:

| | instead |
|---|---|
| G1, G2 | `Converged` need not be optimal. No step that moves little, or nothing, is proof. |
| G3 | The final projection met its stopping test before its sweep cap. The test is on how much one sweep moved, so the point can be far from the true projection. |
| G4 | Below `2/U` the iteration converges **with an exact projection**. Over a box alone the projection is exact; with inequalities it is not, and no convergence claim is made. |
| G5, M2 | At or above `2/L` a step **can** diverge and is refused, also where a bound would have held it. |
| G6 | A `Q` that fails the check is refused; the check has a tolerance, and a `Q` indefinite by less than it passes. |
| G7 | Infeasible **by more than `projection_tolerance`**. |
| G8 | Over `f32` and `f64` the sums are rounded, which can hide a violation that is small beside a row's terms. Over `Q32` it is rounded up. |
| G9 to G13 | Say what happens. |
| M1 | A new refusal detail: the row is so small that the sum of its squares rounds to zero or loses its digits; multiply the row and its right-hand side by a larger factor. Status `4` as before. |

A test pins each case, so that the corrected sentence cannot go stale.

## 4. Alternatives

- **Repair the numerics before `0.33.0`.** A sound projection test, a tighter definiteness check and
  a narrower step refusal are each a design question. `0.32.1`, which is published, has worse faults
  that `0.33.0` repairs, and waiting keeps them in place.
- **Delete the claims.** Shorter, and a reader learns nothing about where to be careful.
- **Correct only G1.** It is what was accepted, and leaves the rest to be found by a user.

## 5. Deferred to `0.34.0`, with the convergence criterion

The projection's stopping test (G3, G4); the definiteness check's tolerance (G6); the refusal of
steps that would converge (G5); a violation that rounding hides (G8).

## 6. Exit criteria

1. No current document carries a claim of §2.
2. Each case of G2 to G10 is a test; M1 and M2 have tests that failed before.
3. No result, exit status or signature changes.
