# RFC 067 - An Identity A Stranger Can Finish Checking

**Status.** Implemented (v0.30.1). Amendments 1 and 2 were made while Accepted; Amendment 3 was made while Implemented; all three under RFC 000's in-place-amendment rule.

**Design approval.** Project owner authorized this scope on 2026-12-11 ("Yes."), on
`rfcs/handoffs/post-0.30.0-scope/scope-and-decision-points.md` §8 decisions 1 and 2 — items A-D at
version `0.30.1`. **Decision 3 is open** and §5 is written so that the implementation cannot
proceed past one named point without it; §10 states exactly what is owed. The architect froze this
design on the measurements in §9, **three of which changed it**.

**Author tier.** `architect`.

**Governing scoping.** RFC 047 properties **B** — *"every claim a user can read is asserted by a
gate"* — and **C** — *"the published artifact is the reviewed deliverable, and the identity anchor
covers what users receive"*. `0.30.0` took C from unmet to substantially met and in doing so
published a sixth readable claim, the twelve digests, whose value no gate asserts; this RFC closes
the gap between the two. Scoped and measured in
`rfcs/handoffs/post-0.30.0-scope/scope-and-decision-points.md`, whose §6 items A-D this RFC
implements as S1-S4 and whose §3.8 this RFC inherits rather than closes.
`rfcs/destination-sequence.md`'s **Phase VI** names this RFC and **stays `deferred`**: S4 is one
piece of its corpus half and the gates half is untouched, so the phase is not scheduled to
completion. **The *channel* phase is not entered** — distribution through the user's own package
manager and trust root — by RFC 047 §5 item 2's own words: the binary-identity question is
undecided, and this release ships no prebuilt artifact. Named without its numeral, for the reason
§0.3 records.

**Numbering.** S1-S4 are the scope document's items A-D in that lettering, but **not in that
order**: §9's measurement M2 reversed the dependency between items B and C, so this RFC's **S2 is
item C** and its **S3 is item B**. The scope document's §6 sequencing paragraph is superseded by
§8 here.

## 0.1 Amendment 1 — S3 added an unasserted claim, and S4's carrying sets are not symmetric

**Made 2026-12-11, while Accepted, under RFC 000's in-place-amendment rule**, on
`rfcs/handoffs/release-0.30.1/philosophy-test.md`, written at the owner's instruction to verify each
slice against the five limbs. The slices stand; two of their details do not.

**This amendment is not named in the Status line, and must be when this RFC moves to `rfcs/done/`.**
`doc_currency.rs`'s `parse_design_freeze` requires an Accepted RFC's status to be exactly
`Accepted (design frozen <date>)` — it calls `strip_suffix(')')` — while
`check_rfcs.rs`'s `check_done_rfc_amendments_are_named_by_status` filters `folder == "done"`. So the
naming is owed at the move and is forbidden before it. RFC 066's Amendment 1 recorded the same
tension; this is its second instance and it is now a known cost of amending in place.

**A1.1 — S3 must not add a claim no gate asserts.** As §4 was written, the chapter would carry a
documented command — *this reproduces the registry comparison* — that nothing checks, in the release
whose subject is that an unasserted user-readable claim is a defect. Property **B** is in this RFC's
own `Governing scoping` field, so the slice contradicted its own scoping. **The index URL layout
becomes a single constant in `xtask`**; S2 builds its request from that constant, and a
`doc-currency` clause asserts that the command fenced in `docs/src/verification.md` matches it. The
comparison is an offline string comparison between a constant and a fence — the shape the door
chapter already uses, source and asserted copy. Without it the documented command rots silently the
first time the sparse index's layout changes; with it, that change fails the gate offline and fails
S2 loudly at publication.

