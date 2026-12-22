# RFC 074 - The Citation Rule, Asserted Rather Than Reviewed

**Status.** Implemented (v0.32.2). Design frozen 2026-12-22. Amendment 1 was made while Accepted,
under RFC 000's in-place-amendment rule.

**Design approval.** The project owner accepted this RFC on 2026-12-22 (*"RFC 074 is accepted."*),
answering §8 in favour of §7: **the rule is enforced, scoped as §4 states, with the registry rather
than rule shapes.** Acceptance is of §4 as drafted, so §8's three questions are answered together:

1. **Enforced**, not left as review.
2. **`rfcs/accepted/**` is in scope.** §6 understated what that costs, and the consequence is
   recorded here rather than discovered during implementation: `rfcs/accepted/070-…` carries two
   citations in the forbidden form, and both are **correct today**, so the gate objects to the form
   and not to a defect. Registering them would bless two citations inside a frozen document nobody
   re-measures, which is the opposite of this RFC's purpose. **They are re-anchored instead**, under
   RFC 000's in-place-amendment rule, as an amendment to RFC 070 — a citation-form change that
   alters no claim: both already name their anchor in the same sentence
   (`PUBLISHED_ARTIFACT_IDENTITY_MARKER`, and the workflow's `gh release edit` step). **Corrected by
   Amendment 1 below: RFC 070 carried Amendments 1 and 2, not 1 through 3, so the implemented
   amendment is numbered 3, not 4.**
3. **The `CHANGELOG.md` split holds** — the unreleased entry is in scope, released entries are
   records and are not.

**What acceptance authorizes.** §4's predicate, its scope and its registry, inside `doc-currency`,
with the gate count unchanged at 21. It authorizes the edits §6 names as costs: the four permitted
uses registered, the register's §0 preamble re-anchored, and an amendment to RFC 070 (numbered 3,
per the correction above). **It authorizes
no change to any record** — nothing under `rfcs/handoffs/`, `rfcs/done/`, `rfcs/archive/`, or any
released `CHANGELOG.md` entry.

**Why this RFC exists.** The project owner authorized drafting it on 2026-12-22, after an audit
of the current-facing documents found three live citations wrong and found that the rule they
broke was already written down. The audit itself came out of `D11`'s retirement on 2026-12-21,
where a citation pinned to a line number made a closure check read as **closed**. This RFC
proposes changing one recorded decision — that the rule is reviewed and not enforced — and
nothing else.

## 0.1 Amendment 1 — this RFC broke the rule it created (2026-12-22)

**Made while Accepted, under RFC 000's in-place-amendment rule, found by running S1's gate — built
exactly to §4's specification — against this document itself, before the implementation handoff's
other sites were fixed.**

**§4's own permitted-uses table reproduced the exact shape it forbids.** The table illustrated two
categories by quoting, in full, the citations they describe: *"the rule's own counter-example"*
named `docs/src/documentation-convention.md`'s own line-numbered citation into `development.md`,
and *"a citation quoted as the defect under description"* named `CHANGELOG.md`'s line-numbered
citation into `docs/src/development.md`, with the corrected line named beside it. Both table cells
were themselves citations of the forbidden `path:line` shape, and `rfcs/accepted/**.md` — this
document's own folder — is in scope under §4's own words. The predicate is syntactic; it cannot
tell an example from an assertion, any more than `check_changelog_version_links` can tell a
withdrawn candidate's tag from a released one without being told. **This RFC was drafted and
accepted without running the check it specifies against its own text, and failed it.**

**Nothing here changes a claim.** §4's categories, its scope, and the registry's four authorized
rows are unchanged; the two table cells are reworded so they name the document and the citation's
role without reproducing the `path:line` form:

| permitted use | live instance |
|---|---|
| the rule's own counter-example | `docs/src/documentation-convention.md` §4's own illustration of the form it forbids |
| a citation quoted as the defect under description, with the correct anchor in the same sentence | `CHANGELOG.md`'s `0.32.2` entry, which cites the line `D11`'s closure check pinned and names the corrected anchor beside it |

**Why registering these two instead was refused.** This RFC's own Design approval paragraph
refuses exactly this move for RFC 070's citations: *"Registering them would bless two citations
inside a frozen document nobody re-measures, which is the opposite of this RFC's purpose."* The
argument applies with more force here — RFC 070's citations at least pointed at something the RFC
was reasoning about; these two are illustrative rather than load-bearing, and registering them
would make the gate permanently permit the rot-prone form inside the very document that forbids
it.

