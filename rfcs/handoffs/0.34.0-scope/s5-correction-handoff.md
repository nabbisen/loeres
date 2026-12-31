# Implementation handoff — `0.34.0` slice S5, correction

**Architect, 2026-12-31.** RFC 081 §5 and Amendment 9.
**Status. In force.** It stays within the approved design.

S5 is otherwise accepted as built, including the choices your request listed in §5.

## 1. Do not scale the weights: compare in the wide accumulator

**This corrects my handoff's §1.** It said that anything which does not fit, `φ` and the margin
included, claims nothing. RFC 081 §5 asks no such thing, and it is what lost the `Q32` proofs.

In `proves`, both sides, **where the sums are exact** (`underflow_allowance` is zero):

- take the margin's terms, `one step · max(|loⱼ|, |hiⱼ|)` and `projection_tolerance · λᵢ`, from `φ`
  in the wide type;
- claim where that wide result is above zero: `narrow_up` gives `Above`, or a positive value.

Neither `φ` nor the margin need fit. The weights and each `aⱼ` still must. Floating point does not
change, and `infeasibility_weights()` returns what it did.

**What I measured**, in a copy:

- The exact corpus passes: no false claim, and the same detection figures.
- Eight lines of the record differ, all `Q32`: 065, 153 and 175 become `Infeasible`, and 164 keeps
  its status with other weights.
- Sets contradicting by a wide margin, `Q32<16>`, three rows in four variables within `±2`, 50 each:
  by `100`, 5 proved and 45 `Err(Overflow)` before, **50 proved** after; by `1000`, none before, 28
  proved and 22 `Err(Overflow)` after. In 20 variables: 40 then 50, and 0 then 48. Your scaling gave
  the same counts.
- Four tests fail, two per side, each encoding my rule:
  - `what_does_not_fit_a_fixed_point_type_claims_nothing`: its `φ = 8` over `Q32<28>` is a true proof
    and is now claimed. Keep a case where an `aⱼ` does not fit and nothing is claimed.
  - `a_violation_that_does_not_fit_is_refused`: the set is empty and is now proved. Give it data that
    still reaches its site, and show it fails with that check removed.

**Add:** a test on each side that a `φ` beyond the type proves; margins of `10`, `100` and `1000` in
the `Q32` detection study, so that the limit is measured. Update the size pin.

**What remains** is that the multipliers can leave the range before the first test, at sweep 64.
That is `Err(Overflow)`, as before this slice. Say that in `TERMS_OF_USE.md`, the guides, the
CHANGELOG and the rustdoc, in place of the sentences that say the proof's numbers must fit, and
re-measure the guides' example of the row `−1.125·x ≤ −39.7`.

## 2. The dispatch example misleads

`cluster-capacity-dispatch`, demand 20 against a capacity of 18, now prints:

```text
demand 20.0: infeasible: the demand cannot be met in 0 iteration(s)
  unit 1: set to 0.000 of 6.0 (0% utilised)
  ...
  delivered 0.000 of demanded 20.000
  shortfall 20.000 units: no dispatch within capacity can avoid it
```

The shortfall is **2**. The example reads `x` after `Infeasible`, where `x` is not a solution. On
`Infeasible`: print no setpoints and no delivered total; say that the demand exceeds the capacity by
`D − Σ cap`, computed from the data. Rewrite the module comment, which still says `not converged`.

`cluster-qp-constrained`: for `Infeasible`, print neither `x` nor the violation, in the typed and the
batch lines, and let the guide's sample output follow. The comment on `verdict` still describes
`Converged` as it was before S4b; I missed that. State the test of the point.

Put both examples' output in your request.

## 3. Two statements still say there is no detection

`ROADMAP.md` ("Infeasibility is not detected as a status") and `docs/src/introduction.md`.

## Report

A review request in `.git-exclude/review-requests/0.34.0-S5-correction/`.
