# Verification & Evidence

What the repository checks, how strongly, and what each result is allowed to
mean. This page introduces no claim of its own: every statement here summarizes a
gate that already exists, and each gate's own RFC is the normative source.

For how to run any of this locally, see [Local Development](development.md).

## Evidence classes

The distinction that makes the rest of the page readable:

| Class | What a green result means |
|---|---|
| **Enforced** | the assertion held, and a violation fails the gate |
| **Advisory / reporting** | a measurement was recorded; there is no threshold to fail |
| **Unavailable** | the gate could not run its subject, and says so — **never promoted to a pass** |

`unavailable` is not a soft pass, and the reverse is also true: it is not always
tolerated. Whether an absence is acceptable depends on whether it is expected by
design.

- A missing **maintainer-held corpus** — the architecture-review documents behind
  `review-evidence` — is legitimately absent from a clean extraction, so the gate
  reports `unavailable` and continues.
- A missing **tool** is an environment defect, so `supply-chain` reports
  `unavailable` **and fails** when `cargo-deny` is not runnable.

That asymmetry is deliberate. A gate that cannot tell the two apart either blocks
on a file it was never meant to ship or passes with nothing checked.

## The gate set

`cargo xtask check` is the developer aggregate. It runs **21** gates and
prints one summary line each, in this order. Each line below names the gate
and what it actually asserts.

| Gate | Class | Asserts |
|---|---|---|
| `host-check` | Enforced | the workspace type-checks on the host toolchain, all features (`cargo check`). It runs no tests |
| `workflow-files-required` | Enforced | every `.yml` under `.github/workflows` is one the release-evidence package already requires, so no workflow can exist outside the set a release records (7 today) |
| `zero-bleed` | Enforced | no forbidden server↔edge dependency edge exists |
| `no-std` | Enforced | the edge crates build for `thumbv7em-none-eabihf`, default features off, so none of them needs `std`. It does not catch a use of `alloc`: no gate does |
| `feature-matrix` | Enforced | the declared feature combinations build |
| `target-profiles` | Enforced (per profile class) | manifest-driven target builds; see the profile classes below |
| `check-rfcs` | Enforced | RFC folder/status agreement, index integrity, links, and no amendment inside a shipped RFC |
| `doc-currency` | Enforced | apex metadata, implemented scope, navigation, and a stale-phrase ledger |
| `review-evidence` | Enforced + corpus-dependent | every review citation resolves to a hash-pinned row; hash, coverage, and row-count checks when the corpus is present |
| `check-public-api` | Enforced | a source-level **token scan** (RFC 010): eleven forbidden tokens and `dyn AsCoreReport` in the public signatures of the three edge crates, two forbidden `SolverError` taxonomy tokens in `crates/loeres/src/error.rs`, seven runtime-leak tokens in `loeres-cluster`, and no empty public module in any published crate (RFC 055). **It keeps no symbol inventory** — see below |
| `panic-audit` | Enforced | the `no_std` production crates carry no `unwrap`, `expect`, `panic!`, `todo!`, or `unimplemented!` |
| `size-budget` | **Advisory** | records size measurements against a baseline; no threshold |
| `unsafe-audit` | Enforced | the core forbids `unsafe` |
| `supply-chain` | Enforced (fails when unavailable) | RustSec advisories, an exhaustive license allow-list, duplicate/wildcard bans, crates.io-only sources, and zero external dependencies per edge crate |
| `examples` | Enforced | each example builds under its declared feature set, **runs** to a successful exit, and its **resolved** graph carries no forbidden crate; each output block the book quotes is a byte-for-byte contiguous run of that example's output (RFC 035 §3.4) |
| `conformance` | Enforced | the smoke corpus, comparing the real device and cluster solvers; for the constrained (QP) kernels, closed-form optima with 1-3 halfspaces, an infeasible polyhedron asserting `NotConverged`/`NoProgress`, `m = 0` identity with RFC 016 on every solve fixture, and feasibility of every returned point. It also runs the adversarial suite with its known failures pinned (RFC 076), all on nearly parallel constraints, a conditioning limit of that geometry: a new failure, or a pinned one that starts passing, fails the gate, and a clean run reads `PASS (N pinned expected failures)`, never a bare `PASS`. `--suite extended` (RFC 031, larger sizes, exact-reference expected values) is reported with per-fixture difficulty figures and **not enforced** in this aggregate; `--suite adversarial`, run by itself, still exits non-zero on the pinned failures |
| `differential` | Enforced | every numerical solve kernel has a registered randomized differential test (or a reasoned exemption), the named test exists, and the registry and the code agree in both directions; it checks the discipline is present, not that a reference is sound |
| `link-audit` | Enforced | every relative Markdown link resolves |
| `published-metadata` | Enforced | the artifact a crates.io user receives: internal dependency requirements equal the workspace version; each crate's `LICENSE` is byte-identical to the workspace one; keywords and categories are valid; no packaged README has a relative link; every feature label names a declared feature (RFC 036) |
| `doc-build` | Enforced | the API reference builds under `-D warnings` (RFC 036). It omits `--cfg docsrs`, which needs nightly |
| `bench-baseline` | Enforced | the RFC 037 counted-work baseline on the host target: every pinned point on both paths, the pinned set against the corpus, the device footprint against RFC 027, and the rows the counted-work example prints |

