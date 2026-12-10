# Scope after `0.29.1` — candidates, the philosophy test, and decision points

**Status.** Architect scope, 2026-12-10. **Authorized by the owner on 2026-12-10** — *"Yes.
Authorized."* — on §6's recommended five slices as `0.30.0`, with §8's decisions 2 through 5 as
recommended there. The analysis below is the record as written and is unedited; §8's closing
sentence, *"No work starts until the owner authorizes"*, has been satisfied rather than removed.
RFC 066 is the design for the two slices that needed one.

**Line citations this cycle's own work has since moved.** Authorized on 2026-12-10, the acceptance
of RFC 066 edited `rfcs/destination-sequence.md` — Phase IV to `scheduled`, and the closing
cost estimate narrowed because §3.2 below falsified it. So the three citations to that file's
**line numbers** read correctly at `1e21661`, where this document was written, and no longer do:
`:79-104` for the phases carrying property C, and `:106-107` for the *"expensive half"* sentence at
§3.2 and §4. `:85-86`, the channel sentence, is unmoved. The body is left unedited as the record of
what was measured and recommended; this note is here so a reader following a number is not sent to
the wrong place.

**Why this directory is not named for a version.** The release's number is the *output* of
decision 1 below, so naming the directory `release-0.30.0` would presuppose the answer. Precedent
for a neutral directory: `rfcs/handoffs/post-0.28.0-carry-forward/`. When the owner authorizes, the
cut plan goes in a directory named for the version that follows.

## 0. The instruction, and the one way it could have been answered wrongly

The owner's words: *"Scope 0.30 carefully with my fundamental philosophy kept in mind."*

Two halves, and the second is a trap worth naming before it is walked into. **`0.30` is a version
class, and under `docs/src/development.md:376-380` the class is an output of the scope, never an
input**: *fixes a defect, or only measures or documents* → the patch already on `main`; *adds
functionality a caller can call* → a minor. `rfcs/handoffs/post-0.28.0-carry-forward/philosophy-test.md`
§8 had to correct exactly this once already — *"The version follows from Item A, not from the number
of items"* — so choosing work in order to reach a number is the one failure this instruction invites.

**Provenance, disclosed so the owner can discount it.** Candidate 1 (§3.1) is the only candidate
here that earns a minor, and I found it *after* noticing the version question, while measuring the
user-facing side of property C. It is a real, measured gap in the published product and it belongs
to the same theme as candidates 2 and 3 — but the owner should know the order in which I looked, and
§5 states the honest number if candidate 1 is declined rather than padding the scope to reach `0.30`.

**Method.** The pile was enumerated and measured first; the philosophy test (§4) was applied to what
the measurements found; the order came out of the test. Every claim below carries the search or the
command that produced it. Where a claim is about whether a gate fires, the gate was run.

## 1. What is closed, and what is queued — measured

**The post-`0.28.0` carry-forward pile is closed.** All five of its items shipped in `0.29.0`
(`CHANGELOG.md:51-100`): item A as `loeres_cli::run()` plus `loeres_cli::contract`, item B as the
lead-sentence check and the `README.md` door check, item C as RFC 053's three state definitions,
item E as the derived §6 — and item D resolved with no edit, as §5 of that file predicted it would
if A1 were taken.

**Nothing is queued.** Measured with `ls -1 <dir> | wc -l`:

| directory | entries |
|---|---|
| `rfcs/proposed/` | **0** |
| `rfcs/accepted/` | 1 — `047-the-state-worth-aiming-at.md`, the destination itself |
| `rfcs/archive/` | **0** |
| `rfcs/done/` | 65 |

So this scope is not a continuation of anything. It is a choice, and §4 is how the choice was made.

## 2. The measured state of all seven properties

Re-measured against the tree at `ea0b6eb`, not copied from
`rfcs/handoffs/release-0.29.1/scope-and-decision-points.md` §2. Table source:
`rfcs/accepted/047-the-state-worth-aiming-at.md:167-173`. Every cited line was re-read.

