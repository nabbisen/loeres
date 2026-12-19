# RFC 047 - The State Worth Aiming At

**Status.** Accepted (design frozen 2026-10-29). Amendments 1-4 were made while Accepted, under
RFC 000's in-place-amendment rule. Amendment 3 authorized a new obligation, implemented by
RFC 071 S1; Amendments 1, 2 and 4 are corrections and authorize no implementation.

**Author tier.** `architect`.

**Governing scoping.** Authorized by the owner on 2026-10-29 ("Authorized."), on the decisions
recorded in architect review 114. Architect strategy 106, requested by the owner on 2026-10-28 — *"let's
establish an overall strategy … let's acknowledge those setbacks as we work together to define
the ideal future state and the ultimate goal we should aim for."* Architect review 114 §1 and §3
corrected 106 §3's goal statement and decided what this RFC may contain; architect review 114 §2
settled the audience question whose answer §2.2 below records. 106's own §5 sequencing and §6
cost estimates are **deliberately not here** (114 §3).

This RFC states a destination and the properties that would constitute arriving. **It prescribes
no implementation**, authorizes no slice, and adds no gate. Each later theme is its own RFC and
is answerable to §2 and §3 of this one.

## 0.1 Amendment 1 (2026-12-04)

**Defect.** §3.1's property-**E** evidence went stale when RFC 058 shipped, and in three ways
rather than the one I had flagged. **Change.** §3.1's measurement paragraph is struck and restated
in place. **Reason.** This RFC is in `rfcs/accepted/` and is current-facing; property **G** turns
property **B** on the project's own documents, so a false present-tense measurement here is the
thing this RFC itself forbids.

### A1.1 What went stale, measured 2026-12-04

1. **"Across all 61 fixtures"** — the corpus holds **62** since RFC 058 Amendment 6's
   correlated-`Q` fixture. This was the one consequence RFC 058 A6.5 predicted.
2. **"spanning schema versions 1, 2 and 3"** — RFC 058 Option A′ replaced `schema_version` with
   **`fixture_contract`** (`baseline`, `cache`, `constrained`). The phrase names a key the tree no
   longer has. **A6.5 did not predict this one**, and architect review 144 found it while fixing
   the first.
3. **"uniform with a strictly additive extension … No key is renamed, dropped or redefined"** — the
   substantive one. RFC 058 S1 added `quadratic`/`linear` as an objective form **mutually exclusive**
   with `quadratic_diag`/`center`, so the corpus's grammar is uniform *per contract* with one
   exclusive choice, not a single additive schema. And A′ did rename a key, at the top level rather
   than inside the tables this sentence scopes to.

### A1.2 Property E is better satisfied, not worse

Worth stating so the strike is not read as a retreat. §3.1's concern was that **E** — the map from
a declarative file to a `QuadraticObjective` — might be an aspiration. RFC 058 S1 exists *because*
that map held one way only: every sugar file was a `QuadraticObjective` while most
`QuadraticObjective`s were no file. A general `Q` is now expressible and one fixture exercises it,
so **E** holds more widely than when this was recorded. What changed is the shape of the evidence,
not its direction.

### A1.3 Scope of this amendment

§3.1's measurement paragraph only. No property is restated, no anti-goal is touched, and §2.2's
problem-class statement — which RFC 058 was written to honour — is unchanged. This RFC remains
**Accepted (design frozen 2026-10-29)**; Phases IV-VI remain unimplemented.

## 0.2 Amendment 2 (2026-12-05)

**Defect.** §2.2's precondition clause said `Q` symmetric positive semidefinite is "an unverified
caller precondition" when positive semidefiniteness was checkable nowhere in the tree — true when
written, stale the moment `require_positive_semidefinite` ships. **Change.** §2.2's precondition
clause is struck and restated in place. **Reason.** Property **G** turns property **B** on this
project's own documents, so a false present-tense claim here is the thing this RFC itself forbids.
RFC 061 §6 requires this amendment to land in the **same commit** as the check it describes:
amending early would describe a check that does not yet exist, amending late would leave the
struck sentence live a moment longer than the fact it misdescribed.