**What `check-public-api` does not assert, stated rather than implied.** No
gate records which symbols a published crate exposes. A public item added or
removed without one of those tokens passes every gate, and catching it is
architecture review's job, not a gate's. This project therefore makes **no
claim** that its public surface cannot change silently — the claim it does
make is the scan above. The mechanism that would hold the stronger claim is
`rustdoc`'s JSON output or `cargo public-api`, and both need a nightly
toolchain beside the stable channel this project pins: measured 2026-12-15,
`cargo rustdoc -p loeres -- -Z unstable-options --output-format json` exits
**101** on `rustc 1.100.1`. Decided 2026-12-15; the deferral that carried
the question is retired rather than renewed.

`target-profiles` is manifest-driven and its profiles carry their own classes:
**mandatory** profiles fail the aggregate on a missing target or failed command,
**advisory-installed** profiles report `unavailable` when an optional target is
not installed, and **documented-only** profiles are listed without compilation. A
profile appearing in the manifest does not mean it was executed.

## Claims that are deliberately kept apart

Two pairs of adjacent-sounding results that mean different things.

**Dependency reachability is not bare-metal buildability.** The `examples` gate
proves a device integrator reaches no server-side crate — read from the
example's resolved dependency graph, against its own lockfile, because the
examples are excluded from the workspace so that graph cannot be an artifact of
feature unification with a sibling. It says nothing about whether the example
would link on a microcontroller. That claim is `no-std`'s, against
`thumbv7em-none-eabihf`. An example is a host program and its own `main` may use
`std`; the edge crates remain `#![no_std]` with no `alloc` regardless.

**Panic-averse is not panic-free.** `panic-audit` scans for panicking
constructs, the core forbids `unsafe`, and the public solve paths use fallible
access rather than indexing. That is panic-averse evidence. No entrypoint is
documented as formally proven panic-free, and no such claim may be inferred from
a passing gate.

## Review evidence is evidence, not authority

Normative documents cite architecture reviews by number, and
`rfcs/review-evidence-index.md` pins each one's identity by SHA-256 so a citation
resolves to a named artifact rather than an unreachable file.

A review is evidence that a decision was considered — never the source of its
authority. Design authority rests with the architect role and approval with the
project owner. Each row records the **author tier** it was requested under, from
a closed set, captured at request time and never reconstructed from a filename or
from a review's own self-description.

## The release candidate gate

`cargo xtask release-gate` is not an everyday alias. On a clean tracked revision
it runs the ordered source suite, builds a tracked-input archive, validates its
paths, types, exact file set, and SHA-256, then repeats the applicable suite
inside a gate-owned clean extraction — so the gates are proven against **the
source archive** a consumer may download, not only against the working tree.

A passing local dry run is not tagged-release evidence, and neither mode
publishes crates or creates a release. Tagged CI additionally proves that the
peeled canonical tag equals `HEAD`.

What this does not cover is the installed artifact — the `.crate` a `cargo
install` or a dependency's own build actually receives from the registry,
which is packaged separately and never checked here. `cargo xtask
published-identity` closes that gap with two digests per published crate (RFC
066): the **package SHA-256**, of the `.crate` file itself, which is what a
consumer's own `cargo` verifies against the registry's `cksum`, but
reproducible only with the cargo version that produced it; and the **content
SHA-256**, of a manifest over every file the `.crate` extracts to, which is
the cross-environment identity two different cargo versions agree on even
when their `.crate` bytes do not. Both are recorded in the release's own
`CHANGELOG.md` entry. A released entry's heading, date and body claims are
fixed at the cut and are what the release page carries; its status line and
identity block are completed once, afterwards, since neither fact can exist
before the release ships and is published; and a body claim is corrected
only when a later event falsifies it, in place and dated, never rewritten to
say something different about the same facts. `doc-currency` asserts the
second of these — that a released-and-published entry carries exactly one
identity block — but not the first or the third, which are claims about this
project's own process rather than about the artifact.

