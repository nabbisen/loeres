# Follow-up handoff — RFC 076, review 206's single note

**Architect, 2026-12-23.** **Review:** `.git-exclude/reviewed/206-rfc076-followup-r1-r2-architect-review-2026-12-23.md`
(row 206). **Design:** `rfcs/accepted/076-the-failures-this-project-already-knows-about.md`
(Amendments 1 and 2).

**R1 and R2 were reviewed Go and are not reopened.** One slice, from review 206's N1.

## 1. R3 — `--suite smoke` must select the smoke suite

**Measured today:** `cargo xtask conformance --suite smoke` runs **59 fixtures in 15 seconds** — 28
smoke and 31 adversarial — because `parse_suite` maps both `[]` and `--suite smoke` to
`Suite::Smoke`, and the adversarial pin runs on that path. **There is no way to run the smoke suite
alone**, while the usage line still advertises `--suite smoke|extended|adversarial`.

**Separate the gate's composition from the suite selector.**

- **`cargo xtask check` keeps today's behaviour exactly**: the smoke suite, then the adversarial pin,
  under the two headers R1 added, ending in `PASS (5 pinned expected failures)`. **Do not change what
  the gate runs or what its line says** — Amendment 1 requires that line and two reviews verified it.
- **`--suite smoke` runs the smoke suite and nothing else**: 28 fixtures, no adversarial header, and
  **no pinned-failure count in its verdict line**, because it did not run the suite the count
  describes.
- **The bare `cargo xtask conformance`** — your judgement, stated in the report either way. Making it
  equal to `--suite smoke` is the reading that matches the usage line; making it equal to the gate is
  the reading that matches today. **Say which you chose and why**; both are defensible and I am not
  pre-deciding it.

**This arrived in S1-S2, which I reviewed Go without noticing.** It is not a regression in your R1-R2
work, and R1's header is what made it visible. No blame attaches to this slice; it is a correction of
something I approved.

## 2. S3 — proofs

1. **`--suite smoke`:** paste the verdict line and the fixture count — **28**, no adversarial header,
   no pinned count in the line.
2. **`cargo xtask check` unchanged:** paste both headers, both fixture counts (**28** and **31**) and
   the gate line verbatim, and show they are identical to what review 206 verified.
3. **Whichever you chose for the bare command:** paste its output and state the choice.
4. **The pin still fires:** re-run one mutation of `ADVERSARIAL_PINNED_FAILURES` through
   `cargo xtask check` — real exit non-zero, finding names the pair — restore, `diff`-confirm. **A
   refactor that moves where the pin runs can silently stop running it**, and that is this slice's
   one real risk.
5. **`--suite adversarial` and `--suite extended` unchanged:** paste both verdict lines.
6. **Battery:** `check` real exit 0 with **21** gate lines, `cargo test --workspace --all-features`,
   `fmt`, `clippy --all-targets --all-features -D warnings`, `D12` (**non-table lines over 100
   characters**, currently 19) and `D13` (2).

## 3. What must not change

- **No verdict changes**, no kernel change, no corpus edit, no tolerance change.
- **No new gate** (21), **no record touched**, **no released `CHANGELOG.md` entry**.
- **The gate line stays `PASS (5 pinned expected failures)`.**
- **No tag, no publication, no version bump.** `T3` is unaffected — nothing under `crates/`.
- **`CHANGELOG.md`: your judgement again.** This one is closer to a bullet than R1's header was,
  because it changes what a documented command does; but it is also a repair of something no release
  ever carried, so an entry describing it as a fix would be describing a defect users never met.

## 4. If a step disagrees with this handoff

**Say so and stop.** Three of my claims were wrong across this RFC and all three were caught by you
measuring: a byte-count diagnosis for `D12`, a scope inconsistency between §4 and Amendment 1, and
now a flag I approved without checking what it selected.