## 0. The question

`docs/src/documentation-convention.md` §4 states that a citation names a section or a symbol, not
a line. §5's table records that the rule is **"Review only — not enforced"**. The question is
whether that remains the right disposition, given what has since been measured, and if not, what
exactly a gate would assert and over which documents.

**This RFC does not claim a gap.** The non-enforcement is a decision, stated in the document it
governs, and the one citation gate that exists omits line numbers on purpose. §1 records both,
because a proposal that reads as filling a hole would be arguing against a position nobody holds.

## 1. What is already decided, and where

1. **The rule itself**, `docs/src/documentation-convention.md` §4, in its own words:

   > A citation into a prose document names the section, not the line. A line number is correct
   > only until something is inserted above it, and this project has broken seven of them in two
   > days — five into `development.md` when one section moved, two into `doc_currency.rs` when a
   > constant shifted by forty-four lines.

   and, for code: the citation names the symbol, *"which `grep` finds and no insertion moves"*,
   with a line number acceptable *"only alongside the revision it was read at, and only where no
   symbol exists."*

2. **The disposition**, §5's table: `| A citation names a section or symbol, not a line | Review
   only — not enforced | — |`, under a closing paragraph stating that guidance rows are not gates.

3. **The existing citation gate's deliberate limit.** `DOCUMENTATION_CONVENTION_CITATIONS` in
   `xtask/src/checks/doc_currency.rs` asserts that the convention table's own `Site` citations
   resolve, and its doc comment says why it carries no line numbers: *"it would be the exact
   citation style §4 of the same document calls out as rot-prone."* That gate asserts a citation
   **resolves**, not that its wording is apt.

**So the rule is written, its enforcement was declined on the record, and the one mechanism
nearby already follows the rule it declines to enforce.**

## 2. What review has cost since that decision

Every figure re-measured on 2026-12-22 unless it is a quotation.

| discovery | what rotted | how it surfaced |
|---|---|---|
| the convention's own sentence | **seven** citations in two days — five into `development.md`, two into `doc_currency.rs` when a constant shifted forty-four lines | written into §4 as the reason for the rule |
| `doc_currency.rs`'s gate comment | `:137` | *"between RFC 060's merge and architect review 145 finding it"* |
| `rfcs/deferral-register.md`, 2026-12-21 | **`D11`** — `awk 'NR==166'` against a file this cycle edited ten lines above | the row was retired; the check had begun returning `0`, which reads as **closed** |
| the same audit | **`D1` 70 lines off** (the properties table's header row instead of §5 item 2 of an Accepted RFC), **`D10` 3**, **`D14` 10** | an audit of all 14 rows, prompted by `D11` |
| current-facing documents, 2026-12-22 | **`ROADMAP.md`** — an `APEX_DOC` — pointed about **1039** lines off, into an entry about a broken Markdown table; `docs/src/development.md` pointed at a **blank line** 82 above the real call, and at a drifted range for a constant it names in the same sentence | an audit of all five line citations in `docs/src`, `docs/specs` and `ROADMAP.md` |
| this RFC's own measurement | **four** more in `rfcs/deferral-register.md`'s §0 preamble, outside the rows that rule 8 governs | counting the population for §3 |

**Review caught every one of them, and caught each only after it had already rotted.** That is
what "review only" buys and what it does not. The pattern is not carelessness: a line number is
correct when written, and nothing about it changes when it stops being correct.

## 3. The population, measured

`git ls-files '*.md'` is **274** files carrying **1323** citations of the form
`<path>.{md,rs,toml,yml,lock}:<line>`.

| group | citations | kind |
|---|---:|---|
| `rfcs/handoffs/**` | **882** | records of past cycles |
| `rfcs/done/**` | **342** | implemented RFCs, records |
| `rfcs/README.md` | **72** | index notes, records of decisions |
| `CHANGELOG.md` | **16** | released entries are records; one is in the unreleased entry |
| `rfcs/deferral-register.md` | **8** | **live control document** |
| `rfcs/accepted/070-…` | **2** | **live frozen contract** — both correct today, re-measured |
| `docs/src/documentation-convention.md` | **1** | the rule's own counter-example |

**A repository-wide gate is not available.** 1224 of the 1323 sit in records, and rewriting a
record to satisfy a gate is the defect, not the fix. **The addressable population is 99**, and of
those only the live documents can be edited at all.

## 4. What the gate would assert

**Scope — the documents a reader meets as current:** `docs/src/**.md`, `docs/specs/**.md`,
`ROADMAP.md`, `README.md`, `rfcs/accepted/**.md`, `rfcs/deferral-register.md`,
`rfcs/destination-sequence.md`, and **only the unreleased entry** of `CHANGELOG.md`. Released
entries and everything under `rfcs/handoffs/`, `rfcs/done/` and `rfcs/archive/` are out of scope
because they are records.

**Predicate:** no citation of the form `<path>:<line>` appears in a document in scope, unless that
exact citation is registered.

**The exceptions are a registry, not escape hatches.** Four legitimate uses exist today and each
has a live instance, so a bare list of rule shapes would be four holes:

| permitted use | live instance |
|---|---|
| the rule's own counter-example | `docs/src/documentation-convention.md` §4's own illustration of the form it forbids |
| a line number printed by a check's own output, quoted so the row matches the finding | `deferral-register.md` `D13` |
| a superseded citation reproduced as the record of a correction | `deferral-register.md` `D6`, `D12` |
| a citation quoted as the defect under description, with the correct anchor in the same sentence | `CHANGELOG.md`'s `0.32.2` entry, which cites the line `D11`'s closure check pinned and names the corrected anchor beside it |

A registry of `(document, citation, reason)` makes each one a conscious decision and makes a new
one an edit somebody has to justify — the pattern this project already uses for
`DOCUMENTATION_CONVENTION_CITATIONS`, and the reason `bench-baseline` carries a registry rather
than a threshold.

**Where it lives.** Inside `doc-currency`, which already owns document-currency assertions and
already gained `check_changelog_version_links` this way. **The gate count stays 21**: no new
`GateKind`, no new workflow step, no new public surface.

## 5. What it cannot catch

- **A wrong anchor that is not a line number** — a section title that no longer exists, a symbol
  that was renamed. Only `DOCUMENTATION_CONVENTION_CITATIONS` resolves citations, and only for
  the convention table's own `Site` column.
- **A line number written as prose** — *"line 166 of `development.md`"* defeats the pattern.
- **Whether a correct-looking citation is apt.** §1 item 3's limit applies here too: resolving is
  not describing.
- **Anything in a record.** The 1224 citations in `rfcs/handoffs/` and `rfcs/done/` stay exactly
  as they are, including the ones that are already wrong.

## 6. Cost

- **One predicate and one registry** inside an existing gate. No new gate, no new dependency, no
  change to any public API, and nothing a user can observe.
- **The four permitted uses must be registered before the gate can pass**, which is a one-time
  edit to a document already being changed by this RFC's implementation.
- **The register's §0 preamble has four citations that would have to be re-anchored** — found by
  this RFC's own measurement, and the clearest evidence that rule 8 covered rows and left the
  document's own prose alone.
- **The recurring cost is a registry that grows.** If it grows fast, that is evidence the scope is
  wrong, and the honest response is to narrow the scope rather than keep granting exceptions.

## 7. Recommendation

**Enforce it, scoped as §4 says, with the registry rather than rule shapes.**

Under **P1**, a rule stated in the book and broken across the **six separate discoveries** §2
records is
carried surface either way: either the rule earns a mechanism or the sentence should stop claiming
a standard the project does not hold itself to. Under **P4**, review is the wrong mechanism for a
defect whose signature is that nothing changes at the moment it becomes wrong — review finds it
later, by accident, as it did six times above. Under **P5**, the highest-reach instance measured
was in `ROADMAP.md`, an `APEX_DOC` a user reads, pointing 1039 lines into an unrelated entry.

**What argues the other way, stated rather than dismissed:** the non-enforcement was a considered
decision; the addressable population is only 99 citations; and the four permitted uses mean the
gate's first act is to bless what exists. A reader could fairly call that ceremony. The answer
this RFC gives is that the registry is the point — not the blessing, but that the **next** one
cannot be added silently.

## 8. The question forwarded to the owner

1. **Enforce or leave as review?** §7 recommends enforcing. Leaving it as review is defensible and
   costs nothing today; the measured risk is that the next rotted anchor is found by a reader
   rather than by an audit, and that a rotted anchor inside a *check* reports success.
2. **If enforced, is §4's scope right?** Specifically: should `rfcs/accepted/**` be in scope, given
   that a frozen contract cannot be reworded freely, and that both of its citations are correct
   today?
3. **Does the `CHANGELOG.md` split hold?** The unreleased entry is editable and in scope; released
   entries are records and are not. That line moves at every release, which is a mechanism this
   project has got wrong before.
