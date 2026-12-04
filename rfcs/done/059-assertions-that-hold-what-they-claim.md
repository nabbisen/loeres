# RFC 059 - Assertions That Hold What They Claim

**Status.** Implemented (v0.26.0). Amendments 1 and 2 were made while Accepted, under RFC 000's in-place-amendment rule.

**Author tier.** `architect`.

**Governing scoping.** RFC 047 property **B** — *no claim without a gate* — and property **G**,
which turns property B on this project's own current-facing documents. Scoped by
`rfcs/handoffs/release-0.26.0/scope-and-decision-points.md` §1.5 and §1.6, authorized by the owner
on 2026-12-03. RFC 058 is `0.26.0`'s reason; this RFC is the rest of `0.26.0`.

**Target release: `0.26.0`.** Semver 2.0.0 clause 7 ends "It MAY include patch level changes.", so
these repairs ride the minor RFC 058 forces rather than needing one of their own. Nothing here
changes a published crate's behaviour; `cargo xtask watch-runs` is new functionality in
`xtask`, whose `Cargo.toml:10` is `publish = false`, so clause 7 makes it a MAY rather than a MUST.

## 0.1 Amendment 1 (2026-12-04)

Made while Accepted, under RFC 000's in-place-amendment rule, **before any implementation
handoff**.
**This amendment must be named in the Status line when the file moves to `rfcs/done/`.**

§4 titled its list "what must be measured **before** design freeze" and only item 1 was closed
when the owner froze this RFC on 2026-12-04. The remaining four were taken immediately, because
they only read the tree. **Three of them change the design, and one of those found a further
instance of this RFC's own class.** The bodies of §3.1-§3.5 and §4 are updated in place.

### A1.1 Item 2 — the shared pin already exists, and S2 should derive from it

S2 required "one definition shared with whatever CI reads", and warned that a second literal would
be this defect in a new place. Measured: **that definition exists and `xtask` already reads it.**

`.github/actions/install-pinned-tool/action.yml` is the canonical pin (RFC 046 S2), holding whole
download URLs with byte counts and SHA-256 hashes — deliberately whole URLs, because, as its own
comment at line 15 records, tag and asset-name forms differ between tools. `cargo-deny 0.20.2`'s
URL and hash are at `action.yml:44-45`. And `release_gate.rs:802-841` **already asserts against
those URL strings**, so reading that file from `xtask` is established practice rather than a new
coupling.

Measured further, and it enlarges S2 slightly: `release_gate.rs:886-901` already asserts that
`docs/src/development.md` and `supply_chain.rs` **still name `0.20.2`**, pinning the literals to
one another. Those assertions are honest — `release_gate.rs:887`'s message says "must still name
0.20.2", which is exactly its predicate — but they are a *parallel set of literals*, and
`release_gate.rs:789-790` records in a comment that the string is hard-coded twice more in
`supply_chain.rs`'s own test fixtures.

**S2 is therefore:** derive the expected version from the pinned URL in `action.yml`, compare the
probe against it, and **rebase the existing literal assertions onto the derived value** rather than
adding a fourth place that says `0.20.2`. The cost is parsing a version out of a URL, which is
mildly brittle; the alternative is a new constant, which is the defect.

### A1.2 Item 3 — reuse is cheap, but S3 has a prerequisite that is itself this defect

Two findings.

**Reuse is a visibility change, not a new module.** `doc_currency.rs:1442`'s `is_published` is
private. `doc_currency` and `release_gate` are sibling `pub mod`s under `xtask/src/checks.rs`
(`:10` and `:22`), so widening it to `pub(crate)` suffices — §4 item 3 worried about "a shared
module neither owns", and none is needed. It does couple `release_gate` to `doc_currency`; the
concern, *what `CHANGELOG.md` says about publication*, genuinely belongs to `doc_currency`, so
calling into it is smaller than duplicating a parser that already fails closed.

**But the prerequisite is the finding.** For the page generator to read `CHANGELOG.md`, that file
must be present in the extraction — and **`CHANGELOG.md` is not in `REQUIRED_FILES`.** Measured:
the 12 entries do not include it.

This is a defect **independent of S3's form**, and it is this RFC's own class again:
`package.rs:597` renders, onto every release page, "Whether this version is on crates.io is stated
in `CHANGELOG.md`" — **the page directs its reader to a file the release gate does not require.**
An extraction missing it produces a page citing a file that is not there, and `release-gate`
passes.

