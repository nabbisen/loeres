# RFC 072 - A Refusal That Names What Is Wrong

**Status.** Accepted (design frozen 2026-12-15). Amendments 1 (§0.2), 2 (§0.3) and 3 (§0.4) of
2026-12-15 and 4 (§0.5) of 2026-12-16 were made while Accepted under RFC 000's in-place-amendment
rule; implementation of the amended provisions is authorized, Amendment 2's widening of S1 on the
owner's word of 2026-12-15 ("Yes. Authorized."). **S1 is implemented and accepted at architect
review 183**; S2 was written and returned **No-Go at architect review 184**, and Amendment 4 records
why.

**Design approval.** The **scope** was authorized on 2026-12-15 ("Yes.") at
`rfcs/handoffs/post-0.31.0-scope/scope-and-decision-points.md` §8 decision 1, which authorized §6 of
that document: C1 as an RFC, with mechanism **(c)** — diagnose on the refusal path only — named in
§6 item 1 and argued in §3.1. The **design was frozen on 2026-12-15** ("Yes."), answering the one
question this RFC forwarded — §7.1's — in favour of the recommendation: **S1 and S2 are both
authorized**, so the authorized surface is §2.1's **seven** rows rather than its first four, and
§1.2's false message is repaired in this cycle rather than disclosed. §7.1 keeps the question and
both of its costs as they stood when it was put.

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

## 0.2 Amendment 1 — 2026-12-15

**Defect 1.** §2's opening paragraph said the helper is *"called from six sites, of which the kernel
solve at `:286` is where every condition in §1 arrives."* Measured at `43b4192`: the six sites are
`:187`, `:191`, `:247`, `:253`, `:257` and `:285`, so the kernel solve's arm is **`:285`**, and the
second half of the sentence is not measured. `BorrowedProgram::new` (`:105-120`) performs only
`MatrixView::from_row_major`'s dimension checks, and `DenseVector::from_vec(problem.initial)`
(`:251-253`) is a refusal site of its own — so §1.3's `non_finite_input` and `invalid_dimension`
classes cannot all arrive where the sentence said they do.

**Change 1.** §2's sentence is corrected in place: the six sites are enumerated, `:285` replaces
`:286`, the claim is narrowed to §1.1's four conditions — which is all it was ever measured for —
and the remainder becomes §6's new obligation 5, which requires the sites to be measured against an
instrumented build before S2 is written. Nothing else in §2 changes; the seam, its signature and the
structural argument that no exit status can move are untouched.

**Reason 1.** When §2 was written S2 was conditional, so the sentence was true of the only
conditions then in scope. Freezing both slices (§7.1) turns it into a claim an implementer will
act on, and the site matters to the design rather than to the prose: a diagnosis can name only the
data available where the error arrives, so a string attached to the wrong site would be §1.2's
defect — a message that is false about the user's file — committed a second time by the RFC that
exists to remove it. The `:286` itself was transcribed rather than measured, which is the failure
§0.1 records one paragraph earlier about a different figure.

**Defect 2.** §2.3's second bullet said *"RFC 071's two strings and the all-zero objective's are
untouched, and `door_precondition_refusal_findings` already holds them."* It holds **two**, not
three. Measured at `43b4192`: `ALL_ZERO_OBJECTIVE_DETAIL` occurs in exactly one file — its
definition at `crates/loeres-cli/src/solve.rs:25`, a doc-comment mention at `:30` and its use at
`:243` — and **nowhere** in `xtask/src/` or in any test. It is not re-exported through
`loeres_cli::contract` (`:8-14` lists thirteen items, none of them this one), and the chapter does
not carry it: `docs/src/cli.md:110-113` paraphrases it in the second person while the constant reads
*"this objective has no curvature (`quadratic` or `quadratic_diag` is all zero), so there is no safe
step to suggest; supply `step_scale` in `[config]`"*. So one of the three detail strings a user can
be shown today is asserted by nothing, which is exactly what RFC 047 property **B** forbids and what
this RFC's own §3 assertion 1 exists to prevent for the new ones.

**Change 2.** §2.3's bullet is corrected in place and S1 gains the repair:
`ALL_ZERO_OBJECTIVE_DETAIL` is re-exported through `loeres_cli::contract` and the chapter's
paraphrase is replaced by the string itself, so assertion 1 covers every door detail string rather
than all but one. §6 gains obligation 6, because that module's own comment states a count.

