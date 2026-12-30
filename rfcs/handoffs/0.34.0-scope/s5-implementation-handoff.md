# Implementation handoff — `0.34.0` slice S5: `infeasible` with a proof

**Architect, 2026-12-30.** RFC 081 §5, §8, §9 and Amendment 9 (§0.9).
**Status. In force.** The owner approved RFC 081 Amendment 9 on 2026-12-30.

A constrained solve answers `infeasible` when it holds weights that prove it. The heuristic
`infeasibility_evidence` goes. Box solves cannot be infeasible and do not change.

The model is `.git-exclude/prototypes/rfc081/inf.py`. It has no underflow floor and no tolerance term;
this handoff has both.

## 0. First, from S4b: not only fixed point

The sentences added in S4b say a held row can be left short "over fixed point". `f32` and `f64` lose a
correction too, where it is small beside a large multiplier: a gradient step that lands far beyond a
row. In the crate READMEs, the two guides, the CHANGELOG and the rustdoc of `projection_tolerance`,
say: "A correction too small to change a value is lost: over fixed point one smaller than a step, over
floating point one small beside a large multiplier. A row the projection holds can then be left further
short of its limit than `projection_tolerance`." One commit of its own.

## 1. The test of a set of weights

For `λ ≥ 0`, one weight per row, `aⱼ = Σᵢ aᵢⱼ λᵢ`:

```text
φ = Σⱼ min(aⱼ loⱼ, aⱼ hiⱼ) − Σᵢ λᵢ bᵢ
claim `infeasible` only when φ > margin
```

`margin` is the sum of:

| term | floating point | fixed point |
|---|---|---|
| the tolerance (§0.9) | `projection_tolerance · Σᵢ λᵢ` | the same, exact in the wide type |
| rounding | `2 (m + n + 3)` units of `Σⱼ (Σᵢ \|aᵢⱼ\| λᵢ) · max(\|loⱼ\|, \|hiⱼ\|) + Σᵢ \|λᵢ bᵢ\|` | one step times `max(\|loⱼ\|, \|hiⱼ\|)`, summed over `j`: the narrowing of `aⱼ` |
| underflow | `(m·n + m + n)` times the smallest positive normal number, times `max(1, widest bound)` | none: the products are exact |

The underflow term needs a second method beside `rounding_allowance`, per type. Name it and say what
it returns.

**Anything that does not fit, or is not finite, claims nothing**: a weight, `aⱼ`, `φ` or `margin`. It
is not an error.

**The case the underflow term exists for.** `n = m = 1`, the row `1e-200·x ≤ -1e-100`, bounds
`±1e300`, weight `1e-150`: the system is feasible, `aⱼ` computes as `0`, and `φ = 1e-250`. It must not
be claimed.

## 2. Where the weights come from

Inside `dykstra_project`, at sweeps 64, 128, 256 and so on, and at the last sweep, two candidates:

1. the multipliers;
2. their growth since the previous test, `max(0, λᵢ − λᵢ_then)`. The first previous test is at sweep
   32, which only stores the multipliers.

A cap below 64 is tested at its last sweep, on the multipliers alone if 32 was not reached.

Test them before the stopping test of the sweep. With Amendment 9 the two cannot both pass, beyond
rounding.

## 3. What a proof ends

**Early exit.** The solve ends at once:

- status `SolveStatus::Infeasible`, termination `TerminationReason::InfeasibilityProved`;
- `x` is the last completed iterate, as after an error;
- `iterations_executed` counts completed iterations; `projection_cap_hits` as counted;
- `max_constraint_violation` is that of `x`; `objective_gap_bound` is `None`;
- `infeasibility_weights()` returns the candidate that proved it.

**`ConstantIteration`.** Nothing ends early, and the counts of operations do not depend on whether or
when a proof is found. Every sweep and iteration runs, every test is made, and the first proof found
is kept. The report is then as above, with every iteration counted and `x` the final iterate. An error
later in the solve stays an error.

## 4. The surface

- `loeres`: the two variants; a `SolveReport` constructor for the outcome; `ConstrainedReport` loses
  `infeasibility_evidence` and `with_infeasibility_evidence`.
- Both constrained workspaces: `infeasibility_weights() -> Option<&[S]>` after `Infeasible`, and
  `constraint_prices() -> Option<&[S]>` after `Converged`. `None` after any other outcome, after an
  `Err`, and before a solve. State the units of the prices and test them against a known solution.
- The workspaces grow. Report the footprints and the device `.text + .rodata`.
- `loeres-cluster` batch: `BatchSummary` gains `infeasible`; such an item is not counted in
  `not_converged`. A batch item gives the report, not the weights: say so.
- All of RFC 034's rule goes: `Snapshots`, the two functions, `infeasibility_evidence` everywhere.

## 5. The tool

```text
status = 1 (infeasible): no point within your bounds meets the constraints within `[config].projection_tolerance`
infeasibility_weights = [...]
```

No `x` line and no `max_constraint_violation` line, since there is no solution to describe. The
settings lines and `iterations_executed` stay. The exit status is `1`. Remove the line about evidence.

## 6. Tests

- **No false proof.** A corpus on both sides, over `f64`, `f32` and `Q32`, of feasible systems chosen
  to be hard: equalities written as two rows, at scales `1` and `1e8`; slivers; a set that touches the
  box at a corner; random. No `Infeasible` on any, checked against exact arithmetic.
- **The allowance is needed:** with the rounding term removed, the corpus fails; with it, it passes.
- **The underflow case** of §1, on the test of the weights itself.
- **Wide bounds.** The rounding term grows with the bounds, so detection falls as they widen. In the
  model, contradictions by `1e-1` were all proved at `±1e9`; by `1e-4`, all at `±1e3`, fewer at `±1e6`
  (`n = 20`: 3 of 10), none at `±1e9`. Report yours. §1's terms, tried as written against exact
  arithmetic on 60,000 feasible systems in the three types, claimed none; without the rounding term,
  255.
- **Detection.** Contradictions by `1e-1` and `1e-4`, and nearly opposite rows: report how many are
  proved, at which sweep, per type. RFC 081 §5 has the model's figures; explain a difference.
- **Amendment 9:** `x ≤ 0.5` with `−x ≤ −0.5 − 1e-6` at a `projection_tolerance` of `1e-4` is not
  `Infeasible` in either timing mode.
- **A verifier in the harness** computes `φ` exactly from the returned weights: it is positive by more
  than the tolerance term, for every `Infeasible` in the tests.
- Both timing modes give the same status and weights wherever early exit proves.
- The record: every line that had `evidence` changes form. No `x` changes on a solve that was not
  proved infeasible. Say how you showed that.

## 7. Documents

The CHANGELOG (breaking: the two variants, the removed field, the batch count, the tool's lines),
`TERMS_OF_USE.md`, the two guides, the crate READMEs, `cli.md`, the examples that match on status,
and the rustdoc. State the limits of §5 as measured by you: the proof is about points within the
bounds; it finds what is clearly empty and fails as the contradiction nears the tolerance; **bounds far
wider than the values, such as `±1e9` standing for no bound, hide small contradictions**, so give real
bounds; what is not proved reads `not converged`.

## Report

A review request in `.git-exclude/review-requests/0.34.0-S5/`. If anything here cannot be met as
written, ask first, in the same folder.
