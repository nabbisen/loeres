# RFC 071 - A Door That Refuses What It Cannot Solve

**Status.** Implemented (v0.31.0). Amendment 1 was made while Accepted, under RFC 000's in-place-amendment rule.

**Design approval.** The **scope** was authorized on 2026-12-14 ("Yes. Proceed.") at
`rfcs/handoffs/release-0.31.0/scope-and-decision-points.md` §8 decision 1, together with the shape
— option 1 of that document's §3.1: both checks, refusal as exit `3`, the chapter stating it, and a
gate asserting the chapter against the door's own strings. The **design** was frozen on 2026-12-14
("Yes."), answering the one question this RFC forwarded: §7.3's, which the owner decided in favour
of the amendment. RFC 047 §2.2 therefore gains **Amendment 3**, binding every front door to check
both preconditions, and it lands in the **same commit as S1** — not before, not after (§7.3).
§7.1 and §7.2 record the two design questions that were the architect's and were decided here.

**Author tier.** `architect`.

**Governing scoping.** RFC 047 **§2.2** — *"normative for every user-facing document and every front
door"* — and RFC 047 property **A**, *"a stranger solves **their own** problem without writing Rust
and without cloning the repository."* The defect is that the door answers problems §2.2 excludes, so
property A holds only for a stranger whose problem is already inside a class the door never checks.
No phase is cited; §6.1 records why, and why the explanation of it cannot live in this field.

## 0. What this RFC decides, and what it deliberately does not

**Decides.** That the command-line door refuses a problem whose `Q` it cannot solve, using the two
checks `loeres` already exports, with the refusal named in the chapter and asserted by a gate. And
one correction to a published crate's API documentation, found while writing this RFC. And — the
owner's decision of 2026-12-14, §7.3 — that RFC 047 §2.2 states the obligation for **every** front
door and not only this one.

**Does not decide.** Anything about the library callers of `loeres`, `loeres-cluster` or
`loeres-device`. Their preconditions stay opt-in exactly as RFC 047 §2.2 says: a caller who does
not ask sees no change. **The door is not an existing caller** — RFC 064 §3.2 already made that
distinction for `suggested_step_scale` — so this RFC changes what the door asks for and nothing
about what anyone else gets.

**Does not decide a `[config]` key or a flag to skip the checks.** §3.1 rejects it.

## 0.1 Amendment 1 (2026-12-14)

**Defect.** §3's fourth assertion row reads *"the three `psd-singular` fixtures still pass end to
end | the real binary | the regression §2.3 names"*. **The binary cannot read those files.** They
are corpus fixtures, and `crates/loeres-cli/src/read.rs:153-157` refuses an unknown top-level key
with *"remove `[expected]`, `fixture_id`, `fixture_contract` and `conformance_groups`"* — a refusal
`docs/src/cli.md` §6 states as deliberate. So the row names evidence that cannot be produced, and
the reading that would make it producible — the `conformance` gate — cannot regress from an
`loeres-cli`-only slice, which makes it vacuous in a table whose third column exists to say why
each row is not. **Change.** §3's fourth row is struck and restated in place. **Reason.** Found
while writing the implementation handoff, hours after the freeze. A handoff that transcribed the
row would have bought a proof that passes without testing the door, which is the defect class
`a-detector-proved-to-fire-can-have-the-wrong-scope` names: evidence whose scope does not reach the
thing it is evidence about.

### A1.1 What replaces it, and the matrix to use

The accept-side proof is a **door file**, hand-written, carrying a `Q` that is singular and
positive semidefinite. The corpus already fixes the matrix worth using and states why:
`conformance/smoke/qp-linear-2d-psd-singular-discriminator-001.toml` carries
`Q = [[1,1],[1,1]]`, eigenvalues `2` and `0`, whose exact second `LDLᵗ` pivot is `0` in binary —
*"the discriminator between definiteness and semidefiniteness: a strict `> 0` pivot test rejects
this matrix, `require_positive_semidefinite`'s `d >= -tolerance` predicate accepts it."* A door
file with that `Q` in `quadratic` is the narrowest accept-side case there is, and it is the one a
wrong tolerance breaks first.

### A1.2 Scope of this amendment

