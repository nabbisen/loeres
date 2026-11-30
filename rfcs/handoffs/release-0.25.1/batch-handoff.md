# Release 0.25.1 — five items, batched

**Author tier.** `architect`. **Date:** 2026-11-30.
**Governing texts.** Architect review 137 §3 (the batch and why it is one dispatch), review 137 F1,
review 130 §3, review 135 §1, review 127 E2. The owner accepted the patch position for item 4 on
2026-11-30.
**Base.** `29b9816` — review 137's acceptance of RFC 056's workflow assertions.
**Release.** `0.25.1`. **No version bump.** `cargo xtask release-gate --intended-tag 0.25.1`.

**One dispatch, five independent items, five separate commits.** Each touches a different file, so
none can collide with another; commit them separately so a single item can be reverted without the
others. **If any item turns out to be wrong, stop on that item and report it** — do not drop it
silently and do not let it block the other four.

**Every premise below was re-derived on `29b9816`**, after three instances in this sequence of a
handoff citing something that had moved. Line numbers are given only where a symbol name will not
do, and each is from that revision.

## 1. Anchor the three job-scoped workflow assertions (review 137 F1)

**File:** `xtask/src/checks/release_gate.rs`, inside
`release_workflow_and_its_pinned_tool_table_match_what_was_reviewed`.

**The defect, measured.** Three of the four assertions added last slice search the whole file:

```rust
source.contains("needs: release-gate")
source.contains("permissions:\n      contents: write")
source.contains("if: startsWith(github.ref, 'refs/tags/')")
```

I replaced `github-release` with a job having **no `needs:` and no tag guard**, added a `decoy` job
carrying all three strings, and **the test passed**. So a job that would create a Release after a
failed gate, and from a `workflow_dispatch` run, satisfies them.

**The correction.** Anchor each of the three to occur **after** the `github-release` job key, using
the idiom already in the same test at `release_gate.rs:939-944`:

```rust
let gate = source.find("cargo +stable xtask release-gate").unwrap();
let upload = source.find("actions/upload-artifact@").unwrap();
```

`  github-release:` occurs exactly once (two-space indent, the jobs level). Resolve its offset once
and require each of the three substrings to occur after it.

**Keep the fourth assertion file-scoped.** The workflow-level `permissions:\n  contents: read` is a
property of the file, not of a job, and its two-space indent already distinguishes it from the
six-space job-level one. **Do not anchor that one.**

**Keep all four failure messages** as they are — they name the property and why it matters, which
is the part worth having. Extend them only to say *in the `github-release` job* where that is now
what is being asserted.

**Verification.** Re-run my exercise: strip `needs:` and the `if:` from `github-release`, add a
decoy job carrying them, and confirm the test now **fails**. Quote the message. Revert, and confirm
`git diff .github/workflows/release.yml` is empty. **No test function is added**; the count stays
351.

## 2. Render the cleared-names list from the constant (review 130 §3)

**File:** `xtask/src/checks/util.rs`.

`cargo_in_declared_env`'s policy line spells the five names in a format string
(`util.rs:88-96`) while `CLEARED_BUILD_CONFIG_VARS` (`util.rs:39-45`) holds them. **They agree
today — I checked character by character — but a sixth name added to the const would not reach the
message, and the gate would print a policy it does not implement.** Two renderings of one list is
the defect RFC 051 removed by unifying `CRATE_README_PATHS` and RFC 053 avoided by sharing
`collect_md`.

**The correction.** Build the cleared-names part of the message from `CLEARED_BUILD_CONFIG_VARS`
with `join(", ")`, then append `, CARGO_PROFILE_*` — the prefix is not in the const and must stay
literal, because it is a prefix rather than a name. The `({} removed)` count and the `set {}` part
are unchanged.

**One test**: the rendered policy line contains every entry of `CLEARED_BUILD_CONFIG_VARS`. Assert
it over the const rather than over five literals, so adding a sixth name cannot pass.

**Verification.** `cargo xtask size-budget` → PASS, and **quote the policy line**; it must read the
same as it does today. If the message changes shape at all, say how.

## 3. Cite a prose section by title, not by line (review 135 §1)

**File:** `docs/src/documentation-convention.md`.

Three instances in two days: five citations into `docs/src/development.md` broke when one section
was inserted above them (review 135 §1), and RFC 056's handoff carried two more into
`doc_currency.rs` that RFC 054's slice had shifted by 44 lines.

**Add to `## 4. Workflow rule`**, as a second paragraph:

```markdown
**A citation into a prose document names the section, not the line.** A line number is correct
only until something is inserted above it, and this project has broken seven of them in two days
— five into `development.md` when one section moved, two into `doc_currency.rs` when a constant
shifted by forty-four lines. Cite `` `development.md`'s "An accepted slice is pushed" `` rather
than `development.md:482`. A **code** citation names the symbol, which `grep` finds and no
insertion moves; a line number is acceptable only alongside the revision it was read at, and only
where no symbol exists.
```

**And add one row to `## 5. What is checked and what is guidance`:**

```markdown
| A citation names a section or symbol, not a line | Review only — not enforced |
```

**No gate.** Seven sites across two days is not evidence for building one, and a gate over prose
citations would have to parse both ends of every reference.

## 4. `loeres-device`'s dependency on `loeres-backend-static` becomes optional (review 127 E2)

