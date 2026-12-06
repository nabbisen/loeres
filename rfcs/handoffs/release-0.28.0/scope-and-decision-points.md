# Release `0.28.0` — scope and decision points

**From.** architect. **Date.** 2026-12-07.
**Requested by the owner on 2026-12-07** — *"Is it time for you to scope 0.28 carefully with my
fundamental philosophy kept in mind?"*
**Status.** **D1 and D2 authorized by the owner on 2026-12-07** — the front door is the next
step, and the release carrying it is published. D3 and D4 were not put to him separately and
stand at the defaults §5 records; either is reversible inside RFC 064, and the RFC must put D3 in
front of him again before a crate name is published, because a published name is permanent.
**Base.** `d579cf5` (`main`, clean, 21 PASS). The `0.27.2` cut is in flight and untouched by this
document.

**The short answer to the question asked: yes, and the scoping *is* the front-door decision.**
There is no other candidate in the tree that makes a minor. §3 names every alternative and the
measurement that excludes it. A minor requires a slice that adds functionality a caller can call
(`docs/src/development.md` lines 370-382), and the only such work on the destination map is
Phase III's remaining half — the exit statuses and the door itself.

## 0. The philosophy this is measured against

The owner's stated objective, carried forward: **finally clean, safe and secure, and robust and
sophisticated design**, and **APIs and UI/UX such that users are not confused and do not
misunderstand**. For this release those are not two concerns. The deliverable *is* an interface,
and its refusals are most of it. RFC 047 Property D is the project's own statement of the second
half — *"Scope is stated in the user's vocabulary and refusal is a first-class answer"* — and
RFC 047 §4's last anti-goal is the first half: **no claim without a gate**.

So each candidate below is judged on three questions, and §3's exclusions are exclusions under
them, not preferences:

1. Does it move a property of RFC 047 §3, or only the repository's own comfort?
2. Can a user misread it — and is the thing that prevents the misreading a **gate** or a good
   intention?
3. Does the device path stay untouched (Property F)?

## 1. Measured facts — `d579cf5`, 2026-12-07

