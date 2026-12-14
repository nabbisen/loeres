# `0.31.0` — scope and decision points

**Status.** Architect scope, 2026-12-14. **Nothing in this file authorizes work.** Its output is a
recommended scope, a recommended release shape, a recommended schedule, and the decisions that
belong to the owner.

**Named for the version it recommends, not for a release that happened.** The convention is
`rfcs/handoffs/release-<version>/scope-and-decision-points.md`, used through `0.29.1`; the
`post-<version>-scope/` form names a cycle opened by a release that shipped. Nothing has shipped
since `0.30.2`, so this document is not a `post-` document and does not advance the deferral
register's `Confirmed` cycle. §7 records what that costs.

## 0. The error this document begins by correcting, which is mine

`rfcs/handoffs/post-0.30.2-scope/scope-and-decision-points.md` §5 states:

> *"The instruction 'scope `0.31`' presumes there is additive work queued that only needs ranking.
> Measured, there is not."*

**That sentence is false, and §3.1 is the measurement that falsifies it.** The door this project
ships answers problems outside the class it states, with `status = 0 (solved)`, for a single sign
typo in the most-used form of its own file format.

**The root cause is the enumeration, not the ranking.** The four sources §2 of that page ran are
RFC 047's properties, the phase table, the residual table, and a search of tracked documents for
forwarded items. Every one of them reads **this project's governance about itself**. Not one of them
runs the product. A defect reachable by typing one command was therefore invisible to all four,
which is the precise inversion of the owner's Consequence 1 — the sources were ordered by what is
easy to enumerate rather than by reach.

**And I compounded it by handing the conclusion back.** §5 called the finding *"the owner's to act
on"*. It was not: scheduling and the management of release cycles are the architect's, and
authorization is the owner's. A finding that the destination is nearly reached is a scoping result,
and the obligation it creates is to look somewhere the enumeration had not looked — which is what
this document does. It is the same class of error as the one the `0.30.3` entry was rewritten for
two commits earlier, one level up: there a **figure** was measured from a base left implicit; here
a **conclusion** was drawn from a frame that was never itself tested. No ordinal is given because
no tracked document carries the running count, and a tally cited from memory is the thing this
paragraph is about.

**Source 5 is added permanently by this page: run the product as a stranger would.**

## 1. The position, measured 2026-12-14 at `2613723`

`cargo xtask check` real exit **0** — 21 PASS, 0 FAIL, `size-budget` advisory, `review-evidence`
PASS with the two baseline citation-shaped near-misses, 192 review documents registered and 143
distinct citations resolved.

`rfcs/destination-sequence.md`, every phase and its state:

| Phase | State | Properties it serves |
| --- | --- | --- |
| I — stop misdirecting | shipped | B |
| II — decide who we are for, and say it | shipped | D |
| III — the front door's contract | shipped | A, D, E |
| IV — identity for what users receive | shipped | C |
| V — the channel | deferred | **—** |
| VI — point the evidence outward | deferred | B, C |

**The `—` in Phase V's row is measured from the file, not inferred, and it decides §3.2.** Phase V
is the only phase in the sequence whose `Properties.` field names none. Every other phase, shipped
or deferred, is the vehicle for at least one property of RFC 047 §3. Phase V is the vehicle for
convenience.

**Property A does not require it, read literally.** A says *"a stranger solves their own problem
without writing Rust and without cloning the repository."* `cargo install loeres-cli` requires
neither. It requires a Rust toolchain, which is not what A says.

## 2. The five enumeration sources, all run

1. **RFC 047's properties A-G.** A is where §3.1 lands: the door answers a problem outside §2.2's
   class, so *"a stranger solves their own problem"* holds only when the stranger's problem is
   inside a class the door does not check. B is where §3.4 lands.
2. **The phases.** §1. Two deferred, both controlled, and Phase V's property column is empty.
3. **The residual table.** Nine rows, every closure check run; §7.
4. **A search of tracked documents for items forwarded to a future scope.** Fired on five items;
   three are already controlled, one is §3.4, one is §3.5.
5. **Run the product as a stranger would.** New, and it produced §3.1 in four commands.

## 3. Candidates

### 3.1 C1 — the door does not check the preconditions the library already owns

**This is a measured defect a user meets by typing one command, and it is the first candidate in
four cycles that reaches a user at all.**

RFC 047 §2.2, normative *"for every user-facing document and every front door"*, as it reads after
RFC 061's Amendment 2:

