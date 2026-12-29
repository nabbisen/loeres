//! RFC 027 S4 conformance: the constrained projected first-order kernels.
//!
//! Two independent pieces, both run by the `smoke` suite:
//!
//! 1. **`m0_identity`** — every existing schema-1/2 fixture is also run through
//!    the constrained *cluster* kernel with `m = 0` and the **same problem
//!    oracle** (`qᵢ·(xᵢ − cᵢ)`, installed by overriding
//!    `QuadraticObjective::gradient_into`), and compared with RFC 016. The two
//!    must be identical **up to the sign of zero**: numeric equality plus a NaN
//!    check, never raw `to_bits()` (RFC 027 Amendment 4, §0.4.1). Fixtures are
//!    deliberately *not* re-expressed as a `Qx + c` `QuadraticProgram` for this
//!    comparison — that oracle differs from `q·(x − t)` in floating point
//!    (§0.2.5), so it would be tolerance-only.
//! 2. **Schema-3 fixtures** — `m ≥ 1` polyhedra at dimension 2 and 3 with 1–3
//!    halfspaces, checked against closed-form optima on the constrained device
//!    *and* cluster kernels, plus an infeasible polyhedron, an all-zero
//!    constraint row, a trust-skip case and a hot-loop NaN case.

use loeres::validation::{TrustToken, TrustedByCaller, ValidationScope};
use loeres::{
    BoxBounds, BoxConfig, ConstrainedConfig as KernelConfig, HasInequalities, LinearInequalities,
    MatrixView, NoInequalities, Objective, QuadraticObjective, SlopeFact, SlopeQuery, SolveReport,
    SolveStatus, SolverError, Step, TerminationReason, VectorAccess, error_code_to_str,
};
use loeres_backend_static::array::{FixedMatrix, FixedVector};
use loeres_backend_std::{DenseMatrix, DenseVector};
use loeres_cluster::{
    BoxWorkspace, ClusterCancellationToken, ClusterExecutionContext, ClusterValidationPolicy,
    ConstrainedWorkspace, FiniteEvidence, solve_box, solve_constrained,
};
use loeres_device::config::TimingMode;
use loeres_device::solve as device;
use serde::Deserialize;

use super::difficulty::PathDifficulty;
use super::{
    CategoryResult, ClusterDiagonalProblem, ExecutionMode, Fixture, FixtureContract,
    within_tolerance,
};

// ---------------------------------------------------------------------------
// 1. m = 0 identity against RFC 016, across every existing fixture
// ---------------------------------------------------------------------------

pub(super) type Solved = (SolveReport, [f64; 2]);

/// A `m = 0` quadratic program whose first-order oracle is the fixtures' own
/// `qᵢ·(xᵢ − cᵢ)`. `Q` and `c` are still supplied honestly (so the finite scan
/// sees the same data) but are not what the gradient reads.
struct FixtureOracleProgram {
    q: DenseMatrix<f64>,
    c: DenseVector<f64>,
    lo: DenseVector<f64>,
    hi: DenseVector<f64>,
    a: MatrixView<'static, f64>,
    b: &'static [f64],
    q_diag: [f64; 2],
    center: [f64; 2],
}

impl QuadraticObjective for FixtureOracleProgram {
    type Hessian = DenseMatrix<f64>;
    fn hessian(&self) -> &Self::Hessian {
        &self.q
    }
    fn linear_term(&self) -> &[f64] {
        self.c.as_slice()
    }
    fn quadratic_gradient_into(&self, x: &[f64], grad: &mut [f64]) -> Result<(), SolverError> {
        for i in 0..2 {
            grad[i] = self.q_diag[i] * (x[i] - self.center[i]);
        }
        Ok(())
    }
}

impl BoxBounds for FixtureOracleProgram {
    type Inequalities = HasInequalities;
    fn lower_bounds(&self) -> &[f64] {
        self.lo.as_slice()
    }
    fn upper_bounds(&self) -> &[f64] {
        self.hi.as_slice()
    }
}

impl LinearInequalities for FixtureOracleProgram {
    type Constraints = MatrixView<'static, f64>;
    fn constraint_matrix(&self) -> &Self::Constraints {
        &self.a
    }
    fn constraint_rhs(&self) -> &[f64] {
        self.b
    }
}

fn policy_context(policy: ClusterValidationPolicy) -> ClusterExecutionContext {
    ClusterExecutionContext::new(ClusterCancellationToken::new(), 0, policy)
}