**A1.2 — S4's two carrying sets are different sizes, and presuming otherwise would have shipped
unused surface.** §5 and the scope document's decision 3 both presumed both crates carry the same
files. Measured per-group file sets in `conformance/smoke`: `cluster-reference-smoke` covers **28
files, 41,227 bytes**; `device-reference-smoke` covers **20 files, 34,178 bytes**;
`trusted-cache-smoke` covers **9 files, 7,566 bytes**, all **9 of 9** among the cluster set.
Therefore `loeres-cluster` carries **28 files** and `loeres-device` carries **20** — each exactly
what it can assert. Shipping 28 into `loeres-device` would place eight fixtures in an edge crate's
package that nothing in that package can run, which is P1's own subject.

**A1.2 also closes the question §5 deferred to the implementation.** `trusted-cache-smoke` needed a
carrier to be identified; it has one already, because its nine files are among `loeres-cluster`'s
twenty-eight. No second carrier and no widened dependency.

**A1.3 — the open parameter is resolved and §10 is superseded on that point.** The corpus subset is
**`conformance/smoke` only**, decided on the philosophy test's §6 rather than returned to the owner:
consequence 1, *P5 ranks by reach*, weighs every `loeres-device` consumer carrying a doubled package
against an auditor wanting adversarial parity without a clone, and the auditor can clone. The
blocked point in §5 is therefore unblocked and the implementation may select the file set. The
owner may overturn it; the change is the file set alone and no mechanism moves.

## 0.2 Amendment 2 — a figure measured from the wrong range, and a proof that cannot fail

**Made 2026-12-11, while Accepted, under RFC 000's in-place-amendment rule**, on architect review
165. Both items were the architect's own defects, found by the implementer and by the review's
measurements respectively. **Not named in the Status line, for the reason Amendment 1 records.**

**A2.1 — §2's falsification figure was measured from a range and stated as a commit.** §2 read
*"108 insertions and 1 deletion"* for commit `7768fa4`. Measured:
`git show --numstat 7768fa4 -- CHANGELOG.md` is **36 7**, while
`git diff --numstat 0.29.1..7768fa4 -- CHANGELOG.md` is **108 1** — the second is where the figure
came from, and it spans the cut commit that added the whole `0.30.0` entry as well as the
post-release edits. §2 now states 36/7. **The claim §2 makes is unchanged and was never in doubt**:
36 insertions and 7 deletions inside a released entry falsify *"the only file this project never
rewrites"* exactly as 108 and 1 would have. The implementer reported this rather than using the
figure or silently correcting it, and kept it out of the chapter's user-facing text.

**A2.2 — §7 proof 7 could be satisfied by a run that executed nothing.** It asked for `cargo test`
inside the extraction at real exit `0`. Measured in review 165:
`cargo test -p loeres-device --test conformance_smoke` with no features gives `running 0 tests`,
`0 passed`, **real exit 0**, because `crates/loeres-device/Cargo.toml` has `default = []` and the
test file is `#![cfg(feature = "owned-arrays")]`. A proof that cannot tell twenty passing fixtures
from twenty absent ones is not a proof. Proof 7 now requires the executed count per crate, stated
and non-zero, and requires the no-feature command a stranger types to be measured too.

**The defect A2.2 exposes is S4's, not only the proof's**, and it is review 165 N1: the release's
own mechanism does not run for the reader it was built for. The proof was what let that reach a
review request unflagged.

## 0.3 Amendment 3 — a negative phase mention is not a governing claim, and the gate cannot tell

**Made 2026-12-12, at the `0.30.1` cut, under RFC 000's in-place-amendment rule.** Found by the
gate, on the architect's own plan.

**What happened.** Moving this file into `rfcs/done/` made `governing_scoping_findings` report:
*"RFC 067's Governing scoping field names Phase V, but `rfcs/destination-sequence.md`'s Phase V
RFCs field holds `—`, not 67"*, real exit **1**. The field named **two** numerals, Phase VI and
Phase V, and `rfcs/handoffs/release-0.30.1/cut-plan.md` §1 item 7 considered only the first. **That
is the `0.30.0` cut's error repeated** — there the plan claimed RFC 066's field named no phase and
it named two — and this plan's own §0 item 3 cites that lesson while committing it again. The
numerals were never counted; one sentence was read and the search called done.

