# RFC 066 - An Artifact A Stranger Can Check

**Status.** Implemented (v0.30.0). Amendment 1 was made while Accepted, under RFC 000's in-place-amendment rule.

**Design approval.** Project owner authorized this scope and its slices on 2026-12-10
("Yes. Authorized."); the architect froze the design on the measurements in §7, two of which
changed it.

**Author tier.** `architect`.

**Governing scoping.** RFC 047 property **C** — *"The **published artifact is the reviewed
deliverable**, and the identity anchor covers what users receive, not only what this project
archives"* — the **one property of seven that is unmet**, and the only one held by no mechanism at
all. Scoped and measured in `rfcs/handoffs/post-0.29.1-scope/scope-and-decision-points.md`, whose
§8 decisions 1, 2, 4 and 5 this RFC implements: both anchors rather than one (decision 4), and the
package fix shipping now rather than waiting (decision 5). `rfcs/destination-sequence.md`'s
**Phase IV** moves to `scheduled` naming this RFC in the commit that accepts it; **Phase VI stays
`deferred`** — §2 of this RFC is one instance of it and not the phase.

**Numbering.** This RFC's **S1** is the scope document's slice S4; its **S2** is that document's
S5. The scope document's S1, S2 and S3 — the door's version flag, the `ROADMAP.md` correction and
RFC 053's third amendment — need no design and are specified in the implementation handoff.

## 0.1 Amendment 1 — §5 item 6 cannot run at implementation time, and §7.1 is why

**Made 2026-12-10, while Accepted, under RFC 000's in-place-amendment rule**, on architect review
161 §4. The slices stand; one proof's **placement** does not.

**This amendment is not named in the Status line, and must be when this RFC moves to `rfcs/done/`.**
`doc_currency.rs`'s `parse_design_freeze` requires an Accepted RFC's status to be exactly
`Accepted (design frozen YYYY-MM-DD)`, so naming it here fails `doc-currency`; but
`check_done_rfc_amendments_are_named_by_status` requires every `0.N Amendment` heading in a `done/`
RFC to be named by its Status line. The two gates pull in opposite directions across the folder
boundary, exactly as RFC 065's Amendment 1 recorded, and nothing else would remind the cut of it.

**The defect.** §5 item 6 requires building `loeres-cli`'s `.crate` and running `cargo test` inside
the extraction. **§7.1 of this same RFC measures that a dependent crate cannot be packaged at an
unpublished workspace version** — five of six exit `101`. So item 6 was unsatisfiable on the day it
was written, by this RFC's own measurement, three sections away. The architect wrote both.

**What the implementation did, and that it was right.** It attempted the real packaging, reported
the real exit `101`, reconstructed the packaged file set by copying the 19-path listing into an
empty directory with one hand-edited manifest, ran `cargo test` there — every target passing — and
**disclosed the substitution**. That is the handling review 157's N5 asked for, and the conclusion
holds: the question item 6 asks is whether the packaged tests find their inputs inside the package,
which a copy with the packaged layout answers.

**Adopted.** Item 6 **moves to the cut plan's publication step**, where it becomes the proof the
`0.29.1` cycle already ran in the other direction: once the sixth crate is published, download the
published `.crate`, verify its digest against the registry's `cksum`, extract it into its own empty
directory, and run `cargo test` there. Every test target must pass. That is the real form of the
assertion, available the moment publication makes it possible and not before.

**What this does not change.** The reconstruction is not promoted to the proof: the release's
CHANGELOG entry must describe what was actually done, or say nothing about it and let the
publication-step proof carry the claim (review 161 §3(b)).

## 1. What is wrong

**The identity story stops at an artifact no user receives.** Every release's `EVIDENCE.md` ends
*"Publication: not performed or authorized"* and digests one thing: the `git archive` of the
tracked tree. RFC 028's two digests cover that archive. Nothing in this repository records,
reproduces or asserts anything about the six `.crate` files users actually install, and until the
measurements in §7 nobody had checked whether they were reproducible at all.

**One user-facing sentence already claims more than that supports.**
`docs/src/verification.md:98-102` says the clean-extraction suite proves the gates *"against what a
consumer would actually receive, not only against the working tree."* True of a consumer who
downloads the source archive. **Not true of a consumer who runs `cargo install`**, which is the
consumer property A's stranger is. The sentence must be narrowed in the same slice that makes the
stronger claim available.

