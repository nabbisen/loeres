# RFC 075 - What A Version Number Says, And What Holds This Project To It

**Status.** Proposed.

## 0. The question

`0.32.2` carries a patch number and changed no crate source — `crates/` is unchanged from `0.32.1`,
every line of it. The architect proposed that number, defended it as a patch when the owner asked
what a patch version means, and wrote a paragraph into the entry disclosing that nothing changed.
**The owner asked the same question three times across this project's history before it was
answered correctly.**

**What a user meets, measured on 2026-12-22.** `0.32.2` has a GitHub release page a reader can
open, and **`cargo add loeres@0.32.2` fails** — the version does not exist on crates.io, while
`0.32.1` resolves. A reader who follows this project's own release page to the obvious next command
is told the version is not there. **That is the defect, in the terms that rank highest: a user meets
it by typing a command, and the repository told them to type it.** That the number describes no
change is the cause; this is the consequence.

**Two questions follow, and this RFC exists because the second one is the harder:**

1. What is a version event in this project?
2. **What mechanism refuses one that is not, so that the answer does not depend on the architect
   remembering it?**

## 1. What is already decided, and is not reopened here

- **`docs/src/development.md`'s *"What each position means"* is the current statement** of what each
  position means, it is correct, and this RFC does not contradict it. It is extended by §4.5.
- **The owner decided on 2026-12-22 that `0.32.2` is not published to crates.io**, on the
  measurement that `crates/` is unchanged. That decision stands and is not revisited.
- **`post-0.32.2-scope`'s scope document, Amendment 1, states T1:** the crate version moves only
  when `crates/` moves; repository-only corrections land on `main` and wait. This RFC gives T1 a
  mechanism rather than restating it.
- **Creating a tag is the architect's and the owner's**, never the implementer's.
- **A published version can be yanked, never replaced.**

## 2. What the specification says, quoted rather than remembered

Read from Semantic Versioning 2.0.0 itself on 2026-12-22, because the architect had answered this
from memory and been wrong:

- **§1:** software using this scheme *"MUST declare a public API"*. Every position is defined
  against that API.
- **§6:** *"Patch version Z (x.y.Z | **x > 0**) MUST be incremented if only backward compatible bug
  fixes are introduced. A bug fix is defined as an internal change that fixes incorrect behavior."*
- **§4:** *"Major version zero (0.y.z) is for initial development. Anything MAY change at any
  time."*

**This project is `0.32.x`, so `x = 0`, and §6's `MUST` does not apply to it. No rule was broken.**
Saying otherwise would be a second error on top of the first, and an earlier draft of the scope
amendment said exactly that before being corrected.

**The defect is what the number communicates, not a rule it breaks.** A bug fix is *an internal
change that fixes incorrect behavior*; `0.32.2` changed no behaviour, incorrect or otherwise.
**Nothing in the specification obliges a release to carry a version bump at all**, so numbering a
repository-only state was a choice, not a requirement.

## 3. What was measured

| measurement | value |
|---|---|
| tags in this repository | **66** |
| published versions of `loeres` | **48** |
| **tags no published crate carries** | **18** — `0.1.0`-`0.7.1` from initial development, then `0.21.0`-`0.22.0`, `0.27.1`, `0.27.2`, `0.30.2`, `0.32.2` |
| `crates/` files changed, `0.32.1` → `0.32.2` | **0** |
| `crates/` files changed, recent five releases | `0.31.0` **6**, `0.31.1` **8**, `0.32.0` **5**, `0.32.1` **2**, `0.32.2` **0** |

**The predicate §4.1 proposes was tested retrospectively against those five: it allows four and
refuses exactly `0.32.2`.** Extended backwards it also refuses `0.30.2`, the only other release with
zero `crates/` changes, and allows `0.27.1` and `0.27.2`, which changed 1 and 3 files. **It fires on
the defect and on nothing else in this project's history.**

## 4. Scope — five failures, four of them mechanizable

Each item names a failure this cycle actually produced, what it cost, and the mechanism. **All
checks live inside existing gates**, as RFC 074's did, so the gate count stays at 21 and no public
surface moves.

### 4.1 A version event — the centerpiece

**Failure:** a patch number was spent on a release that changed no crate.
**Mechanism:** `release-gate` refuses a candidate tag whose `crates/` diff against the previous tag
is empty. It already reads git, so no new capability is needed.
**No override.** Under T1 there are no repository-only releases, so an escape hatch would exist only
to permit the thing this RFC removes — the documentation analogue of `#[allow(dead_code)]`.

### 4.2 A publication claim

**Failure:** the architect reported `0.30.2` as published, having read the release table, which
lists releases and not publications. Its own status line says *not published to crates.io*. The
false precedent reversed a recommendation to the owner.
**Mechanism:** the changelog's publication clause is already the single source of truth that
`is_published` reads. A check asserts that a current-facing statement naming the newest **published**
version agrees with it.

### 4.3 A cut trigger