> *"`Q` symmetric and positive semidefinite, each checkable on request (`require_symmetric`, RFC
> 058 S2; `require_positive_semidefinite`, RFC 061 S1) and neither checked by default."*

**The door offers no way to make the request.** `loeres --help` carries exactly `-h` and `-V`.
`PROBLEM_KEYS` is nine keys and `CONFIG_KEYS` is five (`crates/loeres-cli/src/read.rs:15-34`);
none of the fourteen names validation. So for the door's audience the word *"request"* in the
normative sentence denotes nothing, and *"checkable on request"* is false of them.

**What a stranger gets instead, measured — three runs, release binary built from `2613723`.**

| file | `Q` | what the door printed |
| --- | --- | --- |
| symmetric, indefinite: `quadratic = [1,2,2,1]`, `linear = [0,0]`, box `[-1,1]²` | eigenvalues `3`, `-1` | `x = [0.000000, 0.000000]`, `iterations_executed = 1`, `status = 0 (solved)` |
| the same file with `initial = [0.9, -0.9]` | the same `Q` | `x = [1.000000, -1.000000]`, `iterations_executed = 2`, `status = 0 (solved)` |
| the sugar form: `quadratic_diag = [-1.0, 2.0]`, `center = [0,0]`, box `[-1,1]²` | diagonal, one negative entry | `x = [0.000000, 0.000000]`, `iterations_executed = 1`, `status = 0 (solved)` |
| asymmetric: `quadratic = [2,1,0,2]`, `linear = [-1,-1]`, box `[-1,1]²` | `Q ≠ Qᵀ` | `x = [0.250000, 0.500000]`, `iterations_executed = 24`, `status = 0 (solved)` |

Every run's real exit status is **0**.

**Row 1 against row 2 is the finding, and the arithmetic is unambiguous.** With `c = 0` the
objective at `x = (0,0)` is `0`; at `x = (1,-1)`, `Qx = (-1, 1)` so `xᵀQx = -2` and the objective is
negative under any positive scaling convention. **The same file, differing only in a starting
point the format documents as optional, yields two answers a whole unit apart, and the door calls
both `solved`.** A start-dependent answer is the signature of a non-convex problem; nothing the
door prints says so.

**Row 3 is the one that matters most, because it is the cheapest mistake to make.** A single
minus sign in `quadratic_diag` — the form 48 of the corpus's 49 constrained fixtures use — makes
the objective unbounded below in that coordinate inside the box. The true minimum sits at
`x₁ = ±1`; the door reports `x = [0, 0]`, which is that coordinate's **maximum**, as `solved` after
one iteration.

**Row 4 is the case RFC 058 S2's own rationale predicted**: *"a transposition typo yields a
confident converged answer to a different problem than the file states."* S2 built the check. The
door does not call it.

**The one chapter a stranger meets says nothing about any of this.** `docs/src/cli.md` holds
**zero** occurrences of `symmetr`, `semidefinite`, `psd`, `precondition` or `convex`. Its §2
describes
`quadratic` as *"`Q`, flat row-major, `n²` entries"* and stops. So this is not a disclosed gap that
Consequence 2 would condemn as a disclaimer; it is **undisclosed**, which is worse and also
cheaper to fix, because no prose has to be retracted.

**It is in every released door, measured at the tags rather than assumed from `main`.**
`git grep -c -i 'symmetr\|semidefinite' <tag> -- crates/loeres-cli` returns **0** matching files at
`0.28.0`, `0.29.1` and `0.30.2`. The door first shipped in `0.28.0`, and `crates/` is byte-identical
between the `0.30.2` tag and `HEAD`, so the gap is as old as the door and is in whatever a user
installed from any of them.

**Two public functions in a published crate have zero production callers, which is P1 measured
rather than argued.** `require_symmetric` and `require_positive_semidefinite` are exported from
`loeres`'s root (`crates/loeres/src/lib.rs:33`). Across the whole tree their only non-test caller
is `xtask/src/checks/conformance/constrained.rs` — **this project's own gate**. The bit
`ValidationScope::POSITIVE_SEMIDEFINITE` occurs **6** times, all of them inside `crates/loeres`;
`loeres-cluster`, `loeres-device` and `loeres-cli` contain **0**. The checks run when *we* examine
the corpus and never when a user runs the binary.