§3's fourth row only. No assertion is added or removed, the slices are unchanged, and §2.3's
statement of the regression — which named the fixtures as *the class*, correctly — is untouched.
This RFC remains **Accepted (design frozen 2026-12-14)**.

## 1. The defect, measured

Measured 2026-12-14 with the release binary built from `2613723`. Every run's real exit status is
`0`.

| `[problem]` | what the door printed |
| --- | --- |
| `quadratic = [1,2,2,1]`, `linear = [0,0]`, box `[-1,1]²` | `x = [0.000000, 0.000000]`, `iterations_executed = 1`, `status = 0 (solved)` |
| the same, plus `initial = [0.9, -0.9]` | `x = [1.000000, -1.000000]`, `iterations_executed = 2`, `status = 0 (solved)` |
| `quadratic_diag = [-1.0, 2.0]`, `center = [0,0]`, box `[-1,1]²` | `x = [0.000000, 0.000000]`, `iterations_executed = 1`, `status = 0 (solved)` |
| `quadratic = [2,1,0,2]`, `linear = [-1,-1]`, box `[-1,1]²` | `x = [0.250000, 0.500000]`, `iterations_executed = 24`, `status = 0 (solved)` |

**Row 1 against row 2 is the proof, and it needs no numerical argument.** `Q = [[1,2],[2,1]]` has
eigenvalues `3` and `-1`. With `c = 0` the objective at `(0,0)` is `0`; at `(1,-1)`, `Qx = (-1,1)`
so `xᵀQx = -2` and the objective is negative under any positive scaling convention. The same file,
differing only in a starting point the format documents as optional, yields two answers a unit
apart and the door calls both `solved`.

**Row 3 is the cheapest mistake to make** — one minus sign in the sugar form — and the point it
reports as `solved` is that coordinate's maximum.

**Row 4 is the case RFC 058 S2's own rationale predicted**: *"a transposition typo yields a
confident converged answer to a different problem than the file states."*

**The gap is as old as the door.** Run per tag,
`git grep -c -i 'symmetr\|semidefinite' <tag> -- crates/loeres-cli` returns **0** matching files at
`0.28.0`, `0.29.1` and `0.30.2`, and `crates/` is byte-identical
between the `0.30.2` tag and `2613723`.

**Nothing in the tree calls the checks on a user's behalf.** `require_symmetric` and
`require_positive_semidefinite` are exported from `crates/loeres/src/lib.rs:33`; across the whole
repository their only non-test caller is `xtask/src/checks/conformance/constrained.rs`, this
project's own gate. `ValidationScope::POSITIVE_SEMIDEFINITE` occurs **6** times, all inside
`crates/loeres`; `loeres-cluster`, `loeres-device` and `loeres-cli` hold **0**.

**And the door offers no way to ask.** `loeres --help` carries `-h` and `-V`. `PROBLEM_KEYS` is nine
names and `CONFIG_KEYS` is five (`crates/loeres-cli/src/read.rs:15-34`); none is validation. So
RFC 047 §2.2's *"checkable on request"* denotes nothing for the door's audience, which is the one
audience that writes no Rust.

## 2. What the door does

**Two calls, in one order, at one seam.**

```text
BorrowedProgram::new(problem)        // existing
program.shape()                      // existing -- dimension refusals stay first
require_symmetric(program.hessian())                      // new
require_positive_semidefinite(program.hessian(), &mut ws) // new
program.suggested_step_scale()       // existing
```

**The order is forced, not chosen.** `require_positive_semidefinite`'s own doc comment
(`crates/loeres/src/access/matrix.rs:171-173`) states it: *"Symmetry is a precondition of this
check, not re-checked by it. `require_symmetric` exists for that; `LDLᵗ` over an asymmetric matrix
is meaningless."* Running them the other way round would produce a verdict about nothing.

**The seam is `solve()`, after `shape()` and before `suggested_step_scale()`.** After `shape()` so
that a wrong-length `quadratic` is still refused as a dimension problem rather than as a class
problem. Before `suggested_step_scale()` because that function's *"always safe, never optimal"*
bound `1/U ∈ (0, 2/λ_max)` is proved **for symmetric positive semidefinite `Q`** (RFC 064 §3.2), so
after this slice the step the door picks rests on a precondition the door has established rather
than assumed.

