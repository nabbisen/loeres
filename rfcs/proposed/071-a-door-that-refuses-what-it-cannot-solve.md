# RFC 071 - A Door That Refuses What It Cannot Solve

**Status.** Proposed (2026-12-14).

**Design approval.** The **scope** was authorized on 2026-12-14 ("Yes. Proceed.") at
`rfcs/handoffs/release-0.31.0/scope-and-decision-points.md` §8 decision 1, together with the shape
— option 1 of that document's §3.1: both checks, refusal as exit `3`, the chapter stating it, and a
gate asserting the chapter against the door's own strings. **This RFC is not yet frozen.** §7.1 and
§7.2 decide the two design questions that are the architect's; §7.3 carries the one that is the
owner's — whether RFC 047 §2.2 gains a sentence binding every future front door.

**Author tier.** `architect`.

**Governing scoping.** RFC 047 **§2.2** — *"normative for every user-facing document and every front
door"* — and RFC 047 property **A**, *"a stranger solves **their own** problem without writing Rust
and without cloning the repository."* The defect is that the door answers problems §2.2 excludes, so
property A holds only for a stranger whose problem is already inside a class the door never checks.
**This field deliberately cites no phase and no path into
`rfcs/destination-sequence.md`**: `governing_scoping_phase_numerals` fires on the conjunction of a
sequence-file path and a numeral, and the real-tree test
`governing_scoping_findings_examines_exactly_six_rfcs_on_the_real_tree_and_is_clean` pins the
examined set at six. Phase III is `shipped` and this RFC repairs the door's contract rather than
advancing a phase, so RFC 070 §5.1's precedent applies: the governing claim is RFC 047's own
normative sentence, which is both the stronger citation and the one that moves no pin. §6.1 states
what would change if the owner prefers the phase cited instead.

## 0. What this RFC decides, and what it deliberately does not

**Decides.** That the command-line door refuses a problem whose `Q` it cannot solve, using the two
checks `loeres` already exports, with the refusal named in the chapter and asserted by a gate. And
one correction to a published crate's API documentation, found while writing this RFC.

**Does not decide.** Anything about the library callers of `loeres`, `loeres-cluster` or
`loeres-device`. Their preconditions stay opt-in exactly as RFC 047 §2.2 says: a caller who does
not ask sees no change. **The door is not an existing caller** — RFC 064 §3.2 already made that
distinction for `suggested_step_scale` — so this RFC changes what the door asks for and nothing
about what anyone else gets.

**Does not decide a `[config]` key or a flag to skip the checks.** §3.1 rejects it.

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
| the three `psd-singular` fixtures still pass end to end | the real binary | the regression §2.3 names |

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
rather than measured, and §7 question 3 asks whether the owner wants it measured before the freeze.

**The checks could refuse something they should accept.** §2.3. The mitigation is the accept-side
proof, not the refuse-side one.

## 6. What this obliges of other documents

- `docs/src/cli.md` — §6's two disclosure bullets, added 2026-12-14 as the interim measure, are
  **replaced** by the refusal, not supplemented. Prose saying the door does not check, left beside a
  door that does, is a false claim in the one chapter a stranger reads.
- `crates/loeres-cli/README.md` — the same paragraph, same reason.
- `CHANGELOG.md` — the entry this cycle becomes, with the exit-status change stated where a reader
  upgrading will meet it.
- `rfcs/README.md` — the index row, and the `## Proposed RFCs` table while this RFC sits there.
- **Not** `rfcs/accepted/047-the-state-worth-aiming-at.md`. Its §2.2 says the checks are *"checkable
  on request… and neither checked by default"*, which stays true of the library. After S1 the
  sentence is still true and the door is no longer relying on the reader to make a request it never
  offered. Whether §2.2 should additionally say what the **door** does is §7 question 2.

### 6.1 The six-RFC pin, and what the header's citation costs

If the `Governing scoping` field named `rfcs/destination-sequence.md` and a phase numeral, then at
the cut — when this RFC moves to `rfcs/done/` — `governing_scoping_findings` would examine **seven**
RFCs and the real-tree test's `assert_eq!(examined, 6)` would fail, in the test suite rather than in
`cargo xtask check`. That is by design: the test's own comment says *"the pin moving with the tree
is the point."* The field as written moves nothing. **This is a decision and not an omission**, and
§7 question 1 puts it to the owner, because the alternative — cite Phase III and update the pin to
seven at the cut — is defensible and costs one assertion.

## 7. What this RFC decides itself, and the one question that is the owner's

**Two of the three questions this section first carried were mine to answer, not to forward.** They
are a citation convention and a measurement judgement, both with precedent in the tree. Forwarding
them would have repeated, one level down, the error the `0.31.0` scope's §0 records.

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

### 7.3 The owner's question — whether RFC 047 §2.2 gains a sentence about the door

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
