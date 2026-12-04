# RFC 059 — implementation handoff

**Author tier.** `architect`. **Date:** 2026-12-04.
**Governing text.** `rfcs/accepted/059-assertions-that-hold-what-they-claim.md`, Accepted
(design frozen 2026-12-04), **including `## 0.1 Amendment 1`**, which changed S1, S2, S4 and S5
after measurement. Where this file and the RFC disagree, **the RFC is the contract** — report the
disagreement rather than choosing.
**Evidence.** `rfcs/handoffs/release-0.26.0/scope-and-decision-points.md` §1.5 and §1.6, authorized
by the owner on 2026-12-03. The RFC was frozen 2026-12-04.
**Base.** `d50ea66` — RFC 059 accepted with Amendment 1. `main`, clean, CI 3/3.
**Target release.** `0.26.0`, alongside RFC 058. **Nothing here touches anything RFC 058 touches**:
058 is the conformance corpus format and `crates/loeres`; this is `xtask`, workflows and
documentation. The two can be implemented in either order by different people.

**Order: S1 → S3, then S2, S4, S5 in any order.** Only one dependency exists: **S3 reads
`CHANGELOG.md`, and S1 is what makes that file a required release input.** Doing S3 first would
build a derivation on a file the gate does not require, which is the defect this RFC is about.

## 0. What is already measured, so you do not re-measure it

Amendment 1 measured these. **Take them as given**; if one proves false in practice, that is a
finding to report, not a licence to redesign.

1. **`REQUIRED_FILES` holds 12 entries** (`xtask/src/checks/release_gate/package.rs:13-31`) and
   omits both `.github/workflows/no-std.yml` — which exists — and `CHANGELOG.md`.
2. **The test that appears to cover it is reflexive.**
   `release_inputs_require_lock_license_workflows_and_source_families`
   (`package.rs:841-861`) builds its fixture from `super::REQUIRED_FILES` at `package.rs:843`.
   Only `Cargo.lock`, removed explicitly, is pinned. **11 of 12 entries are asserted by nothing.**
3. **A correct precedent already exists in this codebase.**
   `xtask/src/checks/doc_currency.rs:2914-2951` pins `EXAMPLE_REGISTRY`'s divergence in both
   directions: a baseline, one test that drops an entry with `.skip(1)` and asserts a finding
   **naming the dropped entry**, one that adds an unregistered name. **Copy this shape.**
4. **The harmful pattern does not recur.** All 33 `super::<CONST>` references in `xtask/src/` were
   read. `DEVICE_SIZES` (`bench.rs:839`), `PUBLISHED_CRATES` and `RESERVED_INERT_FEATURES`
   (`published_metadata.rs:1179`) compare a constant against files on disk — the correct
   direction. `CAPTURED_EXAMPLES` (`examples.rs:613`) is a deliberate expected count under a
   comment saying so. **Do not "fix" any of these.**
5. **The canonical `cargo-deny` pin is
   `.github/actions/install-pinned-tool/action.yml:44`** — the `case` arm's URL, the copy `curl`
   is actually given. `xtask/src/checks/release_gate.rs:800-806` already reads and asserts that
   exact string, so reading the file is established practice.
6. **`action.yml` holds the version in two places on purpose.** `release_gate.rs:793-799`'s comment
   states that the `case` arm's URL and the comment table's copy "are held for different reasons
   and neither one's assertion covers the other's." **Derive from the `case` arm**, and leave the
   table's separate predicate alone.
7. **`doc_currency.rs:1442`'s `is_published` is private**, and `doc_currency` and `release_gate`
   are sibling `pub mod`s under `xtask/src/checks.rs` (`:10` and `:22`). `pub(crate)` is
   sufficient; **no shared module is needed**.
8. **Exactly three workflows trigger on a push to `main`** — `ci.yml`, `msrv.yml`, `no-std.yml`,
   each `push: branches: [main]`. `release.yml` is `push: tags:`; `release-page.yml` is
   `workflow_run`. Measured 2026-12-04 from the five files in `.github/workflows/`.
