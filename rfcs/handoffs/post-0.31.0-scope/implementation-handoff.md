# Implementation handoff — three small slices the cycle authorized

**Architect handoff, 2026-12-15.** Three independent slices, one commit each, **no version bump**.
Governing record: `rfcs/handoffs/post-0.31.0-scope/scope-and-decision-points.md` §6 and §8.1.

**Authorization chain, so you do not have to reconstruct it.** §8 decision 1 authorized §6 on
2026-12-15 ("Yes."): C1 as an RFC — that is RFC 072 and its own handoff, not this one — with **C3**
and **C4's first half** as small slices. **C5** was authorized on 2026-12-15 ("Yes. Authorized.")
after `docs/src/verification.md` was found making a false claim about a gate; §8.1 records it.
Nothing here needs a further word from the owner.

**Where each slice grew past what the authorization named, this document says so.** Two of the
three did, both because executing them measured something the scope document had not. Those
paragraphs are headed **Wider than authorized** and state the cost; nothing is absorbed silently.

**Scope.** `xtask/src/checks/` (`doc_currency.rs`, `check_rfcs.rs`, `release_gate.rs`),
`rfcs/accepted/047-the-state-worth-aiming-at.md`, `rfcs/README.md`, `docs/src/verification.md` and
`CHANGELOG.md`'s `0.31.1` entry. **RFC 047 property F: no crate under `crates/` is touched at all.**
If a slice here makes you open a file under `crates/`, stop and say which.

**Order, and why.** RFC 072 S1 is the cycle's substance and outranks all three of these by
Consequence 1 — a user meets its defect by typing a command. Do S1 first. These three fit between
S1's review and S2, and they are independent of each other, so they can be reviewed in one round
even though they are three commits.

## 1. Pre-measured facts

Measured 2026-12-15 at `e081db4`. **Do not trust this table at execution time.**

| fact | value |
| --- | --- |
| the confirmation gate | `check_deferral_register_confirmed_this_cycle`, `xtask/src/checks/doc_currency.rs:1376-1433` |
| what it keys on | the version-sorted newest `rfcs/handoffs/post-<version>-scope/` directory, and that directory's `scope-and-decision-points.md` |
| the newest-published helper | `newest_published_version`, `:2949-2968` — filters released **and** `is_published`; **this is not the helper slice A needs** |
| the released-status reader | `parse_changelog_release_status`, used by that helper; `changelog_heading_versions` supplies the candidate list |
| the register | `rfcs/deferral-register.md`, **14** rows after D16's retirement, every `Confirmed` cell ``post-`0.31.0` `` |
| RFC 047's amendment headings | `## 0.1 Amendment 1 (2026-12-04)`, `## 0.2 Amendment 2 (2026-12-05)`, `## 0.3 Amendment 3 (2026-12-14)` |
| RFC 047's Status line | `**Status.** Accepted (design frozen 2026-10-29)` — names **none** of the three |
| its index Notes cell | names Amendment **1** only |
| the duplicated paragraph | `A front door checks both` at `rfcs/accepted/047-…:97` (inside A3.1) and `:180` (inside §2.2), plus `rfcs/done/071-…` §7.3.1 — **three copies, two files** |
| the amendment/Status gate | `check_done_rfc_amendments_are_named_by_status`, `xtask/src/checks/check_rfcs.rs:187-204`; `unaccounted_amendments` (`:212`) is already generic over the source — only the caller filters to `done` |
| the gate runner | `run_developer_named`, `xtask/src/checks/release_gate.rs:187-235`; the `results` array at `:189-227` holds `(name, GateKind, run())` and **evaluates every gate as it is built** |
| `GateKind` | `:600-614`, private to that module; `status()` renders `pass` / `FAIL` / `advisory baseline reported` |
| the chapter's table | `docs/src/verification.md` — **21** rows as of `e081db4`, in the runner's order, measured equal as ordered sequences |
| sibling imports | `doc_currency.rs:19-23` already imports from `check_rfcs`, `conformance`, `link_audit`, `published_identity` and `published_metadata` |
| the gate count | **21**, and it stays 21 in all three slices |
| the version | **`0.31.1`, already on `main`** |