**File:** `crates/loeres-device/Cargo.toml`. **The owner accepted the patch position**: no public
API changes, and Cargo treats a transitive dependency as an implementation detail.

**Why.** `rustc 1.100`'s `cargo::unused_dependencies` lint fires inside the `no-std` gate's
`cargo build --target thumbv7em-none-eabihf -p loeres-device --no-default-features` step, because
the three `use loeres_backend_static::array::FixedVector` sites are all behind `owned-arrays`. A
warning inside a gate's output is where warnings go to be ignored.

**The change.** Current state, re-derived:

```toml
[features]
owned-arrays = ["loeres-backend-static/owned-arrays"]
…
[dependencies]
loeres-backend-static = { workspace = true }
```

becomes

```toml
[features]
owned-arrays = ["dep:loeres-backend-static", "loeres-backend-static/owned-arrays"]
…
[dependencies]
loeres-backend-static = { workspace = true, optional = true }
```

**The `dep:` entry is load-bearing and is the trap in this item.** An optional dependency that no
feature references with `dep:` gets an **implicit feature of the same name** — so omitting it would
add a public `loeres-device/loeres-backend-static` feature, which is new public surface in a patch.
`"loeres-backend-static/owned-arrays"` alone is *not* a `dep:` reference and does not suppress it.

**Measure it, do not trust the reasoning.** The feature set on `29b9816` is, from
`cargo metadata --format-version 1 --no-deps`:

```text
['constant-iteration', 'default', 'diagnostic-snapshot', 'owned-arrays', 'panic-gate']
```

**Five. Re-derive it before and after; it must be identical.** If a sixth appears, the `dep:`
entry is missing or misplaced — stop and report rather than deleting the extra by hand.

**The CHANGELOG entry must name who is affected**, in the form the `0.23.0` and `0.25.0` break
entries use: a caller who reached `loeres-backend-static` **through** `loeres-device` without
enabling `owned-arrays` must now depend on it directly. **Say plainly that this is a patch and
why** — no public API changes — so the position is on the record rather than inferred.

**Verification, in this order:** the feature-set diff above; `cargo xtask no-std` → PASS **with the
`unused dependency` warning gone** (quote the step's output, since the warning's absence is the
point); `cargo xtask feature-matrix` → PASS; `cargo xtask published-metadata` → PASS, which holds
the reserved-feature table and is the gate most likely to object to a feature-table edit.

## 5. The two Node 20 action pins (from the `0.25.0` tag run)

**File:** `.github/workflows/release.yml`. **Also check `ci.yml`, `msrv.yml` and `no-std.yml`** for
the same two actions and update them in the same commit — the deprecation is not specific to the
release workflow, and leaving three files behind would be the half-fix pattern.

GitHub annotated the `0.25.0` tag run:

```text
Node.js 20 is deprecated. The following actions target Node.js 20 but are being forced to run on
Node.js 24: actions/checkout@34e114876b0b11c390a56381ad16ebd13914f8d5,
actions/upload-artifact@ea165f8d65b6e75b540449e92b4886f43607fa02
```

**Target versions, from the upstream tag lists on 2026-11-30:** `actions/checkout` **v7.0.1**,
`actions/upload-artifact` **v7.0.2**.

**I am giving you no SHAs.** Obtain each from upstream and **verify it resolves to the tag you name
in the comment**, two ways, as you did for `download-artifact@v8.0.2` — that verification is
RFC 046's discipline applied to an action. Record both queries in your request.

**Verify the inputs still exist, and say so.** This is the real risk and it would surface at a tag,
which is the worst place:

- `upload-artifact`'s step passes `name`, `path`, `if-no-files-found: error` and
  **`include-hidden-files: true`**. The evidence bundle lives under `.git-exclude/`, a **hidden**
  directory — if v7 renamed that input or changed its default, the upload would carry nothing.
  `if-no-files-found: error` is the backstop, but confirm the input by reading v7's own
  `action.yml` rather than relying on it.
- `checkout`'s step passes `fetch-depth: 0`.
- **`download-artifact@v8` must still read a v7 upload.** v8's README frames its compatibility as
  `v4+` and refers to `upload-artifact@v4+` artifacts, so v7 is inside that family — **confirm it
  from v8's own README rather than from this sentence**, because this is the one cross-version
  coupling in the file.

**Then update the pinned-action count's comment** in `release_gate.rs`'s workflow test if the names
it enumerates change; the count itself stays 5.

## 6. Verification for the batch

1. **Per item**, the checks named in §1-§5, quoted.
2. `cargo xtask check` → **PASS, 20 gates**, once, at the end — or cited from `release-gate`'s
   `architecture` label per the CPU-budget convention. **Say what you capped at.**
3. `cargo xtask release-gate --intended-tag 0.25.1` → PASS, once, at the end, capped.
4. **Five commits, one per item**, each message naming its item.
5. The review request at `.git-exclude/review-request/release-0.25.1-batch/REVIEW_REQUEST.md`,
   with item 4's feature-set diff and item 5's two SHA verifications quoted in full.

**Not yours:** moving RFC 056 to `rfcs/done/`; its Status line naming Amendment 1; the apex
`Implemented scope` field; the release table; any tag; any push beyond the accepted slice;
publication; and the first real GitHub Release.
