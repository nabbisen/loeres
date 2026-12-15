# RFC 072 - A Refusal That Names What Is Wrong

**Status.** Proposed.

**Design approval.** The **scope** was authorized on 2026-12-15 ("Yes.") at
`rfcs/handoffs/post-0.31.0-scope/scope-and-decision-points.md` §8 decision 1, which authorized §6 of
that document: C1 as an RFC, with mechanism **(c)** — diagnose on the refusal path only — named in
§6 item 1 and argued in §3.1. The **design is not frozen**: §7.1 carries one question that is the
owner's, because answering it widens the slice beyond what the authorized scope named.

**Author tier.** `architect`.

**Governing scoping.** RFC 047 property **A**, *"a stranger solves **their own** problem without
writing Rust and without cloning the repository"*, and property **B**, *"every claim a user can read
is asserted by a gate."* The defect is that the door refuses correctly and then tells the stranger
nothing they can act on, and in one measured case tells them something false about their own file.
No phase is cited; §6.1 records why, and why the explanation cannot live in this field.

## 0. What this RFC decides, and what it deliberately does not

**Decides.** That every refusal the door reaches with no detail string names the condition that
caused it, in the same register as the two RFC 071 added; that the diagnosis runs **after** the
refusal and cannot change it; that the chapter gains the admissible ranges it never stated; and that
each new string is asserted against the chapter byte-for-byte, as
`door_precondition_refusal_findings` already asserts RFC 071's two.

**Does not decide.** Whether the *library*'s callers get the same thing. Mechanism (b) of the scope
document's §3.1 — finer errors or finer predicates in `loeres` — is not proposed here and is not
deferred by this RFC either: it is a different question, about a different audience, and nothing in
this RFC forecloses it. **Does not decide** the all-zero objective, non-convergence, or
infeasibility, each of which already has its own message. **Does not add** a key, a flag, or a
public API.

### 0.1 A correction to the document that authorized this RFC

`rfcs/handoffs/post-0.31.0-scope/scope-and-decision-points.md` §6 item 1 says *"the door names which
of the **six** conditions refused the file."* Measured: there are **six files** and **four
conditions** — zero and negative `tolerance` are one condition, and so are zero and negative
`step_scale`. §3.1's own table says *"six distinct mistakes"*, which is right about what a user
types; §6's restatement turned a count of mistakes into a count of conditions. The scope is
unchanged and no decision rests on the difference. It is recorded because a figure restated in a
summary is a claim, not a recap.

## 1. The defect, measured through the installed binary

Every line below was produced by `0.31.0` installed from crates.io into an isolated root, run
without a pipe, on 2026-12-15.

### 1.1 Four conditions, six files, one line

| file | the condition | printed |
|---|---|---|
| `lower = [1,1]`, `upper = [-1,-1]` | `lower[i] > upper[i]`, both finite | `loeres: refused (an out-of-scope file): invalid_input` |
| `[config] max_iterations = 0` | `max_iterations == 0` | the same line, byte for byte |
| `[config] tolerance = 0.0` | `tolerance <= 0` | the same line |
| `[config] tolerance = -1.0` | `tolerance <= 0` | the same line |
| `[config] step_scale = 0.0` | `step_scale <= 0` | the same line |
| `[config] step_scale = -0.5` | `step_scale <= 0` | the same line |

The conditions are at `crates/loeres-cluster/src/model.rs:120` and `:126`, and
`crates/loeres-cluster/src/solve/projected_first_order.rs:165` and `:195`. Two further
`InvalidInput` sites exist — `:103` and `:296`, both about `provided_evidence` — and the door never
provides evidence, so they are not reachable from a file.

### 1.2 One line that is false about the file it refuses

```toml
[problem]
lower = [-1.0]
upper = [1.0]
quadratic_diag = [1e200]
center = [1e200]
```

→ `loeres: refused (an unrepresentable precision): non_finite_input`, exit `4`.

**Every value in that file is finite.** `1e200` is finite and so is `1e308`; the file contains no
`nan` and no `inf`. What is not representable is the *derived* linear term, which the chapter
states at `docs/src/cli.md:40` as `c = -(quadratic_diag ⊙ center)` — and `1e200 * 1e200` is `inf`.
The control measurement: `quadratic = [1e308]` with `linear = [0.0]`, a **larger** number with no
sugar form, **solves** at exit `0`.

So for the sugar form the door names a property of the user's input that the user's input does not
have. This is not an uninformative message; it is a wrong one, and it is the strongest single item
in this RFC.

### 1.3 The rest of the undifferentiated surface

| token | exit | reached by, measured |
|---|---|---|
| `non_finite_input` | `4` | a non-finite `lower`, `upper`, `center`, `initial`, or `[config].tolerance`; and §1.2's wholly finite file — **six** files, one line |
| `invalid_dimension` | `3` | empty arrays (`lower = []`, …): zero variables |

### 1.4 What the user has to go on

`grep -rn 'invalid_input'` over `docs/`, `README.md` and the crate READMEs returns **0**. The same
holds for the other two tokens. `error_code_to_str` (`crates/loeres/src/error.rs:95-98`) says of
itself that it is *"intended for host-side logging and diagnostics"* — a contract for a program,
printed to a person by `crates/loeres-cli/src/lib.rs:99-105` whenever `refusal.detail` is `None`.