**Each digest has an audience and a command a reader can run on their own
download, with no clone of this repository, no `xtask` and no tag** (RFC 068
S1) — the published `.crate` carries the published `.cargo_vcs_info.json`, so
both recorded digests reproduce from a download alone.

The **package** digest is what a consumer's own `cargo` verifies. One form
hashes the downloaded file directly:

```text
sha256sum loeres-X.Y.Z.crate
```

— substituting the released `X.Y.Z`. That value should equal the **package**
SHA-256 recorded in that release's own `CHANGELOG.md` entry. **This proves
the bytes you have in hand match the record** — it says nothing about
whether the registry still serves those same bytes to the next person who
downloads them.

A second form reproduces the same *value* without downloading the crate at
all, by fetching its sparse-index entry and reading the `cksum` field for
the released version:

```text
curl -s https://index.crates.io/lo/er/loeres | grep '"vers":"X.Y.Z"'
```

— substituting the released `X.Y.Z` for the line to read. That `cksum`
should equal the same **package** SHA-256. **This is a different assurance
from the first form, not a second way to the same one**: it proves the
*registry's own claim* matches this project's record, and says nothing
about any file you have — running only this form, without having
downloaded anything, confirms what the registry says, not what you
received. This command reproduces `published-identity --against-registry`'s
own assertion for one crate; it is a convenience that confirms what this
project already asserted, not a second authority, and it says nothing about
whether the registry still serves those bytes later (RFC 066 §2.6).

The **content** digest is the cross-environment identity two different
cargo versions agree on even when their `.crate` bytes do not. Its reader
form extracts the download and hashes a manifest of `sha256  path` lines
over every file, sorted bytewise by path with the `<name>-<version>/` root
prefix stripped — the same algorithm the architect's own tooling runs:

```text
tar -xzf loeres-X.Y.Z.crate
cd loeres-X.Y.Z
find . -type f | sed 's|^\./||' | LC_ALL=C sort \
  | while IFS= read -r f; do printf '%s  %s\n' "$(sha256sum "$f" | cut -d' ' -f1)" "$f"; done \
  | sha256sum
```

`LC_ALL=C sort` is load-bearing: a locale collation produces a different file
order, and a different order produces a different digest that looks like a
mismatch in this project's record when nothing is actually wrong. The result
should equal the **content** SHA-256 recorded for the same crate and
version.

This project's own pre-publication reproduction of these same two digests is
an architect's procedure, not a reader's, and is documented in [Local
Development](development.md) where internal procedures live, not here.
`cargo xtask published-identity --against-registry` closes one further link,
and runs from `main` at any time with no splice and no tag checkout (RFC 068
S2): that the recorded **package** digest equals the registry's own `cksum`
for the newest published version, and that version is not yanked — the value
`cargo` itself verifies on every download, so this is what the registry can
actually confirm. The **content** digest has no index counterpart; checking
it means downloading the `.crate` and hashing the manifest above.

The conformance corpus runs from the published package, not only from this
checkout (RFC 067 S4): `loeres-cluster` and `loeres-device` each carry their
own byte-identical copy of the `conformance/smoke` fixtures their own
in-package tests can assert — all 28 for `loeres-cluster`, the
`device-reference-smoke` subset of 20 for `loeres-device`. `loeres-device`'s
copy needs the `owned-arrays` feature, since that is what gates the kernels
under test; a plain `cargo test` reports a failure naming the command instead
of a quiet, empty pass, because an empty run is not a reader learning the
corpus runs, it is the corpus not running. After extracting a published
`.crate`, run:

```text
cargo test -p loeres-cluster --test conformance_smoke
cargo test -p loeres-device --features owned-arrays --test conformance_smoke
```

To check a release's source against the identity this project publishes, run

```text
git archive --format=tar X.Y.Z | sha256sum
```

against that tag and compare the result with the anchor printed on the
release's own page. That value is the cross-environment identity of the source
artifact's content and layout (RFC 028): the same in CI and in any correct
local rebuild.

**No source archive is attached to a release** (RFC 056 §1): GitHub's own
"Source code" downloads are generated by GitHub, are not that identity, and
each release page says so. There is no file of this project's own to download
and compare, which is why the command above is the check.

## What none of this establishes

Read [Terms of Engineering Use](https://github.com/nabbisen/loeres/blob/main/TERMS_OF_USE.md)
before relying on any of the above. No artifact in this repository — no test
result, gate output, release evidence bundle, or conformance fixture —
constitutes evidence of compliance with any functional-safety or medical-device
standard. Producing certification evidence is the integrator's responsibility.
