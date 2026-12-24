# RFC 077 — A Saturated Value Is Not An Answer

**Status.** Implemented (v0.33.0). Design frozen 2026-12-24. Amendment 1 was made while Accepted, under RFC 000's
in-place-amendment rule.

**Design approval.** The project owner accepted this RFC on 2026-12-24 (*"Yes. Accepted."*), answering
a question that named the three breaking changes of §6 beyond the already-authorized `from_f64` one.

**Author.** Architect, 2026-12-23.

**Governing scoping.** `rfcs/handoffs/0.33.0-scope/release-plan-proposal.md`, slice S2, authorized by
the project owner on 2026-12-23.

## 0.1 Amendment 1 — a row that does not bind must not be refused (2026-12-24)

**Defect, and it is the architect's.** §4.2 skips a satisfied row only when its residual is below the
whole range. A row satisfied by less than that, with small coefficients, still reaches
`residual / ‖a‖²`, which does not fit, and the solve returns `Overflow`. Measured in review 213 over
`Q32<16>`: the row `0.01·x₀ + 0.01·x₁ ≤ b` never binds on the box `[-1,1]²`, and the solve converges
for `b = 5` and is refused for every `b` from `7` up. `0.32.1` refuses these too, so this is not a
regression; it is a refusal the rule of §1 does not justify.

**Change.** In the projection sweep, a finite residual `r < 0` whose quotient by the row norm does not fit
gives the new multiplier **zero**. It is exact: the quotient is then below the smallest representable
value, a multiplier is at most the largest, so `λ + r/‖a‖² < 0` and `max(0, ·)` is `0`. This is
clamping that is the mathematics. A quotient that does not fit with `r > 0` stays `Overflow`, and a
residual below the whole range with `λ > 0` stays `Overflow`.

**The residual must be finite, and the first wording did not require it.** A floating row sum can
reach `-inf` in a partial sum and stay there although the true value is positive. Review 214 took
this for a smaller matter and passed the slice. Measured in review 215: the device kernel then reported `Converged` with a row violated by `1e308`, where `0.32.1`
returns `Overflow`. A residual that is not finite stays an error, and `max_constraint_violation`
refuses a violation that is not finite in both kernels, as the cluster kernel already does.

`f32` and `f64` change only where they returned `Overflow` for a finite negative residual with an
infinite quotient.

**Also.** `narrow` and `narrow_up` on `Q32` force the `FRAC_BITS` assertion of RFC 044, like every
other way to obtain a value. And §6 item 4's remedy is corrected: *smaller rows* helps a row norm
that overflows and hurts a multiplier, so it reads *rows scaled to coefficients of order one*.

## 1. Summary

`Q32` arithmetic clamps at the ends of its range and says nothing. The library computes gradients,
norms, projections and checks with it, and then reports on the clamped numbers as if they were the
numbers. This RFC sets one rule:

> **A value may be clamped only where clamping is the mathematics** — projection onto the box.
> Anywhere else, a result that does not fit is `Err(SolverError::Overflow)`.

Sums of products are accumulated exactly and narrowed once, so a sum that fits is not refused
because a partial sum did not.

## 2. The defect

Measured on the tree at `0.33.0`, whose `crates/` is that of the published `0.32.1`:

| | what happens |
|---|---|
| F1 | `Q32<24>`, `Q = 100·vvᵀ` with `v = (1,1,-1,-1)`, box `[-1,1]`, start `(1,1,1,1)`, which is optimal: **`Converged`** at `(1,1,0.64,0.64)`, objective about 25.9 against 0. A partial sum of the gradient passed 128. |
| F2 | `require_positive_semidefinite` accepts the indefinite `[[0,.003],[.003,0]]` (a square rounds to zero) and `[[1,200],[200,32767.999]]` (a square clamps), over `Q32<16>`. |
| F5 | `Q32<24>`, `Q = 100·ones(4)`: the upper curvature bound reports 128 for 400, and the suggested step is above the divergent one. |
| F6 | `Q32<16>::from_f64(NaN)` is `0`; `from_f64(1e9)` is `32767.99998`. |

Read, and the same class: the constrained kernels clamp row norms, the outer candidate, projection
residuals, multipliers and increments; and because `mul` rounds toward negative infinity, a
constraint violation can be understated by up to `n` units in the last place.

`FiniteScalar::is_finite` is constantly `true` for `Q32`, so none of the kernels' guards can fire.

## 3. The cost, measured before the design

A 16×16 gradient over raw `i32`, `Q16`, compiled for `thumbv7em-none-eabihf` (`cortex-m4`,
`opt-level=s`). Instructions counted in the disassembly; no cycles and no hardware.