### A2.1 §2.2's precondition clause, restated

The struck-and-restated sentence is in `## 2.2` itself, not duplicated here, per Amendment 1's own
convention. In full: `Q` symmetric and positive semidefinite, each checkable on request
(`require_symmetric`, RFC 058 S2; `require_positive_semidefinite`, RFC 061 S1), neither checked by
default.

### A2.2 Scope of this amendment

§2.2's precondition clause only. The problem class itself does not change: `Q` is still a general
`n × n` matrix, still required finite, symmetric and positive semidefinite. What changes is that
both conjuncts are now checkable on request rather than unverifiable; neither is checked by
default. No other RFC 047 section is touched. This RFC remains **Accepted (design frozen
2026-10-29)**; Phases IV-VI remain unimplemented.

## 0.3 Amendment 3 (2026-12-14)

**Addition.** §2.2's problem-class clause described only the library's side of each precondition —
*"checkable on request … and neither checked by default."* It said nothing about what a **front
door** — whose audience cannot make that request — must do. **Change.** §2.2 gains a new
paragraph, immediately after the block quote and before the *"`Q` is a general `n × n` matrix"*
paragraph, binding every front door to check both preconditions before it solves. **Reason.**
RFC 071 (*"A Door That Refuses What It Cannot Solve"*) found the command-line door answering
problems outside §2.2's class and calling them `solved`; the owner decided 2026-12-14 (*"Yes."*)
that the obligation belongs here rather than only in RFC 071, because every future front door
inherits it and property **G** then subjects the claim to a gate. Authorized at RFC 071 §7.3.1.
~~Its text is transcribed below verbatim rather than paraphrased.~~ **Superseded 2026-12-19 by
Amendment 4 — see `## 0.4 Amendment 4`.** A3.1 below cites that text instead of transcribing it.

### A3.1 The paragraph, cited

Not reproduced a third time. The live text is `## 2.2`'s own paragraph, immediately after the
block quote; the text this amendment was authorized to add is `rfcs/done/071-a-door-that-refuses-
what-it-cannot-solve.md` §7.3.1. See Amendment 4 for why a citation replaced the verbatim copy
this subsection used to hold, and for the non-claim that governs the two copies which remain.

### A3.2 Scope of this amendment

§2.2 only, and only by addition. Amendments 1 and 2 were repairs, each striking a sentence that
had gone false; this one adds an obligation that was never stated, and strikes nothing. The
problem class does not change, no property is restated, no anti-goal is touched, and no other
RFC 047 section is edited. §2.2's existing *"neither checked by default"* stays exactly as
Amendment 2 left it — the new paragraph's own last clause says so, so the two cannot be read as
contradicting each other. This RFC remains **Accepted (design frozen 2026-10-29)**; Phases IV-VI
remain unimplemented. Lands in the same commit as RFC 071 S1: amending before S1 exists would
describe a door that does not check; amending after would leave this paragraph silent about a
door that had already started refusing.

## 0.4 Amendment 4 (2026-12-19)

**Defect.** Amendment 3's paragraph was held three times across two files: live in `## 2.2`,
verbatim again in A3.1, and verbatim a third time in `rfcs/done/071-a-door-that-refuses-what-it-
cannot-solve.md` §7.3.1 — the text RFC 071 §7.3.1 itself authorized. Nothing asserted that any
pair of the three agreed. **Change.** A3.1 no longer quotes the paragraph; it cites `## 2.2` for
the live text and RFC 071 §7.3.1 for the text Amendment 3 was authorized to add. Copies go from
three to two. **Reason.** Measured, not supposed: the file loses about six lines of duplicate and
gains about eight of record, so this amendment's gain is not in the line count. It is that
normative text held twice can drift and nothing asserted the copies agreed; a reader comparing
A3.1 against `## 2.2` after some later edit to either would have had no way to know whether a
difference was deliberate or decay. The record is paid once, here, and the drift risk this
amendment removes is permanent, not merely reduced, because there is now exactly one live copy
to drift from.

