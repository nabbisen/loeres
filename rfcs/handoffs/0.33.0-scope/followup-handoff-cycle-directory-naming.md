# Follow-up handoff — the cycle directory names the version being developed

**Architect, 2026-12-23.** Derived at `7d69378`. One slice, **S1**, **atomic — it does not split**.
Nothing under `crates/` is in scope.

## 1. The defect

**The directory in which `0.33` is developed is named after `0.32.2`.** `post-<released>-scope` names
the release that just shipped, so every handoff issued this cycle points the development team at a
path naming the previous version, and anyone looking for `0.33`'s scope, RFCs and handoffs looks for
`0.33`. **The owner identified this and authorized the rename.**

The architect's defence of the old form — that the predecessor is a fact and the successor a
prediction — was refused by the architect's own Decision 0.4, which keeps `0.33.0` declared in
`Cargo.toml`, the seven apex blocks, the eight lockfiles and the `CHANGELOG.md` heading. A number
good enough for all of those is good enough for the directory.

**Amendment, same day — §1's statement of the defect is too weak.** The owner's objection is not
that the name points the wrong way. It is that **`post-0.32.2` does not denote a cycle at all**:
`0.33.0`, `0.34.0` and `1.0.0` are all "after `0.32.2`", so the name is an open-ended direction where
an identifier is required, and it picks out this cycle only by the accident that no later one exists
yet. **That is why the repair is a name that designates, not merely one that points forward** -- and
why the eight historical directories can be left alone: they denote by the same accident, and nothing
further will be filed under them. The architect arrived at the right rename on the weaker reason,
the third time this cycle a correct conclusion has rested on inadequate grounds.

## 2. The rename, and the invariant that replaces the old comparison

`rfcs/handoffs/post-0.32.2-scope/` becomes **`rfcs/handoffs/0.33.0-scope/`**, by `git mv`, so history
follows the files.

**`development.md` assigns creation of the scope directory to the architect. This slice's `git mv` is
authorized as part of it** — renaming an existing directory to the new form is mechanical, and
creating the *next* one remains architect work.

Today `stale_scope_directory_finding` fails when the directory names a version **older than** the
newest released one — an awkward test that exists only because the name points backwards. **The new
invariant is that the directory names a version strictly greater than the newest released version**,
which is exactly the rule `check_apex_currency` already applies to the apex blocks: one proven
pattern instead of two. The comparison moves from `dir_triple < released_triple` to
`dir_triple <= released_triple`, and the finding's wording must say what is now required rather than
what was forbidden.

**A tighter invariant was considered and rejected: asserting the directory equals the workspace
version in `Cargo.toml`.** It would catch more, but under Decision 0.4's Option A that number is
provisional until the cut, so a declared version that changed would force a mid-cycle rename. Do not
implement it; if you think the trade is wrong, say so in the review request rather than switch.

## 3. The cascade — this is why the slice is atomic

The directory name **is** the cycle identifier. `newest_post_scope_dir` strips `post-` and `-scope`
and builds ``cycle = format!("post-`{dir_version}`")``, which
`check_deferral_register_confirmed_this_cycle` requires every `Confirmed` cell to carry. So:

- **The cycle string drops its prefix**: `` post-`0.32.2` `` becomes `` `0.33.0` ``. It cannot keep
  `post-`, which would now read as *after* a version that has not shipped. **The cycle identifier is
  unambiguous by construction** — the invariant in §2 guarantees it names an unreleased version, so a
  `Confirmed` cell can never be mistaken for a reference to a release.
- **Fifteen cells in `rfcs/deferral-register.md`** carry `` post-`0.32.2` `` and must become
  `` `0.33.0` ``. This is a mechanical substitution and **the only register edit in scope** — do not
  touch a row's command, its expected value, or its `Confirmed` semantics.
- Rename `newest_post_scope_dir` itself; its name states the retired form.

**Nothing may land between the rename and the gate change.** With the old parse and the new directory
the gate finds no cycle directory at all; with the new parse and the old directory, likewise. One
commit.

## 4. Sequencing against the slice already issued

`followup-handoff-register-closure-checks.md` also edits `rfcs/deferral-register.md`. **Do this slice
first.** It touches only the `Confirmed` column; that one reads the rows' stated values. Taken in the
other order the closure-check slice is written against cells this slice then rewrites.

## 5. Also updated, because each names the old form

- `docs/src/development.md` — the procedure text fixing `post-<new-version>-scope`. **Add one
  sentence recording that the form changed and when**, so a reader meeting an old path in a frozen
  document knows where it went.
- `xtask/src/checks/release_gate.rs` — the doc comment citing
  `post-0.32.2-scope/scope-and-decision-points.md`.
- `xtask/src/checks/doc_currency.rs` — the live-document test asserting the real scope file exists,
  which hardcodes the old path. **This is the coupling review 208 §4.2 predicted would need moving;
  it is being paid now rather than deferred again.**
- The tests for `stale_scope_directory_finding`, whose fixtures encode the old comparison.

**Two frozen documents keep the old path and are not to be edited** — `rfcs/accepted/075-…md` and
`rfcs/handoffs/release-0.32.2/cut-plan.md`. Both name it as backticked prose rather than a link, so
`link-audit` is unaffected, and both describe what was true when written. This project records a
superseded citation rather than rewriting a frozen record; §5's sentence in `development.md` is what
makes them followable.

## 6. Proofs

1. **The rename is a rename.** `git log --follow` reaches the pre-rename history for at least one
   file in the directory, so the move did not discard it.
2. `cargo xtask check` real exit **0** after the slice, with the gate reporting the cycle directory it
   found — name it in the review request.
3. **Three real-gate mutations**, each asserted applied, restored, and confirmed byte-identical by
   `sha256sum`:
   - directory renamed to `0.32.2-scope` (**equal** to the newest released version) → real exit **1**.
     This is the case the old `<` comparison would have passed and the new `<=` must catch; it is the
     whole point of the flip, so prove it rather than infer it.
   - directory renamed to `0.32.1-scope` (older) → real exit **1**.
   - one `Confirmed` cell left at `` post-`0.32.2` `` → real exit **1**, naming that row.
4. `cargo test --workspace --all-features`, `cargo fmt --all -- --check`, and
   `cargo clippy --workspace --all-targets --all-features -- -D warnings`, each real exit **0**.

## 7. Out of scope

- **The eight historical `post-*-scope` directories.** They name cycles that ended; renaming them
  would break citations in frozen records for no benefit. **The convention changes going forward.**
- `crates/`, RFC 075 §4.1, the cut-trigger marker and its predicate, and Decision 0.4's artifacts —
  the changelog entry, the manifest version, the apex blocks, the lockfiles.
