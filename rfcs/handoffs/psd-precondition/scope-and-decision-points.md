# The PSD precondition — scope and decision points

**Author tier.** `architect`. **Date:** 2026-12-05. **Status.** Awaiting owner decisions at §4.

**Why now.** `rfcs/handoffs/release-0.26.0/cut-plan.md` §9 item 1: the first open item by weight.
After `0.26.0`, **symmetry is checked on request and PSD is not checked at all.** Cut plan §3
records that this arrived by elimination rather than by choice — §3.2's recommended Option A was
"validate in the front-door path only", and §3.3's answer removed the front door it would live in.

**This file decides nothing.** It measures, states the options with their costs, and puts four
decisions to the owner. Nothing here is authorized.

## 0. Facts measured 2026-12-05 — do not re-derive these

1. **The class is PSD, not PD, and "unverified" is inside the normative sentence.** RFC 047 §2.2,
   which the RFC calls "normative for every user-facing document and every front door", reads:
   *"…with all data finite and `Q` symmetric positive semidefinite as an **unverified caller
   precondition**."* So (a) a PD check would be **stricter than the claim**, and (b) checking PSD
   makes that clause stale — RFC 047 is in `accepted/` and would need **Amendment 2**.
2. **The corpus is stricter than the class.** `constrained.rs:470` requires
   `quadratic_diag must be finite and > 0` — strictly positive, hence PD. The class admits singular
   PSD; no fixture exercises it.
3. **`require_symmetric` is O(n²), allocation-free, read-only, and exact.**
   `crates/loeres/src/access/matrix.rs:112`, taking `&M` and returning
   `Result<(), SolverError>`. Its doc comment records *why* exactness is legitimate there: the
   mechanical errors it catches "produce an exact mismatch, not a near one".
4. **PSD has none of those four properties.** It needs a factorization: `O(n³)` work and `O(n²)`
   **mutable** scratch, on a read-only `&M`, with a **tolerance** — a floating-point matrix can be
   PSD in exact arithmetic and fail a factorization, or the reverse, near singularity. **This is
   why PSD is not a second `require_symmetric`, and it is the whole difficulty.**
5. **`ValidationScope` has room and a stated extension rule.** Bits used: `FINITE 0b0001`,
   `PROBLEM_CONFIG 0b0010`, `PRELOOP 0b0100`, `SYMMETRY 0b1000` (`validation.rs:25-37`).
   `0b0001_0000` is free. `ALL`'s own comment says it is "composed from the current bits, not a
   forever-complete claim. Later RFCs that add a dimension redefine `ALL` for their release."
6. **`SolverError` can take this without a new variant, and has the workspace precedent.** 12
   variants; `const _: () = assert!(size_of::<SolverError>() <= 16)` at `error.rs:56`;
   `UnsupportedProblemStructure` is what `require_symmetric` returns; **`WorkspaceTooSmall` already
   exists** (`error.rs:44`).
7. **`MatrixAccessMut` exists** (`access/matrix.rs:39-43`) with `set`, so a writable scratch matrix
   is expressible in the existing trait set.
8. **The device size budget is not the constraint.** `device-size-reference` measures
   `.text+.rodata = 10728 bytes (pinned 10736, bound 10%)`, so the limit is 11809 and headroom is
   **1081 bytes**. But RFC 058 A4.3 measured S2's symmetry check at a **zero-byte** contribution,
   because the device path never calls it. An opt-in PSD check the device path never calls costs the
   same nothing. **Do not cost this option against the budget; cost it against property F.**
9. **Property F is already engaged, and the owner has already declined its literal reading.**
   F reads *"The device path's guarantees survive the front door — nothing new reaches `loeres`,
   `loeres-backend-static` or `loeres-device`."* RFC 058 A4.4 took the position that F constrains
   what the front door pushes into edge crates, noted that a literal reading "is the owner's to
   impose if he wants it", and shipped S2 into `loeres` on that basis. **PSD inherits that
   precedent; it does not need to re-argue it.**