## 2. Slice A — the register's cycle key cannot advance on memory alone

**The defect.** `check_deferral_register_confirmed_this_cycle` takes the newest `post-*-scope`
directory as its yardstick and compares the register against *that*. Nothing checks the yardstick.
The `0.31.0` cycle put its scope document at `rfcs/handoffs/release-0.31.0/`, so the newest
`post-*-scope` directory stood at `post-0.30.2-scope` for a full cycle while every row read
``post-`0.30.2` `` and the gate agreed. **Its failure mode is to report that everything is
current.**

**The change.** After the directory scan picks `newest`, compare its version triple against the
newest version in `CHANGELOG.md` whose release status is `released`. If the directory's version is
**older**, that is a finding: the register's confirmation claim is stale by construction.

**Use the released-only chain, not `newest_published_version`.** This is the one trap in the slice
and the scope document's own §3.3 got it wrong before it was corrected in place:
`newest_published_version` filters by `is_published` as well, so it returns the newest **published**
version. A release that is distributed but not published would hand this check an older yardstick —
which is the failure it exists to catch, re-introduced one level down. Build the comparison from
`changelog_heading_versions` filtered on `parse_changelog_release_status(..) == "released"`, and if
you extract that as a helper beside `newest_published_version`, its doc comment must say which of
the two words it means and why they are not interchangeable.

**What the finding must say.** Both versions and both sources, in the project's finding style:
which directory was used, which released version it is behind, and that the register's `Confirmed`
column therefore attests to a cycle that is not the current one.

**Equal is pass, newer is pass.** A directory naming a version *newer* than the newest released one
is the normal state between a scope document and the release it precedes. Only *older* is a
finding, and a test must pin all three cases separately.

## 3. Slice B — RFC 047 stops holding the same paragraph twice

**The authorized half.** `A3.1 The paragraph, verbatim` repeats §2.2's new paragraph word for word.
A3.1 instead **cites** it: §2.2 for the live text and `rfcs/done/071-a-door-that-refuses-what-it-
cannot-solve.md` §7.3.1 for the authorized text. Copies go **3 → 2**, and the two that remain are
in different roles — one live and normative, one frozen and historical — rather than two copies of
one thing in one file.

**This is an in-place amendment, so it costs Amendment 4.** RFC 047 is `rfcs/accepted/`, and RFC 000
requires a numbered dated `## 0.N Amendment` section recording defect, change and reason, with the
Status line naming it and saying whether implementation of the amended provisions is authorized.
**Say the cost plainly in the amendment's own reason**: the file loses about six lines of duplicate
and gains about eight of record, so P1's gain is not in the line count. It is that normative text
held twice can drift, and nothing asserts the copies agree; the record is paid once and the drift
risk is permanent.

**Do not assert the two remaining copies against each other.** RFC 071 is frozen; §2.2 may be
amended again, and then the two *should* differ. A gate equating them would forbid a legitimate
future amendment. State that non-claim in A4's scope paragraph rather than leaving a reader to
wonder why nothing holds it.

### 3.1 Wider than authorized — and the reason is in RFC 000

**Measured, and not known when C4 was ranked: RFC 047's Status line names none of its three
amendments.** RFC 000's in-place-amendment condition 3 requires that it name each one. The gate
that would catch this, `check_done_rfc_amendments_are_named_by_status`, filters to `rfcs/done/`, so
it does not look at the folder where in-place amendment is actually *allowed*. The index Notes cell
names Amendment 1 only, while the file carries three.

So this slice also:

1. **brings RFC 047's Status line into compliance** — Amendments 1-4 named, each with whether
   implementation of its amended provisions is authorized, in the style
   `rfcs/accepted/069-…` and `070-…` already use;
