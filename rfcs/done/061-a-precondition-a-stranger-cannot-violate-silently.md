# RFC 061 - A Precondition A Stranger Cannot Violate Silently

**Status.** Implemented (v0.27.0). Amendments 1-3 were made while Accepted, under RFC 000's in-place-amendment rule.

**Author tier.** `architect`.

**Governing scoping.** Authorized by the owner on 2026-12-05 ("Authorized."), on the four decisions
at [`rfcs/handoffs/psd-precondition/scope-and-decision-points.md`](../handoffs/psd-precondition/scope-and-decision-points.md)
§4 and the three slices at [`rfcs/handoffs/release-0.27.0/scope-and-decision-points.md`](../handoffs/release-0.27.0/scope-and-decision-points.md)
§4. RFC 061 is `0.27.0`'s reason; RFC 062 is the rest of `0.27.0`.

**Target release: `0.27.0`.** One new public function and one new `ValidationScope` bit in a
published crate are "new, backward compatible functionality … introduced to the public API", which
**Semver 2.0.0 clause 7** makes a MINOR. The `0.26.1` placeholder the `0.26.0` cut opened is
superseded.

## 0.1 Amendment 1 (2026-12-05)

Made while Accepted, under RFC 000's in-place-amendment rule, **before any implementation
handoff** — RFC 058 Amendment 1's precedent. Three findings from deriving §7's fixtures, one of
which corrects §7.

### A1.1 §7's second fixture is withdrawn as a corpus fixture

§7 said "a second fixture is owed for the refusal side". **Measured: the corpus cannot express it
without machinery this release did not authorize.**

- `constrained.rs:975-981` accepts exactly four expected-error values — `invalid-input`,
  `non-finite-input`, `numerical-domain`, `overflow` — with `other => Fail("unknown expected
  error")`.
- **Every one of them is a refusal the solver performs by default.** `pfo-box-invalid-bound-001.toml`
  refuses because the bound is invalid, not because a caller asked for a check.
- `require_positive_semidefinite` is **opt-in**. For a fixture to assert its refusal, the runner
  would have to opt in to the PSD scope *per fixture*, which is a new corpus field or convention —
  and the corpus has none, because **RFC 058 did not add one either**: `symmetry_coverage_of`
  (`constrained.rs:1289`) sits inside the `#[cfg(test)]` region that begins at `:1077`, so symmetry
  coverage is **derived in a test helper, not declared in a fixture**.

**So the refusal side is asserted as a unit test, which §9 proof 2 already required**, and the
corpus gains **one** fixture, not two. `Q = [[1,2],[2,1]]` (eigenvalues `3` and `-1`, `LDLᵗ` pivots
`1` and `-3`) remains the instance; it is a unit test's matrix, not a fixture's.

**This also means RFC 061 adds no fixture key and no corpus field**, which §11.1's non-goals should
have said and did not.

### A1.2 Fixture 1 is derived, verified, and recorded here so no one re-derives it

```text
Q  = [[1, 1], [1, 1]]        symmetric; eigenvalues 2 and 0; PSD and SINGULAR
c  = (-2, 0)
lo = (0, 0)      hi = (1, 1)
x* = (1, 0)      f* = -3/2
```

- **`LDLᵗ` pivots are `d₁ = 1`, `d₂ = 0` exactly.** A strict `> 0` test **rejects**; §4's scaled
  predicate **accepts** (`0 ≥ -ε·1`). This fixture is therefore the discriminator between positive
  *definiteness* and the *semi*definiteness §2.2 states — which is the whole reason it exists.
- **The minimiser is unique**, by the parametric argument: for fixed `s = x₁+x₂`, `f = ½s² - 2x₁` is
  minimised by taking `x₁` as large as the box allows, so `x₁ = min(1, s)`; both branches minimise
  at `s = 1`, giving `(1, 0)`. Verified by an exact-rational scan.
- **KKT is strictly active on both bounds.** The gradient at `x*` is `(-1, 1)`: `x₁` is at its upper
  bound with `∂f/∂x₁ = -1 < 0`, `x₂` at its lower bound with `∂f/∂x₂ = 1 > 0`. **Non-degenerate**,
  which matters because a singular `Q` plus a bound-degenerate optimum would make the fixture's
  expected point an artefact of the tolerance.
- **Simulated.** Projected gradient at `α = 1/2` reaches `(1, 0)` with `f = -3/2` from `(0,0)`,
  `(1,1)`, `(½,½)` and `(0,1)`.

Values stated in exact rationals, per the method architect reviews 141 and 144 used. §7's warning
about a non-unique minimiser along the null direction was the right worry and `c = (-2, 0)` is what
resolves it: `c₁ ≠ c₂` makes the objective strictly decreasing along the null direction `(1,-1)`, so
the box corner pins the optimum instead of a segment being optimal.

