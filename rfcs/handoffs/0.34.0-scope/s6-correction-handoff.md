# Implementation handoff — `0.34.0` slice S6, correction

**Architect, 2027-01-02.** RFC 081 §6, §0.10 and §0.11.
**Status. In force.** S6 is accepted and is complete with this.

Your two decisions are taken as you proposed, and both departures are accepted. `max_projection_sweeps`
was my mistake, and so is §1 below. With `Step::Uniform` every iterate still stays as it is.

## 1. A step over fixed point is never above the true one

The code in §2 of the S6 handoff was wrong, as you found. Take your option A: in `ratio`'s loop,
raise `r = v / x` and the half by one unit of rounding each, as `up` does.

**Test:** over `Q32<8>`, `<16>` and `<24>`, no step is above `1 / (Qⱼⱼ·sⱼ)` computed from the held
entries, on random `Q` with couplings from full to `1e-6`. It fails without the change. It replaces
the allowance of `N` units in the present test. With it, the documentation may say "never above".

Tried here on 300,000 steps for each type: 36, 17 and 11 above without it, none with it.

## 2. Two limits that are not written

In the rustdoc of `Step::PerVariable` and in both guides:

- **`infeasible` is proved less often near the tolerance, and after more sweeps.** Give your measured
  figures from §4 of the request, or a plain summary of them.
- **The two timing modes can disagree between `converged` and `not converged`**, mostly over fixed
  point, since constant iteration tests only the last point and that point can move. Neither answer is
  wrong. Say it also where the device `solve_constrained` speaks of the modes. Measured here over
  `Q32<16>`, 8 variables in units `1e2` apart, tolerances of 16 steps: 10 of 30 `converged` by early
  exit and not by constant iteration; with one step, no disagreement on the same problems. A larger
  `projection_tolerance` leaves fewer.

## 3. The size gate sees the new path

Keep the present pin, and pin a second figure under the same bound: the size reference built with
the step chosen at run time, 42,738 today. Without it, the growth of the new code is watched by
nothing.

## 4. Local runs on this machine

Other work runs here, and pausing only our own processes does not hold the 85 °C limit. Until the
owner says otherwise: locally, `fmt`, `clippy` and the tests of the changed crates, with
`CARGO_BUILD_JOBS=4`. Leave corpus-wide runs and before-and-after comparisons to CI, or ask first.
Report the peaks as you did.

## Report

A review request in `.git-exclude/review-requests/0.34.0-S6-correction/`.
