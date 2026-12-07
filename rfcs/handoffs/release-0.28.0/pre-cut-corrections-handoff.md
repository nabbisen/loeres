# Release 0.28.0 — pre-cut corrections handoff (P1, P2)

**Source.** `rfcs/handoffs/release-0.28.0/cut-plan.md` §3, on `200a969`.
**Authorization.** The owner authorized handing these two items to the dev team on 2026-12-07.

**This is not the cut.** Nothing here tags, publishes, moves an RFC, edits the CHANGELOG heading or
body, touches an apex field, or changes `rfcs/destination-sequence.md`. Those are cut-plan §4-§6 and
need the owner's authorization separately. If a step below seems to require one of them, stop and
say so instead.

Both items are documentation, and neither is release mechanics — which is why they land **before**
the cut rather than inside it, the same rule applied to M1 in
`rfcs/handoffs/064-a-door-a-stranger-can-open/corrections-handoff.md`.

## P1 — the book's publication procedure would not publish the door

`docs/src/development.md`, section *"Publication is a separate, human step"*. Three sites, all
measured on `200a969`. **No gate asserts this prose**, so every check below is a hand-read.

**P1.a — `:245`.** Currently: *"`Cargo.lock` is packaged in all five crates, so a `main` that has
moved past the tag would ship different bytes under the version the tag names."* → **six**.

**P1.b — `:248-250`.** Currently:

> - **Order.** Publish `loeres`, then `loeres-backend-static`, `loeres-backend-std`,
>   `loeres-device` and `loeres-cluster`. A dependent needs its siblings in the registry at
>   the same version first.

`loeres-cli` is missing, and it must be **last**. The required order, all six:

`loeres`, `loeres-backend-static`, `loeres-backend-std`, `loeres-device`, `loeres-cluster`,
`loeres-cli`.

State the reason, because it is stronger than "a dependent needs its siblings": `loeres-cli`
depends on `loeres`, `loeres-backend-std` and `loeres-cluster`, so by this same section's
`:251-252` its **tarball cannot be built at all** until those three are in the registry — not
merely that publishing would fail. Allow for index propagation before the sixth.

**P1.c — `:264`.** Currently *"For all five crates together it takes about 0.14 seconds."* → **six**.
Keep the parenthetical's `0.24.1` file counts (`20, 9, 9, 13 and 25`) as the labelled five-crate
snapshot it already says it is; **do not invent a sixth count**. If the sentence then reads oddly,
say the counts are a five-crate snapshot predating `loeres-cli` rather than adding a number nobody
measured.

**(check) P1.** The six names in the Order match `PUBLISHED_CRATES` at
`xtask/src/checks/published_metadata.rs:113-120` exactly, in a publishable order, with `loeres-cli`
last. Read the whole section once as the person who will run it.

## P2 — the front door is invisible from the repository's front page

`README.md` has **zero** occurrences of `loeres-cli` or `cargo install` (measured). The release whose
point is that a stranger solves their own problem *without writing Rust and without cloning the
repository* currently ships a front page that never names the tool, whose `## More Detail` still
says *"Start here: Getting Started — **clone the repository**"*.

**Placement.** A new `##` section **immediately before `## Quick Start`** (currently `README.md:10`).
It goes before, not after, because `## Quick Start` opens with *"Add the dependency for your path"* —
which already assumes writing Rust, and is the longer path for a stranger.

**Required content**, four elements, prose yours:
1. What it is — a command-line front door that reads a TOML problem file.
2. `cargo install loeres-cli` — **with no version**. A bare install line carries no version claim,
   so it creates no fifth site under RFC 060 clause 1 and leaves the four dependency minors'
   arithmetic untouched. This is what settles RFC 064 §3.5 item 1. **Do not add a version.**
3. That the installed binary is named `loeres`, not `loeres-cli`.
4. A link to the book chapter, plain relative style as the rest of the file uses:
   `[Command-Line Door](docs/src/cli.md)`.

Keep it short — four to six lines. Do **not** restate the `[config]` defaults or the exit statuses;
they are claimed in `docs/src/cli.md` and gated there, and a second copy would be a second claim.

**Gate extension, so the new claim is held rather than written.** `door_install_findings`
(`xtask/src/checks/doc_currency.rs:764`) already asserts, per source, that it contains
`cargo install <package name>` and names the installed binary, reading both names from
`crates/loeres-cli/Cargo.toml` as `toml::Value`. Add the root README as a **third** source:

1. A const beside the existing three at `doc_currency.rs:721-723`:
   `const DOOR_ROOT_README_PATH: &str = "README.md";`
2. In `check_door_contract` (`:745`), read it with `read_required` as the other three are read.
3. Pass it through and add `(DOOR_ROOT_README_PATH, root_readme)` to the loop's array at `:765`.

**(check) P2, a firing proof on the real tree.** Break the install line in `README.md` (e.g.
`cargo install loeres-cl`), run `cargo xtask doc-currency`, and show the finding naming `README.md`
by path. Restore, confirm `git diff --stat README.md` is empty, and confirm the gate returns to
`PASS` **on its exit status**, not on a piped tail. Two mutations are better than one: also remove
the binary name and show the second finding, since the loop asserts two things per source and a
proof of one is not a proof of both.

## Verification for both

- `cargo xtask check`: exit **0**, **21** summary lines, exit status captured directly.
- `cargo fmt --all -- --check` and `cargo clippy --workspace --all-features --all-targets --
  -D warnings`: clean.
- `cargo test --workspace --all-features`: **868** expected, and say so if it differs.
- `cargo xtask doc-build`: the book still builds with the new chapter link from `README.md`.
- `link-audit` covers the new relative link; it is in the suite above, so note it passed rather
  than assuming it.

## Do not touch

`CHANGELOG.md`, the seven apex documents, `docs/src/specifications.md`'s release table,
`rfcs/destination-sequence.md`, `rfcs/README.md`, `rfcs/accepted/064-*`, any version or lockfile.
All of those belong to the cut.