The chapter's §4 lists each `[config]` key's **default** and no key's **admissible range**, so four
of §1.1's six files are refusals a careful reader of the documentation could not have predicted.

### 1.5 The contrast is inside one program

Same binary, same tree, same user:

- status `1`: *"the outer loop did not stabilize within `[config].max_iterations` = 5000 and
  `[config].tolerance` = 1e-10 (1 iteration(s) executed); `[config].projection_max_sweeps` = 100000
  was reached on 1 projection step(s); the terminal violation 5e0 exceeds
  `[config].projection_tolerance` = 1e-10"*.
- status `3` for an asymmetric `Q`, since RFC 071: a sentence naming the class, the commonest cause,
  and the offending `(row, col)`.
- status `3` for transposed bounds: `invalid_input`.

RFC 071 did not create this gap, but it widened it: before `0.31.0` the door was uniformly terse,
and now it is eloquent about two conditions and mute about ten.

## 2. The seam

**Mechanism (c), authorized.** `crates/loeres-cli/src/solve.rs` refuses through one helper,
`refused(error)` (`:289`), called from six sites, of which the kernel solve at `:286` is where every
condition in §1 arrives. The diagnosis happens there and nowhere else:

```
fn refused(error, problem, config, step_scale: Option<(f64, &'static str)>) -> Outcome
```

returning `Refusal { error, detail: diagnose(error, problem, config, step_scale), index }`.

**The diagnosis cannot change the refusal, by construction and not by discipline.** `diagnose`
returns `Option<&'static str>` and an optional index. It is given the error and cannot produce one.
No exit status can move, because `exit_status_for_error(refusal.error)` reads the same `error` the
kernel returned. This is the one structural difference from mechanism (a), which would place checks
*ahead* of the kernel and did move a status when RFC 071 tried it (that RFC's N4, pinned by a test
rather than reordered).

**Why not (a) or (b).** Stated in the scope document's §3.1 and not re-argued here: (a) duplicates
the kernel's authority over what is refusable and can drift from it; (b) widens `loeres`'s public
surface, which property **F** guards, for a problem the door owns. (c) leaves the kernel the
authority on *whether* to refuse and the door the authority on *how a person is told*.

### 2.1 What the user sees

Each string below is the proposed text. Final wording is S1's and S2's business; the shape is this
RFC's.

| condition | detail |
|---|---|
| crossed bounds | `` `lower` is greater than `upper` for at least one variable, so the box this file describes contains no point at all — a transposed pair of bound arrays is the commonest cause ``, followed by `` `lower[i]` = v > `upper[i]` = w `` for the first such `i` |
| `max_iterations == 0` | `` `[config].max_iterations` is `0`, so the solve is asked to stop before it takes a step; omit the key for this door's default of `5000` `` |
| `tolerance <= 0` | `` `[config].tolerance` is not positive, and a convergence test against a non-positive tolerance can never be met; omit the key for this door's default of `1e-10` `` |
| `step_scale <= 0`, from the file | `` `[config].step_scale` is not positive, and a step of zero or less cannot make progress; omit the key to let this door compute one from the problem `` |
| a non-finite value in the file | `` `<key>[<i>]` is not a finite number, and this project solves only problems whose data is finite `` |
| §1.2's finite file | `` every value in this file is finite, but the linear term this door derives from them is not: `c = -(quadratic_diag ⊙ center)` overflowed, so the problem cannot be represented even though the file can `` |
| zero variables | `` `[problem]` describes zero variables, so there is nothing to solve `` |

**The index is appended as a second clause, never embedded**, following RFC 071 §2.1: a
`&'static str` cannot hold a runtime value, and review 180's N8 asked that the actionable clause
not trail the general one where a reordering is natural. For crossed bounds the pair *is* the
actionable part, so it leads the second clause.

### 2.2 The `step_scale` origin trap

`step_scale` is taken from `[config]` when present and from `suggested_step_scale()` when absent
(`solve.rs:231-237`), and the door already prints which applied. **A diagnosis that blamed
`[config].step_scale` for a value the user never wrote would be a new instance of the defect this
RFC repairs.** S1 must therefore:

1. carry the origin into `diagnose`, and
2. either prove that `suggested_step_scale()` cannot return a non-positive finite value for a `Q`
   that has already passed `require_symmetric` and `require_positive_semidefinite` — in which case
   the suggested branch is unreachable and a test pins that — or carry a second string naming the
   suggestion rather than the key.

**This is an obligation, not a claim.** I have not measured it, and §6 item 2 holds it.

### 2.3 The regression that must not happen

- **No exit status moves.** Every file in RFC 071 §1, the `psd-singular` accept case, §1.1's six and
  §1.3's seven keep the status they have at `0.31.0`. A test asserts the status for each, so the
  suite can tell a repair from a reordering.
- **No message that today carries a detail loses or changes it.** RFC 071's two strings and the
  all-zero objective's are untouched, and `door_precondition_refusal_findings` already holds them.