**So S1 gains a second entry: `CHANGELOG.md`.** It is justified on its own, by the page text that
already cites it, and it happens also to be what S3's preferred form needs.

### A1.3 Item 5 — the expected run count is derivable, and S5 must derive it

S5 took the count as a parameter, and §8 admitted that put the assertion back in the caller's hands
— where §2.5's defect lived. Measured: **it is derivable.** Of the five workflow files, exactly
three carry `push: branches: [main]` — `ci.yml`, `msrv.yml`, `no-std.yml`. `release.yml` triggers
on `push: tags:`, and `release-page.yml` on `workflow_run`. So "three runs for a push to `main`"
is a fact about the workflow files, not a constant to be typed.

**S5 derives the expected set by reading the workflows' own `on.push.branches`**, which also makes
a fourth push-triggered workflow count automatically — the thing a hardcoded `3` could not do, and
§2.3's defect in miniature.

**The honest cost:** `xtask` has no YAML parser; `toml` is its only format dependency.
`release_gate.rs` already does line-based assertions against these same workflow files, so
line-based extraction is consistent with existing practice and brittle in the same way. A
YAML dependency is permissible — `xtask/Cargo.toml:10` is `publish = false`, and §6's non-goal
forbids a new dependency only in a **published** crate — so the implementer may choose, and should
record which and why. Either beats a literal.

### A1.4 Item 4 — a presence assertion is worth having, with a message that claims only presence

§4 item 4 asked whether `doc-currency` asserting S4's sentence *exists* is worth having, or whether
it would be the very defect this RFC objects to. **Resolved: it is worth having, and the
distinction is the message.** Precedent measured: `release_gate.rs:886-891` already asserts that
`development.md` contains two specific sentences, and its failure messages say "must still name
0.20.2" — a claim of presence, matching a predicate of presence. That is not this RFC's defect;
this RFC's defect is a message that implies *compliance* from a predicate of presence.

So S4 gets an assertion that the sentence is present, **whose message says only that the sentence
is present** and does not imply anyone published from a tag. §3.4's hedge is replaced accordingly.

### A1.5 What did not change

S1's core repair, S2's refusal to claim local hash verification, S3's fallback, and all of §5 and
§6 stand as frozen. No measurement touched the premise that the three gate repairs are one class,
which §8 still records as the thing a reviewer might weigh differently.

## 0.2 Amendment 2 (2026-12-04)

Made while Accepted, under RFC 000's in-place-amendment rule, **after the first implementation and
before it is accepted**. Evidence: architect review 141, which measured the implementation at
`d9bc715`.
**Amendments 1 and 2 must both be named in the Status line when this file moves to `rfcs/done/`.**

**This amendment corrects an architect error, not an implementation one.** The implementer built
exactly what Amendment 1's §3.1 specified, then measured that the specification does not do what it
claims and reported it. The claim was mine.

### A2.1 The per-entry test does not hold `REQUIRED_FILES`' membership, and cannot

Amendment 1 rewrote §3.1 to follow `EXAMPLE_REGISTRY`'s tests and asserted the result "still cannot
be satisfied by deletion". **Measured: deleting an entry from `REQUIRED_FILES` deletes an iteration
from the per-entry loop, and every test still passes.** The constant's membership is asserted by
nothing, exactly as before.

**Why the precedent does not transfer.** `xtask/src/checks/doc_currency.rs:2117-2133`'s
`registry_symmetry_findings` is **bidirectional against the real filesystem** — it reports a
registered name with no directory *and* a directory that is not registered — and production feeds
it `example_directories_at(root)` (`:2044-2048`). So deleting an `EXAMPLE_REGISTRY` entry makes a
real directory unregistered and **the gate fails**. Membership is held by the gate against reality;
the tests only prove the gate's two directions work. I read the tests and inferred the mechanism
instead of reading the production call, which is the same error class as RFC 058's §4.1.

`require_release_inputs` holds only the required→tracked direction, and **must not** hold the
reverse: most tracked files are not release inputs. No shaping of the per-entry test can therefore
carry membership.

**What the per-entry test does buy, and it stays.** It proves the predicate covers *every* entry it
holds, so an implementation that silently skipped some would fail. That is a real improvement on
the reflexive test it replaced. It is simply not what §2.1 describes, and §3.1 now says so.

