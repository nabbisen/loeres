# RFC 058 — the correlated-`Q` fixture: implementation handoff

**Authority.** `rfcs/accepted/058-a-format-that-can-state-the-class-we-claim.md`
**`## 0.6 Amendment 6`** (2026-12-04), which authorizes exactly this and nothing more.
**Base.** `bf1858e` or later on `main`.
**Why this is its own handoff.** The `0.26.0` cut is authorized and **gated on this being reviewed
and accepted** (`rfcs/handoffs/release-0.26.0/cut-plan.md` §2.1). It is the last scope item.

**Scope: one fixture, one specification entry, and the test updates those force.** No kernel
change, no second fixture, no PSD check. §6 lists what must not be swept in.

## 0. Facts already measured — do not re-derive these

1. **The kernels already handle a correlated `Q`.**
   `crates/loeres/src/problem.rs:106-110`'s `gradient_into` is a full general mat-vec over every
   `(i, j)`, in the core crate both paths share. You are not making correlated `Q` work; you are
   witnessing that it does.
2. **`crates/loeres-device/src/solve/constrained.rs:406-435`'s step guard is already correct for a
   correlated `Q`** and will not help you choose a step. It rejects `α ≥ 2/L` with
   `L = maxᵢ Qᵢᵢ ≤ λ_max(Q)` and deliberately leaves the band `2/U ≤ α < 2/L` unrejected.
3. **`objective_matrices()`** (`xtask/src/checks/conformance/constrained.rs:551-567`) already
   implements §4.1's translation both ways: sugar → `Q = diag(…)`, `c = −(diag ⊙ center)`; general →
   `(quadratic, linear)` verbatim.
4. **Corpus conventions**, measured from `conformance/smoke/qp-linear-2d-three-halfspaces-001.toml`:
   `conformance_groups = ["device-reference-smoke", "cluster-reference-smoke"]`,
   `variant = "solve"`, `validation_state = "validate-all-inputs"`,
   `problem_class = "box_quadratic_linear_inequalities"`,
   `solver_family = "constrained_projected_first_order"`. `[expected]` carries `status`,
   `termination`, `solution`, `error`, `violation_max`; `[tolerance]` carries `solution_abs` and
   `solution_rel`.
5. **Smoke's constrained fixtures stop at `n = 3`, `m = 3`.** Size stress belongs to `extended/`.
6. **`"symmetric"` is already taken and means something else.**
   `conformance/smoke/qp-linear-3d-symmetric-001.toml`'s name refers to its *polyhedron's*
   symmetry, not to `Q`. Do not reuse the word.

## 1. The fixture

**Path.** `conformance/smoke/qp-linear-2d-general-q-001.toml` (adjust the dimension in the name if
you choose `n = 3`; keep `general-q`).

**Required shape:**

- `fixture_contract = "constrained"`.
- `n = 2` or `3`, `m ≥ 1`, within fact 5's bounds.
- `[problem]` carries **`quadratic`** (flat row-major, `n²` entries) and **`linear`** (`n` entries).
  It must **not** carry `quadratic_diag` or `center` — they are mutually exclusive and a file with
  both is refused.
- **`Q` genuinely correlated:** at least one nonzero off-diagonal. Symmetric, and positive
  definite.
- **At least one constraint row active at the optimum.** A fixture whose optimum is interior, or
  determined by box faces alone, does not exercise the constrained path and would make the whole
  exercise decorative.

### 1.1 The step scale — the one trap in this task

Every existing header records `step_scale … = 1/max(q)`. **That is a diagonal identity. Do not copy
it.** For a diagonal `Q`, `maxᵢ Qᵢᵢ = λ_max`; for a correlated `Q`, `λ_max(Q)` can exceed
`maxᵢ Qᵢᵢ`, so ~~the diagonal rule yields a step that does not converge~~ **the diagonal rule
carries no convergence guarantee — corrected by architect review 144: it leaves the
provably-convergent band only when `λ_max ≥ 2·maxᵢ Qᵢᵢ`, so for some correlated `Q` it is
incidentally safe and for others it is not. Choosing from `λ_max` is sound either way.**

Choose the step from **`λ_max(Q)`**, or from a Gershgorin-safe upper bound, and **state in the
header which you used and its value.** If the solve does not converge, the step is the first thing
to suspect — **do not loosen a tolerance to make it pass.** A loosened tolerance on a fixture whose
purpose is to witness a claim is worse than no fixture.

### 1.2 The exact optimum

Derive it the way the corpus already does and the header comments record: **exact rational
active-set enumeration over the constraint rows *and* the box faces, in `Q`'s metric** — not a
kernel run, and not a float computation. Record in the header: the instance's provenance, the
active set at the optimum, the multipliers, and `λ_max`.

**Why the risk is lower than it looks, and why you should still not rush it.** Every constrained
fixture runs through **both** the device and the cluster kernel against its pinned optimum
(`conformance/README.md:53-56`), so a wrong pin is contradicted by both and fails loudly rather
than shipping quietly. That protects the repository, not your time: a wrong derivation costs a
review round, so verify it before you commit it.

