# Release 0.26.0 — scope and decision points

~~**Status.** Planning. No slice has landed; no RFC is written.~~ **Status, 2026-12-04:**
**every slice in §1 has landed and been accepted** — §1.1-§1.4 by RFC 058 (review 143),
§1.5-§1.6 by RFC 059 (reviews 141-142) — and **§3's three decision points are settled**
(see [`cut-plan.md`](cut-plan.md) §3, which records that §3.2's answer arrived by
elimination rather than by preference). The cut is authorized by the owner and planned in
[`cut-plan.md`](cut-plan.md). The workspace is still at `0.25.3`, a **patch** placeholder
opened by `0.25.2`'s post-release commit, so the cut carries a version bump — cut plan §4.

**Whose file this is: the architect's.** The schedule and the scope recommendation are mine; the
authorization, and the three decision points in §3, are the owner's.

**Inputs.** `rfcs/accepted/047-the-state-worth-aiming-at.md` §2.2, §3, §4, §5;
`rfcs/destination-sequence.md` Phases II and III; `rfcs/done/054-a-suitability-claim-a-gate-can-assert.md`
§2.4; `crates/loeres/src/problem.rs`; `crates/loeres/src/error.rs`; the 61 fixtures under
`conformance/`.

## 0. Why this is a minor, and why there is no separate `0.25.3`

**One slice forces the minor, and it is not the one I first named.** §1.2 turns input that is
accepted today into a refusal. That is observable to a caller who passes an asymmetric `Q`, so it
is not a backward-compatible bug fix, and `docs/src/development.md` §"Release version convention"
forbids shipping it as a patch: `loeres = "0.25"` resolves to `>=0.25, <0.26` and would pick a
patch up automatically. **§1.2 alone is sufficient**, and nothing else here needs to be.

**`cargo xtask watch-runs` does not force it, and I said it did.** Semver 2.0.0 **clause 7**, the
MINOR clause, requires a minor for "new, backward compatible functionality … introduced to the
**public API**", and says only that a minor **MAY** be incremented "if substantial new
functionality or improvements are introduced within the **private code**". `xtask/Cargo.toml:10`
is `publish = false` — private code. So new `xtask` functionality is a **MAY**, not a **MUST**,
and could legitimately have shipped in a patch. My earlier claim that new functionality cannot be
a patch was too strong, and the owner was right to question the split it produced.

**There is no separate `0.25.3`, and the reason is scheduling rather than semver.** Clause 7 ends:
*"It MAY include patch level changes."* A minor may carry fixes. So the five repairs carried in
`release-0.25.2/cut-plan.md` §8 ride in this release — §1.6. Three reasons:

- **Nothing in the batch reaches a user.** Two `xtask` assertions, one hardcoded sentence in
  `xtask`, one documentation sentence, one RFC-index field. No published crate's behaviour changes.
  These repair **the repository, not the product**, and a developer reads them from `main` the
  moment they land. Releasing them separately delivers nothing to anyone.
- **A release is not free, and part of it is irreversible.** A `0.25.3` would cost a signed tag, a
  gate run, a page, a reconciliation commit, and **five immutable crates.io versions that can only
  be yanked, never replaced**.
- **It would be the third consecutive release whose honest summary is "nothing changed for you".**
  `0.25.1` was machinery plus one optional dependency; `0.25.2` was machinery alone. Fifteen
  registry entries across the `0.25.x` line saying nothing teaches a user to stop reading version
  numbers — the owner's second principle failing by a quieter route than usual.

**The cost of folding them in, stated rather than hidden.** This release is blocked on §3's three
decisions, so until those are taken the repairs sit unreleased. Two have mild standing value —
`tool_gate` lets a future machine run a different `cargo deny` than CI, and the missing
publish-from-the-tag sentence cost real deliberation on 2026-12-03 — but neither appears in a
published artifact, so the wait costs a developer nothing they cannot get from `main`. If §3 stalls
and any of them starts to matter, a patch can still be cut then; folding in now is reversible,
publishing is not.

**I had already argued the other way and did not notice the premise expire.**
`release-0.25.2/cut-plan.md` §8 deferred `REQUIRED_FILES` because "this cut already carries one
release-machinery change whose live behaviour is unproven, and a second unrelated gate change in
the same tag makes a failure harder to attribute". RFC 057 is proven live as of §9 of that file, so
the reason is spent. I carried the conclusion past its premise.

