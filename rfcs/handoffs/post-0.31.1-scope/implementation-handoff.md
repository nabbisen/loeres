# Implementation handoff — `0.32.0`

**Architect, 2026-12-19.** Authorized by the owner the same day. Scope, sequence and reasoning:
`rfcs/handoffs/post-0.31.1-scope/scope-and-decision-points.md` §6.4. Read §0.2 first — it records
why this cycle is a minor and what the previous numbering got wrong.

`main` already carries **`0.32.0`** (commit `1d00d8a`): workspace version, six pins, eight
lockfiles, the apex `This tree` in all seven `APEX_DOCS`, and the `CHANGELOG.md` heading. **Do not
bump anything.** `cargo xtask release-gate --intended-tag 0.32.0` returns real exit `0` on a clean
tree; a dirty tree reports `CLEANLINESS`, which is expected and not a finding.

## Slice 1 — one number-rendering rule for the whole door

**The rule**, settled by RFC 072 `## 0.5` Amendment 4 and already implemented once:

> `{}` for `0` and for any magnitude in `1e-4 ..= 1e6`, `{:e}` outside it, whatever the field.
> Indices stay as they are.

`crates/loeres-cli/src/lib.rs` already contains it, correctly, as `render_f64_second_clause`:

```rust
if value == 0.0 || (1e-4..=1e6).contains(&value.abs()) {
    format!("{value}")
} else {
    format!("{value:e}")
}
```

**The defect: that function is applied to refusals only, and the report has its own rules.** The
door therefore renders the same quantity two ways, and the one every run meets is the one the
project has written down as wrong. Measured 2026-12-19 from the installed `0.31.1` binary:

```text
max_constraint_violation = 2e0
... the terminal violation 2e0 exceeds `[config].projection_tolerance` = 1e-10
```

and the book's own §3 worked example — the first output any reader sees — ends
`max_constraint_violation = 0e0`.

### 1.1 The sites, counted and located

**Seven scalar sites** in `crates/loeres-cli/src/lib.rs`, all inside the report:

| site | current | why it is a site |
| --- | --- | --- |
| `:162` | `"max_constraint_violation = {:e}"` | `0` prints `0e0`, `2` prints `2e0` |
| `:183` | `` `[config].tolerance` = {:e} `` | correct for `1e-10`, wrong for a tolerance a reader typed as `0.001` |
| `:198` | `"the terminal violation {:e} exceeds ..."` | same value as `:162`, same defect |
| `:199` | `` `[config].projection_tolerance` = {:e} `` | as `:183` |
| `:223` | `"tolerance = {:e}"` | as `:183` |
| `:225` | `"projection_tolerance = {:e}"` | as `:183` |
| `:221` | `"step_scale = {step_scale} (from {step_scale_origin})"` | **the opposite direction** — a bare `{}`, so a subnormal `step_scale` from a file prints in full decimal |

**Count them yourself before starting.** `awk 'NR>=155 && NR<=235' crates/loeres-cli/src/lib.rs |
grep -c '{:e}'` returned **6** at `1d00d8a`, and `:221` is the seventh site by inspection, not by
that grep. If your count differs, say so in the review request rather than adjusting silently.

### 1.2 What does **not** change, and why

- **`render_slice` stays.** It formats `x` and `initial` as `{v:.6}`, which is a deliberate
  fixed-width presentation for a vector, not a magnitude rule. Changing it is **out of scope**:
  it would make column widths ragged, and no document calls it wrong. If you think it belongs in
  this slice, raise it as a question — do not fold it in.
- **Integers stay.** `max_iterations`, `projection_max_sweeps` and `iterations_executed` are not
  `f64` and the rule does not reach them.
- **Indices stay**, per the rule's own last sentence.

### 1.3 The expected visible diff

Under the rule, `1e-10` is **outside** `1e-4 ..= 1e6` and therefore still prints `1e-10`. So the
chapter's `[config]` lines do **not** move. What moves is `0e0` → `0` and `2e0` → `2`.

**`docs/src/cli.md` §3's documented block changes on exactly one line.** `doc-currency` asserts that
block against real output, so the document and the code move together or the gate fails closed.
Before you edit the chapter, run the §2 file through your build and diff it against §3 — that is
the check the release itself runs, and it must end at real exit `0`.