### A1.3 This is the first fixture where RFC 058 A6.4's trap actually bites

For this `Q`: `λ_max = 2` and `maxᵢ Qᵢᵢ = 1`, so the convergent band is `α < 2/λ_max = 1` and the
corpus's diagonal convention `α = 1/maxᵢ Qᵢᵢ` gives **exactly `1`** — **on the boundary, not
strictly inside it**. A6.4's corrected condition is `λ_max ≥ 2·maxᵢ Qᵢᵢ`, and here `2 ≥ 2` holds
with equality.

**Architect review 144 corrected A6.4 for overstating this**, because for `0.26.0`'s correlated-`Q`
fixture `3 < 4` and the diagonal rule was safely inside the band. **This fixture is where the
corrected A6.4 earns its keep**, and the step must come from `λ_max` with a strict inequality:
`step_scale = 1/2`, not `1/maxᵢ Qᵢᵢ`.

**The fixture header must state this and must not overstate it** — the diagonal rule here is *at*
the boundary, which carries no convergence guarantee; it is not "divergent". A6.4's own history is
why that distinction is spelled out rather than left to the writer.

## 0.2 Amendment 2 (2026-12-05)

Made while Accepted, **before any implementation begins**, on architect review 146, which the owner
requested by asking what the blocker on renaming `MetricScalar::epsilon()` was and then
*"Review it carefully with my fundamental philosophy."* **The rename question was concealing two
defects in this RFC**, and the measurement that found them happened only because the owner pushed
on a cost I had asserted rather than measured.

### A2.1 `MetricScalar::epsilon()` is not renamed — the name is accurate

Measured: `scalar/primitive.rs:111` is `fn epsilon() -> Self { <$t>::EPSILON }` for `f32` and `f64`,
and `scalar/fixed_point.rs:359` is `Self(1)` — one ULP, the Q-format analogue. **It *is* machine
epsilon.**

RFC 001 §3.6 conditioned its rename on users "confus[ing] it with primitive machine epsilon".
**There is nothing to confuse**, so the condition is **discharged by measurement rather than by
rename**, and §11.2's deferral is closed. My recommendation of `default_tolerance()` is withdrawn:
it would have made the name *less* truthful and hidden from a reader that the value is the scalar
type's tightest representable quantum.

**The real defect is the doc comment.** `scalar.rs`'s `epsilon` comment says "not necessarily
primitive machine epsilon", which is **false for every implementor in the tree** — a property-**G**
claim no gate checks, the same shape review 145 §3 found at `documentation-convention.md:137`.
**Correcting it is in this RFC's scope**, since the implementer is editing that file anyway.

### A2.2 §4's predicate was too tight, and refused the class it exists to accept

**This corrects a frozen normative sentence.** §4 as first written:

> ~~`dᵢ ≥ -( S::epsilon() · maxᵢ |Qᵢᵢ| )`~~

With `S::epsilon()` being one machine epsilon (A2.1), that tolerance does not grow with dimension
while `LDLᵗ` round-off does. Simulated on singular PSD `Q = AᵗA` in `f64`:

| `n` | rank | min pivot | `-ε·maxᵢ|Qᵢᵢ|` | struck predicate |
|---|---|---|---|---|
| 8 | 6 | `-8.88e-16` | `-1.99e-15` | ACCEPT |
| **10** | **7** | **`-9.50e-14`** | **`-3.06e-15`** | **REFUSE** |
| **24** | **18** | **`-4.26e-14`** | **`-6.39e-15`** | **REFUSE** |

**A 10×10 rank-7 singular PSD matrix was refused** — exactly the class RFC 047 §2.2 admits and
exactly why §2 and the PSD scope file's decision 2 rejected the strict `> 0` test. The struck
predicate reproduced the defect it was designed to avoid, one order of dimension up.

**The predicate is restated as:**

```text
dᵢ ≥ -( n · S::epsilon() · maxᵢ |Qᵢᵢ| )
```

where `n` is the matrix order. Measured: across the sampled matrices the smallest multiple of
`ε·maxᵢ|Qᵢᵢ|` accepting every singular PSD case is **≈ 8.8**, so `n` carries margin, and the
scaling matches the `O(n·u·‖Q‖)` growth expected of the pivoted factorization. **Eight matrices at
one seed is corroboration, not a bound** — hence A2.6.

Everything else in §4 stands: `ε` is still `MetricScalar::epsilon()` and not a literal or a caller
parameter, and scaling by `maxᵢ|Qᵢᵢ|` still carries the unit invariance of proof 7.

### A2.3 §3's `LDLᵗ` requires symmetric diagonal pivoting

