# Implementation handoff — RFC 072 S2, the three remaining refusal classes

**Architect handoff, 2026-12-15.** One slice, on top of `0f6c913`. Governing record:
`rfcs/accepted/072-a-refusal-that-names-what-is-wrong.md`, **`## 0.4 Amendment 3`** — read it
before §2.1, because it adds three rows and replaces a positional reference S2's own entry used to
make. Reviews: 182 and 183 in `.git-exclude/reviewed/`.

**S1 is accepted and closed.** Architect review 183's three items were verified at `0f6c913`
directly, as that review said they would be rather than asking for a fourth round:

| item | how it was verified | result |
| --- | --- | --- |
| N2, the sugar form's key | `quadratic_diag = [2,2]` with `step_scale = 2.0` | the line now reads *"largest diagonal entry of `quadratic` (or `quadratic_diag`)"* |
| N3, the non-finite parenthetical | `max_iterations = nan`, `projection_max_sweeps = nan`, `tolerance = nan`, `step_scale = nan` | `3`, `3`, `4`, `4` — and the chapter now says which two are integers and that their refusal is the reader's type error |
| N4, the zero-row loop | a two-row file whose second row is all zero | `` `constraint_matrix` row 1 is all zero `` |
| the slice still holds | the eleven `§1.1` files; the eight regression files | `3` on all eleven; `3, 3, 3, 0, 3, 4, 4, 3` |
| the gate's counts | `cargo xtask check` | `11` detail strings, `5` ranges, 21 summary lines, real exit `0` |
| the suite and the lints | run | **987 passed / 0 failed**; `fmt`, `clippy -D warnings`, `RUSTDOCFLAGS="-D warnings" cargo doc` all real exit `0` |
| property **F**, the real parent, D12 | `git diff --name-only 033330c..HEAD`; `git log --oneline -1 HEAD^` | `0` files under the five crates; parent **`033330c`**; `19` |

**One item is carried into this slice rather than reopened** — see trap 1. It is N4's own repair,
which closed an indexing risk and opened a narrower one.

**Authorization.** S2 was authorized 2026-12-15 with S1 (RFC 072 §7.1). **Nothing below needs a
further word from the owner.** The `overflow` class is carried here rather than deferred because it
is the same defect as §1.2's — a derived value's problem reported as the user's — and §0.4 records
that.

**Scope.** `crates/loeres-cli` only, the door chapter, `xtask`'s `doc-currency` gate, and
`CHANGELOG.md`'s `0.31.1` entry. **Property F: nothing under `crates/loeres/`,
`crates/loeres-backend-*/`, `crates/loeres-cluster/` or `crates/loeres-device/`.** If a string you
want needs a fact the door cannot read, that is mechanism (b) and RFC 072 §0 does not authorize it.

## 1. Pre-measured facts

Measured 2026-12-15 at `0f6c913` through a release binary built from it, every run without a pipe.

| fact | value |
| --- | --- |
| the seam | `refused(error, problem, config, step_scale)` → `diagnose`, `crates/loeres-cli/src/solve.rs`; unchanged by this slice |
| what S1 covers | `SolverError::InvalidInput`, all eight conditions |
| what S2 covers | `NonFiniteInput` (exit `4`), `InvalidDimension` (exit `3`), `Overflow` (exit `4`) |
| `overflow`'s three origins | `quadratic`'s row sum of absolute values (`quadratic = [1e308, 1e308, 1e308, 1e308]`, symmetric and PSD, so it reaches `curvature_bounds`); the suggested step's reciprocal (`quadratic = [1e-310]` with **no** `[config].step_scale` — supplying one **solves**, which is what isolates this origin); a `constraint_matrix` row's squared norm (`constraint_matrix = [1e308, 1e308, 1.0, 0.0]`) |
| the curvature bound | `curvature_bounds`, `crates/loeres/src/problem.rs:263-280` — `upper` is the max row sum of absolute values, `lower` the max diagonal; non-finite element → `NonFiniteInput` (`:269-271`), non-finite row sum → `Overflow` (`:273-275`) |
| the suggested step | `suggested_step_scale`, `:310-315` — `S::one().checked_div(upper)`, which is why a tiny curvature gives `Overflow` and never an infinite step |
| the kernel's finite scans | `crates/loeres-cluster/src/solve/constrained.rs` — `step_scale` finiteness at `:651`, the two tolerances at `:113`, then `scan_vector`/`scan_matrix` over `linear_term`, `hessian`, `lower_bounds`, `upper_bounds`, `constraint_matrix`, `constraint_rhs`, `x` |
| §1.2's file | `quadratic_diag = [1e200]`, `center = [1e200]` — every value finite; the **derived** `c = -(quadratic_diag ⊙ center)` is not, and the chapter states that derivation at `docs/src/cli.md:40` |
| `invalid_dimension` | empty arrays, and `n = 0` with `m > 0`: both refuse at exit `3` before `diagnose` can act on anything |
| the gate | `door_precondition_refusal_findings`, `xtask/src/checks/doc_currency.rs` — a table of 11 strings today, printing the count it compared |
| the version | **`0.31.1`, already on `main`**; this slice does not bump it |
| the gate count | **21**, and it stays 21 |