**The workspace is `n*n` scalars, not `n`.** The function's own `# Errors` section pins
`WorkspaceTooSmall` at `workspace.len() < n*n`. `loeres-cli` is `std` and already allocates, so this
is one `vec![0.0; n*n]` on the refusal-checking path.

### 2.1 What the user sees

Two new refusal detail strings, following `ALL_ZERO_OBJECTIVE_DETAIL`'s existing pattern
(`crates/loeres-cli/src/solve.rs`): a `Refusal` carries `SolverError::UnsupportedProblemStructure`,
which `refusal_class` already maps to `RefusalClass::Scope` and the door already maps to exit
**`3` — out of scope**, a status `docs/src/cli.md:115` already documents. **No new error variant,
no new exit status, no new public type.**

**The symmetry refusal names the offending pair.** `require_symmetric` returns a bare
`UnsupportedProblemStructure` — payload minimalism, `crates/loeres/src/access/matrix.rs:109-112` —
so on the refusal path, and only there, the door scans for the first `(i, j)` with
`Q[i][j] != Q[j][i]` and prints it. A flat row-major `n²` array is not something a person can
eyeball: *"`quadratic` is not symmetric"* over 25 numbers is a refusal the reader cannot act on,
which is the confusion P5 forbids. The scan duplicates no verdict logic — the verdict is already in
— and runs only when the answer is already "refuse".

**The positive-semidefiniteness refusal names no index**, deliberately. The check returns a verdict
and not a factor (RFC 061 Amendment 2 A2.4: the permutation is applied physically and discarded), so
there is no "offending entry" to report; the matrix is indefinite as a whole. The message says that,
plus the one thing a reader can do about it.

### 2.2 Why a refusal and not a warning

The owner's second consequence, verbatim: *"Prose that says 'this is not supported' does not remove
unsupported surface… a doc comment is the documentation analogue of `#[allow(dead_code)]` — it
suppresses the warning to a reader who reads it, and leaves the thing in place for everyone else."*
A warning printed beside `status = 0` leaves the wrong answer in the script's hands and suppresses
the concern only for whoever reads stderr. The anti-goal *"narrow and defensible beats broad and
plausible"* points the same way: refusing a problem the project says it does not solve is the
narrow answer.

### 2.3 The one thing this must not break

**Singular-but-positive-semidefinite `Q` must still be accepted.** RFC 061 exists in the shape it
does because of this: the pivot tolerance is scaled by `n` precisely so that *"round-off growth
with dimension would otherwise refuse the singular-but-PSD class this check exists to accept."*
Three corpus fixtures are exactly that class —
`conformance/smoke/qp-linear-2d-psd-singular-discriminator-001.toml`,
`…-negative-pivot-001.toml` and `…-tolerance-001.toml`. A door that started refusing them would
have turned a documented acceptance into a refusal, which is a worse defect than the one this RFC
closes, because it would refuse correct work.

**And an all-zero objective must keep the refusal it already has.** A zero `Q` is symmetric, and
every pivot is zero with a zero row, so both new checks accept it and the existing
`ALL_ZERO_OBJECTIVE_DETAIL` refusal from `suggested_step_scale` still decides. The order in §2 is
what preserves that, and it is a proof the implementation owes rather than a remark.

## 3. What a gate asserts

Property **B** admits no readable claim without one, and this slice writes two sentences a user
reads.

| assertion | reads | why it is not vacuous |
| --- | --- | --- |
| `docs/src/cli.md` contains both refusal detail strings verbatim | tracked bytes | the chapter cannot describe a refusal the binary does not emit, nor omit one it does |
| the chapter's status-`3` row still names the two refusals' class | tracked bytes | a reader who meets exit `3` must find it in the table |
| each precondition has a door-level test that refuses, and one that accepts | the real binary | a check proved to fire; §2.3's accept-side is half the proof |
| ~~the three `psd-singular` fixtures still pass end to end~~ **restated, see `## 0.1 Amendment 1`:** a door file carrying `Q = [[1,1],[1,1]]` is **accepted** and solved | the real binary | a corpus fixture is not a door file, so only a door file tests the door's tolerance |