§3 named `LDLᵗ` and said nothing about pivoting. Without it, error growth on a singular matrix is
unbounded. Measured, same matrices, pivoting on the largest remaining diagonal:

| `n` | rank | unpivoted | pivoted | gain |
|---|---|---|---|---|
| 10 | 7 | `-1.81e-14` | `-1.69e-16` | ~107× |
| 32 | 24 | `-1.62e-13` | `-1.00e-14` | ~16× |
| 48 | 30 | `-4.53e-13` | `-9.11e-14` | ~5× |

**Diagonal pivoting is the standard for semidefinite matrices and is stable.** It needs only `abs`
and an ordering, both already on `MetricScalar`, so **§3's bound is unchanged**.

**Pivoting alone does not fix A2.2** — with bare `ε` the pivoted factorization still refused 3 of 8
cases. **Both changes are required; neither suffices.**

### A2.4 §3's workspace stays `n*n`, and the reason is load-bearing

Pivoting must track exchanges, and an explicit permutation needs `n` slots of **`usize`**, which a
`&mut [S]` workspace **cannot hold**. It does not need one: this function returns a **verdict, not
a factor**, so it swaps rows and columns **physically** in the workspace copy and discards the
permutation. **So §3's `n*n` and its `WorkspaceTooSmall` boundary survive unchanged.**

**If a later RFC wants the factorization returned, the signature changes** — recorded here so that
is a decision rather than a discovery.

### A2.5 §7's fixture cannot fail the predicate, so a second one is owed

`Q = [[1,1],[1,1]]` factorizes **exactly** in binary: pivots `[1.0, 0.0]`, and `0.0 ≥ -ε·1.0` holds
for **any** `ε ≥ 0`. **So that fixture accepts under the tightest possible tolerance and would have
shipped A2.2's defect green**, with a conformance fixture asserting the opposite of the behaviour
users would meet.

Same shape as §4.5 item 3 of RFC 058, where a green `size-budget` was going to be evidence about a
path the build never exercised. **A fixture that cannot fail the predicate is not evidence about the
predicate.**

Amendment 1 A1.2's fixture **stands** — it is still the definiteness/semidefiniteness discriminator
and its values are still correct. **A second singular-PSD fixture is owed whose factorization is
*not* exact in binary floating point**, so the corpus can actually exercise the tolerance. Its
values must be derived in exact rationals and its expected solution pinned by the box, as A1.2's
was.

### A2.6 §9 gains a randomized differential test

The tolerance in A2.2 rests on a scaling argument plus eight matrices. **§9 gains a proof:** a
randomized differential test over many seeds, dimensions and rank deficiencies, asserting that
every constructed singular PSD matrix is **accepted** and every constructed indefinite matrix is
**refused**, reported as counts. This is the method architect reviews 141 and 144 used, and its
absence is why A2.2 reached a frozen RFC.

## 0.3 Amendment 3 (2026-12-05)

Made while Accepted, **after the implementation was accepted** by architect review 147 (commit
`15bb297`, on `main` at `6a93dbb`). **All three items are architect defects, not the
implementer's**, and none required holding the implementation.

### A3.1 A2.5 asked for the wrong fixture property; here is the right one, derived

**A2.5 required a second fixture whose "factorization is *not* exact in binary floating point".
That is necessary and not sufficient.** The fixture shipped under it,
`qp-linear-2d-psd-singular-tolerance-001.toml`, has a trailing pivot of **`+2.22e-16` — positive** —
so a strict `dᵢ > 0` test accepts it too and it does not discriminate. It does exercise the
`|d| ≤ tolerance` near-zero branch, so it is not idle; it simply is not evidence about the **sign**
A2.2's minus exists for.

**The property that matters is a negative trailing pivot inside the band.** Measured: of the
singular PSD `2×2` rationals `[[a,b],[b,b²/a]]` with `a`, `b` exactly representable, **120 leave a
negative `f64` trailing pivot**. One more fixture is owed, fully derived here so none of it is
re-derived downstream:

```text
Q  = [[3, 19], [19, 361/3]]        row-major, general `quadratic` form (RFC 058 S1)
c  = (-3/2, 0)                     `linear`
lo = (0, 0)      hi = (1, 1)
x* = (1/2, 0)    f* = -3/8
```

- **Exactly singular PSD in rational arithmetic.** `det = 3·(361/3) − 361 = 0`, and
  `Q = (1/3)·u·uᵗ` with `u = (3, 19)`, so `Q` is **rank 1** with null direction `(19, −3)`.
