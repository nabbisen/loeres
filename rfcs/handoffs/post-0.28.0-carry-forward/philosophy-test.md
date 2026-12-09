# The post-`0.28.0` carry-forward, tested against the project's philosophy

**Status.** Architect analysis, 2026-12-09. **Not a scope document and not a schedule.** It exists
because the architect presented a next-cycle ordering that had not been tested against anything,
and the owner required that test before scoping. Its output is a recommended order, a recommended
release shape, and the decisions that belong to the owner.

**`0.29.0` has not been scoped.** Nothing in this file authorizes work.

## 0. The correction that prompted this file

After `0.28.0` closed, the architect listed five carried-forward items as "what I'd put in front of
you for the next cycle", in this order: the §6 structural fix, F23, then review 155's N4, the
phase-state literals, and the external design's crate inventory.

**That order was produced by reading `rfcs/handoffs/release-0.28.0/cut-plan.md` top to bottom.** It
is the order the findings were *recorded in*, which is a fact about the plan's section numbering and
not a fact about the work. Tested against the philosophy below, the list is wrong in three distinct
ways: the item with the **least** user reach was first, the item with the **most** was last, two of
the five are **one** defect, and one of them **cannot be scoped before another is decided**. The
list also presented itself as scoping, which it was not.

This is the same failure the plan's own §6.1 records one level down: a value can only be measured
for a step somebody already listed, and an ordering can only be justified against a stated test.
Neither the step list nor the ordering had one.

## 1. The philosophy, as five testable limbs

Stated by the owner, and used here verbatim rather than paraphrased:

- **P1 — clean.** *"I prefer to remove something unused to `#[allow(dead_code)]`. Dead code can
  harm as technical debt in the future."* The principle is **remove, do not suppress**; its subject
  is anything carried without a live purpose, not only Rust items a lint would name.
- **P2 — safe and secure.**
- **P3 — robust.**
- **P4 — sophisticated design.** Read here as: the mechanism is the right one, not the one that
  happens to pass.
- **P5 — APIs and UI/UX such that users are not confused or misled.** The owner's words: *"for
  users not to be confused or misunderstand"*, and *"very important"*.

Two consequences used throughout:

1. **P5 ranks by reach.** A defect a user can meet by typing a command outranks one a maintainer
   meets while editing a governance file. Both matter; they are not equal.
2. **P1 and P5 collide on disclaimers.** Prose that says "this is not supported" does not remove
   unsupported surface. Under P1 the remedy for unused surface is removal, and a doc comment is the
   documentation analogue of `#[allow(dead_code)]` — it suppresses the warning to a reader who reads
   it, and leaves the thing in place for everyone else.

## 2. Item A — `loeres-cli`'s published library surface (cut plan §7.4)

**Measured, not recalled.** `crates/loeres-cli/src/lib.rs` declares `pub mod cli`, `pub mod read`,
`pub mod solve`. Its own module documentation states the module tree *"exists for that reason alone:
it is **not** a supported library API"*. The reason is real: `xtask` reads
`loeres_cli::read::PROBLEM_KEYS` in `spec_keys.rs` and `loeres_cli::read`/`loeres_cli::solve` in
`doc_currency.rs`, so the book's install snippet, usage text and `[config]` defaults are asserted
against the strings the door actually carries rather than against a resemblance of them — which is
RFC 047 §3.1 and RFC 064 I6 item 3, and is the right design.

Measured consumers outside the crate: `read` (5 sites) and `solve` (3 sites), all in `xtask`. `cli`
is reached only by `crates/loeres-cli/src/main.rs`, which must still go through the library because
a binary links its own crate's library as an external crate.

**Verdict by limb.**

| Limb | Verdict |
|---|---|
| **P5** | **Fails.** `cargo add loeres-cli` offers a stranger `read::read` and `solve::solve` as ordinary public API. The only thing marking them unsupported is a doc comment, which a user calling the function never has to read. |
| **P1** | **Fails, in the exact shape the rule names.** The surface has no user-facing purpose; it is published so an internal gate can read it. Prose disclaiming it is suppression, not removal. |
| **P3** | Holds, and is the reason the surface exists. The gate asserts against real values. Any remedy must keep that. |
| **P2** | Not engaged. Nothing here is a security boundary. |
| **P4** | **Fails.** The mechanism chosen was "publish it and say it is not API". |

**Reach:** highest of the five. It is the only item a user meets without reading our documents.
**Window:** pre-`1.0`. `crates/loeres-cli/src/lib.rs` and review 152 §9 both lean on that, and the
cut plan's §7.4 says *"the first slice that wants it narrower should say so before `1.0`"*.

**Options, with costs.**

