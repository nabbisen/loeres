# RFC 061 implementation handoff — a precondition a stranger cannot violate silently

**From.** architect. **Date.** 2026-12-05. **RFC.** [`rfcs/accepted/061-a-precondition-a-stranger-cannot-violate-silently.md`](../../accepted/061-a-precondition-a-stranger-cannot-violate-silently.md) (Accepted, design frozen 2026-12-05, **Amendment 1 2026-12-05 — read it first**).

**Read RFC 061 §0.2 Amendment 2 first, then §0.1 Amendment 1.** Amendment 2 corrects a frozen
normative predicate and adds pivoting — the design below is the amended one, and architect review
146 explains why. **Read RFC 061 §0.1 Amendment 1 before §7.** It withdraws §7's second corpus fixture and records the
first fixture's verified values. §7 as originally written would have you build corpus machinery this
release does not authorize.

**Scope.** `crates/loeres`, one conformance fixture, and an in-place amendment to RFC 047.
RFC 062 is `0.27.0`'s other half and is independent — either order.

## 0. Measured facts — re-derive none, but check any you rely on

Measured 2026-12-05 at `bbefe31`. **Do not trust this table at execution time**; it is here so you
re-derive nothing, not so you skip verification. `release-0.26.0/cut-plan.md` §6 was wrong four
times because its steps were read rather than checked.

1. **The scalar hierarchy**, `crates/loeres/src/scalar.rs`:
   `BaseScalar: Copy + Clone + PartialEq + Sized` (`:65`) with `zero one add sub mul neg is_zero` —
   **no division, no ordering**; `OrderedScalar: BaseScalar + PartialOrd` (`:92`);
   `FiniteScalar: BaseScalar` (`:118`); `DivisibleScalar: BaseScalar` (`:134`);
   `MetricScalar: OrderedScalar` (`:151`) with `abs`, `epsilon`, `lte_tolerance`;
   `AdvancedNumericalScalar: DivisibleScalar + MetricScalar` (`:175`) with
   `checked_sqrt`/`checked_ln`/`checked_exp`.
   **`MetricScalar::epsilon()` returns machine epsilon**: `scalar/primitive.rs:111` is
   `<$t>::EPSILON`, `scalar/fixed_point.rs:359` is `Self(1)` (one ULP). **Its doc comment in
   `scalar.rs` claims "not necessarily primitive machine epsilon", which is false for both
   implementors — correct that comment as part of this slice** (Amendment 2 A2.1). **Do not rename
   the method.**
2. `MatrixAccess::Scalar` is bound **`BaseScalar`** (`access/matrix.rs:22`). `require_symmetric`
   (`:112`) works at that tier only because `!=` needs just `PartialEq`.
3. `Q32<FRAC_BITS>` (`scalar/fixed_point.rs:139`) implements `BaseScalar` (`:266`), `PartialOrd`
   (`:302`), `OrderedScalar` (`:309`), `FiniteScalar` (`:321`), `DivisibleScalar` (`:338`),
   `MetricScalar` (`:352`) — and **not `AdvancedNumericalScalar`** (its header says why: RFC 041 §4).
   `SCALE = 1 << FRAC_BITS` at `:144`. `checked_div` returns `Overflow` rather than saturating.
4. `ValidationScope` live bits (`validation.rs:26-32`): `FINITE 0b0000_0001`,
   `PROBLEM_CONFIG 0b0000_0010`, `PRELOOP 0b0000_0100`, `SYMMETRY 0b0000_1000`. **Next free:
   `0b0001_0000`.** `ALL` is at `:36` and its doc comment licenses recomposition.
5. **`SolverError` has 13 variants** and is `#[non_exhaustive]`;
   `const _: () = assert!(size_of::<SolverError>() <= 16)` at `error.rs:56`.
   `UnsupportedProblemStructure`'s doc comment is *"The problem is well-formed but unsupported by the
   selected solver/profile."* `WorkspaceTooSmall`'s is *"The caller-provided workspace cannot hold
   the required scratch state."*
6. **Symmetry coverage is derived in a test helper, not declared in fixtures.**
   `conformance/constrained.rs`'s `#[cfg(test)]` begins at `:1077`; `symmetry_coverage_of` is at
   `:1289`. **Follow this precedent: add no fixture key and no corpus field.**