- **Its `f64` image is *indefinite*, and the header must say so.** `361/3` rounds to
  `120.33333333333333`, which is **below** `361/3`, so the matrix the solver actually reads has exact
  determinant **`−1.421085e-14`**. **Do not write that the `f64` matrix is PSD — it is not.** It is
  the rounding image of a PSD matrix, and admitting it is exactly what the tolerance is for.
- **The discriminator, measured.** Pivoting selects `(1,1)` first (`120.33 > 3`):
  `d₁ = 120.33333333333333`, **`d₂ = −4.440892098500626e-16`**. The band is
  `−n·ε·max|Qᵢᵢ| = −5.343873e-14`.

  | test | verdict |
  |---|---|
  | strict `dᵢ > 0` | **REJECT** |
  | A2.2's `dᵢ ≥ −(n·ε·max|Qᵢᵢ|)` | **ACCEPT** |

- **The optimum is exactly representable**, deliberately: `c₀ = −3/2`, `x₀* = 1/2` and `f* = −3/8`
  are all exact in `f64`, so only `Q₁₁` carries rounding. Gradient at `x*` is `(0, 19/2)`: `x₀` is
  **interior** with a zero component, `x₁` at its lower bound with `19/2 > 0`. Unique, because
  `c·(19,−3) = −57/2 ≠ 0` makes `f` strictly decreasing along one null direction; confirmed by an
  exact-rational grid scan over `[0,1]²`.
- **A6.4's trap does *not* bite here, and the header must not pretend it does.**
  `λ_max = trace = 370/3 ≈ 123.33` (rank 1) and `2·max|Qᵢᵢ| = 722/3 ≈ 240.67`, so
  `λ_max < 2·max|Qᵢᵢ|` and the corpus's diagonal convention `1/max|Qᵢᵢ| ≈ 0.00831` **is strictly
  inside** the band `α < 2/λ_max ≈ 0.01622`. **Use the ordinary convention** and say that the trap
  does not apply to this instance — the opposite situation to
  `qp-linear-2d-psd-singular-discriminator-001.toml`, where it does.

### A3.2 The row bound's limit is documented, and no code change is asked for

Neither this RFC nor its handoff specified near-zero-pivot handling; the implementer designed it and
said so. The shipped bound refuses when `aₖⱼ² > tolerance · max|Qᵢᵢ|`, which inherits a square root,
so it admits indefiniteness up to `≈ √(n·ε)·max|Qᵢᵢ|` when **two or more diagonals vanish
together**. Measured:

```text
Q = [[1,0,0],[0,0,d],[0,d,0]]    symmetric; eigenvalues 1, +d, -d  -> INDEFINITE for any d > 0
tolerance = n*eps*max|Qii| = 6.661e-16
d = 1e-6  -> REFUSE (row bound)
d = 1e-8  -> ACCEPT     eigenvalue -1e-8, ~1e7 outside the band this RFC states
```

**The obvious sharper bound was measured and is worse.** Cauchy–Schwarz against the companion
diagonal `aⱼⱼ` rather than `max|Qᵢᵢ|`:

| bound | false refusals, 1000 random singular PSD | false accepts, 1000 random indefinite |
|---|---|---|
| **shipped** | **0** | **0** |
| companion-diagonal | **215** | 0 |

**So the implementation is better than the alternative this amendment would otherwise have
prescribed, and it stands unchanged.** Prescribing the sharper bound from the reasoning alone would
have traded a constructed false accept for a 21.5% false-refusal rate on ordinary rank-deficient
Gram matrices — the same mistake A2.2 made, avoided only because the remedy was simulated before
being demanded.

**What is owed is the doc comment, under property B.** `require_positive_semidefinite`'s comment
states its refusal conditions correctly but not the **limit** of the row bound. It must record that
a near-zero pivot's row bound admits indefiniteness of order `√(n·ε)·max|Qᵢᵢ|` when several
diagonals vanish together, that this is **measured and accepted** rather than an oversight, and that
RFC 047 §2.2's mandatory `lo ≤ x ≤ hi` keeps the feasible set compact so such a residue cannot
produce unbounded descent.

### A3.3 Proof 7b's indefinite family cannot reach the branch it most needed to test

Proof 7b builds indefinite matrices as `Q = A·Aᵗ` with **one diagonal entry forced negative**.
Pivoting selects the largest diagonal **by magnitude**, so that entry is chosen early and refused by
the pivot predicate: **the row-bound branch is never entered.** The branch written to fix the
implementer's own first defect is therefore exercised by exactly one hand-written case,
`[[0,1],[1,0]]`, which sits outside A3.2's window — which is why 500 seeds passed with the window
open.

**Proof 7b gains a second negative family:** matrices whose diagonals are **all** near zero with
constructed off-diagonal residue, the `[[1,0,0],[0,0,δ],[0,δ,0]]` shape, swept across `δ`.

