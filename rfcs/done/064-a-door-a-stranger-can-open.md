# RFC 064 - A Door A Stranger Can Open

**Status.** Implemented (v0.28.0). Amendment 1 was made while Accepted, under RFC 000's in-place-amendment rule.

**Author tier.** `architect`.

**Governing scoping.** RFC 047 properties **A**, **D** and **E**, and
`rfcs/destination-sequence.md` Phase III, *the front door's contract* — its remaining half, the
exit statuses and the door itself. The owner authorized
`rfcs/handoffs/release-0.28.0/scope-and-decision-points.md`'s D1 and D2 on 2026-12-07: the front
door is the next step, and the release carrying it is published. **Implementation is not
**The owner accepted this RFC on 2026-12-07.** It was drafted in `rfcs/proposed/` and moved to
`rfcs/accepted/` in the same commit that recorded §9's four measurements, so the design is frozen
with its facts measured rather than frozen first and amended afterwards — RFC 058 was frozen with
one measurement open and carried six amendments, two of which falsified figures in a fact table
its implementer had been told to rely on. Implementation is authorized from here, under RFC 000's
five-folder variant.

**This is a minor.** It adds a binary a user runs and one public function to `loeres`. Additive
public API is permitted in a minor by Semver 2.0.0 clause 7, and it is a stability obligation
**incurred rather than avoided** — RFC 058 A5.1 made that point about its own two new symbols and
it applies again here, so it is stated rather than left to be noticed.

## 0.1 Amendment 1 (2026-12-07)

**Defect.** §3.1 states that `[config]` is optional and that *"each default is stated normatively
in the book"*. Measured while writing the implementation handoff, which is a measurement pass and
not a transcription: the library states that **there is no default**, and §3.1 owed an account of
what the door's own defaults then are. **Change.** §3.1's defaults are named and sourced, and a
normative success condition is added that makes stating them legitimate. **Reason.** RFC 047 §4:
no claim without a gate. A default is a claim the user acts on without reading it.

### A1.1 What was measured

1. `ConstrainedProjectedConfig<S>` derives **`Clone, Copy, Debug` and nothing else** — there is no
   `Default` impl anywhere in `crates/loeres-cluster/`. Its four fields are exactly §3.1's four
   non-`step_scale` `[config]` keys: `max_iterations`, `tolerance`, `projection_max_sweeps`,
   `projection_tolerance`.
2. `projection_max_sweeps`'s own doc comment is explicit: *"**The cap must suit
   `projection_tolerance`.** Dykstra converges linearly at a rate set by the angles between
   constraint normals, so tight tolerances need far more sweeps than loose ones (roughly 2700 at
   `1e-12` on the review-054 polytope). **There is no default**; a cap that is too small is not an
   error, it is reported as `projection_cap_hits > 0` and a non-zero `max_constraint_violation`."*

So **every default the door states is the door's own claim**, not a value it inherits — and the one
the library singles out has a failure mode that is *silent by design*: a too-small cap returns an
answer that violates the user's constraints, with the evidence in two fields nobody is obliged to
read.

### A1.2 The success condition that makes a default legitimate

Added to §3.1 as normative:

> **The door reports status `0` only if `projection_cap_hits == 0` and `max_constraint_violation
> <= projection_tolerance`.** Otherwise it reports status `1`, prints both numbers, and names
> `projection_max_sweeps` and `projection_tolerance` as the two keys that bound them.

This is what reconciles a stated default with the library's *"there is no default"*. The library's
sentence is about the **value**, and it is right: the door cannot know the geometry. What the door
can guarantee is that **an inadequate default becomes a refusal rather than a wrong answer**, and
that is assertable, which is what RFC 047 §4 demands of a claim.

`max_constraint_violation` is printed on **every** run, success included. It is the user's evidence
that the answer they were given satisfies the constraints they wrote, and property **B** is the
reason it is not printed only on failure.

### A1.3 The defaults, sourced rather than chosen

Measured over the corpus on 2026-12-07 and stated so a reader can see they were not invented:

| key | default | corpus support |
|---|---|---|
| `max_iterations` | `5000` | 48 of 65 fixtures |
| `tolerance` | `1e-10` | 31 of 65, against `1e-12` at 21 and `1e-6` at 13 |
| `projection_max_sweeps` | `100000` | **51 of the 52** fixtures that have constraints; the 52nd uses `300` |
| `projection_tolerance` | `1e-10` | 31 of 52, against `1e-13` at 21 |

