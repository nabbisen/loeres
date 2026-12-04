# RFC 058 — implementation handoff

**Authority.** `rfcs/accepted/058-a-format-that-can-state-the-class-we-claim.md`, design frozen
2026-12-03, as amended by `## 0.1 Amendment 1` through `## 0.4 Amendment 4` (all 2026-12-03/04).
**RFC 058 has no open freeze measurement.** The schema mechanic is **Option A′**, chosen by the
owner on 2026-12-04 (Amendment 3). S1-S4 are authorized as written.

**Scope.** Five steps: **A′** (the fixture-contract rename), then **S1**, **S2**, **S3**, **S4**.
Nothing else. §7 lists what must not be swept in.

## 0. Facts already measured — do not re-derive these

Each was measured for this handoff. If any disagrees with the tree you find, **stop and report it**
rather than adapting; a disagreement means something moved under the design.

1. **Corpus:** 61 fixtures — `conformance/adversarial/` 31, `conformance/extended/` 6,
   `conformance/smoke/` 24.
2. **Contract distribution:** `schema_version = 1` → **4**, `= 2` → **9**, `= 3` → **48**.
   4 + 9 + 48 = 61.
3. **The v1 set is exactly** `pfo-box-converged-001`, `pfo-box-invalid-bound-001`,
   `pfo-box-not-converged-001`, `pfo-box-zero-coordinate-001` (all in `conformance/smoke/`).
4. **The v2 set is exactly the nine** `conformance/smoke/pfo-cache-*.toml`.
5. **The v3 set is the remaining 48.**
6. **All 61 fixtures use `quadratic_diag`; none expresses a general `Q`.**
7. **Fixture top-level keys today:** `schema_version`, `fixture_id`, `suite`, `problem_class`,
   `solver_family`, `dimension`, `constraints`, `scalar_family`, `validation_state`,
   `conformance_groups`, `variant`.
8. **`[problem]` keys today:** `lower`, `upper`, `initial`, `quadratic_diag`, `center`,
   `constraint_matrix`, `constraint_rhs`. `constraint_matrix` is **flat row-major**, shape from
   `dimension` × `constraints` — this is the convention S1's `quadratic` follows.
9. **`ValidationScope` is a `u8` newtype** (`crates/loeres/src/validation.rs:18-34`):
   `FINITE = 0b0000_0001`, `PROBLEM_CONFIG = 0b0000_0010`, `PRELOOP = 0b0000_0100`.
   **The next free bit is `0b0000_1000`.** `ALL` is composed from the three current bits.
10. **`SolverError` has 13 variants** (`crates/loeres/src/error.rs`): `DimensionMismatch`,
    `InvalidDimension`, `InvalidInput`, `NonFiniteInput`, `UnsupportedProblemStructure`,
    `SingularMatrix`, `IllConditioned`, `NumericalDomain`, `Overflow`, `WorkspaceTooSmall`,
    `Cancelled`, `BackendUnavailable`, `InternalInvariantViolation`. The size cap is
    `error.rs:56`: `size_of::<SolverError>() <= 16`.
11. **Validation reaches `loeres-cluster` only.** `ValidationScope`/`ValidationCoverage` appear in
    `loeres` (3 files, where they are defined) and `loeres-cluster` (11 files). **Zero** in
    `loeres-device`, `loeres-backend-static`, `loeres-backend-std`.
    `zero_bleed.rs:24` forbids the edge `loeres-device -> loeres-cluster`.
12. **`xtask/target-profiles.toml` also has a `schema_version`** and it is **a different concept** —
    a genuine single-valued format version, `target_profiles.rs:291-294` accepts only `1`.
    **It is not part of this rename. Leave it exactly as it is.**

## 1. Order, and the one real dependency

**A′ → S1 → S2 → S3 → S4.**

- **A′ first** because it touches the router and all 61 fixtures. Done last instead, S4's assertion
  and S1's contract tables would be written against a key that then changes, and you would write
  them twice.
- **S1 after A′** so the new keys are defined against final contract names.
- **S2 anywhere after A′** — it is confined to `crates/loeres` and `crates/loeres-cluster` and does
  not touch the corpus format. Placed third because freeze item 5 predicts **all 61** fixtures
  become symmetry-`NotApplicable`, and that prediction is checked against S1's translation.
