# RFC 075 - What A Version Number Says, And What Holds This Project To It

**Status.** Implemented (v0.33.0). Design frozen 2026-12-22. Amendments 1, 2, 3 and 4 were made while Accepted,
under RFC 000's in-place-amendment rule.

**Design approval.** The project owner accepted this RFC on 2026-12-22 (*"RFC 075 ... Accepted."*),
and separately authorized that **`0.32.2` stands** rather than being withdrawn.

**What acceptance covers.** §4 as scoped, with §4.1 as the centerpiece and no override; §8's two
architect decisions — that §4.1 does not ship in the release it governs, and that §4.5 stays as the
labelled weak member; and §9's decision that the refusal is **absolute**, a repository state being
identified by its commit hash, which this project already does. §8 and §9 were decided by the
architect at the owner's direction to *"review it carefully with my fundamental philosophy and also
your deep knowledge about mathematics and engineering"*, rather than returned as questions.

**What acceptance does not cover.** §9.7's reversal is part of the record, not a pending action:
nothing is deleted, and `0.32.2`'s residual exposure stands as §9.8 describes it. §5's limits are
accepted as limits — in particular that **a gate cannot compare prose against prose**, so §4.4
checks an ordinal and nothing more.

## 0.4 Amendment 4 — §9.8 answered its own question with the farther of two mitigations (2026-12-23)

**Found by testing §9.8 against the owner's philosophy rather than re-reading it.** §9.8 asks what a
reader gets who lands on `0.32.2`'s page and finds `cargo add loeres@0.32.2` failing, and answers
with `docs/src/specifications.md`'s *"What is on crates.io"* paragraph — **a different document from
the one the reader is looking at**. Under the owner's Consequence 2 that reads as a disclaimer filed
where the confused person will not meet it, which is why the architect expected this residual to
outrank every option in the next cycle's scope decision.

**It does not, because the nearer mitigation already exists and §9.8 omits it.** The release-notes
renderer emits, on every page it renders:

> This page records distribution, not publication. Whether this version is on crates.io is stated in
> `CHANGELOG.md`.

**Measured, not assumed:** that sentence has been in `render_release_notes` since RFC 056 shipped on
2026-11-30, and `git show` confirms it present at **both** tag `0.32.1` and tag `0.32.2` — so
`0.32.2`'s own page carries it. The reader is told, where they are standing, that the page makes no
claim about availability, and where the claim lives. **§9.8 is not false** — the
`docs/src/specifications.md` paragraph exists and is accurate — **but it is incomplete in the one
section whose purpose is to state the residual honestly**, and the architect was preparing to
recommend building what RFC 056 had already built.

**What the residual actually is, restated.** A reader must follow one pointer from the page to
`CHANGELOG.md` to learn that this version is not on crates.io. That is an ordinary cost, not a
misleading surface, and it does not rank above maintainer-facing scope decisions.

### 9.8.1 Why an existing page cannot be regenerated — the stronger reason §9.8 did not give

§9.8 says the page *"cannot be corrected without breaking the record rule"*, the page being rendered
from a released `CHANGELOG.md` entry this project forbids editing. True, and the weaker of the two
reasons.

**The binding one is §4.1 itself.** Correcting a posted page through the sanctioned path means
re-running the gate for that tag, and `require_crates_changed_since_previous_tag` is called inside
`release_preflight` **before** the branch that distinguishes a CI run from an `--intended-tag` run —
so it governs the bare form CI executes, not only the host-oriented one. A re-run at `0.32.2` now
fails with `VERSION EVENT`, and the page workflow posts only on a successful gate run.

**So §4.1 forecloses repair of exactly the releases it exists to prevent.** §9.8's conclusion stands
and is strengthened: the only way not to have this problem is not to create such a release. Stated
here because a future reader planning a repair would otherwise plan one that cannot run.

**What this amendment does not change.** §9.7's refusal to delete `0.32.2` stands; the rule against
editing a released entry stands; §4.1 stands, and this amendment is an argument for it.

## 0.3 Amendment 3 — §4.3's predicate is satisfied by prose *about* triggers (2026-12-23)

