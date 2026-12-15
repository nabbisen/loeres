# Implementation handoff — a refusal that names what is wrong

**Architect handoff, 2026-12-15.** Two slices, in order, and **no version bump**. Governing record:
`rfcs/accepted/072-a-refusal-that-names-what-is-wrong.md`, **design frozen 2026-12-15**. **Read its
`## 0.2 Amendment 1` before §2 and §2.3** — it corrects a line number you would otherwise trust and
adds a measurement S2 depends on.

**Authorization chain, so you do not have to reconstruct it.** The scope was authorized 2026-12-15
("Yes.") at `rfcs/handoffs/post-0.31.0-scope/scope-and-decision-points.md` §8 decision 1, naming
mechanism **(c)**. The design was frozen 2026-12-15 ("Yes."), answering RFC 072 §7.1 in favour of
**both slices**, so the authorized surface is seven conditions rather than four. §8.1 of the scope
document is the decision record. Nothing in this handoff needs a further word from the owner.

**Scope.** `crates/loeres-cli` (`solve.rs`, `contract.rs`, and the printer in `lib.rs` only if §4
makes it necessary), the door chapter `docs/src/cli.md`, `xtask`'s `doc-currency` gate, and
`CHANGELOG.md`'s `0.31.1` entry. **RFC 047 property F:** nothing reaches `loeres`,
`loeres-backend-static`, `loeres-backend-std` or `loeres-device` — and unlike RFC 071's slice, not
even a comment. If you find yourself editing `loeres` or `loeres-cluster`, stop: RFC 072 §5 risk 4
says that is mechanism (b), which this RFC does not authorize.

## 0. Why this slice exists

Six different mistakes in a problem file print one byte-identical line, and the token in it appears
in no document a user can read. One of the three tokens is worse than uninformative: a file whose
every value is finite is refused as `non_finite_input`, because the overflow is in the linear term
the door derives. RFC 072 §1 holds the measurements, taken through the `0.31.0` binary installed
from crates.io. **Do not re-derive that table** — and do not delete the files you build from it
until §9's proofs are done.

**Say it precisely in anything you write.** The kernel's decision to refuse is correct in every one
of these cases and does not change. What changes is that the door, which is the only party with the
user's file in front of it, says which thing in the file caused it.

## 1. Pre-measured facts, so you re-derive none of them

Measured 2026-12-15 at `43b4192`. **Do not trust this table at execution time** — it is here so you
start from facts, not so you skip verification.

| fact | value |
| --- | --- |
| the refusal helper | `crates/loeres-cli/src/solve.rs:289` — `fn refused(error: SolverError) -> Outcome`, returning `detail: None`, `index: None` |
| its call sites | `:187`, `:191`, `:247`, `:253`, `:257`, `:285` — **six** |
| where §1.1's four conditions arrive | the kernel solve's arm, **`:285`** |
| where §1.3's two classes arrive | **not measured** — RFC 072 §6 obligation 5, and S2 does not start before it is |
| the printer's no-detail arm | `crates/loeres-cli/src/lib.rs:100-104` — `refusal_vocabulary_case` then `error_code_to_str` |
| detail strings that exist today | **three**: `ALL_ZERO_OBJECTIVE_DETAIL` (`solve.rs:25`), `ASYMMETRIC_QUADRATIC_DETAIL` (`:38`), `NOT_POSITIVE_SEMIDEFINITE_DETAIL` (`:51`) |
| of those, asserted against the chapter | **two** — `door_precondition_refusal_findings`, `xtask/src/checks/doc_currency.rs:1553-1571` |
| `contract.rs`'s re-export count | 13 `pub use` items plus `DOOR_EXIT_TRAITS` = the *"Exactly these fourteen"* its own `:5-6` claims |
| the kernel's four conditions | `crates/loeres-cluster/src/model.rs:120` and `:126`; `crates/loeres-cluster/src/solve/projected_first_order.rs:165` and `:195` |
| two `InvalidInput` sites you cannot reach | `projected_first_order.rs:103` and `:296`, both about `provided_evidence`, which the door never supplies |
| the chapter | `docs/src/cli.md` — §4 at `:93`, §5 at `:122`, §6 at `:137`, §7 at `:148` |
| chapter headings a gate matches **literally** | `## 2. Write a problem file`, `## 3. Solve it`, `## 7. If you outgrow this door` (`doc_currency.rs:1616`, `:1633`, `:1682`). §4, §5 and §6 are **not** literal dependencies |
| the `[config]` default rows | asserted as exact **two-column** rows by `door_config_defaults_findings` (`:1779-1795`) — see trap 1 |
| the derived linear term | stated to users at `docs/src/cli.md:40` as `c = -(quadratic_diag ⊙ center)` |
| the version | **`0.31.1`, already on `main`**; `CHANGELOG.md:14` already reads `## [0.31.1] — unreleased` |
| the gate count | **21**, and it stays 21 |