2. **updates that RFC's `rfcs/README.md` Notes cell** to record Amendments 2, 3 and 4; and
3. **extends `check_done_rfc_amendments_are_named_by_status` to `accepted/`**, so the condition is
   gated where RFC 000 states it. `unaccounted_amendments` is already generic over the source; the
   caller's `folder == "done"` filter is what narrows it. Rename the function if the name becomes
   wrong — it will.

**Do this one in the right order**, or the gate you add fails on the tree you have not fixed yet:
amendment and Status line first, then the gate extension, in the same commit. Run the extended gate
against **every** `accepted/` RFC before you claim it clean: 047, 069, 070 and 072 all carry
amendments.

## 4. Slice C — the chapter's gate table is asserted against the runner

**The defect this closes.** On 2026-12-15 that table said `check-public-api` asserts *"the public
surface matches its recorded shape"* — there is no recorded shape — and listed **19** of the **21**
gates the aggregate runs. Both are repaired in `e081db4`. **Nothing asserts the repair**, which is
why it drifted in the first place: property **B** says a claim a user can read is asserted by a
gate, and property **G** applies that to this project's own documents.

**The mechanism: one source for the gate names, not two.** Restructure `release_gate.rs`'s
`results` array into a table the module owns — `(name, GateKind, fn() -> bool)` — and have
`run_developer_named` iterate it. Export the names (`pub(crate)`) for `doc_currency` to read, the
way it already reads `PUBLISHED_CRATES` from `published_metadata`. `GateKind` can stay private;
only the names cross the module boundary.

**Why not a second constant plus a test that compares it to the array.** That is a hand-maintained
inventory checked by a test, which is the shape `rfcs/deferral-register.md` D6 already records this
project's view of, and P4 asks for the mechanism that is right rather than the one that passes. If
the table turns out to need something the array cannot express, **report the obstacle**; do not
quietly fall back.

**Three things the restructure must not change**, and a test or a measured run must show each:

1. **every gate still runs even when an earlier one fails** — the array is eager today, so there is
   no short-circuit to lose, and a `?` or an `all()` that stops early would hide gates;
2. **the order of the gates' own output and of the summary lines is unchanged** — 21 lines, same
   sequence;
3. **`size-budget` still renders as `advisory baseline reported`**, not as `pass`.

**The new `doc-currency` finding** compares the chapter's table's gate-name column against the
exported list **as ordered sequences**, and **reports how many names it compared**. Equality of sets
is not enough: the chapter claims the runner's order, and a clean result from a scan that matched
zero rows is the failure RFC 063 paid for.

**Out of scope, deliberately:** the table's **Class** column. `target-profiles` reads
`Enforced (per profile class)`, so matching class cells needs a prefix rule, and a prefix rule is a
resemblance. Names and order only; say in the finding's doc comment that class is not asserted.

**Do not add a gate name to `release_gate.rs`'s list. The count stays 21** — this is a new finding
inside `doc-currency`, not a new gate.

## 4.1 Slice D — a gate line that blames the wrong thing (added 2026-12-16)

**Measured 2026-12-16**, while adding architect review 184's row to
`rfcs/review-evidence-index.md` before anything cited it. `cargo xtask check` printed, in order:

```
  NEAR-MISS (reported, not blocking): …/philosophy-test.md:134: …
  NEAR-MISS (reported, not blocking): …/scope-and-decision-points.md:306: …
  CITED COLUMN: row `184` is ticked as cited but no tracked document cites it
  …
[review-evidence] FAIL (2 near-miss)
```

**The summary line names the two findings it has just called "not blocking" and omits the one that
failed.** Once the handoff cited review 184, the same two near-misses printed under
`[review-evidence] PASS (2 near-miss)` — so the suffix is a count of something harmless and the
verdict is decided elsewhere, which is exactly what makes the `FAIL` line misleading. A maintainer
reads it and goes hunting a citation-grammar problem in two files that are fine.

**The work:** the suffix should report what decided the verdict. On failure, name the blocking
findings and their count; near-misses, if they are worth printing at all, belong where they already
are — in the body, labelled as they already are. Keep the near-miss lines; change the summary.