- **A1 — feature-gate the library surface.** The modules become `pub` only under a non-default
  feature that `xtask` enables; `main.rs` declares the module files directly instead of going
  through the library. Default `cargo add loeres-cli` then exposes **nothing**.
  *Cost:* the three module files are compiled twice (once for the binary, once for the gated
  library), and `main.rs` grows an unusual module declaration that needs a comment explaining why.
  *Benefit:* P1, P4 and P5 all satisfied with the gate's strength untouched.
- **A2 — `#[doc(hidden)]` and keep it public.** *Cost:* the surface stays reachable; "hidden"
  misleads differently, since it reads as "internal" to a tool and as nothing at all to a user
  who already found the path. This is the mainstream answer in the ecosystem and the weakest
  against P1. *Benefit:* an hour's work, no layout change.
- **A3 — delete the library target and have the gate read the door's text or its `--help`.**
  *Cost:* **rejected.** It converts a real assertion into a resemblance check, which is precisely
  what RFC 047 §3.1 forbids and what the library exists to avoid. It trades P3 for P1.
- **A4 — accept and carry to `1.0`.** *Cost:* the surface becomes a compatibility obligation the
  moment `1.0` lands, and removing it then is a breaking change rather than a pre-`1.0` tidy.
  *Benefit:* nothing to do now.

**Recommendation: A1**, because it is the only option that satisfies P1, P4 and P5 without
weakening P3, and because its cost is paid once now rather than permanently at `1.0`.

## 3. Item B — one defect class, not three items: an assertion that reads stronger than it checks

The architect's list had **F23** second and **N4** third, and treated the apex currency question as
not an item at all. All three are the same defect: *a check whose name and position promise more
than its predicate tests.* Under P3 this is worse than having no check, because a vacuous pass
manufactures confidence that stops anyone looking.

- **B1 — F23.** `release_table_crates_io_paragraph` asks
  `paragraph.contains("`<newest published>`")` over a paragraph that deliberately names every recent
  release. **Measured during F20's proof:** with the lead sentence reverted to `0.27.0`, that clause
  **still passed**, because `0.28.0` appears a sentence later; only the `RFCs` clause fired. The
  project already fixed this exact hazard once, for `is_published`, where
  `not published to crates.io` contains `published to crates.io` and the remedy was to read the
  final `"; "` clause instead of a substring. **This is that bug, in a second place.**
- **B2 — review 155's N4.** A bin-name assertion that cannot fire where it is placed, disclosed by
  the dev team themselves. Same class, smaller.
- **B3 — the apex `Last reconciled repository release` field.** RFC 024's words are *"the release
  this documentation was last reconciled against"*, which reads as a claim that the document's
  **content** was checked. The practice is mechanical: every post-release commit moves the field in
  all seven `APEX_DOCS` together, and **no gate binds any document's content to the release.** The
  `0.28.0` post-release commit moved `docs/specs/loeres-external-design-v1.md` to
  *"Last reconciled: 0.28.0"* while its ED-001 still enumerates five crates.
  **Stated precisely, because the strong version would be an accusation and is not supported:** the
  field is not *false* under the mechanical convention it is actually maintained by. What is true is
  that RFC 024's phrasing invites the content reading, nothing enforces it, and the two have now
  visibly diverged in one document. Whether that is a defect in the field, in the phrasing, or in
  nothing is a decision for the owner, recorded in §6.

**Verdict by limb.** P3 fails on B1 and B2 — a detector that can pass vacuously is not robust. P4
fails on all three: substring containment is not the right mechanism for "names this version as the
newest". P1 engaged on B2 only (a check that cannot fire is unused machinery, and the rule says
remove rather than keep). **P5 not engaged: no user meets any of this.** P2 not engaged.

**Reach:** maintainers and the release process. Zero user reach — but B1 guards a paragraph users
read, and a vacuous guard is how a false paragraph would reach them.

**Cost of doing it:** small and self-contained, all inside `xtask`, which is `publish = false`.
**Cost of not doing it:** the `RFCs` clause currently makes the B1 pair sound in practice, because
that figure moves every release. The failure needs a release where the RFC range does **not** move —
which has happened twice (`0.27.1` → `0.27.2` both carry `001-046, 048-063`). So the latent case is
not hypothetical; it is two releases old.

## 4. Item C — the undefined phase-state literals (cut plan §7.5)

RFC 053 fixes `deferred`, `scheduled`, `shipped` and **defines none of them**.

**This item changed status during the `0.28.0` cut, and the architect's list did not reflect it.**
It was recorded as theoretical and "used twice". It now has a **demonstrated cost**: because no
literal is simply true of a part-landed phase, Phase III carried three compensating paragraphs; two
of them went stale the moment the state moved, one asserting *"the newest published version is
`0.27.0`"*, which publication falsified. That is F21 — and F21 **would have shipped**, because no
gate reads prose. So the undefined literal is not an untidiness; it is the upstream cause of the one
carry-forward defect in this release that had no mechanical backstop.