10. **All 62 corpus fixtures pass weak diagonal dominance** with non-negative diagonal — the cheap
    sufficient test of §2 Option A. So the corpus **cannot detect that option's defect.**

## 1. What the gap actually is

A caller hands the solver a symmetric `Q` with a negative eigenvalue. The problem has **no
minimum** — the objective is unbounded below along that eigenvector, subject only to the box. The
projected first-order kernels do not detect this: they iterate, hit a box face or the iteration cap,
and return. Cut plan §3 states the consequence: *"a stranger can hand the solver a non-PSD `Q` and
receive a confident answer to a problem that has no minimum."*

Symmetry was the easier half and is done. This is the half that trades directly against "safe and
secure", in the owner's phrase, and it is the reason §9 ranks it first.

## 2. The options, with costs

### Option A — a cheap sufficient test only

Weak diagonal dominance with non-negative diagonal: `Qᵢᵢ ≥ Σ_{j≠i} |Qᵢⱼ|` for every `i`. This
**implies** PSD (Gershgorin). `O(n²)`, allocation-free, read-only, no tolerance, and an exact
structural parallel to `require_symmetric` — a one-line API a user already understands.

**Cost, and it is disqualifying on its own: it refuses ordinary problems.** The test is sufficient,
not necessary. Measured on a 3×3 equicorrelation matrix (`1` on the diagonal, `r` off it), whose
eigenvalues are `1+(n−1)r` and `1−r`:

| `r` | eigenvalues | PSD | diagonally dominant |
|---|---|---|---|
| 0.4 | 1.8, 0.6, 0.6 | yes | yes |
| 0.5 | 2.0, 0.5, 0.5 | yes | yes |
| **0.6** | **2.2, 0.4, 0.4** | **yes** | **no — false refusal** |
| **0.9** | **2.8, 0.1, 0.1** | **yes** | **no — false refusal** |

A correlation matrix with `r = 0.6` across three variables is unremarkable, and a covariance matrix
is the case RFC 058 S1 was built to admit in the first place. **Option A would refuse the problems
RFC 058 exists to accept.**

**And fact 10 makes it worse.** All 62 fixtures pass the dominance test, so every gate would be
green and the corpus would never show the defect. A check that passes the entire corpus and refuses
real users is the worst shape available: it would read as verified.

### Option B — Cholesky with a caller-provided workspace

Attempt an `LDLᵗ` or Cholesky factorization; refuse when a pivot falls below the tolerance.
Necessary **and** sufficient, to that tolerance.

**Costs, each real:**
- **A workspace parameter.** `O(n²)` mutable scratch, which a `no_std` crate with no allocator
  cannot conjure. The signature stops being a parallel of `require_symmetric` and becomes something
  like `require_positive_semidefinite(&M, &mut W) -> Result<(), SolverError>`. Fact 6 gives the
  error (`WorkspaceTooSmall`) and fact 7 the trait, so this is idiomatic here — but it is a second
  API shape for what a user thinks of as one idea, which is the confusion cost the owner's
  philosophy weighs heaviest.
- **A tolerance decision nobody has made.** §4 decision 2.
- **`O(n³)`**, against symmetry's `O(n²)`. Irrelevant on the cluster, and it never runs in a loop.

### Option C — cheap test first, exact on request

Run Option A; if it passes, accept (it is sufficient). If it fails, fall through to Option B.

**Cost: it does not remove either other option's cost, and it adds one.** Option B's workspace and
tolerance are still needed for the fallback, and the user now faces two concepts and a
"conservative or exact?" question. This is cheaper in *runtime* than B and more expensive in
*comprehension*, which is the wrong direction for this project. **Worth naming only to rule out:
an optimisation disguised as a design.**

### Option D — status quo: document the precondition, check nothing

What `0.26.0` ships. Zero cost, zero benefit. The gap §3 named stays open.

## 3. My recommendation

**Option B**, scoped as PSD rather than PD (fact 1), with the tolerance decided in the RFC rather
than left to the implementer.