## 2. Obligation 5 comes first, and it is a measurement, not a reading

RFC 072 §6 obligation 5 is owed **before any string is written**: which `refused` site each of these
three classes arrives at, measured through an instrumented build rather than read off the call
graph. Two rounds of this slice have now been bought by enumerating from documents instead of from
the code, so this is not ceremony.

**What the measurement must produce**, reported as a table:

1. for each class, the `refused` call site it arrives at (`:187`, `:191`, `:247`, `:253`, `:257` or
   the kernel arm), with the file that reached it;
2. **the order in which the kernel's scans fire**, because "first" must name the array the kernel
   stopped on, exactly as S1's four conditions name the condition the kernel stopped on. Note that
   this order is **not the same on both paths**: with no `[config].step_scale`,
   `suggested_step_scale` runs `curvature_bounds` over `quadratic` *before* the kernel's own scans
   see `linear`; with `step_scale` supplied it does not. A string that names the wrong array is the
   defect this RFC exists to remove.

**Report the measurement before you write the strings**, in the review request, as its own section.

## 3. The six rows, and the one design decision inside them

§2.1 now carries six rows for this slice (§0.4): *a non-finite value in the file*, *§1.2's finite
file*, *zero variables*, and the three *derived … that overflows* rows.

**The decision: a non-finite value needs to name its key and its index, and a `&'static str` cannot
hold either.** Do not write one constant per key — that is seven strings for one condition, and
`contract.rs`'s count becomes a liability rather than a contract. Carry a second clause instead:

```
NonFiniteEntry { key: &'static str, index: usize }
```

`key` is `&'static str` because the key names are the door's own vocabulary (`lower`, `upper`,
`quadratic`, `quadratic_diag`, `center`, `initial`, `constraint_matrix`, `constraint_rhs`,
`[config].tolerance`, `[config].projection_tolerance`, `[config].step_scale`), not runtime text.
**Use the file's vocabulary, not the kernel's**: a reader who wrote `quadratic_diag` must not be
told about `linear`, and §1.2's row exists precisely because the honest answer there is to name the
derivation rather than an array.

The `[config]` keys have no index. Either a second variant or an `Option<usize>` — your call, with
one line in the review request saying which and why.

## 4. §1.2's message is the reason this slice exists

`loeres: refused (an unrepresentable precision): non_finite_input` on a file whose every value is
finite is the strongest single item in RFC 072, and it is the reason the owner authorized S2 at all.
Its replacement must say, in the chapter's own vocabulary, that **the file is finite and the term
the door derives from it is not**, and name the derivation the chapter already states at
`docs/src/cli.md:40`. A reader must be able to see that the tool read their file.

The same shape governs the three `overflow` rows: each opens with *"every value in this file is
finite, but …"* for the same reason.

## 5. The chapter, and obligation 4

RFC 072 §6 obligation 4 falls due **in this slice**: `docs/src/cli.md`'s §6, *"What this door does
not do"*, is re-read now that the remainder is finally known. It must **either name a refusal that
still prints a bare code or state that none does — measured, not assumed.** After S2 the
`invalid_input`, `non_finite_input`, `invalid_dimension` and `overflow` tokens should all be
unreachable from a door file; if that is so, say it, and say what a reader should do if they ever
see one.

**That claim is checkable and you should check it**, not assert it: enumerate the kernel's error
sites reachable through this door and show each is diagnosed, the way §1.1 now does for
`InvalidInput`.

## 6. The gate