**Everything the fix needs already exists.** `require_positive_semidefinite` returns
`SolverError::UnsupportedProblemStructure` for an indefinite matrix and `require_symmetric` uses
the same variant; `refusal_class` maps it to `RefusalClass::Scope`
(`crates/loeres/src/error.rs:198`); the door already refuses with that variant for a wrong-length
`quadratic` (`crates/loeres-cli/src/solve.rs:167-170`); and exit status **`3` — out of scope** is
already documented at `docs/src/cli.md:115`. The missing thing is the call.

**Costs, stated because they are not zero.**

- `require_positive_semidefinite` is `LDLᵗ` with symmetric pivoting: `O(n³)` once, and it demands a
  workspace of **`n*n`** scalars, not `n` — its own doc comment pins `WorkspaceTooSmall` at
  `workspace.len() < n*n`. The door is `std` and allocates, so this is a `vec![0.0; n*n]`, and a
  one-off `O(n³)` sits beside a solve that is `O(n²)` per iteration with a default cap of 5 000.
- Its accepted limit is documented and bounded: the near-zero-pivot row bound admits indefiniteness
  of order `√(n·ε)·maxᵢ|Qᵢᵢ|` when two or more diagonals vanish together, which RFC 047 §2.2's
  mandatory box keeps from producing unbounded descent. That is a stated residue, not a hole.
- **It changes an exit status a caller can observe**, from `0` to `3`, for files outside the stated
  class. By `docs/src/development.md`'s table that is a **minor**.
- Property **F** is satisfied by construction: the change is confined to `loeres-cli`, and nothing
  new reaches `loeres`, `loeres-backend-static` or `loeres-device`.

**Four shapes, and why three are rejected.**

1. **Check both, always, and refuse with exit `3`.** No new surface, no new key, no new flag. The
   anti-goal *"narrow and defensible beats broad and plausible"* argues for refusing a problem the
   project says it does not solve. **Recommended.**
2. **Check both, with a flag or `[config]` key to skip.** Adds public surface to a door `0.29.0`
   deliberately narrowed, which P1 opposes, and invites exactly what
   `rfcs/handoffs/psd-precondition/scope-and-decision-points.md` §4 rejected for a caller-supplied
   `ε`: *"invites a caller to pass a value that makes a bad problem pass."* Rejected.
3. **Warn and solve anyway.** Consequence 2 names this precisely: the wrong answer still ships, with
   exit `0`, and the warning suppresses the concern only for whoever reads it. Rejected.
4. **Document the precondition in `docs/src/cli.md` and check nothing.** Consequence 2 again, and
   worse here than usual, because the reader told about the precondition is given no way to test it.
   Rejected — though the chapter must gain the refusal either way, under option 1.

### 3.2 C2 — Phase V, and the channel decision I owe a recommendation on rather than a question

**The question is "does this project distribute prebuilt binaries", and my answer is no, not until
someone asks.** It is recorded here as a recommendation with its costs, because the previous page
left it as a bare question and that was the wrong instrument.

What is settled: RFC 069 defines a binary's release identity and **Amendment 3 demonstrates it** —
byte-identical digests from a CI runner under `docker` and this host under `podman`, inside
`rust@sha256:6a8589f7…`. RFC 070 §1 decided *where* a recorded digest lives and S1 landed. So the
blocker is neither a definition nor evidence.

**Four facts decide it.**

1. **Phase V serves no property.** §1's table, read from the file.
2. **The project already has a channel with verifiable artifact identity.** Six crates on
   crates.io, two recorded SHA-256 digests each, all twelve recomputable offline by
   `cargo xtask published-identity --check`. RFC 047 §6 says that if the destination must be cut,
   cut **breadth** of distribution: *"one ecosystem done well, with real artifact identity, beats
   several that lag."* One ecosystem is done well.
3. **Phase V's own sentence points away from us shipping binaries.** It reads *"through the user's
   own package manager and their own trust root."* A distribution package builds from source and
   signs with the distributor's root; what such a packager needs from this project is a stable
   source tarball with a stated digest, which RFC 028 and RFC 056's release page already provide.
   Publishing our own prebuilt binaries would make **this project** the trust root, which is the
   opposite of the phase's text and shares its reasoning with the anti-goal against a hosted
   service.
4. **Demand is zero, measured the only way it can be: nobody has asked.** That is the same
   evidentiary position as D2, where the trigger is now an `event:`.