- **S3 after S1 and S2** because the refusal vocabulary must enumerate the two cases they add:
  both objective forms present, and an asymmetric `Q`.
- **S4 last** because it asserts specification against corpus and needs both finished.

## 2. A′ — `schema_version` becomes `fixture_contract`

**The key.** In fixtures only: `schema_version = <int>` becomes `fixture_contract = "<name>"`.

| Old | New | Fixtures |
| --- | --- | --- |
| `schema_version = 1` | `fixture_contract = "baseline"` | 4 (`pfo-box-*`) |
| `schema_version = 2` | `fixture_contract = "cache"` | 9 (`pfo-cache-*`) |
| `schema_version = 3` | `fixture_contract = "constrained"` | 48 |

### 2.1 The router goes first, and gets a proof

`xtask/src/checks/conformance.rs:182` and `:215` decide **which runner reads a file at all**, via
`schema_version_of(&src) == Some(3)` (helper at `:202-205`). A mistake here does not fail — it
routes a fixture to the wrong runner silently. Change these first, then prove the routing:

- **Proof R1.** Give a scratch fixture `fixture_contract = "cache"` but constrained-shaped content.
  The constrained runner must **not** claim it, and the baseline/cache runner must refuse it on
  contract grounds. Assert the error names the contract.
- **Proof R2.** Assert the partition by count: **4 `baseline`, 9 `cache`, 48 `constrained`**, read
  from the real corpus. This is A3.5's requirement and the reason a green suite is not enough —
  A′'s churn is nominal, so a fixture that quietly changed contract would still pass.

### 2.2 Use a named enum, not a string compare

Define the contract as a unit-variant enum deriving `Deserialize` with the three variants spelled
`baseline`, `cache`, `constrained`. This is the point of A′ and it buys two things that a `&str`
comparison does not:

- `conformance.rs:401-406`'s dispatch, today ending in
  `other => "unsupported schema_version {other}"`, becomes **exhaustive**, with `Constrained`
  naming the real case ("handled by the constrained runner") instead of a catch-all.
- An unrecognised value is refused **at deserialization, listing the valid variants** — a typo
  yields `unknown variant 'cach', expected one of baseline, cache, constrained`. Amendment 3's A3.4
  records this as the owner's confusion criterion met by the mechanism rather than by a document.

### 2.3 Every site

- `conformance.rs`: router `:182`, `:215`, helper `:202-205`; `Fixture` field `:358`; dispatch
  `:401-406`; contract bodies `:487`, `:579`; execution-mode derivation `:719`, `:727`; inline test
  fixtures `:1643`, `:1664`, `:1683`.
- `conformance/constrained.rs`: `ConstrainedFixture` field `:263`; its assertion `:353`; test
  `:987`; and **`:243`**, which is a **cross-contract** read — `m0_identity(fixture: &Fixture)`
  tests `schema_version == 2`, meaning *this is a cache fixture*, so it becomes a `Cache`
  comparison. Its doc comment already says "schema-1/2 fixture", so the rename makes the code agree
  with prose that was already correct.
- All **61** fixture files.
- `conformance/README.md` lines 9, 10, 53.
- `docs/src/development.md:158`.
- `ROADMAP.md:238` — "covers RFC 015 trusted/cache semantics through `schema_version = 2`
  fixtures". Its "through" means *by means of*, not *up to*; the sentence is correct today and
  simply moves with the key. **It is in `doc_currency.rs:24`'s required current-facing set, so
  missing it is a gate failure, not a cosmetic slip.**

**66 files in total.** `CHANGELOG.md:1788` is **excluded by design** (Amendment 2 A2.2): it records
what v0.20.0 shipped, and what shipped was a key named `schema_version`.

## 3. S1 — the format states the class

`[problem]` gains two keys (RFC 058 §4.1):

- **`quadratic`** — `Q`, **flat row-major**, `dimension²` entries, following `constraint_matrix`'s
  existing convention and `ContiguousMatrixAccess`'s row-major contiguous backing
  (`crates/loeres/src/access/matrix.rs:45-49`), so no transformation sits between file and kernel.
