# RFC 061 corrections handoff — three architect defects, none of them yours

**From.** architect. **Date.** 2026-12-05.
**Governing text.** [`rfcs/accepted/061-a-precondition-a-stranger-cannot-violate-silently.md`](../../accepted/061-a-precondition-a-stranger-cannot-violate-silently.md)
**§0.3 Amendment 3** — read it first. Architect review 147 is the evidence.
**Base.** `6a93dbb` on `main`. `15bb297` and `da227f1` are accepted and pushed.

**Your implementation was accepted as-is.** All three items below are **mine**: two are defects in
my own amendments, and the third is a gap in a test my own amendment mandated. **Nothing here asks
you to change `require_positive_semidefinite`'s logic** — one of the two changes I was going to ask
for was measured **worse than what you shipped** and is withdrawn.

## 0. Measured facts — check any you rely on

1. The accepted implementation is at `crates/loeres/src/access/matrix.rs`; the shipped row bound is
   `entryₖⱼ² > tolerance · max|Qᵢᵢ|` → refuse.
2. `tolerance = n · S::epsilon() · max|Qᵢᵢ|`, built by repeated addition.
3. Two PSD fixtures exist: `conformance/smoke/qp-linear-2d-psd-singular-discriminator-001.toml` and
   `…-tolerance-001.toml`. The corpus holds **27** fixtures, **3** general-objective-form.
4. `cargo xtask check` → exit 0, **21** PASS. Workspace tests **806** (`loeres` 129, `xtask` 402).
5. Proof 7b is `require_positive_semidefinite_proof_7b_randomized_differential_test` in
   `crates/loeres/src/access/tests.rs`; its indefinite family forces one diagonal negative.

## 1. C1 — a third PSD fixture, fully derived (Amendment 3 A3.1)

**Why:** A2.5 asked for a fixture whose factorization is "not exact in binary". That is necessary
and not sufficient — the fixture you built under it has a **positive** trailing pivot (`+2.22e-16`),
so a strict `dᵢ > 0` test accepts it too. **You implemented what I wrote.** The corpus still has no
fixture whose trailing pivot is **negative** inside the band, which is what A2.2's minus sign is for.

**Everything is derived; re-derive nothing, but check what you rely on:**

```text
Q  = [[3, 19], [19, 361/3]]     general `quadratic`, row-major (RFC 058 S1)
c  = (-3/2, 0)                  `linear`
lo = (0, 0)     hi = (1, 1)
x* = (1/2, 0)   f* = -3/8
fixture_contract = "constrained"   (one non-binding constraint row, as your two fixtures carry)
```

- `det = 3·(361/3) − 361 = 0` exactly; `Q = (1/3)·u·uᵗ` with `u = (3,19)` → **rank 1**, PSD, null
  direction `(19,−3)`.
- **`361/3` is not representable.** Write the `f64` nearest, `120.33333333333333`, and verify it is
  bit-identical to `361.0_f64 / 3.0_f64` — the method you used for `9/7`.
- **The `f64` matrix is genuinely indefinite**, exact determinant **`−1.421085e-14`**, because the
  rounding falls below `361/3`. **The header must say that plainly and must not call the `f64` matrix
  PSD.** It is the rounding image of a PSD matrix, and admitting it is the tolerance's purpose.
- **The discriminator.** Pivoting takes `(1,1)` first (`120.33 > 3`): `d₁ = 120.33333333333333`,
  **`d₂ = −4.440892098500626e-16`**, band `−5.343873e-14`. **Strict `> 0` rejects; A2.2's predicate
  accepts.** Assert **both halves**, as you did for the first fixture.
- `c₀ = −3/2`, `x₀* = 1/2`, `f* = −3/8` are **all exact in `f64`** by construction, so only `Q₁₁`
  carries rounding. Gradient at `x*` is `(0, 19/2)`: `x₀` **interior** with a zero component, `x₁` at
  its lower bound with `19/2 > 0`. Unique because `c·(19,−3) = −57/2 ≠ 0`; confirmed by an
  exact-rational grid scan.
- **`step_scale`: use the ordinary diagonal convention, and say the trap does not bite here.**
  `λ_max = trace = 370/3 ≈ 123.33` (rank 1), `2·max|Qᵢᵢ| = 722/3 ≈ 240.67`, so
  `λ_max < 2·max|Qᵢᵢ|` and `1/max|Qᵢᵢ| ≈ 0.00831` is **strictly inside** `α < 2/λ_max ≈ 0.01622`.
  **This is the opposite case to the discriminator fixture**, where the convention lands exactly on
  the boundary. Do not copy that fixture's header reasoning — state this instance's own.