The pairing is consistent rather than coincidental: `100000` sweeps is used with both
`projection_tolerance` values, including the tight `1e-13`, which is the case the library's doc
comment warns needs the most sweeps.

### A1.4 `infeasibility_evidence` is not surfaced

`ConstrainedSolveRecord` carries `infeasibility_evidence: bool`, and the door **does not print it,
report it, or map it to a status**. Its own doc comment disqualifies it: *"not a status and not a
proof"*, and *"wrong in **both** directions"* — set for only 15% to 45% of random infeasible
polytopes depending on the cap, and set on *feasible* problems in a measured fraction of
near-parallel and thin-sliver trials. A line saying *"your constraints may be infeasible"* that is
wrong in both directions is a claim without a gate and the confusion property **D** forbids. Noted
here so its absence from the output is a decision rather than an oversight.

### A1.5 Scope of this amendment

§3.1's `[config]` paragraph and §3.2's output requirements only. No property is restated, the exit
statuses are untouched, and §9's four measurements stand. This RFC remains **Accepted (design
frozen 2026-12-07)**; when it moves to `rfcs/done/`, its Status line must name this amendment, as
RFC 000's rule requires and `check-rfcs` asserts for `done/`.

## 1. Summary

Property **A** — *"A stranger solves **their own** problem without writing Rust and without
cloning the repository"* — is the only one of RFC 047's seven properties that no slice has moved.
RFC 058 settled the contract a door would need and said in its own summary that it shipped no
door: *"No `[[bin]]`, no new published crate."*

This RFC ships the door. A new published crate `loeres-cli` installs a binary that reads a **stated
subset** of RFC 058's grammar, solves, prints the result and the settings it used, and exits with
one of six statuses. Every refusal it gives is in the vocabulary `loeres` already defines, and the
mapping from error to status lives **inside `loeres`**, where match exhaustiveness is enforceable
by the compiler rather than by a count that can drift.

Two things this RFC does **not** inherit from its scoping and must decide, both found by
measurement rather than by reading specifications: the corpus grammar is **not** writable by a
stranger (§2.3), and the one `[config]` key a newcomer cannot choose has no safe default for a
purely linear objective (§3.2).

## 2. The gap, measured

### 2.1 Property A has never moved

RFC 047 §3's seven properties, against the tree at `837d56c`: **B** is asserted by twenty gates,
**C** by RFC 028's anchor across thirteen releases, **D** by RFC 058 S3's enumerated vocabulary,
**E** by RFC 058 S1's general objective form, **F** by `zero-bleed` and `size-budget`, **G** by
`doc-currency`. **A** has nothing. A stranger today must clone the repository, write Rust against
five traits, and build. Every property except the first is partly machine-held; the first is not
held at all.

### 2.2 RFC 058 left exactly two things

`rfcs/destination-sequence.md` Phase III names four elements. RFC 058 landed three — the format
states the class, symmetry became a validation dimension, the refusal vocabulary is enumerated and
asserted against `SolverError` in both directions, and the specified grammar is bound to the corpus
grammar by one gate. **Remaining: the exit statuses, and the door.**

### 2.3 The corpus grammar cannot be handed to a stranger, measured against a real file

`conformance/smoke/qp-linear-2d-psd-singular-negative-pivot-001.toml` carries **eleven** top-level
keys. Nine are test-harness metadata — `fixture_contract`, `fixture_id`, `suite`, `problem_class`,
`solver_family`, `scalar_family`, `validation_state`, `conformance_groups`, `variant`. It then
carries an **`[expected]`** table stating the solution, the status and the termination reason, and
a `[tolerance]` table of comparison tolerances.

**A stranger cannot write `[expected]`: it is the thing they came to find out.** So the door's
format is not the corpus file. RFC 047 §3.1 stated the hazard before this was measured — *"two
TOML formats that look alike and differ subtly is the confusion property D forbids, and it would be
this project's own doing"* — and §3.1's own prescription is the design: the door's format is **its
own contract**, related to the corpus by an **asserted gate** rather than by resemblance, which is
Phase III's own *"asserted by a gate rather than resembled"*.

### 2.4 Publication is part of this design, not adjacent to it

