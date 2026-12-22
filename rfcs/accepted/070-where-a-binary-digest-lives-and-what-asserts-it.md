# RFC 070 - Where A Binary Digest Lives, And What Asserts It

**Status.** Accepted (design frozen 2026-12-14). Amendments 1, 2 and 3 were made while Accepted,
under RFC 000's in-place-amendment rule.

**Design approval.** Project owner authorized this scope on 2026-12-14 ("Yes. Authorized."), on
§7's two questions: **§1's decision on item 4** — the released `CHANGELOG.md` entry, on the anchor
argument — and **S1**, the twice-named-toolchain assertion, authorized on its own with the cost §4
states on the record. §7 records what was decided. **S2 and S3 remain unauthorized** and stay gated
on the channel decision, which is D1's and the owner's.

**Author tier.** `architect`.

**Governing scoping.** RFC 069 **§4 items 3 and 4**, the two obligations that RFC's §0 assigns to
*"an implementation RFC"*: *"**A gate that asserts the triple against the recorded digest**"* and
*"**A place for the recorded digest that a reader finds without being told.**"* Both are carried by
deferral **D1** of `rfcs/deferral-register.md`, whose remaining item after 2026-12-14 is exactly
these two plus the channel decision. This field deliberately names no phase numeral; §5.1 says why.

## 0.1 Amendment 1 — the hazard is eleven sites, not two (2026-12-14)

**Made while Accepted, under RFC 000's in-place-amendment rule, before any implementation handoff,
on a measurement of the file S1 reads.**

**§2.1 and §4 describe the hazard as the toolchain being "named twice".** That figure came from
`rfcs/handoffs/post-0.30.2-scope/scope-and-decision-points.md` §13.6.1 and was carried forward
without re-measuring the file. Measured 2026-12-14 on `.github/workflows/reproducibility.yml`:

| site class | occurrences |
| --- | --- |
| the literal `1.100.1`, whole file | **11** |
| of those, inside the container block | 3 |
| of those, host-side — the `dtolnay/rust-toolchain` pin at `:26` and the `+1.100.1` invocations the gnu and musl blocks run under | 8 |
| the image digest `rust@sha256:6a8589f7…`, as exactly one distinct value | 3 |
| tag-form image references such as `rust:1.100.1-slim` | **0** |

**So asserting `RUSTUP_TOOLCHAIN` alone would leave ten sites unasserted**, including the host pin
that the gnu and musl recipes run under. Those two recipes' recorded *failures* are claims about a
particular `rustc`; a drift there changes what the file records while every assertion still passes.

**S1's specification is widened accordingly.** One recorded-version constant, and **every**
`rustc`-version literal in that file equals it. One image-digest constant, and every image reference
equals it **and is a digest, never a tag** — the zero above is the current state and is worth
holding, because a tag is the one form that looks pinned and silently is not.

**What this does not change.** §7.1 stands unaltered: no container is run, and the guarantee remains
agreement between tracked sites. Widening the site set strengthens that guarantee from *no
single-site edit can pass* to *no edit that leaves the file internally inconsistent can pass*, which
is the property actually wanted and the one §7.1's wording should be read against.

**Why this is recorded rather than quietly corrected.** Reusing a count measured for one predicate
under a different one is a recorded error class of this project's, and the figure reached an
Accepted RFC before it was re-measured. Correcting it silently would leave the next reader with no
reason to re-measure the next such figure.

## 0.2 Amendment 2 — the register row §6 promised is not owed (2026-12-14)

**Made while Accepted, under RFC 000's in-place-amendment rule, at architect review 178, when S1
landed and the row §6 says is owed came due.**

**§6 says the pinned image digest is *"a maintenance obligation"* carrying **`event:`** *"the
recorded `rustc` version stops being the one this project builds releases with"*, and that a row is
owed to `rfcs/deferral-register.md` *"if and when S1 lands"*.** S1 has landed. Tested against the
register's own rules before filing, the row fails two of them and is not filed.

