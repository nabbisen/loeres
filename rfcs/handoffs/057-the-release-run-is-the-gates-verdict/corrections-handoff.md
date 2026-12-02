# RFC 057 — corrections handoff (C1, C2)

**Author tier.** `architect`. **Date:** 2026-12-02.
**Governing text.** `rfcs/accepted/057-the-release-run-is-the-gates-verdict.md`; architect review
139, which is the measurement.
**Base.** `24ba6df` — your implementation commit, local and unpushed.
**Verdict it answers.** No-Go on `24ba6df` as it stands; **Go once C1 and C2 land**. Nothing else
in the slice is in question: the Rust is as specified, the ten mutation proofs are real and
individually evidenced, and the two errors you found in my handoff are both genuine and were
reported in the right place.

**One of these two corrections is mine, not yours.** C1 fixes an assertion I specified with a
message that claims more than the predicate holds. C2 is the one deviation in your work.

## C1 — the negative that does not hold what it says (architect review 139 F2)

In `xtask/src/checks/release_gate.rs`, inside
`release_workflow_and_its_pinned_tool_table_match_what_was_reviewed`, replace the third of the
three negatives — the one reading `!source.contains("contents: write")` — with:

```rust
        assert!(
            !source.contains(": write"),
            "RFC 057 S1: `release.yml` must grant write access nowhere, at any level and in no \
             form — neither `contents: write` nor `permissions: write-all`, which grants it \
             without naming it. The twenty-gate workflow reads the tree and writes nothing \
             outward (RFC 056 §3.2, made structural by RFC 057 S1)"
        );
```

**Why.** Measured on your tree: adding `permissions: write-all` to the `release-gate` job passes
**both** tests (rc 0 and rc 0). So the twenty-gate job could regain full write access without
failing anything — the outcome RFC 056 §3.2 split the jobs to prevent. `permissions: write-all`
contains the substring `: write`, so one predicate closes both forms. Confirmed before asking
for it: `grep -c ': write' .github/workflows/release.yml` → **0** today, so the assertion passes
on the real file.

**Mutation proofs required — two, not one:**

1. Add `permissions: write-all` to the `release-gate` job → this assertion must now **fail**,
   with the message above. (Under `24ba6df` it passes; that is the hole.)
2. Add `permissions:\n      contents: write` to the `release-gate` job → must also fail on this
   same assertion.

And confirm the kept positive still holds: `permissions:\n  contents: read` must still be present
in `release.yml` and still asserted. Snapshot, revert, and verify the revert byte-identically,
exactly as you did for the ten.

## C2 — `GH_REPO` sits above the comment that explains it (architect review 139 F1)

In `.github/workflows/release-page.yml`, move `GH_REPO: ${{ github.repository }}` back **below**
its five-line explanatory comment. The order in the handoff's block, which is the text:

```yaml
        env:
          GH_TOKEN: ${{ secrets.GITHUB_TOKEN }}
          # RFC 057 S2. `gh` resolves its target repository from git remotes,
          # and this job deliberately never checks the repository out — it
          # holds the notes file and nothing else. Without this, every
          # `gh release` call fails with `fatal: not a git repository`, which
          # is exactly how `0.25.1`'s page failed.
          GH_REPO: ${{ github.repository }}
          # The triggering run's ref_name: a tag name for a tag push
          # (RFC 057 A1.2). `GITHUB_REF_NAME` here would be the default branch.
          TAG: ${{ github.event.workflow_run.head_branch }}
```

**Why.** As committed, the five-line comment sits directly above `TAG:`, so a reader meets an
explanation of `gh`'s repository resolution attached to the key that carries the tag name. YAML
semantics are identical and the assertion passes either way — which is the point: a comment
explaining the wrong key is exactly the class no gate holds, and RFC 047 property **D** does not
stop at prose a user sees.

**Verification:** `diff` the file against the handoff's `release-page.yml` block. It must be
empty. No test change, and no mutation proof — there is no assertion to exercise.

## What not to change

- **Do not fix `REQUIRED_FILES`** (review 139 F3). That the constant is held by nothing, and that
  it omits `.github/workflows/no-std.yml`, is one defect wanting one slice of its own. Your §2.2
  found the same shape from the other end and stopped where the handoff said to stop; keep
  stopping there.
- **Do not adjust the handoff's arithmetic.** 68 lines is correct and 66 was my error; the file
  stays at 68.
- **Do not touch `CHANGELOG.md`.** No `## [0.25.2] — unreleased` heading exists yet, and the
  commit that creates it is not yours.
- **Do not re-run the ten proofs.** They are accepted.

## Verification and report

The two commands the first handoff named, capped and gated on exit status:

```sh
cargo xtask check
cargo +stable xtask release-gate
```

Report: the amended commit or the two follow-up commits; C1's two mutation proofs with the
message observed for each; C2's empty `diff` against the handoff block; both exit statuses; and
the uncompressed-tar anchor, never the archive bytes.

**Then push.** `main` is at `cc2396f` and your work is still local; the push is yours on
acceptance, per `docs/src/development.md`. A tag is not.
