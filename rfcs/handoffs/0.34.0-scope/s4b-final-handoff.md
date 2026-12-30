# Handoff — `0.34.0` S4b, the last changes

**Status. Held: it waits for the owner's decision on RFC 081 Amendment 8.** Item 1 is that
amendment. Items 2 to 4 do not depend on it; take all in one pass.

The S4b correction is otherwise accepted as built, with your rounding of the shortfall.

## 1. A sweep that changes nothing ends the projection (RFC 081 §0.8)

In `dykstra_project`, both sides: where the sweep's change and its multiplier change are both exactly
zero, the held-row condition is taken as met. The other conditions stay. Under `ConstantIteration`,
combine with `&` and `|` at the final sweep, and read what you read today.

**Test, both sides, over `Q32`:** a held row short by more than 8 steps and `projection_tolerance`,
whose squared norm is larger than the shortfall. No capped projection; it fails without the change.

Re-record. I measured 20 `Q32` lines differing from `f821bcf`, 2 of them in `x`, no floating line,
and the corpus at 1,708. Update the size pin, the rustdoc of `projection_tolerance` and the module
docs.

## 2. The slow test

In `stopping/long_rows.rs`, 200 in place of 1,000, keeping the row of 8. Show that the new size still
fails with a row's limit taken as `projection_tolerance + tolerance · Σⱼ |aᵢⱼ|`, and report the time.

## 3. Long rows

To the CHANGELOG and both guides: "A long row with most of its variables on their bounds is also slow
to project, and the more so the longer it is."

## 4. Fixed point

To the device guide, the cluster guide and the CHANGELOG, as a limit that is not new in `0.34.0`:
"Over fixed point, a correction smaller than one step is lost. On a row with many or large
coefficients a projection can then leave the row broken by more than a fine `projection_tolerance`,
and run to its sweep cap."

## Report

A review request in `.git-exclude/review-requests/0.34.0-S4b-final/`.
