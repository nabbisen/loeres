# Corrections handoff — RFC 072 S2, answering architect review 184

**Architect handoff, 2026-12-16.** On top of `2576575`. Governing record:
`rfcs/accepted/072-a-refusal-that-names-what-is-wrong.md`, **`## 0.5 Amendment 4`**. Review:
`.git-exclude/reviewed/
184-release-0311-rfc072-s2-remaining-refusal-classes-architect-review-2026-12-16.md`.

**Review 184 is a No-Go at risk Medium.** Six items. Five follow from one root, and that root is
shared: §1.3 enumerated S2's classes from files, having just learned in §0.3 to enumerate from the
kernel's sites. **The RFC carries the defect; Amendment 4 says so.** What is yours is that the gap
was written into the book as a positive claim, used to delete a test, and recorded in two test
comments as *"`grep`, not reasoning"* — a measurement nobody made.

**None of this touches what the slice got right.** The six strings print correctly, the
sugar-form vocabulary work is sound, §1.2's message is finally true, obligation 5 was a real
measurement, `contract.rs`'s 29 is right by enumeration, and the battery reproduces. Review 184 §6
and §7 list what I verified. **Keep all of it.**

## 1. The fifth class — `numerical_domain` (review 184 §1-2, Amendment 4 §1.3, §2.1)

**Measured 2026-12-16 at `2576575` with a release binary built from it.** Three file shapes, every
value in each one finite, each printing `loeres: refused (an unrepresentable precision):
numerical_domain` with nothing after it, all at real exit `4`:

| file | shape |
| --- | --- |
| `lower = [-5.0]`, `upper = [5.0]`, `quadratic = [1e308]`, `linear = [0.0]`, `initial = [5.0]` | one variable, hand-writable |
| `lower`/`upper` `= ±1e308`, `quadratic = [2,0,0,2]`, `linear = [-1e308, -1e308]`, `initial = [1e308, 1e308]` | wide box, large linear term |
| `lower = [-1e308]`, `upper = [1e308]`, `quadratic_diag = [1e308]`, `center = [1.0]`, `initial = [1e200]` | **the sugar form** |

**Nine sites**, every one an in-loop finiteness guard, all in
`crates/loeres-cluster/src/solve/constrained.rs`: `:298 :361 :372 :391 :396 :722 :765 :769 :778`.
Read that file's own module comment at `:29-30` before you start — it states the mapping in one
sentence — and the door's existing arm at `crates/loeres-cli/src/solve.rs:429-434`, whose comment
already distinguishes the all-zero objective from *"the kernel's own `NumericalDomain` (exit `4`)."*

**Do not try to name which site fired.** The iteration state is gone by the time `refused` runs,
and reaching into the kernel for it is mechanism (b), which RFC 072 §0 does not authorize.
Amendment 4's §2.1 row is therefore deliberately **second-clause-free**:

> every value in this file is finite, and so is everything this door derives from it, but a value
> computed during the solve is not: this problem's numbers are too large for this door's arithmetic
> to carry through an iteration — scale the problem down, or narrow `lower` and `upper`