**The first two follow `check_identity_reader_commands_documented`'s precedent** (RFC 068 S1): the
strings live as `pub const` in `loeres-cli`, and `doc_currency` compares the chapter against the
constant rather than against a second copy of the sentence. That is the mechanism the scope
document's §6 item 1 named.

**What no gate here asserts, stated rather than implied.** Nothing asserts that the *checks
themselves* are correct — that is RFC 058 S2's and RFC 061's business, and both carry their own
proofs, eight numbered ones plus a randomized differential test in RFC 061's case. This RFC asserts
only that the door **calls** them and that the chapter **says so**.

### 3.1 The flag this does not add

A `--trust-class` flag, or a `[config]` key, would let a caller skip the checks. **Rejected on
three grounds.** P1: it is public surface on a door `0.29.0` deliberately narrowed, and once a
script writes it, it cannot be withdrawn. Property B: each added item becomes a claim a gate must
assert. And `rfcs/handoffs/psd-precondition/scope-and-decision-points.md` §4 already rejected the
same shape one level down, for a caller-supplied `ε`: it *"invites a caller to pass a value that
makes a bad problem pass."* A caller who wants the old behaviour has the library, which is where
RFC 047 §2.2 puts the opt-in.

## 4. The slices

**S1 — the door calls both checks.** §2, §2.1, §2.3 and §3. One crate, `loeres-cli`, plus the
chapter and the `doc_currency` assertions. **Property F is satisfied by construction**: nothing
reaches `loeres`, `loeres-backend-static` or `loeres-device`.

**S1's commit also carries RFC 047 Amendment 3**, whose text §7.3.1 fixes verbatim. It is not a
separate slice because it must not be separately committable: §7.3.1 states why either order of two
commits leaves one document false for the length of the gap.

**S2 — one published API-documentation claim is false and is corrected.** Found while writing §2.
`crates/loeres/src/access/matrix.rs:159` describes `require_positive_semidefinite` as *"`O(n²)`
`LDLᵗ` with symmetric diagonal pivoting"*. The body at `:266-324` is `for k in 0..n` containing
`for i in (k+1)..n` containing `for j in (k+1)..n`, which is **`O(n³)`** time; `n*n` is its
**space**. The figure was almost certainly carried from the sibling line `:100`, where `O(n²)` is
correct — `require_symmetric`'s body is a double loop. This reaches a user: the comment renders into
the API reference a library caller reads when deciding whether the check is affordable, and it
understates the cost by a factor of `n`. One word, and **not** folded silently into S1: a false
claim in a published crate's documentation is the defect class property **B** exists for, and it
deserves its own line in the changelog.

**Order.** S2 first, because it is one word and independent; S1 second. **The version slice
(`0.30.3` → `0.31.0`) rides with S1**, which is the first slice that breaks a caller.

## 5. Risks

**A user with a non-convex problem loses the tool.** They were getting an answer; now they get a
refusal. That is the point — the answer was not a minimum — but it is a real loss for anyone who
was using the door as a local-stationary-point finder. The anti-goals settle it: this project
solves §2.2's class, narrowly and defensibly.

**A script that reads exit `0` breaks.** Named in the scope document's §8 decision 1 and accepted
there. It is the reason the release is a minor rather than a patch.

**`O(n³)` on a path that had none.** The solve itself is `O(n²)` per iteration with a default cap of
5 000 iterations, so for any `n` a person writes by hand in TOML the check is not the cost. Stated
rather than measured, and §7.2 decides — against measuring it before the freeze, with the reasoning
and the admission that it is reasoning stated there.

**The checks could refuse something they should accept.** §2.3. The mitigation is the accept-side
proof, not the refuse-side one.

## 6. What this obliges of other documents

- `docs/src/cli.md` — §6's two disclosure bullets, added 2026-12-14 as the interim measure, are
  **replaced** by the refusal, not supplemented. Prose saying the door does not check, left beside a
  door that does, is a false claim in the one chapter a stranger reads.
- `crates/loeres-cli/README.md` — the same paragraph, same reason.
- `CHANGELOG.md` — the entry this cycle becomes, with the exit-status change stated where a reader
  upgrading will meet it.