**And one artifact this project published last release cannot run its own test.** C1, recorded in
`rfcs/handoffs/release-0.29.1/cut-plan.md` §7.1 and disclosed in that release's CHANGELOG entry:
`crates/loeres-cli/tests/door_chapter.rs:25` resolves the door chapter as
`CARGO_MANIFEST_DIR/../../docs/src/cli.md`, which in an extracted package points two levels above
the package root. Measured on the published bytes: `cargo test --test door_chapter` inside the
extracted `loeres-cli-0.29.1.crate` exits **101**, `0 passed; 2 failed`.

**The disclosure is now the problem.** For a patch release already reviewed twice it was the right
call. Carried a second release, prose that says "this does not work" becomes the documentation
analogue of `#[allow(dead_code)]` —
`rfcs/handoffs/post-0.28.0-carry-forward/philosophy-test.md` §1 consequence 2 is this project's own
statement of that, and the owner's rule is remove rather than suppress.

## 2. S1 — record what users receive, with both anchors, and let a stranger re-derive them

### 2.1 What is recorded, and why two values

Per publishable crate (`PUBLISHED_CRATES`, `xtask/src/checks/published_metadata.rs:113-120`), two
digests:

- **Package SHA-256** — of the `.crate` file. This is the value a user's own `cargo` verifies
  against the registry's `cksum`, so it is the one that matters when the question is *"is the file
  I downloaded the file you published?"*. It is **reproducible only with the stated cargo version**
  (§7.2).
- **Content SHA-256** — of the manifest `sha256  path` over every file in the extracted package,
  sorted bytewise with the `<name>-<version>/` root prefix stripped. This is the
  **cross-environment identity**: it answers *"is the content you published the content in the
  tag?"* and §7.3 measured it equal across two cargo versions whose `.crate` bytes differ.

That is exactly RFC 028's distinction one level out — *"the uncompressed tar SHA-256 is the
cross-environment identity … the archive SHA-256 identifies this build's bytes"* — and it is why
decision 4's answer is **both**: one anchor alone either fails a reader who changed toolchain or
fails a reader holding a downloaded file.

### 2.2 `cargo xtask published-identity`, and why it is not a gate

A new subcommand. For each crate in `PUBLISHED_CRATES`, in that order: run
`cargo package -p <crate> --no-verify`, compute both digests, print one row. With `--check`, compare
every value against the block recorded for the workspace version and **exit non-zero on any
mismatch**.

**It is not in `cargo xtask check` and must not be.** Two reasons, both measured:

1. **It cannot run before publication at all.** §7.1: at an unpublished workspace version, only
   `loeres` packages; the other five exit **101**, because `cargo package` resolves the generated
   lockfile's `loeres = "<version>"` against the registry and that version does not exist yet.
   **So this cannot be a `release-gate` clause** — the gate runs before the tag, where five of six
   crates cannot be packaged.
2. **It needs the registry index.** `xtask` has no network dependency today and every gate is
   offline and deterministic. A subcommand a person or an auditor invokes may reach the network;
   `cargo xtask check` may not.

**It must be run from a checkout of the tag**, not from `main`: the post-release commit bumps the
workspace version to the next unpublished placeholder, where §7.1's failure recurs. The
implementation documents this and `--check` says so when packaging fails.

**This is the Phase VI shape, arriving early and small.** Phase VI's own words are *"the gates
become something a user or their auditor can run against the artifact they received"*. One command,
runnable by anyone against the tag, that re-derives the identity of every artifact the project
published — without trusting us, and without us running anything for them.

### 2.3 Where the values live: the release's own CHANGELOG entry

A `**Published artifact identity.**` block in the released version's `CHANGELOG.md` entry, written
by the post-release commit — the commit that already edits that entry's status line to *"published
to crates.io"*, so no new occasion is created. Six rows, two digests each, and **the cargo version
that produced the package digests**, named in the block.

**Why there and not in a current-facing document.** A release's artifact digests are a fact about
that release, not a fact about the tree, so they belong in the one file this project never
rewrites. A table in `docs/src/verification.md` would have to be updated every release and would be
the hand-maintained copy RFC 048 deleted from seven documents. `CHANGELOG.md` entries are
historical and append-only, so the block cannot rot.

**Known limit, stated rather than left to be found:** the release page is rendered from the entry
*before* publication, so a page already published will not carry its own block. The page keeps the
archive anchor RFC 056 put there; `docs/src/verification.md` points a reader at `CHANGELOG.md` for
the package digests. Mutating an already-published release page is deliberately not in scope.

### 2.4 What `doc-currency` asserts, offline

For the **newest published version** only, derived as `newest_published_version` already derives it
from `CHANGELOG.md` (`xtask/src/checks/doc_currency.rs:2004`):

