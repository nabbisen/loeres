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

## Slices 3-6

Named here so the sequence is not guessed; each gets its own handoff when slice 2 is reviewed.

3. **The archive anchor covers what users receive** — `rfcs/handoffs/release-0.31.1/cut-plan.md`
   §9.1 holds the three measured digests and both candidate repairs.
4. **The four authorized slices A-D** — `rfcs/handoffs/post-0.31.0-scope/implementation-handoff.md`,
   unchanged and still accurate. **A is overdue**; its premise is now visible in the register,
   whose 14 `Confirmed` cells read ``post-`0.31.1` `` while the gate keys on the newest scope
   directory.
5. **The C3 envelope RFC** — architect's, not the dev team's, and it returns to the owner for
   authorization before any field is printed.
6. **C3 itself** — one structured report, two renderers, every field gated.

## Standing requirements

- **Name your parent commit correctly in the review request.** It was wrong in four consecutive
  rounds last cycle; harmless each time, and recorded as a habit rather than an accident.
- Long-line discipline: `awk 'length($0)>100 && !/^(\||>)/ {print FILENAME": "FNR}' <file>` after
  every document edit, expecting nothing.
- D12 is pinned at **19** and D13 at **2**. Re-measure both and report them.
- Every exit status reported to the architect must be the command's own, captured directly. A
  status read through a pipe is the pipe's.