pub(super) fn identity_policies() -> [(&'static str, ClusterValidationPolicy); 2] {
    let trust = TrustedByCaller::caller_assertion(
        ValidationScope::FINITE,
        TrustToken::new(27),
        Some("rfc027-s4-identity"),
    );
    [
        (
            "validate-all-inputs",
            ClusterValidationPolicy::ValidateAllInputs,
        ),
        (
            "trusted-by-caller",
            ClusterValidationPolicy::TrustedByCaller(trust),
        ),
    ]
}

/// RFC 016's oracle, saying that it is a quadratic, as the constrained program
/// does. The test of `converged` asks a quadratic after every step and an
/// objective that says nothing only once its step is small (RFC 081 §3), so
/// identity is between solves that know the same about their objective.
struct Declared(ClusterDiagonalProblem);

impl Objective for Declared {
    type Scalar = f64;
    fn variables(&self) -> usize {
        self.0.variables()
    }
    fn gradient_into(&self, x: &[f64], grad: &mut [f64]) -> Result<(), SolverError> {
        self.0.gradient_into(x, grad)
    }
    fn slope_facts(&self, query: SlopeQuery<'_, f64>) -> Result<SlopeFact<f64>, SolverError> {
        let SlopeQuery::Rate { variable } = query else {
            return Ok(SlopeFact::Unknown);
        };
        match (self.0.q.get(variable), self.0.center.get(variable)) {
            (Some(&q), Some(&center)) => Ok(SlopeFact::Quadratic {
                curvature: q,
                linear: -q * center,
            }),
            _ => Err(SolverError::InternalInvariantViolation),
        }
    }
}

impl BoxBounds for Declared {
    type Inequalities = NoInequalities;
    fn lower_bounds(&self) -> &[f64] {
        self.0.lower_bounds()
    }
    fn upper_bounds(&self) -> &[f64] {
        self.0.upper_bounds()
    }
}

/// The box solve of the fixture's oracle as the fixtures pose it, an objective
/// that says nothing of itself. The record runs it.
#[cfg(test)]
pub(super) fn run_rfc016(
    fixture: &Fixture,
    policy: ClusterValidationPolicy,
) -> Result<Result<Solved, SolverError>, String> {
    run_box(&ClusterDiagonalProblem::new(fixture)?, fixture, policy)
}

fn run_box<P>(
    problem: &P,
    fixture: &Fixture,
    policy: ClusterValidationPolicy,
) -> Result<Result<Solved, SolverError>, String>
where
    P: BoxBounds<Scalar = f64, Inequalities = NoInequalities>,
{
    let mut x = super::dense(&fixture.problem.initial)?;
    let mut workspace =
        BoxWorkspace::new(2).map_err(|e| format!("cluster workspace init failed: {e:?}"))?;
    let step = Step::Uniform(fixture.config.step_scale);
    let mut config = BoxConfig::new(step, fixture.config.tolerance);
    config.max_iterations = fixture.config.max_iterations;
    Ok(solve_box(
        problem,
        &mut x,
        &mut workspace,
        &config,
        &policy_context(policy),
    )
    .and_then(|record| Ok((record.report().core(), pair(&x)?))))
}

pub(super) fn run_constrained_m0(
    fixture: &Fixture,
    policy: ClusterValidationPolicy,
) -> Result<Result<Solved, SolverError>, String> {
    const EMPTY: &[f64] = &[];
    let q_diag = *super::array_ref(&fixture.problem.quadratic_diag)?;
    let center = *super::array_ref(&fixture.problem.center)?;
    let problem = FixtureOracleProgram {
        q: DenseMatrix::from_row_major_vec(2, 2, vec![q_diag[0], 0.0, 0.0, q_diag[1]])
            .map_err(|e| format!("Q init failed: {e:?}"))?,
        c: super::dense(&[-q_diag[0] * center[0], -q_diag[1] * center[1]])?,
        lo: super::dense(&fixture.problem.lower)?,
        hi: super::dense(&fixture.problem.upper)?,
        a: MatrixView::from_row_major(EMPTY, 0, 2).map_err(|e| format!("A init failed: {e:?}"))?,
        b: EMPTY,
        q_diag,
        center,
    };
    let mut x = super::dense(&fixture.problem.initial)?;
    let mut workspace = ConstrainedWorkspace::new(2, 0)
        .map_err(|e| format!("constrained workspace init failed: {e:?}"))?;
    let step = Step::Uniform(fixture.config.step_scale);
    let mut config = KernelConfig::new(step, fixture.config.tolerance, 1e-12);
    config.max_iterations = fixture.config.max_iterations;
    config.projection_max_sweeps = 1;
    Ok(solve_constrained(
        &problem,
        &mut x,
        &mut workspace,
        &config,
        &policy_context(policy),
    )
    .and_then(|record| Ok((record.report().core(), pair(&x)?))))
}

fn pair(x: &DenseVector<f64>) -> Result<[f64; 2], SolverError> {
    Ok([x.get(0)?, x.get(1)?])
}

/// RFC 027 §0.4.1: numeric equality plus a NaN check. `+0.0` and `−0.0` are
/// identical; `NaN` is identical to nothing, itself included.
fn identical(a: f64, b: f64) -> bool {
    !a.is_nan() && !b.is_nan() && a == b
}

/// Compare one fixture, under one policy. `Ok(())` when the constrained
/// `m = 0` run is identical to RFC 016's under §0.4.1.
///
/// An `Err` from RFC 016 requires only that the constrained kernel also fail
/// closed, not that it fail with the same category: the constrained kernel
/// additionally scans `Q` and `c` (RFC 027 §11.5), so a fixture whose model data
/// is non-finite is rejected at the scan (`NonFiniteInput`) where RFC 016 only
/// meets it in the hot loop (`NumericalDomain`). Under `TrustedByCaller` the
/// scans are skipped on both sides and the categories must match exactly.
fn compare_identity(
    policy_name: &str,
    trusted: bool,
    reference: &Result<Solved, SolverError>,
    constrained: &Result<Solved, SolverError>,
) -> Result<(), String> {
    match (reference, constrained) {
        (Ok((ref_report, ref_x)), Ok((got_report, got_x))) => {
            if ref_report != got_report {
                return Err(format!(
                    "{policy_name}: report {got_report:?} differs from RFC 016's {ref_report:?}"
                ));
            }
            for i in 0..2 {
                if !identical(ref_x[i], got_x[i]) {
                    return Err(format!(
                        "{policy_name}: coordinate {i} is {:?}, RFC 016 has {:?}",
                        got_x[i], ref_x[i]
                    ));
                }
            }
            Ok(())
        }
        (Err(a), Err(b)) if trusted && a != b => Err(format!(
            "{policy_name}: constrained error {b:?} differs from RFC 016's {a:?} with no scans on either side"
        )),
        (Err(_), Err(_)) => Ok(()),
        (Ok(_), Err(e)) => Err(format!(
            "{policy_name}: RFC 016 solved but the constrained kernel failed with {e:?}"
        )),
        (Err(e), Ok(_)) => Err(format!(
            "{policy_name}: RFC 016 failed with {e:?} but the constrained kernel solved"
        )),
    }
}

/// The `m0_identity` category for one schema-1/2 fixture. Cache-insert fixtures
/// have no solve to compare.
pub(super) fn m0_identity(fixture: &Fixture) -> Result<CategoryResult, String> {
    if fixture.fixture_contract == FixtureContract::Cache
        && fixture.execution_mode()? == ExecutionMode::CacheInsert
    {
        return Ok(CategoryResult::NotApplicable);
    }
    for (name, policy) in identity_policies() {
        let trusted = matches!(policy, ClusterValidationPolicy::TrustedByCaller(_));
        let declared = Declared(ClusterDiagonalProblem::new(fixture)?);
        let reference = run_box(&declared, fixture, policy)?;
        let constrained = run_constrained_m0(fixture, policy)?;
        if let Err(detail) = compare_identity(name, trusted, &reference, &constrained) {
            return Ok(CategoryResult::Fail(detail));
        }
    }
    Ok(CategoryResult::Pass)
}

// ---------------------------------------------------------------------------
// 2. Schema-3 fixtures
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, Deserialize)]
pub(super) struct ConstrainedFixture {
    pub(super) fixture_contract: FixtureContract,
    pub(super) fixture_id: String,
    suite: String,
    problem_class: String,
    solver_family: String,
    pub(super) dimension: usize,
    pub(super) constraints: usize,
    scalar_family: String,
    validation_state: String,
    conformance_groups: Vec<String>,
    pub(super) variant: String,
    config: ConstrainedConfig,
    pub(super) problem: ConstrainedProblem,
    pub(super) expected: ConstrainedExpected,
    tolerance: ConstrainedTolerance,
}

#[derive(Clone, Debug, Deserialize)]
struct ConstrainedConfig {
    max_iterations: u32,
    tolerance: f64,
    step_scale: f64,
    projection_max_sweeps: u32,
    projection_tolerance: f64,
}

#[derive(Clone, Debug, Deserialize)]
pub(super) struct ConstrainedProblem {
    pub(super) lower: Vec<f64>,
    pub(super) upper: Vec<f64>,
    pub(super) initial: Vec<f64>,
    /// Sugar form (RFC 058 S1): `Q = diag(quadratic_diag)`,
    /// `c = -(quadratic_diag ⊙ center)`. Mutually exclusive with
    /// `quadratic`/`linear` — a file carries exactly one objective form.
    #[serde(default)]
    pub(super) quadratic_diag: Option<Vec<f64>>,
    #[serde(default)]
    pub(super) center: Option<Vec<f64>>,
    /// General form (RFC 058 S1): `Q`, flat row-major, `dimension²` entries,
    /// following `constraint_matrix`'s own row-major convention.
    #[serde(default)]
    pub(super) quadratic: Option<Vec<f64>>,
    /// General form: `c`, `dimension` entries. Deliberately not spelled
    /// `center`: `c` is a coefficient vector, `center` a minimiser: they
    /// coincide only when `Q = I`.
    #[serde(default)]
    pub(super) linear: Option<Vec<f64>>,
    /// Row-major `constraints × dimension`.
    pub(super) constraint_matrix: Vec<f64>,
    pub(super) constraint_rhs: Vec<f64>,
}