## 2. The specification entry

`xtask/src/checks/conformance/spec_keys.rs`'s **`CONSTRAINED_SPEC`** gains `"problem.quadratic"`
and `"problem.linear"`. Per §4.4 a key may enter the specification **because** a fixture now
exercises it — which is exactly what step 1 provides, and why the fixture lands first.

**The absence test inverts.** `the_general_objective_form_keys_are_absent_from_both_spec_and_corpus`
asserts today that both keys are absent from both sides. Replace it with its opposite: both keys
**present** in both the specification and the real corpus, named so a reader sees the change of
state rather than a deleted test.

## 3. The counts that move

| Site | Today | After |
| --- | --- | --- |
| `xtask/src/checks/conformance.rs:1534` | `constrained` → `48` | `49` |
| `xtask/src/checks/conformance.rs:1535` | total → `61` | `62` |
| `xtask/src/checks/conformance.rs:1541` | doc comment "all 61" | restate per §4 below |
| `xtask/src/checks/conformance.rs:1562` | `baseline_and_cache + diagonal_sourced == 61` | must account for the one `Checked` |

## 4. The symmetry invariant changes shape, not just its number

Today: **all 61** fixtures are symmetry-`NotApplicable`. After: **61 `NotApplicable` of 62, with
exactly one `Checked`.**

Restate the assertion as the invariant rather than the total, because the total alone would pass if
the wrong fixture were `Checked`: **every diagonal-sourced fixture is `NotApplicable`, every
general-form fixture is `Checked`, and the general-form set has exactly one member.** That is
RFC 058 §4.5 item 5 as Amendment 6 restates it, and it is the measurement proving S1 reached the
corpus.

## 5. Proofs to report individually

1. **The fixture's optimum is right.** Both kernels agree with the pinned `solution` within the
   fixture's own tolerance. Report the tolerance you chose and why.
2. **The correlation is load-bearing.** Zero the off-diagonal of `Q` in the fixture, observe that
   the pinned optimum no longer matches, revert. If it still matches, the instance is diagonal in
   disguise and the fixture does not witness the claim — **say so rather than adjusting the
   optimum.**
3. **Symmetry is `Checked`, not `NotApplicable`**, for this fixture and only this fixture.
4. **An asymmetric `Q` in this fixture is refused.** Transpose-break one off-diagonal
   (`q[0*n+1] ≠ q[1*n+0]`), observe `UnsupportedProblemStructure`, revert. This is the first time
   S2's check has had anything real to catch.
5. **The specification assertion holds both ways** with the new keys: remove one of the two from
   `CONSTRAINED_SPEC` and observe the corpus-side failure naming it; revert.
6. **The partition is 4 / 9 / 49 = 62**, measured from the real corpus.

## 6. What must not be swept in

- **No kernel change.** Fact 0.1 means none is needed; if you believe one is, stop and report it.
- **No second fixture**, and no translated twin of an existing one (Amendment 6 A6.2 explains why a
  twin was rejected).
- **No PSD check.** §6 makes it an explicit non-goal and it is the first open item after `0.26.0`.
- **No `objective_abs` comparison.** `conformance.rs:468-470` pins it to `"not-applicable"`, and
  §4.5 item 1 records that the sugar translation's soundness rests on that.
- **Do not edit `rfcs/accepted/047-the-state-worth-aiming-at.md:119` or `rfcs/README.md`'s RFC 058
  row**, both of which say "all 61" and go stale. **Report them; they are the architect's** (A6.5).
- **No `#[allow(dead_code)]`.** If the inverted test leaves something unused, delete it.
- **No tolerance loosened** to make a solve pass (§1.1).

## 7. Verification

```text
cargo fmt --all -- --check
cargo clippy --workspace --all-features --all-targets -- -D warnings
cargo test --workspace --all-features
cargo xtask check
```

`cargo xtask check` must **exit 0 with 21 PASS lines**. Report the workspace test total and
`xtask`'s own line, each named with its scope. Cap concurrency: `CARGO_BUILD_JOBS=8`,
`RUST_TEST_THREADS=8`. `bc` is not installed; use `awk`.

**Report the corpus numbers as asserted numbers, not prose:** the 4 / 9 / 49 partition, the total
62, and the symmetry split 61 / 1.

## 8. Report back

1. The fixture's path, its `n`, `m`, its `Q`, its `λ_max`, its step scale and the bound you took it
   from.
2. The derivation: method, active set, multipliers, and how you verified it **before** running a
   kernel.
3. Each proof in §5 individually, with the observed failure text for the mutations.
4. The four commands' exit statuses, the 21 PASS count, and §7's asserted numbers.
5. Any judgment call this file did not settle.
6. **Anything here you believe is wrong.** Three rounds running, this has surfaced a real architect
   defect; it is the most valuable item on the list.

**Do not push.** Review acceptance precedes a push in this project.
