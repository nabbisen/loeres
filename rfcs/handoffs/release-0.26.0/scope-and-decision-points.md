# Release 0.26.0 — scope and decision points

**Status.** Planning. No slice has landed; no RFC is written. The workspace is at `0.25.3`, a
placeholder opened by `0.25.2`'s post-release commit.

**Whose file this is: the architect's.** The schedule and the scope recommendation are mine; the
authorization, and the three decision points in §3, are the owner's.

**Inputs.** `rfcs/accepted/047-the-state-worth-aiming-at.md` §2.2, §3, §4, §5;
`rfcs/destination-sequence.md` Phases II and III; `rfcs/done/054-a-suitability-claim-a-gate-can-assert.md`
§2.4; `crates/loeres/src/problem.rs`; `crates/loeres/src/error.rs`; the 61 fixtures under
`conformance/`.

## 0. Why this is a minor, and why `0.25.3` could not carry it

`docs/src/development.md` §"Release version convention": **minor** is "functionality added in a
backward-compatible way", **patch** is "backward-compatible fixes", and "a breaking change cannot
ship as a patch" because `loeres = "0.25"` resolves to `>=0.25, <0.26` and would pick a patch up
automatically.

§1.2 below **turns input that is accepted today into a refusal**. That is observable to a caller
who passes an asymmetric `Q` and is therefore not a backward-compatible fix, whatever else it is.
It cannot ship as `0.25.3`.

The precedent for the rest is in the same section: **`0.20.0`** was "a verification-only
conformance hardening release. Runtime crate APIs are unchanged" — and it shipped as a **minor**.
Added functionality is a minor here even when it is not library API.

**What stays in `0.25.3`, as patches.** The five items carried in
`release-0.25.2/cut-plan.md` §8 are repairs to assertions weaker than they read, plus one missing
documentation sentence. They are backward-compatible fixes and belong in a patch. `0.25.3` is a
patch release and this file does not touch it. `cargo xtask watch-runs` is **new functionality**
and moves here, to §1.5 — mis-targeting it at `0.25.3` was my error.

## 1. Scope

### 1.1 The release's reason — the format cannot express the class we claim to solve

**Phase III is "the front door's contract", and its contract cannot be written on today's
format.** This is measured, not supposed.

RFC 047 §2.2 states the problem class and binds it:

> Minimize `f(x) = ½xᵀQx + cᵀx` subject to `lo ≤ x ≤ hi` and `Ax ≤ b` … **`Q` is a general
> `n × n` matrix, not a diagonal one.**
>
> This sentence is normative for every user-facing document **and every front door**.

The trait set agrees. `crates/loeres/src/problem.rs:55-65`:

```rust
pub trait QuadraticObjective<S: BaseScalar> {
    type Hessian: MatrixAccess<Scalar = S>;   // Q (n × n)
    type Linear:  VectorAccess<Scalar = S>;   // c (length n)
}
```

The corpus does not. **All 61 fixtures** under `conformance/` express the objective as
`quadratic_diag = [...]` plus `center = [...]` — a diagonal, separable quadratic. Measured by
`grep -rl quadratic_diag conformance/`. There is no fixture anywhere with a general `Q`.

**Two properties fail on that gap, and they are RFC 047's own.**

- **Property E** — "Graduating costs a translation, not a rewrite — the file a newcomer writes
  maps onto the traits an integrator implements." A `quadratic_diag` + `center` file does map onto
  `(Q, c)`, but only as the diagonal special case. The mapping is one-way: the format cannot
  express what the trait admits.
- **Property A** — "A stranger solves **their own** problem without writing Rust." A correlated
  `Q` is the ordinary case in the problems this class exists for — a covariance matrix, a
  least-squares normal equation. A stranger with one **cannot express it at all**. Not slowly, not
  approximately: there is no syntax for it.

So a front door built on today's format would state §2.2's sentence to users, as §2.2 requires,
and accept a strict subset of it. That is the owner's second principle — *APIs and UI/UX for
users not to be confused or misunderstand* — failing on the first thing a stranger would try.

**This is pre-authorized as open, not a surprise.** RFC 047 §5 item 3 declines to decide "the
user-facing format's spelling. In particular whether the diagonal `quadratic_diag` form the corpus
uses is the right user-facing shape when the trait admits a general `Q`." §3's first decision
point is that question, now that it blocks.