#[derive(Clone, Debug, Deserialize)]
pub(super) struct ConstrainedExpected {
    pub(super) status: String,
    pub(super) termination: String,
    pub(super) solution: Vec<f64>,
    pub(super) error: String,
    /// Feasible fixtures: the returned point may violate its constraints by at
    /// most this much.
    #[serde(default)]
    pub(super) violation_max: Option<f64>,
    /// Infeasible fixtures: the returned point must violate by at least this.
    #[serde(default)]
    pub(super) violation_min: Option<f64>,
    /// Infeasible fixtures: a Farkas certificate `λ >= 0` with `Σ λᵢ aᵢ = 0` and
    /// `Σ λᵢ bᵢ < 0`, one entry per constraint row. It proves the rows
    /// inconsistent without running any kernel, and bounds the violation below
    /// by `-Σ λᵢ bᵢ / Σ λᵢ`. The runner ignores it; the reference test checks it.
    #[serde(default)]
    pub(super) infeasibility_certificate: Option<Vec<f64>>,
    /// RFC 034 Amendment 2: what the kernels' `infeasibility_evidence` field must
    /// read on every path. Absent means unasserted. It is a heuristic observation
    /// (wrong in both directions), so a fixture states it only where the geometry
    /// makes the answer unambiguous: exactly-cancelling infeasible systems (`true`)
    /// and the nearly-parallel feasible family (`false`).
    #[serde(default)]
    pub(super) infeasibility_evidence: Option<bool>,
}

/// The largest dimension or constraint count outside the smoke suite.
const MAX_SIZE: usize = 16;

#[derive(Clone, Debug, Deserialize)]
struct ConstrainedTolerance {
    solution_abs: f64,
    solution_rel: f64,
}

impl ConstrainedFixture {
    #[cfg(test)]
    pub(super) fn expected_solution_for_test(&mut self, solution: Vec<f64>) {
        self.expected.solution = solution;
    }

    pub(super) fn validate(&self, suite: &str) -> Result<(), String> {
        let id = &self.fixture_id;
        let expect = |ok: bool, what: &str| {
            if ok {
                Ok(())
            } else {
                Err(format!("{id}: {what}"))
            }
        };
        expect(
            self.fixture_contract == FixtureContract::Constrained,
            "fixture_contract must be \"constrained\"",
        )?;
        expect(self.suite == suite, "suite mismatch")?;
        expect(
            self.problem_class == "box_quadratic_linear_inequalities",
            "problem_class must be box_quadratic_linear_inequalities",
        )?;
        expect(
            self.solver_family == "constrained_projected_first_order",
            "solver_family must be constrained_projected_first_order",
        )?;
        expect(self.scalar_family == "float", "scalar_family must be float")?;
        let smoke = suite == "smoke";
        if smoke {
            expect(
                matches!(self.dimension, 2 | 3),
                "dimension must be 2 or 3 in the smoke suite",
            )?;
            expect(
                (1..=3).contains(&self.constraints),
                "constraints must be 1..=3 in the smoke suite (m = 0 is the RFC 006 entrypoint on device and is covered by m0_identity)",
            )?;
        } else {
            // RFC 031: sizes above the smoke corpus. `m = 0` stays out for the
            // same reason as in smoke.
            expect(
                (2..=MAX_SIZE).contains(&self.dimension),
                "dimension must be 2..=16",
            )?;
            expect(
                (1..=MAX_SIZE).contains(&self.constraints),
                "constraints must be 1..=16",
            )?;
        }
        expect(
            matches!(
                self.validation_state.as_str(),
                "validate-all-inputs" | "trusted-by-caller"
            ),
            "unknown validation_state",
        )?;
        expect(
            matches!(self.variant.as_str(), "solve" | "infeasible"),
            "variant must be solve or infeasible",
        )?;
        expect(
            self.conformance_groups
                .iter()
                .any(|g| *g == format!("cluster-reference-{suite}")),
            &format!("conformance_groups must contain cluster-reference-{suite}"),
        )?;
        if self.has_device() {
            expect(
                device_shape_supported(self.dimension, self.constraints),
                "no device instantiation for this dimension and constraint count",
            )?;
        }
        let (n, m) = (self.dimension, self.constraints);
        for (name, len, want) in [
            ("lower", self.problem.lower.len(), n),
            ("upper", self.problem.upper.len(), n),
            ("initial", self.problem.initial.len(), n),
            (
                "constraint_matrix",
                self.problem.constraint_matrix.len(),
                n * m,
            ),
            ("constraint_rhs", self.problem.constraint_rhs.len(), m),
        ] {
            expect(
                len == want,
                &format!("{name} has {len} values, expected {want}"),
            )?;
        }
        self.validate_objective_form(n)?;
        if smoke && !self.uses_general_objective_form() {
            // RFC 058 Amendment 6: this identity requirement is a property of
            // smoke's diagonal-sourced fixtures specifically (their pinned
            // optima are Euclidean projections, which holds only for Q = I),
            // not of smoke as a suite — the one general-form fixture's
            // optimum is derived by active-set enumeration instead (see its
            // own header) and is exempt.
            let (q, _) = self.objective_matrices();
            let is_identity =
                (0..n).all(|i| (0..n).all(|j| q[i * n + j] == if i == j { 1.0 } else { 0.0 }));
            expect(
                is_identity,
                "the effective quadratic term must be the identity matrix in smoke outside the general form: its closed-form optima are Euclidean projections, which holds only for Q = I",
            )?;
        } else if let Some(diag) = &self.problem.quadratic_diag {
            // Outside smoke the expected values come from an exact active-set
            // reference in `Q`'s metric (see `reference`), so any positive
            // diagonal is allowed. (The general form is not yet exercised
            // outside smoke; see RFC 058 S1's scope.)
            expect(
                diag.iter().all(|q| q.is_finite() && *q > 0.0),
                "quadratic_diag must be finite and > 0",
            )?;
        }
        if let Some(certificate) = &self.expected.infeasibility_certificate {
            expect(
                self.variant == "infeasible" && certificate.len() == m,
                "infeasibility_certificate is for infeasible fixtures and needs one entry per constraint",
            )?;
        }
        expect(
            self.config.max_iterations > 0 && self.config.projection_max_sweeps > 0,
            "caps must be > 0",
        )?;
        expect(
            self.expected.solution.is_empty() || self.expected.solution.len() == n,
            "expected solution length must equal dimension",
        )?;
        Ok(())
    }

