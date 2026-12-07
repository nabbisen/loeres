# RFC 064 corrections handoff — M1, M2, M3

**Source.** Architect review 153 §6 (`rfcs/review-evidence-index.md` row `153`), on `fefb2d6`.
**Sequencing.** All three land **now**, before any `0.28.0` cut work begins, in one commit for M1
and M2 (M3 is an untracked edit). The reason is not urgency — nothing reaches a user until the cut —
it is separation: M1 changes user-visible behaviour, and a cut commit must carry release mechanics
only. Every cut plan in this repository keeps the two apart, and mixing them is how a behaviour
change arrives with no review of its own.

**Not in scope.** N4 (review 152 §6: `crates/loeres-cli/src` into `PUBLISHED_SRC`, and
`public_api.rs:63`'s stale `30` → `26`) stays with the architect, at RFC 064's move to `done/`.

## M1 — print the door's own detail alone when it has one

**What ships today.** `crates/loeres-cli/src/main.rs:57` and `:75` both print
`loeres: refused ({refusal_vocabulary_case(error)}): {detail}`. For an all-zero objective the
parenthetical is `refusal_vocabulary_case(UnsupportedProblemStructure)`, which reads *"both
objective forms present, or an asymmetric Q, or a problem outside this class"* — a three-way
catch-all whose first two options are false for that file.

**Change.** When the door supplies its own detail, print `loeres: refused: {detail}`. Keep the
class parenthetical **only** in the no-detail fallback, which review 152's N2 already made precise
(`loeres: refused ({class}): {error_code_to_str(error)}`).

**Three determinations, measured before this handoff was written, so none of them needs deciding:**

1. **No RFC amendment is required.** RFC 064 nowhere specifies the stderr message shape. §3.3's
   constraint is that `refusal_vocabulary_case`'s text "cannot be the input to this table" — about
   deriving the *class*, not about printing the prose — and `:218`'s "The refusal names the key" is
   satisfied by the detail, which names it. Do not amend the RFC for this.
2. **No document changes.** `grep -rnE 'loeres: refused|refused \(' docs/src/cli.md
   crates/loeres-cli/README.md docs/src/getting-started.md` returns nothing: no page shows a sample
   refusal line, so neither the book nor the README moves, and `check_door_contract` is untouched.
3. **Nothing currently asserts this line**, so it needs a test or it regresses. The only occurrences
   of the format string are the two `eprintln!`s above; `status_3_out_of_scope` uses an unknown-key
   file and asserts the exit code only.

**Intended blast radius, stated so it is not mistaken for a surprise.** The reader's refusals change
shape too: `refused (an out-of-scope file): unknown key \`wobble\` …` becomes
`refused: unknown key \`wobble\` …`. That is intended — it reads better, and the exit status carries
the class for machines.

**Acceptance.** A test pinning the **shape**, not the absence of a phrase: for a door-detail refusal
(the all-zero-`Q` file), the stderr line begins `loeres: refused: ` and contains the detail; for a
no-detail refusal (`lower = [1.0]`, `upper = [0.0]`), it still carries both the class and the error
code. Asserting "does not contain *both objective forms present*" is the brittle form — the
vocabulary may legitimately change — so assert what the line **is**.

## M2 — `EXIT_FILE_NOT_FOUND` in place of the literal

`xtask/src/checks/doc_currency.rs`, `door_exit_status_findings`'s `rows`: `(2, "usage")` →
`(EXIT_FILE_NOT_FOUND, "usage")`. The five rows beside it already use their constants. The literal
was correct before `f07baa5`, when status `2` was `clap`'s alone and no constant existed.

**This is consistency, not coverage.** The constant's value is already held:
`crates/loeres-cli/tests/exit_statuses.rs:165` asserts `Some(2)` against the real binary, so a drift
fails there today. Do not describe this as closing a gap.

## M3 — mark the handback's stale sections superseded

In `.git-exclude/review-request/RFC-064-a-door-a-stranger-can-open/REVIEW_REQUEST.md`, §2, §3 and §5
still carry their pre-`f07baa5` text; review 153 §4 lists the seven statements. A "superseded by §7"
marker on each is enough — §2 I5's "not the bare `SolveReport::status()`" is the one that matters,
since it states B1 as the design. Untracked, reaches nothing published; no commit of its own.

## Then

Re-review of M1 and M2 by the architect, brief. After that the tree is cut-ready and `0.28.0`'s cut
plan is mine to write — it owes `064` in Phase III's `RFCs.` field in
`rfcs/destination-sequence.md`, Amendment 1 named in the RFC's Status line at the `done/` move, the
four README dependency minors moving to `"0.28"` in the commit that marks the version published
(RFC 060 clause 1), and `loeres-cli` published **last**, since it depends on all five others at
`0.28.0`.
