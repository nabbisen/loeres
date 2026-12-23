# Implementation handoff — RFC 075 §4.3.1, the cut-trigger predicate

**Architect, 2026-12-23.** Derived at `2b0fe6f`. One slice, **S1**, in `xtask` only. **Nothing under
`crates/` is in scope**, and nothing here is a release step.

## 1. What this repairs, and how it was found

RFC 075 §4.3 ships a check that asserts the newest scope document states a cut trigger. **It does not
read the trigger.** `is_cut_trigger_span` accepts any bold span containing the literal word
`trigger`, less a negation, a clock word or a calendar date — so it tests a span's *topic*, not
whether a trigger is declared.

**Measured on `rfcs/handoffs/post-0.32.2-scope/scope-and-decision-points.md` as it stood at
`2b0fe6f`:** of **137** bold spans, **three** satisfied the predicate —

1. `What changed about this project's trigger discipline.` — a section label
2. `T3 is the first trigger this project cannot forget` — a claim *about* the trigger
3. `T1 — the corrected trigger. The crate version moves only when 'crates/' moves.` — the **retired**
   trigger

— and T3's own sentence satisfied it **not at all**, because that sentence never used the word.

**The architect's proof, which S1 must be able to reproduce in spirit.** The three spans above were
reworded to drop the word `trigger`, each substitution asserted to match exactly once, with T3's
sentence left untouched. `cargo xtask doc-currency` returned real exit **1** and named the file as
stating no cut trigger. Restored from a `cp` backup, verified byte-identical by `sha256sum`, gate
back to real exit **0**.

## 2. S1 — the predicate

**Design is RFC 075 §4.3.1 and is already accepted; do not redesign it.** Required behaviour:

- **Exactly one** bold span in the newest scope document must begin with the literal `Cut trigger`.
- That span must still pass the negation, clock-word and calendar-date filters the check already
  applies. Those filters are correct and stay.
- Prose *about* triggers must no longer satisfy the check in any form.

**The marker is already in the tree.** The architect applied it when writing the amendment, so S1
lands the check alone and the tree never passes through a state where the check exists and the marker
does not. The span, verbatim and currently the only one of its shape:

```
**Cut trigger — `0.33.0` is cut when the first tracked change lands under `crates/`, and not
before. T3 as set in §0.3 stands under each option below.**
```

**T3's defining sentence in §0.3 keeps its present wording.** It is the record of where the trigger
was set; the marker in §0.4 is the live declaration. Do not add a second marker to §0.3 — `exactly
one` would then refuse the tree.

**The finding text must change.** The shipped message says the document *"does not state a cut
trigger as a condition"*, which is wrong for the two-marker case. Report the count, and name which
case failed: none declared, or more than one declared.

## 3. Proofs required, each with the mutation asserted to have applied

A gate's clean result is only worth what its firing proves, so **a passing run is not evidence until
the matching failing run exists**. For each, record the **real** exit status, not a pipeline's.

1. **Positive, and earned.** The tree as delivered passes. Then remove the marker span alone, assert
   the removal applied, and show the check **fails**; restore and verify byte-identical by
   `sha256sum`.
2. **The vacuity is closed.** With the marker removed, the three spans in §1 above are still present
   and must **not** satisfy the check. This is the defect itself and is the one proof that cannot be
   skipped.
3. **`exactly one` discriminates.** Add a second span beginning `Cut trigger` and show the check
   fails with a finding that says *more than one*, not *none*.
4. **The retained filters still fire through the marker.** A marked span carrying a clock word, and
   one carrying a `YYYY-MM-DD` date, must each be refused — the filters must apply to the marked span
   and not merely to spans found some other way.
5. **Negation through the marker.** A marked span reading `Cut trigger — no trigger is stated` must
   be refused.
6. **Unit tests** pinning cases 2–5 against synthetic input, in the module's existing test style, so
   none of this depends on the live document's wording.
7. `cargo xtask check` real exit **0**, `cargo test --workspace --all-features` real exit **0**,
   `cargo fmt --all -- --check` and `cargo clippy --workspace --all-targets --all-features -- -D
   warnings` real exit **0**.

## 4. Judgement calls that are yours, with the architect's leaning

- **Token boundary.** Whether `Cut triggers — …` or `Cut triggering …` should count. The architect
  leans to requiring a boundary after `trigger`, so a plural or a participle does not qualify — but
  this is a guess about a span nobody has written, and if you find the boundary check costs more than
  it buys, say so and leave the prefix literal.
- **Where the count is reported.** Whether the finding names the offending spans or only their
  number. Naming them is more useful to a reader and risks a long line in the output.
- **Trimming.** Leading whitespace inside a bold span is possible in markdown. The architect assumed
  a trim; pin whichever you choose in a test.

## 5. Out of scope — do not touch these in this slice

- **RFC 075 §4.1 and `require_crates_changed_since_previous_tag`.** The release refusal is correct
  and is the reason `0.33.0` is refused today. Leave it.
- **Decision 0.4** in the scope document beside this file. It is the owner's and is not yours to
  pre-empt in code: do not add, remove or reword the `0.33.0` changelog entry, the manifest version,
  the apex blocks or any lockfile.
- **The three previously-accepted spans.** They are evidence and the proofs in §3 depend on them.
  They stay exactly as they are.