**§4.3 shipped and does not read the trigger it exists to require.** Found while scoping the next
cycle, by measuring the predicate against the document it governs rather than re-reading its
description.

**Measured.** `is_cut_trigger_span` accepts a bold span containing the literal word `trigger`, minus
a negation, a clock word or a calendar date. Of the newest scope document's **137** bold spans,
**three** satisfy it: a section label, a sentence *claiming* the live trigger cannot be forgotten,
and **the trigger that document had explicitly retired**. The live trigger's own sentence satisfies
it **not at all**, because that sentence never uses the word.

**Proven against the gate, with the mutation asserted.** The three accepted spans were reworded to
drop the word, each substitution asserted to match exactly once, **leaving the live trigger
untouched**. `doc-currency` then returned real exit `1` and reported that the document *"does not
state a cut trigger as a condition"* — about a document whose trigger is stated, in bold, verbatim.
The file was restored from a copy and re-measured byte-identical.

**Why the predicate was the wrong shape, not merely too loose.** It tests a span's **topic**, so any
control document that discusses triggers passes, and a document stating exactly one correct trigger
and nothing else fails. That inverts what §4.3 is for. It is the same vacuity RFC 076 was written to
hunt — a check whose green result is produced by something other than the property asserted — and
§4.3's own prior claim to "discriminate" was established by deleting a span without establishing
which of the three carried the check.

### 4.3.1 The trigger must be marked, and there must be one of it

**Mechanism.** Exactly one bold span in the newest scope document must begin with the literal
`Cut trigger`, and that span must pass the negation, clock-word and calendar-date filters §4.3
already applies. Prose *about* triggers cannot satisfy it, because the marker is a declaration and
not a subject.

**Why exactly one, rather than at least one.** The document this was measured on carries **two**
statements that the shipped predicate reads as cut triggers, and one of them is retired. A control
document asserting two triggers is a worse failure than one asserting none, because a reader who
finds either stops looking. `at least one` cannot see that; `exactly one` refuses it.

**What this still cannot catch, stated rather than implied.** The marker proves a trigger is declared
and is shaped like a condition. It cannot know whether the condition is the right one, whether it
can ever fire, or whether anyone will notice when it does. §4.3's amendment narrows a vacuity; it
does not convert the trigger's *content* into a mechanized claim, and §5's limits continue to apply
to it.

**Self-application is load-bearing, and the ordering is one-directional.** A tree that gains the
check while no document carries the marker fails its own gate; the reverse is harmless, since the
shipped predicate ignores the marker. **The architect therefore applied the marker to the newest
scope document in the commit carrying this amendment**, so the implementing slice may land the
check alone. An earlier draft of this paragraph required both in one commit and was written before
that choice was made.

## 0.2 Amendment 2 — §5 omitted §4.1's own limit (2026-12-23)

**Defect.** §4.1 tests **paths**, not behaviour: it asks whether the `crates/` diff against the
previous tag is empty. **A change touching only a doc comment under `crates/` satisfies it while
changing nothing a user could observe**, and would unlock a release. §5 is the section whose job is
to record what these mechanisms cannot catch, and **it does not state this.**

**Found during the architect's review of the implementation.** The predicate as built is correct and
matches §4.1 as written — this is a defect in the RFC, not in the code.

**Change — §5 gains this limit.**

### 5.N §4.1 cannot tell a behavioural change from a textual one under `crates/`

The predicate is satisfied by **any** tracked change under `crates/`, including a comment, a
rustdoc line or whitespace. It therefore establishes that *something in the crate tree moved*, not
that *what a user receives differs*.

**This is deliberate and the stronger predicate is refused**, not deferred: deciding whether a source
change alters observable behaviour is not mechanizable, and an approximation — excluding comment-only
diffs, say — would be a judgement the gate is not entitled to make, and would fail the first time a
doc comment carried a contract this project treats as normative, which `docs/src/development.md`'s
own convention makes a live possibility rather than a hypothetical.

