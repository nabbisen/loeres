# RFC 082: verification against the code

Architect, 2026-12-26, after the owner accepted the RFC. The test is the owner's philosophy: a clean,
safe, robust design whose users are not confused or misled. The traits were written out in throwaway
crates and compiled from a second crate, as a user would; the claims about today's code were read in
the source. The results are Amendment 1.

## The traits as first written

| a user's program | wanted | found |
|---|---|---|
| a custom `Objective` beside the blanket implementation | compiles | compiles |
| a problem **with** inequalities passed to `solve_box` | refused | **compiles** |
| `validate()` on the user's quadratic | compiles | **E0034, two methods** |
| a wrapper generic over number type and inner problem, forwarding `Objective` | compiles | **E0119, conflicts with the blanket** |

## The amended traits, against the library's `MatrixAccess`

| a user's program | wanted | found |
|---|---|---|
| a box quadratic, calling `solve_box`, `validate`, `variables`, `suggested_step_scale` | compiles | compiles |
| a constrained quadratic, calling `solve_constrained` | compiles | compiles |
| wrappers generic over the inner problem, of a quadratic and of a custom objective | compiles | compiles |
| a custom `Objective` | compiles | compiles |
| generic code over `QuadraticProgram`, naming `P::Scalar` | compiles | compiles |
| a problem with inequalities passed to `solve_box` | refused | refused, with the message in §3.1 |
| inequalities implemented on a problem that declares none | refused | refused, E0271 |
| the quadratic wrapper without the written `Scalar` bound | compiles | **E0308**; the limit in §3.1 |

## Other checks

| claim | found |
|---|---|
| `size_of::<SolverError>() <= 16` with a position | 20 bytes with `Option`s; 16 with row, column and a tag |
| a workspace with `new()` can be a `static` | no: E0015, a trait's `zero()` is not `const`. `filled(value)` compiles into a `static` |
| `WorkspaceFor` can be removed freely | RFC 005 requires a size report; only the constrained workspace has `WorkspaceFootprint` |
| RFC 003 is superseded only where listed | §3.5 forbids `Display` in `loeres`; it was not listed |
| `curvature_bounds` needs inequalities | it reads only the Hessian, so it can move to `QuadraticObjective` |
| the fault list covers every refusal | it missed duplicate entry, index out of range, evidence mismatch and a gateway's refusal |
| P4, P5, P6, P8, P9 | as stated |

## Device size

A firmware image calling one constrained solve at `(8, 4)`, `thumbv7em-none-eabihf`, `opt-level = "s"`,
LTO; `.text` plus `.rodata`. The `Display` used was a stand-in of the RFC's shape, so the last figure
is an indication and the first two are the claim.

| `loeres` | firmware | bytes |
|---|---|---|
| as released | does not format | 7,669 |
| `Display` and `Error` implemented | does not format | 7,669 |
| `Display` and `Error` implemented | formats an error once | 9,672 |
