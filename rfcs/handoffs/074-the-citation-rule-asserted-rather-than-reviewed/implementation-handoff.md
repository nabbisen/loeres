# Implementation handoff — RFC 074, the citation rule asserted

**From:** architect. **Date:** 2026-12-22. **Authorized by:** the owner's acceptance of RFC 074 on
2026-12-22, `rfcs/accepted/074-the-citation-rule-asserted-rather-than-reviewed.md`.
**Not a release.** No tag, no publication, no version bump. Nothing a user can observe changes.

**Read the RFC's Design approval paragraph first.** It answers §8's three questions and states what
acceptance does and does not authorize — in particular that **no record changes**: nothing under
`rfcs/handoffs/`, `rfcs/done/`, `rfcs/archive/`, and no released `CHANGELOG.md` entry.

## 0. Order, and why

**S1 before S2.** The gate must exist and fail before the sites are fixed, so each fix is proved by
the gate rather than by inspection. **S3 and S4 are independent of each other** and both must land
before the gate can pass. **S5 is last** because it re-measures the whole population after the other
four.

## 1. S1 — the predicate and the registry, inside `doc-currency`

**No new `GateKind`, no new workflow step. The gate count stays 21.** Follow
`check_changelog_version_links`, which was added to `doc-currency` the same way.

**Scope, exactly as RFC 074 §4 states it:** `docs/src/**.md`, `docs/specs/**.md`, `ROADMAP.md`,
`README.md`, `rfcs/accepted/**.md`, `rfcs/deferral-register.md`, `rfcs/destination-sequence.md`,
and **only the unreleased entry** of `CHANGELOG.md` — the text above the first dated `## [x.y.z] —`
heading whose status line is not `unreleased`.

**Predicate:** a citation matching `<path>.{md,rs,toml,yml,lock}:<line>` (optionally `-<line>`) in a
document in scope is a finding unless the triple `(document, citation, reason)` is registered.

**Shape.** A pure function of `(document, text, registry)` returning findings, so every clause is
unit-testable without touching the filesystem — the same reason
`changelog_version_link_findings` is pure.

**The registry starts with exactly these four**, and the reason column is prose a reader can check,
not a code:

| document | citation | reason |
|---|---|---|
| `docs/src/documentation-convention.md` | `development.md:482` | §4's own counter-example — the form the rule forbids, quoted as what not to write |
| `rfcs/deferral-register.md` | `rfcs/handoffs/release-0.29.1/philosophy-test.md:134` | `D13` reproduces the line number `review-evidence` prints, so the row matches the finding a reader sees |
| `rfcs/deferral-register.md` | `rfcs/handoffs/release-0.29.1/scope-and-decision-points.md:306` | the second of the same pair |
| `rfcs/deferral-register.md` | `xtask/src/checks/doc_currency.rs:1110-1122` | `D6`'s superseded citation, kept as the record of a correction |

**`CHANGELOG.md`'s unreleased entry cites `docs/src/development.md:166`** in the `D11` bullet, with
the corrected `:176` in the same sentence. **Do not register it — re-anchor it in S4**, because the
sentence reads correctly without the number and a registry entry would outlive the entry's move to
released.

**`rfcs/deferral-register.md` `D12`'s `CHANGELOG.md:26`** is a superseded citation like `D6`'s.
**Measure it:** if the row still reproduces it as the record of a correction, register it with that
reason; if the row no longer needs it, delete it. Say which you found.

## 2. S2 — prove the gate before fixing anything

Run the new gate on the tree as it stands, **before** S3 and S4. It must report the sites §3 and §4
name and no others. **Record the exact count and the exact list** — that list is the proof that the
scope is neither wider nor narrower than RFC 074 §4.

## 3. S3 — `rfcs/accepted/070`, by Amendment 4

Two citations, **both correct today**. The gate objects to the form. Re-anchor; change no claim.

| current | re-anchor to |
|---|---|
| `.github/workflows/release-page.yml:101-104` | the workflow's **`Create or update the GitHub Release`** step (its `- name:` at the time of writing is exactly that) |
| `xtask/src/checks/published_identity.rs:41` | **`PUBLISHED_ARTIFACT_IDENTITY_MARKER`**, which the same sentence already names |

**This is an in-place amendment of an Accepted RFC, so RFC 000's rule governs it**
(`rfcs/done/000-rfc-lifecycle-policy.md`, *"Loeres in-place amendment of Accepted RFCs"*): a
numbered, dated `## 0.N Amendment` section recording the defect, the change and the reason, with the
body updated in place; and **the Status line must name the amendment**. RFC 070 already carries
Amendments 1-3, so this is **Amendment 4**. `check-rfcs` fails on an amendment heading its Status
line does not name — that failure is a correct one and is your check that the Status edit landed.