**Failure:** two consecutive scope documents said where work accumulates and not what ends the
accumulation. The second repeated the hole **after** the `0.32.2` cut plan had named it in the
first.
**Mechanism:** while an unreleased entry exists, the newest scope document must state a trigger as a
condition. Checkable; a clock is not an acceptable value, per the owner's standing instruction that
a *"'daily'-like datetime window is useless for this project"*.

### 4.4 An amendment ordinal

**Failure:** the architect wrote that RFC 070 carried three amendments and the next was its fourth.
It carries two. The figure came from the RFC index's note for the row above. It was corrected in the
RFC's body during implementation and **survived in the index until read by eye**.
**Mechanism:** an *"Amendment N"* claim about a numbered RFC is compared against that RFC's own
amendment headings and Status line. **Ordinals only** — see §5.

### 4.5 A definitional claim answered from memory — not mechanizable

**Failure:** the architect answered what a patch version means from memory, three times, and the
third answer was still wrong.
**No gate can require that a person read something.** What a gate can do is put the text where the
reasoning happens: `docs/src/development.md` gains §6's and §4's clauses **quoted verbatim,
including the `x > 0` scoping**, and a check asserts those quotations are present and exact. That
converts a memory question into a reading question for whoever reasons from that section next.
**This is the weakest of the five and is stated as such rather than dressed up.**

## 5. What this cannot catch

- **A crate change made to satisfy §4.1.** A one-line edit under `crates/` passes it. The predicate
  asks whether a crate changed, never whether the change was worth a release.
- **Whether a crate change is a fix, an addition, or a break.** That is the judgement §1's existing
  statement governs, and no mechanism here touches it.
- **`0.27.1` and `0.27.2`**, which changed crate source and were never published. §4.1 does not
  reach the publication side at all, and T2's collapse into T1 would have published both.
- **Prose.** §4.4 checks an ordinal, not a row's summary of an RFC's argument. **A gate cannot
  compare prose against prose**, and an RFC promising it would promise what it cannot deliver.
- **The architect's judgement.** Four of these convert a judgement into a mechanism; §4.5 does not,
  and nothing here prevents a sixth failure of a kind not yet seen.

## 6. Cost

One design cycle and one implementation slice, in a cycle whose direction is maintenance. §4.1
touches `release-gate`, which is release machinery — and this project's own convention is that
**release machinery must not change in the release that uses it**, so §4.1 cannot ship in the first
release it would govern. §4.2 through §4.5 are checks inside `doc-currency`. No public API, printed
output or exit status changes; `property F` stays empty.

**Cost of not doing it:** the five failures above were caught by the owner, by eye, or by a
simulation — none by a mechanism. Two of them reached `main`, one reached a tag that can never be
unspent, and one reached the owner as a false premise that reversed a recommendation.

## 7. Recommendation

**Adopt §4 as scoped, with §4.1 as the centerpiece and §4.5 stated as the weak member it is.** The
alternative — restating T1 as prose in a scope document and relying on it — is the mechanism that
already failed: the `0.32.2` cut plan named the missing trigger in writing, and the next scope
document omitted it anyway.

## 8. Decisions this RFC makes, because they are the architect's

**Two questions an earlier draft put to the owner are answered here instead.** Scheduling and the
scoping of a design are the architect's role; the owner's is to review and authorize.

**8.1 — §4.1 does not ship in the release it governs.** This project's convention is that release
machinery must not change in the release that uses it; it was broken once knowingly at `0.32.1` and
will not be broken again for a check whose whole purpose is to refuse a cut. **Schedule, as a
condition and not a clock:** §4.1 lands on `main` and first governs the **next** cut — which under
T1 is the first release after a change under `crates/`. §4.2 through §4.5 are not release machinery
and carry no such constraint.

**8.2 — §4.5 stays in this RFC.** It is the weakest item and is labelled as such, but dropping it
would leave the one failure that actually produced `0.32.2` — a definitional question answered from
memory — with no measure at all. Quoting the clauses where the reasoning happens is a small,
honest instrument; claiming it is a gate on judgement would not be.

## 9. The question that is the owner's

**Is §4.1's refusal absolute, or does a repository state deserve an identifier of its own?**

This is a direction question, not a mechanism one, which is why it is here and not in §8. The
machinery — the release workflow's tag filter, RFC 028's source anchor, RFC 066's artifact
identity, the evidence directories — is built on unprefixed semver tags, so *"tag a repository state
without moving the crate version"* has **no mechanism today**.

**Cost of absolute:** a repository state between crate changes has no verifiable anchor, and the
release-page and evidence machinery sits unused until a crate changes. Corrections still reach every
reader from `main`, measured: no workflow builds or deploys the book.

**Cost of a second identifier:** new machinery, and two namespaces for every gate that reads a tag —
18 of this project's 66 tags already carry no published crate, so the ambiguity being formalised is
not hypothetical.

**Recommended: absolute, for now.** It is the smaller mechanism, it is reversible by a later RFC,
and it makes `0.32.2` the last of its kind rather than the precedent for a second numbering scheme.