- **`linear`** — `c`, `dimension` entries.

Together `f(x) = ½xᵀQx + cᵀx`, keyed to `hessian()` and `linear_term()`.

**`quadratic_diag` + `center` stay as sugar**, translation normative:
`Q = diag(quadratic_diag)`, `c = −(quadratic_diag ⊙ center)`.

**The objective-value convention is specified, and no `objective_constant` key is added.** The
sugar form's `½ Σ qᵢ(xᵢ − centerᵢ)²` carries `+ ½ Σ qᵢ centerᵢ²`; the general form does not. State
in the specification, in a user's words, that a sugar file's reported objective differs from the
hand-computed value by a constant **and the minimiser is identical**.

**The two forms are mutually exclusive.** A file carrying both is **refused**, not reconciled.

**`linear` and `center` stay distinct spellings** — a coefficient vector and a minimiser, equal only
at `Q = I`.

**Proofs.** A both-forms file is refused, naming both keys. A sugar fixture and a hand-written
general-form twin of the same problem produce an **identical minimiser** within the corpus epsilon
`1e-5`. No existing fixture's numbers move.

## 4. S2 — symmetry becomes a validation dimension

- `ValidationScope::SYMMETRY` at the next free bit, **`0b0000_1000`**, and `ALL` redefined for this
  release to include it — exactly as `validation.rs:31-34`'s own doc comment prescribes for a new
  dimension.
- `ValidationCoverage` gains a symmetry field mirroring `finite`, two cases: **checked**, or
  **not applicable** — the latter when `Q` came from `quadratic_diag`, where asymmetry is
  unrepresentable by construction. Same honesty `FiniteCoverage::NotApplicable` already provides.
- **The kernels do not run it.** `O(n²)`, allocation-free, `no_std`, executed only where a caller
  asks for validation — never inside the solve loop.
- A caller who does not request symmetry coverage **sees no change**.

**Placement is load-bearing.** Per §0 fact 11, validation is consumed only by `loeres-cluster`.
**Do not make the check reachable from `loeres-device`, either backend, or
`device-size-reference`.** No new assertion forbids it because two existing gates already would:
`zero-bleed` (the forbidden edge) and `size-budget` (~1 073 bytes of headroom over
`REFERENCE_BASELINE_BYTES = 10_736`). Tripping either is a design error, not a budget negotiation.

**Proofs.** An asymmetric `Q` is refused when symmetry coverage is requested, and accepted when it
is not. A `quadratic_diag`-sourced problem reports **not applicable**, not *checked*. And freeze
item 5's prediction, asserted: **all 61** fixtures are symmetry-`NotApplicable`. A different number
means S1's translation is not doing what §4.1 says — report it, do not adjust the number.

## 5. S3 — the refusal vocabulary, both directions

One enumerated vocabulary, asserted **both ways** against `SolverError`: no document names a
refusal the code cannot produce, and no producible refusal goes unnamed.

Cases to cover: a non-converged solve, an out-of-scope file, an unrepresentable precision (property
D's three); equality rows and free variables (§2.2 — **absent from the design, not unimplemented**;
say so in those words); and S1's two file-level cases — both objective forms present, and an
asymmetric `Q`.

**Prefer an existing variant to a new one.** An asymmetric `Q` is most honestly
"not a problem in this class" — `UnsupportedProblemStructure`. A new variant is justified only if
none of the 13 fits.

**If you do add one:** the cap is `error.rs:56`, `size_of::<SolverError>() <= 16`. A `u32` pair fits
(`DimensionMismatch { lhs: u32, rhs: u32 }` proves it); a `usize` pair does not. **But the size cap
is not what decides the payload** — `access/matrix.rs:30-34` states this codebase keeps error
payloads minimal and pushes context to the caller, so **the refusal names the invariant and the
index belongs in a front-door message**. Precedent, not arithmetic.

## 6. S4 — one grammar, per contract

