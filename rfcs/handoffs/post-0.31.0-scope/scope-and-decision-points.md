# The cycle after `0.31.0`, scoped against the project's philosophy

**Status.** Architect scope, 2026-12-15, written on the owner's instruction: *"Scope 0.32 carefully
with my fundamental philosophy kept in mind."* Measured against `c232d38`, with `0.31.0` released,
published and verified from the registry.

**Nothing in this file authorizes work.** Its output is a ranked candidate list, a recommended
release shape, a version recommendation with the measurement that decides it, and the decisions
that belong to the owner. The philosophy is used as the test, verbatim from
`rfcs/handoffs/post-0.28.0-carry-forward/philosophy-test.md` §1 — P1 clean, P2 safe and secure,
P3 robust, P4 sophisticated design, P5 APIs and UI/UX such that users are not confused or misled;
Consequence 1, P5 ranks by reach; Consequence 2, P1 and P5 collide on disclaimers.

## 0. Where this file lives, and the defect that decided it

This document is at `rfcs/handoffs/post-0.31.0-scope/`, not `rfcs/handoffs/release-0.32.0/`, and
the reason is a defect found while running the register's own closure checks.

`check_deferral_register_confirmed_this_cycle` (`xtask/src/checks/doc_currency.rs:1376`) derives
"the newest scope document" by scanning `rfcs/handoffs/` for directories matching
`post-<version>-scope`, version-sorting them, and requiring every register row's `Confirmed` cell
to equal ``post-`<that version>` ``. **The `0.31.0` scope document was written at
`rfcs/handoffs/release-0.31.0/scope-and-decision-points.md`**, which that scan does not match. So
after a full release cycle the gate's newest scope document was still `post-0.30.2-scope`, every
row still read `Confirmed: post-`0.30.2``, and the gate agreed — correctly, by its own rule, and
wrongly as a statement about when the rows were last re-read.

Measured: `ls -d rfcs/handoffs/post-*-scope | sort -V | tail -1` returns
`rfcs/handoffs/post-0.30.2-scope`, while `rfcs/handoffs/release-0.31.0/scope-and-decision-points.md`
exists and is 549 lines. The `0.31.0` cycle did re-read the rows — D16 was born in that document —
and the register could not say so.

**The consequence is rule 5's escalation clock.** Rule 5 escalates a row whose `Confirmed` is two
or more cycles stale. The clock is measured against a directory name that a person must remember
to choose. Naming this document's directory `post-0.31.0-scope` re-advances it, which is the
remedy for today and exactly the kind of remedy P3 objects to: *it holds because I remembered*.
Carried as **C3** below rather than fixed silently here.

## 1. The position, measured 2026-12-15 at `c232d38`