**Why the field changed rather than Phase V's `RFCs.`** The check asks: *this RFC says a phase
governs part of its work, so does that phase name it back?* For Phase VI the answer is yes and the
field is unchanged. For the *channel* phase the premise is false: the sentence said the phase **is
not entered**. Answering the gate by adding `067` to that phase's `RFCs.` field would record this
RFC as a contribution to a phase it deliberately does not advance, which a reader would take for
progress — P5, and the phase's own `RFCs.` field is what `phase_rfc_findings` reads when the state
word later changes. So the fact is stated without the numeral, naming the phase by its own heading
and its blocking authority, which is more precise than the numeral was: it says *why* the channel is
closed, not merely which phase is.

**This is not prose relocated to silence a correct gate** — the shape RFC 066's cut rejected on the
record. There the gate's premise held and the answer was to name the RFC back. Here the premise does
not hold: the gate reads **any** numeral in a field that cites the sequence file as a governing
claim, so a negative mention is indistinguishable from a positive one. This RFC is the first field
in the tree to mention a phase negatively.

**The gate's scope limit is recorded, not closed.** Narrowing it by detecting negation in prose
would be a phrase blocklist, which property **G** forbids and which exists because one was once
mistaken for a currency check. The alternative worth scoping is structural — a field that names
phases in a declared list rather than in sentences — and it belongs in the post-`0.30.1` scope
document, with this amendment as the instance that motivated it.

## 1. What is wrong

`0.30.0` recorded, for the first time, what users actually receive: two SHA-256 digests for each of
six published crates, in the release's own `CHANGELOG.md` entry, recomputable offline from the tag.
A consumer's trust in those numbers rests on a chain of three links:

1. **the recorded digest equals the tag's rebuild** — asserted by `cargo xtask published-identity
   --check`, real exit `0`, offline;
2. **the registry `cksum` equals the bytes a consumer downloads** — asserted by the consumer's own
   `cargo`, on every install, with no involvement from this project;
3. **the recorded digest equals the registry `cksum`** — **asserted by nothing.**

Link 3 is what makes 1 and 2 compose. Without it the chain says only that we can reproduce a number
we wrote down. At `0.30.0`'s publication the architect closed link 3 by hand, with `curl`, for six
crates, and recorded that in a plan. It held because a person did it.

Three further things are wrong around it, and the fourth is separate:

- **The chapter that explains why the numbers are believable states something false.**
  `docs/src/verification.md:118` calls the entry *"the only file this project never rewrites"*. We
  rewrite it at every release, in the entry that sentence is about.
- **"Publish from the tag, never from `main`" is prose.** Its failure is silent: publish from a
  moved `main` and the registry holds bytes the tag does not produce, while `published-identity
  --check` still exits `0` because it compares the block against the tag, not against the registry.
- **No document tells a reader how to close link 3**, which RFC 066 §2.6 deliberately assigns to
  them.
- **The conformance corpus cannot run from a published artifact** — Phase VI's own first half.

## 2. S1 — the chapter states the invariant that actually holds

**The sentence, verbatim** (`docs/src/verification.md:117-119`): *"Both are recorded in the
release's own `CHANGELOG.md` entry, the only file this project never rewrites, and `--check`
re-derives and compares them from a checkout of that release's tag."*

**Falsified twice, measured.** Commit `7768fa4` changed `CHANGELOG.md` by **36 insertions and 7
deletions** (Amendment 2 — this read 108 and 1 until 2026-12-11), every one inside the `0.30.0`
entry — the status line flipped from `unreleased`, the identity block was added, and one paragraph's
tense was corrected because publication had made it false. Commit `1169833` added `0.29.1`'s
identity block **after `0.29.1` was released and published**, which is the same class at a longer
delay.

**The correct words already exist in this project and the chapter overstated them.** RFC 066's own
§2.3 says the block is *"historical and append-only, so the block cannot rot"*. Append-only is
true. *Never rewritten* is not, and it is the stronger claim that got into the chapter.

**The invariant to state**, which is what the release process actually guarantees:

1. A released entry's **heading, date and body claims are fixed at the cut** and are what the
   release page carries.
2. Its **status line and identity block are completed once, afterwards**, because neither fact can
   exist before the release — the status line needs the tag and the distribution, the block needs
   the published bytes.
3. A **body claim is corrected only when a later event falsifies it**, in place and dated, never
   rewritten to say something different about the same facts.

**Clause 3 is a design decision, not a hedge.** The alternative — an invariant forbidding body
corrections — would have been false the moment it was written, because this cycle corrected one. An
invariant a project violates in the same commit that states it is the defect in the other
direction. Clause 3 is RFC 000's in-place-amendment rule applied to the one file that is not an RFC.

**No gate is added for S1, and that is deliberate.** Clause 2 is *already* asserted: `doc-currency`
requires a released-and-published entry to carry exactly one identity block (RFC 066 §2.4), measured
at real exit `1` when it carries none. Clauses 1 and 3 are claims about process, not about the
artifact, and property **B**'s five claim classes are artifact claims — the install command, the
version pin, the usage snippet, the printed output, the supported scope. Adding machinery to police
a sentence about our own habits would be machinery for its own sake, which P1 charges as a cost.

## 3. S2 — publication asserts that what it published is the tag's bytes

**`cargo xtask published-identity --against-registry`.** For each crate in `PUBLISHED_CRATES`
(`xtask/src/checks/published_metadata.rs:113-120`), at the workspace version:

1. fetch that crate's sparse-index entry — `https://index.crates.io/<a>/<b>/<name>`, where `<a>` is
   the name's first two characters and `<b>` its next two for a name of four characters or more
   (measured: `lo/er/loeres`, `lo/er/loeres-cli`, six of six);
