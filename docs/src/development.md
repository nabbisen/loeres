# Local Development

Loeres is a Cargo **workspace**. Install the toolchain with
[rustup](https://rustup.rs/); the pinned channel, components, and bare-metal
target are declared in `rust-toolchain.toml`.

## Layout

```text
crates/loeres             # no_std, no alloc — shared contracts
crates/loeres-backend-static   # no_std, no alloc — fixed-size storage / views
crates/loeres-device           # no_std, no alloc — deterministic edge solvers
crates/loeres-backend-std      # std — dynamic storage (server-only)
crates/loeres-cluster          # std — server solving / orchestration
crates/loeres-cli              # std — the command-line front door
examples/                      # runnable examples, excluded from the workspace (RFC 023)
xtask/                         # repository automation (never a library dependency)
```

The crates under `examples/` are **not** workspace members. They are listed
in the root manifest's `[workspace] exclude` and carry their own lockfiles, so
each one's resolved dependency graph is independent evidence of isolation rather
than a product of shared resolution. Build one with
`cargo build --locked --manifest-path examples/<name>/Cargo.toml`.

## Everyday commands

```sh
cargo check --workspace --all-features
cargo test  --workspace
cargo fmt --all            # run once after implementation, before checks
cargo clippy --workspace --all-features -- -D warnings
mdbook build docs --dest-dir target/xtask-book/local      # see below
```

Build the book with an explicit `--dest-dir` under `target/`. `book.toml`'s
default output is `docs/book/`, and while that path is ignored it is not
gate-owned: `release-gate` will not delete a directory it did not create, so a
plain `mdbook build docs` used to leave output that blocked every later candidate
run. The gate now builds to its own scratch directory under `target/` and never
touches `docs/book/`, so a stale one is harmless — but keeping your own output
under `target/` too means one `cargo clean` disposes of everything.

`--dest-dir` resolves against the **current directory**, not against the book
directory, so run the command above from the repository root and pass no `../`.

## Verification gates (`xtask`)

```sh
cargo xtask zero-bleed       # no forbidden server <-> edge dependency edge exists
cargo xtask no-std           # edge crates build for thumbv7em-none-eabihf (no std)
cargo xtask doc-currency     # bounded RFC 020/024 apex metadata/lifecycle/navigation assertions
cargo xtask review-evidence  # RFC 022 architecture-review citation and provenance integrity
cargo xtask supply-chain     # RFC 026 dependency advisories, licenses, bans, sources
cargo xtask examples         # RFC 023/035 per-example build, run, resolved-graph isolation, captured output
cargo xtask check            # canonical developer architecture aggregate
cargo xtask release-gate     # complete non-publishing RFC 019 candidate evidence
```

RFC 010 implements the stable command namespace: `check-rfcs`, `zero-bleed`,
`check-public-api`, `feature-matrix`, `target-profiles`, `panic-audit`,
`size-budget`, `unsafe-audit`, `conformance`, `doc-currency`, `review-evidence`,
`supply-chain`, `examples`, `link-audit`, (RFC 030) `differential`, and (RFC 036)
`published-metadata` and `doc-build`.
The aggregate summary labels commands as enforced, advisory/reporting, or
owner-RFC hooks; threshold-less baselines and missing future corpora are not
reported as enforced verification passes.

RFC 020 adds `doc-currency` to the developer aggregate. It checks the shared
apex release/draft fields, RFC folder/index status agreement and accepted
design-freeze metadata, recovery markers, mdBook navigation, release-local
normative paths, and an explicit current-status stale-phrase ledger. It ignores
the labeled historical root-roadmap suffix and does not attempt to infer
arbitrary prose semantics; human architecture review remains required.

**`cargo xtask check` needs a checkout with tags.** `doc-currency`'s
changelog-version-link clause confirms every `CHANGELOG.md` version link names
a real tag, by running `git tag` against the working checkout — a shallow or
tagless clone (`git clone --no-tags --depth 1`, or CI's default
`actions/checkout` with no `with:` block) makes that call succeed with
*nothing*, and the gate fails with one finding naming the checkout rather than
one per link, each naming a version that is, in fact, tagged. Clone or check
out with full history and tags (`fetch-depth: 0` for `actions/checkout`,
matching `release.yml`'s own checkout) before running this aggregate.

`release-gate` is not an everyday check alias. On a clean tracked revision it
runs the ordered RFC 019 §11.3 source suite, creates a tracked-input root-layout
`loeres-v<version>.tar.gz`, and validates its paths, types, exact tracked-file
set, and SHA-256 before extraction. It then verifies the extracted Git-object
content and executable modes before repeating the applicable suite in the
gate-owned clean extraction.
Evidence records two digests for that archive: the archive SHA-256 identifies
this build's compressed bytes, and the uncompressed tar SHA-256 is the
cross-environment identity of its content and layout, reproducible across a
different gzip implementation or level (RFC 028).
Local runs record that no tag assertion occurred; tagged CI additionally proves
that the peeled canonical unprefixed SemVer tag equals `HEAD`. Evidence and the
archive remain in gate-owned ignored workspace state; temporary extraction
state is removed only after an ownership check. A passing local dry run is not
tagged-release evidence and neither mode publishes crates or creates a release.
Tracked changes fail closed. Its `mdbook build` step writes to
`target/xtask-book/<suite>` — cleared before each run, so the book is proven to
build from nothing — and the gate neither reads nor deletes anything outside
`target/`. The candidate gate expects the canonical Linux workflow tools `git`,
GNU `tar`, and `sha256sum`; the release workflow supplies the reviewed execution
environment.

### A candidate run is once-per-revision, and does not clean up after itself

`release-gate` writes its evidence to
`.git-exclude/release-evidence/<revision>-v<version>/` and creates that directory
with `create_dir`, not `create_dir_all`. A second candidate run on the **same
revision** therefore stops with

```text
cannot create fresh evidence directory .../<revision>-v<version>: File exists
```

and a non-zero exit. This is the gate refusing to overwrite evidence, not a gate
failure: RFC 019 evidence is meant to be written once and read afterwards, and
silently merging a new run into an older directory would make it untrustworthy.

The consequence is that re-running a candidate on an unchanged revision needs that
one directory removed first. Remove only the directory named for the revision you
are re-running, after looking at what is in it. Nothing else under
`.git-exclude/release-evidence/` belongs to the new run.

Do not pipe a candidate run through `head`, `tail` or any other command that can
close the pipe early — that kills the run partway through and leaves exactly the
part-written evidence directory described above. Redirect the whole stream to a
file and read the file afterwards.

### Clippy runs in `release-gate`, on a floating channel

`cargo xtask check` does not run clippy. `release-gate` does, as
`cargo +stable clippy --workspace --all-features --all-targets -- -D warnings`.
Two consequences follow, and both are accepted rather than worked around.

A lint failure is a **release blocker and nothing less**: it cannot be found by
the aggregate check, so it surfaces for the first time when a release candidate
is run. Run `release-gate` before scheduling a release, not after.

`rust-toolchain.toml` pins `channel = "stable"`, which floats. A new stable
toolchain can therefore turn a passing tree into a failing one with no
repository change, because `-D warnings` promotes a newly added lint — a fresh
deprecation, most often — into an error. The channel is deliberately not pinned:
an upstream deprecation is information worth receiving early, and pinning would
defer it to a larger upgrade. The cost is that a release may need a lint-fixing
commit before it can be cut, which is ordinary work, not an incident.

RFC 011 makes `target-profiles` manifest-driven through
`xtask/target-profiles.toml`. Mandatory profiles fail the aggregate on missing
targets or failed commands; advisory-installed profiles report unavailable when
optional targets are not installed; documented-only profiles are listed without
compilation.

RFC 013 makes the default `conformance` path enforced. `cargo xtask
conformance` runs the smoke corpus under `conformance/smoke/`, comparing the
real device and cluster projected-first-order solvers. `--suite extended` and
`--suite adversarial` run the larger and the harder RFC 031 suites, each with its
own verdict; `adversarial` exits non-zero on its known failures.
`cargo xtask check` runs `smoke` and then `adversarial` with those failures pinned
(RFC 076): a new failure, or a pinned one that starts passing, fails the gate.
It does not run `extended`.

RFC 015 adds the cluster-only validation evidence cache. The cached
projected-first-order path is carrier-only and `f64`-only in v0.19.0; the
generic RFC 016 solve path remains source-compatible and non-cacheable. The
carrier advances mutation epochs before mutable model access, so stale cached
evidence fails closed after failed or panicking mutation closures.

RFC 017 extends the enforced smoke corpus with validation-cache conformance
fixtures. `fixture_contract = "cache"` fixtures exercise cache hit/miss, insufficient
scope, stale/wrong evidence, current-iterate scan retention, hot-loop
numerical-domain retention, and reusable-cache insertion rejection.

RFC 024 gives `doc-currency` a permanent post-release apex form: the shared
apex block records this tree's identity (`This tree`) and the release whose
post-release commit most recently moved the lineage field (`Last reconciled
repository release`), never release status, with a strict `>` invariant and no
equality case. `Implemented scope` binds the exact `rfcs/done/` set, excluding RFC 000,
rendered as a canonical compact set (a run of two or more consecutive numbers
collapses to `NNN-NNN`). The one-release RFC 021 conditional apparatus is gone:
its metadata file, its `xtask` module, and that module's call site were all
removed (Amendment 2, §0.6). RFC 021's own document and git history are its
record — unused code is deleted rather than suppressed, so nothing is carried
under a lint allowance. `doc-currency` keeps one constant for the retired apex
marker, as the guard that it never reappears.

RFC 025 codifies in-place amendment of Accepted RFCs in RFC 000 and gives
`check-rfcs` the enforcing assertion: an RFC in `accepted/` may be corrected in
place through a numbered, dated `## 0.N Amendment` section under RFC 000's stated
conditions, while no file under `rfcs/done/` may carry such a heading — a shipped
RFC is superseded by a new one, never amended in place.

RFC 022 adds `review-evidence`. Normative documents cite architecture reviews
as evidence, not authority; the check resolves every `review NNN` /
`reviews NNN/NNN` citation in a tracked Markdown document against
`rfcs/review-evidence-index.md`, requires every index row to carry an author
tier from a closed set (`owner`, `architect`, `implementer`, `external`,
`unrecorded`), and asserts the index's **Cited in release** ticks equal the
cited set it derives, failing in either direction (Amendment 3, §0.5). All three
depend only on tracked bytes and are enforced, fail-closed. Hash verification
against the maintainer-held corpus (`.git-exclude/reviewed/`), coverage symmetry
(Amendment 2, §0.4), and row count against corpus file count (Amendment 3) run
when the corpus is present and report `unavailable` — never a pass — when it is
absent, such as in a clean extraction. The count assertion catches the
duplicated row that set-based hash verification and symmetry cannot see. A
citation-shaped token that does not match the recognized grammar is reported as
a near-miss finding rather than silently ignored, but does not by itself fail
the gate.

RFC 026 adds `supply-chain`, enforced in the aggregate and in `release-gate`'s
source-tree and clean-extraction suites. It runs `cargo deny --all-features
check` against the tracked `deny.toml`: RustSec advisories, an exhaustive
license allow-list, duplicate/wildcard bans, and crates.io-only sources. It then
runs `cargo deny check bans` per edge crate with `--no-default-features` and
asserts each has an empty external dependency set — a second zero-bleed witness
independent of the `zero-bleed` gate's internal-edge scan.

**CI installs the pinned `0.20.2` release binary by verified SHA-256, not by rebuilding it**
(RFC 046) — `.github/actions/install-pinned-tool/action.yml`'s table is the authority for which
version and which bytes that is. Locally, the one-line `cargo install` form below remains a
legitimate convenience, but it obtains the tool by version number, not by identity, so name the
version explicitly rather than taking whatever resolves on the day:

```sh
cargo install cargo-deny --version 0.20.2 --locked
```

If `cargo-deny` is absent the gate reports `unavailable` **and fails**. That is
deliberately unlike RFC 022's maintainer-held review corpus, which is
legitimately missing from a clean extraction: a missing tool is an environment
defect. Policy lives in `deny.toml` and is never relaxed to make a tree pass — a
failing tree is a finding, not a reason to add a skip.

RFC 023 adds `examples`, enforced in the aggregate and in `release-gate`'s
source-tree and clean-extraction suites. Per example it builds the crate under
its declared feature set with `--locked`, then reads the **resolved** dependency
graph against that example's own lockfile and asserts no forbidden crate appears
in it. Resolved, not declared: a manifest lists direct dependencies while the
resolve shows what is reachable, including transitively and through feature
activation. The device forbidden set is external design §1.1's —
`loeres-cluster`, `loeres-backend-std`, `tokio`, `rayon`, `tracing`. An absent
example directory, manifest, lockfile, or `src/main.rs` fails; a gate that passes
when its subject is missing proves nothing.

What this establishes is **dependency reachability**, not bare-metal
buildability. An example is a host program and its own `main` may use `std`; the
edge crates remain `#![no_std]` with no `alloc`, and that claim belongs to
`no-std` against `thumbv7em-none-eabihf`. Keep the two apart in prose.

### Publication is a separate, human step

Publishing to crates.io is authorized separately from distribution (RFC 021 §7). It is run
by the architect and the project owner. No workflow in this repository publishes, and the
development team does not publish.

**Publish from the tag, in a detached worktree, never from `main`** — `Cargo.lock` is
packaged in all six crates, so a `main` that has moved past the tag would ship different
bytes under the version the tag names.

- **Order.** Publish `loeres`, then `loeres-backend-static`, `loeres-backend-std`,
  `loeres-device` and `loeres-cluster`, and publish `loeres-cli` **last**. A dependent needs
  its siblings in the registry at the same version first — and `loeres-cli` depends on
  `loeres`, `loeres-backend-std` and `loeres-cluster`, so its tarball cannot even be *built*
  until those three are in the registry, not merely that publishing it would fail. Allow for
  index propagation before publishing the sixth.
- **`cargo publish --dry-run` cannot verify a dependent before its siblings are published.**
  On `0.22.1` it refuses, as it should:

  ```text
  error: failed to select a version for the requirement `loeres = "^0.22.1"`
    candidate versions found which didn't match: 0.20.2, 0.20.1, 0.20.0, ...
  ```

  `[patch.crates-io]` does not change this: cargo resolves a publishable manifest against the
  real registry and ignores patches. `cargo package` of a dependent refuses in the same way,
  so no tarball of a dependent can be built before its siblings are published. A dry-run of a
  root crate with no internal dependencies succeeds.
- **What establishes the packaged set compiles, before publication.** `cargo package -p <crate>
  --list --offline` needs no registry resolution. For all six crates together it takes about
  0.14 seconds. The listing shows that the packaged `src/` set is identical to the tracked `src/`
  set (20, 9, 9, 13 and 25 files at `0.24.1` — a five-crate snapshot predating `loeres-cli`; the
  equality itself is what `published-metadata` asserts per commit, not these counts), and that no
  crate has a `build.rs`. So the published crates'
  compilable content is byte-identical to the workspace members', and the published set compiles
  if `cargo check --workspace --all-features` passes. A separate source check, made by reading the
  sources and not by the listing, found that no source uses `include_str!` or `include_bytes!`.
  `cargo xtask published-metadata` asserts the file-set equality per commit. It also fails if a
  package lists a file git does not track, and asserts that the package carries `LICENSE` and
  `README.md`.
- **The real whole-set verification happens during publication.** Each crate's own
  `cargo publish` verify build resolves its siblings from the real registry, so publish in
  dependency order and let each step verify against what is already published.
- **The residual risk, plainly.** If crate *N* fails verification, crates *1* to *N-1* are
  already published, and a published version can be yanked but never replaced. The per-commit
  file-set assertion is what makes that outcome unlikely, because the only thing that could
  differ between the workspace build and the published build is a missing file.
- **Publication is irreversible.** Check `cargo xtask published-metadata` and the package
  listings before the first `cargo publish`.
- **`cargo xtask published-identity --check` runs from a tree that is not any commit, and that is
  a fixed point, not an oversight (RFC 068 §1/§2).** The post-release commit writes the release's
  `**Published artifact identity.**` block (RFC 066 §2.4) and bumps the version in the same
  change, so no commit in history ever carries both the block and the tagged version together.
  `--check`'s window is the tagged commit's checkout with that post-release commit's block applied
  on top — a tree that was never actually committed. **The reason is structural, not a scheduling
  accident**: both digests cover `.cargo_vcs_info.json`, which is packaged *inside* the `.crate`
  (`tar -tzf <crate>.crate | grep -c cargo_vcs_info` is `1`), so writing the block into the tagged
  commit would change that commit's own hash, which changes the workspace HEAD sha1 every package
  embeds, which changes the digests the block states. No arrangement of the current algorithm lets
  a tagged tree carry its own correct digests — moving the block into the cut commit does not fix
  this, it only relocates it. `--check` is therefore the architect's pre-publication reproduction
  tool, run once from the spliced tree described above, and it is not documented as a reader's
  command in [Verification & Evidence](verification.md) because a reader cannot reach that tree at
  all; what a reader can check from a download alone is documented there instead (RFC 068 S1).
- **`cargo xtask published-identity --against-registry` runs from `main` at any time, with no
  splice and no tag checkout (RFC 068 S2).** It compares the newest **published** version's
  recorded **package** digest against the registry's own `cksum` for that version and asserts the
  version is not yanked (RFC 067 §3) — closing the one link `--check` cannot: that the registry
  holds what this project rebuilt, not only that this project can rebuild what it wrote down. It is
  keyed on the newest *published* version rather than the workspace version precisely so it needs
  neither the tag nor the bump: what it compares depends on neither the tree's version nor the
  tree's commit. `doc-currency` still requires that a released-and-published entry carry exactly
  one identity block, which is what keeps this keying from silently comparing a stale release
  while a newer one ships with no block at all. Neither `--check` nor `--against-registry` is a
  gate; `cargo xtask check` reaches neither, by design (RFC 067 §6: no network in any gate).

### What is deliberately exempt (RFC 045 S3)

An exemption that is written down is a decision; one that is merely true is an accident waiting
to be found by someone else. Six, all checked against the source that enforces them rather
than assumed:

- **The RFC 028 archive anchor is hand-recomputed and verified three ways at every cut, on
  purpose** — including that the stored archive decompresses to it (the finalization
  checklist's own step). Its value is that a machine did not compute it; making it automatic is
  explicitly out of scope (RFC 045 §4).
- **`no-std`, `panic-audit` and `check-public-api` cover only the edge crates** — `loeres`,
  `loeres-backend-static`, `loeres-device`. Defensible (a `std` crate may legitimately panic or
  pull in heap types), but the consequence is that **`loeres-cluster` and `loeres-backend-std`
  have no equivalent assertion** — stated here rather than left to be inferred from a constant
  in `panic_audit.rs`.
- **Two targets are asserted: host, and `thumbv7em-none-eabihf`.** No other target is built or
  checked by any gate.
- **`size-budget`'s name misleads; this is the actual behaviour.** `GateKind::Advisory`
  (`release_gate.rs`) changes only the label printed *when the gate passes* —
  `"advisory baseline reported"` instead of `"pass"` — and the suite's overall result is the
  conjunction of every gate's result regardless of kind (`results.iter().all(...)`,
  `release_gate.rs`), so `size-budget` returning `false` fails `cargo xtask check` exactly like
  any other gate. What is genuinely advisory is the *reported rlib composition figure*
  (`size_budget.rs`'s `report_rlib_composition` returns `true` even when `size -A` is
  unavailable, printing the byte count without the breakdown); the **pinned
  reference-instantiation delta is enforced** (`report_reference_instantiation` returns `false`
  if the reference crate fails to build, its compiled object is missing, or `size -A` does not
  run), and a missing `size` binary therefore fails the suite rather than being silently
  skipped.
- **`bench`, `throughput` and `lp` are not gates.** They are standalone `cargo xtask` commands,
  so the figures they print are measured only when someone chooses to run them; `bench-baseline`
  (inside `cargo xtask check`) is the only part of that performance picture which actually binds.
- **No gate asserts that a pinned tool's hash still matches upstream (RFC 046 §4).**
  `.github/actions/install-pinned-tool` installs `cargo-deny` and `mdbook` by a SHA-256 this
  repository committed after reviewing the bytes once, not by re-deriving trust from upstream on
  every run. Checking that pin against upstream again would need network access from a gate,
  which only `supply-chain` has today and only against an advisory database, not an arbitrary
  release asset. This is acceptable because of the failure mode, not despite it: a stale or
  wrong pin fails **closed and loudly** at the hash comparison, with both values printed, before
  anything in the archive is extracted or executed — never silently. The repair is a human
  updating one number after reviewing new bytes, which is the review this exemption exists to
  require rather than automate away.

## Release version convention

### What each position means

Semantic Versioning 2.0.0: **major** for incompatible API changes, **minor** for
functionality added in a backward-compatible way, **patch** for backward-compatible
fixes. Semver §4 also says `0.y.z` is initial development, where anything may change.

**Quoted verbatim rather than paraphrased** (RFC 075 §4.5), because an architect
answered what a patch version means from memory three times and was wrong each time,
and the third answer then overstated the correction as a rule this project had broken.
Semver §6: *"Patch version Z (x.y.Z | x > 0) MUST be incremented if only backward
compatible bug fixes are introduced. A bug fix is defined as an internal change that
fixes incorrect behavior."* Semver §4: *"Major version zero (0.y.z) is for initial
development. Anything MAY change at any time."* **This project is `0.y.z`, so `x = 0`
and §6's `MUST` does not apply to it** — a change under `crates/` that fixes nothing
is not a rule violation, it is a question of what the number should communicate.

Cargo treats `0.x` differently from `1.x`: `^0.22.3` resolves to `>=0.22.3, <0.23.0`,
so while this project is pre-`1.0` the **minor** is the compatibility unit. One
consequence follows, and one does **not**.

**It follows that a breaking change cannot ship as a patch.** A `0.21.4` would be
picked up automatically by a `loeres = "0.21"` requirement, so a change that breaks a
caller has to bump the minor. That is why `0.22.0` is `0.22.0` and not `0.21.4`:
`ConstrainedSolveRecord` gained a field and became `#[non_exhaustive]`, so a caller
constructing it by struct literal stopped compiling.

**It does not follow that a minor bump means something broke.** A minor is also where
additive functionality goes — that is its meaning in semver — and this project has
shipped exactly that: **`0.20.0`** was "a verification-only conformance hardening
release. Runtime crate APIs are unchanged."

So never read `0.22.x → 0.23.0` as a signal that a caller must change code. Read the
release's own `CHANGELOG.md` entry, which states what changed and whether anything
broke.

Earlier documents compress this to "under Cargo's `0.x` rules the minor is the breaking
position" — in `rfcs/done/034`, `rfcs/done/036`, the `0.22.0` prep handoff and the
`0.22.0` changelog entry. Read as "a breaking change must be expressed in the minor"
that is correct; read as "a minor bump signifies breakage" it is wrong, and it has
caused that error once. Those are historical records and are not edited; this section
is the current statement.

### A slice that moves the release's position bumps the version before the cut

The released version is normally set in the release's own finalization revision. **A slice whose
content changes which version the next release will carry is the exception**, because `cargo
xtask release-gate --intended-tag <v>` validates the intended tag against the workspace version,
and that gate is required of every slice. The gate cannot run until the workspace version matches
the release the slice's content forces.

What `main` carries between releases is a **placeholder, not a prediction**: the next patch,
set by the post-release commit, or the next minor where the owner has already authorized one
(see below). Which release it actually becomes follows from the slices:

| The slice | Next release | Who bumps |
| --- | --- | --- |
| makes an **internal** change that fixes **incorrect** behaviour, and **only** that | the patch already on `main` | nobody; the placeholder was right |
| only measures or documents, changing nothing a user can observe | the patch already on `main` | nobody; the placeholder was right |
| **adds** anything a user can observe — printed output, an exit status, a file-format key, a public item | a minor | the first such slice |
| **breaks** a user, in any of those same four surfaces | a minor (Cargo's `0.x` rules) | the first such slice |
| mixes a fix with any addition | **a minor** — see the `only` below | the first such slice |

#### What a patch means, and what this table got wrong until 2026-12-19

**Corrected by the owner**, who said the numbering had to answer to what a patch *means*. The table
above read *"fixes a defect, or only measures or documents"* against *"**adds** functionality a
caller can call"*, and that phrasing was wrong in three ways. The reasoning is recorded because the
error reached published releases.

SemVer 2.0.0 defines the two clauses this project borrows:

> Patch version Z (x.y.Z | x > 0) MUST be incremented if only backward compatible bug fixes are
> introduced. **A bug fix is defined as an internal change that fixes incorrect behavior.**

> Minor version Y (x.Y.z | x > 0) MUST be incremented if new, backward compatible functionality is
> introduced to the public API. … **It MAY include patch level changes.**

**Both clauses are scoped `x > 0`, and §4 says of `0.y.z` that *"Anything MAY change at any
time."* So the specification does not bind this project's numbers, and no claim here says it
does.** What binds them is **P5**: a reader takes a patch number to mean what the specification says
it means, so if this project's patch means something wider, the number misleads — and it misleads
every consumer who uses the number to decide whether the changelog is worth reading. The number is
an API. That is why the test below is the specification's test.

**Defect 1 — *"a caller can call"* conceived the public surface as the Rust API alone.** For
`loeres-cli` the user-facing surface is the file format, the exit statuses and **the printed
output**; RFC 047's property **B** names *"the printed output"* in its own list of what a user reads
and a gate asserts. A change a user sees on their terminal is a change to the product's interface
whether or not any Rust item moved.

**Defect 2 — *"fixes a defect"* dropped both qualifiers.** A bug fix is an **internal** change that
fixes **incorrect** behaviour. Output that was terse but correct, replaced by output that says more,
is neither internal nor a fix. It is new functionality on the surface named in defect 1.

**Defect 3 — the table had no *"only"*, and no row for a mixed slice.** The patch clause requires
that **only** fixes are introduced, while the minor clause **may include** patch-level changes. So a
slice carrying one fix and one addition is a minor, and **bundling fixes into a minor is correct
rather than a compromise.** This was the defect with teeth: it made *"this cycle also contains
fix-shaped work"* read as an argument for a patch number, when the specification says the opposite.

**What it cost.** `0.31.1` was numbered a patch and carried eighteen printed sentences that did not
exist before, of which one replaced output that was actually wrong. Under the corrected test that
is a minor — seventeen additions and one fix — and it should have been `0.32.0`. The titles of
earlier patch releases show the same shape and are listed in
`rfcs/handoffs/post-0.31.1-scope/scope-and-decision-points.md` §0.2; the clearest are
**`0.21.1` — *"Constrained quadratic programming"***, an entire problem class, and **`0.6.3` —
*"`loeres-core` renamed to `loeres`"***, a rename of a published crate. A full pass over the
release table belongs to the documentation audit, not to this section.

**Nothing is yanked and no release is withdrawn.** The artifacts are correct; what was wrong is the
signal attached to them. The repair is this test, applied from `0.32.0` forward.

The bump touches four places, every one of them gated:

1. the workspace version, and the six internal `[workspace.dependencies]` pins that must move
   with it or `published-metadata` fails closed;
2. all eight lockfiles;
3. the apex `This tree` field in **all seven** `APEX_DOCS`
   (the `APEX_DOCS` constant in `xtask/src/checks/doc_currency.rs`), which `doc-currency` will
   otherwise demand with
   seven `APEX RELEASE` findings — one per document. This said *"three"* until 2026-12-15 and was
   correct when written (2026-10-07, when `APEX_DOCS` held only the three `docs/specs/` files);
   RFC 048 added the four current-facing documents on 2026-10-29 and the figure went stale
   silently, since the gate fails closed and every bump in the seven weeks between simply bumped
   seven. Corrected by architect review 180, which also corrected the same figure where
   `rfcs/handoffs/release-0.31.0/implementation-handoff.md` had repeated it;
4. the `## [x.y.z] — unreleased` `CHANGELOG.md` heading, because `release-gate` requires
   **exactly one** `## [<workspace version>]` heading and the placeholder's heading no longer
   matches. This is the gate's *first* preflight check, ahead of the tag and cleanliness
   checks, so `CHANGELOG: expected exactly one ...` is what a half-done bump reports.

Nothing else moves. In particular `Last reconciled repository release` stays where it is: the
release has not happened, and RFC 024's inequality is strict.

RFC 042 was the first slice to hit this, as a breaking change, and the architect's handoff had
required the gate without accounting for it. An earlier form of this section stated it only for
that case, as "a breaking slice bumps the minor before the cut"; the trigger is the release's
position, not breakage, so an additive slice reaches it the same way.

### Bumping after a release

After a release ships, `main`'s workspace version is bumped to the next patch
immediately, in the first ordinary post-release commit — never left at the
released value, which would let a later commit claim to be that release. The
released version itself is set authoritatively only in the release's own
finalization revision, which is what gets tagged; it is never edited into an
already-tagged commit. See RFC 024 for the apex-currency mechanics this
convention keeps green.

**Where the owner has already authorized a next minor, the post-release commit declares that
minor instead** (first after `0.33.0`, declaring `0.34.0`), so that the manifest, the apex
blocks, the changelog heading and the scope directory name one version.

**The scope directory cannot lag the bump.** Since `0.32.0` slice A,
`check_deferral_register_confirmed_this_cycle`
(`xtask/src/checks/doc_currency.rs`) also fails unless the newest
`rfcs/handoffs/<version>-scope/` directory names a version strictly
greater than the newest version `CHANGELOG.md` marks released —
otherwise the deferral register's `Confirmed` column would attest to a
cycle that already ended. **The directory's naming form changed
2026-12-23**: it used to read `post-<released-version>-scope`, naming
the release that had just shipped rather than the version being
developed; `rfcs/handoffs/post-0.32.2-scope/` is the last directory in
that form and was renamed to `rfcs/handoffs/0.33.0-scope/` rather than
left to be the exception, so every directory from that one forward
names the version it develops. A citation into an older cycle's
directory, written before the rename, still reads `post-<X>-scope` and
is not rewritten — that was the name of the thing at the time. **The
same post-release commit that bumps the version must also create
`rfcs/handoffs/<new-version>-scope/scope-and-decision-points.md` and
re-run every `rfcs/deferral-register.md` row's closure check, advancing
each `Confirmed` cell to the new cycle** (architect review 191 §2) —
folding what `0.31.1`'s post-release commit (`d91d425`) and its separate
scoping commit (`9a1ac07`) did two commits apart into one. The scope
document's strategic content — enumeration passes, decisions, authorized
slices — may still grow across later commits that edit this same file in
place; what cannot wait past the bump is the row-by-row re-confirmation,
since that is exactly what the gate reads. **The document created at the
bump must also name every `rfcs/deferral-register.md` row, per RFC 068
S6** — advancing a row's `Confirmed` cell without naming it there satisfies
slice A's yardstick and still fails S6's own check, row by row. Both gates
are what the next post-release commit must satisfy; run `cargo xtask
doc-currency` on it and read the real exit status, rather than assuming
the paragraph above was followed correctly (architect review 192 §3).

Every version bump takes **eight** lockfile updates, not one:

```sh
cargo update --workspace --offline
cargo update --workspace --offline --manifest-path examples/cluster-batch-solve/Cargo.toml
cargo update --workspace --offline --manifest-path examples/cluster-qp-constrained/Cargo.toml
cargo update --workspace --offline --manifest-path examples/cluster-capacity-dispatch/Cargo.toml
cargo update --workspace --offline --manifest-path examples/device-box-pfo/Cargo.toml
cargo update --workspace --offline --manifest-path examples/device-mpc-step/Cargo.toml
cargo update --workspace --offline --manifest-path examples/cluster-counted-work/Cargo.toml
cargo update --workspace --offline --manifest-path device-size-reference/Cargo.toml
```

### `--workspace` is not optional, and `--offline` is not the safeguard

Found by the implementer during the `0.24.0` bump and recorded in architect review 102: the
procedure below was wrong, and the gates could not see it.

**`--workspace` restricts the update to this project's own packages. Without it,
`cargo update` relocks every dependency in that file.** The seven non-root commands above
carried no `--workspace` until 2026-10-08, and `cargo update --offline --dry-run` on the
root at that revision moved **thirteen** packages — `syn 2.0.118 → 3.0.6` among them, a
major version — none of which any version bump calls for. The example lockfiles are not
exempt: `examples/cluster-batch-solve/Cargo.lock` carries seven third-party packages, so the
same thing happens there.

**`--offline` does not protect you.** It restricts cargo to the local registry cache, so
whether an unscoped update moves anything depends on what that cache happens to hold —
which is a property of the machine, not of this repository. Every bump before
2026-10-08 came out clean (`4849faf` and earlier show 27 insertions / 27 deletions across
the eight files, every line a workspace-crate version string) because the cache did not yet
hold the newer versions. That was luck, and it ran out.

So **verify the diff rather than trusting the command**. Every changed line in every
lockfile must be a version string on one of this workspace's own crates:

```sh
git diff --unified=0 -- '*Cargo.lock' \
  | grep -E '^[+-]' | grep -vE '^(\+\+\+|---)' \
  | grep -vE '^[+-]version = "(<old>|<new>)"$'
```

Empty output is the pass. Anything printed is a third-party package moving in a commit that
was only supposed to change a version number.

The examples, and the RFC 040 size-budget fixture `device-size-reference`, are excluded
from the workspace (RFC 023 §11.1; RFC 040 §1.1 for the fixture), so `--workspace` cannot
reach any of them, and both the `examples` gate and `size-budget` build their subject
`--locked`. Forget one of the last seven and that gate fails loudly — `EXAMPLE BUILD` plus
`EXAMPLE RESOLVE` findings for an example, or `unavailable: device-size-reference did not
build` for the fixture — rather than silently, which is what `--locked` is for, but the
cause is the bump, not the thing that failed to build.

## Workflow

Development is **design-first**: requirement / RFC → external design → internal
design → implementation → testing. New public-boundary work starts as an RFC
under `rfcs/proposed/` (see `rfcs/done/000-rfc-lifecycle-policy.md`).

### Every path in a tracked document is relative to the project root

RFCs, handoffs, checklists and review records cite files as
`crates/loeres/src/scalar/fixed_point.rs`, never as an absolute path and never
elided with `…`. Two reasons, and the first is the binding one:

- **An absolute path is wrong for every reader but one.** The tree is cloned to
  a different place by each person and each CI job, so a path rooted in one
  machine's home directory does not resolve anywhere else and cannot be pasted
  into an editor, a `grep`, or a later document.
- **A relative path stays true as the document is quoted.** Handoffs cite
  reviews, reviews cite RFCs, and checklists cite all three; a root-relative
  path survives every one of those copies unchanged.

A file that genuinely lives outside the tree — a scratch harness, a temporary
run directory — is not a path a tracked document should hand on at all. State
the **method** instead, so the reader can rebuild it, and say which tracked
path will own it.

### The local machine is part of the budget (architect review 134)

`cargo xtask release-gate` runs its five-command suite **twice**: once on the source tree
(`run_candidate_suite(.., "source-tree")` in `xtask/src/checks/release_gate.rs`) and once on a
clean extraction (`run_candidate_suite(.., "clean-extraction")` in
`xtask/src/checks/release_gate/package.rs`). The suite
is `fmt`, `clippy --workspace --all-features --all-targets`, `test --workspace --all-features`,
the MSRV `check`, and `cargo xtask check` — the whole gate aggregate. On a 16-core machine
cargo defaults to `-j 32`, and nothing here caps it.

**So running those five commands by hand and then running `release-gate` is three passes of
everything, and the first is exact duplication.** Four rules follow.

1. **When `release-gate` is run, do not also run the five commands by hand.** Cite the
   release-gate log, which records each one by name. The evidence is the same; the heat is a
   third less.
2. **Run `release-gate` once per slice, at the end.** It is the most expensive command in this
   repository by a wide margin, and it verifies a packaged artifact — a property that does not
   change between iterations of a draft.
3. **Iterate with the gate the slice touches, not the aggregate.** `cargo xtask doc-currency` is
   seconds; `cargo xtask check` is minutes. The aggregate belongs at the end of the slice, not
   in the edit loop.
4. **Cap concurrency locally.** Two environment variables reach every build and test the gates
   run, including inside the clean-extraction phase, because each is a shelled-out `cargo`:

   ```sh
   export CARGO_BUILD_JOBS=8     # compilation concurrency
   export RUST_TEST_THREADS=8    # test execution; CARGO_BUILD_JOBS does not cover this
   ```

   **Neither can change a result.** `-j` is cargo's build concurrency, not `codegen-units`, so
   the emitted code is byte-identical — which is why a cap cannot perturb the `size-budget`
   measurement (neither variable is in `cargo_in_declared_env`'s cleared set either). A test
   whose outcome depended on `RUST_TEST_THREADS` would be a defect in itself.

   When the concern is heat rather than occupancy, a cgroup quota bounds the duty cycle rather
   than the thread count, and holds package power down even when the capped threads boost:

   ```sh
   systemd-run --user --scope -p CPUQuota=50% -p CPUWeight=20 \
     cargo xtask release-gate --intended-tag <version>
   ```

   **`nice` does not help.** It lowers scheduling priority under contention; on an otherwise idle
   machine the work still runs flat out and the package still draws the same power.

**This is a convention, not an assertion.** No gate can check that a human ran cooler, and none
is added for it. The numbers in rule 4 are a trade against the developer's own wall-clock on
their own machine; they are **not** set repo-wide, because a cap in `.cargo/config.toml` would
also slow CI, where the parallelism is free and no hardware is at stake.

**CI is available whenever running a task there is good and reasonable enough, and that turns
out to cover most of it.** `.github/workflows/ci.yml` triggers on push to `main` and on
`pull_request`, and already runs `fmt`, `clippy --workspace --all-features --all-targets`,
`check --workspace --all-features`, `test --workspace --all-features`, and `cargo xtask check` —
four of `release-gate`'s five suite commands plus the aggregate. `msrv.yml` runs the MSRV
`check`; `no-std.yml` runs `cargo xtask no-std`. So the standard set already runs on a runner, at
no cost to anyone's hardware, on every push this convention's rules 1–3 already require.

`release-gate` itself can be dispatched there instead of run locally: `release.yml` carries
`workflow_dispatch`, and its gate step is `cargo +stable xtask release-gate` with no arguments,
which produces full non-publishing candidate evidence without creating or validating a tag.

```sh
gh workflow run release --ref <ref>
gh run watch <id> --exit-status
```

Prefer this to a local run whenever a slice needs candidate evidence rather than a tag — it is
the single biggest offload available, since `release-gate` is two full passes of the suite and
the most expensive command in the repository. Two things to hold onto when citing it:

- **Compare the uncompressed-tar anchor, never the archive bytes.** RFC 028 exists because the
  archive SHA-256 differed between CI and local over identical content; only
  `git archive --format=tar <rev> | sha256sum` reproduces across environments. A CI bundle's
  `Archive SHA-256` will not match a local one, and that is expected, not a finding.
- **The evidence artifact expires in 14 days** and needs a GitHub account to download. Quote the
  anchor into the request rather than relying on the artifact surviving.

A request may cite `fmt`, `clippy`, `test`, `msrv`, `no-std`, and `cargo xtask check` from CI,
with the run id and conclusion in place of a local log — a clean checkout with pinned tools is
stronger evidence than a local run, not weaker. It must still carry, in the request itself: the
uncompressed-tar anchor, quoted; any figure the slice measured, not a pointer to a log that
expires; and the caps a local step ran under, per rule 4 — with `CI` named for a step that ran on
a runner, since a runner is uncapped and its timings are not comparable to a capped local run.

### An accepted slice is pushed; a tag is not the implementer's (architect review 110)

**A slice whose review has been accepted is pushed as part of closing it.** An unpushed commit is
not a recorded state: it cannot be cited, it cannot ride a release cut, and it can diverge or be
forgotten. Pushing is ordinary development here, not an outward-facing release action, because
**only a tag push triggers `release.yml`** — a push to `main` runs `ci`, `no-std` and `msrv` and
publishes nothing.

**Creating a tag is the architect's and the owner's, never the implementer's.** That is the
boundary that matters, and it is not a matter of permission levels but of what a tag means: it
selects the revision a release is cut from. If a slice's verification seems to need a tag, it does
not — say so in the request and let the next real cut be the verification, as RFC 046 §3.5 does
for `release.yml`'s own call sites.

This convention exists so the question is not re-decided per commit. An implementer who is unsure
should still ask rather than assume, but the default is written down here so asking is rare.

**A push is gated twice, and neither gate is discipline.** Two pushes to `main` in this project
have carried a tree that failed `review-evidence` — both times a review cited from a tracked
document whose index row was not ticked, and both times because a subset of gates was run and the
aggregate was not. The rule had been written down before the second one, which is how a rule that
depends on remembering performs.

1. **A tracked `pre-push` hook refuses the push.** Enable it once per clone:

   ```sh
   git config core.hooksPath .githooks
   ```

   Git will not set that for you from a clone, by design, so it is a one-time command and the
   hook travels in the repository rather than living in one machine's `.git/hooks`. It runs the
   four gates that compile nothing — `doc-currency`, `check-rfcs`, `link-audit`,
   `review-evidence` — at about **1.5 s** on a warm tree, which is the minimum set that would
   have caught both failures. It respects an ambient `CARGO_BUILD_JOBS`/`RUST_TEST_THREADS` and
   sets `8` when there is none, so the hook cannot be the thing that pegs the machine.
   `git push --no-verify` overrides it; that escape is deliberate, because a hook that cannot be
   bypassed is a hook someone deletes.

2. **Watch the runs after pushing, all of them.** The hook deliberately compiles nothing, so
   clippy, the test suite, `no-std`, `feature-matrix`, `size-budget`, `examples`, `conformance`,
   `differential`, `doc-build` and `published-metadata` are **not** covered by it. A push to
   `main` triggers `ci`, `msrv` and `no-std`, and `published-identity` too when it changes
   `CHANGELOG.md`, so those are covered within minutes — by runs somebody has to read. The second failing push sat red on `main` while the
   next batch was committed on top of it, and `ci` had already said so.

   ```sh
   cargo xtask watch-runs "$(git rev-parse HEAD)"
   ```

   This waits for the runs a push to `main` owes the commit — derived from the workflow files
   themselves, not a fixed count — prints each conclusion, and fails if a required workflow never
   registers or any watched run does not conclude `success`. A workflow with a `paths` filter is
   required when the commit itself changes a listed path; otherwise it is watched only if a run
   registers, and the output says which applied. A workflow whose `push` trigger it cannot
   classify (a bare `push:`, `branches-ignore`, an inline `on:`) stops it with an error naming
   the file. It cannot detect a push of several commits in which only an earlier one matched the
   filter and no run was created. Pass the full
   40-character SHA; a short one matches no runs at all in `gh run list --commit`, which reads as
   nothing having failed.

   **If a run is missing, ask for it.** On 2026-11-30 a push to `main` produced `no-std` and
   `msrv` runs and **no `ci` run at all**, with all three workflows active and their triggers
   byte-equivalent — a miss on GitHub's side, not a configuration difference. `watch-runs` reports
   exactly which workflow never registered rather than watching only the single most recent run,
   which this push would have made `ci`'s — the old
   `gh run watch "$(gh run list --branch main --limit 1 ...)"` approach would have watched
   whichever of `no-std`/`msrv` was newest and exited zero, reading the missing `ci` run as a
   pass. All four push-triggered workflows carry `workflow_dispatch:`, so a missing run can be
   requested rather than coaxed out by pushing another commit:

   ```sh
   gh workflow run ci --ref main
   ```

**Neither of these makes a red `main` impossible** — only branch protection with a required check
would, and that in practice requires a pull-request flow, which this project has not adopted. The
hook narrows the window and the watch closes it late; the structural answer is a separate
decision.

### A `supply-chain` failure on an untouched dependency is not the implementer's (RFC 045 Amendment 1)

Every implementation handoff's required-evidence section should carry this line, so it does not
depend on one architect remembering to paste it into one handoff: **if `cargo xtask check` or
`release-gate` fails `supply-chain` on a dependency the slice did not touch, that is not a
defect in the slice.** Report it, and fix it with a **scoped** `cargo update -p <crate>` — never
a bare `cargo update`, which relocks every third-party dependency the workspace's own version
ranges permit (architect review 102; `--workspace is not optional` above). Do not treat it as
something to quietly work around, and do not wonder what the slice broke; an advisory reaching
`main` between pushes is normal maintenance, not an emergency a scheduled job needs to catch
(RFC 045 §2 — a scheduled run was proposed for exactly this and withdrawn, because the only
window in which an advisory reaches a user is a release, and `release.yml` already runs every
gate on every tag push).