### 1.4 Naming

`render_f64_second_clause` will no longer be second-clause-only. **Rename it** to something that
says what it does rather than where it is called from, and move its doc comment's claim with it:
the comment currently says *"a reader's own `2.0` comes back as `2`, not `2e0`"*, which becomes
true of the whole door for the first time. P1: there must be **one** such function, not two.

### 1.5 Evidence the review will ask for

- The seven sites, each shown changed, with the count method above re-run.
- A run of the §2 file diffed against §3, real exit `0` captured directly — **not** piped into
  anything that could mask it.
- `cargo xtask check` real exit `0`, **21** summary lines, **2** near-misses, **0** DEFERRAL.
- `fmt`, `clippy -D warnings`, `doc`, `check-public-api` — real exit `0` each.
- The test count before and after, with any changed assertion named.

## Slice 2 — the door passes on the kernel's infeasibility evidence

Begins only after slice 1 is reviewed, because it adds a line to the same report.

**The kernel already decides this and the door already holds it.**
`crates/loeres-cluster/src/solve/constrained.rs` computes RFC 034 §0.1.2's five-condition
discriminant in `has_infeasibility_evidence` and publishes `pub infeasibility_evidence: bool` on
`ConstrainedSolveRecord`. `crates/loeres-cli/src/solve.rs:380` holds that record, and
`crates/loeres-cli/src/lib.rs:162` already prints another of its fields. **`crates/loeres-cli/src/`
mentions `infeasib` zero times.**

Measured 2026-12-19 through the real door, by building the CLI with one `eprintln!` beside the
existing violation line in a detached worktree since removed: on a two-variable box with
`x0 + x1 <= -1` and `-x0 - x1 <= -1`, `infeasibility_evidence=true` while the door printed only
*"the outer loop did not stabilize"*. Four probe files reach a solve; the flag is set on exactly
one, the infeasible one.

**The wording is one-directional and that is the whole design.** RFC 034's own doc comment says the
discriminant *"misses most weakly infeasible systems"*. So **set means evidence; unset means
nothing.** The printed sentence must say *evidence of infeasibility*, never *infeasible*, and must
not appear at all when the flag is clear — an absent line is the honest rendering of "no
information", and a line saying *"no evidence of infeasibility"* would be read as "feasible", which
the flag does not support.

**Do not add a status.** RFC 034 Amendment 2 decided there is no `SolveStatus::Infeasible`, and the
code says so above `stationary_report`. Exit statuses do not move in this slice; `SolveStatus` is in
`crates/loeres/src/solver.rs`, which **property F protects**.

`docs/src/cli.md:261` currently reads *"It does not detect infeasibility as a status."* True, and
misleading by omission once this ships. It must be rewritten in the same slice.

## Slices 3-5 — closed. Recorded because a stale instruction costs a round

**Last cycle this section told the dev team to add a `CHANGELOG.md` paragraph that the superseded
no-bump cycle had required.** They declined it with `git log` evidence and said why, which was
right — **a stale written instruction is not authority** — but the round paid for it. So this
section is now the state, not the plan.

| slice | state | where |
|---|---|---|
| 3 — C2 | **closed** `0.32.0`. Documentation half shipped; the release-notes half split out as **C12**, deferred until the first cycle after `0.32.0` ships, because RFC 056 §0 forbids release machinery changing in the release that uses it | `post-0.31.1-scope` §3.8 |
| 4 — C5-C8 | **closed** `0.32.0`, reviews 191, 192 and 193 — three rounds, all on C5's procedure and none on its code | `post-0.31.0-scope/implementation-handoff.md` |
| 5 — the C3 RFC | **closed** `0.32.0`. Accepted 2026-12-20 | `rfcs/accepted/073-one-report-and-the-promise-in-the-book.md` |

**Slice 6 was described here as *"one structured report, two renderers, every field gated"*. That
is now wrong.** RFC 073 §7 was answered against the second renderer: **one report, one renderer, no
new printed field.** §6 below is authoritative and this row is not.

## Slice 6 — one report, rendered (RFC 073 §3)