| # | Fact | How measured |
|---|---|---|
| F1 | `rfcs/proposed/` holds **only `.gitkeep`**; `rfcs/accepted/` holds **only `047`**; the highest RFC number anywhere is **063**. The next RFC is **064** | `ls` over the three directories |
| F2 | Phase III is `deferred`, Properties **A, D, E**, RFC 058. Its **Remaining** paragraph names two things: *the exit statuses, and the door itself* | `rfcs/destination-sequence.md` |
| F3 | RFC 058's own summary: *"It does not ship a front door. No `[[bin]]`, no new published crate."* | `rfcs/done/058-a-format-that-can-state-the-class-we-claim.md:611` |
| F4 | Property **A** is *"A stranger solves **their own** problem without writing Rust and without cloning the repository"* — the only property of the seven that **no slice has moved** | `rfcs/accepted/047-the-state-worth-aiming-at.md` §3 |
| F5 | The newest **published** version of every crate is **`0.27.0`**. `0.27.1` is distributed and not published, and `0.27.2` will be when §4 of its cut plan runs | `docs/src/specifications.md:50`, `CHANGELOG.md` status lines |
| F6 | `SolverError` is **`#[non_exhaustive]`**, deliberately — *"so future solvers can add categories without a breaking change"*. It has **13** variants | `crates/loeres/src/error.rs:15-18` |
| F7 | `loeres` already exports **two** public total functions over it: `error_code_to_str` (stable snake_case codes, *"part of the public contract and pinned by tests"*) and `refusal_vocabulary_case` (RFC 058 S3's seven-case vocabulary). Both are `const fn`, both **exhaustive by construction with no wildcard arm** | `crates/loeres/src/error.rs:100-160`, `crates/loeres/src/lib.rs:37` |
| F8 | Therefore a crate **outside** `loeres` cannot compile-enforce an exhaustive match on `SolverError`; `#[non_exhaustive]` forces a wildcard arm. `refusal_vocabulary.rs`'s own doc comment states exactly this and is why S3's enumeration lives inside `loeres` | F6 with `xtask/src/checks/refusal_vocabulary.rs:17-21` |
| F9 | `xtask/src/checks/refusal_vocabulary.rs` is **`#![cfg(test)]`** and is **not a gate** — it says so in its own header | that file, line 5 |
| F10 | The workspace's external dependencies are **four**: `rayon`, `serde`, `tokio`, `toml 0.8`. **There is no argument parser** | `Cargo.toml`, `[workspace.dependencies]` |
| F11 | `PUBLISHED_CRATES` is a **hardcoded 5-element list** with a `.len()` assertion | `xtask/src/checks/published_metadata.rs:111` and `:168` |
| F12 | `zero-bleed`'s `FORBIDDEN` encodes pairwise forbidden edges among **exactly those 5** crates | `xtask/src/checks/zero_bleed.rs:10-27` |
| F13 | `README.md` carries **four** dependency-minor sites, all at `"0.27"`, for the four non-root crates. RFC 060 clause 1 moves them when a version is marked published | `README.md:25,26,29,30` |
| F14 | *"What `main` carries between releases is a **placeholder, not a prediction**: the next patch."* The minor bump belongs to the **first slice that adds callable functionality**, not to a post-release commit | `docs/src/development.md:369-370` |
| F15 | Property **F**: *"The device path's guarantees survive the front door — nothing new reaches `loeres`, `loeres-backend-static` or `loeres-device`."* | RFC 047 §3 |
| F16 | RFC 047 §5 item 2 — **the binary-identity question is undecided**, and *"no channel that ships a prebuilt artifact can be entered honestly before it has one"*. Phase IV, which answers it, is `deferred` with **no RFC** and is described as gating *"every real channel"* | RFC 047 §5, `rfcs/destination-sequence.md` |
| F17 | RFC 047 §2.2 already decides that a standard-format reader (MPS, QPS) comes **later, on top of a settled native format**, and that when it comes *"the scope rejection is the deliverable and the parser is the easy half"* | RFC 047 §2.2 |

## 2. The candidate that makes a minor — the front door

### 2.1 Why this is smaller than it looks

RFC 058 did the hard half and said so (F3). Already in the tree, measured: a format that can state
the class RFC 047 §2.2 claims; symmetry of `Q` as a validation dimension; the refusal vocabulary
enumerated **once** and asserted against `SolverError` in both directions; and the specified
grammar bound to the corpus grammar by one gate, which is Phase III's own *"asserted by a gate
rather than resembled"*. A TOML parser is already a workspace dependency (F10).

What is missing is a `main`, an exit-status contract, and the gates that keep the printed text
honest — **and one piece of design this paragraph first denied was missing.** §6 M4 measures that
the grammar RFC 058 specified is a *fixture* grammar: a stranger would have to write
`fixture_contract`, `conformance_groups`, `variant` and an `[expected]` table stating the answer
they came to find. The door's format is a **stated subset plus defaults**, not the corpus file, and
RFC 047 §3.1 already named the hazard — two TOML formats that look alike and differ subtly is the
confusion property D forbids, and it would be this project's own doing. That subset is RFC 064's
first deliverable.

### 2.2 The one hard design constraint, and it is a good one

F6 with F8: `SolverError` is `#[non_exhaustive]` on purpose, so **a CLI crate cannot prove it
handles every refusal**. A match in `loeres-cli` compiles with a wildcard arm, and the day a
fourteenth variant is added that arm silently swallows it. That is precisely the §1.1 defect class
RFC 047 was written against — a gap no gate speaks to.

The constraint therefore **dictates** the design rather than obstructing it, and the pattern to
follow already exists twice over (F7): the exit-status mapping must be **a `const fn` inside
`loeres`**, exhaustive by construction with no wildcard arm, exactly as `error_code_to_str` and
`refusal_vocabulary_case` are. Adding a `SolverError` variant then **fails to compile** until its
exit class is decided. The door merely calls it.

This is the clean, safe, robust and sophisticated answer rather than the convenient one, and it
costs one small public function in the one crate that can hold it honestly.

### 2.3 The exit-status contract that follows

Three facts decide the shape. Exit statuses are a scarce namespace a user reads and scripts
against. `error_code_to_str` already exists for the **precise** answer and documents itself as
*"intended for host-side logging and diagnostics"* (F7). A non-converged solve is **not** a
`SolverError` variant at all, so it needs its own status.

So: a **small closed set of classes** as the exit status, and the precise code as text on stderr.

| status | meaning | source of truth |
|---|---|---|
| `0` | solved, and the convergence claim holds | the solve |
| `1` | **not converged** — a first-class answer, not a failure of the tool | the solve, not `SolverError` |
| `2` | **out of scope** — the file states a problem outside RFC 047 §2.2 | `refusal_vocabulary_case`'s scope cases |
| `3` | **unrepresentable precision** | `refusal_vocabulary_case`'s precision cases |
| `4` | **operational** — workspace, cancellation, backend, internal invariant | `refusal_vocabulary_case`'s operational case |
| `5` | **usage** — the command line itself was wrong, before any file was read | the door |

**How 2, 3 and 4 relate to `refusal_vocabulary_case`, measured rather than assumed.** My first
draft of this section said those three statuses *are* the three groups that function already
returns. They are not, and the correction matters to the design. It returns **eight distinct
strings** over the 13 variants, and seven of them do carry a group prefix — three
`an out-of-scope file…`, three `an unrepresentable precision…`, one `operational…` — but the
eighth, for `UnsupportedProblemStructure`, reads *"both objective forms present, or an asymmetric
Q, or a problem outside this class"* and carries **no prefix at all**. It is a scope refusal in
meaning and unrecoverable as one from its text. So a mapping derived by reading those strings
would misfile the single refusal RFC 058 S1 was written to produce.

The design that follows is better than the one I drafted: the exit class is **its own exhaustive
`const fn`** in `loeres`, matching on variants and not on prose, and the agreement between it and
`refusal_vocabulary_case` is **asserted variant by variant** by a test inside `loeres`, where both
functions are exhaustive. The user-facing vocabulary and the status a script branches on then
cannot diverge, and the thing that stops them diverging is a gate rather than a convention —
Property **B**, and §0 question 2.

Three further properties of the table, each a reason for it rather than a note on it. Adding a
`SolverError` variant cannot renumber anything, because the classes are closed while the variants
are not, which is what `#[non_exhaustive]` was for (F6). `1` is distinct from `2`-`4` because *"a
non-converged solve"* is the first case Property D names, and a user must be able to tell "no
answer exists for this" from "I wrote the file wrong". And the statuses are **contiguous, each
meaning exactly one thing**: `sysexits`' `EX_USAGE = 64` was considered for the last row and
rejected, because mixing two numbering conventions in one six-row table is a question the table
would make the reader ask.

**Open, and §5 D4's business:** whether `1` is the right status for non-convergence or whether a
non-converged iterate should be printed with status `0` and a stated flag. The second is how some
solvers behave and it is the more confusing of the two.

### 2.4 Where the door lives — three options, with what each costs

**(a) A new published crate, `loeres-cli`, carrying a `[[bin]]`.** *Recommended.*
Cost, measured: `PUBLISHED_CRATES` 5 → 6 and its `.len()` assertion (F11); `loeres-cli` added to
`zero-bleed`'s `FORBIDDEN` under each of the three crates Property F protects (F12); an install
snippet carrying a version, which Property **B** requires a gate to assert — whether that becomes
a fifth site under RFC 060 clause 1 or a separate assertion is RFC 064's to settle, since
`README.md`'s existing four sites are **library dependency pins** and nobody adds a CLI to their
`Cargo.toml` (F13); a per-crate README that opens with purpose and usage, which is Phase I's own
standard; a book chapter; and `published-metadata`'s feature matrix. Every one of those is a known
edit to a gate that already exists — **no new gate concept**.
Benefit: the only option under which `cargo install` reaches a stranger, which is Property A's
*"without cloning the repository"* (F4).

**(b) A `[[bin]]` inside `loeres-backend-std`.** Cheaper by one crate and worse on the owner's
second objective. Library consumers inherit the CLI's dependencies unless they are fenced behind
`required-features`, and the install sentence a user would be taught is `cargo install
loeres-backend-std` — a sentence that teaches the wrong model of the project. Rejected on §0
question 2, not on cost.

**(c) A `[[bin]]` in a `publish = false` crate.** Cheapest and moves Property A by **zero**: not
installable, so the stranger still clones. It is `examples/` with extra steps.

**A UX decision inside (a), flagged rather than buried:** the crate is `loeres-cli` and the binary
it installs should be **`loeres`**. A user types the project's name; they do not type `-cli`. The
cost is one line of `[[bin]] name = "loeres"` and one sentence of documentation saying the crate
and the command differ — stated once, in the install snippet, which Property B has a gate assert.

### 2.5 Property F, and what must not move

F15 is a hard constraint and it is nearly free here: nothing depends on a binary, so no forbidden
edge can appear by accident. The real content of F is that **the door must not push changes back
into the kernel**, and the one change §2.2 asks for is a `const fn` in `loeres` over a type
`loeres` already owns — no `alloc`, no `std`, no panic, no dependency. That must be asserted, not
assumed: `no-std`, `panic-audit`, `size-budget` and `zero-bleed` all already cover those three
crates, so the assertion is that **their verdicts do not move**, which is a measurement the slice
can state rather than a new gate.

### 2.6 What this candidate does **not** deliver, stated before anyone infers it

It does not complete Property A. A door nobody can install is a door in a wall: F5 measures that
the newest published version is `0.27.0`, so **a front door shipped in an unpublished release
reaches no user at all.** That is not a cost of the candidate, it is §5 D2, and it is the single
most consequential decision in this document — the code is the cheap half.

It also does not open a channel. Phase IV and Phase V stay `deferred`, and F16 is why: the
binary-identity question is undecided, so **a prebuilt binary cannot be distributed honestly
today**. `cargo install` builds from source at the user's machine, which is the one door that does
not depend on that answer — whether the `.crate` package's identity relates to the RFC 028 anchor
is a **question this document does not answer** and §6 item 2 asks.

## 3. What `0.28.0` is not, and the measurement that excludes it

- **Phase IV — identity for what users receive.** Not excluded on value; excluded on order. It is
  `deferred` with **no RFC**, its central question is open (F16), and the sequence file calls
  Phases IV and V *"the expensive half and the half with standing obligations"*. It gates the
  channel, not the door.
- **Phase V — the channel.** Foreclosed by Phase IV, by RFC 047 §4's *"no channel without
  verifiable artifact identity"*.
- **A standard-format reader (MPS/QPS).** Excluded **by RFC 047 §2.2 itself** (F17): later, on top
  of a settled native format. Taking it now would also invert the work — the scope rejection is
  the deliverable and this release is where the refusal vocabulary first gets a voice.
- **A Python binding.** RFC 047 §4: *"A binding may come; it must never become the only door."* It
  cannot be *not the only door* before the door exists.
- **Defining the three phase-state literals** (`0.27.2` scope F17). Real, recorded, and not
  user-visible: it is a change to the map's own design and a patch at most.
- **The placeholder check (S7) and the `watch-runs` index lag (S8)** from `0.27.2`'s scope. Both
  patch-shaped, neither visible to a user, both still deferred.

## 4. The release's number

A `[[bin]]` a user can run, plus one new public `const fn` in `loeres`, **adds functionality a
caller can call** — a minor under `docs/src/development.md` lines 370-382. So `0.28.0`.

Per F14 the placeholder on `main` stays `0.27.3` until the first slice that adds that
functionality; the bump is that slice's, and it touches the four gated places the same section
enumerates. **Nothing about this document changes `0.27.2`'s post-release commit.**

## 5. The decisions that are the owner's

### D1 — Is the front door the destination's next step?

**Answered 2026-12-07: yes, next.** `rfcs/destination-sequence.md` Phase III now reads
`State. scheduled`, the first use of that literal in the tree, with its meaning stated locally as
that file already does for `deferred`.

| option | cost |
|---|---|
| **Yes, next** *(recommended)* | The largest slice since RFC 058. Phase III moves to `scheduled` — the **first use of that literal in the tree** — and RFC 064 opens under `rfcs/proposed/`. The value is latent until D2 is answered. |
| **Yes, not next** | `deferred` stands as written and Phase IV goes first. Costs a cycle on Property A and starts with the question RFC 047 declined to answer (F16). |
| **Cut it** | Needs its own RFC: RFC 047's goal sentence — *"whose first solve, for a newcomer, is their own problem rather than our example"* — assumes the door, so cutting it amends the destination, which is an Accepted RFC. |

### D2 — Does `0.28.0` get published?

**Answered 2026-12-07: publish `0.28.0`.** `0.27.1` and `0.27.2` stay distributed and not
published; the newest published version moves `0.27.0` → `0.28.0` when that release is cut, and
RFC 060 clause 1 then forces `README.md`'s four dependency minors to `"0.28"` **in the same
commit** that marks it published. That is a step the `0.28.0` cut plan owes, not this document.
Publication remains separately authorized at the moment of release under RFC 021 §7 — this answer
settles the intent, not the act.

This is the hinge, and it is the one decision the code cannot route around (§2.6).

| option | cost |
|---|---|
| **Publish `0.28.0`** *(recommended)* | Property A actually moves: a stranger runs `cargo install`. Irreversible — a published version can be yanked, never replaced. The newest published jumps `0.27.0` → `0.28.0`, skipping two distributed-but-unpublished releases, and `README.md`'s four minors move to `"0.28"` by RFC 060 clause 1 (F13). Authorized separately from distribution, by RFC 021 §7. |
| **Ship it unpublished** | The contract, the gates and the exit-status table land and **no user reaches them**. Honest only if the changelog says so in those words. |
| **Publish `0.27.2` first, then the door** | Restores the publication cadence before the release that needs it. Costs a publication decision on a release with nothing a user can observe, which is what I recommended against cutting at all. |

### D3 — Where the door lives

§2.4's three options. **Default: (a), a new `loeres-cli` crate installing a binary named
`loeres`.** Reversible only before publication — a published crate name is permanent. This is the
decision with the longest shadow, which is why it is here and not in the RFC.

### D4 — Non-convergence: exit `1`, or exit `0` with a flag?

**Default: exit `1`.** Cost of the default: a script that treats any nonzero status as a tool
failure will call a legitimate "no answer exists here" an error. Cost of the alternative: a user
who checks only the exit status reads an unconverged iterate as a solution — which is the
misunderstanding the owner's second objective exists to prevent, and it is the worse of the two.

## 6. Measured 2026-12-07, before any design was written

All four of this section's open measurements were taken on `7405ea6` before RFC 064 was drafted.
Two of them changed a recommendation and one falsified a sentence of §2.1.

### M1 — the argument parser, measured in an isolated scratch crate

| option | new crates | what it buys |
|---|---|---|
| hand-rolled | **0** | nothing new in the supply chain; we write usage text, `--help` and flag errors ourselves |
| `clap` minimal — `default-features = false`, features `std, help, usage, error-context` | **4** — `clap`, `clap_builder`, `clap_lex`, `anstyle` | conventional `--help` and usage errors a user already knows how to read |
| `clap` with `derive` | **17** | nothing at this surface size; the extra 13 are `syn`, `quote`, `proc-macro2` and the `anstream` colour chain |

**Recommendation: `clap` minimal.** Not on convenience. It owns exactly **one** of the six exit
statuses — `5`, *the command line itself was wrong* — which is the only class that is **not** in
this project's refusal vocabulary. Every refusal that speaks about the user's *problem* stays ours,
derived from `SolverError` inside `loeres` (§2.2). So the dependency is confined to the one place
where a convention the user already knows beats anything we would invent, and it cannot reach the
vocabulary property D governs. The four crates are in scope for `supply-chain` and `cargo-deny`
like any other, and the choice is reversible until `0.28.0` is published.

### M2 — `cargo install`'s artifact **can** be related to the RFC 028 anchor, so Phase IV does not gate it

Measured by packaging `crates/loeres` and reading what came out:

1. The `.crate` contains **`.cargo_vcs_info.json`**, carrying `sha1` **equal to `git rev-parse
   HEAD` exactly** and `path_in_vcs`.
2. Packaging a **dirty** tree with `--allow-dirty` adds `"dirty": true` to that file
   automatically. The provenance claim therefore **self-marks when it is not trustworthy**, which
   is what makes it evidence rather than a label.
3. Two successive `cargo package` runs produced **byte-identical** output, both the compressed
   `.crate` and its uncompressed tar.

**What this does and does not establish, stated carefully because the distinction is the whole
point.** The chain is **provenance, not byte identity**: `.crate` → `sha1` → that revision →
`git archive --format=tar <sha1> | sha256sum` → the anchor the release page states. A user with
`git` and `sha256sum` can walk it. No hash equality between the `.crate` and the anchor is
possible or should ever be claimed — the `.crate` is a **different artifact**, holding one crate's
subtree with `Cargo.toml` rewritten and `Cargo.toml.orig` and `.cargo_vcs_info.json` added.
And item 3 was measured **on one machine with one cargo version**; cross-environment
reproducibility was **not** measured, and RFC 028 anchors the *uncompressed* tar precisely because
gzip output is not reproducible across environments, so the `.crate`'s own hash must not be
offered as an identity.

This is why `cargo install` is the one channel that does not wait on RFC 047 §5 item 2: what the
user receives is **source carrying its own revision**, so the undecided binary-identity question
is not on this path.

### M3 — the exit class of each of the 13 `SolverError` variants

Decided variant by variant, not read off `refusal_vocabulary_case`'s prose (§2.3 measures why that
text cannot be the input):

