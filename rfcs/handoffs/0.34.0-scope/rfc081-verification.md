# RFC 081: verification before proposal

Architect, 2026-12-26. The test is the owner's philosophy: a claim the tool makes must be one a user
can rely on. RFC 082 was verified after it was accepted and needed two amendments, so this was done
first.

## How

- A Python copy of the cluster constrained kernel. On a three-variable problem it returns the same
  point as the built tool, bit for bit, in the same 45 iterations.
- Exact rational solutions, by enumerating active sets, as the reference for right and wrong.
- A Rust copy over the library's own scalar traits, for `f64`, `f32` and `Q32<16>`.
- A crate compiled against `loeres` for the trait methods of §8: a custom objective, a wrapper of
  one, a wrapper of a quadratic and generic kernel code all compile.

The programs are kept locally under `.git-exclude/prototypes/rfc081/`. They are not published.

*Right* and *wrong* count `converged` verdicts. Right is within `1e-6` of the exact solution over
`f64`, `2e-3` over `f32` at tolerance `1e-4`, and `5e-3` over `Q32<16>` at 16 steps.

## What changed while verifying

| first idea | what was found | in the RFC |
|---|---|---|
| a price for a row within `projection_tolerance` of its limit | rows just outside lost their price | §3 rule 2 |
| one rounding allowance | prices carry the projection's error: of 200 linear programs, 160 were confirmed with 8 units and a row's limit read narrowly, 198 with 64 units and §3's rule 2 | §3, two parts |
| the projection's prices as they are | with a step 100 times too small, 31 of 100 confirmed (today 87) | refinement: 86 |
| a step of `1/(n·Qⱼⱼ)`, from the plan | safe, but slower than one step on equal units | the coupling rule, §6 |

## The test for `converged` (final rule)

| | right | wrong |
|---|---|---|
| 30 problems each, box, rows, linear, linear with rows, three number types, both step kinds | every one, but 2 refused (`Q32`, linear with rows) | 0 |
| 200 linear programs with rows | 200 (today 200) | 0 |
| one step `1/U`, twelve families with today's rule beside | the same as today in each | 0 |
| one step 100 times too small | fewer on three quadratic families; equal on linear | 0 |

The plan's examples that print `converged` wrongly today are refused with one step, and solved in one
iteration with a step per variable. The nearly-cancelling one converges wrongly with both, as RFC
081 §3 says.

## The proof of infeasibility

Against exact arithmetic, on systems built to be empty, barely empty, and feasible with no width:

| | with the rounding allowance | without it |
|---|---|---|
| false proofs, `f64` / `f32` / `Q32<16>` | **0 / 0 / 0** | 22 / 17 / 30 |

Detection figures are in RFC 081 §5.

## The bound

1,306 points against the exact minimum: below the true difference 39 times without the rounding
margin, never with it.

## Not verified

- No kernel was changed. Device code size and the time the tests add to a solve are not measured.
- Sizes are small: up to eight variables and three rows. Large or sparse problems were not tried.
- The problems are random or constructed, not taken from users.
- The convexity check's cost in §7 is from the operation count, not measured.
- The test was run on quadratics only. For a custom objective it is the same test by evaluation; its
  cost, and testing only once the step is small, were not run.
- The underflow floor of the proof was not exercised.

## §6, tried on the kernel before its handoff (2027-01-01)

The first verification used a copy of the kernel and problems in which every variable had curvature.
This one patched a per-variable step and a weighted projection into the cluster kernel of the day.
The programs are under `.git-exclude/prototypes/rfc081/s6/`.

Each figure counts `converged` verdicts that match a reference, of 20 problems, at most 2,000
iterations of 1,000 sweeps. "One step" is `1/U`, what the tool takes today.

**Variables in different units, every one with curvature** (`f64`):

| family | 4 variables, one step / per variable | 20 variables, one step / per variable |
|---|---|---|
| same units | 20 / 20 | 20 / 20 |
| units 100 apart | 6 / 20 | 0 / 20 |
| units 10,000 apart | 2 / 20 | 0 / 20 |
| coupling 0.99 | 1 / 19 | 0 / 13 |

**Variables with no curvature** (`f64`, 20 curved variables, 10 rows, box of width `1e4`,
units 100 apart; `§6` is the rule as approved, `rows` is Amendment 10's):

| family | one step | §6 | rows |
|---|---|---|---|
| a slack in each row, cost 1 | 0 | 0 | 20 |
| a slack in each row, cost 100 | 0 | 0 | 20 |
| minimise the largest | 0 | 0 | 20 |
| a helper variable in rows only | 0 | 11 | 19 |

In like units one step solves these too (19 or 20), as does `rows`; `§6` solves 0 of the first
three. Over `f32`, the slack of cost 100 in mixed units is solved 5 of 20 times (one step 0).

**A little curvature** (`f64`, 6 curved variables, 4 rows, box of width `1e4`, like units):

| the flat variable | one step | per variable |
|---|---|---|
| slack, curvature `1e-8`, `1e-4` or `1e-2`, cost 100 | 20 | 0 |
| the largest value, curvature `1e-4` | 20 | 0 |
| a helper, curvature `1e-8` | 16 | 8 |

Two repairs were tried and left out: capping by the rows every variable whose curvature cannot turn
its slope inside its box, which solves the slacks at `1e-8` and not the largest value at `1e-4`; and
dividing all steps by the largest in the projection, which helps one `Q32<16>` family (19 of 20
against 0) and destroys mixed units there (1 of 20 against 20).

**The stopping test.** Over `f64` the old and new readings of a multiplier's change give the same
counts. The new one is better in two quantised cases (18 against 15 of 20 over `Q32<16>` with
coupling; 40 against 38 of 40 over `f32` with mixed units and rows) and worse in none seen.

**Linear programs** (no curvature at all), where the rows rule leaves §6's: over `f64`, in like
units with a narrow box, a step of 1 for all does better (17 against 11 of 19 at 20 variables).

**Not verified.** The device kernels, and `ConstantIteration`; a custom objective's own steps; the
tool's second solve (no code); running time, which was not measured; more than 30 variables or 10
rows; the families of §6's table as written there; box problems with a flat variable, which the
argument of §6 covers and no run here did.