**Authorized 2026-12-20** (*"Yes. Accepted."*). Read
`rfcs/accepted/073-one-report-and-the-promise-in-the-book.md` §2 and §3 before writing anything;
§2's table is the field list and §3 is the mechanism. The RFC's own Status paragraph states what
the authorization does **not** cover.

### 6.1 What is authorized, exactly

**One value carrying the eleven fields §2 enumerates, constructed once, handed to a renderer that
produces today's bytes.** That is the whole slice.

**What is not authorized**, and would be a No-Go on sight:

- **No new printed field, no removed field, no reordered field, no reworded field.** §7's
  irreversible option was declined. If the diff changes one byte of output, it is wrong.
- **No `--format` flag, no JSON, no second renderer.** §4 is held by register row `D16` under an
  `event:` condition. Building it now is building unwithdrawable surface nobody authorized.
- **No change to any exit status**, and no change to the refusal path's stderr text.

### 6.2 The three fields that are not what they look like

§2 found these, and they are the reason this is a design slice rather than a mechanical one. **A
report type that flattens them back into strings has done nothing.**

| field | the trap |
|---|---|
| **8** — infeasibility evidence | not a `key = value` pair at all: an English sentence, printed or absent. Model it as an `Option`/`bool`, **never as a pre-formatted line** |
| **11** — status | three facts in one line: the numeric code, the label (`solved` / `converged, but refused` / `not converged`), and **one to three** causes. Model the causes as a collection, not a joined string |
| **1** and **6** — `step_scale`, `initial` | each carries a provenance clause sharing the line. Model value and origin separately |

**The human renderer is where they get joined back together**, which is the point: the joining
becomes one place that can be read, instead of eleven `writeln!` call sites.

### 6.3 The acceptance condition, and how to prove it

**Byte-for-byte identical output.** Not "equivalent", not "the tests still pass".

The proof the architect will ask for, so produce it unprompted:

1. **Capture before and after.** On the parent commit, run the door over at least one fixture per
   outcome — **solved, not-converged, and a refusal** — redirecting stdout and stderr to separate
   files. Repeat on the slice's commit. `diff` each pair: **0** lines, and say so with the real
   exit status of `diff`, not a description of it.
2. **Prove the capture would have caught a change.** Append a byte to one expected file and show
   the same `diff` returns non-zero. **A comparison that has never failed is not evidence** — this
   is the project's standing rule about detectors, and it applies to your own harness.
3. **The existing fixtures.** `cargo test -p loeres-cli` unchanged, and say how many tests ran.

### 6.4 Two tests the slice owes

§8 names them, and they exist because §2 says these are the two a renderer gets wrong:

- **Field 8's conditional line** — one test that it appears when the kernel sets the flag and one
  that it is absent otherwise. `exit_statuses.rs` already has an infeasible fixture from slice 2.
- **Field 11's three parts asserted separately** — the code, the label, and **each cause
  individually**. Slice 1 established why: a group assertion proves nothing about its members, and
  status `1` reaches three distinct cause combinations.

### 6.5 The seam B3 is waiting on

Architect review 191 §3 found the closed-pipe test's arms assert membership because the honest
test — an injected writer that fails on command — is impossible while the print helpers write to
`io::stdout()` directly. **If §3's renderer takes a `W: Write`, that seam opens.**

**Open the seam; do not spend it.** Parameterizing the renderer is in scope because the report has
to be handed to something. **Rewriting the C11 arms to use it is not this slice** — report that the
seam is open and leave the arms alone, so the architect can review the seam before anything depends
on it.

### 6.6 Where the work is

- `crates/loeres-cli/src/lib.rs` — `print_solved`, `print_settings`, and the report type.
- `crates/loeres-cli/tests/exit_statuses.rs` — §6.4's two tests.
- **Nothing under `crates/loeres`, `crates/loeres-backend-static` or `crates/loeres-device`**
  (RFC 047 property F). `loeres-cluster` is not protected by F, but this slice has no reason to
  touch it either.

### 6.7 One welcome item, if that file is open anyway

`exit_statuses.rs` still owes a sentence recording that C11's first arm depends on the door
emitting nothing before `fs::read_to_string`. It has been owed since review 190 and is not worth a
commit of its own.

