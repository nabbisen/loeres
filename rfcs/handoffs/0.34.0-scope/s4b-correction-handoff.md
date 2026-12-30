# Handoff — `0.34.0` S4b correction

**Status. In force.** The owner approved RFC 081 Amendment 7 on 2026-12-30. It withdraws Amendment 6's
change of the tool's defaults: **do not change the defaults.**

S4b is otherwise accepted as built, including the nine choices its request listed.

## 1. One price for a row (RFC 081 §0.6)

In both `solve/stopping.rs`, a row's price is non-zero only when its slack is at most
`projection_tolerance + tolerance · |aᵢⱼ|` for **every** `j` with `aᵢⱼ ≠ 0`. That price is then used
for every such variable, in the test, in the refinement and in the bound. Zero coefficients do not
count. A row with no non-zero coefficient has no price.

**Tests.** The two-variable case of §0.6, on both sides: not `converged`. The cases of Amendment 4
stay refused.

## 2. The projection meets the rows it holds (RFC 081 §0.7)

In `dykstra_project`, both sides, convergence also requires: for every row with `λᵢ > 0`, its
shortfall `bᵢ − aᵢᵀx` (accumulated wide, narrowed up) is at most `projection_tolerance`, or at most
`S::rounding_allowance(|bᵢ| + Σⱼ |aᵢⱼ xⱼ|, 8)`.

- A shortfall the scalar cannot hold is a row not met, never an error.
- A magnitude that is not finite, or does not fit, gives **no** allowance. An infinite one must not
  accept every shortfall.

- Under `ConstantIteration`, read every row whatever its multiplier and combine with `&`: reads must
  not depend on the data. The read counts in `constrained/tests/constant_iteration.rs` change.
- On the cluster, poll for cancellation as the violation pass does.

**Tests.** On both sides, at `tolerance = projection_tolerance = 1e-10`: a problem with coefficients
of `1e-6` beside ones near 1, and one with a pair of rows 10% from parallel, both `converged`; an
equality written as two rows, `converged`.

**Re-record `record.txt`.** Every box line must be unchanged to the bit. List the constrained changes
by kind. I measured 140 of 2,622 with items 1 and 2 in.

**Corpus.** The nearly flat `Q32` program is now `converged` at both steps; name both. I measured
1,708 confirmed.

## 3. The tool's words

"that test" names nothing in the output.

- **Not converged:** `` `[config].max_iterations` = N was reached before the point passed the check
  of each variable ``.
- **Not accepted, with no failed check:** `the point stopped moving after N iteration(s) without
  passing the check of each variable; `[config].tolerance` may be finer than the arithmetic
  resolves`, then `, and `[config].step_scale` may be too small` where the step is from the file.
- **The violated-constraint check:** its note becomes `(raise `[config].projection_tolerance` if it
  is finer than your values can be computed to; no setting helps if the constraints admit no point)`.

## 4. `ConstantIteration` (device, constrained)

`max_constraint_violation` for the stop is computed only when the last step is small and the test
failed. In this mode, compute it whatever either says.

## 5. Documents

- Guides and `docs/src/cli.md`:
  - a row counts as at its limit when it is within `projection_tolerance + tolerance × its smallest
    non-zero coefficient` of it;
  - `projection_tolerance` bounds how far a constraint may be broken, and how far short of its limit
    one the projection holds may stop;
  - it is absolute, in the units of the row: for values near `1e4` or more, raise it and `tolerance`;
  - rows close to parallel (within about 1%) are slow to project and mostly end without converging.
- `docs/src/cluster-user-guide.md`: "checked against once the outer step is within `tolerance`" is
  no longer so.
- `docs/src/effectiveness.md`: reword "which the solver no longer requires"; say what is no longer
  required, and by what.
- CHANGELOG: "Over `Q32`, rounding excuses only…" holds for every type. Add the new price rule; that
  constrained results can differ from `0.33.0`; and the device code size, `.text + .rodata` of the
  size reference from 10,280 to its new figure.

## Not in this handoff

- The `Q32` linear program `converged` 0.16 from its optimum stays: the constants do not change, and
  the corpus keeps naming it.
- No size budget beyond the pin.

## Report

A review request in `.git-exclude/review-requests/0.34.0-S4b-correction/`, with the corpus counts,
the `record.txt` changes by kind, and the new size pin.
