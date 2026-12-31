# Implementation handoff — `0.34.0` slice S5, a proof under `ConstantIteration`

**Architect, 2026-12-31.** RFC 081 §5.
**Status. In force.** It stays within the approved design.

Your S5 correction is otherwise accepted as built. This was there before it, and I passed over it at
S5: your request then mentioned "one Q32 case `Err(Overflow)` afterwards".

## The fault

The device guide says the status is the same under `ConstantIteration`, and the CHANGELOG says
"the status and weights are those of the early exit". Over `Q32<16>` they are not: the sweeps that
follow a proof can leave the range, and the solve returns `Err(Overflow)`.

Three contradicting rows in four variables within `±1`, 100 sets a margin, the default cap. Early
exit proves them (99 at margin `100`); of those, `ConstantIteration` instead overflowed in:

| Margin | `0.1` | `0.5` | `1` | `3` | `10` | `100` |
|---|---|---|---|---|---|---|
| Sets | 3 | 19 | 67 | 100 | 100 | 99 |

So in that mode `Infeasible` is hardly answered at all for a clearly empty set. One of your tests
asserts it ("An error later in a solve that runs on stays an error").

## The requirement

Under `ConstantIteration`, once a proof is held, nothing later turns the solve into an error:

- status, `infeasibility_weights()` and `x` are those of the early exit;
- every sweep and iteration still runs, **with the same matrix reads** as now, and the report's
  iteration count and cap hits do not change;
- this covers every later source of an error, not the multipliers alone.

## What I tried

In a copy: after a proof, each sweep does its reads and writes neither `x`, the multipliers nor the
box's correction, and `x` is restored to the last completed iterate after each projection. The two
modes then answered the same status in all 600 sets above. I compared statuses only, not `x` or the
weights. It is one way; choose your own.

Three device tests failed in the copy. One asserts the old behaviour
(`an_empty_set_is_proved_before_its_multiplier_leaves_the_range`, its last block). Two are my
shortcuts, and your code should pass them unchanged: I skipped the reads of the later tests of the
weights, and did not count the later projections as capped.

## Tests and documents

- Both modes agree, in status, weights and `x`, over generated sets over `Q32<16>` at the margins
  above, and over the row of the fixed-point test that now asserts the error.
- Say in the guide and CHANGELOG that `x` is the same in both modes. Check every sentence about
  `ConstantIteration` and `infeasible` against the code.

## Report

A review request in `.git-exclude/review-requests/0.34.0-S5-modes/`.