**The cost of the recommendation, stated.** Phase V is the destination's last unshipped convenience
and declining it means `cargo install` (and therefore a Rust toolchain) stays the only way in. If a
user without a toolchain ever turns up, this answer is revisited at their request rather than at a
clock — which is what the trigger shape is for.

**What it does to RFC 070.** S2 and S3 stay unauthorized and are not scoped here; §3 of that RFC
already forbids them landing before a release that distributes a binary. S1 stays: the workflow it
guards is dispatched to re-measure reproducibility whenever the image or the toolchain moves, which
is a live purpose independent of any channel. **D1's disposition is §8 decision 2.**

### 3.3 C3 — Phase VI's gates half (D2) — not a candidate, and this page says so

Its trigger is an **`event:`** — an auditor or consumer asking to run *this project's* gates against
a published artifact — and no such request has arrived. The previous page was its trigger and
discharged it. Ranked third of four there; nothing measured since changes the ranking. Named here
because §7 names every row.

### 3.4 C4 — no gate records which symbols a published crate exposes

`rfcs/done/058-a-format-that-can-state-the-class-we-claim.md:510-515` (A5.4) forwarded this and it
is still open, re-measured rather than recalled: `xtask/src/checks/public_api.rs` is a **token
scan** — 11 forbidden public tokens and 2 forbidden error names over three edge crates — and
records no symbol inventory at all. RFC 058 widened `loeres`'s API by two symbols with every gate
green and nothing to report it.

Reach: every library caller, through a semver break shipped unnoticed. Property **B** is the limb,
since "what you can depend on" is a claim a user reads. **Cost is the reason it is not first:** the
mechanism that is right is `rustdoc` JSON or `cargo public-api`, which means a new pinned tool
under RFC 046's installed-by-identity rule plus a `supply-chain` consequence, while the mechanism
that is cheap is a hand-maintained symbol list — and D6 already records what this project thinks of
hand-maintained inventories.

### 3.5 C5 — three register rows whose closure check cannot be decided by running it

Found by running all fifteen for §7 rather than reading them. Rule 3 requires every row to carry
*"the command whose result says whether the item is still open"*, or to say `judgement at the
trigger` explicitly.

- **D9** — the check is *"`ls … | tail -1` shows the `-v` suffix"*. It states no value to compare
  against, so it cannot fail.
- **D10** — the check is written with unsubstituted placeholders,
  `sed -n '13p' .git-exclude/release-evidence/<sha>-v<version>/EVIDENCE.md`, and **is not runnable
  as written**. Substituted and run across the tree: **141** evidence directories exist, and
  **36** of them belong to a version that was published and carry the false line
  (`0.28.0` 2, `0.28.1` 1, `0.29.0` 2, `0.29.1` 5, `0.30.0` 13, `0.30.1` 9, `0.30.2` 4). The row
  carries no such figure, so its own blast radius was unmeasured.
- **D14** — the check is `grep -c 'yanked' CHANGELOG.md` with the expectation written as prose
  (*"finds only the sentence"*). It returns **4**. All four lines describe the mechanism and none
  records a yank, so the row stands — but that conclusion came from reading the four lines, not
  from the count, and the row does not say so.

**None of the three is a product defect and all three are defects in the control document**, which
is the instrument this project uses to keep deferrals honest. Cost of fixing: three cells.

### 3.6 C6 — D4, and the escalation clock that does not tick

D4's trigger cell states: *"This row is on its second deferral, so rule 5 applies at the next cycle
regardless: it is scheduled or retired then, and cost alone is no longer a sufficient reason."*

**Measured consequence of this page not being a `post-` document: rule 5 does not fire.** The
mechanism derives the cycle from the newest `rfcs/handoffs/post-*-scope/` directory
(`xtask/src/checks/doc_currency.rs:1372-1429`), so **the register's escalation clock advances only
when a release ships**. A cycle that does not cut carries every row a third time without the rule
noticing. That is a P3 defect in the mechanism: it holds only while releases keep happening, which
is a person's decision and not a property of the tree.

**So D4 is disposed of here on substance, and §8 records that the mechanism did not compel it.** Its
item is real — a phase claim no gate can check, in two instances — and its stated cost is a field
format touching the sequence file, every `Governing scoping` field across the done RFCs, and the two
gates that read them, for an audience of two readers. Consequence 1 ranks that audience last.
**Recommendation: retire D4 and record the two instances as a known weakness**, which is the
disposition the post-`0.30.2` philosophy test reached for candidate 2 on the same reasoning —
deferral is the wrong instrument for an item whose trigger nobody can observe, and *"a third
instance of a phase claim a gate cannot check"* can be met by nobody but a person noticing.

