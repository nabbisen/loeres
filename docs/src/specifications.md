# Specifications & RFCs

This book is a curated summary. The **authoritative design source-of-truth**
lives in the repository, not in the rendered book — it is maintained as raw
documents that the RFCs and this book are derived from. Maintainers and
contributors edit those documents directly; readers can browse them here.

> Release-local repository paths below are the normative review locations.
> Default-branch web links are labeled navigation to moving development state;
> they are not the sole source for a tag or extracted release.

## Release currency

This is the one home for release currency. The README links here (RFC 035 §3.3).

> **Release currency metadata.**
> This tree: **0.34.0**.
> Last reconciled repository release: **0.33.0**.
> Implemented scope: **RFCs 001-046, 048-068, 071-072, 074-080**.
>

> **Publication status.** A repository release is *distributed* when its tag is
> accepted by the authoritative remote and the tagged CI `release-gate` job
> succeeds, and *published* when its version is in the crates.io index for every
> publishable crate. The two are independent, and the table below records both.
> The table's `Shipped` column is the distribution date, not the tag date.

| Repository release | Shipped | Carries RFCs |
|---|---|---|
| `0.20.2` | 2026-07-30 | 001-021 |
| `0.21.0` | 2026-09-12 | 001-026 |
| `0.21.1` | 2026-09-24 | 001-029 |
| `0.21.2` | 2026-09-24 | 001-030 |
| `0.21.3` | 2026-09-24 | 001-033 |
| `0.22.0` | 2026-09-24 | 001-034 |
| `0.22.1` | 2026-10-07 | 001-036 |
| `0.22.2` | 2026-10-07 | 001-037 |
| `0.22.3` | 2026-10-07 | 001-040 |
| `0.23.0` | 2026-10-08 | 001-042 |
| `0.24.0` | 2026-10-08 | 001-044 |
| `0.24.1` | 2026-10-31 | 001-046, 048-052 |
| `0.24.2` | 2026-10-31 | 001-046, 048-053 |
| `0.25.0` | 2026-11-24 | 001-046, 048-055 |
| `0.25.1` | 2026-12-01 | 001-046, 048-056 |
| `0.25.2` | 2026-12-03 | 001-046, 048-057 |
| `0.26.0` | 2026-12-05 | 001-046, 048-060 |
| `0.27.0` | 2026-12-05 | 001-046, 048-062 |
| `0.27.1` | 2026-12-06 | 001-046, 048-063 |
| `0.27.2` | 2026-12-07 | 001-046, 048-063 |
| `0.28.0` | 2026-12-09 | 001-046, 048-064 |
| `0.29.0` | 2026-12-09 | 001-046, 048-064 |
| `0.29.1` | 2026-12-10 | 001-046, 048-065 |
| `0.30.0` | 2026-12-11 | 001-046, 048-066 |
| `0.30.1` | 2026-12-12 | 001-046, 048-067 |
| `0.30.2` | 2026-12-12 | 001-046, 048-068 |
| `0.31.0` | 2026-12-15 | 001-046, 048-068, 071 |
| `0.31.1` | 2026-12-19 | 001-046, 048-068, 071-072 |
| `0.32.0` | 2026-12-20 | 001-046, 048-068, 071-072 |
| `0.32.1` | 2026-12-21 | 001-046, 048-068, 071-072 |
| `0.32.2` | 2026-12-22 | 001-046, 048-068, 071-072, 074 |
| `0.33.0` | 2026-12-25 | 001-046, 048-068, 071-072, 074-080 |

**What a version number meant before 2026-12-19.** Releases in the table above dated before
that day were numbered under a narrower test, one that asked only whether a change added public
surface or broke a caller, without counting printed output as part of that surface. `0.31.1`,
`0.21.1` and `0.6.3` are the clearest cases: each added something a user could observe —
respectively, fifteen new printed sentences, an entire problem class, and a published crate's
rename — and each shipped as a patch under that test. Nothing is yanked and no release is
withdrawn; the artifacts named above are correct, and what was wrong is the signal a patch
number sends. The test was corrected on 2026-12-19 and applies from `0.32.0` forward.

