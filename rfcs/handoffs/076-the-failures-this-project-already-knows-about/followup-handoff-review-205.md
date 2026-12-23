# Follow-up handoff — RFC 076, review 205's two notes

**Architect, 2026-12-23.** **Base:** the commit carrying review 205 and Amendment 2.
**Review:** `.git-exclude/reviewed/205-rfc076-adversarial-pin-s1-s2-architect-review-2026-12-23.md`
(row 205, ticked). **Design:** `rfcs/accepted/076-the-failures-this-project-already-knows-about.md`,
now with **Amendment 2**.

**S1-S2 were reviewed Go and are not reopened.** Two small slices follow from the review's notes.
**The gate count stays 21** and no verdict changes.

## 1. R1 — give the adversarial block a header of its own (review 205 N1)

`cargo xtask check` prints `[conformance] suite: smoke`, then smoke's 28 fixtures, then smoke's full
category summary, and then **31 adversarial fixtures with no heading at all**.

**Nothing printed today is untrue** — the review checked the order and the smoke block closes before
the adversarial one begins, so this is an **unlabeled** block, not a mislabeled one. The fix is
therefore presentational and small: announce the adversarial block the way the smoke block is
announced, before its fixtures rather than only in the gate line afterwards.

**Do not change the gate line.** `PASS (5 pinned expected failures)` is what Amendment 1 requires and
review 205 verified it verbatim.

## 2. R2 — the suite's own command names which failures are pinned (Amendment 2)

**`cargo xtask conformance --suite adversarial` must keep exiting non-zero and printing `FAIL`.** Its
verdict is **not** softened: the corpus README forbids softening a failure in terms, and Amendment 2
keeps the pin's verdict effect scoped to `cargo xtask check`.

**What it gains is identification.** Its output names which failing pairs are pinned expected failures
and which are not, so the architect — whom the corpus README instructs to run this suite — gets the
same two facts the gate line carries, without the verdict changing.

**The inconsistency this repairs was the architect's**, between §4's *"the suite asserts"* and
Amendment 1's *"`cargo xtask check` runs"*. The implementation reasonably followed the narrower
reading; it was not a defect in your work.

## 3. S3 — proofs

1. **R1:** paste the literal `cargo xtask check` output showing both headers and the gate line
   unchanged. Confirm the fixture count under each header: **28** and **31**.
2. **R2 both directions:** `--suite adversarial` still real exit **non-zero** with `FAIL`, and its
   output names the five pinned pairs as pinned; then, with one pinned pair removed from the constant
   in a saved-and-restored copy, that pair is named as **not** pinned. Restore, `diff`-confirm.
3. **Scope:** `--suite extended` and `--suite smoke` outputs unchanged — paste both verdict lines.
4. **Gate count:** `cargo xtask check` still prints **21** gate lines.
5. **Battery:** `check` real exit 0, `cargo test --workspace --all-features`, `fmt`, `clippy
   --all-targets --all-features -D warnings`, `D12` and `D13` re-measured.

**`D12` is non-table lines over 100 characters, currently 19, longest 129.** My previous handoff told
you the 197 figure came from counting bytes. **That diagnosis was wrong and your cross-check was
right**: this shell's `awk` is locale-aware, and the 197 came from using a 98 threshold and not
excluding table rows. Measured: `>98` with tables **197**, `>100` with tables 62, `>100` without
tables **19**. Use the last.

## 4. What must not change

- **No verdict changes.** `check` passes with the pin; the adversarial suite fails without it.
- **No kernel change, no corpus edit, no tolerance change.** RFC 076 §8.2 stands.
- **No new gate** (21), **no record touched**, **no released `CHANGELOG.md` entry**. The unreleased
  `0.33.0` entry is the one to extend, and only if R1/R2 change what a reader of the gate sees —
  **your judgement**: a presentational header may not warrant a bullet, and a bullet that overstates
  a cosmetic change is worse than none.
- **No tag, no publication, no version bump.** `T3` is unaffected: this touches nothing under
  `crates/`.

## 5. If a step disagrees with this handoff

**Say so and stop.** Two of the architect's claims were wrong this cycle and both were caught by you
measuring rather than complying: the `D12` byte-count diagnosis above, and a scope inconsistency
between §4 and Amendment 1 that you implemented correctly and I had to amend.