**The assertion must match A3.2's documented limit, not exceed it.** A test asserting that every
such matrix is refused would claim more than the function delivers and would fail. Assert the
**boundary**: refused above the documented order, accepted below it.

## 1. The gap

RFC 047 §2.2 states the problem class normatively and binds it to every user-facing document and
every front door:

> Minimize `f(x) = ½xᵀQx + cᵀx` subject to `lo ≤ x ≤ hi` and `Ax ≤ b`, with all data finite and
> **`Q` symmetric positive semidefinite as an unverified caller precondition**.

After RFC 058, **symmetry is checkable** (`require_symmetric`, `ValidationScope::SYMMETRY`) and
**positive semidefiniteness is checkable nowhere**. `crates/` contains no PSD test of any kind.

**What that costs a caller.** Hand the solver a symmetric `Q` with a negative eigenvalue. The
objective is unbounded below along that eigenvector, so the problem has no minimum. The kernels do
not notice: the projected gradient step runs, the iterate slides until it hits a box face or the
iteration cap, and the solver **returns a converged-looking answer to a question that has none**.
The caller receives coordinates and a status, with nothing marking them meaningless.

**Why "it is documented" is not an answer.** §2.2 says *unverified*, so nothing is hidden and
nothing is false. But a precondition a stranger cannot be stopped from violating is the weakest
form of *safe and secure* available, and RFC 058 §8 already recorded symmetry as "the right first
half" — this RFC is the second half, not a new idea.

**Why it is a minor and not a patch.** `require_positive_semidefinite` and
`ValidationScope::POSITIVE_SEMIDEFINITE` are new public symbols, and `ValidationScope::ALL` gains a
bit, so a caller asking for `ALL` gets a refusal they did not get at `0.26.0` — on a problem that
was always outside the stated class, but a new refusal nonetheless.

## 2. What "positive semidefinite" must mean here

**§2.2 says semidefinite, not definite, and the difference is the whole design.** A PSD `Q` may be
**singular**: a zero eigenvalue is admitted. `Q = [[1,1],[1,1]]` is PSD, singular, and a perfectly
ordinary least-squares Hessian for two perfectly correlated predictors.

So the check must **accept** singular `Q` and refuse only genuine indefiniteness. A strict
"every pivot `> 0`" test is positive *definiteness*, refuses a class §2.2 admits, and would
contradict the normative sentence — which is why §4's decision 2 rejected it.

## 3. S1 — the check

```rust
pub fn require_positive_semidefinite<M, S>(
    m: &M,
    workspace: &mut [S],
) -> Result<(), SolverError>
where
    M: MatrixAccess<Scalar = S>,
    S: DivisibleScalar + MetricScalar;
```

**Placement.** `crates/loeres/src/access/matrix.rs`, beside `require_symmetric`, and re-exported at
the crate root as `require_symmetric` is (`lib.rs:30-37`).

**The bound is forced, not chosen.** Measured in the PSD scope file §6.1:

- `BaseScalar` is `Copy + Clone + PartialEq + Sized` with `zero one add sub mul neg is_zero`. It
  has **no division and no ordering** — `PartialEq`, not `PartialOrd`. `MatrixAccess::Scalar` is
  bound `BaseScalar` (`access/matrix.rs:22`), under which a pivot can neither be divided by nor
  compared to zero. **`require_symmetric` works at that tier only because `!=` needs just
  `PartialEq`.**
- `Q32<FRAC_BITS>` implements `BaseScalar`, `PartialOrd`, `OrderedScalar`, `FiniteScalar`,
  `DivisibleScalar` and `MetricScalar` — and **not `AdvancedNumericalScalar`**, whose
  `checked_sqrt`/`ln`/`exp` are out of scope for the fixed-point baseline (RFC 041 §4).

**Therefore `LDLᵗ`, not Cholesky.** Cholesky needs `checked_sqrt`, which would bound this check at
`AdvancedNumericalScalar` and leave **the fixed-point scalar family — the embedded case — with no
PSD check at all**. `LDLᵗ` needs divide, multiply, subtract, `abs` and a comparison, so it bounds at
`DivisibleScalar + MetricScalar`, which is exactly `AdvancedNumericalScalar`'s own supertrait set.
**The scalar family decided the algorithm.**

**The workspace, and why it is not a wart.** `LDLᵗ` needs `O(n²)` mutable scratch and `loeres` is
`no_std` with no allocator, so the scratch is the caller's. `workspace.len() < n*n` returns
`SolverError::WorkspaceTooSmall`, whose own doc comment is "the caller-provided workspace cannot
hold the required scratch state" — the variant exists for exactly this. **This is the one place
this RFC costs the user something** (§10.1).