**Recommended slice.** The format expresses `Q` as a general symmetric matrix and `c` as a vector,
with the diagonal-and-center form kept and **defined in the specification as sugar for the general
one**, so the 61 existing fixtures stay valid and are not churned. One gate asserts that every
fixture's objective maps onto `(Q, c)` — property E held mechanically rather than resembled.

### 1.2 Symmetry is validated; a confidently wrong answer is the thing to prevent

`Q` symmetric positive semidefinite is, in §2.2's own words, "an **unverified caller
precondition**". Measured: `crates/` contains **no** symmetry check and **no** PSD check.

For a Rust API whose caller read the trait docs, an unverified precondition is a defensible
contract. For a front door, it is a trap: `½xᵀQx` depends only on the symmetric part of `Q`, so a
user who writes an asymmetric matrix gets a confident, converged, correct-looking answer **to a
different problem than the one in their file**, with nothing printed to say so.

Symmetry is `O(n²)` to check and an asymmetric `Q` is almost certainly a mistake. **Recommended:
validate it and refuse.** This is the slice that makes `0.26.0` a minor rather than a patch.

PSD is the harder half and is §3's second decision point: it is `O(n³)` to establish, and property
**F** — "nothing new reaches `loeres`, `loeres-backend-static` or `loeres-device`" — constrains
where any such check may live.

### 1.3 The refusal vocabulary, enumerated once and asserted both ways

Property **D** makes refusal a first-class answer and names three cases: "a non-converged solve,
an out-of-scope file and an unrepresentable precision each say what cannot be done and why." §2.2
implies two more that are **absent from the design rather than unimplemented** — equality rows and
free variables — and §1.2 may add a sixth.

`SolverError` already carries thirteen variants, among them `UnsupportedProblemStructure`,
`NonFiniteInput` and `NumericalDomain`, so this slice is mostly **asserting a mapping that exists**
rather than inventing categories. It is `#[non_exhaustive]`, with the stated intent that "future
solvers can add categories without a breaking change", so additions are additive by the enum's own
design.

**Constraint to measure before adding any variant, not after:** `crates/loeres/src/error.rs:56`
holds `const _: () = assert!(core::mem::size_of::<SolverError>() <= 16);`. A new variant carrying a
payload can break that const assert at compile time.

The slice: one enumerated refusal vocabulary, asserted in **both** directions against
`SolverError` — no document names a refusal the code cannot produce, and no producible refusal goes
unnamed. That is property **B** and property **G** applied to refusals.

### 1.4 The corpus is the contract, asserted rather than resembled

`rfcs/destination-sequence.md` Phase III requires the format's "relationship to the conformance
corpus **asserted by a gate rather than resembled**". Today the corpus format is parsed only by
`xtask` — `xtask/src/checks/conformance.rs`, `conformance/constrained.rs`, `conformance/reference.rs`
and `target_profiles.rs` — and `toml` is an `xtask`-only dependency (`xtask/Cargo.toml:21`).

One gate asserts that the specified grammar and the corpus grammar are the same grammar, so that a
future front door reads the corpus format instead of a second parser that drifts from it. This is
RFC 048's and RFC 053's lesson — a second hand-maintained source of truth rots — applied before
the second source exists rather than after.

### 1.5 `cargo xtask watch-runs`

Moved here from `0.25.3` because it is new functionality. Six hand-written watch loops have been
written in this repository's release procedures, and one of them reported a false `FAIL` from a
registration race. A tested tool replaces the seventh.

### 1.6 Not in this release

Named so their absence is a decision rather than an omission.

- **No `[[bin]]`, no CLI, no sixth published crate.** The door stays shut in `0.26.0`. Three
  reasons, each sufficient: RFC 047 §5 item 2 leaves **the binary-identity question** undecided and
  property **C** depends on its answer; a format that strangers write files against should survive
  one release cycle of review before it becomes a compatibility surface, because under Cargo's
  `0.x` rule every later format change is a minor that breaks their files; and a front door is a
  UX surface that deserves its own slice rather than riding along with the contract it reads.
- **No MPS/QPS reader.** §2.2: legitimate later, on top of a settled native format, and when it
  comes "the scope rejection is the deliverable and the parser is the easy half".
- **No equality constraints and no free variables.** Absent from the design, not unimplemented.
- **No new dependency in any published crate.** `crates/loeres` has an **empty** `[dependencies]`
  today. Nothing in this release changes that.
- **Nothing reaching `loeres`, `loeres-backend-static` or `loeres-device`** beyond §1.2's
  validation — property **F**, and §3's second decision point is where the line falls.
- **No channel.** Phase V, and the anti-goal stands: no channel without verifiable artifact
  identity.