1. that entry carries exactly one `**Published artifact identity.**` block;
2. the block names **exactly** the `PUBLISHED_CRATES` set, in both directions;
3. every digest is 64 lowercase hex characters;
4. the block names a cargo version.

It does **not** verify a digest's value. That requires packaging, which requires the registry;
`published-identity --check` is where value verification lives, and §5 requires it to be run and
recorded at the cut. An assertion that silently could not check what its name says is the class
`0.29.0` spent a release removing.

### 2.5 The sentence that must be narrowed

`docs/src/verification.md:98-102` loses *"what a consumer would actually receive"* and says what is
true: the clean extraction proves the gates against **the source archive** a consumer may download.
The new paragraph then states what covers the installed artifact, with the two digests' different
jobs and the command that re-derives them.

### 2.6 Explicit non-claims

- **No claim that the registry's copy matches.** This project asserts that the tag reproduces the
  artifacts it published. Whether crates.io still serves those bytes is the registry's to answer,
  and a reader compares our recorded value against the `cksum` the index serves.
- **No network in any gate.** Unchanged.
- **No publication machinery.** `docs/src/development.md:240-242` stands: no workflow in this
  repository publishes.

## 3. S2 — every test in a published crate runs from the package

### 3.1 The transitivity that makes this a removal rather than an addition

Three facts, each asserted where it can be:

1. **binary == fixture** — asserted by `crates/loeres-cli/tests/door_chapter.rs`, reading a fixture
   pair that is *inside the package*. Runs from a clone, from the source archive, and from the
   `.crate`.
2. **chapter == fixture** — asserted by `doc-currency`, byte for byte, against the same two files.
   Repository-only, which is where a claim about a document belongs.
3. **§7 names exactly the bound traits** — asserted by `doc-currency` against a new `contract`
   constant, in both directions, as today.

(1) and (2) give **chapter == binary**, which is what RFC 065 S1 asserts today in one test that
cannot run from the package. So the chapter-reading test is not duplicated and then excluded: it is
**replaced**, and nothing is left behind to disclaim. Under the owner's rule that is removal.

### 3.2 The fixture pair is the source; the chapter is the asserted copy

`crates/loeres-cli/tests/door/problem.toml` and `crates/loeres-cli/tests/door/expected-stdout.txt`.
The chapter's `## 2` TOML fence and `## 3` text fence must equal them byte for byte.

**This amends RFC 065 §2's mechanism, and says so.** That RFC's design was *"the chapter is the
fixture"*, narrowed by its own Amendment 1 to *"S1 introduces no new copy"*. S2 **does** introduce
one copy, and pays for it with an assertion rather than a convention: the copy is byte-compared by
a gate in both directions, so drift fails closed in the repository while the binary's own assertion
travels with the artifact. The P4 trade is stated plainly — one gate-bound copy buys an assertion
that runs where the user is.

**The idiom is this project's own, not an invention.** `docs/src/effectiveness.md` already carries
`<!-- example-output: cluster-counted-work -->` and `bench-baseline` already checks that block's
rows against a pinned table. A chapter fence checked against a real fixture is the same mechanism
in the same book.

### 3.3 §7's set assertion moves, through a twelfth `contract` constant

`TRAITS_SECTION_7_MUST_NAME` (`crates/loeres-cli/tests/door_chapter.rs:157-162`) cannot be read
from `xtask`: a crate's `tests/` is not importable. It becomes
`loeres_cli::contract::DOOR_EXIT_TRAITS`, which is what `contract` exists for — *"the eleven
constants this repository's own `xtask` gate uses to check the book against the code"* becomes
twelve.

Both directions survive the move:

- **the compiler direction** stays in the crate, as the existing `where`-bound function, now
  bounding exactly `DOOR_EXIT_TRAITS`' namesakes;
- **the chapter direction** moves to `doc-currency`, which scans §7 for `loeres::`-prefixed
  identifiers and compares the set against `DOOR_EXIT_TRAITS`.

This also puts all **five** door document checks in one module, beside `door_install_findings`,
`door_config_defaults_findings`, `door_exit_status_findings` and `door_grammar_findings`.

**The hand-maintained residual is unchanged, neither better nor worse.** An editor who changes both
§7 and the constant still passes; `xtask/src/checks/check_rfcs.rs:187`'s own doc comment says
nothing readable from tracked bytes can catch that, and RFC 000 condition (4) places it in the
architect's recorded review.

**The probe-B residual is also unchanged and still not fixed**: the scan matches `loeres::`-prefixed
names, so an unprefixed trait name in §7 stays invisible. `rfcs/handoffs/release-0.29.1/cut-plan.md`
§7.3's reasons hold and this RFC does not reopen them.