    /// RFC 058 S1: a file carries exactly one of `quadratic_diag`/`center`
    /// (sugar) or `quadratic`/`linear` (general), with that form's lengths
    /// correct for `n`. Both present or both absent (per form) is a refusal
    /// naming the keys involved, not something reconciled.
    fn validate_objective_form(&self, n: usize) -> Result<(), String> {
        let id = &self.fixture_id;
        let p = &self.problem;
        let (has_diag, has_center) = (p.quadratic_diag.is_some(), p.center.is_some());
        let (has_quadratic, has_linear) = (p.quadratic.is_some(), p.linear.is_some());
        if has_diag != has_center {
            return Err(format!(
                "{id}: quadratic_diag and center must both be present or both absent"
            ));
        }
        if has_quadratic != has_linear {
            return Err(format!(
                "{id}: quadratic and linear must both be present or both absent"
            ));
        }
        match (has_diag && has_center, has_quadratic && has_linear) {
            (true, true) => Err(format!(
                "{id}: [problem] carries both quadratic_diag/center and quadratic/linear — a file must use exactly one objective form"
            )),
            (false, false) => Err(format!(
                "{id}: [problem] must carry either quadratic_diag/center or quadratic/linear"
            )),
            (true, false) => {
                let diag = p.quadratic_diag.as_ref().unwrap();
                let center = p.center.as_ref().unwrap();
                if diag.len() != n {
                    return Err(format!(
                        "{id}: quadratic_diag has {} values, expected {n}",
                        diag.len()
                    ));
                }
                if center.len() != n {
                    return Err(format!(
                        "{id}: center has {} values, expected {n}",
                        center.len()
                    ));
                }
                Ok(())
            }
            (false, true) => {
                let quadratic = p.quadratic.as_ref().unwrap();
                let linear = p.linear.as_ref().unwrap();
                if quadratic.len() != n * n {
                    return Err(format!(
                        "{id}: quadratic has {} values, expected {}",
                        quadratic.len(),
                        n * n
                    ));
                }
                if linear.len() != n {
                    return Err(format!(
                        "{id}: linear has {} values, expected {n}",
                        linear.len()
                    ));
                }
                // RFC 062 S5: finiteness, not positivity — a general `Q` is
                // not diagonal, so a negative off-diagonal entry (e.g.
                // `[[2,-1],[-1,2]]`, positive definite) is ordinary and must
                // stay accepted; only a non-finite entry is a defect here.
                if !quadratic.iter().all(|q| q.is_finite()) {
                    return Err(format!("{id}: quadratic must be finite"));
                }
                if !linear.iter().all(|c| c.is_finite()) {
                    return Err(format!("{id}: linear must be finite"));
                }
                Ok(())
            }
        }
    }

    /// The effective `(Q, c)` in flat row-major form, regardless of which
    /// objective form the file used. Requires `validate_objective_form` to
    /// have already passed (a fixture reaches the runner only once validated).
    pub(super) fn objective_matrices(&self) -> (Vec<f64>, Vec<f64>) {
        let n = self.dimension;
        let p = &self.problem;
        if let (Some(diag), Some(center)) = (&p.quadratic_diag, &p.center) {
            let mut q = vec![0.0; n * n];
            for (i, d) in diag.iter().enumerate() {
                q[i * n + i] = *d;
            }
            let c: Vec<f64> = diag.iter().zip(center).map(|(q, t)| -(q * t)).collect();
            (q, c)
        } else {
            (
                p.quadratic.clone().unwrap_or_default(),
                p.linear.clone().unwrap_or_default(),
            )
        }
    }

    /// Whether `Q` came from the general form rather than `quadratic_diag`
    /// (RFC 058 S2: asymmetry is representable only in the general form, so
    /// `quadratic_diag`-sourced problems report symmetry `NotApplicable`).
    pub(super) fn uses_general_objective_form(&self) -> bool {
        self.problem.quadratic.is_some()
    }

    #[cfg(test)]
    pub(super) fn projection_max_sweeps(&self) -> u32 {
        self.config.projection_max_sweeps
    }

    pub(super) fn has_device(&self) -> bool {
        self.conformance_groups
            .iter()
            .any(|g| *g == format!("device-reference-{}", self.suite))
    }

    fn policy(&self) -> ClusterValidationPolicy {
        if self.validation_state == "trusted-by-caller" {
            ClusterValidationPolicy::TrustedByCaller(TrustedByCaller::caller_assertion(
                ValidationScope::FINITE,
                TrustToken::new(28),
                Some("rfc027-s4-fixture"),
            ))
        } else {
            ClusterValidationPolicy::ValidateAllInputs
        }
    }
}

/// One path's outcome.
#[derive(Clone, Debug)]
pub(super) struct PathRun {
    pub(super) result: Result<PathSolved, SolverError>,
}

#[derive(Clone, Debug)]
pub(super) struct PathSolved {
    pub(super) report: SolveReport,
    pub(super) x: Vec<f64>,
    pub(super) projection_cap_hits: u32,
    pub(super) max_constraint_violation: f64,
    /// Cluster only: whether the record says finiteness was trusted.
    finite_trusted: Option<bool>,
    /// RFC 034 Amendment 2: the kernels' heuristic infeasibility observation.
    pub(super) infeasibility_evidence: bool,
}

// --- device -----------------------------------------------------------------

struct DeviceQp<const N: usize, const M: usize, const NN: usize, const MN: usize> {
    q: FixedMatrix<f64, N, N, NN>,
    c: FixedVector<f64, N>,
    lo: FixedVector<f64, N>,
    hi: FixedVector<f64, N>,
    a: FixedMatrix<f64, M, N, MN>,
    b: FixedVector<f64, M>,
}

impl<const N: usize, const M: usize, const NN: usize, const MN: usize> QuadraticObjective
    for DeviceQp<N, M, NN, MN>
{
    type Hessian = FixedMatrix<f64, N, N, NN>;
    fn hessian(&self) -> &Self::Hessian {
        &self.q
    }
    fn linear_term(&self) -> &[f64] {
        self.c.as_slice()
    }
}

impl<const N: usize, const M: usize, const NN: usize, const MN: usize> BoxBounds
    for DeviceQp<N, M, NN, MN>
{
    type Inequalities = HasInequalities;
    fn lower_bounds(&self) -> &[f64] {
        self.lo.as_slice()
    }
    fn upper_bounds(&self) -> &[f64] {
        self.hi.as_slice()
    }
}

impl<const N: usize, const M: usize, const NN: usize, const MN: usize> LinearInequalities
    for DeviceQp<N, M, NN, MN>
{
    type Constraints = FixedMatrix<f64, M, N, MN>;
    fn constraint_matrix(&self) -> &Self::Constraints {
        &self.a
    }
    fn constraint_rhs(&self) -> &[f64] {
        self.b.as_slice()
    }
}

/// The fixture's step and limits, with `projection_max_sweeps`.
fn kernel_config(f: &ConstrainedFixture, projection_max_sweeps: u32) -> KernelConfig<f64> {
    let mut config = KernelConfig::new(
        Step::Uniform(f.config.step_scale),
        f.config.tolerance,
        f.config.projection_tolerance,
    );
    config.max_iterations = f.config.max_iterations;
    config.projection_max_sweeps = projection_max_sweeps;
    config
}

fn to_array<const K: usize>(values: &[f64]) -> Result<[f64; K], String> {
    <[f64; K]>::try_from(values).map_err(|_| format!("expected {K} values, found {}", values.len()))
}