**Refusals, all existing variants — no new one.**

| Condition | Refusal | Why |
|---|---|---|
| `m` not square | `InvalidDimension` | identical to `require_symmetric` |
| `workspace` too small | `WorkspaceTooSmall` | its documented purpose |
| a pivot fails §4's predicate | `UnsupportedProblemStructure` | `require_symmetric`'s own variant for "not a problem in the class this checks for" |
| a division overflows | `Overflow` | propagated from `checked_div`, not reinterpreted |

**No new `SolverError` variant**, so RFC 058 S3's both-direction refusal-vocabulary assertion and
`refusal_vocabulary_case` are untouched. This follows RFC 058 §4.3's prefer-an-existing-variant
convention rather than re-arguing it.

**Symmetry is a precondition of this check, not a part of it.** `LDLᵗ` on an asymmetric matrix is
meaningless, and `require_symmetric` already exists. This function **does not** re-check symmetry:
it documents that symmetry is assumed and names `require_symmetric`. Two checks, two names, each
doing one thing — the alternative is one function with two failure meanings behind one variant.

**It never runs inside a solve loop**, exactly as `require_symmetric` does not.

## 4. S2 — the tolerance predicate

A floating-point `LDLᵗ` needs a threshold, and the threshold is user-visible because it decides
which borderline matrices are refused. Decision 2 authorized a **scaled tolerance** with `ε`
stated normatively rather than caller-supplied.

**The normative predicate.** Let `S` be the scalar in use. Accept iff every pivot `dᵢ` satisfies

```text
dᵢ ≥ -( n · S::epsilon() · maxᵢ |Qᵢᵢ| )
```

**Amendment 2 A2.2 restated this predicate in place.** It first read
`dᵢ ≥ -( S::epsilon() · maxᵢ |Qᵢᵢ| )`, without the `n`, which **refused singular PSD matrices from
`n = 10`** — the class §2.2 admits. The `n` is not decoration.

**`ε` is `MetricScalar::epsilon()` for the scalar in use — not a literal constant.** Decision 2's
wording, "`ε` named normatively", taken as a single number **is not implementable**, and the PSD
scope file §6.2 measures why: `Q32`'s resolution is `SCALE = 1 << FRAC_BITS`
(`scalar/fixed_point.rs:144`), so a normative `1e-8` is **exactly zero** in the fixed-point type and
the predicate would silently collapse into the strict form decision 2 rejected. A per-type `ε` is
the only form that holds across the implemented family.

`MetricScalar::epsilon()` is already defined as "the scalar type's default numerical tolerance unit
for Loeres algorithms (not necessarily primitive machine epsilon)". So this honours decision 2's
intent exactly — scaled, stated, not caller-supplied — while adding **no new public constant and no
new concept for a reader to learn**. `maxᵢ |Qᵢᵢ|` uses `MetricScalar::abs`.

**Scaling by `maxᵢ |Qᵢᵢ|` rather than by `1`** makes the predicate invariant to the units `Q` is
written in: a Hessian in metres and the same Hessian in millimetres must get the same verdict.

**A measured consequence for fixed-point.** `Q32::checked_div` returns `Overflow` rather than
silently saturating (RFC 041 §0.3), so a near-zero pivot on `Q32` **refuses** rather than producing
a garbage factor. The fixed-point path is safe here by construction, not by tolerance.

**§10.2 discloses a dependency this predicate carries** and does not hide it in an appendix.

## 5. S3 — the validation dimension

```rust
pub const POSITIVE_SEMIDEFINITE: Self = Self(0b0001_0000);
```

`ValidationScope`'s live bits are `FINITE 0b0000_0001`, `PROBLEM_CONFIG 0b0000_0010`,
`PRELOOP 0b0000_0100`, `SYMMETRY 0b0000_1000` (`validation.rs:26-32`), so **`0b0001_0000` is the
next free bit**. `ALL` is recomposed to include it, which `ALL`'s own doc comment already
licenses: *"composed from the current bits, not a forever-complete claim. Later RFCs that add a
dimension redefine `ALL` for their release."* **This is the documented mechanism, not an exception
to it** — RFC 058 §2.5's finding that `ValidationScope` is not the defect still holds.

## 6. S4 — RFC 047 §2.2, amended at implementation

Decision 3 authorized amending **at implementation, in the same commit as the check**. Once a check
exists, "unverified caller precondition" is stale; until one exists, it is **true**. So:

- Amending **early** would make §2.2 describe a check that does not exist — the false-claim
  direction this project forbids.
- Amending **in the same commit** opens no falsehood window in either direction.