Final wording is yours, as always (§2.1's own preamble). What is not yours is the shape: no second
clause, and **it must not say the problem is unsupported** — it is a scaling limit of this door's
arithmetic, and a reader who scales down gets an answer.

**Where it goes:** a fifth `diagnose_*` arm, dispatching on `SolverError::NumericalDomain`. Note
that `solve.rs:429-434`'s all-zero-objective special case intercepts `NumericalDomain` from
`suggested_step_scale` **before** `diagnose` and must keep doing so — that path is
`UnsupportedProblemStructure` at exit `3`, not this. **A test must pin both**, or a later reader
will collapse them.

## 2. Restore the retired integration test (review 184 §3)

`a_no_detail_refusal_still_names_the_class_and_error_code` was removed because no file could reach
the fallback. One can, and the first file in §1's table is it. Restore the test and point it at the
fifth class's detail once that lands. The fallback's own coverage can then move to the unit level
**honestly**, because the claim behind the move will have been measured.

## 3. Correct the two test comments, and say how you measured (review 184 §1)

- `crates/loeres-cli/tests/exit_statuses.rs` — the replacement comment claims *"no site in
  `constrained.rs` or `solve.rs` returns any of them"* while naming `NumericalDomain` in the list.
- `crates/loeres-cli/src/solve/tests.rs:587-594` — the same claim, holding nine variants in the
  fallback list.

Move `NumericalDomain` out of both once it is diagnosed, and **state the command whose output you
are reporting**, not the conclusion. The one that would have caught this is a grep for what the
file *returns* rather than for the variants you expected to be absent:

```
grep -oE 'return Err\(SolverError::[A-Za-z]+\)' crates/loeres-cluster/src/solve/constrained.rs \
  | sort | uniq -c | sort -rn
```

It prints `NumericalDomain` first, with a count of 9.

**Then re-derive the remaining list the same way**, for both `constrained.rs` and this door's own
`solve.rs`, and put the counts in the review request. If any other variant has a site in the door's
call path, say so even if you believe no file reaches it — a claim that a site exists but is
unreachable is a different claim, and it needs its own file to prove it.

## 4. The book's §6 bullet (review 184 §1-2)

`docs/src/cli.md:252-259` currently says four codes are the only ones a file can reach **and** that
seeing one bare is this project's own bug. After the fifth class lands, the count becomes five and
both halves of that bullet become true as written. **Say the number, do not say "every"** — a
number is checkable by a reader against §5's table, and this slice is the second in a row where
*"every"* and *"only"* were the words that turned out false.

## 5. Scientific notation for extreme second clauses (review 184 §4, Amendment 4 §2.1)

`quadratic = [1e-310]` with no `step_scale` prints a line past 400 characters, almost all of it
zeros. Render any `f64` second clause whose magnitude the file controls with `{:e}` — the curvature
bound, `step_scale`, and anything added later. Indices and bounds the user typed stay as they are:
a reader should recognise `` `lower[0]` = 1 `` as the number they wrote.

**Check every existing clause, not only the one I found.** `DivergentStepScale` prints `2` cleanly
today because its values are small; `step_scale = 1e-300` against a large `quadratic` prints the
same wall from a different constant. **Prove the change with a file whose clause is extreme and one
whose clause is ordinary**, so the test can tell `{:e}` from `{}`.

## 6. The two doubled second clauses (review 184 §5, nit)

`` …one row's sum of absolute values overflows, so no step size can be derived from it: `quadratic`
row 0's sum of absolute values overflows `` repeats its own sentence to deliver one integer. So does
the constraint-row clause. S1's model is `` `lower[0]` = 1 > `upper[0]` = -1 ``: the clause carries
what the sentence cannot. `` `quadratic` row 0 `` and `` `constraint_matrix` row 0 `` are enough.

## 7. Proofs owed

1. **The fifth class, through the rebuilt binary**: all three files of §1, with real exit statuses
   and the printed lines in full.
2. **Both `NumericalDomain` paths pinned**: the all-zero objective still refuses
   `UnsupportedProblemStructure` at exit `3` with `ALL_ZERO_OBJECTIVE_DETAIL`, and the three new
   files refuse at exit `4` with the new detail.
3. **The restored integration test**, named and passing.
4. **The re-derived variant enumeration**, with the commands and their counts (§3).
5. **The rendering change proved both ways** (§5): one extreme clause, one ordinary one.
6. **Each new or changed string's mutation proof**, asserting the mutation applied first.
7. **The chapter is clean and the counts printed** — expect **18** detail strings and **5** ranges.
8. **No status moved**: the eleven `§1.1` files and the eight regression files, as a table. Expect
   `3` eleven times and `3, 3, 3, 0, 3, 4, 4, 3`.
9. **The battery**: `cargo xtask check` real exit and 21 summary lines; `cargo test --workspace
   --all-features` counts; `fmt --check`, `clippy --workspace --all-features --all-targets -- -D
   warnings`, `RUSTDOCFLAGS="-D warnings" cargo doc --workspace --all-features --no-deps` real exit
   statuses; `check-public-api` real exit.
10. **Property F** against `HEAD^`, read with `git log --oneline -1 HEAD^` and **named**; D12 still
    `19`; version still `0.31.1`.

## 8. Not in this slice

Unchanged from the S2 handoff's §9: `loeres-cli`, the chapter, `doc-currency` and `CHANGELOG.md`
only; no crate under property F; no `--json`, no second door, no flag, no new `[config]` key; no
register row; **no tag, no publication, and no push until this round is accepted**. The cut is the
architect's and the owner's (`docs/src/development.md:574`, `:238-242`).
