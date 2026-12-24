# Implementation handoff — RFC 078 (`0.33.0` slice S3)

**Architect, 2026-12-24. Not in force until the owner accepts RFC 078** and it has moved to
`rfcs/accepted/`. If it is still in `rfcs/proposed/`, stop.

**Start after** `rework-handoff-2.md` of RFC 077 is reviewed Go.

**Read first:** the RFC whole; RFC 029; RFC 015's policy table; RFC 061 and its amendments.

## Order — one commit each, each leaving the trunk green

1. **Failing tests** for every row of §2, kept with the commit that fixes each.
2. F2, the check (§3.1). Device and cluster users of `FloatScalar` follow from the supertrait.
3. F4, coverage (§3.3).
4. F3, the device box kernel (§3.2).
5. F7, constant iteration (§3.4). Compute all three parts of the criterion at the final sweep; a
   short-circuit would leave the work data-dependent.
6. F8, cancellation (§3.5). Test a cancellation raised during a sweep, not only between outer steps.
7. F9, the policy (§3.6).
8. **Documents and evidence:** rustdoc and crate READMEs for §3.4 to §3.6, `CHANGELOG.md` naming
   §4's six, the RFC 077 float baseline, the size figure.

Before pushing: `panic-audit`, and clippy over `xtask`.

## Stop and ask

A result under `EarlyExitAllowed` changes by a bit; an existing fixture's verdict changes; a fix
needs a public change the RFC does not list.

## Review request

`.git-exclude/review-requests/0.33.0-S3/REVIEW_REQUEST.md`.
