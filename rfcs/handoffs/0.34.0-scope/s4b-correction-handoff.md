# Handoff — `0.34.0` S4b correction

**Status. Held: it waits for the owner's decision on RFC 081 Amendment 6.** Items 1 and 2 are that
amendment. Items 3 to 5 do not depend on it, but take them in one pass once it is decided.

S4b is otherwise accepted as built, including the nine choices its request listed.

## 1. One price for a row (RFC 081 §0.6)

In both `solve/stopping.rs`, a row's price is non-zero only when its slack is at most
`projection_tolerance + tolerance · |aᵢⱼ|` for **every** `j` with `aᵢⱼ ≠ 0`. That price is then used
for every such variable, in the test, in the refinement and in the bound. Zero coefficients do not
count. A row with no non-zero coefficient has no price.

Re-record `record.txt`, with the same check as before that every iterate is unchanged to the bit.

**Tests.** The two-variable case of §0.6, on both sides: not `converged`. The cases of Amendment 4
stay refused. The corpus passes; report the new counts.

## 2. The tool's defaults (RFC 081 §0.6)

`tolerance = 1e-8`, `projection_tolerance = 1e-11`. Also the example problem, the CLI README,
`docs/src/cli.md` (the files, the defaults table and both refusal messages) and whatever pins them.

## 3. The tool's words

"that test" names nothing in the output.

- **Not converged:** `` `[config].max_iterations` = N was reached before the point passed the check
  of each variable ``.
- **Not accepted, with no failed check:** `the point stopped moving after N iteration(s) without
  passing the check of each variable; `[config].tolerance` may be finer than the arithmetic
  resolves`, then `, and `[config].step_scale` may be too small` where the step is from the file.
- With constraints, add to both: `; a smaller `[config].projection_tolerance` often helps`.

The failed-check texts do not change.

## 4. `ConstantIteration` (device, constrained)

`max_constraint_violation` for the stop is computed only when the last step is small and the test
failed. In this mode, compute it whatever either says.

## 5. Documents

- Guides and `docs/src/cli.md` where they explain `converged`: a row counts as at its limit when it
  is within `projection_tolerance + tolerance × its smallest non-zero coefficient` of it. Set
  `projection_tolerance` well below `tolerance` (the tool's defaults differ by a thousand), but not
  below what the arithmetic resolves on your rows' values.
- `docs/src/cluster-user-guide.md`: "checked against once the outer step is within `tolerance`" is
  no longer so.
- `docs/src/effectiveness.md`: reword "which the solver no longer requires"; say what is no longer
  required, and by what.
- CHANGELOG: "Over `Q32`, rounding excuses only…" holds for every type. Add the new rule, the new
  defaults, and the device code size: `.text + .rodata` of the size reference from 10,280 to 29,076
  bytes (9,090 to 18,440 at `opt-level = "s"`).

## Not in this handoff

- The `Q32` linear program `converged` 0.16 from its optimum stays: the constants do not change, and
  the corpus keeps naming it.
- No size budget beyond the pin.

## Report

A review request in `.git-exclude/review-requests/0.34.0-S4b-correction/`, with the corpus counts,
the `record.txt` changes by kind, and the new size pin.