The newest published version of every crate is `0.27.0`; `0.27.1` and `0.27.2` are distributed and
not published. **A door shipped in an unpublished release reaches no user**, so property A would
not move and this RFC's whole claim would be false. The owner answered D2 on 2026-12-07 — the
release carrying the door is published — and that answer is a **precondition of this RFC's
summary**, not a release-process detail. If it is withdrawn, §1's claim must be withdrawn with it.

The channel this uses is `cargo install`, and it is the one channel that does not wait on
RFC 047 §5 item 2's undecided binary-identity question, measured: `cargo package` emits
`.cargo_vcs_info.json` carrying a `sha1` equal to the packaged revision exactly, and packaging a
dirty tree adds `"dirty": true` automatically, so the provenance claim **self-marks when it is not
trustworthy**. The chain is `.crate` → `sha1` → revision → `git archive --format=tar | sha256sum`
→ the anchor the release page states, and a user with `git` and `sha256sum` can walk it. It is
**provenance, not byte identity**: no hash equality between a `.crate` and the anchor is possible
or may ever be claimed, because the `.crate` holds one crate's subtree with `Cargo.toml` rewritten.

## 3. Design

### 3.1 S1 — the file a stranger writes

Two tables, and **nothing else at the top level**:

```toml
[problem]
lower = [0.0, 0.0]
upper = [1.0, 1.0]
quadratic = [3.0, 1.0, 1.0, 2.0]
linear = [-1.5, 0.0]
constraint_matrix = [1.0, 1.0]
constraint_rhs = [10.0]
```