One assertion, both directions, **keyed by contract** (A1.2): for each of `baseline`, `cache` and
`constrained`, the keys the specification defines for that contract are **exactly** the keys its
fixtures use. A key cannot enter the specification without a fixture of that contract exercising it,
nor a fixture carry a key the specification does not define for its contract.

**A single global key set is unsatisfiable** — a `baseline` fixture legitimately lacks
`execution_mode`. That was Amendment 1's A1.2 correction; do not collapse it back.

RFC 017's six parser rejections **remain in force**, re-expressed per contract name rather than per
number. A3.2: RFC 017 §11.4 and RFC 013 are superseded **as to the key's name and spelling only**;
their contracts are not relaxed. Point a reader who lands on RFC 017 §11.4 at RFC 058 from the
implementation's own documentation.

## 7. What must not be swept in

- **`xtask/target-profiles.toml`'s `schema_version`** — a different concept; leave it (§0 fact 12).
- **`CHANGELOG.md:1788`** — history (A2.2).
- **`rfcs/done/`** — never amended, including RFC 017 §11.4 and RFC 013.
- **No front door, no `[[bin]]`, no sixth published crate, no MPS/QPS reader, no equality
  constraints or free variables, no new dependency in any published crate** (§6 non-goals).
- **PSD verification** — symmetry is deliberately the first half only; §8 says why.
- **No `objective_constant` key** (§4.1).
- **No rebaselining of `REFERENCE_BASELINE_BYTES`** and no new reference crate (A4.3).
- **No `#[allow(dead_code)]`.** If something becomes unused, delete it.

## 8. Verification

Run and report each, with its own figure and the scope that figure covers:

```text
cargo fmt --all -- --check
cargo clippy --workspace --all-features --all-targets -- -D warnings
cargo test --workspace --all-features
cargo xtask check
```

`cargo xtask check` must **exit 0 with 21 PASS lines** (20 named gates + the aggregate). Also
report, as separate asserted numbers rather than prose:

1. the contract partition — **4 / 9 / 48**;
2. ~~numerical parity across all 61 fixtures within `epsilon = 1e-5`~~ — **this item was
   wrong; corrected 2026-12-04 by architect review 143 §2 and RFC 058 Amendment 5.** The
   corpus pins `solution_abs` at six values from `1e-8` to `1e-4`, and `1e-4` is *looser*
   than `1e-5`, so the corpus's own tolerances do not establish a uniform `1e-5`. The `1e-5`
   came from `rfcs/README.md`'s RFC-move checklist and does not apply to per-fixture solver
   accuracy. **What to assert instead:** that every fixture file's numeric content is
   unchanged (`git diff --numstat` over all 61), and that the suite passes each fixture at
   its own pre-existing tolerance;
3. the symmetry-`NotApplicable` count — expected **61**.

Cap concurrency: `CARGO_BUILD_JOBS=8`, `RUST_TEST_THREADS=8`. `bc` is not installed on this
machine; use `awk` for sums.

## 9. What this handoff cannot verify for you

1. **Whether `UnsupportedProblemStructure` is the right variant for an asymmetric `Q`.** §4.3
   argues it is, by precedent. If reading the call sites convinces you otherwise, say so with the
   site rather than adding a variant quietly.
2. **The sugar translation's soundness rests on `conformance.rs:468`** pinning `objective_abs` to
   `"not-applicable"`. If that assertion moves, §4.5 item 1's clause must be revisited — not just
   the assertion.
3. **Property F.** A4.4 states the position taken: S2 adds an opt-in bit and check to `loeres`, and
   F is read as constraining what the *front door* pushes into the edge crates. A strictly literal
   reading of F is the owner's to impose. You do not need to resolve it; you do need not to widen
   it.

## 10. Report back

1. One line per step: A′, S1, S2, S3, S4 — done, or done-with-a-deviation and which.
2. The four commands' exit statuses and the 21 PASS count.
3. The three asserted numbers from §8, each named with what it counts.
4. Each proof in §2.1, §3, §4 individually — not "all proofs pass".
5. Any judgment call you made that this file did not settle.
6. **Anything here you believe is wrong.** The last two rounds each found a real architect defect
   this way; it is the most valuable thing in this list.

**Do not push.** Review acceptance precedes a push in this project.