### 3.7 C7 — the residual found while measuring C4

`xtask/src/checks/public_api.rs:14` reads *"All five published crates' `src` trees"* above an array
holding **six**. `loeres-cli` is the sixth and the comment predates it. One word, maintainer reach,
no gate covers code comments. Recorded so it rides with whatever next edits the file rather than
earning a slice.

## 4. Ranking against the philosophy

Quoted from `rfcs/handoffs/post-0.28.0-carry-forward/philosophy-test.md` §1, verbatim.

| item | who it reaches | rank |
| --- | --- | --- |
| C1 — the door's unchecked preconditions | every door user, by typing one command | **1** |
| C4 — no public-symbol inventory | every library caller, via an unnoticed semver break | 2 |
| C5 — three undecidable closure checks | the architect, reading a control document | 3 |
| C6 — D4's disposition | two readers of a governing field | 4 |
| C2 — the channel | a user without a Rust toolchain; none has appeared | decide, do not build |
| C3 — the gates half | an auditor wanting our gate, not their own check | correctly deferred |
| C7 — the stale comment count | a maintainer reading one file | ride along |

**P1 — remove, do not suppress; the subject is anything carried without a live purpose.** C1 is the
only candidate where P1 points at *building* rather than at *removing*, and it does so decisively:
two public functions in a published crate have zero production callers, so under P1 the project's
choice is to **use them or delete them**, and deleting the only mechanism that keeps a stranger
from a confident wrong answer is not available. C2 is P1 the usual way round — a channel nobody has
asked for is surface carried without a live purpose. C6 is P1 applied to the register itself.

**P2 — safe and secure.** C1 is the only limb-2 candidate and it is not a vulnerability: it is a
correctness surface. A wrong answer delivered as `solved` is the failure mode a solver has, and it
reaches whatever the user does next with the number.

**P3 — it holds without a person remembering.** C1 today holds **only** if the user happens to know
that `Q` must be symmetric positive semidefinite and happens to verify it themselves with a tool
this project does not give them. C5 and C6 are P3 about the control document. §3.6's clock is P3
about the mechanism that controls the control document.

**P4 — the mechanism is the right one, not the one that happens to pass.** C1's right mechanism is
already written, already tested to the project's own standard (`require_positive_semidefinite`
carries eight numbered proofs plus a randomized differential test), and already wired into the
refusal vocabulary and the exit-status table. Calling it is the right mechanism; a warning or a
paragraph is the one that happens to pass. For C4 the right mechanism costs a pinned tool, which is
why it ranks second rather than first.

**P5 — users are not confused or misled, and it ranks by reach.** C1 is the highest-reach defect
measured in this project since the door opened: `status = 0 (solved)` is as clear a claim as a tool
can make, and three of the four measured runs make it falsely. Consequence 1's sentence — *"a defect
a user can meet by typing a command outranks one a maintainer meets while editing a governance
file"* — is not a tie-breaker here; it is the whole ranking.

**Consequence 2 — P1 and P5 collide on disclaimers.** It settles C1's shape. Options 3 and 4 of
§3.1 are both disclaimers: *"prose that says 'this is not supported' does not remove unsupported
surface."* The unsupported surface here is a door that accepts a file outside the class and answers
it, and the only remedy P1 admits is to stop accepting it.

## 5. The version, and why `0.30.3` should not be cut

**C1 changes an exit status a caller can observe, so the first slice carrying it bumps the minor.**
`docs/src/development.md`'s table: a slice that *breaks a caller* takes a minor under Cargo's `0.x`
rules, bumped by the first such slice. A file that printed `status = 0` prints `status = 3`.

**`0.30.3` should therefore never be released, and that is the convention working, not failing.**
What `main` carries between releases is *"a placeholder, not a prediction"*. The placeholder becomes
`0.31.0` at C1's slice and `0.30.3` dissolves.

**Cost of cutting `0.30.3` first, which is the alternative and is not free.** `crates/` is **zero**
against the `0.30.2` tag, so publishing would put six crate versions in the registry whose `src/`
is byte-identical to `0.30.2`'s apart from version strings. A user who upgrades receives nothing;
six versions are carried that no caller has a reason to want (P1); the release page would describe
RFCs and a gate that no package carries (P5); and publication is irreversible — a version can be
yanked, never replaced. The release entry's own preamble already says a tag here *"would publish a
page describing documents its readers cannot receive."*