**Verdict by limb.** P4 fails: a state machine whose states have no definitions is not a designed
mechanism, and the compensating prose is the symptom. P1 fails: the compensating paragraphs are
carried text whose only job is to cover the gap, and they rot. P3 fails: the only thing that caught
F21 was the architect re-reading the file. **P5 engaged weakly** — `rfcs/destination-sequence.md`
is read by maintainers and by the owner, not by users. P2 not engaged.

**Reach:** the owner and the architect, directly. This is the file the owner reads to see where the
project is going, so a false sentence in it misleads the person steering.

**Cost of doing it:** defining three words in RFC 053 is cheap; the honest version also asks whether
a fourth state is needed for "part landed", which is a design question, not an edit.
**Cost of not doing it:** the next part-landed phase regenerates the same compensating prose and the
same staleness. Three uses so far, one demonstrated failure.

## 5. Item D — the external design's crate inventory (cut plan §7.6) is **downstream of Item A**

`docs/specs/loeres-external-design-v1.md` ED-001 reads *"Loeres uses five public crates"*, and its
acceptance checklist reads *"Defines all five required public crates"*.

**The architect's first reading of this was wrong and is corrected here before it goes further.** It
looked like a false statement about the product. It is not: under ED-001's own sense of *public
crate* — a supported library boundary, which is what its rationale about environment separation and
Cargo dependency direction is about — **five is correct**, because `loeres-cli`'s library target is
explicitly not a supported API. `docs/src/architecture.md` already carries the precise form settled
in review 156: *"five public library crates, plus a published command-line front door"*.

So this item is **an ambiguity in the term `public crate`, not an incorrect count** — which is
exactly what §7.6 said when it deferred this as *"a design question, not release mechanics"*.
**§7.6 was right, and the architect's re-ordering of it was the error.**

**And it cannot be scoped before Item A is decided.** The question *"is `loeres-cli` a public
crate?"* is the same question A1 answers by making its library surface unreachable by default. Take
A1 and ED-001 needs **no edit at all** — five becomes plainly true, with the sixth crate being a
binary and nothing else. Take A4 and ED-001 **does** need rewording, because there is then a sixth
crate offering real public API that the external design does not define. **Scheduling D before A
would fix the wording of a boundary before deciding what the boundary is.**

**Verdict by limb.** P5 engaged: a normative document using an ambiguous term is the "must not be
misunderstood" limb, for the readers that document has. But the defect is *inherited* from A, and
P4 says fix the mechanism, not the sentence describing it. **Not independently schedulable.**

## 6. Item E — the §6 pattern (plan-structure defect recorded in the plan's own §6.1)

Three consecutive cuts had an incomplete §6 while §1 held each time. The proposed remedy is to stop
writing §6 from the previous cut's §6 and derive it from the set of assertions whose state changes
on publication, since `newest_published_version`'s dependents are enumerable.

**Verdict by limb.** P3 fails: the process is the thing that failed three times. P4 engaged: an
enumerable derivation is the right mechanism where copying is the wrong one. **P1, P2, P5 not
engaged at all.**

**Reach: zero.** No user, and not even the owner, meets this. It is entirely the architect's own
working method, and the architect is the party it failed.

**This belongs last, not first.** The architect put it first, which — stated plainly — ranked the
architect's own process above a published API surface a user can reach by typing one command. Under
P5 that ordering is indefensible. The cost of deferring it is borne by the architect and is
visible every cut; the cost of deferring Item A is borne by users and compounds at `1.0`.

## 7. Result of the test

| | Item | Highest limb engaged | Reach | Verdict |
|---|---|---|---|---|
| **A** | `loeres-cli`'s published library surface | **P5**, P1, P4 | a user, by one command | **Schedule first** |
| **C** | Undefined phase-state literals | P4, P1, P3 | the owner, steering | **Schedule second** — now has a demonstrated cost (F21) |
| **B** | Vacuous assertions (F23 + N4 + apex question) | P3, P4 | maintainers; guards a user-read paragraph | **Schedule third, as one slice** |
| **D** | External design's inventory | P5, inherited | readers of a normative doc | **Do not schedule — resolves as a consequence of A** |
| **E** | The §6 pattern | P3, P4 | nobody | **Schedule last** |

**The architect's original order was A last-but-one, C fourth, B second and third as separate items,
D last, E first. Four of the five positions were wrong.**

## 8. Release shape, and what is the owner's to decide

**The version follows from Item A, not from the number of items.** `This tree` is `0.28.1`.