7. The expected-error match (`constrained.rs:975-981`) accepts exactly `invalid-input`,
   `non-finite-input`, `numerical-domain`, `overflow`, with `other => Fail`. **Every one is a
   default-path refusal.** Do not extend it (Amendment 1 A1.1).
8. `constrained.rs:470` is the sugar path's `"quadratic_diag must be finite and > 0"`, which is why
   the corpus cannot currently carry a singular `Q`.
9. `size_budget.rs`: `DEVICE_TARGET = "thumbv7em-none-eabihf"`,
   `REFERENCE_BASELINE_BYTES = 10_736`, `REFERENCE_DELTA_FRACTION = 0.10` → limit **11809**.
   Measured at `bbefe31`: `device-size-reference (N=8, M=4, release, panic=abort, incremental=0):
   .text+.rodata = 10728 bytes (pinned 10736, delta 0.1%, bound 10%)` — **headroom 1081**.
   **Re-measure it yourself rather than quoting that;** RFC 058 A4.3 measured S2's symmetry check at **zero** bytes
   because the device reference never calls it, and `zero_bleed.rs:24` forbids
   `loeres-device -> loeres-cluster`.
10. `cargo xtask check` prints **21** PASS lines and exits 0 at `bbefe31`.

## 1. S1 — the check

```rust
pub fn require_positive_semidefinite<M, S>(
    m: &M,
    workspace: &mut [S],
) -> Result<(), SolverError>
where
    M: MatrixAccess<Scalar = S>,
    S: DivisibleScalar + MetricScalar;
```

In `crates/loeres/src/access/matrix.rs` beside `require_symmetric`, re-exported at the crate root as
`require_symmetric` is (`lib.rs:30-37`).

**`LDLᵗ` with symmetric diagonal pivoting** — pivot on the largest remaining diagonal (Amendment 2
A2.3). **Unpivoted is not acceptable:** measured, it leaves pivots 5× to 107× further negative on
singular matrices, and error growth without pivoting is unbounded. Pivoting needs only `abs` and an
ordering, both on `MetricScalar`, so the bound does not move.

**Swap rows and columns physically in the workspace; do not build a permutation array.** A
permutation needs `usize` slots, which a `&mut [S]` workspace cannot hold — and this function
returns a verdict, not a factor, so it does not need one. **That is why the `n*n` boundary below
still holds** (Amendment 2 A2.4).

**Not Cholesky, and the bound is forced** — fact 1 and fact 3. Cholesky needs `checked_sqrt`,
which would bound this at `AdvancedNumericalScalar` and leave **`Q32` — the embedded case — with no
PSD check at all**. `LDLᵗ` needs divide, multiply, subtract, `abs` and one comparison.

**Refusals, all existing variants. Add no new `SolverError` variant** — fact 5, and RFC 058 S3's
both-direction vocabulary assertion must pass unmodified.

| Condition | Refusal |
|---|---|
| `m` not square | `InvalidDimension` (as `require_symmetric`) |
| `workspace.len() < n*n` | `WorkspaceTooSmall` |
| a pivot fails §2's predicate | `UnsupportedProblemStructure` |
| a division overflows | `Overflow`, propagated — **do not reinterpret it** |

**Do not re-check symmetry here.** `require_symmetric` exists. Document that symmetry is assumed and
name it. Two checks, two names.

**It must never run inside a solve loop**, exactly as `require_symmetric` does not.

**RFC 061 §10.3 flags one thing I may have wrong:** `UnsupportedProblemStructure`'s doc comment says
"unsupported by the selected **solver/profile**", which is narrower than "outside the problem class".
The parallel with `require_symmetric`'s existing use is what justifies it. **If that reading does not
stretch, say so rather than transcribing the table.**

## 2. S2 — the tolerance predicate

Accept iff every pivot `dᵢ` satisfies

```text
dᵢ ≥ -( n · S::epsilon() · maxᵢ |Qᵢᵢ| )
```

**The `n` is not decoration and it is the correction Amendment 2 A2.2 made to a frozen sentence.**
Without it the tolerance is one machine epsilon while `LDLᵗ` round-off grows with dimension, and a
**10×10 rank-7 singular PSD matrix is refused** — the class RFC 047 §2.2 admits. Measured: the
smallest multiple of `ε·maxᵢ|Qᵢᵢ|` that accepts every sampled singular PSD case is ≈ **8.8**, so
`n` carries margin.