9. **`CHANGELOG.md` carries exactly five release-status lines ending
   `not published to crates.io`** (`:1040`, `:1132`, `:1282`, `:1345`, `:1558`). A sixth match at
   `:542` is prose, not a status line. **So `package.rs:598`'s hardcoded "five" is correct today**
   — S3 is a structural repair, not a factual correction. Do not report it as a wrong number.

## 1. S1 — `REQUIRED_FILES` is held by a test that deletion cannot satisfy

**File:** `xtask/src/checks/release_gate/package.rs`.

### 1.1 Two entries, each with its reason in a comment

Add to `REQUIRED_FILES` (`:13-31`), in the comment form the `release-page.yml` entry already uses:

- **`.github/workflows/no-std.yml`** — it builds for `thumbv7em-none-eabihf`, the device target
  whose guarantees RFC 047 property **F** exists to protect. An extraction missing it currently
  passes `release-gate`.
- **`CHANGELOG.md`** — `package.rs:597` renders, onto every release page, that publication status
  "is stated in `CHANGELOG.md`". **The gate must require the file its own page cites.** This entry
  is justified on its own and is also S3's prerequisite.

### 1.2 Replace the reflexive test — this is the part that matters

The current test cannot fail when an entry is deleted, because deleting it also deletes it from
the fixture. Replace it with the §0 item 3 shape, generalized from `.skip(1)` to **every index**:

- a baseline that passes with the full set (deriving the fixture from the constant here is fine —
  what must not be derived from it is the *expectation*);
- **for each index `i` in `REQUIRED_FILES`**, build the fixture without entry `i` and require
  `require_release_inputs` to **fail with a message naming the omitted path**.

The second bullet is the assertion. A test shaped this way cannot be satisfied by shrinking the
constant, which is the single property the current one lacks. Keep the existing `Cargo.lock` case
if you like; the per-entry loop subsumes it.

**Name the test for what it pins.** The current name promises "workflows" and pins a lockfile; a
name that outruns its predicate is this RFC's own defect in a test name.

## 2. S2 — `tool_gate` checks the version it names

**Files:** `xtask/src/checks/supply_chain.rs`, `xtask/src/checks/release_gate.rs`.

### 2.1 Derive the expected version; do not add a constant

`tool_gate` (`supply_chain.rs:161-170`) is called at `supply_chain.rs:37` as
`tool_gate(cargo_deny_version())`, where `cargo_deny_version()` (`:90`) probes the binary. The
whole predicate today is "did the probe return anything".

Make it compare the probed version against the version **derived from §0 item 5's URL** in
`.github/actions/install-pinned-tool/action.yml`. **Do not introduce a `const CARGO_DENY_VERSION`**
— a fourth place naming `0.20.2` is this RFC's defect in a new location.

### 2.2 Say what you checked, and not what you did not

The current failure message (`:164-169`) describes CI installing "the same version by verified
hash, not by version number alone". That is true of CI and **is not what this gate does**.

The new messages must claim exactly their predicate: **this tool compared the version string the
local `cargo-deny` reports against the repository's pinned version.** It must **not** imply that
the local binary's identity was verified — a `--version` string is self-reported and a renamed
binary can lie. Pointing the reader at `action.yml` for how CI verifies identity is fine;
implying this gate did so is not.

### 2.3 Rebase the existing literal assertions

`release_gate.rs:886-901` already asserts that `docs/src/development.md` and `supply_chain.rs`
still name `0.20.2`. Those assertions are honest — their messages say "must still name 0.20.2" —
but they are a parallel set of literals. **Rebase them onto the derived value** so a future pin
bump is one edit plus whatever the derivation reads.

`supply_chain.rs:181-182`'s own test fixtures hard-code `"cargo-deny 0.20.2"` twice
(`release_gate.rs:789-790` records this). Update them consistently; a test fixture may hold a
literal, but it must be the version the derivation yields, or the test proves nothing about the
pin.

## 3. S3 — the page derives its publication count, or states none

**Files:** `xtask/src/checks/release_gate/package.rs`, `xtask/src/checks/doc_currency.rs`.
**Requires S1's `CHANGELOG.md` entry first.**

**Preferred.** Widen `doc_currency.rs:1442`'s `is_published` to `pub(crate)` (§0 item 7) and derive
the count at `package.rs:597-598` by counting `CHANGELOG.md`'s release-status lines whose final
clause after the last `"; "` is `not published to crates.io`. That predicate already exists and
already fails closed on anything else; **reuse it rather than writing a second parser.**