## 2. S1 — the seam

**One helper gains the diagnosis, and every call site inherits it.** RFC 072 §2 fixes the shape:

```
fn refused(error, problem, config, step_scale: Option<(f64, &'static str)>) -> Outcome
```

returning `Refusal { error, detail: diagnose(...), index }`.

**The constraint that makes this mechanism (c) and not (a) is structural, and you must not weaken
it.** `diagnose` takes the error and returns `Option<&'static str>` plus an optional index. It
cannot return an error, so no exit status can move — `exit_status_for_error(refusal.error)` reads
the same `error` the kernel returned. **Do not add a branch that changes `refusal.error`**, and do
not move any check ahead of the kernel. If a diagnosis seems to need a different status, that is
mechanism (a) and RFC 072 §2 rejects it with the measurement from RFC 071's N4.

**The four strings are RFC 072 §2.1's first four rows.** The text there is the shape, not the
wording; the wording is yours, subject to §8's trap 6 and these two rules from RFC 071 §2.1, both
of which came out of review 180:

1. **the index is a second clause, never embedded** — a `&'static str` cannot hold a runtime value;
2. **the actionable clause does not trail the general one** where a reader would naturally reorder
   them. For crossed bounds the offending pair *is* the actionable part, so it leads.

### 2.1 `step_scale`'s origin is a trap, not a detail

`step_scale` comes from `[config]` when present and from `suggested_step_scale()` when absent
(`solve.rs:231-249`), and the door already prints which applied. **A diagnosis that blamed
`[config].step_scale` for a number the user never wrote would be a fresh instance of the defect you
are repairing.** RFC 072 §6 obligation 2 is owed **before S1 is reviewed**, and it has two
acceptable answers:

- prove `suggested_step_scale()` cannot return a non-positive finite value for a `Q` that has
  already passed `require_symmetric` and `require_positive_semidefinite` — then the suggested branch
  is unreachable and **a test pins that**, or
- carry a second string that names the suggestion rather than the key.

**Measure it; do not argue it.** I have not measured it either, and RFC 072 §2.2 says so.

## 3. The chapter — ranges, and the table that is asserted row by row

RFC 072 §6 obligation 1: `docs/src/cli.md` §4 gains an **admissible range** for `max_iterations`,
`tolerance` and `step_scale`. Four of §1.1's six files are refusals a careful reader of the chapter
could not have predicted, because §4 states defaults and nothing else — that is the half of the
defect no string in the binary can repair.

**Read trap 1 before you touch that table.** §5's exit-status section is unchanged
(`door_exit_status_findings` already asserts it, and RFC 072 §3 assertion 3 is satisfied by a gate
that exists — do not assert it twice).

## 4. The string that nothing asserts

RFC 072 `## 0.2` defect 2, measured: `ALL_ZERO_OBJECTIVE_DETAIL` occurs in exactly one file, is not
re-exported through `loeres_cli::contract`, and the chapter **paraphrases** it at `:110-113` instead
of carrying it. One of three strings a user can be shown is asserted by nothing.

