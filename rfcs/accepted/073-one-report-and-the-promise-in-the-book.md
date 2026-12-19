# RFC 073 - One Report, And The Promise In The Book

**Status.** Accepted (design frozen 2026-12-20). Amendment 1 was made while Accepted, under
RFC 000's in-place-amendment rule; it corrects a claim in §7 and authorizes no implementation.

**Design approval.** The project owner authorized this RFC on 2026-12-20 (*"Yes. Accepted."*),
answering §7 in favour of §6: **§3 ships, §4 does not, `yet` goes, and the register row opens.**
The RFC exists because `rfcs/handoffs/post-0.31.1-scope/scope-and-decision-points.md` §3.3 (C3)
ruled that the candidate's *"first deliverable is an RFC, not code"*, and §6.4 placed that RFC as
slice 5 of the `0.32.0` cycle.

**What §7's answer does and does not authorize.** It authorizes §3's internal report, §5's removal
of `yet`, and §6 item 4's register row. **It authorizes no new printed field.** §4 remains
unshipped and its `event:` condition is what would reopen it; the architect reads §7's table
option (a) as the answer, since accepting this RFC is accepting §6, which recommends against (b).
**§3 is the prerequisite under either reading**, so no work is blocked on that reading being
right.

**Tracks.** `0.32.0` cycle slice 5; candidate C3. Register rows read but not amended: `D2`.

**Touches.** `docs/src/cli.md` §6 (one sentence), `crates/loeres-cli/src/lib.rs` (internal only,
under §3). **No published output shape changes under the recommendation.**

---

### Extended Metadata

* **Rust Edition Compliance:** No edition-sensitive construct.
* **Target Environment:** `loeres-cli` only. No `no_std` crate is touched.
* **Proposed release:** §3 in `0.32.0`; §4 only if §7 is answered in its favour.

---

## 0. The question this RFC is for

`docs/src/cli.md` §6 says, to every reader of the book:

> It prints one format, this one. There is no machine-readable output yet.

C3 asked for a design for the thing `yet` promises. **This RFC's finding is that the sentence and
the design are two separate matters, and that conflating them is why the candidate looked like one
decision.** They are separable, they have different costs, and only one of them is the owner's to
authorize.

## 1. What was conflated

| | what it is | new user-visible surface | whose decision |
|---|---|---|---|
| **§3 — the report** | the door computes one value and renders it, instead of computing inside `writeln!` | **none** | ordinary work |
| **§4 — the second format** | a JSON rendering reachable by a flag | **permanent, unwithdrawable** | **the owner's** |

**C1 was a symptom of §3's absence, not of §4's.** Seven report sites each formatted a number in
their own statement, and the repair was to route them through one function — which is the same
remedy at one field's scale that §3 is at the report's scale. **§3 is owed whether or not §4 ever
ships.**

## 2. The printed surface, enumerated

Measured from `crates/loeres-cli/src/lib.rs` rather than from the chapter, because the chapter is
prose and the code is the claim. Eleven fields reach stdout on a solve:

| # | field | source |
|---:|---|---|
| 1 | `step_scale` **+ its origin** | `print_settings` |
| 2 | `max_iterations` | `print_settings` |
| 3 | `tolerance` | `print_settings` |
| 4 | `projection_max_sweeps` | `print_settings` |
| 5 | `projection_tolerance` | `print_settings` |
| 6 | `initial` **+ its origin** | `print_settings` |
| 7 | `max_constraint_violation` | `print_solved` |
| 8 | the infeasibility-evidence line | `print_solved`, conditional |
| 9 | `x` | `print_solved` |
| 10 | `iterations_executed` | `print_solved` |
| 11 | `status` **+ label + cause list** | `print_solved` |

**Three of the eleven are not what they look like**, and any second renderer would have met all
three on its first day:

- **Field 8 is not a `key = value` pair at all.** It is an English sentence, printed or absent. A
  renderer keyed on `=` would silently drop it — the field whose whole point is that *absence
  carries almost no information* would become absent in a second way.
- **Field 11 packs three facts into one line**: the numeric status, a label
  (`solved` / `converged, but refused` / `not converged`), and a `; `-joined list of between one
  and three causes. A machine reader needs them apart; a human reader wants them together.
- **Fields 1 and 6 each carry a provenance clause** — *"from the default: clamp(0, lower, upper)"* —
  which is a second value sharing the line.

**That enumeration is this RFC's main technical content.** Any design that began with "render the
same lines as JSON" would have been wrong about three of eleven fields, and would have found out
after the shape was published.

## 3. One report, rendered — recommended for `0.32.0`

A single value carrying the eleven fields, with field 11 as a status code, a label and a
`Vec` of causes, and field 8 as an `Option`, constructed once and handed to a renderer. The human
renderer produces today's bytes exactly.

**Why this is not a refactor for its own sake**, which P1 would otherwise oppose:

1. **It is C1's root cause.** C1 repaired one field across seven sites. The next field added will
   repeat the same mistake at the same cost, because nothing structurally prevents it.
2. **B3 needs it.** Architect review 191 §3 found the closed-pipe test's "deterministic" arm is a
   race, and that the honest test is an injected writer that fails on command — impossible while
   the helpers write to `io::stdout()` directly. **A known-weak test stays weak until this lands.**
3. **It makes field 8 and field 11 explicit.** Today their irregularity lives in the shape of a
   `writeln!` call; afterwards it lives in a type, where it can be read.

**Cost.** One internal change to a `publish = false`-adjacent surface — `loeres-cli` is published,
but none of this is `pub`. **Byte-for-byte identical output is the acceptance condition**, and the
existing fixture tests already assert most of it.

## 4. The second format — what shipping it would cost

**Not recommended for `0.32.0`.** Three measured reasons, not three opinions:

1. **The destination sequence never asks for it.** `rfcs/destination-sequence.md` ends at
   Phase VI and opens nothing after it; `grep -niE 'machine-readable|json|script|parse'` over
   that file returns **0** lines.
   **This would be the first surface this project ships that its own destination document does not
   call for.**
2. **D2 declined the same shape three times.** Its cell reads: the only remaining Phase VI shape
   *"adds public surface to a door `0.29.0` deliberately narrowed, and would force a minor"*, and
   it was *"deferred a third time, on substance rather than cost."* **A JSON envelope is that
   sentence again, on the same door.**
3. **It cannot be withdrawn.** Published output shape is a compatibility obligation for every
   later release, and P3 adds that it is unversionable without a version field decided before the
   first byte ships — so the decision cannot be deferred past the first release that prints it.

**What it would buy.** A script author stops parsing prose. **That is a real gain**, and §2 shows
the prose is genuinely fragile — `0.31.1` changed it in eighteen places. The question is whether
anyone is actually doing it.

## 5. Why `yet` cannot stay, under either answer

**The word is a deferral with no row, no trigger and no condition, in the document with the most
reach.** The owner's standing rule is that everything deferred *"should be controlled with relation
to the schedule — when, what trigger or what condition"*, and fourteen register rows with a gate
obey it. **This is the one deferral that does not**, and it is the one a user reads.

Under P1 and its Consequence 2, the sentence is the documentation analogue of a suppressed warning:
it tells the reader who reaches §6 that the absence is known, and leaves the absence in place for
everyone else. **The remedy for an unbacked promise is to stop making it**, not to re-word it.

So `yet` goes in `0.32.0` regardless of §7's answer. What replaces it differs:

- **If §7 is answered for §4:** the sentence names the format, the flag and the release it arrives
  in — a dated commitment, not a promise.
- **If §7 is answered against §4:** the sentence states what is true — **one format, specified in
  this chapter and asserted by a gate** — and says that a machine-readable rendering is not
  planned, with the register row in §6 carrying the condition that would change that.