| status | variants |
|---|---|
| `2` out of scope | `InvalidInput`, `DimensionMismatch`, `InvalidDimension`, `UnsupportedProblemStructure` |
| `3` unrepresentable precision | `NonFiniteInput`, `NumericalDomain`, `Overflow`, `SingularMatrix`, `IllConditioned` |
| `4` operational | `WorkspaceTooSmall`, `Cancelled`, `BackendUnavailable`, `InternalInvariantViolation` |

Four plus five plus four is thirteen, which is every variant. `UnsupportedProblemStructure` is
filed under **scope by decision** and is the one worth arguing about: it is the refusal RFC 058 S1
exists to produce, and it is the single variant whose vocabulary string names no group.

### M4 — RFC 058's grammar is **not** usable by a stranger, measured against a real fixture

`conformance/smoke/qp-linear-2d-psd-singular-negative-pivot-001.toml` carries **eleven top-level
keys**, of which nine are test-harness metadata — `fixture_contract`, `fixture_id`, `suite`,
`problem_class`, `solver_family`, `scalar_family`, `validation_state`, `conformance_groups`,
`variant` — plus an **`[expected]`** table stating the solution, the status and the termination
reason, and a `[tolerance]` table of comparison tolerances. **A stranger cannot write
`[expected]`: it is the thing they came to find out.**

