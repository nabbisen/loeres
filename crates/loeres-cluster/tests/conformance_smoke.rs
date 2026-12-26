//! RFC 067 S4: this crate's own copy of `conformance/smoke` (all 28 files --
//! `cluster-reference-smoke` is the whole suite, and `trusted-cache-smoke`'s
//! nine are already inside it), run against this crate's own public API.
//! `xtask`'s `conformance` gate asserts the packaged copy under
//! `tests/conformance/smoke` is byte-identical to the tracked source; this
//! test asserts the copy actually solves. No cross-backend comparison,
//! difficulty scoring, or RFC-016 identity check -- RFC 067 §5 asks each
//! carrying crate to assert the groups *it* can, not reproduce the full
//! `xtask` corpus runner's fidelity.

use std::fs;
use std::path::PathBuf;

use loeres::validation::{TrustToken, TrustedByCaller, ValidationScope};
use loeres::{
    BoxBounds, ContiguousVectorAccess, LinearInequalities, QuadraticObjective, SolveStatus,
    SolverError, error_code_to_str,
};
use loeres_backend_std::{DenseMatrix, DenseVector};
use loeres_cluster::{
    CacheableProjectedFirstOrderProblem, CachedValidationEvidence, ClusterCancellationToken,
    ClusterConstrainedWorkspace, ClusterExecutionContext, ClusterProjectedFirstOrderProblem,
    ClusterProjectedFirstOrderWorkspace, ClusterValidationPolicy, ConstrainedProjectedConfig,
    ModelIdentity, MutationEpoch, ProjectedFirstOrderConfig, ProjectedFirstOrderFiniteEvidence,
    ProjectedFirstOrderSolveOptions, ProvidedValidationEvidence, ScalarFamilyId,
    ValidationEvidenceCache, ValidationEvidenceKey, ValidationProblemClassId,
    ValidationSolverFamilyId, solve_constrained_projected_first_order_dyn,
    solve_projected_first_order_dyn, solve_projected_first_order_dyn_cached,
};
use serde::Deserialize;

fn fixtures_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/conformance/smoke")
}

fn read_fixture<T: for<'de> Deserialize<'de>>(name: &str) -> T {
    let path = fixtures_dir().join(name);
    let source = fs::read_to_string(&path)
        .unwrap_or_else(|error| panic!("cannot read {}: {error}", path.display()));
    toml::from_str(&source)
        .unwrap_or_else(|error| panic!("cannot parse {}: {error}", path.display()))
}

fn within_tolerance(actual: f64, expected: f64, abs: f64, rel: f64) -> bool {
    (actual - expected).abs() <= abs.max(rel * expected.abs())
}

fn dense(values: &[f64]) -> DenseVector<f64> {
    DenseVector::from_vec(values.to_vec()).unwrap_or_else(|e| panic!("dense vector failed: {e:?}"))
}

// ---------------------------------------------------------------------------
// 1. Diagonal box QP: the four "baseline" fixtures (plain, uncached solve).
// ---------------------------------------------------------------------------

const BASELINE_FIXTURES: &[&str] = &[
    "pfo-box-converged-001.toml",
    "pfo-box-invalid-bound-001.toml",
    "pfo-box-not-converged-001.toml",
    "pfo-box-zero-coordinate-001.toml",
];

#[derive(Deserialize)]
struct DiagonalFixture {
    fixture_id: String,
    config: DiagonalConfig,
    problem: DiagonalProblem,
    expected: DiagonalExpected,
    tolerance: DiagonalTolerance,
}

#[derive(Deserialize)]
struct DiagonalConfig {
    max_iterations: u32,
    tolerance: f64,
    step_scale: f64,
}

#[derive(Deserialize)]
struct DiagonalProblem {
    lower: Vec<f64>,
    upper: Vec<f64>,
    initial: Vec<f64>,
    quadratic_diag: Vec<f64>,
    center: Vec<f64>,
}

#[derive(Deserialize)]
struct DiagonalExpected {
    status: String,
    solution: Vec<f64>,
    error: String,
}

#[derive(Deserialize)]
struct DiagonalTolerance {
    solution_abs: f64,
    solution_rel: f64,
}

#[derive(Clone)]
struct DiagonalProblemAdapter {
    lower: DenseVector<f64>,
    upper: DenseVector<f64>,
    q: [f64; 2],
    center: [f64; 2],
    step_scale: f64,
}