| | property | measured | evidence |
| --- | --- | --- | --- |
| **A** | stranger solves their own problem, no Rust, no clone | **met**, for the stated subset | Phase III `shipped`; `cargo install loeres-cli` verified against the chapter on the published bytes during the `0.29.1` cut |
| **B** | every claim a user can read is asserted by a gate | **5 of 5** | the fifth, the printed output, closed by `crates/loeres-cli/tests/door_chapter.rs` in `0.29.1` |
| **C** | published artifact is the reviewed deliverable; the anchor covers what users receive | **unmet** | `EVIDENCE.md` of every release ends *"Publication: not performed or authorized"* and digests the `git archive` only; Phase IV carries `**RFCs.** —` |
| **D** | scope in the user's vocabulary, refusal first-class | **met** | `xtask/src/checks/refusal_vocabulary.rs:8` — *"RFC 047 Property D names three cases"* — plus `door_exit_status_findings` (`xtask/src/checks/doc_currency.rs:862`) |
| **E** | graduating costs a translation, not a rewrite | **met** | RFC 047 §3.1; `door_grammar_findings` (`xtask/src/checks/conformance/spec_keys.rs:241`); §7 of the chapter asserted both ways since `0.29.1` |
| **F** | the device path's guarantees survive the front door | **met** | `xtask/src/checks/zero_bleed.rs:1` — *"assert no forbidden internal crate dependency edge exists"* — plus the `no-std` gate |
| **G** | the destination's own claims are subject to B | **substantially met** | `xtask/src/checks/doc_currency.rs`; §3.4 below is a claim class it does not reach |

**One property of seven is unmet, and it is C.** That is not a new observation — `rfcs/destination-sequence.md:79-104`
assigns C to Phases IV and VI, both `deferred` — but it is the fact that decides §4, because every
other property is held by a mechanism and C is held by nothing at all.

## 3. What is open — eight candidates, each measured

### 3.1 Candidate 1 — the published binary cannot say what it is

**Measured.** `crates/loeres-cli/src/cli.rs:30-37` builds the command with one required positional
argument and nothing else: no `.version(...)` call, and `Cargo.toml:63` pins `clap` at
`default-features = false, features = ["std", "help", "usage", "error-context"]` — the `version`
feature is absent. Against the debug binary:

| command | real exit | first line |
|---|---|---|
| `loeres --version` | **2** | `error: unexpected argument '--version' found` |
| `loeres -V` | **2** | `error: unexpected argument '-V' found` |
| `loeres --help` | 0 | the `ABOUT` string |

Both failures print a second line: `tip: to pass '--version' as a value, use '-- --version'` — which,
followed, makes the door look for a **file named `--version`**.

**Exit `2` is correct, and that was checked rather than assumed.** `docs/src/cli.md:112` documents
`2` as *"usage — the command line itself was wrong, or `FILE` names no file"*, decided by *"the
argument parser"*. There is no status defect here. What there is, is a published command-line tool
that cannot answer the second question every user of one asks.

**It is an unconsidered omission, not a decided one.** Searched: `--version` appears **zero** times
in `rfcs/done/064-a-door-a-stranger-can-open.md`, **zero** times in
`rfcs/done/065-what-the-door-prints-and-where-it-leads.md`, and **zero** times in
`docs/src/cli.md` — including its §6, *"What this door does not do"* (`docs/src/cli.md:121-130`),
which is the section whose whole job is to list the door's absences and lists three others.

**Why it belongs to this theme rather than being a loose feature.** Property C is *"the published
artifact is the reviewed deliverable, and the identity anchor covers what users receive"*. A user
holding the artifact cannot ask it which release it is. That is the user-side half of the same
property candidate 2 addresses from the project's side, and it is the cheapest instance of it.

**Property B does not regress, by construction.** A printed version is a new claim a user can read,
so B requires a gate. `env!("CARGO_PKG_VERSION")` makes the claim structurally identical to the
workspace version rather than a copy of it, so there is nothing for a gate to catch — which is P4's
"the right mechanism" rather than a resembling one. An assertion in
`crates/loeres-cli/tests/exit_statuses.rs` that the printed string equals `CARGO_PKG_VERSION` is a
few lines and keeps the chapter's new sentence honest.