**`ε` is `MetricScalar::epsilon()` for the scalar in use — not a literal constant, and not a caller
parameter.** A normative `1e-8` would be **exactly zero** in `Q32` (fact 3: `SCALE = 1 << FRAC_BITS`),
collapsing the predicate into the strict `> 0` form that **refuses the singular-but-PSD matrices RFC
047 §2.2 admits**. Use `MetricScalar::abs` for `maxᵢ |Qᵢᵢ|`.

Scaling by `maxᵢ |Qᵢᵢ|` makes the verdict invariant to the units `Q` is written in — proof 7.

**Add no new public constant.**

## 3. S3 — the validation dimension

```rust
pub const POSITIVE_SEMIDEFINITE: Self = Self(0b0001_0000);
```

Recompose `ALL` to include it — fact 4, and `ALL`'s own doc comment licenses exactly this. RFC 058
§2.5's finding that `ValidationScope` is not the defect still holds; **do not restructure it.**

## 4. S4 — RFC 047 §2.2, in the SAME COMMIT as the check

**This is the one coupling in this handoff that must not be split.** Until the check exists, §2.2's
"unverified caller precondition" is **true**; once it exists, it is **stale**. Amending early
describes a check that does not exist; amending late leaves a false sentence. **One commit, both
edits.**

RFC 047 is in `accepted/`, so add in-place **Amendment 2** under RFC 000's rule. Restate §2.2's
precondition clause only — symmetry and semidefiniteness both checkable on request, neither checked
by default. **The problem class itself does not change. Touch no other RFC 047 section.**

## 5. The fixture — values verified, do not re-derive

```toml
# Q  = [[1, 1], [1, 1]]   symmetric; eigenvalues 2 and 0; PSD and SINGULAR
# c  = (-2, 0)
# lo = (0, 0)   hi = (1, 1)
# x* = (1, 0)   f* = -3/2
# step_scale = 1/2
```

General `quadratic`/`linear` form (RFC 058 S1), `fixture_contract = "constrained"`.

**Why this matrix:** `LDLᵗ` pivots are `d₁ = 1`, `d₂ = 0` **exactly**. A strict `> 0` test rejects it;
§2's predicate accepts it. **It is the discriminator between definiteness and semidefiniteness** —
the reason the fixture exists.

**Why `c = (-2, 0)` and not something symmetric:** with `c₁ = c₂` the optimal set is a whole
**segment** along the null direction `(1,-1)` and no single point is correct. `c₁ ≠ c₂` makes the
objective strictly decreasing along that direction, so the box corner pins a **unique** minimiser.
Verified: for fixed `s = x₁+x₂`, `f = ½s² - 2x₁` is minimised by `x₁ = min(1, s)`; both branches
minimise at `s = 1` → `(1, 0)`. Gradient there is `(-1, 1)`, so **KKT is strictly active on both
bounds** — non-degenerate, which matters because a singular `Q` plus a degenerate optimum would make
the expected point an artefact of the tolerance. Projected gradient at `α = 1/2` reaches `(1, 0)`
from `(0,0)`, `(1,1)`, `(½,½)` and `(0,1)`.

**`step_scale = 1/2`, and this is the first fixture where RFC 058 A6.4's trap actually bites.**
`λ_max = 2`, `maxᵢ Qᵢᵢ = 1`, so the convergent band is `α < 2/λ_max = 1` and the corpus's diagonal
convention `α = 1/maxᵢ Qᵢᵢ` gives **exactly 1 — on the boundary, not strictly inside.** A6.4's
corrected condition `λ_max ≥ 2·maxᵢ Qᵢᵢ` holds here with equality (`2 ≥ 2`).

**The header must state that and must not overstate it.** The diagonal rule here is *at* the
boundary and carries **no convergence guarantee**; it is **not** "divergent". Architect review 144
corrected A6.4 for exactly that overstatement, and the overstatement reached a tracked corpus file
because it was transcribed faithfully. **Do not repeat the shape of that error in this header.**

### 5.1 A second fixture is owed, because the one above cannot fail the predicate

`Q = [[1,1],[1,1]]` factorizes **exactly** in binary: pivots `[1.0, 0.0]`, and `0.0 ≥ -ε·1.0` holds
for **any** `ε ≥ 0`. **It therefore accepts under the tightest possible tolerance and cannot detect
the defect Amendment 2 A2.2 fixed.** It stays — it is the definiteness/semidefiniteness
discriminator — but it is not evidence about the tolerance.