### A4.1 Scope of this amendment

A3.1 only, and only in how it points at the paragraph Amendment 3 added. No text of `## 2.2`
changes, no property is restated, no anti-goal is touched, and no other RFC 047 section beyond
Amendment 3's own lead-in sentence (struck and restated above, for the same staleness reason) is
edited. **The two copies this amendment leaves are not asserted to agree with each other.**
`## 2.2` is live and may be amended again; `rfcs/done/071-…` §7.3.1 is frozen, as every `done/`
RFC is. A gate equating them would forbid a legitimate future amendment to `## 2.2` — RFC 071's
own text would then have to move in lockstep with a live RFC it does not govern — so none is
added. This amendment states that non-claim rather than leaving a reader to wonder why nothing
holds the two together. This RFC remains **Accepted (design frozen 2026-10-29)**; Phases IV-VI
remain unimplemented. Authorizes no implementation: this amendment is a record correction, like
Amendments 1 and 2, not a new obligation like Amendment 3.

## 1. Why a destination needs to be tracked

This project's evidence apparatus is unusually complete and points inward. Twenty gates, a
conformance corpus with exact references, an RFC lifecycle, a hand-recomputed source-identity
anchor held across twelve consecutive releases, and a hash-pinned review record per slice — all
of it serves a reader who has already cloned the repository.

`rfcs/review-evidence-index.md` states, from RFC 020 §11.1, that archived review bundles are
historical/private review input and **not a public normative source**. A strategy that lives
only in that corpus is therefore a document the apex documents may never cite as their
destination, however carefully it is written. That is the whole reason this RFC exists: so
`ROADMAP.md` can stop being a list of milestones with nothing stated for them to be milestones
*toward*.

### 1.1 The one diagnosis this destination answers

Every significant defect this project has found in itself lived in a gap no gate spoke to, and
every one was found by a person noticing rather than by the machinery. The gates grew by
incident — sixteen, then nineteen, then twenty — so their coverage traces this project's
**history of failures** rather than its **surface of risk**. The destination below is written as
properties precisely because of that history: an unchecked claim here rots exactly as the
unchecked claims it catalogues did.

## 2. The goal

> **loeres should be the optimization solver whose claims its user can verify rather than
> believe — each one checkable against the artifact they received — and whose first solve, for a
> newcomer, is their own problem rather than our example.**

The two halves are one claim. The first is nearly true inside the repository and unevidenced
outside it. The second is false today. The bridge is to turn the verification apparatus outward:
the same evidence that lets this project assert its properties should let a user, or their
auditor, check them against the artifact they received.

### 2.1 What this goal deliberately does not say

**Not *safety-critical*, not *safety-relevant*, not *certified*.**

`docs/src/threat-model.md` states that this project ships no formal security proof, no safety
certification and no claim of release-readiness, that no dedicated safety-critical
engineering-use disclaimer exists (OQ-012 open), and that Apache-2.0 warranty language is not an
engineering-use or deployment-suitability assessment. It places system-level hazard analysis,
independent validation, safe fallback behaviour, watchdogs, resource limits and regulatory
assurance with the user.

The engineering properties that make loeres **fit to evaluate** for a constrained target are
`no_std`, no `alloc`, no panic, bounded iteration, determinism, and zero external dependencies
on the device path — each asserted by a gate, which is the only reason they may be stated at
all. Fitness for any particular safety-relevant system is the integrator's hazard analysis.
**No document deriving from this RFC may widen that**, and a goal sentence that reads as a
suitability claim is a defect in this RFC, not a stylistic preference (architect review 114 §1.1,
where exactly that defect was found and removed).

### 2.2 The problem class, stated

Settled from the trait set in `crates/loeres/src/problem.rs` rather than from intent (architect
review 114 §2.1):