## 6. Recommendation

1. **Ship §3 in `0.32.0`.** No user-visible change; closes C1's root cause; unblocks B3's honest
   test.
2. **Do not ship §4 in `0.32.0`.**
3. **Remove `yet` in `0.32.0`**, replaced per §5's second bullet.
4. **Open one register row** carrying §4, with the trigger in **D2's own `event:` form** — *a
   script author or downstream consumer asks for machine-readable output, naming what they are
   parsing today*. **That request is the only evidence that the prose is actually being parsed**;
   until it arrives, this project would be asserting a need on a stranger's behalf, which is what
   D2 declined three times on the same door.

**On item 4, and against my own habit:** architect reviews have twice recommended a register row
that should not have existed, and a row is a carried thing that must justify itself. **This one
justifies itself differently from those two** — it is not deferring a defect, it is holding a
*capability* whose cost is permanence and whose demand is unmeasured. Removing `yet` without the
row would close the promise and lose the question; the row is what keeps §4 answerable later
without re-deriving §2.

## 7. The question forwarded to the owner

**Does a machine-readable rendering ship in `0.32.0`?**

| | cost | what it forecloses |
|---|---|---|
| **(a) No — recommended** | a script author keeps parsing prose, for at least one more cycle | nothing: §2's enumeration and the §3 report make §4 a rendering, not a redesign |
| **(b) Yes** | permanent public surface on a door `0.29.0` narrowed; a version field must be decided now; every later release carries it | the option of never shipping it, and the chance to learn whether anyone wanted it |

**The decision is the owner's because only (b) is irreversible.** §3, §5 and §6's row are all
reversible or internal; shipping a published output shape is not, and *yank, never replace* applies
to the format as much as to the crate.

## 0.1 Amendment 1 (2026-12-20) — §7's "forecloses nothing" was an argument, not a measurement

**Raised by architect review 194 §6, against this RFC, after reading the code §3 produced.**

§7's table says option (a) forecloses nothing, because *"§2's enumeration and the §3 report make
§4 a rendering, not a redesign."* **Measured against `Report` as slice 6 built it, that is wrong
for one field.**

`Status.causes` holds fully-rendered English, its numbers already passed through
`render_f64_by_magnitude` at construction. **That is what §3 specified**, so the implementation is
correct; the error is in §7's claim about what §3 would leave behind:

| fields 1-7, 9, 10 | store the raw value and render late, in the renderer |
| **field 11's causes** | **render early, at construction** |

A second renderer reading this report emits prose for the one field a consumer most needs
structured — **which cause fired, and with which two numbers**. Structuring it means changing
`Status.causes`' type, which is a redesign of that field rather than a rendering of it.

**What this amendment changes.** §7's recommendation stands and §4 stays unshipped; **what does not
stand is the reassurance.** Answering `D16`'s `event:` condition later costs one field's
restructuring on top of the rendering, and whoever answers it should read this before §7.

**Why it is recorded rather than quietly fixed.** §7 was the paragraph that asked the owner for a
decision, and *"forecloses nothing"* was part of the case for the option they took. **A claim that
carried a decision cannot be edited out of the document that carried it.**

## 8. What a gate must assert, under either answer

- **Under §3:** that the human renderer's bytes are unchanged — the existing `exit_statuses.rs`
  fixtures, plus one asserting field 8's conditional line and one asserting field 11's three parts
  separately, since §2 shows those are the two a renderer gets wrong.
- **Under §5:** that `docs/src/cli.md` §6 contains no promise with no date. **A gate cannot read
  intent**, so the assertion is literal: the chapter does not contain `yet` in that sentence.
  RFC 047 property B already requires every claim a user can read to be asserted by a gate, and
  this is the claim the chapter makes about itself.
- **Under §4, if authorized:** every field in the envelope asserted individually, by the same rule
  that C1 established — a group assertion proves nothing about its members.