**Cost of not cutting it.** The cycle's work — RFC 069, RFC 070, S1, the register rewrites — is
never addressable by a version number, only by commit. It stays on `main` and in the changelog
under the heading the bump slice renames. And §3.6's clock does not tick, so the register carries
every row a third cycle without rule 5 firing; this page disposes of D4 by hand instead.

**Recommendation: fold.** `0.30.3` is retired as a placeholder; the next release is `0.31.0` and it
carries something a user can feel.

## 6. Scope recommendation, and the schedule it implies

**The schedule is the architect's to propose and the owner's to authorize. This is the proposal.**

1. **RFC 071 — the door checks the preconditions the library owns.** The design: option 1 of §3.1,
   both checks, refusal as exit `3`, the chapter stating it, and a gate asserting the chapter
   against the door's own strings in the manner `check_identity_reader_commands_documented`
   already establishes. Written before any implementation, because the refusal's wording is
   user-facing text and property **B** needs a gate for every claim it makes.
2. **The version slice.** `0.30.3` → `0.31.0` across the four gated places and the eight lockfiles,
   per `docs/src/development.md`. It rides **with** RFC 071's implementation rather than before it:
   the convention bumps at the first slice that breaks a caller, and until that slice exists the
   bump would be a prediction.
3. **The register slice.** C5's three cells, and C6's retirement of D4 with its two instances
   recorded as a known weakness. Small, and it travels with this cycle because this cycle is what
   measured it.
4. **C4 scoped as a design question, not an implementation**, if the cycle has room after 1-3. Its
   deliverable is a decision between a pinned tool and a maintained inventory, with RFC 046's
   installed-by-identity rule costed. If the cycle does not have room, it is **not** deferred by
   this prose: it either gets a register row with an `event:` trigger or it is scoped next, and
   §8 decision 4 is where that is chosen.
5. **C7 rides** with whatever next edits `public_api.rs`.

**Not in this cycle:** RFC 070 S2 and S3 (§3.2), Phase VI's gates half (§3.3), and any new public
surface on the door beyond the refusal.

## 7. The register — every row, re-read 2026-12-14

**This page is not a `post-` document, so no `Confirmed` cell changes and every one still reads
``post-`0.30.2` ``.** Rule 4 asks that every row be re-read at every scope document and rule 4 is
satisfied by the re-reading; the `Confirmed` column records the *cycle*, and the cycle has not
advanced because nothing has shipped. §3.6 records that this is also how rule 5 fails to fire.
Every closure check below was **run**, not read.

- **D1** — `grep -A 2 '^## Phase V —' … | grep -c 'deferred'` returns **`1`**; still deferred. Its
  disposition is §8 decision 2, and §3.2 is the recommendation it rests on.
- **D2** — the Phase VI form returns **`1`**; still deferred. `event:` not fired. §3.3.
- **D3** — `find conformance -type f | wc -l` returns **`68`**; the corpus is unchanged since the
  owner's decision and the row stands.
- **D4** — `judgement at the trigger`, correctly, since no command can count instances of a class
  whose detection is the open problem. **Recommended for retirement**; §3.6.
- **D5** — `grep -o 'loeres::[A-Za-z]*' docs/src/cli.md | wc -l` returns **`4`**, equal to
  `DOOR_EXIT_TRAITS`' member count; stands. **It becomes load-bearing in this cycle**: RFC 071 adds
  refusals to that chapter, so the scan's prefix-only blindness is in the path of the work.
- **D6** — `grep -c 'DOOR_EXIT_TRAITS' xtask/src/checks/doc_currency.rs` returns **`5`**, at or
  above the row's `≥2`; stands. Also in RFC 071's path.
- **D7** — `cargo xtask published-metadata` real exit **`0`** inside the 21-PASS run; no instance
  of the escape clause's blind spots exists today; stands.
- **D8** — `find device-size-reference -name '*.rs' | xargs grep -c '#\[test\]'` returns **`0`**;
  stands.
- **D9** — the `-v` suffix is still there (`…fb16759…-v0.22.3` among **141** directories); stands,
  and its closure check states no value to compare against. §3.5.
- **D10** — the line still reads *"**Publication:** not performed or authorized"*, in **36**
  directories belonging to published versions; stands, and its check is not runnable as written.
  §3.5.