RFC 047 is in `accepted/`, so in-place **Amendment 2** is available under RFC 000's rule. The
amendment restates §2.2's precondition clause only: `Q` symmetric positive semidefinite, with
symmetry and semidefiniteness **both checkable on request and neither checked by default**. The
problem class itself does not change, and no other RFC 047 section is touched.

**This is a single-commit coupling, and the implementation handoff must say so**, because splitting
it is the one way to produce a false normative sentence here.

## 7. The corpus

**No existing fixture can express the case this check exists to accept.**
`xtask/src/checks/conformance/constrained.rs:470` requires `"quadratic_diag must be finite and
> 0"`, so the sugar form cannot carry a singular `Q`, and the general form RFC 058 S1 added is the
prerequisite — now in place.

This RFC owes **one fixture** whose `Q` is symmetric, PSD and **singular**: a zero eigenvalue,
accepted by §4's predicate, refused by a strict test. The natural instance is
`Q = [[1,1],[1,1]]`, whose eigenvalues are `2` and `0`.

**The optimum must be derived in exact rationals before the fixture is written**, per the method
architect reviews 141 and 144 used, and a singular `Q` makes the minimiser **non-unique** along the
null direction — which is precisely why the fixture is worth having and why its expected values
need care. If box bounds do not pin a unique minimiser, the fixture must constrain them so they do;
a conformance fixture cannot assert a point when a set is correct.

**A second fixture is owed for the refusal side**: a symmetric indefinite `Q` that
`require_positive_semidefinite` must reject. `Q = [[1,2],[2,1]]` has eigenvalues `3` and `-1`.

## 8. What must not change

- **No kernel change.** RFC 058 A6.3 measured that `problem.rs:106-110`'s `gradient_into` is
  already a general mat-vec and the device step guard at `solve/constrained.rs:406-435` is already
  correct for a correlated `Q`. This RFC adds an opt-in front-of-loop check and touches no kernel.
- **No default behaviour change.** A caller who does not ask for `POSITIVE_SEMIDEFINITE` and does
  not call the function sees exactly `0.26.0`'s behaviour.
- **No new dependency** in any published crate. `libm` stays reserved and inert.
- **The device path.** RFC 058 A4.3/A4.4 measured that an opt-in validation path the device
  reference never calls contributes **zero** instantiated bytes, and `zero_bleed.rs:24` forbids
  `loeres-device -> loeres-cluster`. `size-budget`'s headroom is **1081 bytes of an 11809 limit**,
  which catches accidental reachability.
- **`xtask/target-profiles.toml`** and `CHANGELOG.md` history: untouched, as in RFC 058 A3.1.

## 9. Proofs the implementation must produce

Numbers, not prose — RFC 059's standard.

1. **The singular case is accepted.** `require_positive_semidefinite` returns `Ok` for
   `Q = [[1,1],[1,1]]`, and a strict `> 0` pivot test would reject it. Assert both.
2. **The indefinite case is refused**, with `UnsupportedProblemStructure` specifically.
3. **The bound holds at the measured tier.** A test instantiates the check over a
   `DivisibleScalar + MetricScalar` scalar that is **not** `AdvancedNumericalScalar` — `Q32` — so
   §3's central claim is asserted by the type system rather than believed.
4. **`WorkspaceTooSmall` is returned for `workspace.len() == n*n - 1`**, and `Ok` at exactly
   `n*n`, so the boundary is pinned on both sides.
5. **The refusal vocabulary is unchanged.** `SolverError` still has **13** variants and
   `refusal_vocabulary_case`'s both-direction assertion passes unmodified.
6. **`ALL` includes the new bit**, asserted as a value, and the count of live bits is asserted as a
   number so a later addition cannot pass silently.
7. **Unit invariance:** scaling `Q` by a positive constant does not change the verdict.
8. **§6's coupling held:** RFC 047 §2.2's amendment and the check are in **one commit**. State the
   SHA.

## 10. Where this RFC may be wrong, and what it leans on

### 10.1 The workspace parameter is a real cost to users, and it was weighed

`require_positive_semidefinite(&m, &mut ws)` is not the clean parallel of `require_symmetric(&m)`,
so one idea has two API shapes. That is a genuine cost against the owner's standing requirement
that APIs not confuse.

It was accepted because the confusion cost is **bounded and nameable** — one extra parameter, in a
crate that already has `WorkspaceTooSmall` and caller-provided scratch as an established idiom —
while the safety cost is **unbounded and silent**. And the option that preserves the clean
signature, a cheap sufficient test such as diagonal dominance, was **measured** to refuse ordinary
correlation matrices: a 3×3 equicorrelation matrix at `r = 0.6` has eigenvalues `2.2, 0.4, 0.4`, is
PSD, and fails weak diagonal dominance. That buys the nice signature by making the library wrong
for real problems, which inverts the objective.