**Honest consequence:** `.github/workflows/no-std.yml`'s omission — the defect that occasioned this
slice — **could recur silently** under the first implementation. §2.1's "11 of the 12 entries are
asserted by nothing" remains true of membership until A2.2 lands.

### A2.2 What closes it: the workflow subset has a reality to compare against

**Every file in `.github/workflows/` must appear in `REQUIRED_FILES`.** That is the precedent's
real mechanism — a constant checked against the filesystem — and it would have caught the original
omission automatically, with no list to remember. It is justified by the reasoning the
`release-page.yml` and `no-std.yml` comments already give: a workflow absent from an extraction is
a release defect, so every workflow is a release input. The assertion runs where the other release
inputs are checked, and names the unlisted file.

**The remaining entries have no filesystem class** — `Cargo.toml`, `Cargo.lock`, `LICENSE`,
`NOTICE`, `TERMS_OF_USE.md`, `CHANGELOG.md`, `docs/book.toml`, `rfcs/README.md`,
`conformance/README.md`. For these, **this RFC states plainly that their membership is held by
nothing**, rather than inventing a filesystem rule that would be false (not every `*.md` is a
release input). Naming an unheld claim is this RFC's own thesis applied to itself; a later slice may
take an independent list if the risk is judged worth the duplicated maintenance.

### A2.3 Monotonicity and authorization

**Monotonicity (roadmap §1.5).** None of the six rules is engaged: `xtask` assertions only, no
frozen core trait, no `alloc`, no orchestration moved into core, no dynamic dispatch. No published
crate carries `xtask`, whose `Cargo.toml:10` is `publish = false`.

**Authorization.** A2.2 is authorized for implementation under the owner's 2026-12-04 freeze of
this RFC: it repairs a slice already in scope rather than adding one, and the design here replaces
text that was defective rather than extending the RFC's reach. The corrections handoff carries it
together with review 141's F2 and F3.

## 1. Summary

Four repairs and one tool, each measured in §2. Three of the four are **the same defect**: an
assertion whose *message* claims more than its *predicate* holds. A reader of the failure text
believes something the code never checked. That is property B inverted — a gate that produces a
claim rather than verifying one — and it is more dangerous than no gate at all, because a green
result is read as evidence.

The fourth is a procedure gap that cost real deliberation during the `0.25.1` publication. The
tool replaces a documented command that cannot distinguish a missing CI run from a passing one.

## 2. The defects, measured

Every quantity below was measured on 2026-12-04 against the tree at `7db5a90`. Where a number
comes from the scope file rather than from the tree, this section says so.

### 2.1 `REQUIRED_FILES` is asserted by almost nothing, and omits a workflow

`xtask/src/checks/release_gate/package.rs:13-31` holds **12** entries:

```text
Cargo.toml  Cargo.lock  LICENSE  NOTICE  TERMS_OF_USE.md
.github/workflows/ci.yml  .github/workflows/msrv.yml
.github/workflows/release.yml  .github/workflows/release-page.yml
docs/book.toml  rfcs/README.md  conformance/README.md
```

`.github/workflows/` holds **five** files: `ci.yml`, `msrv.yml`, `no-std.yml`, `release-page.yml`,
`release.yml`. **`no-std.yml` is the one not required**, and it is not a minor one: it is the
workflow that builds for `thumbv7em-none-eabihf`, the device target whose guarantees property **F**
exists to protect. An extraction missing it passes `release-gate`.

**Why the omission survived.** The test that looks like it covers this,
`release_inputs_require_lock_license_workflows_and_source_families` at `package.rs:841-861`,
**builds its fixture from the constant under test** — `package.rs:843` is
`super::REQUIRED_FILES.iter().map(...)`. Deleting an entry from the constant deletes it from the
fixture too, so the assertion still passes. The test then removes `Cargo.lock` explicitly and
requires an error, which pins that one entry. **So 11 of the 12 entries are asserted by nothing**,
and the test's name promises "workflows" while its predicate pins a lockfile.

A test that derives its input from its subject is not a weak test; it is a test of reflexivity.
This is the sharpest instance of the class in the repository, because the name is the most
reassuring.

### 2.2 `tool_gate` accepts any runnable `cargo deny`, and says otherwise

`xtask/src/checks/supply_chain.rs:161-170`. The whole predicate is
`version.ok_or_else(|| ...)` — **runnable or not runnable**. The failure message, on the
not-runnable path, reads:

> Install it with `cargo install cargo-deny --version 0.20.2 --locked` (CI installs the
> same version by verified hash, not by version number alone …)

Both halves of that are true of CI and neither is checked here. A machine with `cargo-deny 0.9`
passes the gate and reads a message about hash-verified version pinning. The machine was aligned to
`0.20.2` on 2026-12-03; **the assertion was not**, and aligning a machine is not a repair — the next
machine is unaligned again.

### 2.3 The release page's publication count is hardcoded — correct today, and fragile by construction

`xtask/src/checks/release_gate/package.rs:598` renders this onto **every** release page:

> This page records distribution, not publication. Whether this version is on crates.io is
> stated in `CHANGELOG.md`; **five releases of this project were distributed and never
> published.**

**Measured: the number is right today.** `CHANGELOG.md` carries exactly five release-status lines
ending `not published to crates.io` (at `:1040`, `:1132`, `:1282`, `:1345`, `:1558`; a sixth
match at `:542` is prose about the derivation, not a status line). So this is **not** a wrong
claim, and calling it one would overstate it.

The defect is structural. The count is a literal in the page generator, and it stays true only
while every future release is also published. RFC 021 §7 and `docs/src/development.md:238-241`
make publication **separately authorized and optional** — "It is run by the architect and the
project owner." The moment a release is distributed and not published, the true count is six and
the page that release just generated says five. **A hardcoded literal thereby makes an optional,
owner-authorized action compulsory on pain of self-falsification**, which inverts who decides.

### 2.4 The publication procedure does not say which revision to publish from

`docs/src/development.md:238` opens "### Publication is a separate, human step" and gives the
crate order and the `--dry-run` limitation. It does not say **what revision to publish**. Measured
by absence: the file contains no occurrence of `worktree`, `detached`, or `from the tag`.

This is not hypothetical. On 2026-12-03, publication of `0.25.1` had been deferred past the tag
while `main` moved on, and `Cargo.lock` is packaged in all five crates and had changed — so
publishing from `main` and publishing from the tag would have shipped different bytes under the
same version. The resolution was to publish from the tag in a detached worktree, and
`rfcs/handoffs/release-0.25.1/cut-plan.md` §9 records it. **A decision recorded only in a release's
own handoff is not procedure**; the next release re-derives it.

### 2.5 The documented CI watch command cannot tell a missing run from a passing one

`docs/src/development.md:611-613` prescribes:

```sh
gh run watch "$(gh run list --branch main --limit 1 --json databaseId --jq '.[0].databaseId')" --exit-status
```

`--limit 1` takes **the single most recent run**. A push to `main` produces **three** runs —
`ci`, `msrv`, `no-std`. So the command watches one of three and exits zero on it.

**The failure it cannot catch is already recorded four lines below it.**
`docs/src/development.md:615-618`: on 2026-11-30 a push produced `no-std` and `msrv` runs and
**no `ci` run at all**, with all triggers byte-equivalent — a miss on GitHub's side. Against that
push, the documented command would have watched whichever run was newest and **exited zero**. The
document records the incident and the mitigation (`workflow_dispatch:` on the workflows, so a
missing run can be requested) while still prescribing a command that cannot detect it.

It is also exposed to the registration race: run promptly after a push, `--limit 1` can return a
run from the *previous* push, which is the race that produced a false `FAIL` during a release.

Scope §1.5 records that six hand-written watch loops have been written across this repository's
release runs. **That number is not verifiable from the tree** and is not asserted here; what the
tree holds is this one prescribed command and one loop recorded in
`rfcs/handoffs/release-0.25.2/cut-plan.md:107`.

## 3. Design

### 3.1 S1 — `REQUIRED_FILES` is held by a test that cannot be satisfied by deleting an entry

Two parts, and the second is the one that matters.

1. **Add `.github/workflows/no-std.yml` and `CHANGELOG.md`** to `REQUIRED_FILES`, each with a
   comment naming why, in the form the `release-page.yml` entry already uses. `CHANGELOG.md` was
   added by A1.2: `package.rs:597` renders a page telling its reader that publication status "is
   stated in `CHANGELOG.md`", so the gate must require the file its own page cites.