**Fallback,** if the reviewer judges the derivation too much machinery for a page generator:
**delete the count.** The preceding sentence — "Whether this version is on crates.io is stated in
`CHANGELOG.md`" — already carries the reader where they need to go. A page that states no number
cannot state a stale one.

**What must not happen:** updating the literal to `six`. That treats the symptom and leaves in
place the inversion the RFC objects to — a hardcoded count makes publication, which RFC 021 §7 and
`docs/src/development.md:238-241` make separately authorized and optional, compulsory on pain of
the page falsifying itself.

**If you take the fallback, say so in your report**, because §8 of the RFC records that the
fallback may simply be the better design and the owner may want to know it was chosen.

## 4. S4 — the procedure states the revision, and the gate claims only presence

**Files:** `docs/src/development.md`, plus one assertion.

### 4.1 The sentence

In "### Publication is a separate, human step" (`docs/src/development.md:238`), **before** the
`**Order.**` bullet, state: **publish from the tag, in a detached worktree, never from `main`** —
with the reason in the same breath, because a reason is what survives paraphrase: `Cargo.lock` is
packaged in all five crates, so a `main` that has moved past the tag ships different bytes under
the version the tag names.

This is not hypothetical. `rfcs/handoffs/release-0.25.1/cut-plan.md:245` (§9) records the
2026-12-03 publication, deferred past the tag while `main` moved on.

### 4.2 The assertion, and the exact limit of its claim

Assert that the sentence is **present**. The precedent is `release_gate.rs:886-891`, which asserts
two specific sentences in `development.md` and whose messages say only that they "must still name"
their subject.

**The message must claim presence and nothing more.** A gate cannot check that a human published
from a tag — that happens outside the repository. A presence predicate with a presence message is
sound; a presence predicate with a *compliance* message is precisely this RFC's defect.

## 5. S5 — `cargo xtask watch-runs`

**Files:** a new check module, `xtask/src/checks.rs`, `xtask/src/main.rs`,
`docs/src/development.md`.

### 5.1 What it must do

1. **Derive the expected run set** by reading the workflows' own `on.push.branches` (§0 item 8).
   **Do not take a count parameter and do not hardcode `3`** — a literal here is §2.3's defect in
   miniature, and the RFC's §8 recorded taking a count as putting the assertion back in the
   caller's hands, which is where the original defect lived.
2. **Wait for registration before concluding anything**, so a run that has not appeared yet is
   distinguished from one that does not exist. A bounded wait, then a failure **naming which
   expected workflow never registered**. A timeout must not read like a pass.
3. **Exit non-zero unless every expected run completed *and* every conclusion is `success`.** Both
   the count and the conclusions are asserted; neither alone is sufficient.
4. **Filter by full commit SHA.** `gh run list --commit` requires the full SHA; a short one
   silently matches nothing, and a zero-run result read as "nothing failed" is the failure mode.
5. **Print the evidence** — the count and the per-run conclusions — not a bare word.

**On reading YAML:** `xtask` has no YAML parser and `toml` is its only format dependency.
`release_gate.rs` already does line-based assertions against these same workflow files, so
line-based extraction is consistent and brittle in the same way. A YAML dependency is permissible,
because `xtask/Cargo.toml:10` is `publish = false` and the RFC's §6 forbids a new dependency only
in a **published** crate. **Choose, and record which and why in your report.**

### 5.2 Registering the subcommand — a trap, measured

`xtask/src/main.rs` holds the command names in **two** places that nothing compares:

- `const IMPLEMENTED: &[&str]` at `:14-38` — **24 entries**, read only by the usage printer at
  `:89`;
- the dispatch `match` at `:44-70` — **24 arms**.

They agree today. **Nothing asserts that they do**, and `xtask/src/main.rs` has **no test module
at all**. Add `watch-runs` to **both**. If you add it only to the dispatch table, the tool's own
usage output silently misstates its commands, which is RFC 047 property **G** and this RFC's
class.

**The symmetry assertion itself is not in this slice's frozen scope** — see §7. Add the entry to
both places and report the gap; do not add the assertion on your own initiative.