- **D11** — `awk 'NR==166 {print length($0)}' docs/src/development.md` returns **`87`**; stands.
- **D12** — `awk '!/^\|/ && length($0)>100' CHANGELOG.md | wc -l` returns **`19`**; stands.
- **D13** — the gate reports exactly **`2`** citation-shaped near-misses; stands.
- **D14** — `grep -c 'yanked' CHANGELOG.md` returns **`4`**, all four describing the mechanism and
  none recording a yank; stands, and the expectation is prose rather than a value. §3.5.
- **D15** — `grep -c 'CARGO_TERM_COLOR' xtask/src/checks/doc_build.rs` returns **`0`**; unpinned,
  so the row stands. **Its `condition:` is the first slice that edits
  `xtask/src/checks/doc_build.rs`**, and no slice in §6 does.

**Nothing has closed silently. One row is recommended for retirement on substance (D4), three are
recommended for repair (D9, D10, D14), and one is recommended for a decision (D1).**

## 8. Decision points for the owner

**1. The scope.** §6 items 1-3: RFC 071, the version slice that rides with it, and the register
slice. *Cost of taking it:* the cycle's substance is one behavioural change in one crate, and the
refusal it adds will turn away files that this project's own door accepted yesterday — including,
if anyone has one, a script that reads exit `0`. *Cost of not taking it:* the door keeps answering
problems outside the stated class with `status = 0 (solved)`, which §3.1 measured three ways, and
two public functions stay carried with no production caller. **I recommend taking it.**

**2. The channel, answered rather than asked.** §3.2's recommendation is **no prebuilt binaries
until someone asks**, with D1 rewritten to an **`event:`** trigger — a packager or a consumer
asking for a prebuilt artifact, or this project choosing to package for a named ecosystem — rather
than retired. *Cost of this answer:* a Rust toolchain stays the only way in, and Phase V stays
`deferred` indefinitely, which is a row carried for an event nobody may ever raise. *Cost of
retiring the row instead:* the project states that its destination is reached, which property G
then subjects to a gate, and a later request arrives with no control to attach it to. *Cost of
entering the channel:* per-platform release builds, RFC 070 S2 and S3, a digest block in every
release entry, the image-digest maintenance obligation, an unwithdrawable download URL, and this
project as the trust root for executables — for an audience of zero measured people. **I recommend
the `event:` trigger**, and record that it keeps a row alive on a condition a person must notice,
which is the weakness the post-`0.30.2` philosophy test condemned in a different row. The
difference I am relying on is that a request arriving is an event that reaches a maintainer
unprompted, which is the same ground D2 stands on.

**3. The version and the release shape.** `0.30.3` is retired as a placeholder and the next release
is **`0.31.0`**, carrying RFC 071. *Cost:* the cycle's documents are never addressable by version,
and §3.6's escalation clock does not tick until the cut. *Cost of cutting `0.30.3` first instead:*
six published crate versions whose `src/` is byte-identical to `0.30.2`'s, a release page describing
what no package carries, and an irreversible publication that gives an upgrading user nothing.
**I recommend folding `0.30.3` into `0.31.0`.**

**4. C4's disposition, decided now rather than forwarded a seventh time.** A5.4 has been forwarded
since `0.26.0`. *Cost of scoping it this cycle:* the cycle carries a second substantive item and a
new pinned tool under RFC 046. *Cost of a register row with an `event:` trigger:* one more
controlled item, and the trigger — a public symbol removed or renamed in a published crate — is
observable by a person reading a diff, not by a mechanism, which is the shape §3.6 criticises.
*Cost of forwarding it again:* rule 1 exists to forbid exactly that, and this would be the seventh
release. **I recommend scoping it next cycle and giving it a register row now**, so that the
forwarding ends either way.

**5. D4.** Retire it, per §3.6, recording the two instances as a known weakness in the destination
sequence. *Cost:* the project stops controlling an item it has named twice, and a third instance
would be met by a person noticing. *Cost of carrying it:* a row whose trigger no mechanism can
evaluate, which P1 and Consequence 2 both condemn, carried into a third cycle by a clock that did
not tick. **I recommend retiring it.**