> **Minimize `f(x) = ½xᵀQx + cᵀx` subject to `lo ≤ x ≤ hi` and `Ax ≤ b`, with all data finite and**
> ~~**`Q` symmetric positive semidefinite as an unverified caller precondition.**~~
> **Superseded 2026-12-05 by RFC 061 — see `## 0.2 Amendment 2`.** **`Q` symmetric and positive
> semidefinite, each checkable on request (`require_symmetric`, RFC 058 S2;
> `require_positive_semidefinite`, RFC 061 S1) and neither checked by default. There are no
> equality constraints and no free variables.**

> **A front door checks both.** The clause above scopes the library, whose caller can make the
> request. A front door's audience cannot: a user who writes a problem file has no place to ask.
> So every front door — the command-line door, and any later one — establishes symmetry and
> positive semidefiniteness before it solves, and refuses a problem that fails either rather than
> answering it. The library's default is unchanged by this; a door is not a default.

`Q` is a general `n × n` matrix, not a diagonal one. `m` may be zero. Equality constraints and
unbounded variables are **absent from the design**, not unimplemented: `LinearInequalities` is
the only constraint trait in the family, and finiteness of `Q`, `c`, `A`, `b` and the bounds is
validated rather than optional.

This sentence is normative for every user-facing document and every front door. It is also the
reason the first user-facing input format is a native one: a reader for a standard exchange
format — MPS for linear programs, QPS for quadratic — would accept, **as a matter of design
rather than of tuning**, a large class of files whose only honest answer is refusal, because
equality rows and free variables are ordinary features of such files. Such a reader remains a
legitimate later deliverable, on top of a settled native format; when it comes, **the scope
rejection is the deliverable and the parser is the easy half** — it must name the out-of-scope
feature in the file's own vocabulary and point at what this solver does solve.

## 3. The properties that constitute arriving

Written as properties, not features, so that each can be asserted rather than claimed.

| | property |
| --- | --- |
| **A** | A stranger solves **their own** problem without writing Rust and without cloning the repository. |
| **B** | **Every claim a user can read is asserted by a gate** — the install command, the version pin, the usage snippet, the printed output, the supported scope. |
| **C** | The **published artifact is the reviewed deliverable**, and the identity anchor covers what users receive, not only what this project archives. |
| **D** | **Scope is stated in the user's vocabulary and refusal is a first-class answer** — a non-converged solve, an out-of-scope file and an unrepresentable precision each say what cannot be done and why. §2.2 is the scope that must be stated. |
| **E** | **Graduating costs a translation, not a rewrite** — the file a newcomer writes maps onto the traits an integrator implements. |
| **F** | The device path's guarantees **survive the front door** — nothing new reaches `loeres`, `loeres-backend-static` or `loeres-device`. |
| **G** | **This destination and the claims about it are themselves subject to B** — no current-facing document may state a version, a release list or a scope that the workspace contradicts, and that is asserted mechanically rather than by review discipline. |

**G is not symmetry for its own sake.** It was added because a review of this RFC's own source
material found `docs/src/threat-model.md` opening with *"This chapter describes the implemented
v0.20.0 …"* against a `0.24.1` workspace, with a release list two releases short, in the one
document a cautious integrator relies on — and all twenty gates passing, because the only
currency check over that file is a blocklist of phrases each added after an earlier incident
(architect review 114 §4). A destination that cannot detect its own staleness is the defect in
§1.1 reproduced at the top of the document hierarchy.

### 3.1 Property E is satisfiable, measured