**This raises the general-form count from 3 to 4.** The assertion you updated in
`xtask/src/checks/conformance.rs` moves again; **this time the collision is expected**, and A3.1 is
the authority to name alongside RFC 058 Amendment 6 and RFC 061 S5/S5.1.

## 2. C2 — document the row bound's limit; **do not change it** (Amendment 3 A3.2)

**Measured false accept in the shipped bound:**

```text
Q = [[1,0,0],[0,0,d],[0,d,0]]    eigenvalues 1, +d, -d  -> INDEFINITE for any d > 0
tolerance = 6.661e-16
d = 1e-6  -> REFUSE (row bound)
d = 1e-8  -> ACCEPT      eigenvalue -1e-8, ~1e7 outside the stated band
```

**I measured the fix before asking for it, and it is worse than yours:**

| bound | false refusals, 1000 random singular PSD | false accepts, 1000 random indefinite |
|---|---|---|
| **yours** (`tolerance · max|Qᵢᵢ|`) | **0** | **0** |
| companion diagonal `aⱼⱼ` | **215** | 0 |

**So the logic stays exactly as you wrote it.** Had I prescribed the sharper bound from reasoning
alone, I would have traded a constructed false accept for a 21.5% false-refusal rate on ordinary
rank-deficient Gram matrices — the same mistake A2.2 made.

**What to change is the doc comment on `require_positive_semidefinite`**, under property **B**. It
currently states the refusal conditions correctly but not the row bound's **limit**. Add that:

- a near-zero pivot's row bound admits indefiniteness of order `√(n·ε)·max|Qᵢᵢ|` when **several
  diagonals vanish together**;
- this is **measured and accepted**, not an oversight, and the sharper alternative was measured to
  false-refuse genuine PSD matrices;
- RFC 047 §2.2's mandatory `lo ≤ x ≤ hi` keeps the feasible set compact, so a residue of that order
  cannot produce unbounded descent.

**Do not overstate it in either direction.** It is not "the check is unsound", and it is not
"indefinite matrices are always refused".

## 3. C3 — proof 7b needs a second negative family (Amendment 3 A3.3)

**Why:** your indefinite family forces one diagonal negative, and pivoting selects the largest
diagonal **by magnitude**, so that entry is taken early and refused by the pivot predicate — **the
row-bound branch is never entered.** The branch you wrote to fix your own first defect is exercised
by one hand-written case, `[[0,1],[1,0]]`, which sits outside C2's window. That is why 500 seeds
passed with the window open, and it is a gap in the test **A2.6 mandated**, so it is mine.

**Add a second negative family:** all diagonals near zero with constructed off-diagonal residue —
the `[[1,0,0],[0,0,δ],[0,δ,0]]` shape — swept across `δ`.

**Assert the boundary C2 documents, not perfection.** A test asserting every such matrix is refused
**will fail**, because the function does not promise that. Assert refusal above the documented order
and acceptance below it, and report the crossover `δ` you measure.

## 4. Proofs

1. **C1:** the new fixture passes on both paths; report its **measured trailing pivot** and that a
   strict `> 0` test rejects it while the shipped predicate accepts — **both halves**.
2. **C1:** general-form count is **4**; state the assertion's final wording and the authorities it
   names.
3. **C2:** quote the added doc-comment text. No logic diff — confirm `matrix.rs`'s function body is
   **unchanged** apart from comments.
4. **C3:** the new family's counts, and the **crossover `δ`**.
5. `cargo xtask check` exit **0** with **21** PASS, asserted as a count. Corpus **28** fixtures.
6. Workspace test counts per crate.

## 5. What must not be swept in

- **No change to `require_positive_semidefinite`'s logic** (C2). Comments only.
- **No new `SolverError` variant, public constant, fixture key or corpus field.**
- **No rename of `MetricScalar::epsilon()`** — closed by A2.1.
- **No fourth fixture**, no front door, no kernel change, no new dependency.

## 6. Report back

1. Each correction, and the proof it satisfies.
2. The new fixture's full header text, **before** it is tracked — the A6.4-class wording is the part
   I most want to check, and this fixture's trap verdict is the **opposite** of the last one's.
3. **Anything here you believe is wrong.** You have found a real architect defect in four of the
   last five rounds, and this handoff exists because review 147 found three more of mine. **C1's
   derivation and C2's "do not change it" are where I would look first** — if the measured numbers
   do not reproduce on your machine, say so before writing them into a fixture.