**Reason 2.** The claim was written from §2.3's purpose rather than from the gate: the bullet
exists to forbid a regression, and the gate that would catch one was assumed to cover all three
strings because it covers the two the previous cycle added. That is architect review 180's N3
again — a gate claim measured by reading the RFC that introduced the gate rather than by reading
the gate. The repair is one `pub use` entry, one chapter sentence and one tuple in a loop that
already exists; it is recorded here rather than absorbed into S1 silently, because it is wider
than the authorization named and the owner is entitled to see what grew and why.

**Scope.** §2's first paragraph, §2.3's second bullet, §4's S1 entry and §6's obligation
list. No slice boundary moves, no string in
§2.1 changes, and §3's assertion texts are untouched — assertion 1's **subject** widens by one
string, because that is what re-exporting it through `contract` does. **Monotonicity (roadmap §1.5)
does not arise**:
RFC 072 has shipped nothing, no constraint of it is in `rfcs/done/`, and no released behaviour
depends on either the old sentence or the new one.

## 0.3 Amendment 2 — 2026-12-15

**Defect.** §1.1 said *"four conditions, six files"* and placed the conditions at
`crates/loeres-cluster/src/model.rs:120` and `:126` and
`crates/loeres-cluster/src/solve/projected_first_order.rs:165` and `:195`. **Those are the
unconstrained kernel's sites. The door builds a `ConstrainedProjectedConfig` and calls
`solve_constrained_projected_first_order_dyn`**, whose `InvalidInput` sites are the eight in
`crates/loeres-cluster/src/solve/constrained.rs` that §1.1 now lists. Measured at architect review
182 through a release binary built from S1's own commit, four conditions S1 did not diagnose print
the same byte-identical line: `projection_max_sweeps == 0`, a non-positive `projection_tolerance`,
a `step_scale` that is positive but at or above `2 / max diag(Q)` (RFC 032), and a constraint row
of all zeros. §1.3 likewise listed two tokens beside `invalid_input`; `overflow` is a third, and a
file with a tiny positive curvature reaches it while containing nothing that overflows — §1.2's
shape exactly.

**How the defect reached a reader.** S1 implemented §2.1 and obligation 1 as written and therefore
told the door chapter's §4 that **three** `[config]` keys carry an enforced range and that
`step_scale`'s is *greater than `0`*. Measured: five keys carry one, and `step_scale = 2.0` on a
`quadratic` of `[2,0,0,2]` is positive and refused. `door_config_ranges_findings` pinned both
sentences, so a green gate was holding a false claim about the user's own file — this RFC's subject,
produced by this RFC's repair. Review 182 is **No-Go** on that ground.

**Change.** §1.1 is restated from the kernel's own sites, with a file measured for each and the
unreachable sites named and explained rather than listed. §1.3 gains `overflow`. §2.1 gains four
rows, one of which needs a second clause carrying two numbers and another an index. **That row
first said the second clause carries *the product* and the largest diagonal**; it is corrected here
to the value and the largest diagonal, which is what
`rfcs/handoffs/072-a-refusal-that-names-what-is-wrong/corrections-handoff.md` §2 asked for and what
S1 built. The implementer found the divergence between this RFC and that handoff and said which
they had followed rather than choosing silently (architect review 183 §3). §4's **S1
widens to all eight `invalid_input` conditions**, authorized 2026-12-15 ("Yes. Authorized."), on
the ground that the four new ones are the same error code through the same seam while S2's classes
are different codes needing their own measurement. §6 obligation 1 now names five keys, gives
`step_scale`'s true bound, and forbids both of the sentence shapes review 182 found.

**Reason.** An enumeration taken from the files its author happened to write is an absence claim
with no search behind it, and this project has a standing rule about those. The six files were
real and the measurement of each was sound; what was never done was to ask the kernel which
conditions exist. The cost of not asking was not a wrong count in a design document — it was two
false sentences in the book, written by an implementer who had no reason to doubt the table and
asserted by a gate that cannot tell presence from truth.

**Scope.** §1.1, §1.3, §2.1, §4's S1 entry and §6 obligation 1. **The mechanism is untouched**:
(c) still diagnoses after the refusal is decided, `diagnose` still cannot produce an error, no exit
status moves, no public API or `[config]` key is added, and the version is still the `0.31.1`
already on `main`. S2's boundary is unchanged — `non_finite_input`, `invalid_dimension` and now
`overflow`. **Monotonicity (roadmap §1.5) does not arise**: nothing of this RFC has shipped, and
the behaviour S1 landed in `102a1fc` is a strict subset of what the amended §4 requires.