### 3.4 The class, not the instance

A new `published-metadata` clause: **no file under a publishable crate's `tests/` may resolve a path
outside its own package root.** Concretely, no `CARGO_MANIFEST_DIR` join whose literal contains
`..`. C1 was the first instance of this class in this project's history — measured at the
`0.29.1` cut, where `door_chapter.rs` was the only such file — and a release that fixes the
instance without closing the class invites the next one.

### 3.5 Mechanisms rejected, with the measurement that rejected each

- **`include` the chapter from the crate.** **Measured impossible, and silently so**: with
  `include = [..., "../../docs/src/cli.md"]`, `cargo package --list` returns **real exit 0, no
  warning on stderr, and the same 17 paths**. A fix of this shape would look like it worked.
- **Skip the test when the chapter is absent.** The vacuous-pass class this project spent three
  releases removing; it converts a visible failure into an invisible one.
- **`exclude` the chapter test from the package.** Leaves a published `tests/` missing the test the
  release notes describe, keeps a package-level exclusion list as carried state, and — once (1) and
  (2) of §3.1 hold — leaves a second test asserting by a longer route what the first already
  asserts, which the owner's rule says to remove rather than keep.
- **A symlink from `docs/src/cli.md` into the crate.** Not measured, and not adopted: a checkout
  with `core.symlinks=false` turns the book's chapter into a text file containing a path, which
  breaks the book and the test together on a platform no gate here exercises.
- **Copy the chapter into the crate.** A copy with no assertion is the convention RFC 065's
  Amendment 1 had already narrowed once.

## 4. Non-goals

- **Phase V, the channel.** `rfcs/destination-sequence.md:85-86`: Phase IV gates every real
  channel, so the channel waits for it to land, not for this RFC to be written.
- **Phase VI in full.** §2 is one instance. Property C reaches *"the user can verify what they
  received"*, not *"the user can run our conformance corpus against it"*.
- **No kernel change.** Not one line under `crates/*/src` that alters a solve.
- **No new published library API** beyond `DOOR_EXIT_TRAITS`, and no change to
  `loeres_cli::run()`'s signature.
- **No new dependency**, and no network in any gate.
- **No change to RFC 028's archive anchors**, which keep their meaning and their place.

## 5. Proofs required of the implementation

1. **`published-identity` reproduces `0.29.1`.** Run from a checkout of the `0.29.1` tag, it must
   print the six package digests in §7.4's table and exit `0`; `--check` against that release's
   recorded block must exit `0`. Reproducing a release that is already published is the only way to
   prove the command before a new one exists.
2. **`--check` must be proved able to fail.** Mutate one recorded digit, assert the mutation applied
   (`git status --short` and a `grep -c` of the mutated token), then show a **real** non-zero exit
   naming the crate and both values. A digest table that cannot fail is the vacuous class, and a
   table of correct values is when that is hardest to see.
3. **The `doc-currency` block assertions must each be proved to fire**, separately: a missing block,
   a block naming five crates, a block naming a seventh, a 63-character digest, an uppercase digest,
   and a block with no cargo version. Six mutations, six real exit `1`s, each quoting its own
   finding.
4. **The chapter/fixture equality must be proved to fire in both directions** — a byte changed in
   the chapter, and a byte changed in the fixture — and **on more than one line**, since RFC 063
   A2.4 records a detector that fired correctly with the wrong scope.
5. **The §7 set assertion must still fire in both directions after the move**: a trait named in §7
   but absent from `DOOR_EXIT_TRAITS`, and the reverse. A green suite after a move proves nothing
   about what the move preserved.
6. **The published package must be shown to pass.** Build `loeres-cli`'s `.crate` from the tree,
   extract it into its own empty directory, and run `cargo test` there: **every** test target must
   pass, and the run must be shown — this is the assertion C1 failed and the one a user will make.
7. **§3.4's clause must fire** on a constructed `tests/` file joining `CARGO_MANIFEST_DIR` with
   `..`, and must not fire on the tree as it stands after S2.
8. `cargo xtask check` passes; `cargo xtask release-gate --intended-tag <version>` passes in every
   slice.

## 6. Where this RFC may be wrong

- **`published-identity` may not be reproducible on another machine.** Every figure in §7 came from
  one host, one cargo version, one day. §2.1's two-anchor design exists because of that, and §2.6
  states what is not claimed — but if the package digest turns out to depend on something beyond the
  cargo version, the first release to notice should narrow §2.1's claim rather than drop the value.