**Cost.** One line in `Cargo.toml` (the `version` feature), one builder call, one chapter sentence,
one test. **Two costs to verify during implementation, not assumed away:** the supply-chain gate
asserts a measured dependency count (`Cargo.toml:59` records *"4 crates (clap, clap_builder,
clap_lex, anstyle)"*), and `Cargo.toml:60-62` records that MSRV margin on the `clap` chain is
**zero**. A feature addition that moves either fails a gate, visibly.

### 3.2 Candidate 2 — nothing records the identity of what users receive

This is Phase IV, `deferred`, `**RFCs.** —`, and `rfcs/destination-sequence.md:106-107` calls
Phases IV and V *"the expensive half and the half with standing obligations"*.

**That estimate is too high for Phase IV, and here is the measurement.** At the `0.29.1` tag in a
detached worktree, `cargo package -p <crate> --no-verify` was run for all six publishable crates and
each `.crate` digested; each digest was compared against the `cksum` the registry index serves for
`0.29.1`. **Six of six matched at full length:**

| crate | sha256 of the `.crate`, local build == registry `cksum` |
|---|---|
| `loeres` | `b871daf817773b1e7efd090f5d730060207ee22933528ac54c6e4b59f78f5a2c` |
| `loeres-backend-static` | `18c5f1a8e942e42647d9d55990e12b8cf928629c00e9ddce5798191a6332754c` |
| `loeres-backend-std` | `976b18eeb52d0300b756364f000b963fe1eb2b7db6c14c89fb62af277c92e619` |
| `loeres-device` | `77b5f8b918d5761273d0fec753caad2535059497bc5067117d22c3a857d04257` |
| `loeres-cluster` | `cc82eb742cd1c0c266827ae7e80b61c95b8a18c000d5433ddd4edad0afec8955` |
| `loeres-cli` | `a9c35f06de97bdeabe2e8910802925ebce90b5fab41245a7f6b83cc69983655c` |

**So the artifacts users install are reproducible from the tag.** Nothing in this repository says so,
records the figures, or asserts them.

**The reproducibility has a stated boundary, measured in the same sitting.** `cargo +1.85.0 package
-p loeres` produced `3a0ceae61ea3b841cdad93ce33b89220e639b81924cb38f2523802f9345cb7aa` — a different
`.crate`. The two were extracted and compared: `diff -rq` over the two trees exits **0**, every file
byte-identical; the only difference is the tar mtime field, which cargo 1.100.1 stamps `2006-07-24`
and cargo 1.85.0 stamps the epoch. **The content is environment-independent; the bytes are
cargo-version-dependent.** That is RFC 028's own distinction one level out — *"the uncompressed tar
SHA-256 is the cross-environment identity … the archive SHA-256 identifies this build's bytes"* —
and it means a `.crate` anchor must state the cargo version or anchor the content, not the bytes.

**Two facts that bound the design cheaply.** First, `xtask` has **no network dependency** — its
`[dependencies]` are the six workspace crates plus `serde` and `toml`, and `newest_published_version`
(`xtask/src/checks/doc_currency.rs:2004`) derives publication state from `CHANGELOG.md` alone. A gate
here cannot and must not query the registry. Second, `xtask/src/checks/published_metadata.rs:552`
already runs `cargo package -p <name> --list --offline --allow-dirty` once per publishable crate, so
the machinery to reach the package is in place and the increment is building it rather than listing it.

**Reach.** A cautious integrator, and an auditor. **This is the only candidate on the pile where P2
is engaged at all**: it is the project's supply-chain identity story, and today that story stops at
an artifact no user receives.

### 3.3 Candidate 3 — the published `loeres-cli` package cannot run its own test