S1 repairs it: re-export it through `contract`, replace the chapter's paraphrase with the string
itself, and add the third tuple to `door_precondition_refusal_findings`'s existing loop. **One
`pub use` entry, one chapter sentence, one tuple** — and `contract.rs`'s own count (trap 2).

**The refusal it belongs to does not change.** The all-zero objective still refuses as exit `3`
with the same text; what changes is that a gate now holds the chapter to it.

## 5. The gate — extend one loop, add one finding, and leave the count alone

**Extend** `door_precondition_refusal_findings` (`doc_currency.rs:1553`) so its loop covers every
detail string re-exported from `loeres_cli::contract` — the three that exist plus S1's four. Read
the constants; do not copy their text into `xtask`. RFC 072 §3 assertion 4: the gate **reports how
many strings it compared**, so a clean result is distinguishable from a scan that compared nothing.
RFC 063's detector fired correctly and still had the wrong scope; that is what the count is for.

**Add one finding** to `check_door_contract` for RFC 072 §3 assertion 2: §4 states an admissible
range for the three keys, not only a default.

**Do not add a gate name to `release_gate.rs`'s list. The count stays 21.**

## 6. S2 — authorized, and second

S2 is authorized (RFC 072 §7.1) and is **not** part of S1's commit or S1's review. Order:

1. S1 lands and is reviewed and accepted;
2. RFC 072 §6 obligation 5 is measured — which `refused` site each of §1.3's classes arrives at,
   through an instrumented build and not through the call graph;
3. S2's three strings are written against what those sites can actually see.

**Why the split, given one authorization.** RFC 072 §7.1 priced the pair as *"one more review
round"*, and §5 risk 2 is the reason: review 180 found **both** of RFC 071's two strings wrong on
first writing. Seven offered at once is the condition under which that happens again.

**§1.2's string is the one that matters most in this whole RFC.** It must say that the *file* is
finite and the *derived* term is not, in the chapter's own vocabulary (`quadratic_diag`, `center`,
`c = -(quadratic_diag ⊙ center)`), because a user who reads "non-finite input" about a file
containing no non-finite number learns that the tool did not read their file.

## 7. The version — there is no bump

**`0.31.1` is already on `main` and is already correct.** This slice fixes and documents; it adds
no public API, no key, no flag, and moves no exit status, so `docs/src/development.md:400-407`
makes it the patch already in place. `CHANGELOG.md:14`'s heading already reads
`## [0.31.1] — unreleased`.

**Do not run the bump procedure.** None of the four gated places changes and none of the eight
`cargo update` commands is owed. If anything you do would move an exit status, stop and say so —
that is a different release and a different authorization, not a bigger commit.

`CHANGELOG.md`'s `0.31.1` entry states what a script reading **stderr** will see change and that
**no status moves** (RFC 072 §6 obligation 3). Both halves; the second is what a reader with a
pipeline needs.

## 8. Traps

1. **`door_config_defaults_findings` asserts four exact two-column rows** — ``| `max_iterations` |
   `5000` |`` and three like it (`doc_currency.rs:1779-1795`), built with `format!` from the
   constants. **Adding a third column to that table breaks all four.** Either keep the defaults
   table two-column and state ranges beside it, or widen the table *and* the gate in the same
   commit. Decide deliberately and say which you chose; both are defensible and silently breaking
   four assertions is not.
2. **`contract.rs:5-6` states a count** — *"Exactly these fourteen; nothing is re-exported here for
   convenience."* Every re-export changes it. A stale count in the module whose purpose is that the
   gate reads constants *"rather than against a resemblance of them"* is this RFC's own subject one
   layer in.
3. **`check-public-api` scans the published crates for forbidden tokens**, and new `pub const`
   items in `loeres-cli` cross its path. Read `xtask/src/checks/public_api.rs` before naming them —
   this caught RFC 071's slice.
4. **The fallback must survive.** If `diagnose` recognises nothing, the door prints exactly today's
   line. Prove it by forcing an error `diagnose` does not handle (RFC 072 §5 risk 3) — not by
   reasoning that such an error exists.