**Why it is here and not in a register row.** It is a maintainer-facing message, so Consequence 1
ranks it below anything a user meets by typing a command — but it is one line in `xtask`, and these
three slices are already in `xtask`'s check output. A deferral row for a one-line message that the
next person to add a review row will trip over again costs more to carry than to fix.

**The proof owed:** make the gate fail both ways — once with a blocking finding and no near-miss,
once with both — and show the summary line each time. A fix that only changes the wording when a
near-miss happens to be present has not been tested against the case that matters.

## 5. The version — there is no bump

All three slices fix, measure or document. No public API, no key, no flag, no exit status moves, so
`docs/src/development.md:400-407` makes this the patch already on `main`. `CHANGELOG.md:14` already
reads `## [0.31.1] — unreleased`. **Do not run the bump procedure.**

`CHANGELOG.md`'s `0.31.1` entry gains one short paragraph per slice. **Keep every line at or under
100 characters**: `rfcs/deferral-register.md` D12 controls that file's long-line count, its closure
check expects exactly **19**, and a longer line opens a row that is currently closed.

## 6. Proofs owed

Report these as asserted numbers, not prose. A clean result is not earned until the detector is
proved to fire.

1. **Slice A fires on a stale yardstick.** Build it in a scratch copy of the tree, not by renaming
   a tracked directory: with the newest scope directory older than the newest released version, one
   finding naming both versions. **Assert the mutation applied** before reading the result.
2. **Slice A passes on equal and on newer**, both reported, so the three cases are distinguishable.
3. **Slice A is clean on the real tree** — `post-0.31.0-scope` against released `0.31.0`.
4. **Slice B's extended gate fires on an `accepted/` RFC whose Status line omits an amendment**,
   proved on a copy, with the mutation asserted applied.
5. **Slice B's extended gate is clean across all four `accepted/` RFCs**, with the number of RFCs
   and the number of amendment headings examined reported beside the result.
6. **Copies of `A front door checks both` after slice B**: `grep -rc` over `rfcs/`, expected
   `rfcs/accepted/047-…` **1** and `rfcs/done/071-…` **1**.
7. **Slice C's finding fires** on a copy of the chapter with one gate row removed and on a copy with
   two rows transposed — **order matters, so prove the order check separately from the membership
   check**.
8. **Slice C is clean on the real chapter**, with the number of names compared reported.
9. **The summary is unchanged by slice C's restructure**: the 21 summary lines before and after,
   diffed, with the diff's line count reported as `0`.
10. **`cargo xtask check`** real exit status, 21 lines, PASS/FAIL counts by uppercase match, after
    each slice.
11. **`cargo test --workspace --all-features`** passed and failed counts; **`cargo fmt --all
    --check`** and **`cargo clippy --workspace --all-features --all-targets -- -D warnings`** real
    exit statuses.
12. **Property F**: the count of changed files under `crates/` must be **`0`**.
13. **No version moved**: `Cargo.toml`, the eight lockfiles, the seven apex `This tree` fields and
    `CHANGELOG.md:14` all still read `0.31.1`.
14. **`CHANGELOG.md`'s long-line count is still 19**: `awk '!/^\|/ && length($0)>100' CHANGELOG.md
    | wc -l`.

**Every exit status you report is a real one** — not one printed by a step inside a pipe, since
`$?` after a pipeline is the last command's. And `grep -c` exits `1` when the count is `0`, which
silently breaks an `&&` chain; this project has lost measurements to both.

## 7. What is not in these slices

**Not RFC 058's forwarded PSD sentence.** The scope document's §3.4 declines it with its reason on
the record: a seventh amendment to a frozen RFC whose content is a pointer is governance ceremony
for a cross-reference. Declining is a decision, not a deferral, and no register row is owed.

**Not the Class column, not a new gate, not a register row.** Whether any of these slices owes a row
is the architect's judgement at review.

**No tag and no publication.** Creating a tag is the architect's and the owner's, never the
implementer's (`docs/src/development.md:574`); publishing is authorized separately and is not run by
the development team (`:238-242`).