2. **Replace the reflexive test, following a shape this repository already has.** §4 item 1
   measured the tree for other instances of the pattern and found instead a **precedent**:
   `xtask/src/checks/doc_currency.rs:2914-2951` tests `registry_symmetry_findings` with three
   tests — a baseline built from `EXAMPLE_REGISTRY`, then one that **drops an entry** (`.skip(1)`)
   and asserts a finding **naming the dropped entry**, then one that **adds** an unregistered name
   and asserts a finding naming it. Both directions of divergence are pinned.

   S1 is that shape generalized from `.skip(1)` to **every index in turn**: for each entry,
   remove exactly that one and require `require_release_inputs` to fail, with the message naming
   the removed path. ~~Such a test cannot be satisfied by shrinking the constant, which is
   precisely the property the current test lacks.~~ **False — corrected by `## 0.2 Amendment 2`.**
   It proves the predicate covers every entry it holds, which is worth having, but it does **not**
   hold the constant's membership: deleting an entry deletes an iteration. **The dev team should copy `registry_symmetry_*` rather
   than invent a shape**, and the fixture may be derived from the constant for the baseline — what
   must not be derived from it is the *expectation*.

~~An independent literal list was this RFC's first proposal, and the precedent is better: it
costs no duplicated maintenance and still cannot be satisfied by deletion, because the per-entry
removal is what carries the assertion.~~ **This paragraph was wrong and `## 0.2 Amendment 2`
replaces it.** The `EXAMPLE_REGISTRY` precedent holds its constant's membership through the
**gate**, bidirectionally against the filesystem — not through its tests — and
`require_release_inputs` has no such reverse direction. A2.1 defines what actually closes §2.1.

### 3.2 S2 — `tool_gate` checks the version it names, or stops naming it

The gate must either hold the claim or drop it. **Hold it:** compare the probed version against the
canonical pin and name it in both the success path's evidence line and the failure message. A1.1
measured where that pin lives — `.github/actions/install-pinned-tool/action.yml:44-45`, which
`release_gate.rs:802-841` already reads — so S2 **derives** the expected version from it and
rebases the existing literal assertions at `release_gate.rs:886-901` onto the derived value. A new
constant would be this same defect in a new place.

What this slice must **not** claim: `cargo-deny`'s *identity*. CI installs by verified hash
(`.github/actions/install-pinned-tool/action.yml`); a local `--version` string is self-reported and
a renamed binary can lie. So the message must say what it checked — the version string this tool
reports — and must not imply hash verification locally. **Matching CI's version is not matching
CI's verification**, and §2.2's defect is precisely the gap between those two sentences.

### 3.3 S3 — the page derives its publication count, or states no count

Preferred: **derive it** from `CHANGELOG.md`'s release-status lines, the same source
`doc-currency` clause 5 already parses, counting the lines whose final clause after the last
`"; "` is `not published to crates.io`. `doc_currency.rs`'s `is_published` already reads exactly
that position and fails closed on anything else, so the predicate exists and this slice reuses it
rather than writing a second parser.

Fallback, if derivation is judged too much page-generator machinery: **remove the count**. The
sentence "Whether this version is on crates.io is stated in `CHANGELOG.md`" carries the reader
where they need to go, and the count adds nothing a reader of that file cannot see. A page that
states no number cannot state a stale one.

**What must not happen is updating the literal to six at the next unpublished release.** That
treats the symptom and leaves the inversion in place.

### 3.4 S4 — the procedure states the revision

One sentence in `docs/src/development.md`'s "Publication is a separate, human step", before the
order list: **publish from the tag, in a detached worktree, never from `main`** — with the reason
in the same breath, because a reason is what makes a procedure survive paraphrase: `Cargo.lock` is
packaged in all five crates, so a `main` that has moved past the tag ships different bytes under
the version the tag names.

This is documentation, and under property **G** a readable claim wants an assertion. A gate cannot check that a human published from a tag — that
happens outside the repository — so **this slice asserts that the sentence is present, with a
message that claims only presence** (A1.4). The precedent is `release_gate.rs:886-891`, which
asserts `development.md` contains two specific sentences and says so in exactly those terms. A
presence predicate with a presence message is not this RFC's defect; a presence predicate with a
compliance message would be.

### 3.5 S5 — `cargo xtask watch-runs`

A tested tool with the properties §2.5's command lacks. It must:

1. **Derive the expected run set, and take only the commit.** A1.3 measured that exactly three
   workflow files carry `push: branches: [main]` — `ci.yml`, `msrv.yml`, `no-std.yml` — so the
   count is a fact about the workflows rather than a parameter. Deriving it means a fourth
   push-triggered workflow counts automatically; a hardcoded `3` would be §2.3's defect in
   miniature.
2. **Wait for registration** before concluding anything, so a run that has not yet appeared is
   distinguished from a run that does not exist. A bounded wait, then a failure that says which
   expected workflow never registered — not a timeout that reads like a pass.
3. **Exit non-zero unless every expected run completed *and* every conclusion is `success`.** The
   count and the conclusions are both asserted; neither alone is sufficient, which is the whole
   lesson of §2.5.
4. **Filter by full commit SHA.** `gh run list --commit` requires the full SHA, and a short one
   silently matches nothing — a zero-run result that a naive loop reads as "nothing failed".
5. **Print the evidence it checked**, so a reader can see the count and the per-run conclusions
   rather than a bare word.

It replaces the command at `docs/src/development.md:611-613`, which this slice **deletes rather
than leaves beside it** — a procedure offering two ways to check CI, one of them unsound, is worse
than either.

## 4. What must be measured before design freeze

Named so the freeze is not taken on inference, and written after `0.26.0`'s own lesson: **these
cover the claims this RFC asserts in passing, not only the questions it admits.**

**All five are now measured and closed** — item 1 before the freeze, items 2-5 immediately after
it under `## 0.1 Amendment 1`. **Three of the five changed the design**, which is the argument for
taking them before a handoff rather than during implementation.

1. ~~That no other test in `xtask` derives its fixture from the constant it asserts.~~
   **Measured 2026-12-04, closed, and it confirmed this RFC's size while improving S1.** All 33
   `super::<CONST>` references in `xtask/src/` were read. Four constants are referenced from
   tests besides `REQUIRED_FILES`, and **none carries the same defect**:

   - `EXAMPLE_REGISTRY` (`doc_currency.rs:2914-2951`) is the **precedent** §3.1 now follows: it
     pins divergence in both directions.
   - `DEVICE_SIZES` (`bench.rs:839`) iterates the **real corpus** and asserts each size is in the
     constant — reality against constant, the correct direction, and the strongest of the four.
   - `PUBLISHED_CRATES` and `RESERVED_INERT_FEATURES` (`published_metadata.rs:1179`) drive a test
     that reads the **real `Cargo.toml` and `README.md` from disk** — also reality against
     constant.
   - `CAPTURED_EXAMPLES` (`examples.rs:613`) is used as the expected **count** of findings, under
     a comment that says so deliberately: "the list is the authority, not a literal".

   **The honest nuance, stated so these are not mistaken for four more defects:** membership of
   `CAPTURED_EXAMPLES` and `PUBLISHED_CRATES` is not pinned by those tests either — removing a
   crate from `PUBLISHED_CRATES` would silently skip it. But **neither test's name claims to pin
   membership**, whereas `release_inputs_require_lock_license_workflows_and_source_families`
   promises workflows and pins a lockfile. The defect in §2.1 is a *message outrunning a
   predicate*, which is this RFC's class; an incomplete-but-honest test is a different and lesser
   question. Whether those two constants' completeness is asserted anywhere is left to §5.
2. ~~The single pinned `cargo-deny` version's current home.~~ **Measured 2026-12-04, closed, and
   it changed S2 — see A1.1.** The canonical pin is
   `.github/actions/install-pinned-tool/action.yml:44-45` and `release_gate.rs:802-841` already
   reads that file, so S2 derives from it rather than introducing a constant, and rebases the
   parallel literal assertions at `release_gate.rs:886-901`.
3. ~~That `doc_currency.rs`'s `is_published` predicate is reusable from the page generator.~~
   **Measured, closed, and it found a further defect — see A1.2.** Reuse needs only
   `pub(crate)`, since `doc_currency` and `release_gate` are sibling modules; no shared module is
   required. But the generator must read `CHANGELOG.md`, which **is not in `REQUIRED_FILES`**
   while `package.rs:597`'s page text directs the reader to it — this RFC's own class again, so
   S1 gains that entry independently of S3's form.
4. ~~Whether `doc-currency` asserting S4's sentence exists is worth having at all.~~ **Measured,
   closed — see A1.4.** Worth having, because the distinction is the *message*:
   `release_gate.rs:886-891` already asserts two sentences in `development.md` and its messages
   claim only that they are named. A presence predicate with a presence message is sound; this
   RFC's defect is a presence predicate with a compliance message.