## Slice 7 — the book stops promising what is not planned (RFC 073 §5)

**Authorized 2026-12-20** as part of RFC 073's acceptance. **This is the last authorized slice of
the `0.32.0` cycle.** Read `rfcs/accepted/073-one-report-and-the-promise-in-the-book.md` §5 and
§8, and `rfcs/deferral-register.md` row `D16`.

### 7.1 The one line

`docs/src/cli.md:281`, today, the only `yet` in the chapter:

> - It prints one format, this one. There is no machine-readable output yet.

**`yet` is a deferral with no row, no trigger and no condition, in the document with the most
reach.** Every other deferral this project carries is controlled from a register with a gate;
`D16` now carries this one. **The sentence has to stop making a promise the register already
holds.**

### 7.2 The replacement, exactly

Replace that single bullet with:

> - It prints one format, this one, and that format is specified in this chapter and checked by a
>   gate. A machine-readable rendering is **not planned**. If you need one, say what you are
>   parsing today — that turns it from a guess about demand into a decision.

**Why each clause is there**, so none of it is rewritten as a matter of taste:

- *"specified in this chapter and checked by a gate"* replaces an absence with a claim a reader
  can rely on, and it is true — RFC 047 property B is what makes it true.
- *"not planned"* is the honest state. **Not *"not supported"*, not *"not yet"*** — §5 of the RFC
  is about removing a promise, and a hedge is the same promise in quieter words.
- *"say what you are parsing today"* is `D16`'s `event:` condition, written in the user's
  vocabulary rather than the register's. **Refusal is a first-class answer (property D), and a
  refusal that names the way forward is the version of it that does not confuse anyone.**

### 7.3 The gate — and why §8's wording would mislead you

RFC 073 §8 says the assertion is literal: *"the chapter does not contain `yet` in that sentence."*
**Do not implement a bare `yet` check.** Measured: `grep -oiw 'yet' docs/src/cli.md | wc -l`
returns **1** today, so such a check would pass — and would then fail falsely the first time the
chapter uses an ordinary English *"yet"* anywhere. **That is the "sound and fragile" shape this
project already rejected once**, at `D2`, whose own cell records an unanchored grep that *"was
sound and fragile, and P3 asks that it hold without a person remembering that."*

**Anchor on the promise, not the word.** Two assertions in `xtask/src/checks/doc_currency.rs`:

1. **The chapter does not contain `no machine-readable output`.** That string is **`D16`'s own
   closure check**, so this gate *is* the register row's check, automated — which is what the row
   asks for and what stops it drifting.
2. **The chapter does contain the replacement's load-bearing clause verbatim** — `not planned`
   together with the sentence it sits in. Absence-only assertions pass when a paragraph is deleted
   wholesale; presence is what makes deletion fail too.

### 7.4 Proof owed

- **The gate fires in both directions.** Restore the old sentence in a scratch copy → assertion 1
  fires. Delete the new bullet entirely → assertion 2 fires. **Both with the real exit status**,
  and restore from a backup afterwards.
- **It is clean on the real chapter**, with `cargo xtask check` at real exit `0`.
- **`D16`'s closure check returns `0` afterwards.** It returns **`1`** right now — the row was
  written ahead of this slice and its check only becomes meaningful once this lands. **Report both
  numbers**, before and after.
- **No printed output changes.** This is a documentation slice; the door is untouched. Say so by
  measuring: `git diff --name-only` over `crates/` returns nothing.

### 7.5 Where the work is

- `docs/src/cli.md` — §6's one bullet.
- `xtask/src/checks/doc_currency.rs` — §7.3's two assertions and their unit tests.
- **Nothing under `crates/`.**

## Standing requirements

- **Name your parent commit correctly in the review request.** It was wrong in four consecutive
  rounds last cycle; harmless each time, and recorded as a habit rather than an accident.
- Long-line discipline: `awk 'length($0)>100 && !/^(\||>)/ {print FILENAME": "FNR}' <file>` after
  every document edit, expecting nothing.
- D12 is pinned at **19** and D13 at **2**. Re-measure both and report them.
- Every exit status reported to the architect must be the command's own, captured directly. A
  status read through a pipe is the pipe's.
