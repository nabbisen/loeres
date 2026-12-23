# Implementation handoff — RFC 077 (`0.33.0` slice S2)

**Architect, 2026-12-23. Not in force until the owner accepts RFC 077** and it has moved to
`rfcs/accepted/`. If it is still in `rfcs/proposed/`, stop.

**Read first:** the RFC whole; RFC 041 §2; RFC 043 §3; the module documentation of
`crates/loeres/src/scalar/fixed_point.rs`.

## 1. Order — one commit each, each leaving the trunk green

1. **Record the baseline** before changing anything: the `f32` and `f64` iterates over the
   conformance corpus, as bits, and the RFC 043 harness output per `FRAC_BITS`. §8.4 and §8.5
   compare against it and it cannot be rebuilt afterwards without a checkout of this commit.
2. **The tier** (§4.1), with implementations for `f32`, `f64` and `Q32` and their tests. No caller.
3. **Core** (`problem.rs`): `gradient_into`, `curvature_bounds`, `suggested_step_scale`.
4. **Device kernels**, then **5. cluster kernels** (§4.2, §4.3). They are near-copies: change both
   to the same table.
6. **`FloatScalar` and `_fixed`** (§4.4).
7. **`from_f64`** (§4.5) and the oracle documentation (§4.6).
8. **Evidence** (§8): the rerun harness, the replaced table, `CHANGELOG.md` entry naming §6's four.

## 2. Care points

- **Order of operations is the float contract.** `wide_*` calls must reproduce today's expression
  order exactly, or §8.4 fails.
- **`Q32::MIN` has no negation.** Use the `_sub` forms; never negate and add.
- **Panic-averse:** `i128` accumulation must use an operation that cannot panic in a debug build.
- **A refusal test must reach its own site.** Data that overflows the gradient first proves nothing
  about the residual. Say, per test, which check you removed to see it fail.
- **The harness's expected values will change.** Do not edit an assertion to match without stating
  in the review request which case moved and why.

## 3. Proofs and delivery

RFC §8, each with pasted output. Local runs: `fmt`, `clippy` and tests of the changed crates, and
`xtask` if touched; the rest is CI's. Follow `docs/src/development.md` §*"The local machine is part
of the budget"*; watch each push with `cargo xtask watch-runs`.

Review request: `.git-exclude/review-requests/0.33.0-S2/REVIEW_REQUEST.md`.

**Stop and ask** if: a float result changes by one bit; a `Q32` `Converged` violates a constraint
beyond RFC §5; a site computing with `Q32` is found that §4.2 does not list; or `size-budget` moves
by more than its allowed delta.
