# RFC 058 - A Format That Can State The Class We Claim

**Status.** Implemented (v0.26.0). Amendments 1-6 were made while Accepted, under RFC 000's in-place-amendment rule.

**Author tier.** `architect`.

**Governing scoping.** RFC 047 properties **A**, **D** and **E**, and
`rfcs/destination-sequence.md` Phase III, *the front door's contract*. Occasioned by scoping
`0.26.0` on 2026-12-03: the conformance corpus's format cannot express the problem class RFC 047
§2.2 makes normative for every front door, so Phase III's contract cannot be written on it. The
owner authorized `rfcs/handoffs/release-0.26.0/scope-and-decision-points.md` on 2026-12-03,
including its §3 recommendations; §3 below records what that settled.

**Target release: `0.26.0`.** A minor, and Semver 2.0.0 clause 7 is the reason rather than the
project's `0.x` convention: S1 and S2 introduce new backward-compatible functionality **to the
public API**, which clause 7 makes a MUST. S2 also redefines `ValidationScope::ALL`, whose value
an external caller can compare against. Neither change breaks a caller who does not ask for it.

## 0.1 Amendment 1 (2026-12-03)

Made while Accepted, under RFC 000's in-place-amendment rule, **before any implementation
handoff**, so nothing built on the defective text.
**This amendment must be named in the Status line when the file moves to `rfcs/done/`.**

**The defect is mine and it is in §4.1.** Measuring the touch points to write the implementation
handoff falsified a sentence the freeze rested on.

### A1.1 `schema_version` is a fixture-contract selector, not a format generation

§4.1 read: "`schema_version` moves 3 → 4, and all 61 fixtures move with it in this slice, so
exactly one grammar is live. Two accepted schema versions would be two sources of truth, which is
RFC 048's and RFC 053's lesson." **Both halves are false.** Measured 2026-12-03:

```text
conformance/adversarial   31 fixtures   all schema_version = 3
conformance/extended       6 fixtures   all schema_version = 3
conformance/smoke         24 fixtures   4 x v1, 9 x v2, 11 x v3
                          --
                          61 total      48 at v3, 9 at v2, 4 at v1; every file declares one
```

So **48 of 61 are at schema 3**, not all 61, and **three contracts are live today**, not one. The
`61` was a number I had measured correctly for a different predicate — 61 of 61 fixtures use
`quadratic_diag`, which §2.2 still asserts truthfully — and then carried to `schema_version`,
where it does not hold.

**Why this is a design error and not a typo.** Each version pins a *different, mutually exclusive
required-field set*, asserted at `xtask/src/checks/conformance.rs:483-520`:

| version | fixtures | what the contract requires |
|---|---|---|
| 1 | `pfo-box-*` (4) | `validation_state` must be `validate-all-inputs`; `execution_mode`, `evidence_state` and `[evidence]` must be **absent**; requires both `device-reference-smoke` and `cluster-reference-smoke` |
| 2 | `pfo-cache-*` (9) | `validation_state` must be `respect-backend-validation-state`; `execution_mode` and `evidence_state` **required**; `[evidence]` **reserved** — derived from `evidence_state`, never written |
| 3 | constrained QP (48) | RFC 027 S4's shape, with its own struct and runner (`conformance.rs:182`, `:215`, `conformance/constrained.rs`) |

Collapsing these into one grammar would make every one of those fields optional and dissolve the
per-version MUSTs. The v1 assertion *"schema_version 1 must not use execution_mode,
evidence_state, or `[evidence]`"* would lose the key it is predicated on and have to be rebuilt on
a new discriminator — **renaming the selector rather than removing it, at the cost of the
assertions in between.** That is a net loss under property **B**, which is the opposite of what
this RFC exists to do.

**The citation did not support the claim.** RFC 048 is one release list and RFC 053 is one
sequence: a single source of truth **about one fact**. Three schema versions are not three
accounts of one fact; they are three contracts for three kinds of fixture. The lesson was
misapplied.

**Why §4.5 did not catch it.** The five freeze measurements covered the objective constant, the
error payload, `MatrixAccess` and the symmetry counts. **None tested a claim about the schema,
because I did not notice §4.1 contained one** — the measurements tested what I had flagged as
uncertain, not what I had asserted in passing. An assertion made in passing is exactly the kind
this project's gates exist to catch, and this one was in prose a gate does not read.

**The decision point, which is the owner's.** The three options and their costs:

- **Option A — *recommended when written; superseded by A1.4, which measured it against the owner's design philosophy and found it wanting.* S1 adds `quadratic` and `linear` to the constrained contract only,
  bumping it 3 → 4; v1 and v2 are untouched.** The 48 constrained fixtures move; the 13 others do
  not. *Cost:* four live contracts instead of three, and nothing in the repository yet caps or
  justifies that growth — A1.2's per-contract assertion is what keeps each one honest. *Gain:* no
  assertion is lost, the general objective lands where the constrained class already lives, and
  S1's size stays as scoped.
- **Option B — add the two keys to contract 3 with no version bump**, since they are additive and
  §4.1 already makes them mutually exclusive with the sugar. *Cost:* cheapest, no fixture churn at
  all — but `schema_version = 3` would then admit two objective shapes, which loosens the one
  thing a version exists to pin, and a reader could no longer tell a file's objective shape from
  its version. *Risk:* erodes the selector this amendment has just established as the mechanism's
  point.
- **Option C — migrate all 61 to a single contract 4, as the frozen text literally said.** *Cost:*
  largest by far. Every per-version MUST must be re-expressed conditionally against a new
  discriminator, 61 fixtures churn, and the v1 and v2 absence assertions are the likeliest
  casualty of that rewrite. **My assessment is No-Go:** it spends the corpus's evidence value to
  satisfy a sentence measurement has already shown to be the wrong goal.

### A1.2 S4's assertion must be keyed by contract, under every option

§4.4 required "one assertion, both directions: the keys the specification defines are exactly the
keys the fixtures use". **As written that is unsatisfiable across these contracts**, and would
have failed in implementation under any of A, B or C: a v1 fixture legitimately lacks
`execution_mode`, and a single global key set must read that either as a specification key no
fixture exercises or as a fixture missing a defined key. The assertion is therefore **per
contract** — for each live `schema_version`, the keys the specification defines for that contract
are exactly the keys its fixtures use, both directions. §4.4 is updated in place.

### A1.3 Monotonicity and authorization

**Monotonicity (roadmap §1.5), as RFC 000 clause 4 requires.** None of its six rules is engaged:
this amendment touches the conformance corpus's schema and an `xtask` assertion, adds no required
method to a frozen core trait, requires no `alloc`, moves no orchestration into core and
introduces no dynamic dispatch. No published crate carries the corpus — no manifest under
`crates/` references `conformance/`, and `toml` remains an `xtask`-only dependency — so no
caller's compiled code depends on the schema, under any option.