- `rfcs/README.md` — the index row, moved from `## Proposed RFCs` to the Accepted table at the
  freeze, 2026-12-14.
- `rfcs/accepted/047-the-state-worth-aiming-at.md` — **Amendment 3**, authorized 2026-12-14 and
  specified by §7.3. Its §2.2's existing clause is **not** struck: *"checkable on request… and
  neither checked by default"* stays true of the library, and that is what Amendments 1 and 2 were
  for. Amendment 3 **adds** a sentence, binding a front door rather than a library caller. It lands
  in the same commit as S1.

### 6.1 The six-RFC pin, and what the header's citation costs

If the `Governing scoping` field named `rfcs/destination-sequence.md` and a phase numeral, then at
the cut — when this RFC moves to `rfcs/done/` — `governing_scoping_findings` would examine **seven**
RFCs and the real-tree test's `assert_eq!(examined, 6)` would fail, in the test suite rather than in
`cargo xtask check`. That is by design: the test's own comment says *"the pin moving with the tree
is the point."* **This is a decision and not an omission**, and §7.1 records the decision and the
alternative it rejected — cite Phase III and update the pin to seven at the cut, which is defensible
and costs one assertion.

**Corrected at the cut, 2026-12-15.** This section said *"the field as written moves nothing."*
**It moved the pin.** Measured at the cut commit, immediately after the `git mv` into `rfcs/done/`:
`cargo test -p xtask --bin xtask governing_scoping` → `examined: 7, expected 6`, FAILED.

The cause is that the field as written **did** contain both tokens — in the sentence explaining that
it deliberately contained neither. `governing_scoping_field` takes every line up to the first blank
line and joins them, so a paragraph of rationale inside a citation field is read as citation;
`governing_scoping_phase_numerals` then saw `rfcs/destination-sequence.md` and `Phase III` in the
same field and did exactly what it is written to do.

**The decision §7.1 recorded is unchanged and was never in doubt** — no phase is cited, and the
governing claim is RFC 047's own normative sentence. What was wrong is this section's claim about
the *mechanism*, asserted about the detector's behaviour over this RFC's own text without running
the detector over it, which took eight seconds at the cut and would have taken eight seconds when
this was written. The field now carries the citation and nothing else, and this paragraph carries
the explanation, which is where prose inside a scanned field belongs. `apply-the-new-check-to-the-
document-that-introduces-it` is the standing lesson; this is its sibling — apply the *existing*
check to the document that reasons about it.

## 7. The three design questions, all three now answered

**Two of the three questions this section first carried were mine to answer, not to forward.** They
are a citation convention and a measurement judgement, both with precedent in the tree. Forwarding
them would have repeated, one level down, the error the `0.31.0` scope's §0 records. The third was
the owner's and was answered on 2026-12-14, which is what froze this RFC.

### 7.1 Decided — the governing citation stays as the header writes it

RFC 047 §2.2 and property **A**, with no path into `rfcs/destination-sequence.md` and no phase
numeral. The alternative was to cite **Phase III** as well, which asserts that repairing a
`shipped` phase's contract belongs to that phase, and costs updating the six-RFC pin to seven at
the cut.

**Decided as written, on two grounds.** Phase III's paragraph enumerates the four elements it
delivered and records that *"all four elements are now in the tree"*; a repair is RFC 047's
normative sentence being enforced against the door, not a fifth element arriving. And the normative
sentence is the **stronger** citation: it is what makes the defect a defect, where the phase only
says the door exists. RFC 070 §5.1 set this precedent for the same reason.

**The cost accepted:** `governing_scoping_findings` will never examine this RFC, so if some future
edit made its governing claim wrong, no gate would say so. That is true of RFC 069 and RFC 070
already, and it is the trade the pin's own test describes.

### 7.2 Decided — the `O(n³)` cost is not measured and not pinned

**Not measured before the freeze, and no `bench-baseline` point added.** The door's `n` is bounded
by what a person writes by hand in a TOML array; the solve it precedes is `O(n²)` per iteration
with a default cap of 5 000 iterations; and a pinned benchmark point for a refusal path is
machinery ahead of its need, which is the standard RFC 068 §0.1 and the post-`0.30.2` philosophy
test both applied.