**What is on crates.io.** The newest published version of every Loeres crate is `0.33.0`,
published on 2026-12-26, carrying RFCs 001-046, 048-068, 071-072, 074-080. `0.33.0` corrects
places where the library or the binary reported a success, or a check, that was not so, and
withdraws promises the code does not keep. A `Q32` solve no longer returns an answer computed
from a clamped value, and the command line prints a small number as small rather than as zero.
`converged` does not mean that the point is close to the optimum. The release has breaking
changes: read its `CHANGELOG.md` entry before upgrading. `0.32.2` was not published.
`0.32.1` before it moves nothing a user can type: no public API, no printed output and no exit
status changes. It repairs four checks that
reported on something other than what they were named for, the most visible of which let `0.32.0`
be tagged while its own changelog heading still read `unreleased`, so that release's page
published the word as its title. `0.32.0` before it gives the report one rule for printing every
number — plain for `0` and for any magnitude in `1e-4 ..= 1e6`, scientific outside it — where
seven sites each chose their own, so a script reading those lines no longer meets a format that
depends on which line it read. It also prints the kernel's heuristic sign that a problem may have
no feasible point, but only when the kernel finds one and never as its own negation; there is
still no `Infeasible` status and no proof of infeasibility either way. The book stopped promising
a machine-readable rendering that was never planned, and the door survives a reader that stops
listening instead of panicking outside its own documented status set. In `0.31.1` every refusal the
command-line door can reach from a problem file names the condition that caused it rather than
printing the class it belongs to — **fifteen** new sentences, eighteen in all, measured by counting
the door's own detail constants at each tag (`0.31.0` carried three). Five codes printed bare
before, and one of them was false about the file it refused, telling a reader whose every value was
finite that their input was not. No exit status moves, so a script that read `3` or `4` from such a file still
reads it; a script that matched the bare line by exact string does not. `0.31.0` before it is the
first release in which the door refuses a problem outside the class this project solves, rather
than answering it: a `quadratic` that is not symmetric, or not positive semidefinite, exits `3`
with a detail naming what is wrong. A script that read exit `0` from such a file reads `3` from
`0.31.0`. Before it, `0.30.1` adds no capability and moves no API; it closes the gap `0.30.0`
opened. `0.30.0` recorded twelve SHA-256 digests a user can
read, and nothing asserted that they match what the registry actually serves — that link was
closed by hand. `cargo xtask published-identity --against-registry` now compares every recorded
package digest against the sparse index's own `cksum` and asserts the version is not yanked, and
the two crates whose packages can assert the conformance corpus now carry it, so `cargo test`
inside an extracted `.crate` runs those fixtures instead of none. `0.30.0` before it adds one
thing a user can
type — `loeres --version` and `loeres -V` print the version you installed instead of exiting
`2` — and it makes the packages themselves checkable: this release's entry records two SHA-256
digests per published crate, the `.crate` file a download receives and a manifest over its
extracted files, both reproducible from the tag with `sha256sum` and `tar` alone. The
`loeres-cli` package also carries the fixtures its own tests need, so `cargo test` inside an
extracted `.crate` passes every target instead of failing two. `0.29.1` before it adds no
capability and moves no API: the output the `loeres` binary prints for the door chapter's own
example is now asserted against the binary itself rather than checked by hand, and that chapter
gains a §7 naming the `loeres` traits its `[problem]` keys carry. The assertion reads the
chapter from the repository, so it runs from a clone or from the release archive and not from
the package this table describes. `0.29.0` before it narrows `loeres-cli`'s
published surface to the one it was designed to have: its `cli`, `read` and `solve` modules
are private, and `loeres_cli::run()` plus `loeres_cli::contract`'s eleven constants replace
them. The binary, its name and its usage are unchanged, and the other five crates moved only
their version strings — so moving a requirement from `"0.28"` to `"0.29"` compiles
unchanged unless it imported `loeres_cli::read` or `loeres_cli::solve`. `0.28.0` before it is
the first release reachable **without Rust and without a clone of
this repository**: `cargo install loeres-cli` installs a binary named `loeres`, which reads
a TOML problem file and prints the answer and every setting it used. `loeres` itself gains
exactly two items, `RefusalClass` and `refusal_class`, so a dependent upgrading from
`0.27.0` compiles unchanged. `0.27.0` before it is the first release in which **positive
semidefiniteness is checkable**: `require_positive_semidefinite` joins `require_symmetric`, and a
`Q` with no minimum is refused with `UnsupportedProblemStructure` rather than answered. It is an
`LDLᵗ` test with symmetric pivoting, bounded `DivisibleScalar + MetricScalar` so the fixed-point
`Q32` path would get the same verdict as `f64` (RFC 077 later found that it did not, and from
`0.33.0` the check takes only `f32` and `f64`, `Q32` having its own). It is **opt-in and never
runs inside a solve loop** — a caller who does not ask for it sees no behavioural change. Its one documented limit:
the near-zero-pivot row bound admits indefiniteness of order `√(n·ε)·maxᵢ|Qᵢᵢ|` when two or more
diagonals vanish together, which RFC 047 §2.2's mandatory box keeps from producing unbounded
descent. `0.26.0` before it is the first release whose declarative problem format can state a
**general `Q`** rather than only a diagonal one, adding `ValidationScope::SYMMETRY`,
`require_symmetric` and `refusal_vocabulary_case`.
`0.25.2` changes **no library code at all** — RFC 057 moved this project's own release machinery
out of its gated CI workflow — so its packaged source is `0.25.1`'s apart from version strings,
and upgrading from `0.25.1` cannot change what a caller compiles against. In `0.25.1`,
`loeres-device`'s dependency on `loeres-backend-static` became **optional**, gated by the
`owned-arrays` feature: no public API changed, but a caller that reached `loeres-backend-static`
*through* `loeres-device` without `owned-arrays` must now depend on it directly. `0.25.0` before
that **removes four public paths** that declared no items — `loeres_backend_std::{adapter, batch,
view}` and `loeres_device::diagnostic` — which is why that one is a minor. A dependent on
`loeres = "0.24"` is unaffected by any of these, because Cargo resolves that requirement to
`>=0.24, <0.25` and will not offer `0.25.x`; moving a requirement to `"0.25"` is a deliberate
step, and the only code it breaks is an import of one of those four modules, which could never
have imported anything from them.