| | inner loop, per term | whole function |
|---|---|---|
| today: saturating `mul`, saturating `add` | 20 | 116 bytes |
| exact `i128` accumulation, one narrowing per row | **11** | 202 bytes |

Each row pays about 40 instructions to narrow, so exact accumulation executes fewer instructions
from about five variables up, and costs some code size. At `opt-level=3`, unrolled, it is also
smaller (900 bytes against 1050). A hand-written 96-bit accumulator was no better than `i128`.

## 4. Design

### 4.1 A scalar tier for exact accumulation

RFC 001 reserves overflow detection for a separate tier and forbids overloading `BaseScalar`.

```rust
/// Where a wide value lies relative to the scalar's range.
#[must_use]
pub enum Narrowed<S> { Within(S), Above, Below }

/// Sums of products in which no intermediate value is lost.
pub trait AccumulateScalar: BaseScalar {
    type Wide: Copy;
    fn widen(self) -> Self::Wide;
    fn wide_add(acc: Self::Wide, value: Self) -> Self::Wide;
    fn wide_sub(acc: Self::Wide, value: Self) -> Self::Wide;
    fn wide_add_product(acc: Self::Wide, a: Self, b: Self) -> Self::Wide;
    fn wide_sub_product(acc: Self::Wide, a: Self, b: Self) -> Self::Wide;
    /// Round to the nearest representable value.
    fn narrow(acc: Self::Wide) -> Narrowed<Self>;
    /// Round toward positive infinity, for a quantity that must not be understated.
    fn narrow_up(acc: Self::Wide) -> Narrowed<Self>;
}
```

It has **no default implementation.** A bounded scalar of someone else's must say how it detects
overflow; it must report `Above` or `Below`, never clamp.

- **`f32`, `f64`:** `Wide = Self`, the plain operations in the order written today, always `Within`,
  which says nothing about finiteness. Results are bit-identical; the `is_finite` guards stay.
- **`Q32<F>`:** `Wide = i128` with `2F` fraction bits, exact for any length this library can index.
  `narrow` rounds to nearest, ties toward positive infinity. No `unsafe`, no allocation, no panic.

`BaseScalar`'s arithmetic on `Q32` stays saturating. The kernels stop relying on it where it matters.

### 4.2 Each site

| site | computed as | not representable |
|---|---|---|
| `gradient_into` | `cᵢ + Σ Qᵢⱼxⱼ` | `Overflow` |
| box kernels' step, device and cluster | `xᵢ − α·gᵢ` | **clamped to the bound** on that side: exact |
| constrained kernels' outer candidate | `xⱼ − α·gⱼ` | `Overflow`: projecting a clamped point gives a different projection |
| row norm `‖aᵢ‖²` | `Σ aᵢⱼ²` | `Overflow`; a non-zero row whose norm rounds to zero is `NumericalDomain`, not "an all-zero row" |
| projection residual | `Σ aᵢⱼxⱼ − bᵢ` | `Below` with `λᵢ = 0`: the row is satisfied, skip it. Otherwise `Overflow` |
| residual over row norm | `r / ‖aᵢ‖²` | with finite `r < 0` the new multiplier is `0` (Amendment 1); otherwise `Overflow` |
| multiplier | `max(0, λᵢ + step)` | `Below` is `0`; `Above` is `Overflow` |
| point shift, box target and increment | `x − Δλ·a`, `x + inc`, `target − projected` | `Overflow` |
| constraint violation | `Σ aᵢⱼxⱼ − bᵢ`, `narrow_up` | `Below` is satisfied; `Above` is `Overflow` |
| curvature bound `U` | `Σ\|Qᵢⱼ\|` by adding or subtracting each element, `narrow_up` | `Overflow`, as its documentation already promises |
| divergent-step test | sign of `α·L − 1 − 1` | `Above` rejects the step |
| `suggested_step_scale` | `1 / U` | a quotient that rounds to zero is `NumericalDomain` |

Over floats, *not representable* means *not finite*. A constrained kernel's site that had no
`is_finite` guard gets one; the box correction had none (review 216). `gradient_into` is the exception:
it does not judge finiteness, and the kernels do. The box step is exact when `α·gᵢ` is finite; when
that product overflows by itself, a float result is the bound even if `xᵢ − α·gᵢ` is inside the box.
The sign is kept, so no point becomes stationary that was not (review 217).

The iterate-change measures keep saturating subtraction: it can only overstate a change.

### 4.3 What `x` holds after a refusal

On any arithmetic refusal a constrained kernel restores `x` to the last completed outer iterate, or
the caller's initial guess. It is never a candidate awaiting projection. RFC 078 extends the same
rule to cancellation.