**What holds the gap:** the release candidate is read by a person, and §4.2's publication claim must
still agree with what was published. §4.1 narrows the failure from *a release that changed nothing*
to *a release whose crate tree changed only cosmetically* — a strict improvement, not a closure.

**Reason.** A limits section that omits a limit reads as coverage. This is the same mistake
Amendment 1 corrected, where §3.3 was enumerated and never mechanized: **in both cases a reader would
have concluded the mechanism was stronger than it is.** Amendment 1 should have prompted an audit of
§5 at the same time, and did not.

## 0.1 Amendment 1 — §3.3 was enumerated and never mechanized (2026-12-22)

**Defect.** §3 names three claims no gate holds. §4 gives mechanisms to §3.1 (as §4.4) and §3.2 (as
§4.2) and **gives §3.3 — the RFC index's table placement — none at all**, while §4's own heading
counts "five failures, four of them mechanizable". The miscount is not arithmetic: §4.1, §4.3 and
§4.5 are failures §3 never listed, so §4 silently substituted three new items for one of §3's and
nobody noticed that §3.3 fell out.

**Found by the defect occurring during this RFC's own acceptance.** Moving RFC 075's index row from
the proposed table to the accepted table put it in the **done** table instead. `check-rfcs` passed —
it compares a row's link and lifecycle, never which table the row sits in — and `cargo xtask check`
returned real exit `0`. It was caught by eye, which is the standard §3.3 exists to replace. **This
is the second RFC in two days whose own drafting contained the defect class it was written about.**

**Change — §4 gains a sixth item, and the heading's count is corrected to six items for five
failures.**

### 4.6 An index row's table

**Failure:** a row whose link reads `accepted/…` sat in the done table and both gates passed.
**Mechanism:** a row's **table must agree with its own link directory** — `proposed/` in the
proposed table, `accepted/` in the accepted table, `done/` in the done table, `archive/` in the
archived table. The link is already parsed by `check_readme_index`, and the headings are already
the document's structure, so no new input is read.
**Why it is not §4.4:** §4.4 compares an *ordinal claim* against an RFC's amendment headings. This
compares a row's *position* against its own link. Different inputs, different failure, and folding
them would have hidden one inside the other — which is how §3.3 was lost in the first place.

**Reason.** Enumerating a defect and not mechanizing it is worse than not listing it: the list reads
as coverage. §5's limits are deliberate and stated; this was an omission, and it had already bitten
twice — once in the `0.32.2` cut, which depended on the convention, and once here.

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

## 4. Scope — five failures, six mechanisms (§4.6 added by Amendment 1)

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

## 9. The identifier question, reviewed and decided

**Reviewed at the owner's direction against the philosophy and against what the machinery actually
does.** An earlier draft left this open and attributed two costs to the absolute option. **One of
those costs is false**, and removing it settles the question.

### 9.1 A repository state already has an exact identifier

**Git's commit hash, and this project already uses it as the primary key.** The evidence directory
is named `<full 40-character SHA>-v<version>` — the hash first, the version a suffix, and `D9`
already carries that suffix as a wart rather than a feature. A repository state is therefore
identified today by a **content-addressed** name with a cryptographic uniqueness guarantee.

A second sequential namespace would name the same objects with **strictly less information** at the
cost of new machinery. That is not a trade-off between two designs; it is dominated by what exists.

### 9.2 The verification machinery's purpose is tied to distribution

RFC 028's source anchor and RFC 066's artifact identity exist so that **a stranger can check what
they received**. A repository state nobody received has no recipient and nothing to check. The
machinery is not idle for want of a label; it is out of scope by its own charter.

### 9.3 The cost this RFC claimed for the absolute option is false — retracted

The earlier draft said *"the release-page and evidence machinery sits unused until a crate
changes."* **Measured: it does not.** A candidate run — `release-gate --intended-tag` on a clean
tree — produced `RELEASE_NOTES.md`, `EVIDENCE.md`, the tarball and the tracked-content manifest at
`01c09eb`, with **no tag and no release**, and reading that rendered page is how a dangling
cross-reference in `0.32.2`'s own entry was found **before** the tag was created. The machinery is
exercised by the candidate run. **The only real residual cost of the absolute option was this one,
and it does not hold.**