Monotonicity needs no argument: no shipped constraint moves, because no claim changes.

## 4. S4 — the live documents

### 4.1 `rfcs/deferral-register.md` §0 preamble — four citations, one of them worse than stale

Rule 8 governs rows. The preamble was never covered, and it carries four.

1. `rfcs/handoffs/release-0.28.0/cut-plan.md:534-539` → that range is **§7.1**, *"The predecessor's
   step list is the wrong template, and three steps prove it"* (heading at `:535`, under `## 7.
   Risks` at `:533`). Cite the section.
2. `xtask/src/checks/doc_currency.rs:2419-2425` → **delete the range.** The same sentence already
   names `paragraph_states_newest_published`, so the number adds nothing.
3. `rfcs/destination-sequence.md:105-111` → **this one is not merely drifted. The quotation is not
   in the file.** `grep -rn 'Recorded for a later scope' --include='*.md'` returns **three** hits:
   the register's own sentence, `rfcs/handoffs/post-0.30.1-scope/scope-and-decision-points.md:158`,
   and `rfcs/handoffs/post-0.30.0-scope/scope-and-decision-points.md:23` — **none in
   `rfcs/destination-sequence.md`**, whose `:105-111` today is Amendment 3's text about phase states
   under `## Phase IV — identity for what users receive`.
   **Do not guess the fix.** Establish what that file said when the sentence was written —
   `git log -S'Recorded for a later scope' -- rfcs/destination-sequence.md` — and then either cite
   the section that carries the deferral today, or re-state the bullet to cite the scope document
   that carries the quotation. **Report what the history shows**, because if the phrase was never in
   that file the register has been misattributing a quotation, which is a finding about the bullet
   and not only about its anchor.
4. `README.md:114` → that line is `README.md`'s **`Roadmap and status:`** bullet, whose link target
   is `ROADMAP.md`. Cite the bullet, not the line. (Reproduced here without its Markdown link
   syntax on purpose: a relative link copied into this directory does not resolve, and `link-audit`
   correctly refused the first draft of this handoff for exactly that.)

### 4.2 `CHANGELOG.md`, the unreleased `0.32.2` entry

The `D11` bullet cites `docs/src/development.md:166` and names `:176` beside it. Re-anchor: the
sentence already says the check pinned a line that the cycle's own edit moved, which is the whole
point — name the file and the `awk 'NR==166'` check **as the check's text**, not as a citation into
the document. **Change nothing else in that entry**, and no released entry.

### 4.3 D12

Per S1: measure, then register with its reason or delete. Do not leave it unexplained.

## 5. S5 — prove it closed

1. **The gate passes**: `cargo xtask doc-currency` real exit **0**, and the new predicate reports
   **0** findings.
2. **The gate still fires**: for each of the four permitted uses, remove its registry entry, confirm
   by `diff` that the mutation applied, show the gate fails naming that citation, and restore.
   **Four mutations, four failures.** A registry whose removal changes nothing is not a registry.
3. **Scope is neither wider nor narrower**: insert a `path.rs:1` citation into one in-scope document
   and one out-of-scope record (`rfcs/done/` or a released `CHANGELOG.md` entry), confirm both
   mutations applied, and show the gate fails on the first and **not** on the second. Restore both.
4. **Unit tests** for each clause of the predicate, including the unreleased/released `CHANGELOG.md`
   boundary, which is the clause with no natural fixture.
5. **The population re-measured** with the same command RFC 074 §3 used:
   `git ls-files '*.md'` scanned for the pattern. Report the new total and the per-group table, and
   state plainly that the **1224** citations in records are unchanged.
6. **Full battery**: `cargo xtask check` real exit status, summary-line count, near-miss count,
   `DEFERRAL` count; `cargo test --workspace --all-features`; `fmt`; `clippy -D warnings`; `D12`;
   property F; `git tag | wc -l` and `git tag --points-at HEAD`.

## 6. What must not change

- **No record.** Nothing under `rfcs/handoffs/`, `rfcs/done/`, `rfcs/archive/`; no released
  `CHANGELOG.md` entry. The gate must not even look at them.
- **No claim in RFC 070.** S3 changes two citations' form and nothing else.
- **No new gate, no new workflow step, no public API change.** The count stays **21**.
- **No tag and no publication.**

## 7. Before you request review

State, with its real exit status captured directly rather than printed from a pipe: every item in
§5, the exact finding list from S2, what `git log -S` showed for §4.1 item 3, and what you found for
`D12`. If any step's result disagrees with this handoff, **say so and stop** — a handoff's steps are
claims too, and two of this cycle's were wrong.