## 0.4 Amendment 3 — 2026-12-15

**Defect.** Two, both created by Amendment 2 and both found while preparing S2.

1. §4's S2 entry named *"§2.1's last three rows."* Amendment 2 appended four rows to that very
   table, so the last three became **S1's**. A positional reference into a table an amendment may
   extend is a claim whose subject moves; `rfcs/deferral-register.md` D12 records the same lesson
   about line numbers into a file that grows.
2. Amendment 2 added `overflow` to §1.3 and said in its own scope paragraph that S2 covers it, but
   gave it **no row in §2.1 and no mention in §4's S2 entry** — so one of the three classes S2 is
   said to cover had no proposed text. Measured at architect review 183, the token also has
   **three** origins rather than the one §1.3 named: `quadratic`'s row sum of absolute values
   overflowing in `curvature_bounds`, the suggested step's reciprocal overflowing in `checked_div`,
   and a `constraint_matrix` row's squared norm overflowing in the kernel's row-norm block. The
   discriminating measurement is the second: `quadratic = [1e-310]` refuses, and the same file with
   `[config].step_scale` supplied **solves**.

**Change.** §4's S2 entry names its rows by condition instead of position and names all three
classes; §1.3's `overflow` row is restated with the three origins and the file that isolates each;
§2.1 gains three rows, one per origin, each opening with §1.2's own *"every value in this file is
finite, but …"* because they are the same defect in the same family.

**Reason.** Both defects are the same mistake in different clothes: a statement written once and
not re-read when the thing it describes changed underneath it. Amendment 2 extended §2.1 and did
not check what indexed §2.1; it added a token to §1.3 and did not check what §2.1 owed that token.
This RFC exists because a door told a user something untrue about their own file, and a design
document that says *"the last three rows"* when they are a different three is the same failure with
a maintainer as its reader instead of a stranger — Consequence 1 ranks it lower, not acceptable.

**Scope.** §1.3's `overflow` row, §2.1's row list, and §4's S2 entry. **S1 is untouched and is
accepted at architect review 183.** No mechanism changes, no exit status moves, no public API or
`[config]` key is added, and the version is still the `0.31.1` already on `main`. S2's three classes
are unchanged in kind; what changes is that each now has text to review. **Monotonicity (roadmap
§1.5) does not arise**: S2 has not been written and nothing of it has shipped.

## 0.5 Amendment 4 — 2026-12-16

**Defect.** Two, both found by architect review 184 while reviewing S2 as submitted.

1. **§1.3's enumeration of the classes was incomplete, and S2 was built on it.** It named
   `non_finite_input`, `invalid_dimension` and `overflow`; the door also reaches
   **`numerical_domain`**, from at least three file shapes whose every value is finite (§1.3's new
   row). The cause is this RFC's own lesson applied one level too shallow: §0.3 learned to
   enumerate `InvalidInput`'s conditions *from the kernel's sites rather than from files*, and then
   §1.3 enumerated the remaining **classes** from files again. The nine sites were never hidden —
   `constrained.rs`'s module comment states the mapping at `:29-30`, and the door's own
   `solve.rs:429-434` names *"the kernel's own `NumericalDomain` (exit `4`)"* in a comment — so
   this was a reading nobody did, not a fact nobody could get.
   **What it cost:** S2 wrote the gap into `docs/src/cli.md` §6 as a positive claim that four codes
   are the only ones a file can reach, *and* told the reader that seeing one bare is a bug to file;
   it deleted a regression test on the strength of that claim; and it recorded the claim in two
   test comments as *"`grep`, not reasoning."* A user with a badly scaled one-variable problem
   meets the bare line and is told to report a correct refusal as a defect — Consequence 1's
   highest rank, and the exact failure this RFC exists to remove.
2. **§2.1 specified a second clause's content and never its rendering.** It said *"with the
   curvature bound as the second clause"*; `1e-310` printed in decimal is a 400-character line.
   The implementation is faithful to the row, so the row is the defect.

**Change.** §1.3 gains a fourth class with its three measured shapes and its nine sites; §2.1 gains
one row for it, deliberately with **no second clause**, because nothing honest can go in one; §2.1
gains a rendering rule for extreme `f64` clauses; §4's S2 entry names four classes.

**Reason.** A refusal class the door can reach and the chapter denies is worse than the silence
this RFC started from: silence leaves a reader puzzled, while a false enumeration sends them to
file a bug against correct behaviour. And the fifth class is cheap — one constant, one paragraph,
one gate row, one proof — precisely because no honest second clause exists for it, so carrying it
now rather than opening a deferral row costs less than the row would.

