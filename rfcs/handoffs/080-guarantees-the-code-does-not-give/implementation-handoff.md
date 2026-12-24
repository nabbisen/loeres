# Implementation handoff — RFC 080 (`0.33.0` slice S6)

**Architect, 2026-12-24. In force:** the owner approved RFC 080's Amendment 1 and this slice. The RFC
is at `rfcs/accepted/080-guarantees-the-code-does-not-give.md`.

**Read first:** the RFC whole. §2 gives each case and §3 what to say instead.

**No numerics change.** No result, exit status or signature moves. The only behaviour is two
command-line messages.

## Order — one commit each, each leaving the trunk green

### 1. M1, the wrong advice, first

A non-zero row whose sum of squares is below `f64::MIN_POSITIVE` (zero or subnormal) gets its own
detail, in place of the in-solve overflow sentence. New constant in `contract`, the book, the gate
and that module's stated count. Both files, failing first:

```toml
[problem]
quadratic = [1.0, 0.0, 0.0, 1.0]
linear = [0.0, 0.0]
lower = [0.0, 0.0]
upper = [1.0, 1.0]
constraint_matrix = [1e-200, 0.0]   # second file: [1e-160, 0.0], rhs -1.0, initial [1.0, 1.0]
constraint_rhs = [1.0]
```

### 2. M2, the step refusal

> `` `[config].step_scale` is at or above `2` divided by the largest diagonal entry of `quadratic`
> (or `quadratic_diag`). A step that large can diverge, so this door refuses it, even where a bound
> would have held it (RFC 032); omit the key to let this door compute one from the problem ``

### 3. The documents, with a test for each case

The sites found so far. **Search for each claim yourself too, and list what you add.**

| | sites |
|---|---|
| G2 | both user guides (*"leaves exactly where it was is optimal"*); `CHANGELOG.md`, *"It holds only of a step that moves nothing"* |
| G3 | `TERMS_OF_USE.md` (*"**exact**"*); `README.md` (*"feasible and stationary"*); the three crate READMEs; both guides, including *"leaves the answer exact"* |
| G4, G5 | `TERMS_OF_USE.md`; `loeres/src/problem.rs` (table and `suggested_step_scale`); both `solve/constrained.rs`; the three crate READMEs; both guides; `docs/src/cli.md` |
| G6 | `README.md`; `docs/src/cli.md` |
| G7 | `TERMS_OF_USE.md`; both `solve/constrained.rs`; both guides; `docs/src/cli.md`; `docs/src/architecture.md` |
| G8 | `loeres/src/problem.rs` (*"never understated"*); both `solve/constrained.rs`; `docs/src/cli.md`, the two sentences on `max_constraint_violation` and status `0` |
| G9 | both `solve/constrained.rs`, on `projection_max_sweeps` |
| G10 | `docs/src/threat-model.md`; `crates/loeres-cluster/README.md` |
| G11 | `loeres-backend-std/src/dense.rs`; check what `sparse.rs` does before wording it |
| G12 | `docs/src/introduction.md` |
| G13 | `ROADMAP.md`; `docs/src/threat-model.md` |

Sentences about **cache** evidence never skipping the iterate scan are true; leave them.

Add one changelog paragraph.

## Stop and ask

A sentence can be made true only by changing numerics; a second claim of this kind that the RFC does
not list and that is not a wording matter; a new dependency.

## Review request

`.git-exclude/review-requests/0.33.0-S6/REVIEW_REQUEST.md`. Include the output of the two messages,
and each sentence changed. Run `cargo xtask check` on the final commit.