**6. Whether the published door's users are told before the fix ships, which §3.1 option 4 does not
answer.** Option 4 rejects *documenting instead of checking*. This decision is about documenting
**until** the check exists, and it is the owner's because it touches releases already in the
registry. *Cost of saying nothing until `0.31.0`:* for as long as the cycle takes, a user of any
released door can receive `status = 0 (solved)` for a problem with no minimum and has nothing in
the chapter that would warn them — and the project will have known. *Cost of a paragraph in
`docs/src/cli.md` now:* it is a disclaimer in Consequence 2's exact sense, it reaches only readers
who find the chapter, it tells them about a precondition the door still gives them no way to test,
and it has to be rewritten a few days later when the refusal lands — the kind of two-step edit
`main` has paid for before. *Cost of a release:* a `0.30.3` cut carrying only a documentation
paragraph publishes six crate versions with identical `src/`, which §5 argues against on its own
terms. **I recommend the paragraph now**, narrowly: it is the only option under which a user who
reads the chapter this week learns what the tool does not check, and Consequence 2's objection is
to prose that *substitutes* for a mechanism, not to prose that precedes one by a known slice. If
you prefer silence until the fix, the argument for it is that a warning nobody can act on and that
is withdrawn in days may mislead more than it informs; I weigh it lower, not at zero.

## 9. The owner's decisions — 2026-12-14

**All six §8 decisions authorized as recommended** ("Yes. Proceed.").

1. **Scope.** §6 items 1-3: RFC 071, the version slice riding with its implementation, and the
   register slice.
2. **The channel.** No prebuilt binaries until someone asks. D1's trigger becomes an **`event:`**;
   RFC 070 S2 and S3 stay unauthorized; `rfcs/destination-sequence.md`'s Phase V paragraph records
   the four grounds and names this decision.
3. **The version.** `0.30.3` is retired as a placeholder; the next release is **`0.31.0`**. The
   `CHANGELOG.md` entry says so and records that the cut condition it carried is superseded; the
   heading is renamed by the version slice, not before.
4. **C4.** Scoped next cycle and given a register row now — **D16**, with a `release:` trigger and
   a dated rule-7 amendment at `rfcs/handoffs/post-0.30.2-scope/scope-and-decision-points.md` §14.
5. **D4.** Retired, with its item recorded as a known weakness in `rfcs/destination-sequence.md`'s
   Phase IV paragraph and the retirement named in the changelog entry, per rule 6.
6. **Interim disclosure.** `docs/src/cli.md` §6 and `crates/loeres-cli/README.md` now state that
   the door checks neither precondition.

**A seventh decision, later the same day.** RFC 071's §7.3 — the one design question that was the
owner's rather than the architect's — was authorized ("Yes."): RFC 047 §2.2 gains **Amendment 3**,
binding every front door to establish both preconditions before it solves. That answer froze
RFC 071, which moved to `rfcs/accepted/` with its row moved in `rfcs/README.md`, and the
implementation handoff is at `rfcs/handoffs/release-0.31.0/implementation-handoff.md`. The
amendment's text is fixed verbatim at RFC 071 §7.3.1 and lands in S1's own commit; the version
slice rides with the same commit, because S1 is the slice that breaks a caller.

### 9.1 What the disclosure says, after a claim of mine was falsified before it shipped

The first draft of the `docs/src/cli.md` paragraph offered the reader a test: *"solve the same file
from two different `initial` vectors; if the answer moves, the problem is not convex and neither
answer is a minimum. A problem in the class gives the same answer from any start."*

**The last sentence is false, and the class this project admits is what falsifies it.** RFC 061
accepts singular-but-PSD `Q` deliberately — `require_positive_semidefinite` has a fixture for it —
and a singular `Q` has a flat direction, so a problem squarely inside the class can have infinitely
many minimizers and return a different one from each start. The test as drafted would have told a
reader with a legitimate problem that their answer was worthless.

**It is also weaker in the other direction**, which the draft did not say: an out-of-class `Q` can
be stable from every start a reader tries, so a file that passes the test has not been shown to be
in the class. And the door prints no objective value, so a reader cannot even compare the two
answers' quality with the door alone.

The paragraph now states exactly what a moving answer proves — *either* out of class *or* more than
one minimum, with the door unable to tell them apart — and that a stable answer proves nothing.
**Recorded here rather than silently corrected** because it is one class of mine recurring: a true
statement about the general case asserted over a specific case the project's own design admits.
The nearest precedent is RFC 058's Amendment 6 — *"would produce a fixture that does not
converge"*, too strong for a `Q` whose numbers made the copied rule safe — and it reached a tracked
corpus file because an implementer transcribed it faithfully. This one was caught before the
paragraph was committed, which is the only difference that matters.