impl ClusterProjectedFirstOrderProblem<f64> for DiagonalProblemAdapter {
    fn dimension(&self) -> usize {
        2
    }

    fn bounds(&self) -> (&DenseVector<f64>, &DenseVector<f64>) {
        (&self.lower, &self.upper)
    }

    fn gradient_at(
        &self,
        x: &DenseVector<f64>,
        grad: &mut DenseVector<f64>,
    ) -> Result<(), SolverError> {
        let x = x
            .as_contiguous()
            .ok_or(SolverError::InternalInvariantViolation)?;
        let grad = loeres::ContiguousVectorAccessMut::as_contiguous_mut(grad)
            .ok_or(SolverError::InternalInvariantViolation)?;
        for i in 0..2 {
            grad[i] = self.q[i] * (x[i] - self.center[i]);
        }
        Ok(())
    }

    fn step_scale(&self) -> f64 {
        self.step_scale
    }
}

fn diagonal_adapter(fixture: &DiagonalFixture) -> DiagonalProblemAdapter {
    let array2 = |v: &[f64]| -> [f64; 2] {
        <[f64; 2]>::try_from(v).unwrap_or_else(|_| panic!("expected 2 values, found {v:?}"))
    };
    DiagonalProblemAdapter {
        lower: dense(&fixture.problem.lower),
        upper: dense(&fixture.problem.upper),
        q: array2(&fixture.problem.quadratic_diag),
        center: array2(&fixture.problem.center),
        step_scale: fixture.config.step_scale,
    }
}