- **The fallback survives.** If `diagnose` recognises nothing, the door prints exactly today's line.
  An unreachable-in-practice kernel error must not become an unhandled case.

## 3. What a gate must assert

| # | assertion | where |
|---|---|---|
| 1 | every detail string in `loeres_cli::contract` appears in `docs/src/cli.md` verbatim, whitespace-normalised, and the count compared is printed | extend `door_precondition_refusal_findings` |
| 2 | the chapter's `[config]` table states an **admissible range** for `max_iterations`, `tolerance` and `step_scale`, not only a default | a new finding in `check_door_contract` |
| 3 | the chapter's exit-status section still says status `3` is *"out of scope"* and `4` *"unrepresentable precision"*, unchanged | `door_exit_status_findings`, already present |
| 4 | each new string occurs **exactly once** in the chapter before the clean assertion is made | the test convention RFC 071 established |
| 5 | the status of every file in §2.3's list, through the compiled door | a door integration test |

Assertion 4 is not ceremony. RFC 063's own detector fired correctly and still had the wrong scope;
counting what was examined before reporting clean is what this project substitutes for trust.

## 4. The slices

**S1 — the four `invalid_input` conditions.** §2.1's first four rows, the `diagnose` seam, §2.2's
trap settled, the chapter's ranges, gate assertions 1, 2, 4 and 5. This is exactly the scope the
owner authorized.

**S2 — the `non_finite_input` and `invalid_dimension` classes.** §2.1's last three rows, including
§1.2's false message. **Conditional on §7.1**, which is the owner's.

S1 does not depend on S2. S2 depends on S1's seam and on nothing else.

## 5. Risks

1. **A detail can be true of the class and false of this file.** The precedent is architect review
   153 M1, which is why `detail` overrides the class phrase rather than joining it. Each string in
   §2.1 is written about the condition the door actually tested, and S1's review must check each
   against a file that triggers it and a file that does not.
2. **Seven strings is seven chances to write a falsehood.** Review 180 found two of RFC 071's two
   were wrong on first writing. The mitigation is the same: every string measured against a real
   file through the compiled binary before it is reviewed, not after.
3. **A fallback that never fires is a clean result nobody earned.** §2.3's third item must be tested
   by forcing an error `diagnose` does not recognise, not by reasoning that one exists.
4. **Scope creep toward mechanism (b).** Naming the key and index for a non-finite value is
   door-side work on data the door parsed. If an implementer finds themselves adding anything to
   `loeres` or `loeres-cluster`, that is S2 turning into (b) and the slice must stop.

## 6. Obligations

1. `docs/src/cli.md` §4 gains admissible ranges; §5 is unchanged.
2. §2.2's `suggested_step_scale` question is answered by measurement before S1 is reviewed.
3. `CHANGELOG.md`'s entry states what a script reading stderr will see change, and that no status
   moves.
4. The chapter's own §6 ("What this door does not do") is re-read at S1: if S2 is declined, that
   section must say which refusals still print a code, because a silent remainder is the disclaimer
   problem one level down.

### 6.1 Why this RFC's header cites no phase

Citing `rfcs/destination-sequence.md` and a phase numeral in the `Governing scoping` field would
make `governing_scoping_findings` examine this RFC when it moves to `rfcs/done/`, and would then
require that phase's own `RFCs.` field to name `072` back. That is defensible and costs one
assertion plus one edit. It is declined for the same reason RFC 071 declined it: the governing claim
here is RFC 047's property **A** and property **B**, which are properties rather than phases, and
nothing in the sequence changes if this RFC lands.

**Unlike RFC 071's first draft of this paragraph, nothing here is asserted about the detector's
behaviour over this file without running it.** `governing_scoping_field` reads every line up to the
first blank one, so a rationale paragraph written inside the field becomes part of the citation —
which is how RFC 071's §6.1 came to be false about its own RFC. The field above contains neither
the sequence's path nor a phase numeral, and S1's handoff carries the one-line proof.

## 7. The design question that is the owner's

### 7.1 S1 only, or S1 and S2?

The authorized scope named §1.1's six files. §1.2 and §1.3 were measured **after** that
authorization, while designing this RFC, and they are the same defect class in the same printer.

**The cost of S1 only.** The door gains four sentences and keeps two tokens. The chapter must then
disclose, under obligation 4, that some refusals still print a code — and a user who transposes a
bound gets a sentence while a user who writes `nan` gets `non_finite_input`. §1.2's wrong message
stays shipped. Consequence 2 is the objection: the remainder is disclosed rather than removed.

**The cost of S1 and S2.** Three more strings, one more class of test, and one more review round.
No new API, no new key, and **the version does not change** — under mechanism (c) the kernel still
decides every status, so S1 and S2 together are still the patch already on `main`, `0.31.1`.

**My recommendation is both**, and the reason is §1.2 rather than tidiness: a message that is
merely uninformative costs a user time, and a message that is false about their own file costs them
their belief that the tool read it. That is the one item here that P5 ranks above the rest, and it
is in S2.

**Why it is yours.** It widens a slice you authorized at a stated size. I will not widen it myself.
