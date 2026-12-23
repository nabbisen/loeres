# Follow-up handoff — the deferral register's closure checks, re-run by a gate

**Architect, 2026-12-23.** Derived at `9e6912a`. One slice, **S1**, in `xtask` only. **Nothing under
`crates/` is in scope**, and this is not a release step.

## 1. Why this exists, and why there is no RFC

`rfcs/deferral-register.md` §1.1 records that **no gate re-runs the fourteen closure checks**:
`check_deferral_register_confirmed_this_cycle` asserts each `Confirmed` cell names the current
cycle and executes no check, so a cell ticked without the command having run is indistinguishable
from one earned by running it, and nothing could detect the difference.

**The owner authorized closing that gap**, after the architect retracted the cost originally stated
for it. The retracted claim was that a gate would have to *"execute shell, a capability no check in
this repository takes on"* — ten check modules call `Command::new`, and twelve of the fourteen rows
need no process at all.

**No RFC, deliberately, and the reasoning is recorded so it can be challenged.** This adds an
enforced assertion, which is normally RFC-shaped in this project. But the design is already fixed by
documents under change control: rule 3 of the register requires *"the command whose result decides"*,
and each row already states its command and its expected value. **There is no design question an RFC
would answer here, only the mechanization.** If you find one — anything where the right behaviour is
not already determined by a row or by rule 3 — **stop and return it to the architect** rather than
decide it in code.

## 1.1 Do this slice second

**`followup-handoff-cycle-directory-naming.md` edits this same register and must land first.** It
rewrites the `Confirmed` column when the cycle directory is renamed; this slice reads the rows'
stated values. Taken in the other order, this slice is written against cells that one then rewrites.

## 2. Scope — twelve rows, and why the other two are excluded

**In scope:** `D1`, `D2`, `D3`, `D5`, `D6`, `D8`, `D9`, `D10`, `D12`, `D14`, `D15`, `D16`. Each is a
count over file contents or a directory walk, which `doc_currency` already performs in Rust for
dozens of other claims.

**`D7` is excluded because it is already enforced.** Its closure check is `cargo xtask
published-metadata` at real exit `0`, and that is a gate row inside `cargo xtask check`. Re-running
it would assert what the suite already asserts.

**`D13` is excluded on cost, not principle.** Its value is the near-miss citation-format count, which
`review-evidence`'s own scanner produces. Re-deriving it inside `doc-currency` would duplicate that
scanner — and **duplication is the one cost this slice is accepting in small doses**, so paying it
for a whole citation scanner inverts the trade. If you see a cheap way to read the figure
`review-evidence` already computes rather than recompute it, say so in the review request; do not
build a second scanner.

## 3. Where it lives

**Extend the existing `doc-currency` gate**: add one check function to `validate_repository`, beside
`check_deferral_register_confirmed_this_cycle`. **Do not add a gate row.** The suite has 21 gates and
`docs/src/verification.md`'s gate table is asserted against the runner's own order — a 22nd gate
would make that a documentation change too, for no benefit, since this check's subject is the same
document the existing deferral check already reads.

## 4. The traps — each measured, each one a wrong figure if missed

**This is the part of the handoff worth the most.** A re-expression that is "obviously equivalent" to
the row's command returns a different number in at least three cases. All three were measured at
`9e6912a`:

- **`D12` — count characters, not bytes.** The row expects **19** non-table lines over 100. Counting
  **bytes** returns **64**, because the file is full of em dashes. The architect published a false
  figure of this exact class earlier in this cycle and had it corrected by the implementer; do not
  repeat it. `awk` on this host is locale-aware, which is why the row's command is right and a naive
  port is not.
- **`D3` — count every file, not the `.toml` files.** The row expects **68** from
  `find conformance -type f`. Filtering to `*.toml` returns **65**; the three `README.md` files are
  part of the figure the owner's packaging decision was given.
- **`D5` — count occurrences, not lines.** The row expects **4** and says so explicitly: *"Counts
  occurrences, not lines: the four names sit on three lines, so `grep -c` returns `3` and would open
  this row falsely."* A line-based count returns **3**.

**`D9`, `D10`, `D15`, `D16` and `D14` are `grep -c` over one file** — line counts, where the row's
expected value is `1`, `1`, `0`, `0` and `0`. **`D6` reads `DOOR_EXIT_TRAITS`' members** and expects
`4`; the row records that its citation was corrected once because the check counted references in an
importer rather than the definition, so read the definition. **`D1` and `D2` each expect `1`** and
the row records that the em dash in `'^## Phase V —'` is load-bearing: the unanchored prefix also
matches `## Phase VI` and returns `2`. **`D8` expects `0`** `#[test]` items under
`device-size-reference`.

## 5. The finding

On mismatch, name the row, the value its own cell states, and the value measured — in that order, so
a reader can see which moved. A finding that says only that a row is stale is not actionable.

## 6. Proofs

1. **Silent on the real tree.** `cargo xtask check` real exit **0**, and this check contributes no
   finding. State that it ran — a check that is silently skipped looks identical to one that passes.
2. **Fires on drift, per row.** Unit tests against **synthetic** input for all twelve, each showing
   the finding when the measured value differs from the stated one.
3. **Three real-gate mutations**, chosen to cover the three shapes rather than all twelve: one
   file-content count, one directory walk (`D3` — add a file under `conformance/`), and one
   generator-string count (`D9` or `D10`). Assert each mutation applied, show real exit **1** with
   the finding naming the row, restore, and confirm byte-identical by `sha256sum`.
4. **A character-count proof for `D12` specifically.** Show that the implementation returns **19**
   and that a byte-based count would return **64**, so the choice is tested rather than assumed.
5. `cargo test --workspace --all-features`, `cargo fmt --all -- --check`, and
   `cargo clippy --workspace --all-targets --all-features -- -D warnings`, each at real exit **0**.

## 7. Judgement call that is yours

**Whether to tie the gate's expected value to the row's own text.** The accepted cost of this slice
is that each expected value now exists twice — in the row's prose and in the gate — and nothing holds
them together. A cheap partial tie is to assert that the row's text *contains* the gate's expected
value as a token, which would catch the gate being updated while the row is not.

**The architect's leaning is to include it, with its weakness stated rather than hidden:** it is
nearly vacuous for `0` and `1`, which seven of the twelve rows use, so it is a real check only for
`19`, `68`, `4` and `4`. If you judge that a check which is vacuous for seven of twelve rows is worse
than none — because it reads as coverage it does not have, which is the defect class this cycle has
been spent on — **say so and leave it out.** That argument would persuade the architect.

## 8. Out of scope

- **The rows' prose.** Do not reword a row, a command, or an expected value to make the gate's job
  easier. If a row's stated command and its stated value disagree, that is a finding for the
  architect, not an edit for you.
- **`crates/`**, RFC 075 §4.1, the cut-trigger marker and its predicate.
- **Decision 0.4's artifacts** — the `0.33.0` changelog entry, the manifest version, the apex blocks,
  the lockfiles.
- **Review 204's N3**, whose condition is a slice touching `check_rfcs.rs`. This is not one.