**If you use `Q32` with the constrained kernel, move your requirement to `0.24`.** `0.24.0`
fixes an infeasibility-evidence predicate that could manufacture a false "this problem is
infeasible" diagnosis under a bounded scalar (RFC 043). Because `0.24.0` is a minor, a
dependency pinned at `loeres = "0.23"` resolves to `>=0.23.1, <0.24.0` and will not pick the
fix up from `cargo update` alone. Nothing in `0.24.0` breaks a caller.

`0.21.0` through `0.22.0` were tagged and distributed but never published, and they stay
that way: crates.io does not require contiguous versions, and `0.22.1` supersedes all of
them. Before `0.22.1` the newest published version was `0.20.2`, which predates RFC 027
entirely — anyone who installed Loeres from the registry between 2026-07-30 and
2026-10-07 has a release without a quadratic-program contract and should upgrade.

The apex specifications' currency blocks are the normative record; see
the RFC index (`rfcs/README.md`) for the RFC states.

### Historical release notes

**v0.20.0 — Trusted/cache conformance hardening.** RFC 017 extends the enforced `conformance/smoke/` corpus with validation-cache fixtures for cache hit/miss, insufficient scope, stale/wrong evidence, current-iterate scan retention, hot-loop numerical-domain retention, and reusable-cache insertion rejection. Runtime crate APIs are unchanged.

At the 0.20.x line the shipped contracts were `000`–`021`. The list has grown since; the RFC index (`rfcs/README.md`) is current.

## Specifications (`docs/specs/`)

> **Currency notice.** The apex trio carries RFC 024's ordinary post-release
> block: this tree's identity and the release this documentation was last
> reconciled against, never release status. On conflict, stop affected
> public-boundary work rather than silently choosing code or prose. See the
> [Architecture Recovery Roadmap](recovery-roadmap.md).

- Requirements (release-local): `docs/specs/loeres-requirements-v1.md`
  ([moving-branch navigation](https://github.com/nabbisen/loeres/blob/main/docs/specs/loeres-requirements-v1.md)).
- External design (release-local): `docs/specs/loeres-external-design-v1.md`
  ([moving-branch navigation](https://github.com/nabbisen/loeres/blob/main/docs/specs/loeres-external-design-v1.md)).
- Detailed roadmap (release-local):
  `docs/specs/loeres-roadmap-milestones-v1.md`
  ([moving-branch navigation](https://github.com/nabbisen/loeres/blob/main/docs/specs/loeres-roadmap-milestones-v1.md)).

## RFCs (`rfcs/`)

- RFC index (release-local): `rfcs/README.md`
  ([moving-branch navigation](https://github.com/nabbisen/loeres/blob/main/rfcs/README.md)).
- RFC lifecycle policy (release-local):
  `rfcs/done/000-rfc-lifecycle-policy.md`
  ([moving-branch navigation](https://github.com/nabbisen/loeres/blob/main/rfcs/done/000-rfc-lifecycle-policy.md)).
- Recovery and release-finalization RFCs (release-local): `rfcs/done/` — RFC
  019, RFC 020, and RFC 021 are implemented and shipped in repository release
  `0.20.2`.
- [Accepted RFCs on the moving development branch](https://github.com/nabbisen/loeres/tree/main/rfcs/accepted)
  — navigation only; use the release-local path for normative review.
- [Proposed RFCs](https://github.com/nabbisen/loeres/tree/main/rfcs/proposed) — review-active designs; none currently.

## Contributing

If you want to propose or implement a design change, start with
[`CONTRIBUTING.md`](https://github.com/nabbisen/loeres/blob/main/CONTRIBUTING.md),
which explains the design-first workflow and the RFC process.