Recorded as C1 in `rfcs/handoffs/release-0.29.1/cut-plan.md` §7.1, disclosed in the `0.29.1`
CHANGELOG entry, and measured on the shipped bytes during that cut: the downloaded
`loeres-cli-0.29.1.crate` matched the registry `cksum`, carried no `docs/`, and
`cargo test --test door_chapter` inside it exited **101**, `0 passed; 2 failed`, both panicking at
`tests/door_chapter.rs:31` on the absent chapter.

**Re-measured today, unchanged:** `cargo package -p loeres-cli --list --offline --allow-dirty` returns
17 paths including `tests/door_chapter.rs` and `tests/exit_statuses.rs`, with no `docs/` entry.

**One candidate mechanism is now measured impossible, and silently so.** Adding
`include = [..., "../../docs/src/cli.md"]` to `crates/loeres-cli/Cargo.toml` and re-listing gives
**real exit 0, no warning on stderr, and the same 17 paths** — the out-of-root entry is ignored
without complaint. Anyone "fixing" C1 that way and checking only that the build still passes would
ship a vacuous fix. The remaining mechanisms — a gate-bound fixture pair inside the crate, or
excluding the test from the package — trade differently against RFC 065 §2's single-source design,
and choosing between them is the RFC's work, not this document's.

**P1 bears on the disclosure, not only on the defect.** By this project's own reading
(`rfcs/handoffs/post-0.28.0-carry-forward/philosophy-test.md` §1 consequence 2), prose that says
"this does not work" is the documentation analogue of `#[allow(dead_code)]`. The `0.29.1` entry's
disclosure was the right call for a patch release that had already been reviewed twice; carrying it
a second release is where it starts to be suppression.

### 3.4 Candidate 4 — `ROADMAP.md` states an open theme that shipped nine releases ago

**`ROADMAP.md:69-71`:** *"**T4, a benchmark harness, is the open theme.** The owner's fourth visitor
question, 'how effective or powerful', is the one RFC 035 §4 deferred, and it is still unanswered."*
**`ROADMAP.md:74-75`:** *"The themes still open are T4, T5 (LP) and T6's three closed items."*

**Measured against the tree:**

- `rfcs/done/037-measuring-effectiveness-and-cost.md:3` reads **Implemented (v0.22.2)**.
- `docs/src/effectiveness.md` exists, 132 lines, titled *"How Effective and How Powerful"*, opening
  *"The question a visitor brings is simple: how effective or powerful is this?"*, and is in the
  book at `docs/src/SUMMARY.md:13`.
- The harness exists: `xtask/src/checks/bench.rs` (976 lines), `bench_baseline.rs` (599),
  `throughput.rs` (379), `lp.rs` (601) — **2,555 lines** — reachable as `cargo xtask bench`,
  `bench-baseline`, `throughput`, `lp` (`xtask/src/main.rs:66-69`).
- T5's "open" is also wrong: RFC 039 S4's decision **is** recorded, at `CHANGELOG.md:1253-1254` —
  *"No dedicated LP algorithm was added, and the decision is recorded with its evidence"*.
- `ROADMAP.md` contains **zero** occurrences of `037`, `effectiveness` or `bench`. Its own cited
  authority, `docs/specs/loeres-roadmap-milestones-v1.md`, contains zero occurrences of
  `benchmark`, `effective`, `how powerful` or `unanswered`.

