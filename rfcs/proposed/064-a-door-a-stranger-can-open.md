# RFC 064 - A Door A Stranger Can Open

**Status.** Proposed

**Author tier.** `architect`.

**Governing scoping.** RFC 047 properties **A**, **D** and **E**, and
`rfcs/destination-sequence.md` Phase III, *the front door's contract* — its remaining half, the
exit statuses and the door itself. The owner authorized
`rfcs/handoffs/release-0.28.0/scope-and-decision-points.md`'s D1 and D2 on 2026-12-07: the front
door is the next step, and the release carrying it is published. **Implementation is not
authorized.** This RFC is in `rfcs/proposed/`, and Loeres uses RFC 000's five-folder variant, in
which implementation may start only from `accepted/`.

**This is a minor.** It adds a binary a user runs and one public function to `loeres`. Additive
public API is permitted in a minor by Semver 2.0.0 clause 7, and it is a stability obligation
**incurred rather than avoided** — RFC 058 A5.1 made that point about its own two new symbols and
it applies again here, so it is stated rather than left to be noticed.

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
  the sugar `quadratic_diag` (`n`) with `center` (`n`), under RFC 058 S1's normative translation
  `Q = diag(quadratic_diag)`, `c = −(quadratic_diag ⊙ center)`. **Both forms present is refused**,
  per RFC 058 S1, which also fixes the objective-value convention the translation drops.
- `constraint_matrix` with `constraint_rhs` — **both or neither**. `m` is `constraint_rhs`'s
  length; `constraint_matrix`'s length must be `m·n`.
- `initial` — optional. Default **stated normatively**: the componentwise clamp of the zero vector
  into `[lower, upper]`. Deterministic, always inside the box, independent of the problem's scale.
  Open against `Ax ≤ b` — §9 item 4.

**There is no `dimension` key and no `constraints` key.** This is the sharpest single improvement
over the corpus format and the reason is the owner's second objective directly: a redundant key is
a thing a user can contradict, and a user who contradicts it has written a file that is wrong in a
way they cannot see. Lengths cannot disagree with themselves. Where two arrays do disagree, the
refusal already exists and already carries both numbers — `SolverError::DimensionMismatch { lhs,
rhs }`.

`[config]` is **optional and every key in it is optional**: `max_iterations`, `tolerance`,
`step_scale`, `projection_max_sweeps`, `projection_tolerance`. Each default is stated normatively
in the book and **printed in the output**, so the run is reproducible from what the user sees
rather than from what they remember.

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
| `2` | **out of scope** | `refusal_class` |
| `3` | **unrepresentable precision** | `refusal_class` |
| `4` | **operational** | `refusal_class` |
| `5` | **usage** — the command line itself was wrong, before any file was read | the door |

Contiguous, one meaning each, nothing negative and nothing at `255`. `sysexits`' `EX_USAGE = 64`
was considered for the last row and rejected: mixing two numbering conventions in a six-row table
is a question the table would make its reader ask.

**The placement of the mapping is forced, not chosen.** `crates/loeres/src/error.rs:16` carries
`#[non_exhaustive]` on `pub enum SolverError`, which blocks exhaustive matching from outside the
defining crate. RFC 058 A5.1 recorded this being discovered the hard way — *"The implementer's
first draft, in `xtask`, failed to compile with `E0004`"* — for the same reason. So:

```text
loeres:       pub const fn refusal_class(err: SolverError) -> RefusalClass
              RefusalClass = Scope | Precision | Operational      (exhaustive, no wildcard arm)
loeres-cli:   Scope -> 2, Precision -> 3, Operational -> 4
```

The classification lives in `loeres` because it is a statement about `loeres`'s own errors; the
**process exit numbers live in the door**, because a process exit status is not a kernel concept.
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
statuses — `5`, the command line itself being wrong — which is the only class **not** in this
project's refusal vocabulary. Every refusal that speaks about the user's *problem* stays ours,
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

## 7. Open decision points — the owner's

Each is stated with the cost of both answers, and none is the architect's to settle.

**D-a — property F's literal reading.** Permit one `const fn` in `loeres`, or forbid it. Cost of
permitting: the public API of `loeres` grows by one function and one enum, a stability obligation a
minor permits. Cost of forbidding: the mapping moves to `loeres-cli`, where `#[non_exhaustive]`
forces a **wildcard arm**, so a future fourteenth variant is silently classified instead of
failing to compile — the design becomes less safe in exactly the way §1.1 of RFC 047 describes.
My recommendation is to permit it, on A4.4's measurable ground.

**D-b — the crate name and the binary name.** `loeres-cli` installing `loeres`. Re-asked here
because the scope document promised it would be: **a published crate name is permanent**, and this
is the last moment it is free.

**D-c — an all-zero `Q`.** Refuse with a message naming `step_scale` and why, or apply a stated
extent rule. Cost of refusing: a user with a purely linear objective is stopped and told to supply
one number. Cost of the rule: it is not normative in any RFC today, so inventing it here is a claim
without a gate, which RFC 047 §4 forbids. My recommendation is to refuse, and to scope the extent
rule as its own slice.

**D-d — non-convergence.** Exit `1`, or exit `0` with a stated flag. Cost of `1`: a script treating
any nonzero status as a tool failure calls a legitimate *"no answer exists here"* an error. Cost of
`0`: a user who checks only the status reads an unconverged iterate as a solution. My
recommendation is `1`, because the second failure is the one the owner's second objective exists to
prevent.

## 8. Risks

- **The first text this project publishes that a user acts on.** Everything user-facing so far has
  been documentation about code. An install snippet, a usage line and an exit-status table are
  instructions. S5 item 3 exists because a wrong instruction here is worse than a wrong sentence
  anywhere else in the tree.
- **`clap`'s help text is not ours to assert.** Property **B** says every claim a user can read is
  asserted by a gate, and `--help` output partly originates in a dependency. §9 item 1 measures
  whether that text can be pinned; if it cannot, the choice in S4 is reopened, since a hand-rolled
  parser produces text a gate can assert.
- **Phase III closes on this RFC, so the map must move with it.** When this moves to `rfcs/done/`,
  Phase III's `RFCs.` field must list `064` or the check this project shipped in `0.27.2` will
  fail — the reverse direction asserted there governs this RFC's own transition. Recorded so the
  cut plan carries it as a step.
- **The release must be published or §1 is false.** §2.4.

## 9. What must be measured before design freeze

1. **Whether `clap` minimal's `--help` and usage text can be asserted by a gate.** If not, S4
   reopens in favour of 0 dependencies.
2. **The device reference build size before and after**, to RFC 058 A5.1's standard.
3. **Whether the `[problem]` subset can express every `constrained` fixture's problem**, so the
   S5 item 4 binding is non-vacuous rather than true of an empty set.
4. **The default `initial` against `Ax ≤ b`**: whether the clamp of zero into the box can violate a
   linear inequality in any corpus fixture, and what the door does when it does.