**One mechanical consequence for the cut plan.** `0.25.2`'s post-release commit opened the tree at
`0.25.3`: `CHANGELOG.md:14` reads `## [0.25.3] — unreleased` and `Cargo.toml` carries six
`0.25.3` strings. Cutting `0.26.0` therefore **renames that heading** and bumps six version
strings plus eight lockfiles, where a patch cut would only have dated the heading. The placeholder
assumed the cheaper release. Not a defect — a step the cut plan must carry.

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

Here because this is the next release, not because a patch could not hold it (§0). Six
hand-written watch loops have been
written in this repository's release procedures, and one of them reported a false `FAIL` from a
registration race. A tested tool replaces the seventh.

### 1.6 The five repairs carried from `0.25.2`, folded in

From `release-0.25.2/cut-plan.md` §8, unchanged in content and now released here rather than in a
patch of their own (§0):

1. **`REQUIRED_FILES` is held by nothing and omits `.github/workflows/no-std.yml`** (reviews 139
   F3, 140 §2). Its own test builds its fixture from the constant under test, so deleting an entry
   fails nothing.
2. **`tool_gate` accepts any runnable `cargo deny`** (`xtask/src/checks/supply_chain.rs:161-170`),
   while its own failure message claims CI installs "the same version by verified hash". The
   machine was aligned to `0.20.2` on 2026-12-03; the assertion was not.
3. **`package.rs:597`'s hardcoded publication count**, rendered onto every release page, which
   makes a separately-authorized optional action compulsory: any release recorded `not published to
   crates.io` falsifies the page it just produced. Still true today only because `0.25.1` and
   `0.25.2` were both published.
4. **`docs/src/development.md` does not say which revision to publish from.** §238-282 gives order
   and pre-checks; it cost real deliberation on 2026-12-03 when publication had been deferred
   twelve commits past the tag. One sentence: publish from the tag, in a detached worktree.
5. **`rfcs/destination-sequence.md`'s Phase II record**, corrected on `e046c2b` — see §2.

The first three are the same class: an assertion whose message claims more than its predicate
holds. The fourth is a procedure gap. **All five are repairs, none changes a published crate's
behaviour**, and they are listed here so the release's own entry does not present them as
features.

### 1.7 Not in this release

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

## 2. A defect found while scoping this, already corrected

**`rfcs/destination-sequence.md` is stale about Phase II.** It recorded Phase II as
`**State.** deferred` with `**RFCs.** —`, and mentioned RFC 054 **zero** times. But RFC 054 §2.4 is
titled "Phase II's audience question is settled, and this is not it", records that **RFC 047 §2.2
settled it** from the trait set, and states "**What is left of Phase II is this RFC: say it.**"
RFC 054 shipped in `0.25.0`.

So **Phase II is complete** and the one file designated as the single definition of the phases says
it is deferred — the exact class of defect RFC 053 created that file to prevent, in that file.

I was carrying "RFC 047's Phase II audience question" as an open owner-facing item. It was settled
in writing two releases ago, and I should have read the source before parking it a third time.

**Corrected on `e046c2b`**, before this file was committed, because §1's reasoning depends on
Phase II being closed: the record now reads `shipped` / `RFCs. 054` with a note on how it closed.
It releases with this release (§1.6 item 5).

The repair worth more than the record is the missing assertion. `doc-currency` resolves phase
*references* against this file's definitions, which is how the stale field survived — **nothing
compares a phase's own `State` against the RFCs that shipped it**. That is the same
unasserted-assertion class as §1.6's first three items, and it is in §5 as a candidate rather than
in scope here.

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

Everything in `release-0.25.2/cut-plan.md` §8 that §1.6 does not take — the reproducibility
question, branches and pull requests with a required check, the deictic self-reference class,
`T4`-`T7`'s definitional home, `Carries RFCs` unverified, the `0.25.0` scope file's §1.1
linear-objective step, the silent `pre-push` hook, and the moving `channel = "stable"` pin —
plus:

- **Phase III's remaining half** — the front door itself: exit statuses, the installable entry
  point, and §5 item 2's binary-identity question, which gates Phase IV and every channel.
- **`destination-sequence.md` has no gate on a phase's own State.** `doc-currency` resolves phase
  *references* against the file's definitions, which is how §2's defect survived: nothing compares a
  phase's `State` against the RFCs that shipped it. A candidate assertion, and the same
  unasserted-assertion class as the four items in `0.25.3`.