**Scope.** §1.3, §2.1 (one row plus the rendering rule) and §4's S2 entry. **S1 is untouched and
remains accepted at architect review 183.** No mechanism changes: the door still reads only what it
already has, and §0's mechanism (b) stays unauthorized — which is exactly why the new row carries
no second clause. No exit status moves (`numerical_domain` is already exit `4`), no public API or
`[config]` key is added, and the version is still the `0.31.1` already on `main`. **Monotonicity
(roadmap §1.5) does not arise**: nothing of S2 has shipped.

## 1. The defect, measured through the installed binary

Every line below was produced by `0.31.0` installed from crates.io into an isolated root, run
without a pipe, on 2026-12-15.

### 1.1 Eight conditions, eleven files, one line

**Restated by §0.3 from the kernel's own `InvalidInput` sites.** The first draft of this table
enumerated six files someone had written; this one enumerates the sites of the kernel the door
actually calls, `solve_constrained_projected_first_order_dyn`, and gives a file for each. Every row
was measured 2026-12-15 through a release binary, without a pipe.

| the condition | site | a file that reaches it |
|---|---|---|
| `max_iterations == 0` | `crates/loeres-cluster/src/solve/constrained.rs:109` | `[config] max_iterations = 0` |
| `projection_max_sweeps == 0` | the same line, the second half of its `\|\|` | `[config] projection_max_sweeps = 0` |
| `tolerance <= 0`, finite | `:116`, first element of its loop | `[config] tolerance = 0.0`; `[config] tolerance = -1.0` |
| `projection_tolerance <= 0`, finite | `:116`, second element | `[config] projection_tolerance = 0.0`; `= -1.0` |
| `step_scale <= 0`, finite, from the file | `:655` | `[config] step_scale = 0.0`; `= -0.5` |
| `step_scale * max diag(Q) >= 2` | `:695` — **RFC 032**: a step at or above `2/L` is provably divergent | `[config] step_scale = 2.0` with `quadratic = [2,0,0,2]` |
| `lower[i] > upper[i]`, both finite | `:706` | `lower = [1,1]`, `upper = [-1,-1]` |
| a constraint row whose squared norm is `0` | `:728` | `constraint_matrix = [0,0]` with `constraint_rhs = [1]` |