**What `pre-1.0` means, since this file used the shorthand without defining it.** The project is
below `1.0.0`. `docs/src/development.md:335-361` is the authority: Cargo resolves `^0.28.3` as
`>=0.28.3, <0.29.0`, so while the project is pre-`1.0` the **minor is the compatibility unit**. One
consequence follows — **a breaking change cannot ship as a patch** — and one does **not**: a minor
bump does not mean anything broke, and that document records that this misreading "has caused that
error once". Separately, `1.0` itself is **reserved to the owner** by REL-008 and AC-017 of
`docs/specs/loeres-requirements-v1.md` ("v1.0 publication is blocked until explicit project-owner
confirmation"). Nothing in this file touches that.

- **A1 removes public modules from a published crate.** Whether that is *breaking* — and so whether
  it earns a **minor (`0.29.0`)** or may ship as a **patch (`0.28.1`)** — is **decision 1a below,
  and it is the owner's.** This file previously stated the minor as though it were arithmetic. It is
  not.
- **B, C and E alone touch no published API** (`xtask` is `publish = false`; RFC 053 and the plan
  are documents), so without A they are a **patch: `0.28.1`**. Precedent: `0.25.2` was a patch and
  changed no library code at all.

**`minor` and `patch` here are semver classes, not severities, and the two must not be read as one
word.** The class is decided by one question — did published API move? — and by nothing else. It
says nothing about how much work an item is or how much it matters. **`development.md:349-361` is
the authority on this and says it better**: *"It does not follow that a minor bump means something
broke"*, and the misreading *"has caused that error once"*. This paragraph exists only because the
architect reproduced that error here, in a file written after reading that section.

On severity the order is close to the reverse of the version weight:

- **C** is the only carry-forward item with a **demonstrated** failure rather than a latent one.
  F21 would have shipped a false sentence in `rfcs/destination-sequence.md`, the file the owner
  steers by, and **no gate reads prose** — it was caught by the architect re-reading, which is not a
  mechanism.
- **B** guards a paragraph users read, and its latent case is **two releases old**: the masking
  `RFCs` clause only works while that figure moves, and `0.27.1` and `0.27.2` carry the same range.
- **E** has failed **three consecutive cuts**.

A patch release carrying all three would be one of the more consequential patches this project has
cut. Anyone reading `0.28.1` as "the small one" would have the severity exactly backwards.

**Decision points.**

1a. **Does removing `loeres-cli`'s disclaimed modules count as breaking?** This sets the version,
   and it is a policy ruling rather than arithmetic, so it is the owner's and not the architect's.

   - **Reading (a) — mechanical.** A public item removed is a breaking change, so it must be a
     **minor, `0.29.0`**. Supported by `development.md:343` (*"a breaking change cannot ship as a
     patch"*) and by `crates/loeres-cli/src` appearing in `PUBLISHED_SRC` in
     `xtask/src/checks/public_api.rs`, which is the project's own statement that the door's source
     is published surface.
     *Cost:* a minor bump that someone will read as "something broke", the error
     `development.md:349` says has already happened once. Mitigated by the CHANGELOG entry, which is
     what that section says to read instead.
   - **Reading (b) — the promise.** `crates/loeres-cli/src/lib.rs` declared the module tree *"not a
     supported library API"* from the day it shipped, review 152 §9 accepted it on that basis, and
     `0.28.0` is the only release in which it has existed. Removing an explicitly unpromised item
     breaks no promise, so it could ship as a **patch, `0.28.1`**.
     *Cost:* it rules that a doc comment can bound the compatibility unit. That is the
     prose-as-suppression pattern P1 rejects — so reading (b) would **pay for removing a disclaimer
     by relying on it**. It also sits awkwardly with `PUBLISHED_SRC`.

   **The architect recommends (a)**, on the reasoning above, and records that the previous version of
   this file asserted (a) silently without showing (b) — which is the thing being corrected.

1b. **Item A's option: A1, A2 or A4.** A1 is recommended; its cost is double compilation of three
   small modules and one unusual module declaration needing a comment. A2 is an hour and leaves the
   surface reachable. A4 defers the cost to `1.0`, where it becomes a breaking change. **This choice
   sets the version.**
2. **Item C's shape:** define the three existing literals, or define them *and* add a fourth for
   part-landed phases. The second is more honest about what Phase III actually was for two releases
   and is a change to a frozen RFC's state set.
3. **Item B3, the apex field:** leave the mechanical convention and reword RFC 024's description to
   match what it really asserts; or bind document content to the release with a gate, which is a
   much larger slice and would need its own RFC. The architect recommends the rewording, and records
   that it is the cheaper of two honest answers rather than the better one.
4. **Whether `0.29.0` carries A alone** or A with B, C and E. Carrying all four is defensible: they
   do not interact, and only A touches published surface.

No work starts until the owner authorizes. Scheduling is the architect's role; authorization is the
owner's.