5. ~~The expected run count's source of truth.~~ **Measured, closed, and it changed S5 — see
   A1.3.** Derivable: exactly three of the five workflow files carry `push: branches: [main]`
   (`ci.yml`, `msrv.yml`, `no-std.yml`), while `release.yml` is tag-triggered and
   `release-page.yml` is `workflow_run`. S5 now derives the set instead of taking a count. The
   open cost is that `xtask` has no YAML parser; A1.3 states both acceptable routes and asks the
   implementer to record the choice.

## 5. What must not be swept in

- **The phase-`State` assertion for `rfcs/destination-sequence.md`.** The same unasserted-assertion
  class, and deliberately **not** here: the authorized scope file puts it in §5 as a candidate,
  "rather than in scope here". It is a correct instinct to fix a class wherever it appears and a
  wrong one to widen an authorized scope while doing it.
- **The remaining `0.25.2` §8 items** that scope §1.6 does not take: the reproducibility question,
  branches and pull requests with a required check, the deictic self-reference class, `T4`-`T7`'s
  definitional home, `Carries RFCs` unverified, the silent `pre-push` hook, and the moving
  `channel = "stable"` pin.
- **`cargo-deny`'s local identity verification.** S2 checks a version string. Verifying a binary's
  hash locally is a different slice and §3.2 says so rather than implying it.
- **Whether `CAPTURED_EXAMPLES`'s and `PUBLISHED_CRATES`'s completeness is asserted anywhere.**
  §4 item 1 found their membership unpinned by the tests that reference them, and also found that
  neither test claims otherwise. That is a real question and **not this RFC's class**; answering it
  here would widen a scope on the strength of a measurement taken for another purpose.
- **Anything in RFC 058.** The two RFCs share a release and nothing else; 058's schema mechanic is
  open and does not touch anything here.

## 6. Non-goals

- **No change to any published crate's behaviour.** All five slices are `xtask`, workflows and
  documentation.
- **No new dependency in any published crate.** `crates/loeres` keeps its empty `[dependencies]`.
- **No publication automation.** RFC 021 §7 keeps publication a separately authorized human step,
  and S4 documents it rather than running it.
- **No new gate for `watch-runs`.** It is a release-procedure tool, not one of the 20 gates.

## 7. Risks

- **Functional — Low.** No library code changes. S1's per-entry test and S5's assertions make
  existing procedures stricter, so the realistic failure is a gate that now fails where it
  previously passed — which is the repair working.
- **Business — Low.** Nothing a caller compiled against changes.
- **Operational — Medium, and this is the one to watch.** S1 can fail an extraction that previously
  passed, S2 can fail a developer machine whose `cargo-deny` is a different version, and S5 changes
  the release procedure's shape. All three are intended; all three will first be met during a
  release, which is the worst time to meet them. §4 item 2 is partly about reducing that surprise.
- **Security — Low, and improved.** S2 narrows a gate that reports more assurance than it has.

## 8. What I could be wrong about

- **That the three gate repairs are one class and belong together.** I have grouped them because
  each is a message outrunning a predicate. A reviewer could reasonably say S2 is a supply-chain
  concern, S3 a release-page concern, and S1 a release-gate concern, and that bundling them makes
  one reviewable unit out of three unrelated files. My answer is that the class is the thing worth
  fixing, because it recurs — but that is an argument about method, and the owner may weigh
  reviewability higher.
- **S3's preference for deriving the count.** Deriving it adds parsing to a page generator to
  produce a number no reader has asked for. Removing the sentence may simply be better, and §3.3
  ranks derivation first mostly because the information is real. If §4 item 3 measures badly, the
  fallback should probably become the design.
- **S5's expected-count design.** Taking the count as a parameter puts the assertion in the
  caller's hands, which is where §2.5's defect lived. §4 item 5 exists because deriving it is
  better and may not be practical; if it is not, `watch-runs` improves on the status quo while
  keeping a weaker version of its flaw, and this RFC should say so plainly rather than claim the
  defect is closed.
- **S4 without a gate.** Property **G** says this project's readable claims get assertions, and I
  am proposing a sentence with none. I think a gate that checks only presence would be the defect
  this RFC is about, but a reviewer may hold that a weak gate still beats none.
