# Corrections handoff — RFC 072 S1, after architect review 182

**Architect handoff, 2026-12-15.** One slice, continuing on top of `102a1fc`. Governing record:
`rfcs/accepted/072-a-refusal-that-names-what-is-wrong.md`, **`## 0.3 Amendment 2`** — read it
first; it restates §1.1 from the kernel's own sites and widens S1. Review:
`.git-exclude/reviewed/182-release-0311-rfc072-s1-door-diagnosis-architect-review-2026-12-15.md`.

**Verdict being answered: No-Go.** Nothing you built is unsound, no status moved, and every line S1
newly prints is true. What blocked is §4 of the door chapter, and the reason was a defect in the
RFC you were given: §1.1's enumeration came from six files someone had written rather than from the
kernel the door calls.

**Authorization.** The owner authorized **widening S1 to all eight `invalid_input` conditions** on
2026-12-15 ("Yes. Authorized."), with the cost on the record: four more strings and one more review
round on this slice, against a §4 paragraph rewritten once instead of twice. Nothing below needs a
further word from them.

**Keep what you have.** The mechanism, the seam, the origin gate, the `SecondClause` shape, the
mutation proofs and the `contract.rs` discipline are all accepted as built. This is addition and
correction, not rework.

## 1. The four conditions S1 must also diagnose

Measured at review 182 through your own release binary. **Do not re-derive the sites by reading
`projected_first_order.rs`** — that is the unconstrained kernel, and it is the mistake §1.1 made.
The door calls `solve_constrained_projected_first_order_dyn`.

| condition | site | the file I used |
| --- | --- | --- |
| `projection_max_sweeps == 0` | `crates/loeres-cluster/src/solve/constrained.rs:109`, second half of its `\|\|` | `[config] projection_max_sweeps = 0` |
| `projection_tolerance <= 0`, finite | `:116`, second element of its loop | `[config] projection_tolerance = 0.0` and `= -1.0` |
| `step_scale * max diag(Q) >= 2` | `:695` | `[config] step_scale = 2.0` with `quadratic = [2.0, 0.0, 0.0, 2.0]` |
| a constraint row of squared norm `0` | `:728` | `constraint_matrix = [0.0, 0.0]` with `constraint_rhs = [1.0]` |

All four print `loeres: refused (an out-of-scope file): invalid_input` at exit `3` today, both
before and after `102a1fc`.

**`:695` is RFC 032 and the comment there is the specification**: *"a step at or above `2/L`, with
`L = max diag(Q) <= lambda_max`, is provably divergent. The indeterminate band `2/U <= step < 2/L`
is NOT rejected."* Written as `step * L >= 2` so there is no division and it is never true for
`L = 0`. **Your string must not say "too large" and stop** — the bound is computable by the reader
and naming it is the whole point.

**The kernel's precedence, so "first" means what the kernel stopped on**: `:109`'s pair
(`max_iterations`, then `projection_max_sweeps`), `:116`'s loop (`tolerance`, then
`projection_tolerance`), `:655`'s non-positive `step_scale`, `:695`'s divergent `step_scale`,
`:706`'s crossed bounds, `:728`'s zero row. Extend `diagnose`'s existing order; do not reorder what
is there.

## 2. Two more second clauses

`&'static str` cannot hold the numbers these two refusals need, so `SecondClause` gains two
variants beside the ones you built:

- the divergent `step_scale`, carrying **the value and the largest diagonal** — a reader who sees
  only the product cannot tell which of the two to change;
- the zero constraint row, carrying **its index**, for the same reason the bound violation carries
  one: an array is not something you can eyeball for the one row that is wrong.

Printing stays in `lib.rs`'s match, one arm each, and the general sentence still leads with the
specific clause appended — the order review 182 confirmed in §7.

## 3. §4 of the chapter — what blocked, and what it must say

The paragraph you added states two things measurement contradicts:

- *"`step_scale`, when given in `[config]`, must be greater than `0`"* — `step_scale = 2.0` is
  greater than `0` and is refused. A necessary condition is presented as the admissible range.
- *"**Three** of these keys also carry an admissible range this door enforces"* —
  `projection_max_sweeps` and `projection_tolerance`, two rows above in the same table, also
  refuse. A reader is told they carry none.

**Rewrite it so every sentence is true.** RFC 072 §6 obligation 1 now binds the content: five keys,
and `step_scale`'s range is `0 < step_scale < 2 / max diag(quadratic)`. Two rules follow from how
this went wrong, and they outlive this paragraph:

1. **No sentence may claim a set is complete unless it is.** If you are unsure whether a list is
   exhaustive, write what the door checks without the word that makes it a closed set.
2. **A necessary condition is not an admissible range.** Where the real condition is not statable
   in the reader's terms, say what the door refuses rather than what it accepts.

**One clause should point at §5** for the keys whose *non-finite* values refuse differently (status
`4`, not `3`). Do not explain that case here — it is S2's — but do not let §4 imply that positivity
is the only thing checked.

## 4. The gate

Extend `door_config_ranges_findings` to the five sentences the new paragraph carries, and keep it
printing the count it compared.

**Add one sentence to its doc comment**: it asserts **presence, not truth**. It compares the chapter
against literals `xtask` itself defines, so it detects the chapter drifting from `xtask` and cannot
detect either of them being wrong — which is exactly how both false claims passed a green gate.
Saying so in the code is what stops the next reader from reading a pass as a verdict on the claim.

**No new gate name. The count stays 21.**

## 5. Two figures and a nit

1. **`CHANGELOG.md` says *"the three new ones"***; there are four, and after this slice eight. The
   same paragraph's own first sentence says *"four conditions"*, so it disagrees with itself. Update
   the entry for the widened slice: eight conditions, and what a script reading **stderr** sees.
2. **The request named the wrong parent.** `102a1fc`'s parent is `da7bb8b`, not `8eb6bbb` — that is
   architect review 180's commit, five back. Both figures that rested on it (`973`, property F)
   re-measured correct against the real parent, but by luck: the four commits in between touched no
   crate and added no test. Measure against `HEAD^`, not against the last commit you remember.
3. **Nit.** `diagnose_falls_back_to_none_for_every_error_this_slice_does_not_recognise` lists twelve
   variants by hand, so a fourteenth `SolverError` would be added without failing it. A `match` in a
   test helper gives the list to the compiler. Cheap; take it if it stays cheap.

## 6. Proofs owed, beyond the ones you already did

Keep every proof from the first round; these are additions. Report asserted numbers, not prose.

1. **All eleven files of RFC 072 §1.1 through the rebuilt binary**, each with its real exit status
   and the line printed. Expect exit `3` on all eleven and **eight distinct sentences** — the two
   `tolerance` files share one, the two `step_scale`-sign files share one, and the two
   `projection_tolerance` files share one.
2. **The divergent-`step_scale` sentence names both numbers**, shown for a file where the reader
   could act on them.
3. **The suggested branch still never trips `:695`**, which is why no file without
   `[config].step_scale` can reach that sentence: state the argument from RFC 032's `U >= L` and
   pin it with a test over at least the four matrices your positivity test already uses.
4. **No status moved**, re-run over the eight regression files review 182 used: indefinite `Q`,
   asymmetric `Q`, negative `quadratic_diag`, singular-but-PSD (**exit `0`**), all-zero objective,
   §1.2's finite-overflow file, a non-finite `lower`, and empty arrays — `3, 3, 3, 0, 3, 4, 4, 3`.
5. **The range gate fires for each of the five sentences**, by mutation on a copy, each asserting
   the mutation applied first.
6. **The real chapter is clean**, with both counts printed — expect `11` detail strings and `5`
   ranges on a clean `cargo xtask check`.
7. **`cargo xtask check`** real exit status and 21 summary lines; **`cargo test --workspace
   --all-features`** counts; **`fmt --check`**, **`clippy --workspace --all-features --all-targets
   -- -D warnings`** and **`RUSTDOCFLAGS="-D warnings" cargo doc --workspace --all-features
   --no-deps`** real exit statuses.
8. **Property F** against `HEAD^`: `0` files under `crates/loeres/`,
   `crates/loeres-backend-static/`, `crates/loeres-backend-std/`, `crates/loeres-cluster/` and
   `crates/loeres-device/`.
9. **`CHANGELOG.md`'s long-line count is still 19** (D12), and **no version moved** from `0.31.1`.

## 7. Still not in this slice

**S2 is unchanged and still second**: `non_finite_input`, `invalid_dimension`, and now `overflow`,
which review 182 measured as a third undiagnosed token — a file with `quadratic_diag = [5e-324]`
refuses as `overflow` at exit `4` while containing nothing that overflows. Obligation 5's
instrumented-build measurement still comes before S2's strings, and it must enumerate from the
kernel's error sites, not from a list of files anyone wrote by hand. That is the lesson this
handoff exists to carry.

**No change to any crate but `loeres-cli`. No `--json`, no flag, no new `[config]` key. No tag and
no publication** (`docs/src/development.md:574`, `:238-242`).