#[test]
fn baseline_fixtures_match_their_expectations() {
    let mut failures = Vec::new();
    for name in BASELINE_FIXTURES {
        let fixture: DiagonalFixture = read_fixture(name);
        let problem = diagonal_adapter(&fixture);
        let mut x = dense(&fixture.problem.initial);
        let mut workspace = ClusterProjectedFirstOrderWorkspace::new(2)
            .unwrap_or_else(|e| panic!("workspace init failed: {e:?}"));
        let config = ProjectedFirstOrderConfig {
            max_iterations: fixture.config.max_iterations,
            tolerance: fixture.config.tolerance,
        };
        let ctx = ClusterExecutionContext::new(
            ClusterCancellationToken::new(),
            0,
            ClusterValidationPolicy::ValidateAllInputs,
        );
        let result =
            solve_projected_first_order_dyn(&problem, &mut x, &mut workspace, &config, &ctx);
        check_diagonal_outcome(&fixture, result, &x, &mut failures);
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

fn check_diagonal_outcome(
    fixture: &DiagonalFixture,
    result: Result<loeres_cluster::ProjectedFirstOrderSolveRecord, SolverError>,
    x: &DenseVector<f64>,
    failures: &mut Vec<String>,
) {
    if fixture.expected.error != "none" {
        let expected_error = match fixture.expected.error.as_str() {
            "invalid-input" => "invalid_input",
            "non-finite-input" => "non_finite_input",
            "numerical-domain" => "numerical_domain",
            other => panic!("{}: unknown expected error `{other}`", fixture.fixture_id),
        };
        match result {
            Err(error) if error_code_to_str(error) == expected_error => {}
            other => failures.push(format!(
                "{}: expected error {expected_error:?}, got {:?}",
                fixture.fixture_id,
                other.map(|r| r.report)
            )),
        }
        return;
    }
    let record = match result {
        Ok(record) => record,
        Err(error) => {
            failures.push(format!(
                "{}: solve failed with {error:?}",
                fixture.fixture_id
            ));
            return;
        }
    };
    let expected_status = match fixture.expected.status.as_str() {
        "converged" => SolveStatus::Converged,
        "not-converged" => SolveStatus::NotConverged,
        other => panic!("{}: unknown expected status `{other}`", fixture.fixture_id),
    };
    if record.report.status() != expected_status {
        failures.push(format!(
            "{}: status={:?}, expected={expected_status:?}",
            fixture.fixture_id,
            record.report.status()
        ));
        return;
    }
    let Some(got) = x.as_contiguous() else {
        failures.push(format!(
            "{}: solution is not contiguous",
            fixture.fixture_id
        ));
        return;
    };
    let abs = fixture.tolerance.solution_abs;
    let rel = fixture.tolerance.solution_rel;
    for (i, (&got, &want)) in got.iter().zip(&fixture.expected.solution).enumerate() {
        if !within_tolerance(got, want, abs, rel) {
            failures.push(format!(
                "{}: solution[{i}]={got} expected={want} abs={abs} rel={rel}",
                fixture.fixture_id
            ));
        }
    }
}

// ---------------------------------------------------------------------------
// 2. The "cache" contract: all nine fixtures, exercising the real RFC 015
//    validation-evidence cache (`loeres_cluster`'s own public API).
// ---------------------------------------------------------------------------

#[derive(Deserialize)]
struct CacheFixture {
    fixture_id: String,
    #[serde(default)]
    execution_mode: Option<String>,
    evidence_state: String,
    config: DiagonalConfig,
    problem: DiagonalProblem,
    expected: DiagonalExpected,
    tolerance: DiagonalTolerance,
}

fn cache_evidence(scope: ValidationScope) -> CachedValidationEvidence {
    CachedValidationEvidence {
        model_checked_scope: scope,
        finite: ProjectedFirstOrderFiniteEvidence::Scanned,
    }
}

const CACHE_SOLVE_FIXTURES: &[&str] = &[
    "pfo-cache-current-iterate-nonfinite-001.toml",
    "pfo-cache-hot-loop-numerical-domain-001.toml",
    "pfo-cache-insufficient-scope-valid-001.toml",
    "pfo-cache-match-001.toml",
    "pfo-cache-miss-valid-001.toml",
    "pfo-cache-stale-epoch-001.toml",
    "pfo-cache-wrong-identity-001.toml",
];

const CACHE_INSERT_FIXTURES: &[&str] = &[
    "pfo-cache-reject-sentinel-identity-001.toml",
    "pfo-cache-reject-trusted-evidence-001.toml",
];

#[test]
fn cache_solve_fixtures_match_their_expectations() {
    let mut failures = Vec::new();
    for name in CACHE_SOLVE_FIXTURES {
        let fixture: CacheFixture = read_fixture(name);
        assert_eq!(
            fixture.execution_mode.as_deref().unwrap_or("solve"),
            "solve",
            "{} is listed as a cache-insert fixture",
            fixture.fixture_id
        );
        let adapter = DiagonalProblemAdapter {
            lower: dense(&fixture.problem.lower),
            upper: dense(&fixture.problem.upper),
            q: <[f64; 2]>::try_from(fixture.problem.quadratic_diag.as_slice())
                .unwrap_or([f64::NAN, f64::NAN]),
            center: <[f64; 2]>::try_from(fixture.problem.center.as_slice())
                .unwrap_or([f64::NAN, f64::NAN]),
            step_scale: fixture.config.step_scale,
        };
        let mut problem = CacheableProjectedFirstOrderProblem::new(adapter)
            .unwrap_or_else(|e| panic!("cacheable problem init failed: {e:?}"));
        let mut cache = ValidationEvidenceCache::new();
        let mut provided = None;
        match fixture.evidence_state.as_str() {
            "cached-validation-match"
            | "cached-validation-current-iterate-nonfinite"
            | "cached-validation-hot-loop-numerical-domain" => {
                cache
                    .insert(
                        problem.projected_first_order_key(),
                        cache_evidence(ValidationScope::FINITE),
                    )
                    .unwrap_or_else(|e| panic!("cache insert setup failed: {e:?}"));
            }
            "cached-validation-miss" => {}
            "cached-validation-insufficient-scope" => {
                cache
                    .insert(
                        problem.projected_first_order_key(),
                        cache_evidence(ValidationScope::EMPTY),
                    )
                    .unwrap_or_else(|e| panic!("cache insert setup failed: {e:?}"));
            }
            "cached-validation-wrong-identity" => {
                provided = Some(ProvidedValidationEvidence {
                    key: ValidationEvidenceKey {
                        model_identity: ModelIdentity::NON_CACHEABLE,
                        ..problem.projected_first_order_key()
                    },
                    evidence: cache_evidence(ValidationScope::FINITE),
                });
            }
            "cached-validation-stale-epoch" => {
                let old_key = problem.projected_first_order_key();
                problem
                    .mutate(|_| Ok(()))
                    .unwrap_or_else(|e| panic!("cacheable problem mutation setup failed: {e:?}"));
                provided = Some(ProvidedValidationEvidence {
                    key: old_key,
                    evidence: cache_evidence(ValidationScope::FINITE),
                });
            }
            other => panic!("{}: unknown evidence_state `{other}`", fixture.fixture_id),
        }

        let mut x = dense(&fixture.problem.initial);
        let mut workspace = ClusterProjectedFirstOrderWorkspace::new(2)
            .unwrap_or_else(|e| panic!("workspace init failed: {e:?}"));
        let config = ProjectedFirstOrderConfig {
            max_iterations: fixture.config.max_iterations,
            tolerance: fixture.config.tolerance,
        };
        let ctx = ClusterExecutionContext::new(
            ClusterCancellationToken::new(),
            0,
            ClusterValidationPolicy::RespectBackendValidationState,
        );
        let options = ProjectedFirstOrderSolveOptions {
            provided_evidence: provided.as_ref(),
            cache: Some(&cache),
        };
        let result = solve_projected_first_order_dyn_cached(
            &problem,
            &mut x,
            &mut workspace,
            &config,
            &ctx,
            &options,
        );

        let diagonal_fixture = DiagonalFixture {
            fixture_id: fixture.fixture_id.clone(),
            config: DiagonalConfig {
                max_iterations: fixture.config.max_iterations,
                tolerance: fixture.config.tolerance,
                step_scale: fixture.config.step_scale,
            },
            problem: DiagonalProblem {
                lower: fixture.problem.lower.clone(),
                upper: fixture.problem.upper.clone(),
                initial: fixture.problem.initial.clone(),
                quadratic_diag: fixture.problem.quadratic_diag.clone(),
                center: fixture.problem.center.clone(),
            },
            expected: DiagonalExpected {
                status: fixture.expected.status.clone(),
                solution: fixture.expected.solution.clone(),
                error: fixture.expected.error.clone(),
            },
            tolerance: DiagonalTolerance {
                solution_abs: fixture.tolerance.solution_abs,
                solution_rel: fixture.tolerance.solution_rel,
            },
        };
        check_diagonal_outcome(&diagonal_fixture, result, &x, &mut failures);
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn cache_insert_fixtures_match_their_expectations() {
    let mut failures = Vec::new();
    for name in CACHE_INSERT_FIXTURES {
        let fixture: CacheFixture = read_fixture(name);
        assert_eq!(
            fixture.execution_mode.as_deref(),
            Some("cache-insert"),
            "{} is listed as a solve fixture",
            fixture.fixture_id
        );
        let mut cache = ValidationEvidenceCache::new();
        let result = match fixture.evidence_state.as_str() {
            "cache-insert-trusted-evidence" => {
                let trust = TrustedByCaller::caller_assertion(
                    ValidationScope::FINITE,
                    TrustToken::new(17),
                    Some("rfc017-conformance"),
                );
                let key = ValidationEvidenceKey {
                    model_identity: ModelIdentity::NON_CACHEABLE,
                    mutation_epoch: MutationEpoch::INITIAL,
                    solver_family: ValidationSolverFamilyId::ProjectedFirstOrder,
                    problem_class: ValidationProblemClassId::BoxBoundFirstOrder,
                    scalar_family: ScalarFamilyId::Float64,
                };
                cache.insert(
                    key,
                    CachedValidationEvidence {
                        model_checked_scope: ValidationScope::FINITE,
                        finite: ProjectedFirstOrderFiniteEvidence::Trusted(trust),
                    },
                )
            }
            "cache-insert-sentinel-identity" => {
                let key = ValidationEvidenceKey {
                    model_identity: ModelIdentity::NON_CACHEABLE,
                    mutation_epoch: MutationEpoch::INITIAL,
                    solver_family: ValidationSolverFamilyId::ProjectedFirstOrder,
                    problem_class: ValidationProblemClassId::BoxBoundFirstOrder,
                    scalar_family: ScalarFamilyId::Float64,
                };
                cache.insert(key, cache_evidence(ValidationScope::FINITE))
            }
            other => panic!("{}: unknown evidence_state `{other}`", fixture.fixture_id),
        };
        let expected_error = match fixture.expected.error.as_str() {
            "invalid-input" => "invalid_input",
            other => panic!("{}: unknown expected error `{other}`", fixture.fixture_id),
        };
        match result {
            Err(error) if error_code_to_str(error) == expected_error => {}
            other => failures.push(format!(
                "{}: expected error {expected_error:?}, got {other:?}",
                fixture.fixture_id
            )),
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

// ---------------------------------------------------------------------------
// 3. The "constrained" contract: box + linear inequalities, all 15 fixtures.
// ---------------------------------------------------------------------------

const CONSTRAINED_FIXTURES: &[&str] = &[
    "qp-linear-2d-general-q-001.toml",
    "qp-linear-2d-hot-loop-nan-001.toml",
    "qp-linear-2d-infeasible-001.toml",
    "qp-linear-2d-psd-singular-discriminator-001.toml",
    "qp-linear-2d-psd-singular-negative-pivot-001.toml",
    "qp-linear-2d-psd-singular-tolerance-001.toml",
    "qp-linear-2d-review-054-001.toml",
    "qp-linear-2d-single-active-001.toml",
    "qp-linear-2d-three-halfspaces-001.toml",
    "qp-linear-2d-trust-skip-001.toml",
    "qp-linear-2d-vertex-001.toml",
    "qp-linear-2d-zero-row-001.toml",
    "qp-linear-3d-single-001.toml",
    "qp-linear-3d-symmetric-001.toml",
    "qp-linear-3d-vertex-001.toml",
];

#[derive(Deserialize)]
struct ConstrainedFixture {
    fixture_id: String,
    dimension: usize,
    constraints: usize,
    validation_state: String,
    config: ConstrainedConfig,
    problem: ConstrainedProblem,
    expected: ConstrainedExpected,
    tolerance: ConstrainedTolerance,
}

#[derive(Deserialize)]
struct ConstrainedConfig {
    max_iterations: u32,
    tolerance: f64,
    step_scale: f64,
    projection_max_sweeps: u32,
    projection_tolerance: f64,
}

#[derive(Deserialize)]
struct ConstrainedProblem {
    lower: Vec<f64>,
    upper: Vec<f64>,
    initial: Vec<f64>,
    #[serde(default)]
    quadratic_diag: Option<Vec<f64>>,
    #[serde(default)]
    center: Option<Vec<f64>>,
    #[serde(default)]
    quadratic: Option<Vec<f64>>,
    #[serde(default)]
    linear: Option<Vec<f64>>,
    constraint_matrix: Vec<f64>,
    constraint_rhs: Vec<f64>,
}

#[derive(Deserialize)]
struct ConstrainedExpected {
    status: String,
    termination: String,
    solution: Vec<f64>,
    error: String,
    #[serde(default)]
    violation_max: Option<f64>,
    #[serde(default)]
    violation_min: Option<f64>,
}

#[derive(Deserialize)]
struct ConstrainedTolerance {
    solution_abs: f64,
    solution_rel: f64,
}

/// Mirrors `xtask`'s `ConstrainedFixture::objective_matrices` (RFC 058 S1).
fn objective_matrices(n: usize, problem: &ConstrainedProblem) -> (Vec<f64>, Vec<f64>) {
    if let (Some(diag), Some(center)) = (&problem.quadratic_diag, &problem.center) {
        let mut q = vec![0.0; n * n];
        for (i, d) in diag.iter().enumerate() {
            q[i * n + i] = *d;
        }
        let c: Vec<f64> = diag.iter().zip(center).map(|(q, t)| -(q * t)).collect();
        (q, c)
    } else {
        (
            problem.quadratic.clone().unwrap_or_default(),
            problem.linear.clone().unwrap_or_default(),
        )
    }
}

struct ClusterQp {
    q: DenseMatrix<f64>,
    c: DenseVector<f64>,
    lo: DenseVector<f64>,
    hi: DenseVector<f64>,
    a: DenseMatrix<f64>,
    b: DenseVector<f64>,
}

impl QuadraticObjective<f64> for ClusterQp {
    type Hessian = DenseMatrix<f64>;
    type Linear = DenseVector<f64>;
    fn hessian(&self) -> &Self::Hessian {
        &self.q
    }
    fn linear_term(&self) -> &Self::Linear {
        &self.c
    }
}

impl BoxBounds<f64> for ClusterQp {
    type Bound = DenseVector<f64>;
    fn lower_bounds(&self) -> &Self::Bound {
        &self.lo
    }
    fn upper_bounds(&self) -> &Self::Bound {
        &self.hi
    }
}

impl LinearInequalities<f64> for ClusterQp {
    type Constraints = DenseMatrix<f64>;
    type Rhs = DenseVector<f64>;
    fn constraint_matrix(&self) -> &Self::Constraints {
        &self.a
    }
    fn constraint_rhs(&self) -> &Self::Rhs {
        &self.b
    }
}

struct Solved {
    status: SolveStatus,
    termination: loeres::TerminationReason,
    x: Vec<f64>,
    projection_cap_hits: u32,
    max_constraint_violation: f64,
    finite_trusted: bool,
}

fn policy_for(validation_state: &str) -> ClusterValidationPolicy {
    if validation_state == "trusted-by-caller" {
        ClusterValidationPolicy::TrustedByCaller(TrustedByCaller::caller_assertion(
            ValidationScope::FINITE,
            TrustToken::new(28),
            Some("rfc027-s4-fixture"),
        ))
    } else {
        ClusterValidationPolicy::ValidateAllInputs
    }
}

fn run_cluster(f: &ConstrainedFixture, sweeps: u32) -> Result<Solved, SolverError> {
    let (n, m) = (f.dimension, f.constraints);
    let (q, c) = objective_matrices(n, &f.problem);
    let dm = |rows: usize, cols: usize, data: Vec<f64>| {
        DenseMatrix::from_row_major_vec(rows, cols, data)
            .unwrap_or_else(|e| panic!("{}: {e:?}", f.fixture_id))
    };
    let problem = ClusterQp {
        q: dm(n, n, q),
        c: dense(&c),
        lo: dense(&f.problem.lower),
        hi: dense(&f.problem.upper),
        a: dm(m, n, f.problem.constraint_matrix.clone()),
        b: dense(&f.problem.constraint_rhs),
    };
    let mut x = dense(&f.problem.initial);
    let mut workspace = ClusterConstrainedWorkspace::new(n, m)
        .unwrap_or_else(|e| panic!("{}: constrained workspace init failed: {e:?}", f.fixture_id));
    let config = ConstrainedProjectedConfig {
        max_iterations: f.config.max_iterations,
        tolerance: f.config.tolerance,
        projection_max_sweeps: sweeps,
        projection_tolerance: f.config.projection_tolerance,
    };
    let ctx = ClusterExecutionContext::new(
        ClusterCancellationToken::new(),
        0,
        policy_for(&f.validation_state),
    );
    solve_constrained_projected_first_order_dyn(
        &problem,
        f.config.step_scale,
        &mut x,
        &mut workspace,
        &config,
        &ctx,
    )
    .map(|record| Solved {
        status: record.report.status(),
        termination: record.report.termination(),
        x: x.as_contiguous()
            .expect("dense vector is contiguous")
            .to_vec(),
        projection_cap_hits: record.projection_cap_hits,
        max_constraint_violation: record.max_constraint_violation,
        finite_trusted: matches!(record.finite, ProjectedFirstOrderFiniteEvidence::Trusted(_)),
    })
}

#[test]
fn constrained_fixtures_match_their_expectations() {
    let mut failures = Vec::new();
    for name in CONSTRAINED_FIXTURES {
        let fixture: ConstrainedFixture = read_fixture(name);
        let sweeps = fixture.config.projection_max_sweeps;
        let result = run_cluster(&fixture, sweeps);

        if fixture.expected.error != "none" {
            let expected_error = match fixture.expected.error.as_str() {
                "numerical-domain" => "numerical_domain",
                "invalid-input" => "invalid_input",
                "non-finite-input" => "non_finite_input",
                other => panic!("{}: unknown expected error `{other}`", fixture.fixture_id),
            };
            match result {
                Err(error) if error_code_to_str(error) == expected_error => {}
                Ok(_) => failures.push(format!(
                    "{}: expected error {expected_error:?}, solve succeeded",
                    fixture.fixture_id
                )),
                Err(error) => failures.push(format!(
                    "{}: expected error {expected_error:?}, got {error:?}",
                    fixture.fixture_id
                )),
            }
            continue;
        }

        let solved = match result {
            Ok(solved) => solved,
            Err(error) => {
                failures.push(format!(
                    "{}: solve failed with {error:?}",
                    fixture.fixture_id
                ));
                continue;
            }
        };

        let expected_status = match fixture.expected.status.as_str() {
            "converged" => SolveStatus::Converged,
            "not-converged" => SolveStatus::NotConverged,
            other => panic!("{}: unknown expected status `{other}`", fixture.fixture_id),
        };
        let expected_termination = match fixture.expected.termination.as_str() {
            "convergence-criterion" => loeres::TerminationReason::ConvergenceCriterion,
            "iteration-cap" => loeres::TerminationReason::IterationCap,
            "no-progress" => loeres::TerminationReason::NoProgress,
            other => panic!(
                "{}: unknown expected termination `{other}`",
                fixture.fixture_id
            ),
        };
        if solved.status != expected_status || solved.termination != expected_termination {
            failures.push(format!(
                "{}: ({:?}, {:?}), expected ({expected_status:?}, {expected_termination:?})",
                fixture.fixture_id, solved.status, solved.termination
            ));
            continue;
        }

        if !fixture.expected.solution.is_empty() {
            let abs = fixture.tolerance.solution_abs;
            let rel = fixture.tolerance.solution_rel;
            for (i, (&got, &want)) in solved.x.iter().zip(&fixture.expected.solution).enumerate() {
                if !within_tolerance(got, want, abs, rel) {
                    failures.push(format!(
                        "{}: solution[{i}]={got} expected={want} abs={abs} rel={rel}",
                        fixture.fixture_id
                    ));
                }
            }
        }

        if let Some(max) = fixture.expected.violation_max {
            if solved.max_constraint_violation > max {
                failures.push(format!(
                    "{}: violation {} exceeds {max}",
                    fixture.fixture_id, solved.max_constraint_violation
                ));
            }
            if solved.projection_cap_hits != 0 {
                failures.push(format!(
                    "{}: hit the projection cap {} time(s) on a feasible fixture",
                    fixture.fixture_id, solved.projection_cap_hits
                ));
            }
            if fixture.validation_state == "trusted-by-caller" && !solved.finite_trusted {
                failures.push(format!(
                    "{}: record does not say finiteness was trusted",
                    fixture.fixture_id
                ));
            }
        }
        if let Some(min) = fixture.expected.violation_min {
            let longer = sweeps.saturating_mul(10);
            match run_cluster(&fixture, longer) {
                Ok(long) => {
                    if solved.projection_cap_hits == 0 || long.projection_cap_hits == 0 {
                        failures.push(format!(
                            "{}: an infeasible polyhedron must hit the projection cap (short {}, long {})",
                            fixture.fixture_id, solved.projection_cap_hits, long.projection_cap_hits
                        ));
                    }
                    if solved.max_constraint_violation < min || long.max_constraint_violation < min
                    {
                        failures.push(format!(
                            "{}: violation {} / {} is below the required {min}",
                            fixture.fixture_id,
                            solved.max_constraint_violation,
                            long.max_constraint_violation
                        ));
                    }
                    if long.max_constraint_violation < solved.max_constraint_violation - 1e-9 {
                        failures.push(format!(
                            "{}: violation shrank from {} to {} with ten times the sweeps",
                            fixture.fixture_id,
                            solved.max_constraint_violation,
                            long.max_constraint_violation
                        ));
                    }
                }
                Err(error) => failures.push(format!(
                    "{}: the ten-times-sweeps rerun failed with {error:?}",
                    fixture.fixture_id
                )),
            }
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn the_packaged_fixture_set_is_exactly_conformance_smoke() {
    let mut names: Vec<_> = fs::read_dir(fixtures_dir())
        .expect("tests/conformance/smoke must exist")
        .map(|entry| entry.expect("readable directory entry").file_name())
        .map(|name| name.to_string_lossy().into_owned())
        .collect();
    names.sort();
    let mut expected: Vec<String> = BASELINE_FIXTURES
        .iter()
        .chain(CACHE_SOLVE_FIXTURES)
        .chain(CACHE_INSERT_FIXTURES)
        .chain(CONSTRAINED_FIXTURES)
        .map(|s| s.to_string())
        .collect();
    expected.sort();
    assert_eq!(
        names, expected,
        "tests/conformance/smoke must hold exactly the 28 fixtures this test exercises, no more and no fewer"
    );
}