So the door's format is `[problem]` exactly as RFC 058 S1 specified it, `[config]` optional with
documented defaults, and **nothing else** — a subset that must be *stated* as its own contract and
bound to the corpus grammar by S4's gate, which is Phase III's own *"asserted by a gate rather
than resembled"*.

**One key cannot be defaulted silently, and this is RFC 064's first real decision.** `[config]`'s
`step_scale` is a convergence knob a newcomer has no way to choose. `loeres` already exposes
`suggested_step_scale` (`crates/loeres/src/problem.rs:310`): `1/U`, provably inside
`(0, 2/λ_max)`, *"always safe, never optimal"*. But its own doc comment says **"Nothing calls this
on the caller's behalf. The kernels take the step they are given; substituting one silently would
change results for existing callers."** The door is not an existing caller, so it may use it — and
*silently* is exactly what that sentence forbids, so **the door must print which step it used and
where the number came from.** Worse, an all-zero `Q` — a purely linear objective, an ordinary thing
for a user to write — makes `suggested_step_scale` return `NumericalDomain` **by design**, because
with no curvature there is no stability bound at all and the right scale comes from the problem's
extent (RFC 039). RFC 064 must **decide** that case rather than inherit it: refuse with a message
naming `step_scale` in the user's vocabulary, or apply a stated extent rule. Defaulting it wrongly
would make a linear objective either fail to converge or appear to.

## 7. The architect's errors in preparing this document

Asked whether it was time to scope `0.28`, I opened by saying the answer changed `0.27.2`'s
post-release commit, because a `0.28.0` next would make its `0.27.3` placeholder wrong. That was
wrong, and `docs/src/development.md` lines 369-370 say so in one sentence: the placeholder is *the
next patch*, **not a prediction**, and the minor bump belongs to the slice that earns it (F14).
The rule was written for exactly the confusion I had. Recorded here because the same reflex — a
mechanical claim from recollection instead of from the document that governs it — is the pattern
behind every error this cycle recorded.

**Second, §2.1 opened "What is missing is not a design."** It is struck above. M4 falsified it by
opening one fixture: the format a stranger would have to write includes the answer they came for.
I had read RFC 058's specification of the grammar and inferred from it that the grammar was
usable, without looking at a file written in it — the same move as asserting an absence from
recollection, with the search skipped on the grounds that a specification had already been read.
RFC 047 §3.1 had the warning in writing, and I cited that section twice in this document before
measuring the thing it warns about.