### 10.2 This freezes a predicate on a name the tree calls provisional, and the obligation behind it was never discharged

`MetricScalar::epsilon()`'s doc comment says *"Provisional name (RFC 001 §3.6)"*. RFC 001 §3.6 is
more specific than that:

> RFC 001 accepts `epsilon()` only as a provisional name (a candidate replacement is
> `algorithmic_epsilon()`); if RFC 006 or RFC 013 finds that users confuse it with primitive machine
> epsilon, **the name must be changed before the first public release**.

**Measured 2026-12-05:** RFC 006's and RFC 013's only uses of "epsilon" are the conformance
**parity tolerance** `epsilon = 1e-5` (`006:227`, `013:180`) — a different object entirely.
`algorithmic_epsilon` appears **nowhere** in `rfcs/` or `crates/` except RFC 001 itself. So neither
RFC ever examined the question §3.6 delegated to them, and **the deadline passed**: the project has
published through `0.26.0`.

**Worse, the hazard §3.6 named has already materialised inside this project.** "Epsilon" now denotes
two different things in its own documents — the parity tolerance and the scalar tolerance unit — and
that collision produced a real defect: RFC 058 A5.2 records the architect demanding a uniform
`epsilon = 1e-5` for fixture tolerances, a figure taken from the RFC-move checklist and applied to
the wrong predicate. **The confusion RFC 001 predicted for users happened to the architect.**

**What this RFC does about it: discloses and proceeds, and does not rename.** RFC 001 is in
`rfcs/done/`, never amended, so §3.6's condition cannot be discharged in place; and renaming a
public trait method is a **breaking change to a published crate's API**, which is neither in
`0.27.0`'s authorized scope nor something to slip into an RFC about a different subject. §4's
predicate therefore **follows the name**: if `epsilon()` is ever renamed, this predicate's text
moves with it and its meaning does not change.

**This is raised as a decision for the owner in §11.2, not resolved here.**

### 10.3 Two places I may simply be wrong

- **§7's claim that box bounds can pin a unique minimiser for a singular `Q`** is asserted from the
  geometry, not yet from a derivation. If the exact-rational work shows otherwise, the fixture's
  shape changes and §7 is the section that was wrong.
- **§3's table routes a failed pivot to `UnsupportedProblemStructure`** by parallel with
  `require_symmetric`. But that variant's own doc comment reads "well-formed but unsupported by
  the selected **solver/profile**", which is a narrower idea than "outside the problem class". The
  parallel with `require_symmetric` is what justifies it; if the implementer finds that variant's
  documented meaning does not stretch, **say so rather than transcribing this table** — RFC 058
  A6.4 and RFC 060 A1.1 are both cases where the implementer catching my wording was the only
  reason a false claim did not ship.

## 11. Non-goals, and one decision deferred to the owner

### 11.1 Non-goals

- **No front door.** RFC 047 Phases IV-VI stay unimplemented; RFC 058 §6's "contract only" holds.
- **No PSD check by default**, and no check inside a solve loop.
- **No conditioning or rank diagnostics.** `IllConditioned` and `SingularMatrix` stay unused by this
  path: a PSD-but-singular `Q` is **accepted**, not flagged.
- **No equality constraints, no free variables**, per §2.2.
- **No sixth published crate, no `[[bin]]`, no new dependency.**

### 11.2 Closed by Amendment 2: `MetricScalar::epsilon()` is not renamed

> **Resolved 2026-12-05 by architect review 146.** The name is **accurate** — both implementors
> return machine epsilon or its ULP analogue — so RFC 001 §3.6's condition cannot be triggered and
> is discharged by measurement. **The doc comment is corrected instead**, and it is in this RFC's
> scope. The text below is kept as the record of the deferral and of the recommendation
> (`default_tolerance()`) that the measurement **withdrew**.


§10.2 establishes that RFC 001 §3.6's naming condition was never discharged, its deadline has
passed, and the collision it warned about has already cost this project one defect. `0.27.0` now
builds a frozen normative predicate on that name.

**This is the owner's call, with costs both ways.** Renaming to `algorithmic_epsilon()` is a
**breaking change to a published trait method** — in `0.x` that rides a minor, so it *could* ride
`0.27.0`, but it would change code for every caller implementing `MetricScalar` and it is not in
what was authorized. Leaving it makes the provisional name permanent in practice, in a project
whose stated objective is that users not be confused, and this RFC's §4 makes it load-bearing.

**My recommendation is to leave it for `0.27.0` and decide it separately**, because bundling a
user-visible rename into the release that adds the check would mean a caller debugging a new PSD
refusal also has a renamed method to contend with. It is listed in RFC 062 §6 as an open item so it
does not evaporate.
