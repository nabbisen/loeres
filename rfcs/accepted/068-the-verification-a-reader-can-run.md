# RFC 068 - The Verification A Reader Can Run

**Status.** Accepted (design frozen 2026-12-12)

**Design approval.** Project owner authorized this scope on 2026-12-12 ("Authorized with your
recommendations."), on `rfcs/handoffs/post-0.30.1-scope/scope-and-decision-points.md` §8 decisions
1, 2 and 3 — items A-E at version `0.30.2`, with candidates 4+5 deferred. Item **F** was added by
the owner's standing instruction in the same message, that every deferral be controlled against the
schedule. The architect froze this design on the measurements in §11, **three of which changed it**,
one by reversing a recommendation this RFC's own scope document made.

**Author tier.** `architect`.

**Governing scoping.** RFC 047 property **B** — *"every claim a user can read is asserted by a
gate"*. `0.30.0` published a sixth readable claim, the twelve digests; `0.30.1` added two commands
that assert it and **documented them in a form no reader can execute**, so the claim a user reads
*about* the claim is false. B is therefore not five of six with one gap but five of six with one
mis-stated gap, which under the owner's fifth principle is the worse condition. Scoped and measured
in `rfcs/handoffs/post-0.30.1-scope/scope-and-decision-points.md`, whose §6 items A-F this RFC
implements as S1-S6. `rfcs/destination-sequence.md`'s **Phase VI** names this RFC and **stays
`deferred`**: S1 and S2 make the identity half of its goal reachable by a reader, and the gates half
— `xtask` is `publish = false`, so running a gate still means cloning — is untouched. **The
*channel* phase is not entered**, by RFC 047 §5 item 2's own words; named without its numeral,
because `governing_scoping_findings` reads any numeral in this field as a governing claim (RFC 067
§0.3, controlled as **D4** in `rfcs/deferral-register.md`).

## 1. What is wrong

**Both verification commands this project documents fail from every commit in the repository.**
Measured exhaustively, not argued.

The shipped `0.30.1` entry tells a reader *"`cargo xtask published-identity --check` reproduces both
from this same tag"*, and `docs/src/verification.md:126-127` says `--check` *"re-derives and
compares the two digests from a checkout of that release's tag."* Neither is true:

1. **At a fresh checkout of tag `0.30.1`**, `--check` gives real exit **1** — *"`## [0.30.1]`'s
   entry carries no `**Published artifact identity.**` block to compare against"* — and
   `--against-registry` gives the same. The block is written in the **post-release** commit, so the
   tag cannot carry it: tag `0.30.1` holds **0** identity blocks for its own version, and so does
   tag `0.30.0`.
2. **On `main`** the block exists, but `--check` keys on the workspace version, which the same
   commit bumped to `0.30.2`, so it looks for a `0.30.2` block and finds none.
3. **In the pre-bump `main` tree** — the window `docs/src/development.md:289` instructs — **all
   twelve** digests mismatch. Every package embeds `.cargo_vcs_info.json` recording the workspace
   **HEAD sha1**, read out of both `.crate` files: `5eae73285b…` there against `680ec0dd…` at the
   tag.
4. **Of every commit in history, exactly one** carries the `0.30.1` block — `0f52763c`, workspace
   version `0.30.2`. No commit holds the block and the matching version together.

**It passed at publication only because the architect spliced a tree no commit equals** — the tag's
checkout with `main`'s `CHANGELOG.md` copied in. That is why the defect stayed invisible through
five architect reviews: the architect's own procedure succeeded, so nothing asked whether a
reader's would. Reviews 165-169 swept `docs/src/verification.md:154-167` claim by claim and stopped
eight lines short of `:107-152`, where the identity instruction lives.

**And no gate reaches any of it.** `against-registry` appears **0** times in
`xtask/src/checks/doc_currency.rs`; `published-identity` is in **none** of the 21 gates
`cargo xtask check` runs (`xtask/src/checks/release_gate.rs:189-226`) and in no workflow under
`.github/workflows/`. Both identity commands run because a cut plan says to — and that same plan's
§1 item 7 was wrong at this very cut, caught by `doc-currency` rather than by the plan.

**Why the obvious fix is impossible, and must be recorded as impossible.** Moving the block into
the tagged commit does not work: both digests cover `.cargo_vcs_info.json`, which is **inside** the
package, so writing the block changes that commit's hash, which changes the sha1 the packages
embed, which changes the digests the block states. **It is a fixed point**, and this RFC names it so
that no future cycle spends a release rediscovering it.

## 2. S1 — each digest's audience is named, and each is verified against a download

**The reader verifies the artifact they received, not a rebuild.** The published `.crate` carries
the published `.cargo_vcs_info.json`, so both recorded digests reproduce from a **download** with
no clone, no `xtask` and no tag. §11 M3 measured this rather than assuming it: a reader's own
`find`, `LC_ALL=C sort` and `sha256sum` over the 60 files of `loeres-cluster-0.30.1` reproduced the
recorded content digest `a9538f50…` exactly, first attempt.

**This reverses what the scope document recommended.** Its item A proposed narrowing the content
digest to a project-internal anchor, on the reasoning that a reader-facing manifest procedure would
be the *curl-and-hash incantation* RFC 046 §0 rejects. M3 falsified the premise: the procedure is a
four-line pipeline, the same order of effort as the one-`curl` index form the chapter already
documents as a convenience. **The content digest is therefore documented for readers, not
withdrawn from them.**

`docs/src/verification.md` gains, for each recorded digest, the audience and the command:

- **package SHA-256** — what a consumer's own `cargo` verifies. Two reader forms, both already
  half-present: the index `cksum` comparison at `:138-152`, kept, and `sha256sum` over the
  downloaded `.crate`.
- **content SHA-256** — the cross-environment identity two cargo versions agree on when their
  `.crate` bytes do not (RFC 066 §7.2-7.3). Reader form: extract, build the manifest of
  `{sha256}  {path}` lines sorted bytewise with the root prefix stripped, hash the manifest.

**Both reader forms are fenced and asserted**, following the sparse-index precedent RFC 067 A1.1
set: the command text becomes an `xtask` constant and `doc-currency` compares the chapter's fence
against it. A documented command this project does not assert is the defect this release exists to
remove, and S1 must not reintroduce it one paragraph away.

**`--check` is relocated, not corrected in place.** It is the architect's pre-publication
reproduction from the tag, and the window it needs — the tag's commit with the released entry
applied, which is not a commit — belongs in `docs/src/development.md` with the fixed point from §1
stated as the reason. It is removed from the chapter a reader checks artifacts from, because a
reader cannot run it at all.

**The two shipped entries are corrected in place and dated.** `docs/src/verification.md`'s own third
clause admits dated in-place correction of a released entry, and this release performs two: the
false sentence in the `0.30.0` and `0.30.1` identity blocks is replaced by what a reader can
actually do. **It is replaced and not deleted** — deleting it would remove a false instruction and
also the reader's only account of why the digits are believable, which is the failure RFC 067 S1
avoided when it narrowed the previous false claim in this same chapter.

## 3. S2 — the comparison keys on the published version, and fires without a person

**One line of the defect is closed by mechanism rather than by prose.**
`published-identity --against-registry` currently keys on the **workspace** version, which is why
it fails on `main`. It does not need to: what it compares is a **recorded** block against the
**registry**, and neither depends on the tree's version. Keyed instead on
`newest_published_version` (`xtask/src/checks/doc_currency.rs:2376`) — the same derivation
`check_release_table` and the crates.io paragraph already use — it runs from `main` at any time,
with no splice and no tag checkout. **After S2 it is a reader command**, and S1 documents it as one.

`--check` cannot be rescued the same way: it repackages, so it needs the tagged commit's sha1 as
well as the block, and that is §1's fixed point.

**What makes it fire.** A workflow, not a gate. A `check` gate is excluded twice over and the RFC
states both reasons rather than one: RFC 066 §7.1 measured that at an unpublished workspace version
five of six crates cannot be packaged at all (real exit `101`), and every gate in this project must
run offline, which a registry comparison cannot.

**The trigger is a schedule, and §12 decision 1 is why that is not the architect's call.** The claim
`--against-registry` asserts is *"registry cksum matches recorded package digest,
**yanked=false**"*, and **the yank half can become false with nobody touching the repository**. Only
a time-based run catches that. §11 M5 measured that this project has **five** workflows and **none**
uses a `schedule:` trigger, so this would be its first, and a standing scheduled job is machinery
the owner carries: it can fail when crates.io is unreachable and it reports when nobody asked. The
design is a dedicated workflow, daily, failing **only** on a digest mismatch or a yank and treating
an unreachable registry as a skip rather than a failure — but a first-of-its-kind trigger is a
decision, not a detail.

## 4. S3 — a corpus run must prove it ran the corpus

**R3, measured in architect review 169 §3.** Editing **both** `docs/src/verification.md:167` and the
guard message in `crates/loeres-device/tests/conformance_smoke.rs:97` to another working
`loeres-device` command leaves `doc-currency` **and** `conformance` at real exit **0** — measured
with `cargo test -p loeres-device --lib`, which runs 10 tests and **none** of the twenty fixtures.
Seven of the eight drift modes are held; this one needs a deliberate two-file edit, and it is held
by nothing because both gates compare *strings to each other*.

**The closure asserts behaviour instead.** §11 M2 measured what the two commands print:
`cargo test -p loeres-cluster --test conformance_smoke` emits
`Running tests/conformance_smoke.rs (…)`, while `cargo test -p loeres-device --lib` emits
`Running unittests src/lib.rs (…)`. So `conformance` runs each documented command and asserts its
output names the corpus's **own test target path**. A coordinated edit to any command that does not
run the corpus then fails, whatever the two documents agree on.

**It carries no count.** Review 168 rejected a count-based fix for the adjacent claim because it
would recreate N5 — a second hand-maintained figure to drift. This assertion names a path, which
moves only when the test file moves.

## 5. S4 — `ROADMAP.md` stops promising a future it does not hold

`README.md:114` sends every reader to `ROADMAP.md` as *"Roadmap and status"*. Its
`## Next (approved 2026-09-12)` section contains **only finished work** — it plans toward `0.21.0`
and then narrates *"That sequence is complete"* — and the newest release its narrative names is
`0.22.2`, against a `0.30.2` workspace.

**The section is renamed to what it is, and the forward question is answered by pointer.** A
hand-maintained forward plan in `ROADMAP.md` would duplicate `rfcs/destination-sequence.md`, which
is the file the owner steers by, and `rfcs/deferral-register.md`, which now holds what is
deliberately not being done. **RFC 048 deleted hand-maintained copies of release facts from seven
documents and RFC 053 found more still there**; a new copy of the future would be the same defect
in a new column. So the history becomes history, and `## Current status` points forward to the two
gate-controlled files instead.

**Asserted positively, not by prose inspection.** `doc-currency` asserts that `ROADMAP.md` links
`rfcs/destination-sequence.md` and `rfcs/deferral-register.md`. A gate that tried to detect a
heading promising a future it lacks would have to read intent, which is the shape property **G**
condemns.

## 6. S5 — a deferral note that outlived its item is deleted

`rfcs/handoffs/release-0.28.0/cut-plan.md:534-539` defers **F23** *"for a future slice"*. F23 was
closed in `0.29.0` by `paragraph_states_newest_published`
(`xtask/src/checks/doc_currency.rs:2419-2425`), which reads the lead as a **prefix** and carries a
dedicated negative test. The note outlived the item by three releases and then misled the
post-`0.30.1` scope for one search.

The paragraph is **deleted**, with the function and the test that closed it named in its place, so
the record stays a record. Under the owner's first principle a stale deferral is the documentation
analogue of dead code, and the remedy is removal rather than annotation.

## 7. S6 — every deferral is tied to the schedule, and one rule says it is not mechanized

`rfcs/deferral-register.md` exists and holds all **thirteen** deferrals, each with a trigger of one
of the owner's three kinds and the command that reports whether it is still open. What this slice
adds is the mechanism: **`doc-currency` asserts that the newest scope document under
`rfcs/handoffs/post-*-scope/` names every register row, and that each row's `Confirmed` cycle is
that document's own.** A deferral then cannot survive a cycle without a person having re-read it,
which is what the instruction asks for.

**Rule 1 is not mechanizable and the register says so.** *No tracked document defers work by prose
alone* would need a gate that recognises deferral language, and that is a phrase blocklist —
property **G** exists because one was once mistaken for a currency check. Rule 1 stays a convention
enforced at review, stated as such in the register's §1 rather than implied to be checked. **An
honest statement of what a mechanism does not cover is this project's established practice**, and
the alternative — a blocklist of words like *"later"* and *"future slice"* — would fire on prose
that defers nothing and miss prose that defers everything.

## 8. Non-goals

- **No new public item.** Nothing here adds surface a caller can call, which is what keeps `0.30.2`
  a patch (`docs/src/development.md:371-377`).
- **Not Phase VI's gates half.** An auditor still clones to run a gate. S1 and S2 narrow the debt
  from *"a user cannot check what they received"* to *"an auditor cannot run our gate on it"*,
  which is smaller and more honest, and the phase stays `deferred` (**D2**).
- **Not the channel.** Blocked by RFC 047 §5 item 2 (**D1**).
- **Not the corpus remainder.** The 28-file subset stands (**D3**).
- **Not the phase-claim mechanism.** Deferred by §8 decision 3 of the scope document, on its second
  deferral (**D4**).
- **No `check` gate for the registry comparison.** §3 states both reasons.

## 9. Proofs required of the implementation

Each proof states an **observed value**, not only an exit status: architect review 165 measured a
`cargo test` invocation that satisfied *"real exit 0"* while running **zero** tests, and RFC 067
Amendment 2 had to rewrite a proof for exactly that reason.

1. **S1's reader forms work, from a download, with no clone of this repository.** For one crate:
   `sha256sum` over the downloaded `.crate` equals the recorded package digest, and the manifest
   procedure equals the recorded content digest. Both digests quoted in full in the handoff.
2. **S1's fences are asserted.** Mutate the chapter's fenced reader command; `doc-currency` real
   exit **1** naming the file and the line. The mutation proof must assert the mutation applied —
   one missing backtick once made a `sed` match nothing and a test pass against an unchanged file.
3. **`--check` no longer appears in the chapter a reader checks artifacts from**, and appears in
   `docs/src/development.md` with the fixed point stated. Measured by `grep -c`, both files, both
   figures given.
4. **S2 runs from `main` with no splice.** `cargo xtask published-identity --against-registry` on a
   clean `main` at workspace version `0.30.2`: real exit **0**, **six** lines, each naming its
   crate. This is the proof that the version-keying changed, because on today's `main` the same
   command fails.
5. **S2 fails closed on a yank and on a mismatch.** Two negative runs: a recorded digit altered →
   real exit **1** naming both values; a simulated `yanked=true` → real exit **1** naming the crate.
6. **S2's workflow fires and tolerates an unreachable registry.** The workflow runs on its trigger
   and reports; with the registry unreachable it **skips** rather than fails. Both observed.
7. **S3 distinguishes a corpus run from a non-corpus run.** The documented commands pass with
   **5** and **3** tests executed, stated per crate. Then the R3 edit — **both** the chapter line
   and the guard message changed to `cargo test -p loeres-device --lib` — gives `conformance` real
   exit **1**. On today's tree that same edit gives real exit **0**, which is the finding this
   proof closes.
8. **S4's links are asserted.** Remove one link from `ROADMAP.md`; `doc-currency` real exit **1**
   naming it.
9. **S5's paragraph is gone and its replacement names the closure.** `grep -c 'future slice'` over
   `rfcs/handoffs/release-0.28.0/cut-plan.md` returns **0**.
10. **S6 fails on an unnamed row and on a stale cycle.** Two negative runs: a register row the
    newest scope document does not name → real exit **1** naming the row; a row whose `Confirmed`
    is not that document's cycle → real exit **1** naming the row. **Both branches are required**,
    because a condition that strengthens another can silently replace what it strengthens: RFC
    064's **A1.2** added *"the door reports status `0` **only if** …"* as a **necessary** condition,
    it was implemented as the **whole** test, and that let the door call a non-converged solve `0`.
    The suite must be able to tell the two rules apart.
11. **Aggregates.** `cargo xtask check` real exit **0** with its summary-line count and near-miss
    count stated; `cargo test --workspace --all-features` real exit **0** with its `test result:`
    line count and total passed stated; `fmt`, `clippy`, `check-public-api` real exit **0**.
12. **Property F.** `git diff --name-only <range> -- crates/loeres
    crates/loeres-backend-static crates/loeres-device` — any path named must be justified in the
    handoff, as `0.30.1`'s twenty-two device paths were.

## 10. Sequencing

**S1 before S2's documentation, S2's code before S1's documentation of it.** S2 changes what
`--against-registry` can do, so S1 cannot describe it until S2 lands; but S1's audience analysis
decides which commands the chapter documents at all. The order is: S2's version-keying, then S1
whole, then S2's workflow, then S3, then S4, S5, S6 in any order.

**S5 and S6 are independent of everything else** and may land first if that suits the implementer.

**S2's workflow must not land before §12 decision 1 is answered.** The code change is
unconditional; the trigger is not.

## 11. Measurements taken before the freeze

- **M1 — the version-keying premise.** `newest_published_version`
  (`xtask/src/checks/doc_currency.rs:2376`) derives the newest *published* version from
  `CHANGELOG.md` by status, independent of the workspace version, and is already the derivation
  `check_release_table` and the crates.io paragraph use. S2 adds no new source of truth.
- **M2 — S3's mechanism, and it works.** `cargo test -p loeres-cluster --test conformance_smoke`
  prints `Running tests/conformance_smoke.rs (…)`; `cargo test -p loeres-device --lib` prints
  `Running unittests src/lib.rs (…)`. The two are distinguishable by the path alone, so S3 needs no
  count and no new constant. **This measurement decided S3's shape.**
- **M3 — a reader can reproduce the content digest, and this reversed item A.** Over the extracted
  `loeres-cluster-0.30.1`, a reader's own `find`, `LC_ALL=C sort` and `sha256sum` across **60**
  files produced `a9538f5093be9aa3d0f1973b1eee9bffb9773bd1ca998c8f8c6e12ff7d130c77`, equal to the
  recorded content digest, on the first attempt. The scope document's item A recommended withdrawing
  the content digest from readers as an incantation; the premise was false and §2 documents it
  instead.
- **M4 — the fixed point is real.** `.cargo_vcs_info.json` is inside the package
  (`tar -tzf | grep -c` returns `1`), so both digests depend on the commit's own hash. No
  arrangement of the current algorithm lets a tagged tree carry its own correct digests.
- **M5 — S2's trigger would be a first.** `.github/workflows/` holds **five** workflows — `ci.yml`,
  `msrv.yml`, `no-std.yml`, `release.yml`, `release-page.yml` — and **none** uses `schedule:` or
  `cron:`. §12 decision 1 exists because of this measurement.
- **M6 — the defect's blast radius.** The false instruction is in two **shipped** entries and one
  book chapter. It does **not** reach any crate's code, any gate's logic, or the published packages:
  the artifacts of `0.30.0` and `0.30.1` are correct and their recorded digests are correct,
  verified six of six against the registry at each publication. What is wrong is only what a reader
  is told to type.

## 12. Decision points settled by acceptance, and the one that is not

Settled by the owner's authorization: the scope is items A-F; the version is `0.30.2`, the patch
already on `main`; candidates 4+5 stay deferred under **D4** with rule 5 escalating them next
cycle.

**Open — decision 1, S2's trigger.** The registry comparison's `yanked=false` half can become false
with nobody touching the repository, and only a time-based run catches that. The options, with their
costs:

- **A daily scheduled workflow (recommended).** Catches a yank within a day. Cost: this project's
  **first** `schedule:` trigger (§11 M5), a standing job that reports when nobody asked, and a
  failure mode — an unreachable registry — that is not a defect in this repository. The design
  treats that as a skip, which means the job is silent about its own unavailability.
- **On the `release` workflow only.** Cost: no new trigger type and no standing job, but the yank
  half is then asserted exactly once per release and never again, so the chapter's `yanked=false`
  claim is true at publication and unchecked afterwards.
- **On push to `main`.** Cost: no schedule, but it couples ordinary development to a third party's
  availability, and a red mark on `main` for a network reason is the noise that teaches people to
  ignore marks.

**The implementation must not choose this.** S2's code change is unconditional and lands either
way; §10 holds the workflow until the owner answers.

## 13. Where this RFC may be wrong

- **S1 trades a stronger claim for a checkable one.** Verifying a download proves the bytes a user
  received are the bytes recorded; it does **not** prove they were built from reviewed source. The
  source claim is what `--check` establishes, and after S1 only the architect runs it. If the owner
  reads the identity block's purpose as *source provenance* rather than *byte integrity*, S1's shape
  changes: it would document the splice to readers, which is uglier and keeps the stronger claim.
  §2 chooses byte integrity because it is the claim a reader can finish alone, which is the sentence
  RFC 067's title already committed to.
- **S2's version-keying could hide a real failure.** Keyed on the newest *published* version, the
  command stops failing when the workspace is mid-release — which is a state the current keying
  makes loud. If a release is published but its block is never written, the old keying would scream
  and the new one will compare the **previous** release and pass. The implementation must therefore
  keep `doc-currency`'s existing requirement that a released entry carry exactly one block, and the
  handoff must state that this is what covers the gap S2 opens.
- **S3 asserts a cargo output format.** `Running tests/conformance_smoke.rs` is cargo's text, not a
  stable interface. A future cargo could change it and the gate would fail for no defect. The
  alternative — asserting the executed test count — was rejected in review 168 as a second
  hand-maintained figure, and this RFC accepts a stable-in-practice format over a figure that
  drifts by design. If cargo changes it, the failure is loud and the fix is one string.
- **S6 asserts the newest scope document, and "newest" is derived from a directory name.**
  `rfcs/handoffs/post-X.Y.Z-scope/` sorts by version. A cycle that names its directory differently
  would silently become invisible to the check. The implementation must fail closed when no such
  directory matches, which is the defect RFC 063's implementer hit when a test walked zero files
  and passed.
- **This RFC's subject is a defect its own author shipped and reviewed five times.** The risk is not
  that §1 is wrong — it is measured — but that the same review boundary exists elsewhere: a
  paragraph adjacent to one enumerated is exactly where the architect's sweep does not look. §9
  proof 3 counts occurrences in two files rather than trusting a sweep.