**The trigger is a clock in disguise.** Releases are built with floating `stable` —
`rust-toolchain.toml`'s `channel = "stable"` is deliberately unpinned, which is *how* RFC 069 §4
item 1 is answered. So the recorded `1.100.1` stops being the version releases are built with at the
next stable release, roughly every six weeks. RFC 068 §0.1 records that a time-based watch asserts
exactly what RFC 066 §2.6 declines to assert, and D14's cell cites it. A trigger that fires on a
schedule is the shape the register exists to refuse.

**Nothing is deferred.** The constant is current and correct, and after S1 no edit can leave
`.github/workflows/reproducibility.yml` internally inconsistent. The pin is a **dated measurement at
a fixed toolchain**, which does not go stale when `stable` moves; Amendment 3 of RFC 069 records it
with its date, its commit and its run id, which is what a dated measurement needs. A register row
controls deferred work, and there is none here.

**§6's premise had already been removed by this RFC's own §1.** RFC 069 §6's maintenance concern is
that *"a pinned compiler stops receiving fixes until someone moves it, and the project has one
owner"* — a concern about pinning **`rust-toolchain.toml`**. Item 1 is answered by *not* pinning it,
so no contributor's build is affected and no fix is withheld. The obligation was carried into §6
after the decision in §1 had dissolved its premise.

**So §6's third risk paragraph is superseded by this amendment**, and the sentence promising a
row is void rather than outstanding. P3 is satisfied by the mechanism S1 builds, not by
bookkeeping: the pin holds without a person remembering, because the gate will not let one
site move alone.

**Why this is recorded rather than simply not done.** An obligation left standing in an Accepted RFC
reads as outstanding to every later reader, and the register's rule 1 would then be engaged by
prose. Recording the reason costs one section; leaving §6 asking would cost a row whose condition
nobody could evaluate — which this project has twice recommended and twice been wrong about.

## 0.3 Amendment 3 — two citations were a line number, re-anchored (2026-12-22)

**Made while Accepted, under RFC 000's in-place-amendment rule, as RFC 074's implementation
handoff S3.**

**Both correct today; the gate objects to the form, not to a defect.** RFC 074 enforces
`docs/src/documentation-convention.md` §4's rule that a citation into a prose document names the
section or symbol, not the line, over `rfcs/accepted/**.md` among other current-facing documents.
§1.2 and §2 below each named a line into `.github/workflows/release-page.yml` and
`xtask/src/checks/published_identity.rs` respectively. Neither claim changes — §1.2 re-anchors to
the workflow's `Create or update the GitHub Release` step (its `- name:` at the time of writing),
and §2 re-anchors to `PUBLISHED_ARTIFACT_IDENTITY_MARKER`, which the same sentence already names.

## 0. What this RFC decides, and what it deliberately does not

**Decides.** Where a recorded binary digest lives, and what a gate can and cannot assert about it.

**Does not decide.** Whether this project distributes binaries at all. That is the channel decision,
it is the owner's, and no measurement answers it. RFC 070 is a *decision about a format and a
mechanism*; it builds nothing on its own authority.

**Why an RFC at all, when nothing may ever be built.** Because the alternative is that items 3 and 4
reopen at every scope document, each time costing the ranking exercise they cost in
`rfcs/handoffs/post-0.30.2-scope/scope-and-decision-points.md` §4. A decision recorded once removes
the question. If the channel is never entered, this RFC is a decision that was never implemented,
which is a correct outcome rather than a failure.

## 1. Item 4 — the place, and why RFC 069 §1.1 already determines it

**The recorded digest lives in the released `CHANGELOG.md` entry**, in a
`**Binary artifact identity.**` block beside the `**Published artifact identity.**` block RFC 066 S1
already puts there.