**Every one of those eleven files printed `loeres: refused (an out-of-scope file): invalid_input`,
byte for byte, at exit `3`.** Those eight are the whole of `constrained.rs`'s `InvalidInput`
surface. The other `InvalidInput` sites in the workspace are not reachable through this door:
`projected_first_order.rs:103` and `:296` are about `provided_evidence`, which the door never
supplies; `model.rs:120` and `:126` belong to `ProjectedFirstOrderConfig::validate`, the
**unconstrained** kernel's own config — the door builds a `ConstrainedProjectedConfig`, so those
two were never its sites, which is the first draft of this table's plainest error; and
`validation_cache.rs:150`, `:157` and `:158` concern trusted finite evidence, which the door
forgoes by passing `ClusterValidationPolicy::ValidateAllInputs`
(`crates/loeres-cli/src/solve.rs:327`). The `0.31.0` baseline for all eleven files is the same
line; none of this is a regression, and S1 closes all eight (§0.3, authorized 2026-12-15).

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
| `numerical_domain` | `4` | **Added by §0.5**, measured at architect review 184 from three file shapes — `quadratic = [1e308]` with `initial = [5.0]` inside `±5`; `quadratic = [2,0,0,2]` with `lower`/`upper` at `±1e308`, `linear = [-1e308, -1e308]` and `initial = [1e308, 1e308]`; and the sugar form `quadratic_diag = [1e308]`, `center = [1.0]`, `initial = [1e200]`. Every value in all three is finite and so is everything the door derives from them; what is not finite is a value computed **during** an iteration. **Nine** sites, all in-loop finiteness guards: `crates/loeres-cluster/src/solve/constrained.rs:298 :361 :372 :391 :396 :722 :765 :769 :778`, which that file's own module comment states at `:29-30` (*"in-loop finiteness is never skippable and maps to [`SolverError::NumericalDomain`]"*) |
| `overflow` | `4` | **three** origins, measured at architect review 183, each from a file whose every value is finite. (i) `quadratic`'s own row sum of absolute values overflows — `quadratic = [1e308, 1e308, 1e308, 1e308]`, which is symmetric and positive semidefinite and so reaches `curvature_bounds`. (ii) the suggested step's reciprocal overflows — `quadratic = [1e-310]` with no `[config].step_scale`; supplying one **solves**, which is what isolates this origin. (iii) a `constraint_matrix` row's squared norm overflows — `constraint_matrix = [1e308, 1e308, 1.0, 0.0]`. **Added by §0.3 as one origin; corrected to three by §0.4.** Nothing in any of the three files overflows, so this token is false about the file in §1.2's way |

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
`refused(error)` (`:289`), called from six sites — `:187`, `:191`, `:247`, `:253`, `:257`
and `:285`.
The diagnosis happens in that helper and nowhere else, which is what lets one seam serve every site.
§1.1's four conditions arrive at the kernel solve's arm (`:285`); **which site each of §1.3's two
classes reaches is not measured here** and is §6 obligation 5's, because a diagnosis can name only
what the data at its own site shows (amended — §0.2):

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
| `projection_max_sweeps == 0` (§0.3) | `` `[config].projection_max_sweeps` is `0`, so each projection is asked to stop before it takes a sweep; omit the key for this door's default of `100000` `` |
| `projection_tolerance <= 0` (§0.3) | `` `[config].projection_tolerance` is not positive, and a projection is converged only when three quantities are *within* it, which a non-positive value makes impossible; omit the key for this door's default of `1e-10` `` |
| `step_scale` too large (§0.3) | `` `[config].step_scale` is at or above `2` divided by the largest diagonal entry of `quadratic`, where a projected gradient step is provably divergent (RFC 032); omit the key to let this door compute one from the problem `` — with the value and the largest diagonal as the second clause, raw: a reader given the product and one of its factors has to divide to recover the other, and the clause exists so they can see which number to change |
| a value computed during the solve (§0.5) | `` every value in this file is finite, and so is everything this door derives from it, but a value computed during the solve is not: this problem's numbers are too large for this door's arithmetic to carry through an iteration — scale the problem down, or narrow `lower` and `upper` `` — **no second clause**: the iteration state is gone by the time the refusal is printed, and reaching for it would be mechanism (b), which §0 does not authorize. One sentence covers all nine sites because all nine mean the same thing |
| a derived curvature bound that overflows (§0.4) | `` every value in this file is finite, but the curvature bound this door derives from `quadratic` is not: one row's sum of absolute values overflows, so no step size can be derived from it `` — with the row's index as the second clause |
| a derived step that overflows (§0.4) | `` every value in this file is finite, but `quadratic`'s curvature is so small that the step this door would suggest — `1` divided by that curvature bound — is not representable; supply `step_scale` in `[config]` `` — with the curvature bound as the second clause |
| a derived constraint-row norm that overflows (§0.4) | `` every value in this file is finite, but the squared norm of one `constraint_matrix` row is not: its entries' squares sum past what a number can hold, so the projection cannot use that row `` — with the row's index as the second clause |
| an all-zero constraint row (§0.3) | `` row `i` of `constraint_matrix` is all zeros, and this door's projection needs every row to have a direction; a row that constrains nothing is removed rather than written as zeros `` — with `i` as the second clause |

**The index is appended as a second clause, never embedded**, following RFC 071 §2.1: a
`&'static str` cannot hold a runtime value, and review 180's N8 asked that the actionable clause
not trail the general one where a reordering is natural. For crossed bounds the pair *is* the
actionable part, so it leads the second clause.

**A second clause's rendering is chosen by magnitude, not by which field it is (§0.5, corrected at
architect review 185).** A `f64` second clause is printed for a person to read on one terminal
line, and a subnormal printed in decimal is not one: `1e-310` rendered that way runs past 400
characters, every one of them a zero. But `2.0` rendered as `2e0` is a number the reader typed
shown back in a form they did not write. So: `{}` for `0` and for any magnitude in `1e-4 ..=
1e6`, `{:e}` outside it, whatever the field. Indices stay as they are.

This replaces §0.5's first rule, which named *"a curvature bound, a `step_scale` or any other value
whose magnitude the file controls"* for `{:e}` and in the next sentence exempted *"a bound the user
typed and will recognise"* — `step_scale` is both, so the rule contradicted itself on the one field
it named, and S2 resolved the contradiction the only way it could, by following the explicit
mention. **The threshold must be proved at its own edge in both directions**, not only at the
extremes.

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
- **No message that today carries a detail loses or changes it.** RFC 071's two strings are
  untouched and `door_precondition_refusal_findings` holds both. The all-zero objective's string is
  untouched in the code and is **not** held by that gate (§0.2 defect 2); S1 brings it under
  assertion 1 rather than leaving the one pre-existing door string unasserted.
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