fn run_device_shape<const N: usize, const M: usize, const NN: usize, const MN: usize>(
    f: &ConstrainedFixture,
    projection_max_sweeps: u32,
) -> Result<PathRun, String> {
    let p = &f.problem;
    let (q_flat, c_flat) = f.objective_matrices();
    let problem = DeviceQp::<N, M, NN, MN> {
        q: FixedMatrix::from_row_major_array(to_array::<NN>(&q_flat)?),
        c: FixedVector::from_array(to_array::<N>(&c_flat)?),
        lo: FixedVector::from_array(to_array::<N>(&p.lower)?),
        hi: FixedVector::from_array(to_array::<N>(&p.upper)?),
        a: FixedMatrix::from_row_major_array(to_array::<MN>(&p.constraint_matrix)?),
        b: FixedVector::from_array(to_array::<M>(&p.constraint_rhs)?),
    };
    let mut x = FixedVector::from_array(to_array::<N>(&p.initial)?);
    let mut workspace = device::ConstrainedWorkspace::<f64, N, M>::filled(0.0);
    let config = kernel_config(f, projection_max_sweeps);
    Ok(PathRun {
        result: device::solve_constrained(
            &problem,
            &mut x,
            &mut workspace,
            &config,
            TimingMode::EarlyExitAllowed,
        )
        .map(|report| PathSolved {
            report: report.core(),
            x: x.as_slice().to_vec(),
            projection_cap_hits: report.projection_cap_hits(),
            max_constraint_violation: report.max_constraint_violation(),
            finite_trusted: None,
            infeasibility_evidence: report.infeasibility_evidence(),
        }),
    })
}

/// The `(dimension, constraints)` shapes the device kernel is instantiated for
/// here; a shape is a const-generic instantiation, not a fixture field.
fn device_shape_supported(n: usize, m: usize) -> bool {
    matches!((n, m), (2 | 3, 1..=3) | (4, 4) | (5, 5))
}

pub(super) fn run_device(f: &ConstrainedFixture, sweeps: u32) -> Result<PathRun, String> {
    match (f.dimension, f.constraints) {
        (4, 4) => run_device_shape::<4, 4, 16, 16>(f, sweeps),
        (5, 5) => run_device_shape::<5, 5, 25, 25>(f, sweeps),
        (2, 1) => run_device_shape::<2, 1, 4, 2>(f, sweeps),
        (2, 2) => run_device_shape::<2, 2, 4, 4>(f, sweeps),
        (2, 3) => run_device_shape::<2, 3, 4, 6>(f, sweeps),
        (3, 1) => run_device_shape::<3, 1, 9, 3>(f, sweeps),
        (3, 2) => run_device_shape::<3, 2, 9, 6>(f, sweeps),
        (3, 3) => run_device_shape::<3, 3, 9, 9>(f, sweeps),
        (n, m) => Err(format!(
            "no device instantiation for dimension {n}, constraints {m}"
        )),
    }
}

// --- cluster ----------------------------------------------------------------

struct ClusterQp {
    q: DenseMatrix<f64>,
    c: DenseVector<f64>,
    lo: DenseVector<f64>,
    hi: DenseVector<f64>,
    a: DenseMatrix<f64>,
    b: DenseVector<f64>,
}

impl QuadraticObjective for ClusterQp {
    type Hessian = DenseMatrix<f64>;
    fn hessian(&self) -> &Self::Hessian {
        &self.q
    }
    fn linear_term(&self) -> &[f64] {
        self.c.as_slice()
    }
}

impl BoxBounds for ClusterQp {
    type Inequalities = HasInequalities;
    fn lower_bounds(&self) -> &[f64] {
        self.lo.as_slice()
    }
    fn upper_bounds(&self) -> &[f64] {
        self.hi.as_slice()
    }
}

impl LinearInequalities for ClusterQp {
    type Constraints = DenseMatrix<f64>;
    fn constraint_matrix(&self) -> &Self::Constraints {
        &self.a
    }
    fn constraint_rhs(&self) -> &[f64] {
        self.b.as_slice()
    }
}

pub(super) fn run_cluster(f: &ConstrainedFixture, sweeps: u32) -> Result<PathRun, String> {
    let p = &f.problem;
    let (n, m) = (f.dimension, f.constraints);
    let (q, c) = f.objective_matrices();
    let dm = |rows: usize, cols: usize, data: Vec<f64>| {
        DenseMatrix::from_row_major_vec(rows, cols, data).map_err(|e| format!("{e:?}"))
    };
    let problem = ClusterQp {
        q: dm(n, n, q)?,
        c: super::dense(&c)?,
        lo: super::dense(&p.lower)?,
        hi: super::dense(&p.upper)?,
        a: dm(m, n, p.constraint_matrix.clone())?,
        b: super::dense(&p.constraint_rhs)?,
    };
    let mut x = super::dense(&p.initial)?;
    let mut workspace = ConstrainedWorkspace::new(n, m)
        .map_err(|e| format!("constrained workspace init failed: {e:?}"))?;
    let config = kernel_config(f, sweeps);
    let result = solve_constrained(
        &problem,
        &mut x,
        &mut workspace,
        &config,
        &policy_context(f.policy()),
    )
    .and_then(|record| {
        let mut coords = Vec::with_capacity(n);
        for i in 0..n {
            coords.push(x.get(i)?);
        }
        Ok(PathSolved {
            report: record.report().core(),
            infeasibility_evidence: record.report().infeasibility_evidence(),
            x: coords,
            projection_cap_hits: record.report().projection_cap_hits(),
            max_constraint_violation: record.report().max_constraint_violation(),
            finite_trusted: Some(matches!(record.finite(), FiniteEvidence::Trusted(_))),
        })
    });
    Ok(PathRun { result })
}

// --- comparison ---------------------------------------------------------------

/// Everything a schema-3 fixture reports, in the runner's category vocabulary.
pub(super) struct ConstrainedResult {
    pub(super) status_match: CategoryResult,
    pub(super) solution_within_tolerance: CategoryResult,
    pub(super) expected_failure_match: CategoryResult,
    pub(super) feasibility_within_tolerance: CategoryResult,
    /// RFC 031 §3.3: reported, never part of the pass decision.
    pub(super) difficulty: Vec<PathDifficulty>,
}