**RFC 069 §4 calls this "an implementation question". It is not, and that is this section's claim.**
§1.1 of the same RFC rejects *"a recorded digest with no reproducibility claim"* on the ground that
a reader *"could compare only against a number we publish, which makes it a claim about our own
honesty"*. A digest served by the channel that serves the binary has that exact defect: a channel
able to substitute the artifact is able to substitute the number beside it, and the two move
together. A digest inside the source that RFC 028's anchor covers does not, because verifying the
anchor verifies the digest along with everything else in the tarball. So §1.1's reasoning, applied
to *where* rather than *whether*, already decides item 4 — and the architect's reading that it was
open was a reading of §4's wording rather than of the RFC.

### 1.1 The measurement that makes this hold, which was not assumed

The argument depends entirely on `CHANGELOG.md` being inside the anchored artifact, and this project
has two artifacts whose digests are routinely confused. Both were measured on 2026-12-14.

**The anchored artifact is a `git archive` of the tag.** `xtask/src/checks/release_gate/package.rs`
runs `git archive --format=tar.gz <revision>` at `:181-189` and computes the RFC 028 anchor from the
file it just produced at `:198`. Measured:

```text
git archive --format=tar HEAD | tar -tf - | grep -c '^CHANGELOG.md$'
```

returns **`1`**. The released entry is inside the artifact whose digest the anchor is.

**The published `.crate` is a different artifact and does not carry it.** `cargo package --list` for
`loeres` lists `.cargo_vcs_info.json`, `Cargo.lock`, `Cargo.toml`, `Cargo.toml.orig`, `LICENSE`,
`README.md` and `src/`, and **no `CHANGELOG.md`**. RFC 066's package and content digests cover that
artifact; RFC 028's anchor covers the tarball. **A digest recorded for the anchor's sake must be
reasoned about against the tarball, never against the `.crate`**, and conflating them would have
made this section's argument false while leaving it sounding right.

### 1.2 The three places this rejects, and what rejecting each costs

**Beside the artifact** — a release asset, or a `SHA256SUMS` file next to the binary. Rejected on
§1.1's reasoning above. **Cost of rejecting it:** a reader holding only the binary must fetch the
source tarball to find the digest. That is a real cost, paid knowingly, and §5 mitigates it by
having the Release page *point* at the entry.