**S1 — the `invalid_input` conditions, all eight of them (§0.3).** §2.1's first four rows and its
last four, the `diagnose` seam, §2.2's trap settled, the chapter's ranges for **five** keys, gate
assertions 1, 2, 4 and 5. Four of the eight were authorized with the original scope; the other four
were authorized on 2026-12-15 ("Yes. Authorized.") after architect review 182 measured them, on the
ground that they are the same error code through the same seam while S2's are different codes
needing their own measurement. It also re-exports `ALL_ZERO_OBJECTIVE_DETAIL` through
`loeres_cli::contract`
and replaces the chapter's paraphrase with the string itself, so assertion 1 covers every door
detail string rather than all but one — one `pub use` entry, one chapter sentence and one tuple in
an existing loop (§0.2 defect 2).

**S2 — the `non_finite_input`, `invalid_dimension`, `overflow` and `numerical_domain` classes
(§0.5).** Named by condition
rather than by position (§0.4): §2.1's rows for *a non-finite value in the file*, *§1.2's finite
file*, *zero variables*, and the three *derived … that overflows* rows — **six** rows, including
§1.2's false message, which is the reason this slice was authorized at all. Gate assertions 1, 4 and
5 extended to them, and the chapter's §6 re-read against what remains. **Authorized 2026-12-15**
with S1, on §7.1; the `overflow` class is the same defect as §1.2's — a derived value's problem
reported as the user's — and is carried here rather than deferred. `numerical_domain` joins them on
the same ground (§0.5): it is one more row, one constant and no second clause, and leaving it out
would mean the chapter could not say what §6 now tries to say.

S1 does not depend on S2. S2 depends on S1's seam and on nothing else. They are nonetheless **two
review rounds, in that order** — §7.1 priced the pair as *"one more review round"*, and §5 risk 2 is
the reason: seven strings offered for review at once is the condition under which review 180 found
both of RFC 071's two wrong. S1 is reviewed and accepted before S2 is written.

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

1. `docs/src/cli.md` §4 gains admissible ranges for **five** keys — `max_iterations`,
   `tolerance`, `projection_max_sweeps`, `projection_tolerance` and `step_scale` — and
   `step_scale`'s is `0 < step_scale < 2 / max diag(quadratic)`, not merely *positive*
   (§0.3). **No sentence there may claim a set is complete unless it is**, and a necessary
   condition may not be presented as the admissible range: review 182 found both in the first
   attempt, and a gate was pinning them. §5 is unchanged.
2. §2.2's `suggested_step_scale` question is answered by measurement before S1 is reviewed.
3. `CHANGELOG.md`'s entry states what a script reading stderr will see change, and that no status
   moves.
4. The chapter's own §6 ("What this door does not do") is re-read at **S2**, where the remainder is
   finally known. With both slices authorized, every refusal §1 measured carries a detail, so that
   section must either name a refusal that still prints a code or state that none does — measured,
   not assumed. Any remainder left silent is the disclaimer problem one level down.
5. **Which `refused` site each of §1.3's classes arrives at is measured before S2 is written**, by
   running §1.2's and §1.3's files against an instrumented build rather than by reading the call
   graph. `BorrowedProgram::new` (`:105-120`) performs only `MatrixView::from_row_major`'s dimension
   checks and `DenseVector::from_vec(problem.initial)` (`:251-253`) is a site of its own, so more
   than one site is in play and they do not see the same data. A detail string that names a key its
   site cannot see would be §1.2's defect committed a second time.
6. **`crates/loeres-cli/src/contract.rs`'s module comment states a count** — *"Exactly these
   fourteen"* (`:5-6`) — and every re-export changes it. A stale count in the module whose whole
   purpose is that the gate reads constants *"rather than against a resemblance of them"* (`:3-4`)
   would be this RFC's own subject one layer in.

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

## 7. The design question that was the owner's, and how it was answered

### 7.1 S1 only, or S1 and S2?

**Answered 2026-12-15 ("Yes."): both.** S2 is authorized with S1 and is no longer conditional. §4
records the order and why the pair is still two review rounds; obligation 4 moves to S2 with the
remainder it was written to catch. The question and both costs stay below exactly as they were put,
because a decision is auditable only beside the alternative it declined.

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