2. select the line whose `vers` equals the workspace version, and fail if there is none;
3. compare its `cksum` to the **package** SHA-256 the `CHANGELOG.md` identity block records for that
   version, and fail naming both values on any mismatch;
4. assert `yanked` is `false`, and fail naming the crate if it is not.

**It reuses the parser that already exists.** The block is located through
`published_identity::PUBLISHED_ARTIFACT_IDENTITY_MARKER`, the same `pub(crate)` constant
`doc-currency` uses, so there is one idea of what the block is rather than two drifting apart —
which is the reason that constant was made `pub(crate)` in the first place.

**It is not a gate, and must not become one.** `cargo xtask check` has no network and that is a
design property rather than an accident: `grep -rn 'reqwest\|ureq\|index.crates.io' xtask/src/`
returns no client and no fetch. This subcommand shells out to `curl` and parses the response in
Rust. **No new dependency may be added for it** — an HTTP client in `xtask` would make the offline
property depend on nobody calling it, which is the kind of guarantee this project does not accept.
The precedent for shelling out is `watch-runs` with `gh` and `supply-chain` with `cargo deny`.

**Its window is the same as `--check`'s, and that is a finding rather than a convenience.** The
block does not exist at publication: it is written in the post-release commit, from digests computed
at publication. And `--check` cannot run after that commit's version bump — measured, both
directions, in `rfcs/handoffs/release-0.30.0/cut-plan.md` §9. So both run in the one window where
the block exists and the workspace version still names the released version: after the block is
written, before the bump. **The release process gains no new step**; the step it already has gains a
second assertion.

**What it replaces.** `rfcs/handoffs/release-0.30.0/cut-plan.md` §5 item 1 keeps its explanation —
`Cargo.lock` is packaged, so a moved `main` ships different bytes — and stops being the only thing
holding the property.

## 4. S3 — the reader's form is a documented convenience, not the authority

**A measurement changed this item's shape.** RFC 046 §0 states, about a different procedure:
*"**The resolution is not to make a human run a curl-and-hash incantation**, which trades one
confusion for a worse one. It is to state that the action's table is the authority, that CI
installs by pinned hash, and that the local `cargo install` form is a convenience which must name
the pinned version."* The scope document's item B was *"tell the reader how"* and nothing else,
which is the shape RFC 046 rejects.