### 5.3 Delete what it replaces

Remove the prescribed command at `docs/src/development.md:611-613`:

```sh
gh run watch "$(gh run list --branch main --limit 1 --json databaseId --jq '.[0].databaseId')" --exit-status
```

`--limit 1` watches **one** of the three runs a push produces. The failure it cannot catch is
recorded four lines below it at `:615-618` — the 2026-11-30 push that produced `no-std` and `msrv`
and **no `ci` run at all**, against which that command would have exited zero.

**Delete it rather than leaving it beside the tool.** A procedure offering two ways to check CI,
one unsound, is worse than either alone. Keep the `:615-618` incident note and the
`workflow_dispatch:` mitigation — those are still true and still useful.

## 6. Mutation proofs — required, and reported individually

For each, make the mutation, run the named gate, confirm it **fails**, then revert. Report each
result separately; a single "all pass" line is not evidence.

1. **S1:** delete any one entry from `REQUIRED_FILES` → the new per-entry test fails, naming it.
   Do this for at least `no-std.yml` and `CHANGELOG.md` specifically.
2. **S1:** add an entry to `REQUIRED_FILES` that no extraction contains → `release-gate` fails.
3. **S2:** point the derivation at a version that differs from the installed `cargo-deny` → the
   `supply-chain` gate fails and the message names both versions.
4. **S2:** change `action.yml`'s `case`-arm URL version → the derivation follows it, and
   `release_gate.rs`'s existing URL assertion also fails. Both, not one.
5. **S3 (preferred form only):** add a sixth `not published to crates.io` status line to a
   `CHANGELOG.md` fixture → the derived count becomes six. If you took the fallback, state that
   this proof is not applicable and why.
6. **S4:** remove the new sentence from `development.md` → the presence assertion fails.
7. **S5:** against a commit with a deliberately incomplete expected set, confirm the tool fails
   and names the missing workflow — not a timeout that reads as success.
8. **S5:** pass a short SHA → the tool refuses rather than reporting zero runs as success.

## 7. What must not be swept in

- **The `IMPLEMENTED`/dispatch symmetry assertion** (§5.2). Real, measured, and the same class —
  but outside the frozen text. Report it; the architect will take it to the owner.
- **`CAPTURED_EXAMPLES`'s and `PUBLISHED_CRATES`'s completeness.** The RFC's §5 carries this: their
  membership is unpinned, but neither test's name claims to pin it, so it is a lesser and different
  question.
- **`rfcs/destination-sequence.md`'s phase-`State` assertion.** Same class, deliberately excluded
  by the authorized scope file.
- **`cargo-deny`'s local identity verification.** S2 checks a version string. Verifying a binary's
  hash locally is a different slice.
- **The other `0.25.2` §8 items** listed in the RFC's §5.
- **Anything in RFC 058.**

## 8. Verification

Run and report, each with its exit status rather than a narrated outcome:

```sh
CARGO_BUILD_JOBS=8 RUST_TEST_THREADS=8 cargo xtask check
```

Expect **exit 0** and **21 `PASS` lines** — 20 named gates plus the `check` aggregate. Assert the
count; do not eyeball it. Then push and confirm **3 of 3** CI runs succeed (`ci`, `msrv`,
`no-std`).

`cargo xtask release-gate` is **not** yours to run for this slice; it refuses a dirty tree and
belongs to the release.

## 9. What you cannot verify, and must not try to

- **That a human published from a tag.** S4's assertion checks a sentence exists. That is the
  whole claim.
- **That the local `cargo-deny` binary is the one CI verified by hash.** S2 compares a
  self-reported version string.
- **That `watch-runs` catches GitHub's own run-creation misses in production.** The 2026-11-30
  incident is history, not a fixture. Your proof is §6 item 7 against a constructed expected set.

## 10. Report back with

1. Each mutation proof from §6, individually, with the gate that failed and its message.
2. Which **S3 form** you took — derivation or fallback — and why.
3. Which **YAML approach** S5 took — line-based or a dependency — and why.
4. The `cargo xtask check` exit status and `PASS` count, and the CI result.
5. Any place where this file and the RFC disagreed, and what you did.
6. The `IMPLEMENTED`/dispatch gap from §5.2, confirmed left alone.