| fact | value |
|---|---|
| newest released and published version | `0.31.0`, tagged and distributed 2026-12-15, six crates on crates.io, `yanked=false` on all six |
| `main`'s placeholder | `0.31.1` |
| gates | 21, `cargo xtask check` real exit `0`, two baseline near-misses (D13) |
| RFCs in `rfcs/done/` | 69 |
| RFCs accepted and not implemented | RFC 047 (the destination document), RFC 069 (§4 items 3-4 discharged by RFC 070 §1 and S1), RFC 070 (S2 and S3, both unauthorized and gated on D1's event) |
| phases | I-IV `shipped`; V and VI `deferred`, each with a live `event:` trigger |
| register rows | 15, every closure check re-run below in §7, none closed |

**The destination sequence has no scheduled work left.** Every phase is either `shipped` or waiting
on an `event:` that is someone else's to cause — a packager asking for a binary (D1), an auditor
asking to run our gates (D2), a consumer asking for the extended corpus (D3). That is the correct
state and it is also why this cycle's substance cannot come from the sequence. It has to come from
defects, and the only enumeration source that produces defects at a user's reach is the fifth one.

## 2. The five enumeration sources, all run

1. **RFC 047's properties A-G.** C1 lands on **A** and **D**: Phase III says the door *"refuses by
   name what it does not accept"*, and for six reachable cases the name it gives is an error code.
   C4 lands on **G**.
2. **The phases.** §1. Nothing scheduled; both deferred phases event-gated and confirmed in §7.
3. **The register.** 15 rows, every closure check run, §7. One row's trigger fires this cycle: D16.
   **14 rows as of 2026-12-15**, when §8 decision 2 retired D16.
4. **A search of tracked documents for items forwarded to a future scope.** `grep -rniE 'a (later|
   future) (scope|slice|cycle|release)|candidate for a later|recorded for a later'` over `rfcs/`,
   `docs/`, `README.md`, `ROADMAP.md` and `CHANGELOG.md` returns hits in 12 files. Three are the
   register and this document's predecessors; one — `rfcs/done/058:929-930` — is a forward whose
   item `0.31.0` closed, and it is C4's second half. The rest are shape notes, not work.
5. **Run the product as a stranger would.** The installed `0.31.0` binary from crates.io, over
   the **15** problem files written for this pass, plus the five carried from `0.31.0` and re-run.
   It produced C1, and C1 is the whole of this cycle's user-facing substance.

## 3. Candidates

### 3.1 C1 — six different mistakes, one machine token

**Measured through the installed binary**, `cargo install loeres-cli --version 0.31.0` into an
isolated root, each run without a pipe:

| file a newcomer could write | what the door prints | status |
|---|---|---|
| `lower = [1,1]`, `upper = [-1,-1]` (bounds transposed) | `loeres: refused (an out-of-scope file): invalid_input` | `3` |
| `[config] tolerance = 0.0` | `loeres: refused (an out-of-scope file): invalid_input` | `3` |
| `[config] tolerance = -1.0` | `loeres: refused (an out-of-scope file): invalid_input` | `3` |
| `[config] max_iterations = 0` | `loeres: refused (an out-of-scope file): invalid_input` | `3` |
| `[config] step_scale = 0.0` | `loeres: refused (an out-of-scope file): invalid_input` | `3` |
| `[config] step_scale = -0.5` | `loeres: refused (an out-of-scope file): invalid_input` | `3` |

**Six distinct mistakes, one byte-identical line.** The lines were compared, not eyeballed: each of
the six greps `invalid_input` exactly once and the six outputs are the same string.

Two further tokens are reachable the same way: `invalid_dimension` from empty arrays (status `3`)
and `non_finite_input` from `quadratic_diag = [1.0, nan]` (status `4`).

**The token is documented nowhere.** `grep -rn 'invalid_input'` over `docs/`, `README.md` and the
crate READMEs returns **0** hits. `error_code_to_str` (`crates/loeres/src/error.rs:100`) describes
itself as *"intended for host-side logging and diagnostics"* — a library contract for a program,
printed to a person by `crates/loeres-cli/src/lib.rs:101-104` when `refusal.detail` is `None`.

**Four of the six are `[config]` values whose admissible range the chapter does not state.**
`docs/src/cli.md` §4 gives a defaults table — `max_iterations` `5000`, `tolerance` `1e-10`,
`step_scale` computed — and says nothing about which values are rejected. So a user who reads the
chapter cannot predict any of the four refusals, and after meeting one has nowhere to look.

**The contrast is inside one program, and `0.31.0` widened it.** The same binary, on the same tree:

- status `1`, infeasible polyhedron: *"the outer loop did not stabilize within
  `[config].max_iterations` = 5000 and `[config].tolerance` = 1e-10 (1 iteration(s) executed);
  `[config].projection_max_sweeps` = 100000 was reached on 1 projection step(s); the terminal
  violation 5e0 exceeds `[config].projection_tolerance` = 1e-10"*.
- status `3`, after RFC 071: a full sentence naming the class, the commonest cause, and for
  asymmetry the offending `(row, col)`.
- status `3`, bounds transposed: `invalid_input`.

**Why documentation is not the remedy (Consequence 2).** The available cheap fix is a chapter
section mapping `invalid_input` to its six causes. That is prose telling a reader how to decode a
message the program could have written correctly — the documentation analogue of
`#[allow(dead_code)]`. The chapter already promises, at `docs/src/cli.md:63`, that *"an unknown key
is refused, **by name**"*; that promise is kept for keys and broken for values.

**The design question, and why it is harder than RFC 071's.** RFC 071 could repair its two cases by
*calling predicates the library already owned* — `require_symmetric` and
`require_positive_semidefinite`. **No such predicate exists for any of these six.**
`crates/loeres/src/validation.rs:16-17` states it directly: *"Structural dimensions / bounds are
construction-owned and are not bits here."* `ValidationScope` has five dimensions and none of them
is bounds. The one public thing that does check two of the six —
`loeres_cluster::...::validate()`, `crates/loeres-cluster/src/model.rs:118` — returns the same
undifferentiated `SolverError::InvalidInput` for `max_iterations == 0` and for `tolerance <= 0`,
so calling it cannot name which. Three mechanisms, with their costs:

- **(a) The door validates before solving**, as RFC 071's seam does. The door would implement the
  four conditions itself. Risk: the door's copy and the kernel's condition can drift, and the
  ordering question is live — RFC 071 N4 already moved one file from status `4` to status `3` by
  adding a check ahead of the kernel's finiteness scan, which was pinned rather than reordered.
  **A status change makes this a minor.**
- **(b) The library gains finer errors or finer predicates.** The honest mechanism if the library's
  callers deserve the same thing the door's users get — and new public surface on `loeres`, which
  property **F** guards, plus a minor.
- **(c) The door diagnoses on the refusal path only.** When the solve returns `InvalidInput`, the
  door inspects the values it already parsed and names which condition holds, falling back to
  today's line if none does. The kernel still decides *whether* to refuse, so **no exit status can
  move**; no public API is added; and it follows `first_asymmetric_pair`'s own precedent, which
  `crates/loeres-cli/src/solve.rs:297` documents as running *"on the refusal path only"*.

**I recommend (c)**, and I recommend it on P4 rather than on cost: the kernel is the authority on
what is refusable and the door is the authority on how a person is told, and (c) is the only one of
the three that does not move that boundary. (a) duplicates the authority, (b) widens the library
for a door's problem.

**A trap (c) must settle.** `step_scale` is computed from `suggested_step_scale` when `[config]`
omits it. A diagnosis that blames `[config].step_scale` for a value the user never wrote would be a
new instance of the defect it is fixing. The slice must distinguish the two origins — the door
already prints which one applied, so the information is in hand.

**What a gate must hold.** `door_precondition_refusal_findings` is the precedent: every detail
string compared byte-for-byte against the chapter, with the comparison count printed so a clean
result is earned. Any new detail inherits that, and the chapter gains the admissible ranges for the
four `[config]` keys — which is property **B**, not disclosure.

### 3.2 C2 — D16, whose `release:` trigger fires on this document

D16 records that no gate knows which symbols a published crate exposes:
`xtask/src/checks/public_api.rs` is a token scan — `grep -c 'FORBIDDEN_PUBLIC_TOKENS'` returns
**2**, and no symbol-inventory constant exists beside it. Its trigger names this document and asks
for *"a design question with the pinned-tool cost costed rather than an implementation"*. Costed:

**The right mechanism needs a toolchain this project does not have.** `cargo public-api` and every
equivalent read **rustdoc JSON**. Measured on this tree, not recalled:

```
rustc 1.100.1 (20ddd0171 2026-11-25)
cargo rustdoc -p loeres -- -Z unstable-options --output-format json
  → real exit 101
  → note: for more information about Rust's stability policy, see
    <https://doc.rust-lang.org/book/appendix-07-nightly-rust.html#unstable-features>
```

`rust-toolchain.toml` pins `channel = "stable"`. So the right mechanism costs a **second toolchain
channel**, in a project whose identity rule is RFC 046 (`.github/actions/install-pinned-tool`
installs each tool by URL, byte count and SHA-256 — two tools today, `cargo-deny 0.20.2` and
`mdbook 0.5.4`) and which runs an MSRV gate on every push. That is a posture change, not a gate.

**The cheap mechanism is the one this project has already judged.** A hand-maintained inventory is
D6's exact shape — a constant a person edits, asserted against a document and not against the
compiler — and D6 exists because this project considers that shape worth tracking as a weakness.

**This is a decision, not a slice**, and it is the owner's because it is about the toolchain, not
about the code. §8 puts it as such.

### 3.3 C3 — the register's cycle key advances only if a person remembers

§0's finding. The gate keys on `rfcs/handoffs/post-<version>-scope/`, the `0.31.0` cycle used
`rfcs/handoffs/release-0.31.0/`, and the register's `Confirmed` column stood still for a cycle while
the gate reported it current.

**What would hold it without a person remembering.** The newest `post-*-scope` version compared
against the newest **released** version in `CHANGELOG.md`. If a release is recorded as released and
no scope directory names it or anything later, the register's confirmation claim is stale by
construction and the gate can say so.

**Corrected 2026-12-15, while designing the slice.** This paragraph named
`newest_published_version` as the helper that *"already derives"* that value. It does not: it
filters the released versions by `is_published` as well and returns the newest **published** one
(`xtask/src/checks/doc_currency.rs:2949-2968`), and the two differ whenever a release is
distributed but not published. Reusing it here would weaken the comparison to an older yardstick in
exactly the case this item exists to catch. They agree today — `0.31.0` is released and published —
which is why the citation read as true. The slice needs the released-only chain, which is
`changelog_heading_versions` filtered by `parse_changelog_release_status == "released"`; the
handoff carries the shape.

**Cost and reach, stated plainly.** Its reader is the architect. Consequence 1 ranks it below C1.
What argues for it anyway is that it is the control for every deferral in the project: when it
fails, it fails by reporting that everything is current. It is the one mechanism here whose failure
mode is silence.

### 3.4 C4 — duplicated and stale governance text, two instances, both measured

**N7, forwarded from architect review 180 §9.** The RFC 047 §2.2 normative paragraph exists in
**three** verbatim copies across **two** files — `grep -rc 'A front door checks both'` returns
`rfcs/accepted/047-…:2` and `rfcs/done/071-…:1`. All three agree today and nothing asserts they
will tomorrow. Property **G** turns property **B** on this project's own documents. The cheap
remedy review 180 named is still available: `A3.1` cites §2.2 instead of repeating it, which is
Amendment 1's own convention and is **removal** rather than suppression (P1).

**A forward that outlived its item.** `rfcs/done/058-a-format-that-can-state-the-class-we-claim.md`
lines 927-931 say *"a stranger can still receive a confident wrong answer from an indefinite `Q` …
the fix is a later slice rather than a correction to this one."* That later slice is RFC 071, which
shipped in `0.31.0`; neither document cites the other. A reader of RFC 058 today is told the door
does not check PSD, which is false of every published version from `0.31.0` on.

**I recommend fixing the first and declining the second**, and the second needs its reason on the
record rather than a register row. RFC 058 is frozen in `rfcs/done/` with six amendments; a seventh
whose content is a pointer would have to be named in its Status line
(`check_done_rfc_amendments_are_named_by_status`), which is governance ceremony for a cross-
reference. The sentence is in a section recording objections *at the design moment*, and reading a
frozen design document as current state is a mistake the `rfcs/README.md` index already guards by
naming each RFC's implementing release. Declining is a decision, not a deferral; no row is owed.

### 3.5 Not candidates, and why this page says so

- **Phase V (D1) and Phase VI (D2, D3).** All three triggers are `event:`, all three were re-run in
  §7, and nothing has occurred. Re-ranking a phase whose answer is already on the record is the
  behaviour rule 5 exists to stop. Not candidates.
- **RFC 070 S2 and S3.** Explicitly unauthorized by RFC 070 §7 item 3 and gated on the channel.
  §3 of that RFC states why a shape check for a block no release carries *"examines nothing"*. Not
  candidates, and not deferrals either — they are unauthorized design, which §6 of the register
  already excludes.
- **N8, review 180 §10** — the asymmetry refusal prints the actionable `(row, col)` after the
  general clause. One nit, one line, the same printer C1 touches. Fold it into C1's slice if C1 is
  authorized; it does not justify a cycle or a row of its own.

## 4. Ranking against the philosophy

| | reach | P1 | P3 | P4 | P5 | rank |
|---|---|---|---|---|---|---|
| **C1** refusals that name a code, not a cause | any user who mistypes a bound or a config value | the documentation-only fix is Consequence 2's disclaimer | a gate can hold each new detail, as RFC 071's does | the mechanism question is live and (c) answers it without moving the kernel/door boundary | **direct**: six mistakes, one message, token undocumented | **1** |
| **C3** the register's cycle key | the architect | — | **its failure mode is silence** | compares two things the tree already derives | — | **2** |
| **C2** D16, the symbol inventory | a maintainer; a consumer only if a symbol moves | the cheap mechanism is D6's shape | would hold what nothing holds | **the right mechanism costs a nightly channel** (measured, exit 101) | — | **3** |
| **C4** duplicated normative text | a maintainer editing a governance file | **removal, not suppression** | three copies, none gated | — | — | **4** |

**Consequence 1 decides the top of this list and it is not close.** C1 is met by typing a command;
everything else is met while editing the repository. C1 is also the only candidate that P5 reaches
at all.

**Consequence 2 decides C1's shape.** The cheapest fix for C1 is a chapter section decoding
`invalid_input`. That is the fix this project's philosophy specifically forbids, and saying so is
the reason C1 is a slice rather than a documentation errand.

**P4 decides C2's answer and C1's mechanism.** For C2 the right mechanism is measurably expensive
and the cheap one is a known weakness, which is why it goes to the owner as a decision. For C1,
mechanism (c) is right because it leaves the kernel the authority on refusal and the door the
authority on wording.

## 5. The version, and why the honest answer may not be `0.32.0`

The owner's instruction says *"scope 0.32"*. The convention at
`docs/src/development.md:400-448` says a slice that fixes, measures or documents takes the patch
already on `main`, and a slice that **adds** or **breaks a caller** takes a minor. The measurement,
not the framing, decides:

- **C1 under mechanism (c)** changes no exit status, adds no public API, and adds no key to the
  file format. The kernel still decides every refusal; the door only names it better. Under the
  convention that is the patch already on `main`: **`0.31.1`**.
- **C1 under mechanism (a) or (b)** moves at least one status or adds public surface. RFC 071 N4 is
  the precedent that (a) moves statuses, and (b) widens `loeres`. Either is **`0.32.0`**.
- **C3 and C4** are repository-facing and force nothing.
- **C2** forces nothing this cycle; a decision to adopt a nightly channel would be a minor in the
  release that carried it, not in this one.

**My recommendation is `0.31.1`, with mechanism (c)** — and I am stating the disagreement with the
instruction's framing rather than quietly numbering it `0.32.0`, because `0.31.0` taught this
project that the version follows the measurement. If the owner authorizes mechanism (a) or (b), or
adds anything that widens surface, the same work is `0.32.0` and I will cut it as one.

**A previous cycle's correction applies here.** At `0.30.3` the owner asked *"Is it really patch
release of semver? Seems bigger to me."* and was right — the scope then contained a user-visible
behaviour change. The test is not how much work the cycle holds but whether a caller's contract
moves. Under (c) it does not; under (a) it does.

## 6. Scope recommendation, and the schedule it implies

**Recommended scope, in order:**

1. **C1, mechanism (c)** — the door names which of the six conditions refused the file, diagnosed on
   the refusal path only. **Corrected 2026-12-15, RFC 072 §0.1:** six *files*, **four**
   conditions — zero and negative `tolerance` are one condition, and so are zero and negative
   `step_scale`. §3.1's "six distinct mistakes" is right about what a user types; this line
   turned a count of mistakes into a count of conditions. The scope is unchanged. The chapter
   gains the four `[config]` keys' admissible ranges; each new
   detail string gated byte-for-byte as RFC 071's two are; the `step_scale` origin trap settled;
   N8 folded in. **This is the cycle's substance.** An RFC, because it is a user-facing contract
   question with three candidate mechanisms and a status-ordering trap.
2. **C3** — the register's confirmation gate compares its newest `post-*-scope` directory against
   the newest released version. Small, and it protects the control document for every deferral.
3. **C4's first half** — RFC 047 `A3.1` cites §2.2 instead of repeating it. Two edits, P1.

**Declined with reasons on the record, no rows owed:** C4's second half (§3.4), Phase V, Phase VI,
RFC 070 S2 and S3 (§3.5).

**Brought to the owner as a decision, not scheduled:** C2 (§3.2, §8 item 2).

**The schedule.** C1 is one RFC with a design question the owner must settle before any slice is
written, so the cycle is: scope authorized → RFC drafted and frozen → S1 implemented and reviewed →
C3 and C4 in the same release as small slices → cut. C3 and C4 do not gate C1 and can land in any
order after it.

## 7. The register — every row, re-read 2026-12-15

**Every closure check was run, not read** (rule 4). The value each returned:

| row | check returned | verdict |
|---|---|---|
| **D1** | Phase V `deferred` grep → `1` | stands; `event:` has not occurred |
| **D2** | Phase VI `deferred` grep → `1` | stands; `event:` has not occurred |
| **D3** | `find conformance -type f \| wc -l` → `68` | stands, unchanged |
| **D5** | `grep -o 'loeres::[A-Za-z]*' docs/src/cli.md \| wc -l` → `4` | stands |
| **D6** | `grep -c 'DOOR_EXIT_TRAITS'` → `5` (≥2) | stands |
| **D7** | `cargo xtask published-metadata` real exit `0` | stands; no instance exists |
| **D8** | `#[test]` count in `device-size-reference` → `0` | stands |
| **D9** | `grep -c 'release-evidence/{}-v{}'` → `1` | stands |
| **D10** | `grep -c 'not performed or authorized'` → `1` | stands |
| **D11** | `awk 'NR==166 {print length($0)}' docs/src/development.md` → `87` | stands; unchanged by this cycle's edit to that file |
| **D12** | `awk '!/^\|/ && length($0)>100' CHANGELOG.md \| wc -l` → `19` | stands; `0.31.0`'s entry added none |
| **D13** | `cargo xtask check` → exactly `2` near-misses | stands |
| **D14** | `grep -c 'yanked in' CHANGELOG.md` → `0` | stands |
| **D15** | `grep -c 'CARGO_TERM_COLOR' xtask/src/checks/doc_build.rs` → `0` | stands |
| **D16** | `grep -c 'FORBIDDEN_PUBLIC_TOKENS'` → `2`, no inventory constant | **retired 2026-12-15** by §8 decision 2, Option C. The closure check's value is unchanged and was never the question: the row closed because the claim is not made, not because the scan grew. Deleted under rule 6; the non-claim lives at `rfcs/deferral-register.md` §6 and `docs/src/verification.md`. **The register now holds 14 rows** |

**All 15 rows are re-confirmed to ``post-`0.31.0` `` in `rfcs/deferral-register.md`.** None closed,
none retired, and no new row is proposed: C1 and C3 are recommended for scoping, C2 is a decision,
and C4's declined half is declined with its reason rather than carried.

**One check could not be run as written, which is worth recording.** D8's command is
`find device-size-reference -name '*.rs' | xargs grep -c '#\[test\]'`, and `grep -c` exits `1` when
the count is `0` — so chaining it with `&&` silently skips whatever follows. That is a property of
the shell, not of the row, and the row's value is right; it is noted because this project has
already paid twice for a command whose failure looks like a result.

### 7.1 The confirmation gate was proved to fire, not just to pass

**Re-proved at 14 rows, 2026-12-15, after D16 was retired.** A row count is structural, so the
proof below was re-run rather than assumed to carry: one `Confirmed` cell set back to
``post-`0.30.2` `` (asserted applied: 1 occurrence) made `cargo xtask doc-currency` real exit **1**
with `` DEFERRAL: rfcs/deferral-register.md row `D1` is confirmed `post-`0.30.2``, not
`post-`0.31.0`` ``. The file was restored from a backup and its SHA-256 re-verified identical
(`e878982b…93899b`), after which `doc-currency` is real exit **0** with **0** DEFERRAL findings.


`cargo xtask check` passing with this document in place is not evidence that the register's
mechanism examined it. Both branches of `deferral_rows_confirmed_for_cycle` were made to fail and
then restored, each mutation asserted to have applied before the result was read:

| mutation | asserted applied | what the gate said |
|---|---|---|
| every `D16` token in this document rewritten to `DXX` | `D16` → 0 occurrences, `DXX` → 8 | real exit `1`, `` DEFERRAL: … does not name row `D16` `` |
| one row's `Confirmed` set back to ``post-`0.30.2` `` | the row count at `0.30.2` rose by one | real exit `1`, `` DEFERRAL: … row `D1` is confirmed `post-`0.30.2``, not `post-`0.31.0`` `` |

Both files were restored from backups and verified by SHA-256 —
`cdc7348e…` for this document and `600b8a38…` for the register — after which `doc-currency` is real
exit `0` with **0** `DEFERRAL` findings. The two branches are checked separately because a test that
exercised only one could not tell a mechanism that checks both from one that checks only the other
(RFC 064 A1.2, and the comment on `deferral_rows_confirmed_for_cycle` itself).

## 8. Decision points for the owner

**1. The scope.** Do you authorize §6 — C1 as an RFC, C3 and C4's first half as small slices?

*The cost of yes:* one design cycle on a defect whose reach is every user who mistypes a bound,
plus two small repository-facing slices. *The cost of no:* the door keeps answering six different
mistakes with one word, and the only cheap alternative is the chapter section Consequence 2 calls a
disclaimer. *Why it is yours:* it is the cycle's substance and it costs a design round.

**2. C2 — the symbol inventory, and the toolchain it would cost.** D16's trigger fires now, so this
cycle must answer it rather than carry it.

*Option A, adopt the right mechanism:* a third pinned tool **and** a nightly channel beside the
pinned stable one — measured, `-Z unstable-options --output-format json` is real exit `101` on
`1.100.1`. It buys a gate that fails when a published crate's public surface moves. *Option B,
re-trigger on an event:* leave the row with a trigger that fires when a published crate's surface
actually changes — but nothing observes that today, which is the self-defeating trigger D16's own
text already rejects. *Option C, retire the row:* record that this project does not claim a symbol
inventory, and that `public-api`'s token scan plus review is what it does claim. *Why it is yours:*
Option A changes the project's toolchain posture, which RFC 046 governs, and the alternative is to
state a non-claim — both are yours and neither is mine to assume.

**My recommendation is Option C**, with the measurement in §3.2 as its reason: the mechanism that
would hold the claim costs a channel this project pins against, and a claim this project cannot
hold honestly is better not made than made by a constant a person edits. That is the same reasoning
RFC 066 §2.6 used for yank state, and D14 is the row that records it working.

**3. The version.** Do you accept `0.31.1` for mechanism (c), or do you want mechanism (a) or (b)
and the `0.32.0` that follows from it?

*The cost of (c) / `0.31.1`:* the door names the cause and no caller's contract moves; the library's
own callers still get one undifferentiated error. *The cost of (a) or (b) / `0.32.0`:* a status can
move, or `loeres` gains public surface property **F** guards — in exchange for the library's callers
getting what the door's users get. *Why it is yours:* it is a scope decision about who the repair
serves, and the version is its consequence rather than its cause.

### 8.1 What has been decided, and when

Recorded as each answer arrived, so a later reader does not have to reconstruct the chain from a
transcript. The authorization record is this section plus the RFC's own `Design approval` field;
anything not recorded here is still open.

| # | state | record |
|---|---|---|
| 1. The scope | **Authorized 2026-12-15** ("Yes.") | §6 as written: C1 as an RFC — opened as `rfcs/accepted/072-a-refusal-that-names-what-is-wrong.md` — with C3 and C4's first half as small slices, neither yet designed. |
| C1's size, beyond what decision 1 named | **Authorized 2026-12-15** ("Yes.") | RFC 072 §7.1. Designing C1 measured two things this document had not: `non_finite_input` covers six more files and `invalid_dimension` one, and one of those messages is **false about the file it refuses** (RFC 072 §1.2). The authorized surface is therefore seven conditions, not four. Recorded here because it widens decision 1 rather than executing it. |
| 3. The version | **Settled by decision 1** | §6 names mechanism **(c)**, so authorizing §6 chose it; `0.31.1` follows and is already on `main`. No status moves and no public API is added, which is what made the choice a patch rather than a minor. Stated as a consequence, not as a separate answer — say so if that reading is wrong. |
| 2. C2 — D16 | **Decided 2026-12-15** ("Yes. Authorized.") | **Option C**: the row is retired and the non-claim is stated. Executing it found that the claim was already being made — `docs/src/verification.md` said `check-public-api` asserts *"the public surface matches its recorded shape"*, and there is no recorded shape — so Option C was a correction to the book, not only a deletion from the register. The same table listed **19** of the **21** gates the aggregate runs. Both are repaired and recorded in `CHANGELOG.md`'s `0.31.1` entry. **The register holds 14 rows.** |
| 4. H1-H3, the housekeeping programs | **Decided 2026-12-19** ("Authorized.") | **The split**, §8.2: `ROADMAP.md`'s status rides along with the `0.31.1` cut; the `CHANGELOG` restructure and the documentation audit are the next cycle's own scope, triggered on `0.31.1` being released, published and verified from the registry. Raised by the owner 2026-12-16; sizes measured the same day, not estimated. |

### 8.2 Raised by the owner 2026-12-16, scheduling not yet decided

Three housekeeping programs, raised with *"at the next release cut, it may be a good idea to"*.
Recorded here because a raised-and-unscheduled item is a carried item, and this project's rule is
that a carried item names its trigger or its condition.

| # | item | measured size, 2026-12-16 | who can do it |
|---|---|---|---|
| H1 | `ROADMAP.md` housekeeping — latest status and situation, plus the history to that point | **279 lines**: `History` (from `:42`), `Phases` (`:92`), `Current status` (`:107`) | **Architect.** The status narrative is a judgement about what is done and what is next; the dev team can reconcile the phase table against the tree, not write the narrative |
| H2 | `CHANGELOG.md` housekeeping against keepachangelog 1.1.0 | **4638 lines, 62 release entries**, oldest `0.1.0` of 2026-06-21; **57** `### Added/Changed/…` headings across those 62, so the convention is present but not applied consistently | **Mostly the dev team**, under a slice with proofs. The file is read by `doc-currency`, `published-metadata` and D12's long-line count, so restructuring it must prove each gate still fires |
| H3 | A documentation audit — modular, organized, current, no stale or wrong statements | **15 pages, 2964 lines**; largest `docs/src/development.md` at **691** | **Both.** Enumerating claims is measurable work the dev team can do; judging which are stale is the architect's |

**The architect's reading of H3, for the owner to accept or reject.** A read-through audit is true
on the day it finishes and decays from the next commit. RFC 047 property **G** already turns
property **B** — *"every claim a user can read is asserted by a gate"* — on this project's
current-facing documents, and the last four review rounds were all the same failure: a sentence in
a document that no gate held to account. **So H3's real deliverable is a wider gate, not a sweep.**
A sweep is the cheaper half and should not be mistaken for the whole.

**Decided 2026-12-19 — the split** ("Authorized."), on the architect's recommendation of three
options with their costs. **H1 rides along with the `0.31.1` cut; H2 and H3 are the next cycle's
own scope.** The architect would not restructure a gated 4638-line file during a cut, and a
finished door fix should not wait on a 15-page audit.

**The triggers, since a carried item owes one.**

| item | trigger | the condition that closes it |
|---|---|---|
| **H1** | **The `0.31.1` cut itself** — the same commit as the version bump, because the architect writes the status at a release anyway and a status written earlier would name an unreleased version | `ROADMAP.md`'s `Current status` names `0.31.1` and what it carried; the `Phases` table agrees with the tree, checked rather than assumed; `History` gains `0.31.1`'s line. **Not** the deeper reorganisation — that is H3's |
| **H2** | **`0.31.1` released, published and verified from the registry** — not the cut, because `CHANGELOG.md` is read by `doc-currency`, `published-metadata` and D12's long-line count, and restructuring it while a release is in flight puts those gates on a moving file | A slice with proofs: the file restructured to keepachangelog 1.1.0, **every** gate that reads it proved to still fire by mutation, D12's count restated, and no release entry's content changed in meaning |
| **H3** | **The same condition as H2**, and scoped as the next cycle's spine rather than as a task inside it | Named when that cycle is scoped. The architect's reading — that the deliverable is a wider gate with the sweep as its cheaper half — is recorded above and is the owner's to accept or reject when the scope is put to them |

**H4 — added 2026-12-19, found while executing the `0.31.1` cut. Its central claim was
retracted the same day**, at `rfcs/handoffs/release-0.31.1/cut-plan.md` §9.2, and restated as
C2 at `rfcs/handoffs/post-0.31.1-scope/scope-and-decision-points.md` §3.2a. **Read those before
the paragraph below**, which overstates the defect: the anchor is reproducible by the command
the release notes publish, and those notes say in bold that GitHub's own downloads are not
that identity. Not housekeeping: a defect, and
the only one of these four a stranger meets by following the book. **The recorded RFC 028 archive
anchor does not match the archive a consumer can download.** The recorded value is
`git archive --format=tar <tag>` with **no prefix**; the release page carries no asset of this
project's own (`assets: 0`), so the only archive a reader can fetch is GitHub's generated source
tarball, which is the **prefixed** form and decompresses to a different digest. RFC 028 §64 tells
that reader to *"download, `gzip -dc | sha256sum`, compare against the uncompressed digest"* — and
the comparison fails. Measured at three tags: `0.30.2` and `0.31.0` recorded the no-prefix form
too, so it is **pre-existing**, and `0.21.0`'s recorded value matches neither form today, which is a
separate question. **It does not reach the published crates** — their twelve digests are recorded,
recomputed and compared against the registry, all six matching — and nothing needs yanking.
`rfcs/handoffs/release-0.31.1/cut-plan.md` §9.1 holds the measurement.

**Trigger:** the same condition as H2 and H3, and it is ranked **first** among the four under
Consequence 1, since `0.30.2`'s own release theme was *"what you can verify with nothing but a
download."* **The closing condition:** either the digest of the archive a consumer can actually
fetch is recorded, or the book says which archive the recorded digest is of — one of the two. **A
sentence left as it stands does not close it**, which is the whole of Consequence 2.

**What the split costs, stated so it is not forgotten:** the `CHANGELOG`'s bloat and any stale
documentation live through one more release. That was the price of cutting `0.31.1` on the work
that is already done, and the owner paid it knowingly.