5. **A detail can be true of the class and false of this file.** This is review 153's M1 and the
   reason `detail` overrides the class phrase instead of joining it. Check each string against a
   file that triggers it **and** a file that does not.
6. **These are user-facing sentences and P5 ranks by reach.** A stranger typing a command meets
   them. Use the file's vocabulary — `quadratic_diag`, `center`, `[config].tolerance` — never `Q`,
   `c` or "Hessian", and say what the reader can do next.
7. **Two `InvalidInput` sites are unreachable from a file** (`projected_first_order.rs:103`,
   `:296`, both `provided_evidence`). Do not write a string for a condition a door user cannot
   reach; if you think you have found a way to reach one, that is a finding, not a string.

## 9. Proofs owed

Report these as asserted numbers, not prose. A clean result is not earned until the detector is
proved to fire.

1. **Each of RFC 072 §1.1's six files through the compiled door**, with its real exit status and the
   line printed. Expect exit `3` on all six and **four distinct sentences** — the two `tolerance`
   files share one and the two `step_scale` files share one, which is what RFC 072 §0.1's *"six
   files, four conditions"* and §1.1's own table both say. **Corrected 2026-12-15 at architect
   review 182**: this item read *"six different sentences"*, which contradicted the RFC it was
   handing over, and the implementer measured four and refused to reconcile the two silently. The
   RFC was right.
2. **The status of every file in RFC 072 §2.3's list is unchanged**: RFC 071 §1's four, the
   singular-but-PSD accept case (exit `0`), §1.1's six, §1.3's seven. Report the statuses as a
   table, not as "unchanged".
3. **The all-zero objective, both paths**: without `step_scale`, exit `3` and
   `ALL_ZERO_OBJECTIVE_DETAIL`'s text; with `step_scale` supplied, the status it returns today.
4. **Obligation 2 settled** — either the unreachability proof with the test that pins it, or the
   second string, with the measurement either way.
5. **The extended gate fires.** Mutate a **copy** of the chapter so one detail string differs by one
   character; assert the mutation applied, then assert exactly one finding naming it. Never mutate
   the tracked file. Do this for one of S1's new strings **and** for `ALL_ZERO_OBJECTIVE_DETAIL`,
   since §4's whole point is that nothing held it before.
6. **The new `[config]`-range finding fires**, by the same method on a copy with one range removed.
7. **The real chapter is clean**, with **the number of strings compared** reported beside the
   result.
8. **`cargo xtask check`** real exit status, the summary block, PASS/FAIL counts by uppercase match.
   Expect **21** lines and no new gate name.
9. **`cargo test --workspace --all-features`** passed and failed counts.
10. **`cargo fmt --all --check`** and **`cargo clippy --workspace --all-features --all-targets --
    -D warnings`** real exit statuses.
11. **Property F**: the count of changed files under `crates/loeres/`,
    `crates/loeres-backend-static/`, `crates/loeres-backend-std/`, `crates/loeres-cluster/` and
    `crates/loeres-device/` must be **`0`**.
12. **No version moved**: `Cargo.toml`, the eight lockfiles, the seven apex `This tree` fields and
    `CHANGELOG.md:14` all still read `0.31.1` — report the count, because "I did not bump it" is
    not a measurement.

**Every exit status you report is a real one.** Not a status printed by a step inside a pipe: `$?`
after a pipeline is the last command's. This project has been bitten by that and by `grep -c`
returning `1` when the count is `0`.

## 10. What is not in this slice

**No change to `loeres`.** Not an error variant, not a predicate, not a comment. Mechanism (b) is
explicitly not decided by RFC 072 §0 and not deferred by it either; it is a different question about
a different audience.

**No `--json`, no second front door, no flag to turn the diagnosis off.** RFC 072 §0 adds no key,
no flag and no public API, and the door's audience is a person.

**No register row.** Whether this RFC owes one is the architect's judgement at review, not yours.

**No tag and no publication.** Creating a tag is the architect's and the owner's, never the
implementer's (`docs/src/development.md:574`); publishing to crates.io is authorized separately and
is not run by the development team (`:238-242`).