**So the authority is named first.** The recorded block is the authority, S2 is what makes it
assertable against the registry, and the reader's command is a **convenience that reproduces an
assertion this project already made** — not the only thing standing between a user and a wrong
byte. That is why S3 follows S2 and why the scope document's `A before B before C` is superseded.

**What `docs/src/verification.md` gains**, in the paragraph that already describes the two digests:

- which digest the registry can confirm — the **package** digest, against the index `cksum`, because
  that is the value `cargo` itself verifies on download;
- that the **content** digest has no index counterpart and is checked by downloading the `.crate`
  and hashing a manifest over its extracted files, with the algorithm already stated in that
  paragraph;
- the index URL layout from §3 item 1, the one-line command, and an explicit sentence that this
  reproduces `--against-registry`'s assertion rather than substituting for it.

**No claim is added about the registry's future.** RFC 066 §2.6 stands unchanged: whether crates.io
still serves those bytes next year is the registry's to answer.

## 5. S4 — the conformance corpus runs from a published package

**Phase VI's first half.** `conformance/` holds 78 tracked files — `conformance/smoke` 28,
`conformance/adversarial` 32, `conformance/extended` 7 — and no published crate references it
(`grep -rn 'conformance' crates/*/Cargo.toml` returns nothing), so it is unreachable from any
artifact a user receives.

**M1 ruled out moving the runner.** The corpus locator is
`xtask/src/checks/conformance.rs:359-367`: `PathBuf::from("conformance")` if it exists, otherwise
`Path::new(env!("CARGO_MANIFEST_DIR")).parent().expect("xtask has a workspace parent")
.join("conformance")`. **Both branches fail inside an extracted `.crate`** — the extraction's root
holds no `conformance/`, and there is no workspace parent to climb to. The `parent()` climb is also
the exact shape `published-metadata`'s escape clause cannot see, which is why that residual is on
the scope page.

**So S4 is the mechanism RFC 066 S2 already proved, applied again**: the fixtures a test needs are
carried **inside** the package that asserts them, located from `CARGO_MANIFEST_DIR` with **no
climb**, exactly as `crates/loeres-cli/tests/door/problem.toml` is. That mechanism was measured at
publication — `cargo test` inside the published `loeres-cli` extraction, real exit `0`, five
targets, 40 passed, where `0.29.1`'s same command gave `101`.

**M3 ruled out the design that would have been cheapest.** Every suite is asserted from both sides
— measured group counts: `cluster-reference-*` 31/28/6 and `device-reference-*` 28/20/4 across
adversarial/smoke/extended, plus `trusted-cache-smoke` 9 — so one crate carrying everything would
have to run both the device and the cluster path. `loeres-cluster` could reach `loeres-device`
through a **dev**-dependency, and `zero-bleed` would not see it: `FORBIDDEN` bars
`loeres-cluster -> loeres-device` (`xtask/src/checks/zero_bleed.rs:37`) and the tree is resolved
with `--edges normal,build`, which excludes dev edges. **That design is rejected.** It would pass
the gate by standing in the one place the gate cannot look, and a dependency edge that exists only
where the detector is blind is the bleed the detector was written to stop.

**The remaining mechanism, therefore:** each carrying crate holds, under its own `tests/`, the
fixtures for the groups **it** can assert, and `conformance/` remains the single source. A gate
asserts byte equality between source and packaged copy, which is the pattern the door chapter
already uses — source fixture, asserted copy, `cmp` at exit `0` — so a copy cannot rot into a
second truth.

**What this design does not fix, stated here rather than discovered later:** `trusted-cache-smoke`'s
9 references belong to neither reference path, and the fixtures they annotate are asserted by the
cluster-side cache behaviour; the implementation must report which crate, if any, can run them from
a package, and if the answer is none, that is a finding for the handoff and not a reason to widen a
dependency.

**Blocked point.** The subset — all 78 files or `conformance/smoke`'s 28 — is the owner's open
decision 3, and the two carrying crates double whatever it is. Measured costs are in §9 M4. **The
implementation may build the equality gate and the locator before that answer and may not select
the file set**, which is the one named point it cannot pass without it.