**Authorization.** No schema mechanic is authorized for implementation until the owner chooses
among A, B and C. **Everything else in RFC 058 remains authorized by the 2026-12-03 freeze**: S2,
S3, and all of S1 apart from the version mechanic — the two keys, the sugar translation, the
objective-value convention, the mutual exclusivity and the `linear`/`center` distinction are
untouched by this amendment.

### A1.4 Option A measured against the owner's design philosophy — and it fails

The owner all but approved Option A on 2026-12-03 and asked that it first be verified against the
project's fundamental philosophy: *finally clean, safe and secure, robust and sophisticated*, with
APIs and UX such that **users are not confused or made to misunderstand**. Verified, and **A does
not meet it.** Two measured reasons.

**1. `schema_version` is not a version, and RFC 017 says so in terms.** RFC 017 §11.4:

> RFC 017 **freezes** `schema_version = 2` for every fixture containing `evidence_state`,
> `execution_mode`, or cache-specific sections. Existing RFC 013 baseline fixtures
> **remain** `schema_version = 1`.

"Freezes" and "remain" are the operative words: the number is bound permanently to a **content
class**, and the binding is enforced in both directions (`validate_v1` rejects a v1 file carrying
evidence keys; `validate_v2` rejects a v2 file without an `evidence_state`). A v1 fixture is
**current by design, not legacy awaiting migration**. `docs/src/development.md:157-160` describes
v2 the same way — fixtures that "exercise cache hit/miss, insufficient scope, …", a *kind*, not a
vintage. Nothing anywhere compares versions by order: every site is exact equality
(`conformance.rs:182`, `:215`, `:401-403`). So the key is a **contract discriminator wearing a
version's name**.

The same name means something genuinely different one directory away:
`xtask/target-profiles.toml`'s `schema_version` is a real format version, and
`target_profiles.rs:291-294` accepts exactly one value. **One name, two concepts** — already a
confusion, and property **D** is this RFC's own governing property.

**2. Option A would leave the live values `1`, `2`, `4` — a gap where a reader expects history.**
A moves all 48 constrained fixtures from 3 to 4, so 3 ceases to exist. Today's `1, 2, 3` happens
to coincide with the order the three contracts were introduced (RFC 013, RFC 017, RFC 027), so the
generational misreading has never yet cost anybody anything. **A breaks that accident visibly.** A
stranger opening `conformance/README.md` and seeing a corpus of files marked 1, 2 and 4 can only
conclude that the 1s and 2s are two generations stale and a 3 was withdrawn. Every part of that is
false. That is not a latent misnomer; it is the format actively asserting something untrue about
the project's own evidence asset, which is the confusion class the owner names as important.

Scored against the philosophy, A is: **robust yes** — it preserves every existing assertion, which
remains its genuine virtue and is kept below; **clean no** — a fourth value on a misnamed key, with
a gap; **sophisticated no** — it is the minimum-change option, not a designed one; **users not
confused: fails outright.** A misnomer that compounds is precisely the "harm in the future"
the owner's standing rule against carried debt is aimed at.

#### Option A′ — the philosophy-matching form, and my revised recommendation

**Replace the discriminator with a named contract key** and let the constrained contract simply
gain `quadratic` and `linear` under S1's existing mutual exclusivity:

```toml
fixture_contract = "constrained"     # was schema_version = 3
fixture_contract = "cache"           # was schema_version = 2
fixture_contract = "baseline"        # was schema_version = 1
```

The spellings are the repository's own vocabulary, not new coinage: RFC 017 §11.4 calls the v1 set
"RFC 013 **baseline** fixtures", the v2 set is `pfo-cache-*`, and v3 is the **constrained** QP
corpus of RFC 027 S4.

What this buys, beyond fixing the two defects above:

- **The 3 → 4 question dissolves.** A name is not bumped. There is nothing left to decide about a
  version mechanic, which is what A1.1 left open.
- **Option B's defect dissolves too.** B was cheap but let one version admit two objective shapes,
  so a reader could not tell a file's shape from its number. A contract named `"constrained"`
  never promised an objective *shape* — it names the problem **class**, which is exactly what
  RFC 047 §2.2 makes normative, and S1's mutual exclusivity keeps each file unambiguous. A′ is
  therefore B's low cost without B's loss.
- **A1.2's per-contract assertion becomes natural** to state and to read: *for each named
  contract, the keys the specification defines are exactly the keys its fixtures use.*
- **Adding a fifth contract later costs no confusion at all**, because named peers imply no
  ordering. That answers the "uncapped growth" cost A1.1 recorded against A, which was really a
  cost of numbering rather than of count.
- **The two concepts separate.** `xtask/target-profiles.toml` keeps `schema_version`, where it is
  correctly named and single-valued.

**Measured cost.** 61 fixtures change one line each; `conformance/README.md` and
`docs/src/development.md` change their description; two `xtask` sites parse and dispatch
(`conformance.rs`, `conformance/constrained.rs`). `target_profiles.rs` is untouched. Files under
`rfcs/done/` keep their text — RFC 000 forbids amending them, and their prose stays accurate as
history.

**Why this churn is justified when A1.1 assessed Option C's churn as No-Go**, since the two look
alike at a glance and consistency is owed here. C's churn was **semantic**: it collapsed three
contracts into one, which meant re-expressing every mutually exclusive MUST against a new
discriminator and put the v1 and v2 *absence* assertions at risk — it spent the evidence asset.
A′'s churn is **nominal**: the same three contracts, the same MUSTs, the same dispatch, the same
assertions, with one key renamed and its values spelled as words. It is verifiable key-for-key by
a mechanical diff, and no assertion changes meaning. Churn that risks evidence is not the same
cost as churn that risks a typo.

**What A′ costs against A, stated plainly.** It touches 65 files now instead of 50, and it puts a
corpus migration in `0.26.0`'s CHANGELOG that a future reader must understand. If the owner would
rather spend less this release, the honest cheaper option is **A″ — take A and document the
non-succession** in `conformance/README.md`. I do not recommend it: it writes an explanation of a
misleading key instead of removing the misleading key, and a format that needs a paragraph to stop
being misread is the confusion, not its cure.

**Authorization unchanged.** No schema mechanic is authorized. A′ is my revised recommendation and
the owner's to accept or refuse.

## 0.2 Amendment 2 (2026-12-04)

**Defect.** Amendment 1's A1.4 understated Option A′'s cost, and the owner was asked to decide on
that figure. **Change.** A1.4's cost measurement is corrected in place below; no recommendation
changes. **Reason.** A number offered as the basis of an owner's decision must be measured over the
repository, not assembled from the sites the author had in mind.

### A2.1 Option A′ costs 66 files, not 65

A1.4 listed "61 fixtures + `conformance/README.md` + `docs/src/development.md` + two xtask sites".
Measured across every tracked file, that list **omits `ROADMAP.md:238`**, which names the key:
"the enforced `conformance/smoke/` corpus covers RFC 015 trusted/cache semantics through
`schema_version = 2` fixtures."