**The GitHub Release page body.** It is the most reader-findable place there is, and that is its
only argument. It sits outside the anchor, and `.github/workflows/release-page.yml`'s `Create or
update the GitHub Release` step *edits* an existing release's notes on a re-run, so the page is a
mutable surface by design — which is
correct for notes and wrong for an identity record. **Cost of rejecting it:** the single most
discoverable location is not the record, so §5 obliges a pointer.

**A new tracked file.** RFC 069 §1.1 rejected a second *anchor* because *"P1 prefers removing
surface to carrying it and P4 asks for the right mechanism"*. The same argument condemns a second
*home*: artifact identity would live in two files, each needing its own gate, its own documentation
and its own reader explanation. **Cost of rejecting it:** none that has been found, which is why it
is listed third.

## 2. Item 3 — what a gate can assert, and what no gate can

**The mechanism has a precedent in this repository and this RFC uses it rather than inventing one.**
RFC 066's identity block is parsed from one `pub(crate)` marker constant
(`PUBLISHED_ARTIFACT_IDENTITY_MARKER`) that both `published-identity`'s own `--check` and
`doc_currency`'s shape assertions read, *"rather than two independent ideas of what the block is
drifting apart"* — that comment is the design, and RFC 070 adopts it unchanged.

### 2.1 Four assertions, split by what each can read

| assertion | reads | where it can run |
| --- | --- | --- |
| the block is present and complete when the release distributes a binary | tracked bytes | `check` |
| the workflow's `RUSTUP_TOOLCHAIN` equals the `rustc` version the block records | tracked bytes | `check` |
| the workflow's image is the block's image, and is named by digest, never by a tag | tracked bytes | `check` |
| a binary rebuilt in that image has the recorded digest | a container runtime and a pull | the dispatch-only workflow |

The first three are tracked-bytes comparisons of the kind the 21 gates already make. The fourth is
not: `cargo xtask check` has no container runtime and performs no network fetch, and giving it one
would change what a local gate run means. It belongs where the measurement already lives,
`.github/workflows/reproducibility.yml`.

### 2.2 The honest limit on property B, stated rather than papered over

Property **B** says every claim a user can read is asserted by a gate. The claim here —
*"this binary is what that source becomes"* — **cannot be asserted from tracked bytes**, because
deciding it requires a build. What the gates assert is narrower and must be described as such: that
the recipe is complete, that it is internally consistent, and that it is identical to the recipe the
reader is told to run. The bytes are asserted by a run a stranger can repeat, not by a gate.

**This is weaker than RFC 066's position on source digests**, where `--against-registry`
compares the recorded package digest against the registry's own `cksum` without rebuilding it.
RFC 069 §6 already named this RFC as inheriting that debt — *"this RFC's own claim is
unasserted by a gate … the implementation RFC inherits the obligation"* — and this section is
the inheritance, not its discharge.

## 3. The slices, and why two of them may not land early

**S1 — the twice-named toolchain.** §4. Buildable today, because the workflow it reads exists today.

**S2 — the block's format.** Item 4's decision expressed as a marker constant and a specification of
the fields: target triple, exact `rustc` version, build image by digest, binary SHA-256.

**S3 — the three tracked-bytes assertions** of §2.1, plus the reader's rebuild command in
`docs/src/verification.md` asserted as a fenced copy of an `xtask` constant, exactly as
`check_identity_reader_commands_documented` does for RFC 068 S1's two commands.

**S2 and S3 land with the first release that distributes a binary, and not one slice before it.** A
shape check for a block that no release carries examines nothing, and a check that examines nothing
reports a clean result it has not earned. This project shipped two such checks in `0.27.0`; the
remedy its own tests now record is to count what was examined before asserting it is clean
(`xtask/src/checks/doc_currency.rs`, the `the_real_current_facing_tree_has_no_malformed_table`
comment). Building S3 against an empty set would reintroduce that defect deliberately.

**This does not reorder §4.** Item 4 still precedes item 3 — a place must exist before a gate can
read it. What this section adds is that both wait on the channel, which §4 could not say because
when it was written the channel was blocked by a measurement rather than by a decision.

## 4. S1 — the one assertion that is not vacuous today, and its cost

**The hazard.** `.github/workflows/reproducibility.yml` names the toolchain **twice**: implicitly by
the image digest, and explicitly by `RUSTUP_TOOLCHAIN=1.100.1`, which is present because
`rust-toolchain.toml` is still read inside the container. Bump the image and not the variable and
rustup syncs a different toolchain from the network *inside* the container. The run still succeeds,
still prints a digest, and the recipe is no longer pinned by the image at all — pinned in
appearance, unpinned in fact. Recorded as prose at
`rfcs/handoffs/post-0.30.2-scope/scope-and-decision-points.md` §13.6.1.

**What would assert it.** A tracked constant naming the `rustc` version the pinned image reports,
and a check that the workflow's `RUSTUP_TOOLCHAIN` value equals it. Roughly ten lines, reading
tracked bytes only, with no container and no network.

**The cost, stated because it is not obviously worth paying.** Its only reader is whoever edits a
dispatch-only workflow, and **Consequence 1 ranks that below anything a user can meet by typing a
command**. The workflow already prints `ctr-rustc`, so a dispatcher who looks will see the real
version — P3's objection being that looking is a person remembering, which is the whole of the case
for building it.

**Recommendation: build S1, decline nothing else yet.** It is the only part of item 3 that asserts
something real before a channel exists, and without it §13.6.1 stays prose — which Consequence 2
calls the documentation analogue of `#[allow(dead_code)]`.

## 5. What this obliges of other documents