## 2. A defect found while scoping this, which is not in scope

**`rfcs/destination-sequence.md` is stale about Phase II.** It records Phase II as
`**State.** deferred` with `**RFCs.** —`, and mentions RFC 054 **zero** times. But RFC 054 §2.4 is
titled "Phase II's audience question is settled, and this is not it", records that **RFC 047 §2.2
settled it** from the trait set, and states "**What is left of Phase II is this RFC: say it.**"
RFC 054 shipped in `0.25.0`.

So **Phase II is complete** and the one file designated as the single definition of the phases says
it is deferred — the exact class of defect RFC 053 created that file to prevent, in that file.

I was carrying "RFC 047's Phase II audience question" as an open owner-facing item. It was settled
in writing two releases ago, and I should have read the source before parking it a third time.

This is a documentation correction, not functionality: **it belongs in `0.25.3`**, and it should be
fixed before this release is authorized, because this file's §1 reasoning depends on Phase II being
closed.

## 3. Decision points — the owner's

### 3.1 The objective's user-facing shape

The question RFC 047 §5 item 3 left open.

- **A — general symmetric `Q` and vector `c`, with diagonal-and-center kept as defined sugar.**
  **Recommended.** Cost: the specification carries two forms and must define one in terms of the
  other, which is more to write and more to assert. Benefit: properties A and E hold for the
  ordinary case, the 61 fixtures stay valid, and §2.2 can be stated to users without being wider
  than the door.
- **B — keep the diagonal form only, and narrow §2.2 to match.** Cost: §2.2 is normative in seven
  apex documents and in RFC 047, an Accepted RFC; narrowing it means saying this project solves
  separable quadratics, which is a materially smaller claim than the trait set supports, and the
  kernels would then exceed their own stated scope. Benefit: no format work at all.
- **C — defer the format and ship `0.26.0` without §1.1.** Cost: Phase III stays blocked, and the
  release reduces to §1.2, §1.3 and §1.5. Benefit: smaller release.

### 3.2 Where the PSD precondition is enforced, if anywhere

- **A — validate in the front-door path only, not in the kernels.** **Recommended.** Property
  **F** is preserved exactly: nothing new reaches the three device crates, and the `O(n³)` cost
  falls where a file is read rather than where an embedded loop runs. Cost: a Rust caller
  constructing a problem directly still gets no check, so the precondition remains real for them
  and must stay documented as such.
- **B — validate everywhere, kernels included.** Cost: an `O(n³)` check on a device path whose
  size and timing budgets are gate-enforced, and it is new code reaching the three crates property
  F protects. I do not recommend this.
- **C — validate nowhere; state the precondition in the file's own vocabulary.** Cost: a stranger
  can receive a confident wrong answer with nothing printed to say so. Cheapest, and the one option
  that trades directly against "safe and secure".

### 3.3 Does `0.26.0` open the door, or only settle the contract?

My recommendation is **contract only**, per §1.6's first bullet. The alternative — ship a CLI in
the same release that first defines the format — is faster to a visible result and makes the format
a compatibility surface before anyone has reviewed it in use. If you want the door open in
`0.26.0`, say so and I will rescope: it is a different release, not a larger one, and it needs
§5 item 2's binary-identity question answered first.

## 4. Risks

- **Functional — Medium.** §1.1 changes the corpus format and §1.2 adds a refusal. The corpus is
  this project's evidence asset; churning 61 fixtures carelessly would damage it, which is why the
  recommendation keeps the existing form as defined sugar rather than rewriting the files.
- **Business — Low to Medium.** A caller passing an asymmetric `Q` starts getting an error. That is
  the intended effect and it is a minor, so Cargo will not deliver it to a `"0.25"` requirement
  unasked.
- **Operational — Low.** No release machinery changes. `0.25.2` settled that.
- **Security — Low, and improved.** §1.2 removes a silent-wrong-answer path. No new dependency
  enters any published crate.

## 5. Open after this release

Everything in `release-0.25.2/cut-plan.md` §8 that `0.25.3` does not take, plus:

- **Phase III's remaining half** — the front door itself: exit statuses, the installable entry
  point, and §5 item 2's binary-identity question, which gates Phase IV and every channel.
- **`destination-sequence.md` has no gate on a phase's own State.** `doc-currency` resolves phase
  *references* against the file's definitions, which is how §2's defect survived: nothing compares a
  phase's `State` against the RFCs that shipped it. A candidate assertion, and the same
  unasserted-assertion class as the four items in `0.25.3`.