**Stated honestly: this is reasoning, not measurement, and this project has been wrong that way
before.** What makes it an acceptable answer rather than a hopeful one is **S2**. A caller reading
the API reference now gets `O(n³)` instead of `O(n²)` and can decide for themselves whether the
check is affordable at their `n` — so the cost is disclosed where the decision is made, rather than
asserted to be small here. If a user ever reports the check dominating, that is an `event:` worth a
row, and it would arrive with a real `n` attached rather than a guess.

### 7.3 Decided by the owner — RFC 047 §2.2 gains a sentence about the door

§2.2 currently describes the two checks from the library's side only: *"each checkable on request…
and neither checked by default."* After S1 that stays true of the library and the door no longer
relies on a reader making a request it never offered. The question is whether the normative
sentence should also say what a **front door** must do.

**This one is the owner's because it is not a correction.** An in-place amendment that fixes a false
statement is the architect's under RFC 000's rule — RFC 070's Amendments 1 and 2 were made that way.
This would *add a normative constraint* binding every future front door, which is new design in an
Accepted RFC rather than a repair to it.

*Cost of adding it, as Amendment 3:* every future door — a Python binding, a second binary, anything
RFC 047's anti-goal against Python-first contemplates — inherits the obligation to check, and
property **G** then subjects the claim to a gate. That is probably right, and it is exactly the kind
of claim that should not be made in passing.

*Cost of leaving it:* §2.2 stays true but silent about the audience that cannot make a request, so a
future door can repeat this defect and pass every gate, and the only thing standing against it is
that this RFC exists in `rfcs/done/` for someone to find.

**I recommend adding it**, in the same commit as S1 so no window opens in either direction — the
discipline `rfcs/handoffs/psd-precondition/scope-and-decision-points.md` §4 item 3 established,
where amending early would have described a check that did not exist and amending late would have
left a true sentence reading as false.

#### 7.3.1 Authorized, 2026-12-14 — and the sentence, verbatim

The owner answered **"Yes."** RFC 047 therefore gains **Amendment 3**, and the sentence below is
**normative text and therefore design**, which is why it is written here rather than described. An
implementer transcribes it; nobody paraphrases it. This project has already paid once for a handoff
whose prose was transcribed into a fixture header and became false there.

**What `## 2.2` gains**, as a new paragraph immediately after the block quote and before the
`Q` is a general `n × n` matrix paragraph:

> **A front door checks both.** The clause above scopes the library, whose caller can make the
> request. A front door's audience cannot: a user who writes a problem file has no place to ask.
> So every front door — the command-line door, and any later one — establishes symmetry and
> positive semidefiniteness before it solves, and refuses a problem that fails either rather than
> answering it. The library's default is unchanged by this; a door is not a default.

**What Amendment 3 does not do.** It strikes nothing. Amendments 1 and 2 were repairs, and each
struck a sentence that had gone false; this one adds an obligation that was never stated. The
problem class does not change, no property is restated, no anti-goal is touched, and no other
RFC 047 section is edited. §2.2's existing *"neither checked by default"* stays exactly as
Amendment 2 left it, and the new paragraph says so in its own last clause so that the two cannot be
read as contradicting each other.

**Why it is in S1's commit and not this one.** Until the door checks, the sentence describes a door
that does not exist, and RFC 047 is `rfcs/accepted/` and current-facing: property **G** turns
property **B** on this project's own documents, which is exactly what Amendments 1 and 2 were for.
Landing it early would put a false present-tense claim in the document whose own rule forbids them.
Landing it late would leave §2.2 silent about a door that had already started refusing. The
discipline is `rfcs/handoffs/psd-precondition/scope-and-decision-points.md` §4 item 3, applied to
this project before, in RFC 061 S4.

**What this costs, restated now that it is owed rather than proposed.** Every future door inherits
the obligation, and property **G** subjects the claim to a gate — so a second door is now a door
plus two checks plus the assertions of §3, and the cost is paid at design time rather than
discovered. That is the trade the owner authorized, and §3.1's rejected flag is its other half:
there is no door-shaped way to opt out, by design.