- **`docs/src/verification.md`** gains one paragraph beside the anchor paragraph at `:212-221`,
  where the uncompressed-tar comparison is already explained to a reader, plus the Release page
  pointer §1.2 promised. Under S3 its rebuild command is a fenced copy of an `xtask` constant.
- **`rfcs/deferral-register.md`** D1's remaining item shrinks to the channel decision alone once S2
  and S3 land. The row is not retired then either: a channel still would not exist.
- **`rfcs/destination-sequence.md`** Phase V's `**RFCs.**` field is **not** changed by this RFC.
  §5.1 is the reason.

### 5.1 A consequence checked now rather than discovered at a release cut

`governing_scoping_findings` examines only `rfcs/done/`, and its real-tree test pins the examined
count at exactly **6**, naming RFCs 054, 058, 064, 066, 067 and 068. Any RFC reaching `done/` with
both the sequence file's path *and* a phase numeral in its `Governing scoping` field takes that to
seven and fails the suite — which the test's own comment says is deliberate: *"the pin moving with
the tree is the point"*.

**RFC 070's field names RFC 069 §4, not a phase, and that is the honest field rather than an
avoidance.** Items 3 and 4 are *preconditions of* Phase V, not Phase V's own work, which is the
channel. So the pin does not move. Recorded here so that a later editor does not "correct" the field
into naming Phase V and discover the coupling from a red suite at a release cut.

## 6. Risks

**The channel may never be entered.** Then S2 and S3 are never built. §0 states why that is the
correct outcome; the cost paid is one document.

**The pinned image digest is a maintenance obligation, and RFC 069 §6 required it to carry a
trigger of the owner's three kinds rather than be left to be noticed.** Named here:
**`event:`** the recorded `rustc` version stops being the one this project builds releases with.
Deliberately not a clock — RFC 068 §0.1 records that a time-based watch would assert exactly what
RFC 066 §2.6 declines to assert. This row is owed to `rfcs/deferral-register.md` **if and when S1
lands**, and not before, because until then there is no constant for it to control.

**A reader holding only the binary cannot find the digest without fetching the source.** Accepted in
§1.2, mitigated in §5, and the alternative was rejected for a reason §1.1 states.

**S1 could be the last of its kind, or the first of many.** If the project never distributes
binaries, S1 guards a workflow nobody dispatches. That is the strongest argument against it and it
is not answered here, because answering it requires the channel decision.

## 7. The owner's decisions — 2026-12-14

1. **§1's decision on item 4 is authorized.** The recorded binary digest lives in the released
   `CHANGELOG.md` entry, on §1's anchor argument. The format is fixed and any future channel
   inherits it; the cost accepted is §1.2's — a reader holding only the binary must fetch the
   source tarball to find the digest, and §5 mitigates that with a pointer rather than a copy.
2. **S1 is authorized on its own**, with §4's cost on the record rather than hidden: its only reader
   is whoever edits a dispatch-only workflow, which Consequence 1 ranks below anything a user can
   meet by typing a command. It is authorized because it is the only part of item 3 that asserts
   something real before a channel exists, and because the alternative leaves §13.6.1 as prose.
3. **S2 and S3 are not authorized.** They stay gated on the channel decision, which remains D1's and
   the owner's. §3 states why they may not land before the release that would need them.

### 7.1 What S1's authorization does not settle

**S1 does not verify the image's contents, and must not be described as though it does.** No step in
`cargo xtask check` runs a container. What the constant buys is that the toolchain is named in
**three** tracked places where it was named in two — the image digest, `RUSTUP_TOOLCHAIN`, and the
constant — and nothing relates the first to a version until the constant exists. The assertion is
therefore *agreement between tracked sites*, and its guarantee is exact: **no single-site edit can
pass.** An editor who changes all three to a consistent wrong set defeats it, which is the residue
RFC 000 condition (4) places in the architect's recorded review rather than in a mechanism.
