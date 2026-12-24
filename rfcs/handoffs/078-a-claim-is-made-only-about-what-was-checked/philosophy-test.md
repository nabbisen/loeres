# RFC 078 against the owner's philosophy

**Architect, 2026-12-24.** Asked for by the owner on accepting the RFC. The two tests:

1. *finally clean, safe and secure, and robust and sophisticated design*;
2. *APIs and UI/UX for users not to be confused by or misunderstand*.

Each part was read against the code it changes, asking of every type and method a user meets: what
would they believe after reading it, and is that so?

| part | verdict | |
|---|---|---|
| §3.1 the semidefiniteness check | passes, with one addition | An indefinite matrix could still be answered `Overflow`, which reads as a range problem and not as a verdict. |
| §3.2 the device box | passes | The same errors as the constrained kernel. |
| §3.3 coverage | **failed** | `symmetry()` says *unrepresentable by construction* after nothing was checked, and the design copied it. A silent default must not be a claim. |
| §3.3 the refusal | **failed**, smaller | A `MissingCoverage` refusal printed two numbers. |
| §3.4 constant iteration | **failed**, one case | A `Q32` row satisfied past the range was still skipped. |
| §3.4 its cost | passes, stated better | Safety turns on the worst case, which does not change. The accepted text did not say so. |
| §3.5 `x` after an error | **failed** | Two rules for two kinds of kernel. A user cannot be expected to remember which. |
| §3.6 cached evidence | **failed** | `Scanned` for a scan this solve did not run and Loeres cannot verify. Documenting it is not enough for a record whose purpose is to say what happened. |

All failures are corrected in Amendment 1. Two of the corrections are breaking changes, which the
acceptance did not cover: `symmetry()` returning `Option`, and the `Cached` variant. The owner
approved both on 2026-12-24.

## Found and not fixed here

Both are confusing and neither states something false once its documentation is read. They go to
`0.34.0`'s usability work, recorded in the release plan.

- `BatchItemOutcome::Solved` also carries a report that says `NotConverged`.
- A `NotApplicable` record does not satisfy a required scope, although the property holds.

## What the test does not establish

It is the architect testing the architect's own design. Nothing here was built or run, except that
the code it reasons about was read.