Extend `door_precondition_refusal_findings`'s table to the new strings and keep it printing the
count compared — it should read **17** after this slice if six rows become six constants, and the
request should state the number rather than leave me to count it.

**Add nothing for the exit statuses.** `door_exit_status_findings` already asserts §5's rows from
the door's own constants, and no status moves in this slice.

## 7. Traps

1. **Carried from review 183 N4.** The zero-row loop now reads
   `problem.constraint_matrix.chunks_exact(problem.n)`, whose comment says the form is *"structural
   here instead of argued a second time."* **`chunks_exact(0)` panics by contract**, so the risk
   moved rather than closed: it is now guarded by `problem.n != 0`, which is the same unstated
   invariant in different clothes. No panic is reachable today — every `n = 0` file refuses as
   `InvalidDimension` before `diagnose` acts, and I checked three of them — but this slice touches
   the same function, so close it here: an early `if problem.n == 0 { return (None, None); }`, and
   a comment that says what it guards rather than claiming the guard is unnecessary.
2. **Two of the three classes exit `4`, one exits `3`.** No status may move. A test asserts the
   status for every file in RFC 072 §1.1, §1.3 and §2.3, so the suite can tell a repair from a
   reordering.
3. **The fallback must still survive.** After this slice almost nothing file-reachable should land
   on the no-detail line, which makes the fallback harder to exercise, not less important — prove it
   with an error `diagnose` does not recognise, not by reasoning that one exists. If that becomes
   impossible from a file, say so and pin it at the unit level.
4. **`check-public-api` scans the published crates for forbidden tokens.** A new `SecondClause`
   variant carrying a `&'static str` crosses its path; read `xtask/src/checks/public_api.rs` first.
5. **`contract.rs:5-6` states a count.** It read *"fourteen"*, then *"nineteen"*; it will change
   again. Enumerate the `pub use` lists rather than adding to the previous number.
6. **`CHANGELOG.md`'s long-line count is pinned at 19** by `rfcs/deferral-register.md` D12. Keep
   every new line at or under 100 characters.

## 8. Proofs owed

Report asserted numbers, not prose. A clean result is not earned until the detector is proved to
fire.

1. **Obligation 5's measurement**, as §2 describes, in its own section and before the strings.
2. **Every file in RFC 072 §1.3 through the rebuilt binary**, with its real exit status and the line
   printed — including all three `overflow` origins and the file that **solves** (`quadratic =
   [1e-310]` with `step_scale` supplied), because that one is what proves origin (ii) is the
   suggested path and not the curvature itself.
3. **§1.2's file prints a message that names the derivation**, shown in full.
4. **No status moved**: the eleven `§1.1` files and the eight regression files, as a table —
   expect `3` eleven times and `3, 3, 3, 0, 3, 4, 4, 3`.
5. **Each new string's mutation proof**, on a copy of the chapter, asserting the mutation applied
   before asserting exactly one finding naming the constant.
6. **The real chapter is clean**, with the two counts printed.
7. **Obligation 4's claim is measured**, not asserted: the enumeration behind whatever §6 now says.
8. **`cargo xtask check`** real exit status and 21 summary lines; **`cargo test --workspace
   --all-features`** counts; **`fmt --check`**, **`clippy --workspace --all-features --all-targets
   -- -D warnings`**, **`RUSTDOCFLAGS="-D warnings" cargo doc --workspace --all-features
   --no-deps`** real exit statuses.
9. **Property F** against `HEAD^`, read with `git log --oneline -1 HEAD^` — `0` files under the
   five crates. **Name the parent you measured against**; it has been wrong in two of the last
   three requests, and both times the figures were right by luck.
10. **D12 is still 19**, and **no version moved** from `0.31.1`.

## 9. Not in this slice

**No change to any crate but `loeres-cli`.** Mechanism (b) — finer errors or finer predicates in
`loeres` — is not decided by RFC 072 §0 and is not deferred by it either.

**No `--json`, no second door, no flag, no new `[config]` key.**

**No register row.** Whether this slice owes one is the architect's judgement at review.

**No tag and no publication.** Creating a tag is the architect's and the owner's, never the
implementer's (`docs/src/development.md:574`); publishing is authorized separately and is not run by
the development team (`:238-242`). **The cut comes after this slice, not before it** — the release
carries S1 and S2 together, which is what the owner authorized.
