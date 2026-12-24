# Implementation handoff — RFC 078 (`0.33.0` slice S3)

**Architect, 2026-12-24. In force:** the owner accepted RFC 078 on 2026-12-24, and it is at
`rfcs/accepted/078-a-claim-is-made-only-about-what-was-checked.md`. **Read Amendment 1 first:** it
changes §3.3 to §3.6.

**Start now:** RFC 077's slice is done (review 217).

**Read first:** the RFC whole; RFC 029; RFC 015's policy table; RFC 061 and its amendments.

## Order — one commit each, each leaving the trunk green

1. **Failing tests** for every row of §2, kept with the commit that fixes each.
2. F2, the check (§3.1). Device and cluster users of `FloatScalar` follow from the supertrait.
3. F4, coverage (§3.3), with the `Option` accessors and `ValidationScope`'s `Debug`.
4. F3, the device box kernel (§3.2).
5. F7, constant iteration (§3.4). Compute all three parts of the criterion at the final sweep; a
   short-circuit would leave the work data-dependent.
6. F8, `x` after an error (§3.5): cancellation in the cluster constrained kernel, and the check before
   the first write in both box kernels. Test a cancellation raised during a sweep, not only between
   outer steps.
7. F9, the policy and `Cached` (§3.6).
8. **Documents and evidence:** rustdoc and crate READMEs for §3.4 to §3.6, `CHANGELOG.md` naming
   §4's eight, the float baseline, the size figure. Compare floats with
   `.git-exclude/review-requests/0.33.0-S2/baseline/float-after-review-216.txt`, not with
   `float-before.txt`.

Before pushing: `panic-audit`, and clippy over `xtask`.

## Stop and ask

A result under `EarlyExitAllowed` changes by a bit; an existing fixture's verdict changes; a fix
needs a public change the RFC does not list.

## Review request

`.git-exclude/review-requests/0.33.0-S3/REVIEW_REQUEST.md`.
