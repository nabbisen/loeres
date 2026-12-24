# RFC 080: A Converged Linear Program Is Not a Proven Optimum

**Status.** Proposed. The change it describes is already in the tree (`3bf33ac`, `0.33.0` slice S5);
rejecting this RFC reverts that commit.
**Author.** Architect, 2026-12-24.
**Supersedes.** RFC 039 §2.2, the first of its two required caveats, and the sentence of §1 it rests
on. The rest of RFC 039 stands.

## 1. Summary

RFC 039 required the documents to say that a `Converged` result for a linear program (`Q = 0`) is
optimal. It is not so. The sentence is withdrawn.

## 2. The defect

RFC 039 argued that for a convex problem `P(x − αc) = x` holds if and only if `x` is optimal, so a
reported `Converged` is sound by construction. The equivalence is true of a step that moves nothing.
`Converged` is a step that moved no coordinate by more than `tolerance`.

`Q = 0`, `c = (-1e-6, -1e-6)`, box `±1000`, start `(0, 0)`, step `1`, tolerance `1e-6`: `Converged`
after one iteration at `(1e-6, 1e-6)`. The optimum is `(1000, 1000)`. Run on both constrained
kernels.

RFC 039's measurement stands: at a tolerance of `1e-10`, no converged result of its sample was
sub-optimal. A measurement is not the guarantee the sentence gave.

**The claim is in published releases,** from `0.22.3` through `0.32.1`, in the READMEs, the book and
the Terms of Engineering Use.

## 3. Design

Every current document says that a `Converged` linear program need not be optimal, and why. Where
the measurement is quoted, its tolerance is quoted with it. A test on each constrained kernel pins
the case. The changelog states the withdrawal. No code changes.

## 4. Alternatives

- **Keep the sentence, qualified by the measured tolerance.** Still a guarantee drawn from a sample.
- **Check optimality before reporting `Converged`.** It would make the claim true. It is a new
  criterion, and belongs with `0.34.0`'s convergence design.

## 5. Exit criteria

No current document claims that `Converged` means optimal, and the two tests pass. Checked in review
220.