**Add a second singular-PSD fixture whose factorization is *not* exact in binary floating point**,
so the corpus exercises the tolerance. Derive its optimum in exact rationals and pin it with the
box, as §5's was. **Report the trailing pivot you measure**, so the tolerance can be checked against
a real number rather than against the argument for it.

## 6. The refusal is a unit test, not a fixture

`Q = [[1,2],[2,1]]`: eigenvalues `3` and `-1`, `LDLᵗ` pivots `1` and `-3`.
`require_positive_semidefinite` must return `UnsupportedProblemStructure`.

**A unit test, not a corpus fixture** — Amendment 1 A1.1. The expected-error machinery (fact 7)
covers default-path refusals only, PSD is opt-in, and the corpus has no per-fixture scope field
because RFC 058 added none either (fact 6). **Do not add one.**

## 7. Proofs — asserted numbers, not prose

1. **The singular case is accepted:** `Ok` for `Q = [[1,1],[1,1]]`, **and** assert that a strict
   `> 0` pivot test would reject it. Both halves, or the discriminator is unproven.
2. **The indefinite case is refused** with `UnsupportedProblemStructure` specifically.
3. **The bound holds at the measured tier:** instantiate the check over **`Q32`** — a
   `DivisibleScalar + MetricScalar` that is **not** `AdvancedNumericalScalar`. This makes §1's
   central claim an assertion of the type system rather than a belief.
4. **Workspace boundary pinned on both sides:** `WorkspaceTooSmall` at `n*n - 1`, `Ok` at `n*n`.
5. **Refusal vocabulary unchanged:** `SolverError` still has **13** variants, and
   `refusal_vocabulary_case`'s both-direction assertion passes **unmodified**.
6. **`ALL` includes the new bit**, asserted as a value, **and the count of live bits asserted as a
   number** so a later addition cannot pass silently.
7. **Unit invariance:** scaling `Q` by a positive constant does not change the verdict.
7b. **Randomized differential test** (Amendment 2 A2.6): over many seeds, dimensions and rank
   deficiencies, every constructed singular PSD matrix is **accepted** and every constructed
   indefinite matrix is **refused**. Report **counts**. The tolerance currently rests on a scaling
   argument plus eight matrices, and the absence of this test is why A2.2's defect reached a frozen
   RFC.
7c. **Pivoting is proven, not asserted:** show a singular PSD case the **unpivoted** factorization
   refuses and the **pivoted** one accepts.
8. **§4's coupling held:** state the **single SHA** carrying both the check and RFC 047 Amendment 2.
9. **Device cost re-measured:** state `.text+.rodata` and the headroom against the **11809** limit.

## 8. What must not be swept in

- **No front door.** RFC 047 Phases IV-VI stay unimplemented; RFC 058 §6's "contract only" holds.
- **No PSD check by default**, and none inside a solve loop.
- **No new `SolverError` variant, no new public constant, no fixture key, no corpus field.**
- **No conditioning or rank diagnostics.** A PSD-but-singular `Q` is **accepted**, not flagged;
  `IllConditioned` and `SingularMatrix` stay unused by this path.
- **No new dependency.** `libm` stays reserved and inert.
- **No kernel change** — RFC 058 A6.3 measured that none is needed.
- **No rename of `MetricScalar::epsilon()`.** Closed by Amendment 2 A2.1: the name is **accurate**,
  since both implementors return machine epsilon or its ULP analogue. **Correct its doc comment,
  which is false, and leave the name alone.**

## 9. Verification

- `cargo xtask check` exits **0** with **21** PASS lines. **Gate on the exit status and assert the
  count as a number** — do not paste a status line as evidence.
- Full workspace tests pass; state per-crate counts.
- The `no_std` and `thumbv7em-none-eabihf` builds pass.

## 10. Report back

1. Each slice: what changed, and which proof it satisfies.
2. §7's nine proofs as asserted numbers, including the single SHA for item 8.
3. The fixture's header text, so the A6.4 wording can be checked before it is tracked.
4. The device measurement from proof 9.
5. **Anything in this handoff, in RFC 061, or in its Amendment 1 that you believe is wrong.** Not a
   courtesy item: you have found a real architect defect in each of the last four rounds — A6.4's
   overstatement, RFC 060 S3's impossible `None` reason, RFC 060 proof 1's collision with the tree,
   and the `epsilon = 1e-5` misapplication. **§1's `UnsupportedProblemStructure` routing and §5's
   uniqueness argument are the two places I would look first.**