### 9.4 Robustness argues for one shape

The release workflow triggers on a **glob**, `[0-9]+.[0-9]+.[0-9]+`, and `parse_version_triple`
strips an optional `v` and requires exactly three dot-separated integers. A second namespace means
either a second glob that must never overlap the first, or every tag-reading site learning two
shapes — in both cases widening the input handling on the path that **publishes a release page to
the public**. P2 and P3 favour one shape.

### 9.5 The invariant, stated formally

Let `T` be this repository's tags and `P` the published versions. Today `P ⊊ T` — **18 of 66** — and
**a label does not discriminate `T \ P` from `P`**, which is the whole defect: a reader applies
package semantics to a repository object.

- **Absolute** enforces, for every future tag, **`T_new = P_new`**: an **equality**, checked at a
  single choke point, the cut.
- **A second namespace** instead maintains a **partition** of `T` that every future gate, document
  and reader must respect.

An equality enforced at one place is strictly more robust than a partition maintained at many. **That
is the P4 answer** — the right mechanism, not the one that happens to pass.

### 9.6 Decision

**Absolute.** Every new tag is a published version; a repository state is identified by its commit
hash, which it already is. §4.1's refusal has no override, and T2's collapse into T1 follows: if
`crates/` changed, the release is published, and if it did not, there is no tag to argue about.

**This is reversible by a later RFC** if a packager or consumer ever needs a labelled repository
state — which is `D1`'s own event, already carried with a trigger.

### 9.7 What this decision does **not** force — a reversal, after a wider look

**An earlier version of this section concluded that `0.32.2` must be withdrawn and re-cut.** The
owner's direction to take a wide view of the future rather than a hasty way found three errors in
that conclusion, and it is reversed: **`0.32.2` stands.**

**9.7.1 — `withdrawn candidate` does not fit, and using it would repeat this RFC's own defect.**
`0.10.2` was never tagged or published; `0.20.1`'s tag never reached the remote. The status means
**never reached anyone**. `0.32.2` reached people: a public release page and a remote tag.
Stretching the label to cover a genuinely-released version **overloads a status value** — the exact
identifier-overloading defect this RFC exists to remove. The remedy would have carried the disease.

**9.7.2 — the RFC 074 analogy was over-applied.** RFC 074's defect was its **own text** failing its
**own predicate**: a live, mechanical contradiction a gate finds forever. §4.1 refuses **candidates**.
`0.32.2` is not a candidate and never will be again. **A rule about future cuts is not breached by
the history that motivated it** — every rule has a before, and `0.32.2` is this one's reason, not its
first violation.

**9.7.3 — deletion would rewrite a record to protect a rule.** This project does not rewrite
records: not `rfcs/done/`, not released `CHANGELOG.md` entries, not handoffs. `0.32.2` happened, and
the mistake and its reasoning are evidence. **P1 asks for unused surface to be removed; a historical
record is not surface.** And deletion does not recall anything — anyone who already fetched the tag
would hold a version the repository denies, which is a worse confusion than the one being fixed.

### 9.8 The residual exposure, stated rather than hidden

**`0.32.2`'s page will keep inviting a command that fails.** A reader who lands on it and types
`cargo add loeres@0.32.2` gets nothing; `0.32.1` resolves.

Two remedies were considered and both are refused. **Deleting the page** is §9.7. **Adding a sentence
to the entry** would edit a released `CHANGELOG.md` entry, which this project forbids, and the page
is generated from that entry, so the page cannot be corrected without breaking the record rule.
What a reader does get is `docs/src/specifications.md`'s own *"What is on crates.io"* paragraph,
which states that the newest published version of every crate is `0.32.1` — accurate, current, and
gated.

**This residual is the strongest argument for §4.1 and is left visible for that reason.** The only
way not to have this problem is not to create such a release, which is what §4.1 enforces from here.
A past instance that cannot be cleanly repaired is exactly what a mechanism is for.