- **The content digest's definition is this RFC's own.** It is not a format any tool else produces,
  so a reader can only re-derive it with our command or by following §2.1's sentence. A standard
  format would be better; none covers a `.crate`'s extracted content, and inventing a richer one
  would be machinery ahead of a consumer.
- **Moving §7's assertion may lose something the move's author cannot see.** §5 item 5 exists for
  that reason and requires the firing proof after the move, not before.
- **`DOOR_EXIT_TRAITS` widens a surface `0.29.0` deliberately narrowed.** It is a `&[&str]` of four
  names in the module whose stated job is to be read by this repository's gate, so the widening is
  in the direction that module exists for — but it is a widening, and a later slice that finds a way
  to assert §7 without it should take it.

## 7. Measurements taken before the freeze

Taken on 2026-12-10 against `ea0b6eb` and the `0.29.1` tag. **Two of them changed this design**,
which is why they are recorded before the slices rather than after.

**7.1 — `cargo package` cannot build five of six crates before publication.** At the unpublished
workspace version `0.29.2`: `loeres` exits **0**; `loeres-backend-static` and `loeres-cli` exit
**101**, *"candidate versions found which didn't match: 0.29.1, 0.29.0, 0.28.0"*, `location
searched: crates.io index`. With and without `--offline`. **This moved S1 out of `release-gate`
entirely**, which is where the scope document had put it.

**7.2 — the package digest depends on the cargo version.** `cargo package -p loeres` at the
`0.29.1` tag gives `b871daf8…` under cargo 1.100.1 and
`3a0ceae61ea3b841cdad93ce33b89220e639b81924cb38f2523802f9345cb7aa` under cargo 1.85.0. Same 26
files, same 197.2 KiB uncompressed.

**7.3 — but the content is identical, and so is a digest over it.** The two `.crate` files were
extracted and compared: `diff -rq` exits **0**, every file byte-identical; the only difference is
the tar mtime field, stamped `2006-07-24` by one cargo and the epoch by the other. The manifest
digest of §2.1 is **`421d9d04d41a1c431328a4c21754483c324ddcb8c7fe36e6ef5202444b7ffeda` for both**.
**This is why decision 4's answer is both anchors rather than the bytes alone.**

**7.4 — the six artifacts of `0.29.1` are reproducible from the tag.** Each `.crate` built with
`cargo package --no-verify` in a detached worktree at the tag, digested, and compared against the
`cksum` the registry index serves for `0.29.1`. **Six of six matched at full length:**

| crate | package SHA-256 |
|---|---|
| `loeres` | `b871daf817773b1e7efd090f5d730060207ee22933528ac54c6e4b59f78f5a2c` |
| `loeres-backend-static` | `18c5f1a8e942e42647d9d55990e12b8cf928629c00e9ddce5798191a6332754c` |
| `loeres-backend-std` | `976b18eeb52d0300b756364f000b963fe1eb2b7db6c14c89fb62af277c92e619` |
| `loeres-device` | `77b5f8b918d5761273d0fec753caad2535059497bc5067117d22c3a857d04257` |
| `loeres-cluster` | `cc82eb742cd1c0c266827ae7e80b61c95b8a18c000d5433ddd4edad0afec8955` |
| `loeres-cli` | `a9c35f06de97bdeabe2e8910802925ebce90b5fab41245a7f6b83cc69983655c` |

**7.5 — `include` cannot reach outside the package root, and does not say so.** §3.5, first item.

**7.6 — C1 re-measured.** `cargo package -p loeres-cli --list --offline --allow-dirty` returns 17
paths, including `tests/door_chapter.rs` and `tests/exit_statuses.rs`, and **no `docs/` entry**.
`exit_statuses.rs` reads no path outside the package, so it is `door_chapter.rs` alone that fails.

## 8. Decision points, settled by acceptance

1. **Both anchors, not one** — the owner's decision 4, and §7.3 is the measurement that makes it
   cheap: two values per crate, twelve per release, one of them provably toolchain-independent.
2. **The values live in the released CHANGELOG entry**, not in a current-facing document. §2.3.
   The architect records that this was not in the scope document, which said "a tracked document",
   and that §7.1's finding is what forced the choice.
3. **`published-identity` is a subcommand, not a gate.** §2.2, on §7.1 and on the no-network rule.
4. **The chapter becomes the asserted copy and the fixture the source**, amending RFC 065 §2's
   mechanism in the open rather than quietly. §3.2.
5. **§7's set assertion moves to `doc-currency` through `contract`** rather than staying in a test
   that cannot run from the package. §3.3.
6. **The class is closed with the instance.** §3.4.