/// The difficulty figures of every path that produced a report.
fn difficulty_of(f: &ConstrainedFixture, paths: &[(&'static str, PathRun)]) -> Vec<PathDifficulty> {
    paths
        .iter()
        .filter_map(|(name, run)| {
            let solved = run.result.as_ref().ok()?;
            Some(PathDifficulty {
                path: name,
                iterations: solved.report.iterations_executed(),
                iteration_cap: f.config.max_iterations,
                cap_hits: Some(solved.projection_cap_hits),
                infeasibility_evidence: Some(solved.infeasibility_evidence),
                violation: Some(solved.max_constraint_violation),
                deviation: (!f.expected.solution.is_empty()).then(|| {
                    solved
                        .x
                        .iter()
                        .zip(&f.expected.solution)
                        .map(|(got, want)| (got - want).abs())
                        .fold(0.0, f64::max)
                }),
            })
        })
        .collect()
}

pub(super) fn run_constrained_fixture(f: &ConstrainedFixture) -> Result<ConstrainedResult, String> {
    let sweeps = f.config.projection_max_sweeps;
    let mut paths: Vec<(&'static str, PathRun)> = Vec::new();
    if f.has_device() {
        paths.push(("device", run_device(f, sweeps)?));
    }
    paths.push(("cluster", run_cluster(f, sweeps)?));

    let mut result = ConstrainedResult {
        status_match: CategoryResult::NotApplicable,
        solution_within_tolerance: CategoryResult::NotApplicable,
        expected_failure_match: CategoryResult::NotApplicable,
        feasibility_within_tolerance: CategoryResult::NotApplicable,
        difficulty: difficulty_of(f, &paths),
    };

    if f.expected.error != "none" {
        result.expected_failure_match = compare_failure(f, &paths);
        return Ok(result);
    }
    result.status_match = compare_status(f, &paths);
    if !f.expected.solution.is_empty() {
        result.solution_within_tolerance = compare_solution(f, &paths);
    }
    result.feasibility_within_tolerance = compare_feasibility(f, &paths, sweeps)?;
    Ok(result)
}

fn solved<'a>(name: &str, run: &'a PathRun) -> Result<&'a PathSolved, String> {
    run.result
        .as_ref()
        .map_err(|e| format!("{name} failed with {e:?}"))
}

fn compare_status(f: &ConstrainedFixture, paths: &[(&'static str, PathRun)]) -> CategoryResult {
    let status = match f.expected.status.as_str() {
        "converged" => SolveStatus::Converged,
        "not-converged" => SolveStatus::NotConverged,
        other => return CategoryResult::Fail(format!("unknown expected status `{other}`")),
    };
    let termination = match f.expected.termination.as_str() {
        "convergence-criterion" => TerminationReason::ConvergenceCriterion,
        "iteration-cap" => TerminationReason::IterationCap,
        "no-progress" => TerminationReason::NoProgress,
        other => return CategoryResult::Fail(format!("unknown expected termination `{other}`")),
    };
    for (name, run) in paths {
        match solved(name, run) {
            Ok(s)
                if s.report.status() == status
                    && s.report.termination() == termination
                    && f.expected
                        .infeasibility_evidence
                        .is_none_or(|expected| expected == s.infeasibility_evidence) => {}
            Ok(s) => {
                return CategoryResult::Fail(format!(
                    "{name} reported ({:?}, {:?}, infeasibility_evidence {}), expected ({status:?}, {termination:?}, infeasibility_evidence {:?})",
                    s.report.status(),
                    s.report.termination(),
                    s.infeasibility_evidence,
                    f.expected.infeasibility_evidence
                ));
            }
            Err(e) => return CategoryResult::Fail(e),
        }
    }
    CategoryResult::Pass
}

fn compare_solution(f: &ConstrainedFixture, paths: &[(&'static str, PathRun)]) -> CategoryResult {
    let (abs, rel) = (f.tolerance.solution_abs, f.tolerance.solution_rel);
    let mut reference: Option<(&str, &Vec<f64>)> = None;
    for (name, run) in paths {
        let s = match solved(name, run) {
            Ok(s) => s,
            Err(e) => return CategoryResult::Fail(e),
        };
        for (i, (got, want)) in s.x.iter().zip(&f.expected.solution).enumerate() {
            if !within_tolerance(*got, *want, abs, rel) {
                return CategoryResult::Fail(format!(
                    "{name} solution[{i}]={got} expected={want} abs={abs} rel={rel}"
                ));
            }
        }
        if let Some((ref_name, ref_x)) = reference {
            for (i, (a, b)) in ref_x.iter().zip(&s.x).enumerate() {
                if !within_tolerance(*b, *a, abs, rel) {
                    return CategoryResult::Fail(format!(
                        "cross-path solution[{i}] {ref_name}={a} {name}={b} abs={abs} rel={rel}"
                    ));
                }
            }
        } else {
            reference = Some((name, &s.x));
        }
    }
    CategoryResult::Pass
}

fn compare_failure(f: &ConstrainedFixture, paths: &[(&'static str, PathRun)]) -> CategoryResult {
    let expected = match f.expected.error.as_str() {
        "invalid-input" => "invalid_input",
        "non-finite-input" => "non_finite_input",
        "numerical-domain" => "numerical_domain",
        "overflow" => "overflow",
        other => return CategoryResult::Fail(format!("unknown expected error `{other}`")),
    };
    for (name, run) in paths {
        match &run.result {
            Err(e) if error_code_to_str(*e) == expected => {}
            Err(e) => {
                return CategoryResult::Fail(format!("{name} error={e:?}, expected={expected:?}"));
            }
            Ok(s) => {
                return CategoryResult::Fail(format!(
                    "expected {name} error {expected:?}, got report {:?}",
                    s.report
                ));
            }
        }
    }
    CategoryResult::Pass
}

/// The feasibility category.
///
/// * Feasible fixtures (`violation_max`): the returned point violates its own
///   constraints by at most that much, no projection hit its cap, and — for a
///   trusted fixture — the record says finiteness was trusted.
/// * Infeasible fixtures (`violation_min`): the projection hits its cap
///   (`projection_cap_hits > 0`, RFC 027 §0.3.4) and the violation is **not
///   shrinking**: rerunning at ten times the sweep cap must not reduce it, and
///   it must stay at least `violation_min`. A polyhedron with no feasible point
///   cannot have a shrinking violation; one that did would be converging on a
///   point it should not be able to reach.
fn compare_feasibility(
    f: &ConstrainedFixture,
    paths: &[(&'static str, PathRun)],
    sweeps: u32,
) -> Result<CategoryResult, String> {
    if let Some(max) = f.expected.violation_max {
        for (name, run) in paths {
            let s = solved(name, run)?;
            if s.max_constraint_violation > max {
                return Ok(CategoryResult::Fail(format!(
                    "{name} violation {} exceeds {max}",
                    s.max_constraint_violation
                )));
            }
            if s.projection_cap_hits != 0 {
                return Ok(CategoryResult::Fail(format!(
                    "{name} hit the projection cap {} time(s) on a feasible fixture",
                    s.projection_cap_hits
                )));
            }
            if f.validation_state == "trusted-by-caller"
                && *name == "cluster"
                && s.finite_trusted != Some(true)
            {
                return Ok(CategoryResult::Fail(
                    "cluster record does not say finiteness was trusted".to_owned(),
                ));
            }
        }
    }
    if let Some(min) = f.expected.violation_min {
        let longer = sweeps.saturating_mul(10);
        for (name, run) in paths {
            let short = solved(name, run)?;
            let long_run = if *name == "device" {
                run_device(f, longer)?
            } else {
                run_cluster(f, longer)?
            };
            let long = solved(name, &long_run)?;
            if short.projection_cap_hits == 0 || long.projection_cap_hits == 0 {
                return Ok(CategoryResult::Fail(format!(
                    "{name}: an infeasible polyhedron must hit the projection cap (short {}, long {})",
                    short.projection_cap_hits, long.projection_cap_hits
                )));
            }
            if short.max_constraint_violation < min || long.max_constraint_violation < min {
                return Ok(CategoryResult::Fail(format!(
                    "{name}: violation {} / {} is below the required {min}",
                    short.max_constraint_violation, long.max_constraint_violation
                )));
            }
            if long.max_constraint_violation < short.max_constraint_violation - 1e-9 {
                return Ok(CategoryResult::Fail(format!(
                    "{name}: violation shrank from {} to {} with ten times the sweeps",
                    short.max_constraint_violation, long.max_constraint_violation
                )));
            }
        }
    }
    Ok(CategoryResult::Pass)
}

/// RFC 058 S2: the coverage a caller who *does* request symmetry would
/// record — `Checked` with the check actually run for a general-form `Q`,
/// `NotApplicable` for a `quadratic_diag`-sourced one, where asymmetry is
/// unrepresentable by construction. Not production wiring: nothing in the
/// solve path calls this, by design (RFC 058 §4.2 — never inside the solve
/// loop, only where a caller asks). `pub(super)`, not `#[cfg(test)]`: RFC
/// 062 S4's corpus-wide invariant, in `conformance.rs`'s own test module,
/// calls the same real check instead of re-deriving it from
/// `uses_general_objective_form()` alone, and RFC 063 S2 moves that same
/// invariant into `conformance::run()`'s runtime path, which needs this
/// reachable outside `cfg(test)` too.
pub(super) fn symmetry_coverage_of(
    f: &ConstrainedFixture,
) -> Result<loeres::validation::SymmetryCoverage, loeres::SolverError> {
    use loeres::validation::SymmetryCoverage;
    if f.uses_general_objective_form() {
        let (q, _) = f.objective_matrices();
        let view = loeres::MatrixView::from_row_major(&q, f.dimension, f.dimension)?;
        loeres::require_symmetric(&view)?;
        Ok(SymmetryCoverage::Checked)
    } else {
        Ok(SymmetryCoverage::NotApplicable)
    }
}

// ---------------------------------------------------------------------------
// Host property test: projection output satisfies the constraints
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::super::load_constrained_fixtures;
    use super::*;

    fn fixture_from(
        n: usize,
        m: usize,
        a: Vec<f64>,
        b: Vec<f64>,
        t: Vec<f64>,
        projection_tolerance: f64,
    ) -> ConstrainedFixture {
        ConstrainedFixture {
            fixture_contract: FixtureContract::Constrained,
            fixture_id: "property".to_owned(),
            suite: "smoke".to_owned(),
            problem_class: "box_quadratic_linear_inequalities".to_owned(),
            solver_family: "constrained_projected_first_order".to_owned(),
            dimension: n,
            constraints: m,
            scalar_family: "float".to_owned(),
            validation_state: "validate-all-inputs".to_owned(),
            conformance_groups: vec![
                "device-reference-smoke".to_owned(),
                "cluster-reference-smoke".to_owned(),
            ],
            variant: "solve".to_owned(),
            config: ConstrainedConfig {
                max_iterations: 5000,
                tolerance: 1e-12,
                step_scale: 1.0,
                projection_max_sweeps: 500_000,
                projection_tolerance,
            },
            problem: ConstrainedProblem {
                lower: vec![-10.0; n],
                upper: vec![10.0; n],
                initial: vec![0.0; n],
                quadratic_diag: Some(vec![1.0; n]),
                center: Some(t),
                quadratic: None,
                linear: None,
                constraint_matrix: a,
                constraint_rhs: b,
            },
            expected: ConstrainedExpected {
                status: "converged".to_owned(),
                termination: "convergence-criterion".to_owned(),
                solution: Vec::new(),
                error: "none".to_owned(),
                violation_max: None,
                violation_min: None,
                infeasibility_certificate: None,
                infeasibility_evidence: None,
            },
            tolerance: ConstrainedTolerance {
                solution_abs: 1e-6,
                solution_rel: 1e-6,
            },
        }
    }

    /// RFC 027 S4 host property test: on random **feasible** polyhedra, the
    /// returned point satisfies every constraint within `projection_tolerance`
    /// and the box exactly, on the device and cluster kernels, at every
    /// instantiated shape.
    #[test]
    fn random_feasible_polyhedra_are_satisfied_within_the_projection_tolerance() {
        let mut state: u64 = 0xA24B_AED4_963E_E407;
        let mut next = move || {
            state = state
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            ((state >> 11) as f64) / ((1u64 << 53) as f64)
        };
        let tolerance = 1e-11;
        let mut checked = 0;
        for &(n, m) in &[(2, 1), (2, 2), (2, 3), (3, 1), (3, 2), (3, 3)] {
            for _ in 0..25 {
                let a: Vec<f64> = (0..n * m).map(|_| next() * 4.0 - 2.0).collect();
                if (0..m).any(|i| a[i * n..(i + 1) * n].iter().map(|v| v * v).sum::<f64>() < 0.09) {
                    continue;
                }
                let feasible: Vec<f64> = (0..n).map(|_| next() * 4.0 - 2.0).collect();
                let b: Vec<f64> = (0..m)
                    .map(|i| {
                        a[i * n..(i + 1) * n]
                            .iter()
                            .zip(&feasible)
                            .map(|(x, y)| x * y)
                            .sum::<f64>()
                            + next() * 0.5
                    })
                    .collect();
                let t: Vec<f64> = (0..n).map(|_| next() * 12.0 - 6.0).collect();
                let f = fixture_from(n, m, a, b, t, tolerance);
                for (name, run) in [
                    (
                        "device",
                        run_device(&f, f.config.projection_max_sweeps).unwrap(),
                    ),
                    (
                        "cluster",
                        run_cluster(&f, f.config.projection_max_sweeps).unwrap(),
                    ),
                ] {
                    let s = run
                        .result
                        .unwrap_or_else(|e| panic!("{name} n={n} m={m}: {e:?}"));
                    assert!(
                        s.max_constraint_violation <= tolerance,
                        "{name} n={n} m={m}: violation {} exceeds {tolerance}",
                        s.max_constraint_violation
                    );
                    assert_eq!(s.projection_cap_hits, 0, "{name} n={n} m={m}");
                    assert!(
                        s.x.iter().all(|v| (-10.0..=10.0).contains(v)),
                        "{name} n={n} m={m}: left the box: {:?}",
                        s.x
                    );
                    checked += 1;
                }
            }
        }
        assert!(checked > 200, "too few usable instances: {checked}");
    }

    #[test]
    fn identity_is_numeric_equality_plus_a_nan_check() {
        assert!(identical(0.0, -0.0));
        assert!(identical(-0.0, 0.0));
        assert!(identical(1.5, 1.5));
        assert!(!identical(1.5, 1.5000000000000002));
        assert!(!identical(f64::NAN, f64::NAN));
        assert!(!identical(f64::NAN, 0.0));
        // Raw bits do see the difference the rule deliberately ignores.
        assert_ne!(0.0_f64.to_bits(), (-0.0_f64).to_bits());
    }

    /// RFC 058 S1 proof: a file carrying both objective forms is refused,
    /// naming both keys of each form.
    #[test]
    fn both_objective_forms_present_is_refused_naming_all_four_keys() {
        let mut fixture = fixture_from(2, 1, vec![1.0, 1.0], vec![1.0], vec![2.0, 2.0], 1e-12);
        fixture.problem.quadratic = Some(vec![1.0, 0.0, 0.0, 1.0]);
        fixture.problem.linear = Some(vec![-2.0, -2.0]);
        let err = fixture
            .validate("smoke")
            .expect_err("both objective forms present must be refused");
        for key in ["quadratic_diag", "center", "quadratic", "linear"] {
            assert!(err.contains(key), "refusal does not name `{key}`: {err}");
        }
    }

    /// RFC 058 S1 proof: a file carrying neither objective form is refused.
    #[test]
    fn neither_objective_form_present_is_refused() {
        let mut fixture = fixture_from(2, 1, vec![1.0, 1.0], vec![1.0], vec![2.0, 2.0], 1e-12);
        fixture.problem.quadratic_diag = None;
        fixture.problem.center = None;
        assert!(fixture.validate("smoke").is_err());
    }

    /// RFC 058 S1 proof: a sugar fixture and a hand-written general-form twin
    /// of the same problem — `Q = diag([1, 1])`, `c = -(1·2, 1·2)` — produce an
    /// identical minimiser within the corpus epsilon `1e-5`, on both the
    /// device and cluster kernels.
    #[test]
    fn a_general_form_twin_produces_an_identical_minimiser_within_corpus_epsilon() {
        const EPSILON: f64 = 1e-5;
        let sugar = fixture_from(2, 1, vec![1.0, 1.0], vec![1.0], vec![2.0, 2.0], 1e-13);
        let mut general = sugar.clone();
        general.problem.quadratic_diag = None;
        general.problem.center = None;
        general.problem.quadratic = Some(vec![1.0, 0.0, 0.0, 1.0]);
        general.problem.linear = Some(vec![-2.0, -2.0]);
        sugar.validate("smoke").unwrap();
        general.validate("smoke").unwrap();
        assert!(!sugar.uses_general_objective_form());
        assert!(general.uses_general_objective_form());

        let sweeps = sugar.config.projection_max_sweeps;
        for (name, run_a, run_b) in [
            (
                "device",
                run_device(&sugar, sweeps).unwrap(),
                run_device(&general, sweeps).unwrap(),
            ),
            (
                "cluster",
                run_cluster(&sugar, sweeps).unwrap(),
                run_cluster(&general, sweeps).unwrap(),
            ),
        ] {
            let a = solved("sugar", &run_a).unwrap();
            let b = solved("general", &run_b).unwrap();
            for (i, (x, y)) in a.x.iter().zip(&b.x).enumerate() {
                assert!(
                    (x - y).abs() <= EPSILON,
                    "{name} coordinate {i}: sugar {x}, general {y}"
                );
            }
        }
    }

    /// What the library says of a `Q` whose entry `(0, 1)` is not its mirror.
    fn not_symmetric() -> loeres::SolverError {
        let fault = loeres::InputFault::new(loeres::Input::Matrix, loeres::Fault::NotSymmetric);
        loeres::SolverError::InvalidInput(fault.at_entry(0, 1))
    }

    /// RFC 058 S2 proof: an asymmetric `Q` is refused when symmetry coverage
    /// is requested, and a symmetric one is accepted.
    #[test]
    fn an_asymmetric_q_is_refused_and_a_symmetric_one_is_accepted() {
        let sugar = fixture_from(2, 1, vec![1.0, 1.0], vec![1.0], vec![2.0, 2.0], 1e-12);
        let mut symmetric = sugar.clone();
        symmetric.problem.quadratic_diag = None;
        symmetric.problem.center = None;
        symmetric.problem.quadratic = Some(vec![2.0, 1.0, 1.0, 3.0]);
        symmetric.problem.linear = Some(vec![0.0, 0.0]);
        assert_eq!(
            symmetry_coverage_of(&symmetric),
            Ok(loeres::validation::SymmetryCoverage::Checked)
        );

        let mut asymmetric = symmetric.clone();
        asymmetric.problem.quadratic = Some(vec![2.0, 1.0, 5.0, 3.0]);
        assert_eq!(symmetry_coverage_of(&asymmetric), Err(not_symmetric()));
    }

    /// RFC 058 S2 proof: a `quadratic_diag`-sourced problem reports
    /// `NotApplicable`, not `Checked` — asymmetry is unrepresentable by
    /// construction for it, regardless of its actual numeric values.
    #[test]
    fn a_diagonal_sourced_problem_reports_symmetry_not_applicable() {
        let sugar = fixture_from(2, 1, vec![1.0, 1.0], vec![1.0], vec![2.0, 2.0], 1e-12);
        assert!(!sugar.uses_general_objective_form());
        assert_eq!(
            symmetry_coverage_of(&sugar),
            Ok(loeres::validation::SymmetryCoverage::NotApplicable)
        );
    }

    /// RFC 062 S5 proof: a negative off-diagonal in a general-form `Q` is
    /// ordinary (`[[2,-1],[-1,2]]` is positive definite) and must stay
    /// accepted — the finiteness check this slice adds is not a positivity
    /// check in disguise.
    #[test]
    fn a_general_form_fixture_with_a_negative_off_diagonal_is_accepted() {
        let mut general = fixture_from(2, 1, vec![1.0, 1.0], vec![1.0], vec![0.0, 0.0], 1e-12);
        general.problem.quadratic_diag = None;
        general.problem.center = None;
        general.problem.quadratic = Some(vec![2.0, -1.0, -1.0, 2.0]);
        general.problem.linear = Some(vec![0.0, 0.0]);
        assert!(general.validate_objective_form(2).is_ok());
    }

    /// RFC 062 S5 proof: a non-finite entry in a general-form `Q` or `c` is
    /// refused — the gap this slice closes (the branch previously checked
    /// only lengths).
    #[test]
    fn a_general_form_fixture_with_a_non_finite_entry_is_refused() {
        let mut general = fixture_from(2, 1, vec![1.0, 1.0], vec![1.0], vec![0.0, 0.0], 1e-12);
        general.problem.quadratic_diag = None;
        general.problem.center = None;
        general.problem.quadratic = Some(vec![2.0, -1.0, -1.0, f64::NAN]);
        general.problem.linear = Some(vec![0.0, 0.0]);
        let err = general
            .validate_objective_form(2)
            .expect_err("a NaN quadratic entry must be refused");
        assert!(err.contains("quadratic must be finite"), "{err}");

        general.problem.quadratic = Some(vec![2.0, -1.0, -1.0, 2.0]);
        general.problem.linear = Some(vec![0.0, f64::INFINITY]);
        let err = general
            .validate_objective_form(2)
            .expect_err("an infinite linear entry must be refused");
        assert!(err.contains("linear must be finite"), "{err}");
    }

    fn load_general_q_fixture() -> ConstrainedFixture {
        load_constrained_fixtures("smoke")
            .unwrap()
            .into_iter()
            .find(|f| f.fixture_id == "qp-linear-2d-general-q-001")
            .expect("the general-q fixture must be in the smoke corpus")
    }

    /// RFC 058 Amendment 6, §5 proof 3: the real general-`Q` fixture reports
    /// symmetry `Checked`, not `NotApplicable` — the first, and (per the
    /// corpus invariant above) only, fixture for which that is true.
    #[test]
    fn the_real_general_q_fixture_reports_symmetry_checked() {
        let f = load_general_q_fixture();
        assert!(f.uses_general_objective_form());
        assert_eq!(
            symmetry_coverage_of(&f),
            Ok(loeres::validation::SymmetryCoverage::Checked)
        );
    }

    /// RFC 058 Amendment 6, §5 proof 4: transpose-breaking the real
    /// fixture's `Q` (so `q[0*n+1] != q[1*n+0]`) is refused, at that entry —
    /// the first time S2's check has had
    /// anything real to catch, since every other constrained fixture's `Q`
    /// is diagonal and a diagonal matrix cannot be asymmetric.
    #[test]
    fn an_asymmetric_mutation_of_the_real_general_q_fixture_is_refused() {
        let mut f = load_general_q_fixture();
        let mut q = f.problem.quadratic.clone().unwrap();
        let (row0_col1, row1_col0) = (1, 2); // n = 2: q[0*n+1], q[1*n+0]
        assert_eq!(
            q[row0_col1], q[row1_col0],
            "the real fixture's Q must start symmetric"
        );
        q[row0_col1] += 1.0;
        f.problem.quadratic = Some(q);
        assert_eq!(symmetry_coverage_of(&f), Err(not_symmetric()));
    }
}