**This is not a fossil.** `git log -L 69,75:ROADMAP.md` shows the paragraph last rewritten at
`3a2f8ca` (2026-10-31, RFC 053's implementation), which changed *"**Earlier:** T4, a benchmark
harness"* into *"T4, a benchmark harness, **is the open theme**"* — the claim was restated as current
**24 days after** the chapter answering it shipped.

**Reach.** `ROADMAP.md` is an apex document and the first file an owner or a visitor opens to see
what is open. It currently says the project has not answered a question it answered in `0.22.2`, in
the one place that claims to say what remains.

### 3.5 Candidate 5 — a `scheduled` phase can name an RFC that does not exist

This is the item referred to the owner as N5 in `rfcs/handoffs/release-0.29.0/review-157-findings-handoff.md:100`:
*"`scheduled` now forbids 'authorized but undesigned'."* It was parked as theoretical. **It is not
theoretical, and it blocks candidate 2**, because authorizing Phase IV is what makes it live.

**The three spellings, each run against the gate** in a detached worktree, with the mutation asserted
applied before the exit status was read:

| spelling of Phase IV | `cargo xtask doc-currency` | finding |
|---|---|---|
| baseline (`deferred`, `**RFCs.** —`) | **real exit 0** | — |
| `scheduled`, `**RFCs.** —` | **real exit 1** | *"Phase IV is `scheduled` but names no RFC"* |
| `scheduled`, `**RFCs.** 028` (a `done/` RFC) | **real exit 1** | *"every RFC it names already resolves to a file in rfcs/done/; it should be `shipped`"* |
| `scheduled`, `**RFCs.** 066` (**no such file anywhere in `rfcs/`**) | **real exit 0**, zero `PHASE STATE` findings | — |

**So the only spelling of "authorized, design not yet written" that the gate accepts is naming a
number that names nothing** — a reference whose referent does not exist, which is the vacuous-claim
class this project spent `0.29.0` removing from three other places.

**And the one precedent is now illegal.** `git show 7878a0a:rfcs/destination-sequence.md` shows
Phase III marked `scheduled` with `**RFCs.** 058` — and RFC 064, the RFC that phase was actually
waiting for, did not exist at that commit (`git ls-tree -r --name-only 7878a0a rfcs/` matches no
`064`). RFC 058 was already in `rfcs/done/`. Row 3 of the table above is that exact state, and
today's gate rejects it.

**Two honest answers, with costs.** Either (a) the practice is fixed — a phase moves to `scheduled`
in the same commit that adds its RFC to `rfcs/proposed/`, so the window never exists; cost: the
authorization and the design must be scheduled together, which is slower and is what this document
would then have to do for Phase IV. Or (b) the check is strengthened — a `scheduled` phase's named
RFCs must each resolve to a file *somewhere* under `rfcs/`, not merely fail to be in `done/`; cost:
a small addition to `phase_rfc_findings`, and it makes (a) mechanical instead of remembered, which
is P3. **They are complementary, not alternatives**: (b) is what stops (a) from depending on
someone's memory.

### 3.6 Candidate 6 — the probe-B residual

`crates/loeres-cli/tests/door_chapter.rs:91` scans §7 of the chapter for the marker `"loeres::"`, so
an **unprefixed** trait name added to §7 is invisible and the suite passes; measured at exit 0 during
the `0.29.1` review cycle. Recorded in that cut plan's §7.3 with the reasons it was not fixed: every
realistic drift is covered in both directions, the CHANGELOG describes the scan as prefix-based
rather than claiming more, and a CamelCase-in-backticks scan carries false positives. **Nothing has
changed those reasons.** Carried.

### 3.7 Candidate 7 — `device-size-reference` has no runnable test target

Measured: `device-size-reference/Cargo.toml:26` declares `[lib]`, the crate's only source file is
`device-size-reference/src/lib.rs`, and there is no `[[test]]` or `[[bin]]`. It is `publish = false`,
it is not a member of the main workspace, and no gate runs a test in it
(`rfcs/handoffs/release-0.29.0/scope-and-decision-points.md` §6.5). Reach: maintainers only.

### 3.8 Candidate 8 — three cosmetic residuals

`docs/src/development.md:166` measures **87** characters inside a paragraph otherwise wrapped at
75–79. Two `doc-currency` near-misses, both mine and both the token `11` beside the word `review`,
at `rfcs/handoffs/release-0.29.1/philosophy-test.md:134` and
`rfcs/handoffs/release-0.29.1/scope-and-decision-points.md:306`; they are the standing baseline that
every `check` run is read against, so removing them changes a number the next cut compares against.
Reach: zero.

## 4. The philosophy test

The five limbs as `rfcs/handoffs/post-0.28.0-carry-forward/philosophy-test.md` §1 states them, with
its two consequences: **P5 ranks by reach**, and **P1 and P5 collide on disclaimers**.

| | candidate | limbs engaged | reach | verdict |
|---|---|---|---|---|
| **1** | the door cannot say what it is | **P5**, P4, (P3) | **a user, by one command** | **schedule — first** |
| **4** | `ROADMAP.md`'s false open-theme claim | **P5**, P1, P3, P4 | the owner and any visitor, in an apex document | **schedule — cheapest of the set** |
| **2** | no identity for what users receive | **P2**, P3, P4, P5 | an integrator or auditor; the project's one unmet property | **schedule — the theme** |
| **3** | the published package cannot run its own test | P5, P3, P4, P1 | packagers and auditors | **schedule, with 2** |
| **5** | `scheduled` may name a nonexistent RFC | P3, P4 | the architect and the owner | **schedule — blocking for 2** |
| **6** | the probe-B residual | P3, P4 | a doc editor | **do not schedule** — §3.6's reasons hold |
| **7** | `device-size-reference` has no test target | P1, P3 | maintainers | **do not schedule** |
| **8** | three cosmetic residuals | — | **nobody** | **do not schedule** |

**Per-limb notes where a verdict turns on one.**

- **Candidate 1 fails P5 hardest.** The door is the artifact property A's stranger holds. Asking it
  what it is produces an error plus a tip that would send it looking for a file named `--version`.
  P4 is engaged because the fix is structural (`env!`), not a maintained copy.
- **Candidate 4 is the only candidate that is a *false statement*.** Every other candidate is a
  missing mechanism or a missing capability. Under P5 — *"for users not to be confused or
  misunderstand"* — a false sentence in an apex document outranks an absent feature, and this one
  misleads the person steering. It is also the cheapest item on the page.
- **Candidate 2 is the only one engaging P2**, and the only one that moves a property of RFC 047
  from unmet toward met. Its cost estimate in `rfcs/destination-sequence.md:106-107` is **measured
  too high**, which is why it moves up rather than waiting for a release of its own.
- **Candidate 5's reach is low and it is still scheduled.** That is a deliberate exception to "P5
  ranks by reach", and the reason is sequencing, not importance: the moment Phase IV is authorized,
  the destination sequence has no legal honest state, and §3.5 proves the only passing spelling is a
  vacuous one. Carrying candidate 2 without candidate 5 means either a false `deferred` in the file
  the owner steers by — F21's exact class — or a gate passing on a reference to nothing.
- **Candidate 8 is last and is not scheduled at all.** Its reach is zero, and two of its three items
  are a measurement baseline whose value is in not moving.

**Candidates 2 and 3 are one theme, in the order 2 then 3.** Both are *"the artifact a user
received, checked"*; 2 says what the artifact **is**, 3 says what it can **prove about itself**.
Deciding 3's mechanism before 2 would fix how a package carries its evidence before deciding what a
package's recorded identity is — the same mistake the `0.28.0` test caught when item D was ranked
ahead of item A.

## 5. The version follows from §4, and here it is

`docs/src/development.md:376-380`, read literally:

- Candidates **4, 5, 7, 8** only measure or document, and candidates **2 and 3** live in `xtask`
  (`publish = false`), in release evidence, and in a test fixture. **None adds functionality a
  caller can call.** On those alone the release is the patch already on `main`: **`0.29.2`**.
- Candidate **1 adds a capability a user invokes**. If it ships, the release is a **minor**:
  **`0.30.0`**, bumped by that slice, in the four gated places `docs/src/development.md:382-392`
  enumerates.

**So `0.30` is reachable honestly only if candidate 1 is in scope, and I will not pad the scope to
reach a number.** If the owner declines candidate 1, the honest number is `0.29.2` and this document
says so rather than finding something to add.

**One judgment inside that, and it is the owner's.** `docs/src/development.md:378-380` says *"functionality a
caller can call"*. A new flag on the published binary is functionality a **user** invokes; no Rust
caller gains anything, since `loeres_cli::run()`'s signature does not move.

- **Reading (a) — the door is the product.** `0.29.0` set the precedent that the *door crate's*
  surface decides the class, bumping a minor to remove its library modules. Additive door behaviour
  is the same surface in the other direction, so: **minor**.
  *Cost:* someone reads `0.29.x → 0.30.0` as "something broke" — the error
  `docs/src/development.md:349` names and `:362` records as having *"caused that error once"*. Mitigated where
  that section says to look: the release's own entry.
- **Reading (b) — only library API counts.** Nothing a Rust caller can call is added, so: **patch,
  `0.29.2`**.
  *Cost:* a published binary silently gains a documented flag inside a patch, which every
  `loeres-cli = "0.29"` consumer picks up automatically and no version signal mentions. It also
  makes "caller" mean "Rust caller" in a project whose stated destination is a stranger who does not
  write Rust (property A).

**The architect recommends (a)**, because the cost of being wrong in that direction is a signal a
reader may over-read and the entry corrects, while the cost of (b) is a capability appearing without
a signal at all. **`minor` and `patch` here are semver classes, not severities.**

## 6. Scope recommendation

**Recommended: candidates 1, 4, 5, 2, 3 — in that commit order, as `0.30.0`.** The theme name the
architect proposes: *the artifact a user receives, and what it can tell them about itself.*

| | slice | touches | why here |
|---|---|---|---|
| S1 | the door reports its version; the chapter states it; a test asserts it equals `CARGO_PKG_VERSION` | `crates/loeres-cli`, `Cargo.toml`, `docs/src/cli.md` | highest reach; sets the version class |
| S2 | correct `ROADMAP.md`'s open-theme paragraph to what the tree holds | `ROADMAP.md` | the only false statement in the pile; cheapest |
| S3 | a `scheduled` phase's named RFCs must resolve to a file under `rfcs/`; then Phase IV moves to `scheduled` in the commit that adds its RFC | `xtask/src/checks/doc_currency.rs`, `rfcs/destination-sequence.md` | unblocks S4 honestly |
| S4 | release evidence records, per publishable crate, the `.crate` digest **and** a content manifest of its extracted file set, with the cargo version stated; a tracked document states what a user can check | `xtask`, `EVIDENCE.md`, one normative document | property C's first real step |
| S5 | the published `loeres-cli` package can run its own tests | `crates/loeres-cli` | closes C1; mechanism is the RFC's to choose |

**S4 and S5 need an RFC; S1, S2 and S3 do not.** S2 is a document correction, S3 is a gate clause
with a named precedent, and S1 is a flag plus a chapter sentence plus a test. S4 and S5 change what
the project asserts about published artifacts and what a published package contains, which is design.
That RFC — the next number, with Phase IV named in `rfcs/destination-sequence.md` by the commit that
creates it — is what makes S3's answer (a) true rather than aspirational.

**Two cheaper shapes, if the owner wants less.**

- **Shape B — `0.29.2`, documents and gates only: S2 + S3.** Two real defects closed, one of them
  false prose in an apex document, for very little work. *Cost:* property C stays untouched for
  another cycle, C1's disclosure ages into suppression, and the door still cannot say what it is.
- **Shape C — `0.30.0`, S1 + S2 only.** The two highest-reach items and nothing else. *Cost:* the
  same as B for property C, and it spends a minor bump on one flag.

## 7. Deliberately out of scope, with the cost of that

- **Phase V, the channel.** Untouched, and `rfcs/destination-sequence.md:85-86` is why: Phase IV
  *"gates every real channel, so it precedes the channel"*. Scoping V before IV lands would be
  scoping the thing that depends on an undecided identity story.
- **Phase VI in full.** S5 is one instance of it, not the phase. *Cost:* property C reaches "the
  user can verify what they received", not "the user can run our gates against it".
- **Candidate 6, the probe-B residual.** §3.6. *Cost:* an unprefixed trait name in §7 of the chapter
  stays invisible to the suite; the architect's recorded review remains the backstop, which RFC 000
  condition (4) already contemplates.
- **Candidate 7, `device-size-reference`'s missing test target.** *Cost:* a crate with no runnable
  test stays that way; it is `publish = false` and reaches no user.
- **Candidate 8.** *Cost:* an 87-character line and a near-miss baseline of two. Removing the
  near-misses would change the number every `check` run is read against, which is worth more than
  the tidiness.
- **T6's three items** — metadata-only observability, the mock-only `ffi-gateway` seam, the
  process-local validation cache. Closed until a real consumer exists, the gateway especially, being
  external surface with security weight. Unchanged.
- **A dedicated LP algorithm.** Settled "no" on evidence, recorded at `CHANGELOG.md:1253-1254`.
  Nothing measured since has changed that evidence.
- **`1.0`.** Reserved to the owner by REL-008 and AC-017 of `docs/specs/loeres-requirements-v1.md`.
  Nothing here touches it.

## 8. Decisions, the owner's

1. **The shape.** The recommended five slices, shape B (`0.29.2`, S2 + S3), or shape C
   (`0.30.0`, S1 + S2). Costs in §6. The architect recommends the five.
2. **The version class, if S1 ships.** Reading (a), minor `0.30.0`, or reading (b), patch `0.29.2`.
   §5 states both costs; the architect recommends (a). This is a policy ruling, not arithmetic.
3. **N5, now live.** Answer (a) alone — the practice, phase and RFC in one commit — or (a) with (b),
   the gate clause that makes (a) mechanical. The architect recommends both, and records that (b)
   alone would leave the practice unchanged while making the gate stricter.
4. **S4's anchor.** Whether the recorded identity for a published crate is the `.crate` bytes with
   the cargo version stated, the extracted content manifest, or both. §3.2 measured that the content
   is environment-independent and the bytes are not; the architect recommends **both**, because the
   bytes are what a user's `cargo` actually verifies and the content is what survives a toolchain
   change. This is the one decision that materially sets S4's size.
5. **Whether S5 ships with S4 or waits.** Carrying it closes C1 in the release after it was
   disclosed; deferring it leaves a disclosure doing a mechanism's job for a second release.

No work starts until the owner authorizes.

## 9. Risks

**9.1 Candidate 1's provenance.** §0 discloses it: I found the one minor-earning slice after
noticing the version question. The mitigation is that it is measured, that §3.1 shows the omission
was never considered rather than decided, and that §5 states the honest number without it. The owner
should weigh it knowing that.

**9.2 S4 is the first slice to assert anything about bytes this repository does not produce.** Every
figure in §3.2 came from one machine, one cargo version, on one day. The anchor must therefore state
its toolchain or anchor content, and the RFC must prove the assertion fires — a digest table that
cannot fail is the vacuous class, and a table of correct digests is exactly when that is hardest to
see.

**9.3 S1 touches the `clap` chain, where the MSRV margin is recorded as zero.** `Cargo.toml:60-62`.
A feature addition that moves `clap_builder` or `clap_lex` breaks the `msrv` workflow. This fails
visibly rather than silently, and is cheap to measure first.

**9.4 §6's slice list is a claim too.** `rfcs/handoffs/post-0.28.0-carry-forward/philosophy-test.md`
§6 and the memory it produced both say the steps of a plan are claims that need measuring, not
transcribing. Three consecutive cuts had an incomplete §6 while their §1 held. This document's §6
has not been executed; the cut plan's own derivation, re-run rather than copied, is where that is
caught — and `rfcs/handoffs/release-0.29.1/cut-plan.md` §7.2 records that the derivation has now
done real work on two cuts and must be re-run a third time.

**9.5 Two items the next cut plan must carry forward**, from the `0.29.1` cycle and not yet in any
plan: §4 of that cut plan has **no step for pushing the cut commit before tagging** — `0.29.0`'s
plan carried it as step 1 — and the `release-gate` run that proved `main` healthy wrote an evidence
directory named for `0.29.2`, a version this project may never carry. Both are untracked artifacts
of method, and both belong in the next plan's §0.