### 4.4 Semidefiniteness over `Q32`

The generic check's tolerance assumes `epsilon` is relative to magnitude. For `Q32` it is an
absolute step, and no repair of the arithmetic makes the formula mean anything.

- A marker tier `FloatScalar: DivisibleScalar + MetricScalar`, implemented for `f32` and `f64`,
  bounds `require_positive_semidefinite`. Calling it with `Q32` no longer compiles.
- A new function behind `fixed-point-hooks`:

```rust
pub fn require_positive_semidefinite_fixed<M, const F: u32>(
    m: &M,
    workspace: &mut [f64],        // at least n*n
) -> Result<(), SolverError>
where
    M: MatrixAccess<Scalar = Q32<F>>;
```

Every `Q32` value converts to `f64` exactly. The function factors `Q + τI`, `τ = n·2⁻ᶠ`, as `LDLᵀ`
(no square root) and accepts exactly when every pivot is positive. So it accepts when
`λ_min(Q) > −τ`, up to a rounding margin of the order of `n·2⁻²²` of `τ` at any `F`. A semidefinite
matrix rounded to `Q32` moves its eigenvalues by at most `τ/2`, so it is still accepted.

It is a setup check. It uses `f64`, in software on a device without a double-precision unit.

### 4.5 Construction

`Q32::from_f64` returns `Result<Self, SolverError>`: NaN and infinities are `NonFiniteInput`, a
value outside the range is `Overflow`. A value too small to represent still rounds to zero.

### 4.6 Oracles the caller writes

The box kernels take the gradient from the caller's oracle, which the library cannot check: a value
clamped inside it looks like any other. The oracle traits' documentation will say that over a bounded
scalar an oracle accumulates with `AccumulateScalar` and returns `Overflow`.

## 5. What `Converged` may claim on `Q32` afterwards

**Claims:** every box bound holds exactly; no linear constraint is exceeded by more than
`projection_tolerance`, measured exactly and rounded up; the last outer step moved no coordinate by
more than `tolerance`; nothing the library computed was clamped except by the box.

**Does not claim:** closeness to the optimum, which the criterion never measured (a step below half
a unit does not move the iterate); anything about a caller's oracle; full accuracy for constraint
rows much smaller than one, whose norms keep few significant bits.

## 6. Breaking changes

`0.33.0`, a minor before `1.0`, each named in the changelog with its remedy:

1. `Q32::from_f64` returns a `Result`.
2. The kernels, `gradient_into` and the curvature methods require `AccumulateScalar`.
3. `require_positive_semidefinite` requires `FloatScalar`; `Q32` callers use the `_fixed` function.
4. `Q32` results change in the last bits, and some solves that returned a report now return
   `Overflow`. The remedy is fewer fraction bits, or rows scaled to coefficients of order one
   (Amendment 1).

## 7. Alternatives

- **Check each operation.** Refuses F1, whose gradient fits, and costs more per term.
- **Default methods on `BaseScalar`.** Against RFC 001, and another bounded scalar would inherit
  "never overflows" without saying so.
- **Look for the extreme values in results.** Misses F1: the clamped partial sum is not the result.
- **`i64` with a flag.** Refuses or mis-signs sums that cancel; no cheaper.
- **Document the limit.** It is a false `Converged`.

## 8. Exit criteria

1. F1 returns `Converged` at objective 0; F2's two matrices are refused; F5 returns `Overflow`;
   F6's inputs are errors.
2. Each refusing row of §4.2 has a test that fails when its check is removed.
3. `_fixed` on random data: no rank-deficient semidefinite matrix refused after rounding, no matrix
   with `λ_min < −2τ` accepted. Counts reported.
4. `f32` and `f64` iterates are bit-identical before and after, over the conformance corpus.
5. The RFC 043 fixed-point harness is rerun for every `FRAC_BITS` it covers, each case classed as
   agrees, refused or disagrees; the module documentation's table is replaced with the result.
   **A `Converged` whose point violates a constraint beyond §5, checked in `f64`, blocks.**
6. `no-std`, the panic audit and `size-budget` pass; any moved size baseline is stated with its
   figure.

## 9. Risks

| risk | answer |
|---|---|
| Solves that worked now refuse | §8.5 counts them before the claim is written |
| Third-party scalar implementations break | intended: silence was the defect |
| Cycle cost differs from instruction count | stated as instructions; no timing claim is made |

## 10. Out of scope

The `f64` cases of the checks (RFC 078), the meaning of `tolerance` (slice S5), the convergence
criterion (`0.34.0`), and any fixed-point square root or transcendental function.