Recorded here because E was the property most at risk of being an aspiration. ~~Across all 61
fixtures of `conformance/`, spanning schema versions 1, 2 and 3 and both solver families, the
`[problem]` and `[config]` tables are **uniform with a strictly additive extension**: five
problem keys and three config keys in every fixture, plus a constraint block in the 48 fixtures
that have constraints. No key is renamed, dropped or redefined across the three versions
(architect review 114 §5).~~ **Superseded 2026-12-04 by RFC 058 — see `## 0.1 Amendment 1`.** As
measured then: **62** fixtures across the three contracts `baseline` (4), `cache` (9) and
`constrained` (49) — RFC 058 Option A′ replaced the `schema_version` key with `fixture_contract`,
so the "three versions" above no longer name anything in the tree. The `[problem]` and `[config]`
tables remain uniform **per contract**, with three config keys and five problem keys plus a
constraint block where constraints exist; but the extension is **no longer strictly additive**,
because RFC 058 S1 added `quadratic`/`linear` as an objective form **mutually exclusive** with the
`quadratic_diag`/`center` sugar. One fixture uses it. Property **E** is better satisfied than when
this was written, not worse — S1 exists because E's map held one way only — but the evidence is a
uniform-per-contract corpus with one exclusive choice, not a single additive schema.

So a declarative description of this library's problems is known to be small, sufficient and
already gated, and its keys map onto `BoxBounds` and `LinearInequalities` directly. **The
corpus's schema is ancestry, not compatibility**: `conformance/README.md` states that runtime
crates do not parse these files and do not depend on the fixture schema, and the schema has
versioned three times to serve test needs. A user-facing format must be its own contract,
related to the corpus by an **asserted** gate rather than by resemblance — two TOML formats that
look alike and differ subtly is the confusion property D forbids, and it would be this project's
own doing.

## 4. Anti-goals

These constrain as much as §3 does. Each is a decision, not a preference.

- **Not a general-purpose solver suite.** The kernels solve the narrow class in §2.2. Breadth
  would dilute the evidence claim, which is the asset. Narrow and defensible beats broad and
  plausible.
- **Not Python-first.** A binding may come; it must never become the only door, or the device
  path becomes a second-class citizen of its own library.
- **Not a hosted service.** It would make this project the trust root for other people's data.
- **No channel without verifiable artifact identity.** Stated on identity, not on connectivity:
  a channel is not disqualified for needing network, and is disqualified for shipping an
  artifact with no version identity to compare against.
- **No claim without a gate.** If a property cannot be asserted mechanically, it is not claimed
  in user-facing text. This is the direct answer to §1.1, and §3's property G applies it to this
  RFC's own descendants.

## 5. What this RFC does not decide

Named explicitly, so that their absence is a decision rather than an omission:

1. **Sequencing and cost.** Which phase comes first, what each costs, and what may be cut remain
   in the review corpus as advisory architect material, revised as each is measured. Freezing an
   unmeasured order under an Accepted RFC's amendment discipline would buy churn (architect
   review 114 §3).
2. **The binary-identity question.** What the release identity of a binary artifact is, in a
   project whose anchor is RFC 028's uncompressed-tar SHA-256 of source. Property C depends on
   its answer; this RFC does not supply one, and no channel that ships a prebuilt artifact can
   be entered honestly before it has one.
3. **The user-facing format's spelling.** In particular whether the diagonal `quadratic_diag`
   form the corpus uses is the right user-facing shape when the trait admits a general `Q`.
4. **Which distribution channel.** Only the anti-goal above constrains it.

## 6. Risks to this destination

**The assurance apparatus is both the asset and the cost.** Twenty gates, a conformance corpus, a
review record per slice and a hand-verified identity anchor are maintained by one owner and a
mid-capability implementer tier. Pursuing properties A, C and B outward adds a front door, an
artifact-identity model, per-platform distribution and an externally runnable evidence suite. That
could plausibly enlarge the surface that must stay green by a large factor — **an impression, not
a measurement** — and a strategy that outgrows its maintenance is how a project acquires the
unchecked gaps §1.1 describes.

Two disciplines bound it by construction, and both are already in §4: **no claim without a
gate**, which stops a phase from shipping a claim it cannot assert; and **narrow before broad**,
which every anti-goal exists to protect.

If this destination must be cut, cut **breadth of distribution** — one ecosystem done well, with
real artifact identity, beats several that lag. Do not cut property **C**: an unidentified
artifact is the one outcome that would contradict the project's first principle outright.
