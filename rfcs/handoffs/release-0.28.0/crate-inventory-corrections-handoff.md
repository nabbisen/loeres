# Release 0.28.0 — crate-inventory corrections handoff (Q1, Q2, Q3)

**Source.** Architect review 155 §7 (N1, N2), plus one site review 155 missed, found by widening
the sweep again. Measured on `04df4ab`.
**Authorization.** The owner authorized handing these items to the dev team on 2026-12-08.

**This is not the cut.** Nothing here tags, publishes, moves an RFC, edits the `CHANGELOG.md`
heading or body, touches an apex field, or changes `rfcs/destination-sequence.md`. Those are
`rfcs/handoffs/release-0.28.0/cut-plan.md` §4-§6 and need the owner's authorization separately.
If a step below seems to require one of them, stop and say so instead.

**Why these are owed before the cut.** All three are false or incomplete counts left behind by
RFC 064's sixth published crate. Q1 is worse than a wrong number: it is the procedure the cut's
own §6 step 6 executes. Q2 and Q3 are the two places a reader goes to learn what this workspace
contains, and the door is absent from both.

**Origin.** All three are mine, not yours. The `pre-cut-corrections-handoff.md` sweep that found
P1's three sites used a pattern matching only "five crates"-shaped phrases, which cannot match
"five internal pins" or "Five crates, one contract". You corrected the three sites you were given,
exactly as specified. These are the sites the instruction omitted.

**No gate asserts any of the three.** Measured: `published_metadata.rs` reads
`[workspace.dependencies]` itself but never the prose about it; the only `xtask` reference to
`architecture.md` is a `link_audit.rs` fixture string. Every check below is a hand-read.

## Q1 — the bump procedure says five pins; there are six

`docs/src/development.md:384-385`. Currently:

> 1. the workspace version, and the five internal `[workspace.dependencies]` pins that must move
>    with it or `published-metadata` fails closed;

Change **five** to **six**. Nothing else in that numbered list moves.

Measured: `Cargo.toml`'s `[workspace.dependencies]` holds six `path` entries — `loeres`,
`loeres-backend-std`, `loeres-backend-static`, `loeres-cli`, `loeres-cluster`, `loeres-device` —
each pinned `version = "0.28.0"`.

This one is self-limiting, and say so if you want to: a five-pin bump makes `published-metadata`
fail closed, exactly as the sentence itself promises, because `published_metadata.rs` requires an
entry for every name in `PUBLISHED_CRATES` and requires it to equal the workspace version. So the
false count costs a failed gate run, not a bad release. It is still false in the book, and it is
the paragraph the cut reads.

## Q2 — the architecture chapter's crate inventory omits the door entirely

`docs/src/architecture.md`. Measured: the string `loeres-cli` does not appear anywhere in that
file, and neither does a link to `cli.md`.

**Q2.a — `:5`.** Currently:

> Loeres is a Cargo workspace of five public crates.

The word that is wrong is not only the number. Replace with wording that keeps the table's
subject — the five library crates — and admits the sixth. For example:

> Loeres is a Cargo workspace of five public library crates, plus a published command-line front
> door.

**Q2.b — one sentence after the table.** Add a single sentence naming the door. It must carry
three facts, all of which a reader of this chapter otherwise cannot get:

1. `loeres-cli` is published and installs a binary named `loeres`;
2. its library target is **not** a supported API — the same disclaimer the crate doc and its
   `README.md` already carry;
3. it is a leaf consumer of `loeres`, `loeres-backend-std` and `loeres-cluster`.

Link `docs/src/cli.md` as `[Command-Line Door](cli.md)` — sibling-relative, matching `:34`'s
existing `[device](device-user-guide.md)` style.

**Do not add a sixth table row.** Ruled, with the reason, because the row is the obvious move:
the table's columns are *Environment* and *Responsibility*, and every row states a library
contract that callers program against. A sixth row would present the door as a peer of the five,
which contradicts the not-a-supported-API disclaimer it carries one paragraph later. One sentence
states the relationship truthfully; a row misstates it.

**Do not touch the dependency graph diagram at `:46-49`.** Also ruled. The door is a leaf and
breaks nothing, so the claim *"acyclic and environment-separated"* stays true without it, and the
forbidden-edge list that follows the diagram is entirely about the five libraries' boundary. Adding
the door to that diagram would imply it is inside the boundary `zero-bleed` enforces. Fact 3 of
Q2.b is where its edges belong.

## Q3 — the front page's design note says five crates, ninety lines below installing the sixth

`README.md:101`. Currently begins:

> - **Five crates, one contract.** `loeres` (`no_std`, no `alloc`) defines the scalar, vector,
>   solver-outcome, validation, error and problem contracts. ...

Change the lead to **Five library crates, one contract.** — and nothing else in the bullet.

That is the whole fix, and the restraint is deliberate. The bullet's body is accurate: it describes
the contract/storage/solve-path split, and the door is not part of that split. The defect is that
the bold lead reads as a count of the workspace, on the same page that tells a reader at `:15` to
run `cargo install loeres-cli`. One word makes the lead describe what the body actually describes.
The door already has its own section at `:10-18`; it does not need a second mention here.

## Checked and correct — do not "fix" these

Measured on `04df4ab` with a bare `five` sweep over `docs/src`, `README.md` and `CHANGELOG.md`.
Every remaining hit is either correctly scoped or frozen history:

- `docs/src/development.md:269` — *"a five-crate snapshot predating `loeres-cli`"*, which discloses
  its own scope. Leave the `0.24.1` file counts as they are.
- `docs/src/development.md:492`, `:498`, `:501`, `:543` — the five-command suite. Unrelated.
- `docs/src/recovery-roadmap.md:26` — the *"five-crate server/device boundary and zero-bleed
  policy"*. True: `zero-bleed` governs exactly those five, and the door is neither kernel.
- `docs/src/recovery-roadmap.md:83`, `:101` — RFC 000's five-folder lifecycle variant. Unrelated.
- `docs/src/documentation-convention.md:123` — five documentation breakages. Unrelated.
- Every `five` in `CHANGELOG.md`, including `:1001`'s *"five internal `[workspace.dependencies]`
  pins"*. Released entries are history and were true when written. `:1001` is the ancestor of Q1's
  sentence and shows where the count came from; it is still not to be edited.

## Verification

1. `cargo xtask check` — expect exit 0 and **21** summary lines (20 `pass` plus
   `size-budget: advisory baseline reported`). `link-audit` is the one that can fail on Q2.b's new
   link; if it does, the link target or style is wrong, not the gate.
2. `cargo fmt --check`, `cargo clippy --workspace --all-targets -- -D warnings`, and the test
   suite — expect no change from `04df4ab` (868 tests). None of these three edits is code.
3. Confirm by measurement, not by reading, that the diff touches exactly three files:
   `docs/src/development.md`, `docs/src/architecture.md`, `README.md`.
4. Re-run the bare `five` sweep over `docs/src`, `README.md` and `CHANGELOG.md` after the edits and
   report the hit list. The point is not that it is empty — it will not be — but that every hit is
   on the list above. This is the step whose absence produced three rounds of this same finding.

## Do not touch

The cut-plan steps, the tag, publication, `rfcs/destination-sequence.md`, `rfcs/done/`, the
`CHANGELOG.md` unreleased heading, the apex `This tree` field, and the four README dependency
minors that move to `"0.28"` only in the commit marking the version published. Also: no new gate.
Pinning these counts in `doc-currency` is a real option and a defensible one, but it is a gate-scope
change, and gate-scope changes do not go inside release work — the rule applied to M1 and to
review 152's N4.