## 6. Non-goals

- **No claim that the registry still serves those bytes later.** RFC 066 §2.6 unchanged.
- **No network in any gate.** `cargo xtask check` stays runnable offline; S2 is a subcommand.
- **No publication machinery.** `docs/src/development.md:240-242` stands: no workflow in this
  repository publishes, and S2 asserts rather than publishes.
- **No new public item on any published crate.** This is load-bearing, not incidental: it is what
  makes `0.30.1` the correct version under `docs/src/development.md:371-377`, and the scope
  document's §5 derivation depends on it. A slice that adds a public item has left this RFC.
- **Phase VI does not become `shipped`.** The gates half is untouched; `xtask` stays
  `publish = false`.
- **No phrase blocklist** anywhere in this RFC. The scope document's §3.6 candidate is not scoped
  here, and property **G** exists because a blocklist was once mistaken for a currency check.

## 7. Proofs required of the implementation

1. **S1's sentence is false before and true after**, shown by the two commits named in §2 rather
   than by argument: the implementation quotes `git show --stat 7768fa4 -- CHANGELOG.md` and
   `git log --diff-filter=M --oneline -- CHANGELOG.md` evidence that `1169833` touched the `0.29.1`
   entry after that release.
2. **S2 fails on a wrong digit.** Mutate one character of one recorded package digest, assert the
   mutation applied, run `--against-registry`, and record **real exit 1** naming both values.
   Restore and record exit `0`. A clean result that has not been earned this way is not evidence.
3. **S2 fails on a missing version.** Run it at a workspace version the registry does not hold and
   record the finding that names the crate and the version, not a generic error.
4. **S2 reaches no network from `cargo xtask check`.** `cargo xtask check` real exit `0` with the
   network unavailable, and 21 summary lines.
5. **S2 adds no dependency.** `git diff` over `xtask/Cargo.toml` and `Cargo.lock` shows no new
   package.
6. **S3's command is run as written.** The documented one-liner is executed against the live index
   for all six crates and its output compared to the recorded block — ten of ten lines of a fence
   is the door chapter's standard and six of six digests is this one's.
7. **S4 runs from an extraction, not from the tree, and the count is part of the proof.** After
   publication of `0.30.1`, `cargo test` inside the extracted `.crate` of each carrying crate, real
   exit `0`, **with the number of tests executed stated per crate and non-zero**, and the corpus
   cases named in the output. Before publication the proof is the packaged file set:
   `cargo package --list` shows the fixtures, and a copy of the packaged set in an empty directory
   runs them. **The command a stranger actually types must also be measured** — no feature flags —
   and must not report success while executing nothing (Amendment 2; strengthened after architect
   review 165 N1 measured `0 passed` at real exit `0`).
8. **S4's equality gate fires.** Change one byte of one packaged copy, assert the change applied,
   and record the gate at real exit `1` naming the file; restore and record `0`.
9. **No public item moved.** `cargo xtask check-public-api` real exit `0`, and the `0.30.1` entry
   states that the release adds nothing a caller can call.

## 8. Sequencing

**S1, then S2, then S3; S4 is independent.** S1 is a defect fix and can ship alone. S3 must not
land before S2, for §4's reason: a documented human procedure that is the only thing checking a
claim is the shape RFC 046 rejected. S4 touches no file the other three touch and may go first or
last, except that its file-set selection waits on decision 3.

## 9. Measurements taken before the freeze

- **M1 — the corpus locator cannot work from a package.** `xtask/src/checks/conformance.rs:359-367`,
  both branches, read in full. **Changed the design**: S4 is fixtures carried inside the package,
  not a relocated runner.
- **M2 — RFC 046 §0 rejects the human-incantation shape.** Read in full at
  `rfcs/done/046-pinned-tools-installed-by-identity.md:34-38`. **Changed the design**: item C became
  S2 and item B became S3, reversing the scope document's order, and S3 is explicitly a convenience
  with the authority named.