**Why not A, despite its elegance:** the measured false refusals land on exactly the problem class
RFC 058 S1 was written to admit, and fact 10 means the corpus would never reveal it. **I would have
recommended A before measuring it** — the structural parallel with `require_symmetric` is very
attractive, and that is the argument it would have been easy to make and wrong to make.

**Why the workspace cost is acceptable:** the project already has the idiom and the error for it,
and the alternative is refusing valid problems forever.

## 4. Decisions, each the owner's

> **AUTHORIZED 2026-12-05.** The owner authorized this file's four decisions as recommended,
> together with `rfcs/handoffs/release-0.27.0/scope-and-decision-points.md` §4. Resolved:
> **(1) option B** — a factorization with caller-supplied workspace; **(2) scaled tolerance**,
> with `ε` named **normatively** rather than caller-supplied; **(3) amend RFC 047 §2.2
> at implementation**, in the same commit as the check, so no falsehood window opens in either
> direction; **(4) `0.27.0`**, riding with that file's S2 and S3.
>
> This file is now the authorized basis for an RFC, not a proposal. §5's measurements are owed
> **before** the RFC is drafted, and the RFC — not this file — is where the design is frozen.


**1. Which option.** A / B / C / D, with §2's costs. My recommendation is **B**.

**2. The tolerance predicate, if B.** A floating-point factorization needs a threshold, and the
choice is user-visible because it decides which borderline matrices are refused.
- **Strict:** refuse unless every pivot `> 0`. Rejects singular-but-PSD `Q`, which §2.2's class
  **admits** — so this contradicts the normative sentence.
- **Scaled tolerance:** accept pivots `≥ -ε·max|Qᵢᵢ|` for a stated `ε`. Matches the class, and
  requires naming `ε` normatively.
- **Caller-supplied `ε`.** Most honest, one more parameter, and invites a caller to pass a value
  that makes a bad problem pass.

**3. Whether RFC 047 §2.2 is amended now or on implementation.** Fact 1: checking PSD makes
"unverified caller precondition" stale. 047 is in `accepted/`, so in-place Amendment 2 is available.

*Corrected 2026-12-05: this decision was mis-costed when first written.* It claimed deferring
leaves "a normative sentence that is false for one release". **It does not.** §2.2's "unverified
caller precondition" is **true for as long as nothing verifies it**, so an amendment landing in the
same commit as the check leaves no falsehood window. The real costs are the other way round:
amending **now** makes §2.2 describe a check that does not exist, which is the false-claim direction
this project actually forbids; amending **at implementation** costs only that the two edits must not
be separated. **So this decision is thinner than I presented it, and the answer is
amend-at-implementation** unless the owner wants §2.2 to carry the intent early.

**4. The release.** A new public symbol plus a `ValidationScope` bit is a **minor**, so `0.27.0`
rather than the `0.26.1` placeholder the `0.26.0` cut opens. Whether it rides alone or with other
`§9` items is a scheduling question I will propose on once (1) is answered.

## 5. What I have not measured, and will before an RFC is drafted

- **The size cost on the device reference *if* `loeres-device` were ever to call it.** Fact 8 makes
  it zero while nothing calls it; a later front door changes that, and 1081 bytes is the budget.
- **Whether `LDLᵗ` or Cholesky is the better fit** for the existing trait set and for avoiding
  `sqrt` in a `no_std` scalar family.
- **The borderline fixtures a PSD check needs**, including the first singular-PSD instance, since
  fact 2 says the corpus has none.

## 6. Measured 2026-12-05, after authorization and before any RFC

§5's measurements are done. **They do not change the authorized direction — option B stands — but
they settle two details that §4 left open, and one of them would have shipped a false normative
sentence had the RFC been drafted from §4 alone.**

### 6.1 `LDLᵗ` is forced, not preferred — Cholesky would silently exclude the device family

The scalar hierarchy in `crates/loeres/src/scalar.rs`:

```text
BaseScalar : Copy + Clone + PartialEq + Sized   zero one add sub mul neg is_zero   (:65)
OrderedScalar : BaseScalar + PartialOrd                                            (:92)
FiniteScalar : BaseScalar                                                          (:118)
DivisibleScalar : BaseScalar                    division                           (:134)
MetricScalar : OrderedScalar                    abs, epsilon, lte_tolerance        (:151)
AdvancedNumericalScalar : DivisibleScalar + MetricScalar   checked_sqrt/ln/exp      (:175)
```

**`BaseScalar` has neither division nor ordering** — it is `PartialEq`, not `PartialOrd`. So a PSD
check cannot be written at the access-trait level at all: `MatrixAccess::Scalar` is bound
`BaseScalar` (`access/matrix.rs:22`), under which a pivot cannot be divided by **or compared to
zero**.

`Q32<FRAC_BITS>` implements `BaseScalar` (`:266`), `PartialOrd` (`:302`), `OrderedScalar` (`:309`),
`FiniteScalar` (`:321`), `DivisibleScalar` (`:338`) and `MetricScalar` (`:352`) — and **explicitly
not `AdvancedNumericalScalar`**, whose own header says `checked_sqrt`/`ln`/`exp` "need real
numerical algorithms for a fixed-point representation (a lookup table, CORDIC, or similar) — that
is 'a general fixed-point arithmetic library', explicitly out of scope for this baseline (RFC 041
§4)".

**Therefore:** Cholesky needs `checked_sqrt`, so it would bound the check at
`AdvancedNumericalScalar` and **the fixed-point scalar family — the embedded case — would have no
PSD check at all**. `LDLᵗ` needs only divide, multiply, subtract, `abs` and a comparison, so it
bounds at **`DivisibleScalar + MetricScalar`**, which is exactly `AdvancedNumericalScalar`'s own
supertrait set and which `Q32` satisfies. The algorithm is decided by the scalar family, not by
taste.

A side benefit, measured: `Q32::checked_div` returns `Overflow` rather than silently saturating
(`fixed_point.rs` header, RFC 041 §0.3), so a near-zero pivot on fixed-point **refuses** instead of
producing a garbage factor.

### 6.2 `ε` must not be a named constant — `MetricScalar::epsilon()` already exists

**Decision 2 as authorized says "`ε` named normatively". Taken literally as a single constant, that
is not implementable.** `Q32`'s resolution is `SCALE = 1 << FRAC_BITS` (`fixed_point.rs:144`), so for
a coarse `FRAC_BITS` a normative `1e-8` **is exactly zero** in the fixed-point type — the predicate
would silently degrade to the strict form that §4 decision 2 rejects for contradicting §2.2's class.

`MetricScalar::epsilon()` (`scalar.rs:151+`) is already defined as "the scalar type's default
numerical tolerance unit for Loeres algorithms (not necessarily primitive machine epsilon)".
**So the normative statement is "`ε` is `MetricScalar::epsilon()` for the scalar in use", not a
literal.** This honours decision 2's intent exactly — scaled, stated, not caller-supplied — adds
**no new public constant**, and introduces no new concept for a reader to learn.

**One dependency to disclose:** that method's doc comment says *"Provisional name (RFC 001 §3.6)"*.
Making it carry a normative predicate leans on a provisional name. The RFC must either
de-provisionalise it or state plainly that the predicate follows the name if it changes. **I will
not quietly build a frozen design on a name the tree calls provisional.**

### 6.3 The corpus still has no singular-PSD fixture, and cannot express one

`conformance/.../constrained.rs:470` requires `"quadratic_diag must be finite and > 0"`, so **no
existing fixture can represent a singular-but-PSD `Q`** — the exact class §2.2 admits and the scaled
tolerance exists to accept. The RFC owes a fixture whose `Q` is PSD with a zero eigenvalue, which
means the general-`Q` form RFC 058 shipped is a prerequisite that is now in place. This is design
work for the RFC, not a blocker.