The omission is not cosmetic. `ROADMAP.md` is in `doc_currency.rs:24` and `:120`'s required and
current-status sets, so it is one of the project's own current-facing documents — exactly the class
RFC 047 property **G** turns property **B** upon. A rename that moved 65 files and left this one
would leave a current document naming a key the format no longer has.

**For the record, this sentence is not itself a misreading.** Its "through" means *by means of*,
not *up to and including*; it names the key without implying an ordering over it. The sentence is
correct today and would simply have to move with the key.

### A2.2 `CHANGELOG.md` is excluded by design, not by oversight

`CHANGELOG.md:1788` reads "Added nine `schema_version = 2` smoke fixtures for RFC 015 validation-
cache…". Under A′ that line **must not** be rewritten: it records what v0.20.0 shipped, and what
v0.20.0 shipped was a key named `schema_version`. Editing history to match a later rename would
make the changelog a description of the present rather than a record of releases. The same reasoning
excludes it from A″.

### A2.3 A consequence A1.4 did not state: two `done/` RFCs become historical

RFC 017 §11.4 ("RFC 017 freezes `schema_version = 2` …  Existing RFC 013 baseline fixtures remain
`schema_version = 1`") and RFC 013's corresponding text both sit in `rfcs/done/`, **which RFC 000
says is never amended**. Under A′ those sentences become accurate descriptions of a key the
repository no longer has.

That is tolerable but it is not free: it must be handled by **this RFC recording the supersession
explicitly**, naming RFC 017 §11.4 and RFC 013, so a reader who arrives at 017 first is not left
believing the key is current. Under A″ the question does not arise — a 3 → 4 bump leaves 017's
freeze of `2` and 013's `1` literally true.

### A2.4 The strongest point for A″, which A1.4 did not credit

A1.4 dismissed A″ as "writ[ing] an explanation of a misleading key". **`conformance/README.md:9-10`
already contains that explanation**, in plain prose that maps each number to its kind: "RFC 013
fixtures use `schema_version = 1` for baseline device/cluster parity. RFC 017 fixtures use
`schema_version = 2` for validation-cache conformance". So A″'s documentation burden is largely
already paid, and A″ reduces to extending two existing sentences to cover a fourth value and say
why there is no 3.

This is recorded because the case against A″ is weaker than A1.4 made it sound, and an owner
choosing between them is entitled to the stronger version of the option I do not recommend.

### A2.5 Root cause, and what it does not change

Same class as A1.1's falsified 61 and RFC 059 §3.1's unheld claim: a figure stated from the sites
in mind rather than from a measurement over the corpus. The three options' **ranking** is unchanged
— one file does not move A′ past or behind anything — but the figure the owner weighs is now
measured rather than recalled.

**Monotonicity.** Not engaged; A1.3's measurement holds — no manifest under `crates/` references
`conformance/`, and nothing here touches a frozen core trait.

**Authorization unchanged.** No schema mechanic is authorized. A′ remains my recommendation, now at
a measured 66 files.

## 0.3 Amendment 3 (2026-12-04)

**Defect.** None; this records a decision the earlier amendments left open. **Change.** The owner
chose **Option A′** on 2026-12-04. The schema mechanic is now authorized, with the supersession
A2.3 requires stated below. **Reason.** A1.1 left the mechanic unauthorized pending the owner's
choice, and A2.3 made recording the supersession a condition of A′.

### A3.1 What is authorized

The fixture key `schema_version` is replaced by **`fixture_contract`**, a named value drawn from the
repository's own vocabulary:

| `fixture_contract` | Fixtures | Replaces | Contract defined at |
| --- | --- | --- | --- |
| `baseline` | 4 (`pfo-box-*`) | `schema_version = 1` | `conformance.rs:483-520` (`validate_v1`) |
| `cache` | 9 (`pfo-cache-*`) | `schema_version = 2` | `conformance.rs:483-520` (`validate_v2`) |
| `constrained` | 48 | `schema_version = 3` | `conformance/constrained.rs` |

Counts re-measured 2026-12-04: 4 + 9 + 48 = 61, matching the corpus total.

**`xtask/target-profiles.toml`'s `schema_version` is not touched, and that is the point.**
`target_profiles.rs:291-294` accepts only `1` there, and it is a genuine single-valued format
version. After A′ the name `schema_version` denotes exactly one concept in this repository. That —
not the `1, 2, 4` gap — is the defect A′ repairs.

### A3.2 Supersession, as A2.3 requires

**RFC 017 §11.4** ("RFC 017 freezes `schema_version = 2` … Existing RFC 013 baseline fixtures remain
`schema_version = 1`") and **RFC 013**'s corresponding text are **superseded by this RFC as to the
key's name and spelling only.** Both sit in `rfcs/done/`, which RFC 000 forbids amending, so their
sentences stand as accurate descriptions of what v0.20.0 and earlier shipped.

**What is not superseded: the contracts themselves.** RFC 017's freeze of the cache contract to
fixtures carrying `evidence_state`, `execution_mode` or cache sections remains in force, and so do
its six parser rejections — re-expressed per contract name rather than per number, which is what
A1.2 already required. A′ renames the discriminator; it does not relax one field of one contract.
A reader arriving at RFC 017 §11.4 first is to be directed here by the implementation's own
documentation, per S4.

### A3.3 The site inventory, measured rather than estimated

A1.4 wrote "two xtask sites". That is two **files**, so the 66-file figure in A2.1 stands, but the
edit sites within them are ~17, and they are not uniform:

- **`conformance.rs`** owns `baseline` and `cache` via one `Fixture` struct: the field (`:358`), the
  dispatch (`:401-406`), the two contract bodies (`:487`, `:579`), the execution-mode derivation
  (`:719`, `:727`), and three inline test fixtures (`:1643`, `:1664`, `:1683`).
- **`conformance.rs:182` and `:215`** are the **router** — `schema_version_of(&src) == Some(3)`
  (helper at `:202-205`) decides which runner reads a file at all. These are the two sites where a
  mistake silently routes a fixture to the wrong runner, so they are the ones to change first and
  prove.
- **`constrained.rs`** owns `constrained`: the field (`:263`), its assertion (`:353`), a test
  (`:987`), and **`:243`**, which is a *cross-contract* read — `m0_identity(fixture: &Fixture)`
  tests `schema_version == 2` on a schema-1/2 fixture, meaning "this is a cache fixture", and
  becomes a `cache` comparison rather than a `constrained` one. Its doc comment already says
  "schema-1/2 fixture", so the rename makes the code agree with prose that was already correct.

### A3.4 A consequence in A′'s favour that Amendment 1 did not claim

`conformance.rs:401-406`'s dispatch ends in `other => "unsupported schema_version {other}"`. Under a
named variant set, serde refuses an unrecognised value **at deserialization, listing the valid
ones** — so a typo yields `unknown variant …, expected one of baseline, cache, constrained` instead
of `unsupported schema_version 7`, and the three-way dispatch becomes exhaustive with
`constrained` naming the real case (handled by the other runner) rather than falling into a
catch-all. This is the owner's "users not to be confused" criterion met by the mechanism rather
than by a document, and it is an argument A1.4 did not make because it was not measured then.

### A3.5 Scope discipline for the implementation

A′'s churn is **nominal**: no fixture changes which contract it satisfies. The implementation must
therefore prove the mapping was preserved — 4 `baseline`, 9 `cache`, 48 `constrained`, by the same
filename sets listed in A3.1 — and not merely that the suite still passes. `CHANGELOG.md:1788`
stays as written per A2.2.

**Authorization.** The schema mechanic is **authorized** as Option A′ under the 2026-12-03 design
freeze as amended. Every other provision of RFC 058 is unchanged, including the open freeze
measurement that makes S2's device cost the implementer's first task.

## 0.4 Amendment 4 (2026-12-04)

**Defect.** §4.5 item 3 — the one measurement the freeze left open, and therefore the one the
implementation handoff was blocked on. **Change.** Item 3 is measured and closed; its two proposed
branches are both struck as unnecessary. **Reason.** The freeze named this as the implementer's
first task; measuring it before the handoff is written is cheaper than handing over a branch point.

### A4.1 The measurement

| Crate | Files referencing `ValidationScope` / `ValidationCoverage` |
| --- | --- |
| `loeres` | 3 (`lib.rs`, `validation.rs`, `validation/tests.rs`) — where they are **defined** |
| `loeres-cluster` | 11 — the only **consumer** |
| `loeres-device` | **0** |
| `loeres-backend-static` | **0** |
| `loeres-backend-std` | **0** |

`device-size-reference/src/lib.rs` (138 lines) builds a `Problem` and calls
`solve_constrained_projected_first_order`; it names no validation type and calls no validation path.

### A4.2 Item 3's mechanism was right and its implication was wrong

Item 3 predicted that `size-budget` would "pass without having measured anything", and inferred
that a green budget would therefore be "evidence about the reference build, not about S2" — the
unasserted-assertion shape. **The mechanism is correct: the budget will not measure S2.** The
implication does not follow.

S2's symmetry check is reachable only through `ValidationScope`, whose sole consumer is
`loeres-cluster`, and **`xtask/src/checks/zero_bleed.rs:24` already forbids the edge
`loeres-device -> loeres-cluster`**. So S2 cannot reach the device path, and that unreachability is
held by a gate that exists today rather than by this RFC's inference. A green `size-budget` after
S2 is therefore **correct evidence about a real absence**, not a vacuous pass: the thing it would
measure is absent by a gated construction.

**The residual risk is accidental reachability, and it is also already gated.** The `SYMMETRY` bit
and the check function land in `loeres`, which `loeres-device` does depend on, so they sit in the
device path's dependency graph. An uncalled function contributes no `.text`; if a later change made
it reachable from a device entry point, `size-budget`'s ~1 073 bytes of headroom over
`REFERENCE_BASELINE_BYTES = 10_736` is what catches it. Nothing new is needed for that.

### A4.3 What this dissolves

Three options were available once item 3's answer was known, and **all three are now moot**: adding
a validation call to `device-size-reference` and rebaselining `REFERENCE_BASELINE_BYTES` (which
would have changed the meaning of a shipped constraint and required a monotonicity argument under
roadmap §1.5); measuring S2's device cost out of band and recording that the standing budget does
not cover it (a claim with no standing gate); or adding a second reference instantiation with its
own baseline (a new crate and new gate surface). **None is required**, so none is proposed. The
device budget is untouched, no baseline moves, and no claim is left ungated.

### A4.4 Property F, stated rather than assumed

RFC 047 property **F** reads: "The device path's guarantees **survive the front door** — nothing new
reaches `loeres`, `loeres-backend-static` or `loeres-device`." S2 does add a scope bit and an
opt-in check to **`loeres`**, so the sentence is engaged and should not be waved past.

The position this RFC takes, now measurable rather than asserted: F is a constraint on what the
front door pushes into the edge crates, S2 is not the front door, and S2's new surface is opt-in,
consumed only by `loeres-cluster`, and unreachable from `loeres-device` and both backends by
`zero_bleed.rs:24` plus a zero-byte contribution to the reference build. **The device path's
guarantees are unchanged in substance, which is what F protects.** A reader who takes F's clause
literally — *nothing* new in `loeres`, full stop — would reach a different answer, and that reading
is the owner's to impose if he wants it; §4.2 already named F as S2's constraint, and the freeze
authorized S2 on that basis.

### A4.5 Consequence for the implementation

S2 is **unblocked**, and the handoff may cover all of S1-S4 together with Option A′. What the
implementation must *not* do is make the symmetry check reachable from `loeres-device`, either
backend, or `device-size-reference` — not because a new assertion forbids it, but because
`zero-bleed` and `size-budget` both already would, and a change that tripped either is a design
error rather than a budget negotiation.

**Authorization.** Unchanged and now complete: RFC 058 is frozen with **no** open measurement, the
schema mechanic is Option A′ per Amendment 3, and S1-S4 are authorized as written.

## 0.5 Amendment 5 (2026-12-04)

**Defect.** Two of my own, both found during review of the implementation: A4.4's property-F
reasoning covered S2 but not S3, and the implementation handoff's §8 item 2 cited a convention that
does not apply to the predicate it was applied to. **Change.** A4.4 is extended to S3's public
surface; the handoff item is struck and corrected in place. **Reason.** The implementation is
accepted (review 143), and an accepted slice must not rest on an argument that covered only part of
what shipped.

### A5.1 Property F extends to S3, which A4.4 did not anticipate

A4.4 argued property **F** for S2's `ValidationScope::SYMMETRY` bit and `require_symmetric`. It did
not consider S3, because the handoff left S3's placement open and I did not foresee that the
placement would be **forced**.

It is forced: `crates/loeres/src/error.rs:16` carries `#[non_exhaustive]` on `pub enum SolverError`,
which blocks exhaustive matching from outside the defining crate. S3's "no producible refusal goes
unnamed" direction is enforced *by* match exhaustiveness, so the match can only live inside
`crates/loeres`. The implementer's first draft, in `xtask`, failed to compile with `E0004`.

So RFC 058 lands **two** new public symbols in a published crate, not one:
`crates/loeres/src/lib.rs:33` exports `require_symmetric` and `:37` exports
`refusal_vocabulary_case`. **A4.4's position extends to both and is not weakened by the second:**
neither is reachable from `loeres-device` or either backend, neither runs in a solve loop, both are
opt-in, and the device path measures 10 728 bytes against the 10 736 pinned baseline after the real
implementation. The device path's guarantees are unchanged in substance, which is what F protects.

**What does change is the public API of `loeres`,** which is a stability obligation rather than a
device-budget question. A minor release permits additive public API (Semver 2.0.0 clause 7), and
`0.26.0` is a minor, so the obligation is incurred legitimately — but it is incurred, and A4.4 did
not say so.

### A5.2 The handoff's §8 item 2 was wrong, and the error class is a repeat

Handoff §8 item 2 required "numerical parity across all 61 fixtures within `epsilon = 1e-5`". The
corpus pins `solution_abs` at **six distinct values from `1e-8` to `1e-4`**, and `1e-4` is *looser*
than `1e-5`, so the corpus's own tolerances do not establish a uniform `1e-5`, and nothing in the
tree measures one.

**Root cause: a convention lifted out of its context.** The `1e-5` is `rfcs/README.md`'s
"Mechanical checks required before moving an RFC" — a cross-check that moving an RFC changes no
numbers. I applied it to per-fixture solver accuracy, a different predicate.

**This is the fourth instance of one error class in this RFC's lifetime:** A1.1's misapplied RFC
048/053 citation, A1.1's `61` reused from a different predicate, A2.1's file count assembled rather
than measured, and now this. The first three were figures; this one is a *rule*, which widens the
class — the lesson is not only "measure what you assert" but "re-read a convention's own statement
of scope before citing it as a requirement."

**The implementer refused to resolve it silently and was right to.** They flagged the tension,
asserted what the tree can support, and declined to build uninstructed instrumentation. The handoff
item is struck and corrected in place.

### A5.3 The corpus half of §2.2's defect remains open — the owner's decision

§2.2 stated the defect in two halves. **Closed:** the format can now state a general `Q`, and a
general-form problem solves to its sugar twin's minimiser through the real device path. **Open:**
all 48 constrained fixtures still write `quadratic_diag`, so the corpus still cannot express the
class — and `spec_keys` now correctly *forbids* adding a general-form fixture without its paired
specification entry, since S4's purpose is that the two move together.

This is RFC 058's own scope choice, not an implementation shortfall: §4.5 item 5's prediction of
**61** symmetry-`NotApplicable` fixtures only holds if no general-form fixture is added, and the
handoff required that figure. **Whether `0.26.0` should also ship one general-`Q` fixture is the
owner's call.** Cost: an exact rational optimum derived by active-set enumeration for a correlated
Hessian (the corpus's standing evidentiary bar), the paired `CONSTRAINED_SPEC` entry, and an
amendment moving §4.5 item 5's figure. Benefit: the corpus stops claiming a class no fixture
exercises. Recorded rather than decided.

### A5.4 No gate records a published crate's public API — follow-up, not this slice

`xtask/src/checks/public_api.rs` is a **token scan**: it forbids `Vec<`, `String`, `std::`,
`alloc::`, `dyn ` and two error names in the edge crates' public source. It does not record *which*
symbols are public, so this slice widened `loeres`'s API by two symbols with every gate green and
nothing to report it. **Pre-existing and not introduced here**, but it is a claim with no gate in a
project that cares about semver and about APIs users cannot misread. Candidate for a later slice.

**Authorization.** Unchanged. RFC 058's implementation is accepted at `6e424da` (review 143); the
RFC stays in `rfcs/accepted/` until `0.26.0` is cut, when its Status line must name all five
amendments.

## 0.6 Amendment 6 (2026-12-04)

**Defect.** None in the design; this records a scope addition the owner authorized after reviewing
the implementation. **Change.** One correlated-`Q` conformance fixture is authorized, and §4.5
item 5's closing sentence is updated in place. **Reason.** A5.3 recorded that §2.2's defect had two
halves and the S1 slice closed only one; the owner's answer on 2026-12-04 was to close the other.

### A6.1 What is authorized

**One** fixture, in the `constrained` contract, whose `[problem]` uses the **general** objective
form (`quadratic` + `linear`) with a **genuinely correlated** `Q` — a nonzero off-diagonal —
symmetric and positive definite, with at least one constraint row active at the optimum.

**Not authorized:** a second fixture, a translated twin of an existing one, any PSD check, a front
door, or any kernel change. §6's non-goals stand unaltered.

### A6.2 Why a translated twin was considered and rejected

The cheap option was to rewrite an existing fixture's objective in general form. Its optimum is
already verified, so the risk is zero — **and it witnesses the grammar rather than the claim.**
§2.2's sentence is that "a correlated `Q` is what a covariance matrix or a least-squares normal
equation *is*", and a diagonal matrix in general clothing does not show that. Decisively, **a
diagonal `Q` cannot be asymmetric**, so `SymmetryCoverage::Checked` on one proves nothing: a
correlated `Q` is the first fixture where S2's check has something to catch.

### A6.3 The kernels need no change, measured

- **`crates/loeres/src/problem.rs:106-110`'s `gradient_into` is a full general mat-vec**, iterating
  every `(i, j)` including off-diagonals, in the core crate both paths share. A correlated `Q` is
  therefore solved as a correlated `Q`, not silently as its diagonal.
- **`reject_provably_divergent_step`** (`crates/loeres-device/src/solve/constrained.rs:406-435`) is
  already correct for a correlated `Q` and says so: it rejects `α ≥ 2/L` with
  `L = maxᵢ Qᵢᵢ ≤ λ_max(Q)`, sound because `L` under-estimates `λ_max`, and it **deliberately does
  not reject** the band `2/U ≤ α < 2/L` for `U` the Gershgorin bound. It will not wrongly refuse a
  valid step, and it will not help choose one.

### A6.4 The trap: `1/max(q)` is a diagonal identity, not the step rule

Every constrained fixture's header records `step_scale … = 1/max(q)`. **For a diagonal `Q` that is
`1/λ_max`; for a correlated `Q` it is not,** because `λ_max(Q)` can exceed `maxᵢ Qᵢᵢ`. ~~Copying
the convention would produce a fixture that does not converge~~ — **that was too strong, and it
propagated into the fixture's own header before architect review 144 measured it.** The diagonal
rule gives a *larger* step, and it leaves the provably-convergent band `α < 2/U` only when
`1/maxᵢ Qᵢᵢ ≥ 2/λ_max`, that is when **`λ_max ≥ 2·maxᵢ Qᵢᵢ`** — strong correlation. For the
authorized fixture's `Q = [[2,1],[1,2]]`, `λ_max = 3 < 4 = 2·2`, so the diagonal rule would have
been convergent for it too. The trap is that the diagonal rule carries **no guarantee** for a
correlated `Q`, not that it always fails; and a step chosen without a bound invites "fixing" a
non-convergence by loosening a tolerance. The step must be chosen from `λ_max(Q)` or a
Gershgorin-safe bound, and the header must state which, with the value.

### A6.5 Consequences, enumerated so none is discovered late

| Site | Today | After |
| --- | --- | --- |
| `conformance.rs:1534` | `constrained` count `48` | `49` |
| `conformance.rs:1535` | corpus total `61` | `62` |
| `conformance.rs:1541` | doc comment "all 61" | restated per A6.1's invariant |
| `conformance.rs:1562` | `baseline_and_cache + diagonal_sourced == 61` | must split off the one `Checked` |
| `spec_keys.rs`'s `CONSTRAINED_SPEC` | no general-form keys | `problem.quadratic`, `problem.linear` |
| `spec_keys.rs`'s absence test | asserts both keys absent | **inverts** — present in both spec and corpus |
| contract partition | 4 / 9 / 48 | 4 / 9 / **49** |
| symmetry coverage | 61 `NotApplicable` | 61 `NotApplicable`, **1 `Checked`** |

**Two documents go stale and are *not* the implementer's to edit.**
`rfcs/accepted/047-the-state-worth-aiming-at.md:119` says "Across all 61", and `rfcs/README.md`'s
RFC 058 row says the corpus "cannot express it: all 61 fixtures write `quadratic_diag`". Both are
the architect's to correct at review time — 047 by in-place amendment, since it is in `accepted/`
and RFC 000 permits it.

**Authorization.** RFC 058 remains authorized in full, with this one addition. The `0.26.0` cut is
authorized and gated on this fixture's review acceptance (cut plan §2.1).

## 1. Summary

RFC 047 §2.2 states the problem class and binds it to "every user-facing document **and every
front door**". The trait set admits that class: `QuadraticObjective` carries a general `n × n`
`Hessian` and a `Linear` term. The conformance corpus cannot express it — **all 61 fixtures**
write the objective as `quadratic_diag` plus `center`, a diagonal separable quadratic, and
**none** writes a general `Q`.

So the first file a stranger would write cannot state the problem this project says it solves.
That is property **A** failing for the ordinary case — a correlated `Q` is what a covariance
matrix or a least-squares normal equation *is* — and property **E**'s mapping holding in only one
direction.

This RFC settles the format so it states the class (S1), makes symmetry of `Q` a validation
dimension so the precondition §2.2 calls out as unverified can be checked by a caller who asks
(S2), enumerates the refusal vocabulary and asserts it against `SolverError` in both directions
(S3), and binds the specified grammar to the corpus grammar with one gate (S4).

**It does not ship a front door.** No `[[bin]]`, no new published crate. The contract first, the
door in Phase III's remaining half.

## 2. The defect, measured

### 2.1 The class we claim, and the traits that admit it

RFC 047 §2.2, normative:

> Minimize `f(x) = ½xᵀQx + cᵀx` subject to `lo ≤ x ≤ hi` and `Ax ≤ b` … **`Q` is a general
> `n × n` matrix, not a diagonal one.**
>
> This sentence is normative for every user-facing document and every front door.

`crates/loeres/src/problem.rs:55-65` agrees:

```rust
pub trait QuadraticObjective<S: BaseScalar> {
    type Hessian: MatrixAccess<Scalar = S>;   // Q (n × n)
    type Linear:  VectorAccess<Scalar = S>;   // c (length n)
    fn hessian(&self) -> &Self::Hessian;
    fn linear_term(&self) -> &Self::Linear;
}
```

### 2.2 What the corpus can express

Measured 2026-12-03: `conformance/` holds **61** `.toml` fixtures. `quadratic_diag` appears in
**61 of 61**. A key expressing a general matrix objective appears in **0**. The objective section
of `conformance/smoke/qp-linear-2d-single-active-001.toml` is the whole vocabulary:

```toml
[problem]
lower = [-10.0, -10.0]
upper = [10.0, 10.0]
initial = [0.0, 0.0]
quadratic_diag = [1.0, 1.0]
center = [2.0, 2.0]
constraint_matrix = [1.0, 1.0]
constraint_rhs = [1.0]
```

`quadratic_diag` + `center` expresses `f(x) = ½ Σ qᵢ(xᵢ − centerᵢ)²`. Every such problem is in
the class; the class is much larger.

### 2.3 Why this is properties A and E, not taste

- **Property A** — "A stranger solves **their own** problem without writing Rust". For any `Q`
  with an off-diagonal entry there is no syntax. Not slow, not approximate: absent.
- **Property E** — "the file a newcomer writes maps onto the traits an integrator implements". The
  map exists but runs one way only: every `quadratic_diag` file is a `QuadraticObjective`, and
  most `QuadraticObjective`s are no file. A newcomer who outgrows the diagonal case does not
  translate their file, they abandon it — which is the rewrite property E exists to forbid.

A front door on today's format would therefore print §2.2's sentence, because §2.2 requires it to,
and accept a strict subset of it. That is the owner's second principle failing on the first thing
a stranger tries.

### 2.4 Symmetry is a precondition with no way to check it

§2.2 calls `Q` symmetric positive semidefinite "an **unverified caller precondition**". Measured:
`crates/` contains no symmetry check and no PSD check.

For a Rust caller who read the trait docs that is a defensible contract. Once a *file* can carry a
general `Q`, it stops being one: `½xᵀQx` depends only on the symmetric part of `Q`, so a user who
writes an asymmetric matrix — a transposition typo, a row-major/column-major mix-up — gets a
confident, converged, correct-looking answer **to a different problem than the one in their
file**, with nothing printed to say so. S1 is what makes this reachable, so S2 is not separable
from it.

### 2.5 What is **not** wrong, recorded so this RFC is not read as accusing it

`ValidationScope::ALL` is **not** a defect, and I nearly wrote that it was.
`crates/loeres/src/validation.rs:31-34` already says:

> All validation dimensions **known to this release** — composed from the current bits, not a
> forever-complete claim. Later RFCs that add a dimension redefine `ALL` for their release.

The mechanism for adding a validation dimension is already designed, already documented, and S2
uses it rather than replacing it. `ValidationCoverage` is likewise already a *recording*
descriptor with a per-invariant field (`finite`) beside the scope bitset, and is "coherent by
construction" with private fields. S2 extends a sound design; it does not repair one.

## 3. What the scope authorization settled

Recorded here because RFC 047 §5 item 3 left the first of these open, and an authorization is not
self-documenting.

1. **The objective's user-facing shape** — a general symmetric `Q` and a vector `c`, with the
   diagonal-and-center form kept and **defined in terms of the general one**. Alternatives and
   their costs are in the scope file §3.1.
2. **Where a PSD check may live** — the front-door path, not the kernels. §4.2 reads this as *not
   inside the solve loop*, since the front door does not exist yet, and §8 records the one place
   that reading needs care against property **F**.
3. **Whether `0.26.0` opens the door** — no. Contract only.

## 4. Design

### 4.1 S1 — the format states the class

`[problem]` gains two keys:

- **`quadratic`** — `Q`, **flat row-major**, `dimension²` entries. Flat rather than nested for two
  reasons, the second measured after this RFC's first draft: `constraint_matrix` is already flat
  row-major with its shape taken from `dimension` and `constraints`, so one matrix convention per
  format rather than two; and `crates/loeres/src/access/matrix.rs:45-49` already defines
  `ContiguousMatrixAccess` as "dense matrix storage with a **row-major contiguous** backing
  (length `rows * cols`), for kernels such as **a Hessian mat-vec**". The file's layout is
  therefore the layout the kernels already want for `Q`, with no transformation between them.
- **`linear`** — `c`, `dimension` entries.

Together they are `f(x) = ½xᵀQx + cᵀx`, keyed to name `hessian()` and `linear_term()` rather than
to restate them.

**`quadratic_diag` + `center` are retained as sugar**, with the translation stated normatively:

```text
Q = diag(quadratic_diag)
c = −(quadratic_diag ⊙ center)
```

**The objective *value* convention is stated normatively, because the translation drops a
constant.** `½ Σ qᵢ(xᵢ − centerᵢ)²` carries `+ ½ Σ qᵢ centerᵢ²`; `½xᵀQx + cᵀx` does not. The
specification states that a file's objective is its translated form, **without** the constant, and
says so in the user's vocabulary: the reported objective of a sugar-form file differs from the
hand-computed `½ Σ qᵢ(xᵢ − centerᵢ)²` by a constant, and the minimiser is identical. **No
`objective_constant` key is added** — it would be format surface no kernel reads, which is the
same thing the owner's rule rejects elsewhere.

**The two forms are mutually exclusive.** A file carrying both is **refused**, not reconciled: a
reader that silently preferred one would answer a different problem than half its readers expect,
and a format should refuse its own ambiguity rather than resolve it (property **D**).

**`linear` and `center` are deliberately not the same key.** `center` is a minimiser; `c` is a
coefficient vector. They coincide only when `Q = I`. A format in which both appear must keep them
visibly distinct, and reusing one spelling for both objects is the confusion this slice exists to
avoid.

**The `schema_version` mechanic is a decision point, not a settled design — see
`## 0.1 Amendment 1`.** This paragraph originally read that the version "moves 3 → 4, and all 61
fixtures move with it in this slice, so exactly one grammar is live", citing RFC 048 and RFC 053.
Measurement on 2026-12-03 falsified both halves: **48** of 61 fixtures are at schema 3, and three
contracts are live rather than one, because `schema_version` selects a fixture contract rather
than naming a format generation. A1.1 records what each contract requires and carries the three
options with their costs. ~~**No schema mechanic is authorized until the owner chooses.**~~ **The
owner chose Option A′ on 2026-12-04 and it is authorized — see `## 0.3 Amendment 3`.** The key is
`fixture_contract`, with values `baseline`, `cache` and `constrained`. The rest of S1 is
unaffected.

### 4.2 S2 — symmetry becomes a validation dimension

Using the mechanism §2.5 quotes:

- `ValidationScope::SYMMETRY`, the next free bit, with `ALL` redefined for this release exactly as
  that doc comment prescribes.
- `ValidationCoverage` gains a symmetry field mirroring `finite`, with the same two-case shape:
  **checked**, or **not applicable** — the latter for a problem whose `Q` came from
  `quadratic_diag`, where asymmetry is unrepresentable by construction. This is the same honesty
  `FiniteCoverage::NotApplicable` already provides for a scalar whose domain excludes non-finite
  values.
- **The kernels do not run it.** The check is `O(n²)`, allocation-free and `no_std`, and it runs
  where a caller asks for validation, never inside the solve loop. Property **F** and the device
  size and panic budgets are the constraint; §4.5 names what must be measured.

A caller who does not request symmetry coverage sees no change.

### 4.3 S3 — the refusal vocabulary, enumerated once and asserted both ways

Property **D** makes refusal first-class and names three cases — a non-converged solve, an
out-of-scope file, an unrepresentable precision. §2.2 adds two that are **absent from the design
rather than unimplemented**: equality rows and free variables. S1 adds two more that are
properties of a *file*: both objective forms present, and an asymmetric `Q`.

One enumerated vocabulary, asserted in **both** directions against `SolverError`: no document
names a refusal the code cannot produce, and no producible refusal goes unnamed. That is property
**B** and property **G** applied to refusals.

**Prefer an existing variant to a new one.** `SolverError` already carries thirteen, among them
`UnsupportedProblemStructure`, `InvalidInput` and `NonFiniteInput`; an asymmetric `Q` is most
honestly "not a problem in this class". A new variant is justified only if no existing one fits —
the owner's rule against carrying what is not needed applies to an enum as much as to a module.

**Measured constraint on any new variant, and my first statement of it was wrong.**
`crates/loeres/src/error.rs:56` holds
`const _: () = assert!(core::mem::size_of::<SolverError>() <= 16);`. I wrote that a `{ row, col }`
payload "cannot fit". Measured: `DimensionMismatch { lhs: u32, rhs: u32 }` is the only
payload-carrying variant and it uses **`u32`**, so a `usize` pair would indeed break the cap, but a
**`u32` pair fits**, with the same shape and room to spare.

So the size cap does not decide this. **The convention does.**
`crates/loeres/src/access/matrix.rs:30-34` states that `DimensionMismatch`'s "payload does not
encode which axis failed; the caller distinguishes that from the access context". This codebase
deliberately keeps error payloads minimal and pushes context to the caller, so **the refusal names
the invariant and the index is a front-door message** — by precedent, not by arithmetic. If a
reviewer wants the coordinate in the error after all, it is available: `u32`, not `usize`.

### 4.4 S4 — one grammar, asserted rather than resembled

Phase III requires the format's relationship to the corpus "asserted by a gate rather than
resembled". One assertion, both directions, **keyed by contract** — amended by A1.2, because a
single global key set is unsatisfiable across contracts that deliberately require different
fields: for each live `schema_version`, the keys the specification defines for that contract are
exactly the keys its fixtures use. A key cannot enter the specification without a fixture of that
contract exercising it, nor a fixture carry a key the specification does not define for its
contract.

Today the corpus grammar is parsed only by `xtask`
(`xtask/src/checks/conformance.rs`, `conformance/constrained.rs`, `conformance/reference.rs`,
`target_profiles.rs`) and `toml` is an `xtask`-only dependency. This slice does not move that; it
makes the single grammar a stated thing so that the front door, when it comes, reads the corpus
format instead of a second parser that drifts from it.

### 4.5 What must be measured before design freeze

Named so the freeze is not taken on inference. ~~**Four of the five are measured and closed, on
2026-12-03; item 3 is the one that remains, and it is the one that matters.**~~ **All five are now
measured and closed; item 3 closed on 2026-12-04 — see `## 0.4 Amendment 4`.** Two of the four
closures changed this RFC rather than confirming it, which is the argument for taking them before
the freeze rather than during implementation.

1. ~~Whether any reported quantity depends on the dropped constant.~~ **Measured 2026-12-03,
   closed, and it changed §4.1.** No fixture compares an objective value:
   `xtask/src/checks/conformance.rs:468-470` requires `objective_abs` to be the literal
   `"not-applicable"` for this conformance slice, and the 13 fixtures carrying the key all hold
   that literal. So the translation is unobservable in the corpus and the 61 fixtures keep their
   meaning exactly.

   **But it is observable to a caller, and that is a forward constraint rather than a
   non-issue.** `crates/loeres-device/src/problem.rs:68` declares `objective_at` on a public
   trait — reporting-only, as `crates/loeres-device/src/solve/tests.rs:156`'s own test name says,
   but available. Nothing today carries a file into it, because there is no front door; the moment
   Phase III's remaining half does, a user comparing a reported objective against their own
   arithmetic sees the constant. Hence §4.1 states the convention in the specification now, while
   it costs a sentence, rather than after a stranger has been surprised by it. **The soundness of
   the sugar translation rests on `conformance.rs:468`**, so a future slice that enables objective
   comparison must revisit this clause rather than only that assertion.
2. ~~`size_of::<SolverError>()` if S3 adds a variant.~~ **Measured, closed, and it corrected
   §4.3.** The payload budget is set by `DimensionMismatch { lhs: u32, rhs: u32 }`: a `u32` pair
   fits the 16-byte cap, a `usize` pair does not. §4.3 now rests on the payload-minimalism
   convention rather than on a size claim that was false.
3. ~~`size-budget` and `panic-audit` at the device profiles after S2 — and the budget will
   probably say nothing, which is the finding.~~ **Measured 2026-12-04, closed, and the
   mechanism was right while the implication was wrong — see `## 0.4 Amendment 4`.** Measured
   thresholds:
   `xtask/src/checks/size_budget.rs` holds `DEVICE_TARGET = "thumbv7em-none-eabihf"`,
   `REFERENCE_BASELINE_BYTES = 10_736`, `REFERENCE_DELTA_FRACTION = 0.10` over `.text` and
   `.rodata`, measured on `device-size-reference` instantiated at `REFERENCE_N = 8`,
   `REFERENCE_M = 4`. That is roughly **1 073 bytes** of headroom.

   But the gate measures *the reference crate's instantiation*, and lines 30-33 of that file record
   why: the device entry points are generic over `const N` and `const M`, so a standalone build
   emits almost no instantiated code. **S2 is opt-in, so unless `device-size-reference` calls the
   validation path, S2 adds zero instantiated bytes and the budget passes without having measured
   anything.** A green `size-budget` would then be evidence about the reference build, not about
   S2 — the same unasserted-assertion shape as the items in the scope file §1.6. ~~**So the
   measurement to take is first whether the reference instantiates the new code at all**, and if
   it does not, either the reference exercises the validation path or this RFC states plainly
   that the device cost of S2 is unmeasured.~~ **Neither branch is needed — see
   `## 0.4 Amendment 4`.** The validation types are consumed only by `loeres-cluster`, which
   `zero_bleed.rs:24` already forbids `loeres-device` from depending on, so S2 cannot reach the
   device path at all. `panic-audit` and `zero-bleed` are not vacuous this way and
   stand as written.
4. ~~That `MatrixAccess` can present a flat row-major buffer without allocation.~~ **Measured,
   closed, and it strengthened §4.1.** `MatrixAccess` is an accessor — `dims()`,
   `dimension_kind()`, `get(row, col)` — so a flat slice implements it with an index computation
   and no allocation; and `ContiguousMatrixAccess` already names row-major contiguous backing as
   the Hessian mat-vec fast path.
5. ~~How many fixtures become symmetry-`NotApplicable`.~~ **Measured: all 61.** `quadratic_diag`
   appears in 61 of 61 and a general-matrix key in 0, so every fixture's `Q` is diagonal by
   construction and asymmetry is unrepresentable in all of them. ~~A different number after S1
   means the translation is not doing what §4.1 says.~~ **That sentence held for the S1 slice and
   no longer states the invariant: the owner authorized a correlated-`Q` fixture on 2026-12-04, so
   the figure becomes 61 `NotApplicable` of 62 with exactly one `Checked` — see
   `## 0.6 Amendment 6`. The invariant is now that every *diagonal-sourced* fixture is
   `NotApplicable` and every *general-form* one is `Checked`.**

## 5. What must not be swept in

- **`constraint_matrix`'s representation.** It is already flat row-major and S1 follows it. Making
  it nested, or reshaping `A`, is a separate question and would churn 61 fixtures for taste.
- **The 16-byte `SolverError` cap.** §4.3 lives within it rather than raising it.
- **The `0.25.0` scope file's §1.1 linear-objective step**, still open. S1 makes `c` expressible in
  a file, which touches that question's surface without answering it.
- **RFC 047 §5 item 2, the binary-identity question.** Untouched, and it gates Phase IV.
- **PSD itself.** S2 makes symmetry checkable. Positive semidefiniteness is `O(n³)` and remains an
  unverified precondition after this release; §8 says why that is still an improvement and not a
  dodge.

## 6. Non-goals

- **No front door.** No `[[bin]]`, no CLI, no sixth published crate.
- **No MPS/QPS reader.** §2.2: legitimate later, on a settled native format, and when it comes
  "the scope rejection is the deliverable and the parser is the easy half".
- **No equality constraints and no free variables.** Absent from the design.
- **No new dependency in any published crate.** `crates/loeres` has an empty `[dependencies]` and
  keeps it.
- **No channel.** Phase V, and the anti-goal stands.

## 7. Risks

- **Functional — Medium.** S1 changes the corpus format, and the corpus is this project's evidence
  asset. The sugar form is kept precisely so the 61 fixtures keep their meaning; §4.5 item 1 is the
  measurement that proves they do, and it is the one that could invalidate S1's shape.
- **Business — Low.** Nothing a caller compiled against is removed. S2 is opt-in; S1 adds keys.
- **Operational — Low.** No release machinery changes.
- **Security — Low, and improved.** S2 makes a silent-wrong-answer class detectable by a caller who
  asks. No new dependency enters a published crate.

## 8. What I could be wrong about

- **Property F and S2.** Property F says "nothing new reaches `loeres`, `loeres-backend-static` or
  `loeres-device`", and S2 adds code to `crates/loeres/src/validation.rs`. My reading is that
  property F protects the device path from *the front door's* requirements, and that extending an
  existing `no_std`, allocation-free validation mechanism the caller opts into is not that. I may
  be reading a property in my own favour, which is why §4.5 item 3 makes the budgets decide rather
  than the argument.
- **Leaving PSD unverified.** A stranger can still receive a confident wrong answer from an
  indefinite `Q`. I claim symmetry is the right first half because it catches the *mechanical*
  errors — transposition, row/column mix-up — at `O(n²)`, while an indefinite `Q` is usually a
  modelling choice rather than a typo. If that judgement is wrong, the gap is a stranger's
  silently wrong answer, and the fix is a later slice rather than a correction to this one.
- **Flat row-major for `Q`.** A hand-written `5 × 5` is 25 numbers in sequence, and nested arrays
  would read better. §4.5 item 4 found that the layout matches `ContiguousMatrixAccess`'s Hessian
  fast path, which is a stronger reason than the format-consistency one I first gave — but it is a
  reason about the *kernels*, and this format's reader is a **person**. A reviewer may still weigh
  human readability above both; TOML's multi-line arrays are the mitigation I am relying on, and
  nothing in S1 would break if a later slice added a nested spelling as further sugar.
- **Mutual exclusivity as a refusal.** A reader could instead accept both forms and require them
  to agree. That is more code for a case no honest file contains, and it makes a contradiction
  between them a numerical-tolerance question rather than a syntax error.