- **M3 — `zero-bleed` cannot see a dev edge.** `xtask/src/checks/zero_bleed.rs:37` bars
  `loeres-cluster -> loeres-device`; the tree is resolved `--edges normal,build`. **Changed the
  design**: the one-crate-carries-everything shape is rejected on principle rather than adopted
  because it would pass.
- **M4 — the byte cost of S4, per suite.** `conformance/` is 122,483 tracked bytes total:
  `conformance/smoke` 41,227, `conformance/adversarial` 58,049, `conformance/extended` 12,350.
  Current package sizes from `0.30.0`'s own dry-runs: `loeres-cluster` 279.0KiB uncompressed
  (69.0KiB compressed, 31 files), `loeres-device` 167.4KiB (42.5KiB, 18 files). Smoke-only roughly
  adds 40KiB uncompressed to each carrying crate; the whole corpus roughly doubles
  `loeres-device`'s.
- **M5 — nothing in `xtask` reaches the registry today.** No HTTP client and no fetch; the only
  `curl` occurrences are `xtask/src/checks/supply_chain.rs:34` and `:206`, comparing a workflow's
  pin table to its own `case` arm.
- **M6 — the sparse-index path layout and the download URL both work.** Six of six crates resolved
  at `https://index.crates.io/lo/er/<name>`, `yanked=false`, and six of six `.crate` files
  downloaded from `https://static.crates.io/crates/<name>/<name>-0.30.0.crate` with digests equal to
  the recorded block.
- **M7 — `--check` cannot run after the version bump, in both tree states.** Dirty: real exit `1`,
  `cargo package` refusing the modified `Cargo.toml`. Clean at `0.30.1`: real exit `1`, `loeres`
  alone packaging and the other five at `101`. This is what fixes S2's window.
- **M8 — every corpus suite is asserted from both sides.** Group counts in §5.

## 10. Decision points settled by acceptance, and the one that is not

**Settled by the owner's authorization of 2026-12-11:** that S1-S4 are one RFC rather than four
slices; that the release is `0.30.1` and therefore that no public item moves (§6); that Phase V is
not entered; and that the scope document's §3.8 — a phase's state word is checked by folder
location and not by its own sentence — is **inherited and disclosed, not closed**.

**Not settled: decision 3, the corpus subset.** All 78 files or `conformance/smoke`'s 28, doubled
across the two carrying crates. §9 M4 is the measurement the decision needs. The cost of all 78:
every consumer of each carrying crate downloads the adversarial corpus whether or not they run it,
and `loeres-device`'s package roughly doubles. The cost of 28 only: the parity a user can reproduce
is narrower than the parity this project asserts internally, and the difference must then be stated
where a user reads it — which is a disclaimer, and disclaimers are what this project's first
principle charges as unremoved surface.

## 11. Where this RFC may be wrong

- **The Phase VI state claim is not verifiable.** This RFC asserts Phase VI stays `deferred` while
  naming RFC 067 in it, and both `deferred` and `scheduled` pass `phase_rfc_findings`. The scope
  document's §3.8 records why a mechanism would have to read prose to do better. **The claim is the
  architect's judgment, disclosed at the point of use**, which is the thing this project otherwise
  refuses to accept, carried here because the alternative is machinery that cannot work.
- **S4's two-copy shape trades a copy for reach**, and a copy is what RFC 048 deleted from seven
  documents. The equality gate is the answer, and the answer is only as good as that gate — which
  §7 proof 8 requires be shown to fire. If the gate cannot be made to fire on a one-byte change,
  the two-copy shape must be withdrawn and S4 reduced to one carrying crate with its reach stated.
- **S2 depends on `curl` and on the sparse index's shape.** If crates.io changes the index layout,
  S2 breaks loudly at publication rather than silently, which is the right failure direction but is
  still a dependency on something outside this repository.
- **S1 could be answered too narrowly.** The tempting fix is to delete *"the only file this project
  never rewrites"*. That removes a false statement and also removes the stated reason the record is
  trustworthy, leaving a reader with numbers and no account of why they persist. §2's three clauses
  exist so the claim is narrowed, not dropped.