- `lower`, `upper` — **required**, equal length, and that length **is** `n`.
- `quadratic` (`n²`, flat row-major, RFC 058 S1's convention unchanged) with `linear` (`n`); **or**
  the sugar `quadratic_diag` (`n`) with `center` (`n`) — **first-class, not a legacy path**: §9 M3
  measured the sugar in **61** of 65 fixtures against the general form's **4** — under RFC 058 S1's
  normative translation
  `Q = diag(quadratic_diag)`, `c = −(quadratic_diag ⊙ center)`. **Both forms present is refused**,
  per RFC 058 S1, which also fixes the objective-value convention the translation drops.
- `constraint_matrix` with `constraint_rhs` — **both or neither**. `m` is `constraint_rhs`'s
  length; `constraint_matrix`'s length must be `m·n`.
- `initial` — optional. Default **stated normatively**: the componentwise clamp of the zero vector
  into `[lower, upper]`. Deterministic, always inside the box, independent of the problem's scale.
  **It need not satisfy `Ax ≤ b`, and the specification says so in the user's vocabulary.** §9 M4
  measured that the default violates a linear row in **17 of the 52** fixtures that have both a box
  and constraints — and that **16 of those 52 fixtures ship an `initial` of their own that is
  equally infeasible, 12 of them expected to converge.** An infeasible start is ordinary here; the
  projection is what makes it feasible. What the door must not do is imply the start was feasible.

**There is no `dimension` key and no `constraints` key.** This is the sharpest single improvement
over the corpus format and the reason is the owner's second objective directly: a redundant key is
a thing a user can contradict, and a user who contradicts it has written a file that is wrong in a
way they cannot see. Lengths cannot disagree with themselves. Where two arrays do disagree, the
refusal already exists and already carries both numbers — `SolverError::DimensionMismatch { lhs,
rhs }`.

`[config]` is **optional and every key in it is optional**: `max_iterations`, `tolerance`,
`step_scale`, `projection_max_sweeps`, `projection_tolerance`. Each default is stated normatively
in the book and **printed in the output**, so the run is reproducible from what the user sees
rather than from what they remember. **The defaults are the door's own claim, not the library's —
there is no `Default` impl — and they are legitimate only under the success condition
`## 0.1 Amendment 1` adds:** status `0` requires `projection_cap_hits == 0` and
`max_constraint_violation <= projection_tolerance`, so an inadequate default becomes a refusal
rather than a wrong answer. A1.3 sources each value.

**Unknown keys are refused, not ignored.** A misspelled key that is silently dropped gives the user
a confident answer to a problem they did not pose, which is the confusion property **D** forbids.
The refusal names the key.

**A conformance fixture is recognized and refused by name.** A file carrying `[expected]`,
`fixture_id`, `fixture_contract` or `conformance_groups` gets a refusal that says it is a
conformance fixture rather than a problem file, and names what to remove. RFC 047 §3.1 predicted
exactly this collision; the door handles it explicitly instead of letting the user discover it as
a parse error about a key they did not know was special.

### 3.2 S2 — the step the file does not state

`step_scale` is a convergence knob a newcomer has no basis to choose. `loeres` already exposes
`suggested_step_scale` (`crates/loeres/src/problem.rs:310`): `1/U`, provably inside
`(0, 2/λ_max)` for symmetric positive semidefinite `Q`, *"always safe, never optimal"*.

Its own doc comment constrains how this may be used: **"Nothing calls this on the caller's behalf.
The kernels take the step they are given; substituting one silently would change results for
existing callers."** The door is not an existing caller, so it may call it — but *silently* is the
word that matters, so:

**When `step_scale` is absent, the door uses `suggested_step_scale` and prints the number together
with where it came from.** The user is never left to infer which step produced their answer.

**On status `1`, the door prints `projection_cap_hits`.** `suggested_step_scale`'s own doc comment
names it as what tells the two non-convergence causes apart — *"nonzero for the former, zero for the
latter"*, the projection's sweep cap against the outer iteration cap. §9 M4 measured that the
default start is often infeasible against the linear rows, so the projection is doing real work on
an ordinary run, and a user told only *"not converged"* could not tell which cap they hit or which
`[config]` key to raise.

**The case this RFC must decide rather than inherit.** An all-zero `Q` — a purely linear objective,
an ordinary thing for a user to write — makes `suggested_step_scale` return
`SolverError::NumericalDomain` **by design**, because with no curvature there is no stability upper
bound at all and the right scale comes from the problem's *extent* rather than its curvature
(RFC 039). §7 D-c carries the two options. Guessing here would make a linear objective either fail
to converge or appear to, and neither failure would be visible to the user who wrote the file.

### 3.3 S3 — six statuses, and the mapping held where exhaustiveness is enforceable

| status | meaning | decided by |
|---|---|---|
| `0` | solved, and the convergence claim holds | the solve |
| `1` | **not converged** — a first-class answer, not a failure of the tool | the solve, not `SolverError` |
| `2` | **usage** — the command line itself was wrong, before any file was read | `clap`, unoverridden |
| `3` | **out of scope** | `refusal_class` |
| `4` | **unrepresentable precision** | `refusal_class` |
| `5` | **operational** | `refusal_class` |

Contiguous, one meaning each, nothing negative and nothing at `255`.

**`2` is usage because a measurement said so, not because the table reads better that way.** This
RFC's draft put usage at `5` and *out of scope* at `2`. §9 M1 then measured what the chosen parser
actually does: `clap` exits **`2`** on an unrecognised argument, by its own default. Two
resolutions were available — override `clap` with `try_get_matches` and exit `5`, or adopt its
status and renumber. **Renumbering is taken.** Overriding a library's conventional exit status to
preserve a table this RFC had already written is the wrong direction: `2` for a usage error is what
`clap`-based and GNU tools do, a user and their script already expect it, and the override is one
more thing an implementer can forget — at which point a usage error and an out-of-scope file would
share a status, which this table's own rule forbids. `sysexits`' `EX_USAGE = 64` is rejected for the
reason it always was: mixing two numbering conventions in a six-row table is a question the table
would make its reader ask.

**The placement of the mapping is forced, not chosen.** `crates/loeres/src/error.rs:16` carries
`#[non_exhaustive]` on `pub enum SolverError`, which blocks exhaustive matching from outside the
defining crate. RFC 058 A5.1 recorded this being discovered the hard way — *"The implementer's
first draft, in `xtask`, failed to compile with `E0004`"* — for the same reason. So:

```text
loeres:       pub const fn refusal_class(err: SolverError) -> RefusalClass
              RefusalClass = Scope | Precision | Operational      (exhaustive, no wildcard arm)
loeres-cli:   Scope -> 3, Precision -> 4, Operational -> 5
```

The classification lives in `loeres` because it is a statement about `loeres`'s own errors; the
**process exit numbers live in the door**, because a process exit status is not a kernel concept —
and M1's renumbering is the proof that this split was the right one: the numbers moved and
`refusal_class` did not have to.
That split is deliberate and keeps what reaches `loeres` to the smallest thing that is genuinely
about `loeres`.

**The classes are closed while the variants are not.** Adding a `SolverError` variant cannot
renumber a status, which is what `#[non_exhaustive]` exists for — and adding one without deciding
its class is a **compile error**, which is what *"no producible refusal goes unnamed"* already
means for `refusal_vocabulary_case`.

The thirteen variants, assigned variant by variant and **not** read off
`refusal_vocabulary_case`'s prose:

| class | variants |
|---|---|
| `Scope` | `InvalidInput`, `DimensionMismatch`, `InvalidDimension`, `UnsupportedProblemStructure` |
| `Precision` | `NonFiniteInput`, `NumericalDomain`, `Overflow`, `SingularMatrix`, `IllConditioned` |
| `Operational` | `WorkspaceTooSmall`, `Cancelled`, `BackendUnavailable`, `InternalInvariantViolation` |

Four plus five plus four is thirteen, which is every variant. **`refusal_vocabulary_case`'s text
cannot be the input to this table**: it returns eight distinct strings, seven of which carry a
group prefix, and the eighth — for `UnsupportedProblemStructure` — reads *"both objective forms
present, or an asymmetric Q, or a problem outside this class"* and names no group. It is the
refusal RFC 058 S1 exists to produce, and a mapping derived by reading those strings would misfile
precisely it. `UnsupportedProblemStructure` is `Scope` **by decision**, recorded here so the
decision is visible rather than implicit in a prefix match.

A test **inside `loeres`** asserts `refusal_class` and `refusal_vocabulary_case` agree variant by
variant. Both are exhaustive there, so the two cannot drift. It cannot live in
`xtask/src/checks/refusal_vocabulary.rs`, which is `#![cfg(test)]` and says in its own header that
it is **not a gate**.

### 3.4 S4 — where the door lives

A new published crate `loeres-cli`, installing a binary named **`loeres`**. A user types the
project's name; they do not type `-cli`. The crate and the command differing is stated once, in the
install snippet, which property **B** requires a gate to assert.

Argument parsing: `clap` with `default-features = false` and features `std, help, usage,
error-context` — measured at **4** crates (`clap`, `clap_builder`, `clap_lex`, `anstyle`), against
**17** with `derive` and **0** hand-rolled. Taken because it owns exactly **one** of the six
statuses — `2`, the command line itself being wrong — which is the only class **not** in this
project's refusal vocabulary, and which §9 M1 measured `clap` already exiting with, so the door
**inherits** that status rather than imposing one. Every refusal that speaks about the user's *problem* stays ours,
derived from `SolverError`. The dependency cannot reach the vocabulary property D governs.

### 3.5 S5 — the gates, because no claim without a gate

RFC 047 §4's last anti-goal is the constraint on everything above.

1. `published-metadata`: `PUBLISHED_CRATES` 5 → 6 and the `.len()` assertion at
   `xtask/src/checks/published_metadata.rs:168`.
2. `zero-bleed`: `loeres-cli` added to the forbidden list of every other crate, so nothing can ever
   depend on the door.
3. **A new assertion that the book's exit-status table equals `refusal_class`'s mapping**, plus the
   install snippet, the usage snippet and the `[config]` defaults. This is property **B** applied to
   the first text this project will ever publish that a user acts on directly.
4. The format binding: RFC 058 S4's gate extended so the door's grammar is **asserted** against the
   corpus grammar, which is the fourth element Phase III asks for and the one RFC 047 §3.1 insists
   on.
5. The device path stated as a measurement, not an assumption: `size-budget`, `panic-audit`,
   `no-std` and `zero-bleed` verdicts **unmoved**, reported as numbers in the handback — the
   standard RFC 058 A5.1 set when it reported 10 728 bytes against a 10 736 pinned baseline.

## 4. Property F, engaged rather than waved past

RFC 047 property **F**: *"The device path's guarantees survive the front door — nothing new reaches
`loeres`, `loeres-backend-static` or `loeres-device`."* S3 adds a public function to **`loeres`**,
so the sentence is engaged.

**What transfers from RFC 058 A4.4, and what does not.** A4.4 argued F for S2 partly on the ground
that *"S2 is not the front door"*. **That argument does not transfer**: `refusal_class` exists for
the front door, which is the clause's subject. What does transfer is A4.4's second ground, which is
measurable: the new surface is a `const fn` over a type `loeres` already owns, with no `alloc`, no
`std`, no panic, no dependency and no solve-loop presence, unreachable from `loeres-device` and both
backends. **The device path's guarantees are unchanged in substance, which is what F protects.**

A4.4 also recorded that the strict reading is not the architect's to settle: *"A reader who takes
F's clause literally — nothing new in `loeres`, full stop — would reach a different answer, and
that reading is the owner's to impose if he wants it."* It is carried forward as §7 D-a rather than
relied on silently, because this time the function is for the door.

## 5. What must not be swept in

- **No change to any kernel.** The door calls the existing public API.
- **No new `[config]` key and no new `[problem]` key** beyond what RFC 058 S1 specified. If the
  door appears to need one, that is a finding about RFC 058, to be raised rather than absorbed.
- **No second output format.** §6.
- **No change to the corpus.** The binding is asserted in one direction: the door's grammar is a
  subset of what RFC 058 specified. A fixture is not required to be a valid door file.
- **No `objective_constant`.** RFC 058 S1 refused it as format surface no kernel reads, and that
  reasoning is unchanged.

## 6. Non-goals

- **A standard-format reader** (MPS, QPS). RFC 047 §2.2 places it later, on top of a settled native
  format, and states that when it comes *"the scope rejection is the deliverable and the parser is
  the easy half"*.
- **A machine-readable output format.** Deferred, with the successor shape named so the decision is
  not foreclosed: a TOML output echoing the input's own vocabulary, which needs no new dependency
  and extends property **E**'s *"graduating costs a translation, not a rewrite"* to the output. A
  second format doubles the text property B requires a gate to assert.
- **A prebuilt binary, or any channel other than `cargo install`.** Phase IV and Phase V, and
  RFC 047 §4's *"no channel without verifiable artifact identity"*.
- **A Python binding.** RFC 047 §4: a binding *"must never become the only door"*, which cannot be
  satisfied or violated before a door exists.

## 7. Decision points, settled by the owner's acceptance

Each was stated with the cost of both answers before the acceptance. **The owner accepted this RFC
on 2026-12-07, which settles all four at the architect's recommendations recorded below**, rather
than putting four questions back to him over a document he had just approved.

**D-a — property F's literal reading: one `const fn` in `loeres` is permitted.** RFC 058 A4.4 said
the literal reading — *nothing* new in `loeres`, full stop — *"is the owner's to impose if he wants
it"*, and accepting S3 as written declines to impose it. The ground is A4.4's measurable one, not
its *"S2 is not the front door"* one, which §4 records does **not** transfer. The cost accepted: the
public API of `loeres` grows by one function and one enum, which a minor permits and which is a
stability obligation incurred rather than avoided. The cost avoided: a wildcard arm in
`loeres-cli`, where a fourteenth `SolverError` variant would be silently classified instead of
failing to compile.

**D-b — the crate is `loeres-cli` and the binary is `loeres`.** Settled, and the one settlement
with a permanent consequence: **a published crate name cannot be withdrawn**, so this is free to
change until `0.28.0` is published and not afterwards. §9 M1 adds one fact that was not available
when D-b was put: `clap` takes the usage line's program name from `argv[0]`, not from
`Command::new`, so the binary installed as `loeres` is what a user's own help output will say.

**D-c — an all-zero `Q` is refused, naming `step_scale`.** The extent rule is not normative in any
RFC, so applying one here would be a claim without a gate, which RFC 047 §4 forbids. A user with a
purely linear objective is stopped and told which single number to supply. The extent rule is
scoped as its own later slice.

**D-d — non-convergence exits `1`.** A script treating any nonzero status as a tool failure will
call a legitimate *"no answer exists here"* an error; the alternative lets a user who checks only
the status read an unconverged iterate as a solution, which is the misunderstanding the owner's
second objective exists to prevent. S2's `projection_cap_hits` line exists so that `1` is
actionable rather than merely honest.

## 8. Risks

- **The first text this project publishes that a user acts on.** Everything user-facing so far has
  been documentation about code. An install snippet, a usage line and an exit-status table are
  instructions. S5 item 3 exists because a wrong instruction here is worse than a wrong sentence
  anywhere else in the tree.
- **`clap`'s structure is not ours, and the gate must not pretend otherwise.** §9 M1 closed the
  open form of this risk: every *claim* in `--help` is a string we author, so property **B** is
  satisfiable and S4 stands. What remains is a gate-design risk rather than a design risk — a gate
  that pinned the whole `--help` output would break on a `clap` formatting change and would be
  asserting a dependency'''s words as this project'''s claims. S5 item 3 asserts our strings and the
  exit table, and must not pin `Usage:`, `Options:`, or a program name taken from a test
  harness'''s own `argv[0]` (M1).
- **Phase III closes on this RFC, so the map must move with it.** When this moves to `rfcs/done/`,
  Phase III's `RFCs.` field must list `064` or the check this project shipped in `0.27.2` will
  fail — the reverse direction asserted there governs this RFC's own transition. Recorded so the
  cut plan carries it as a step.
- **The release must be published or §1 is false.** §2.4.

## 9. Measured 2026-12-07, before freeze

All four were taken on `75bc0bd` before this RFC moved to `rfcs/accepted/`. **Two changed the
design**, which is the whole reason this section had to run first.

### M1 — `clap`'s text is assertable, and it renumbered the exit statuses

Measured by building the real thing: a scratch binary with `clap` at
`default-features = false`, features `std, help, usage, error-context`.

**Every claim in `--help` is ours.** The `about` line, the argument's help string and each option's
help string are strings we author. `clap` contributes structure only — `Usage:`, `Arguments:`,
`Options:`, `Print help` — and the usage-error phrasing. So property **B** is satisfiable as S5
item 3 requires: a gate asserts that each claim *we* author appears, and does not pin a
dependency's formatting.

**And `clap` exits `2` on an unrecognised argument.** That is what changed §3.3's table, where
this RFC's draft had `2` meaning *out of scope*. The reasoning is in §3.3; the point for this
section is that the defect was invisible from `clap`'s documentation and visible in one run of the
binary.

One further fact, recorded because it bears on D-b: the usage line's program name comes from
`argv[0]`, not from `Command::new(...)` — the probe was told `"loeres"` and printed its real binary
name. A gate asserting the usage line must therefore not pin a name taken from a test harness's
own invocation.

### M2 — the device reference baseline the handback must hold

`device-size-reference` (N=8, M=4, release, `panic=abort`, incremental=0):
**`.text+.rodata` = 10 728 bytes**, against a pinned 10 736, delta 0.1%, bound 10%. Identical to
the figure RFC 058 A5.1 reported for its own two new `loeres` symbols, so the baseline has not
moved since. `SolverError <= 16 bytes` is a const assert in `crates/loeres/src/error.rs` and
`RefusalClass` does not touch it. **The handback states this number, measured, not the gate's
verdict.**

### M3 — the `[problem]` subset is exactly what the corpus uses, with nothing left over

Over all **65** fixtures: **zero** `[problem]` keys fall outside §3.1's subset. The nine keys the
corpus uses are the nine §3.1 names. So S5 item 4's binding is non-vacuous and the subset is not a
guess.

Two facts inside that result changed §3.1. The sugar form appears in **61** fixtures and the general
form in **4**, so `quadratic_diag`/`center` is the path a reader will actually meet and is
first-class rather than legacy. And `initial` is present in **65 of 65** — every fixture states it
— so making it optional is a **new affordance the corpus does not exercise**, which is exactly why
M4 was worth running.

### M4 — the default start is often infeasible, and that is ordinary

`clamp(0, lower, upper)` violates a linear row in **17 of the 52** fixtures carrying both a box and
constraints — the pattern is a negative `constraint_rhs`, which `x = 0` violates outright.

That looked like it falsified §3.1's default. It does not, because the corpus itself does the same
thing: **16 of those 52 fixtures ship an `initial` of their own that is infeasible against
`Ax ≤ b`, and 12 of the 16 are expected to converge.** The remaining four expect `not-converged`
with `no-progress` and are adversarial by name and construction — `cancelling-cycle`,
`cancelling-opposite-rows` — so no causal claim is made about their starts either way.

**What changed is the specification, not the default.** §3.1 now states that the default start need
not satisfy the linear rows and that the projection is what makes it feasible, and §3.2 now
requires `projection_cap_hits` to be printed on status `1`, because a projection doing real work on
an ordinary run is a thing a non-converged user needs to be able to see.
