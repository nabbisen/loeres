//! RFC 067 S4: this crate's own copy of `conformance/smoke`'s
//! `device-reference-smoke` fixtures, run against this crate's own public
//! API. `xtask`'s `conformance` gate asserts the packaged copy under
//! `tests/conformance/smoke` is byte-identical to the tracked source; this
//! test asserts the copy actually solves. No cross-backend comparison,
//! difficulty scoring, or RFC-016 identity check -- RFC 067 §5 asks each
//! carrying crate to assert the groups *it* can, not reproduce the full
//! `xtask` corpus runner's fidelity.
//!
//! The whole file needs `owned-arrays`: both kernels under test
//! (`solve_projected_first_order`, `solve_constrained_projected_first_order`)
//! are gated behind it in `src/solve.rs`.
#![cfg(feature = "owned-arrays")]

use std::fs;
use std::path::PathBuf;

use loeres::{BoxBounds, LinearInequalities, QuadraticObjective, SolveStatus, SolverError};
use loeres_backend_static::array::{FixedMatrix, FixedVector};
use loeres_device::config::{DeviceSolveConfig, TimingMode};
use loeres_device::problem::ProjectedFirstOrderProblem;
use loeres_device::solve::{
    ConstrainedProjectedWorkspace, ConstrainedSolveConfig, ProjectedFirstOrderWorkspace,
    solve_constrained_projected_first_order, solve_projected_first_order,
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

// ---------------------------------------------------------------------------
// 1. Diagonal box QP: the "baseline" and "cache" contracts.
//
// Device has no cache concept at all: the three cache fixtures this crate
// carries are the ones whose outcome does not depend on cache behaviour
// (`error == "none"`, confirmed when this file was written), so they solve
// through the exact same plain kernel as the four baseline fixtures.
// ---------------------------------------------------------------------------

const DIAGONAL_FIXTURES: &[&str] = &[
    "pfo-box-converged-001.toml",
    "pfo-box-invalid-bound-001.toml",
    "pfo-box-not-converged-001.toml",
    "pfo-box-zero-coordinate-001.toml",
    "pfo-cache-insufficient-scope-valid-001.toml",
    "pfo-cache-match-001.toml",
    "pfo-cache-miss-valid-001.toml",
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

struct DiagonalProblemAdapter {
    lower: FixedVector<f64, 2>,
    upper: FixedVector<f64, 2>,
    q: [f64; 2],
    center: [f64; 2],
    step_scale: f64,
}

impl ProjectedFirstOrderProblem<f64, 2> for DiagonalProblemAdapter {
    type Bounds = FixedVector<f64, 2>;

    fn validate_boundary(&self) -> Result<(), SolverError> {
        for (&lo, &hi) in self.lower.as_slice().iter().zip(self.upper.as_slice()) {
            if !lo.is_finite() || !hi.is_finite() {
                return Err(SolverError::NonFiniteInput);
            }
            if lo > hi {
                return Err(SolverError::InvalidInput);
            }
        }
        Ok(())
    }

    fn lower_bound(&self) -> &Self::Bounds {
        &self.lower
    }

    fn upper_bound(&self) -> &Self::Bounds {
        &self.upper
    }

    fn step_scale(&self) -> f64 {
        self.step_scale
    }

    fn gradient_at(
        &self,
        x: &FixedVector<f64, 2>,
        grad: &mut FixedVector<f64, 2>,
    ) -> Result<(), SolverError> {
        for i in 0..2 {
            grad.as_mut_slice()[i] = self.q[i] * (x.as_slice()[i] - self.center[i]);
        }
        Ok(())
    }

    fn objective_at(&self, x: &FixedVector<f64, 2>) -> Result<f64, SolverError> {
        let mut total = 0.0;
        for i in 0..2 {
            let diff = x.as_slice()[i] - self.center[i];
            total += 0.5 * self.q[i] * diff * diff;
        }
        Ok(total)
    }
}

fn array2(values: &[f64]) -> [f64; 2] {
    <[f64; 2]>::try_from(values).unwrap_or_else(|_| panic!("expected 2 values, found {values:?}"))
}

#[test]
fn diagonal_fixtures_match_their_expectations() {
    let mut failures = Vec::new();
    for name in DIAGONAL_FIXTURES {
        let fixture: DiagonalFixture = read_fixture(name);
        let problem = DiagonalProblemAdapter {
            lower: FixedVector::from_array(array2(&fixture.problem.lower)),
            upper: FixedVector::from_array(array2(&fixture.problem.upper)),
            q: array2(&fixture.problem.quadratic_diag),
            center: array2(&fixture.problem.center),
            step_scale: fixture.config.step_scale,
        };
        let mut x = FixedVector::from_array(array2(&fixture.problem.initial));
        let mut workspace = ProjectedFirstOrderWorkspace::new(FixedVector::from_array([0.0, 0.0]));
        let config = DeviceSolveConfig {
            max_iterations: fixture.config.max_iterations,
            tolerance: fixture.config.tolerance,
            timing_mode: TimingMode::EarlyExitAllowed,
        };
        let result = solve_projected_first_order(&problem, &mut x, &mut workspace, &config);

        if fixture.expected.error != "none" {
            let expected_error = match fixture.expected.error.as_str() {
                "invalid-input" => SolverError::InvalidInput,
                other => panic!("{}: unknown expected error `{other}`", fixture.fixture_id),
            };
            match result {
                Err(error) if error == expected_error => {}
                other => failures.push(format!(
                    "{}: expected error {expected_error:?}, got {other:?}",
                    fixture.fixture_id
                )),
            }
            continue;
        }

        let report = match result {
            Ok(report) => report,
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
        if report.status() != expected_status {
            failures.push(format!(
                "{}: status={:?}, expected={expected_status:?}",
                fixture.fixture_id,
                report.status()
            ));
            continue;
        }
        let abs = fixture.tolerance.solution_abs;
        let rel = fixture.tolerance.solution_rel;
        for (i, (&got, &want)) in x
            .as_slice()
            .iter()
            .zip(&fixture.expected.solution)
            .enumerate()
        {
            if !within_tolerance(got, want, abs, rel) {
                failures.push(format!(
                    "{}: solution[{i}]={got} expected={want} abs={abs} rel={rel}",
                    fixture.fixture_id
                ));
            }
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

// ---------------------------------------------------------------------------
// 2. The "constrained" contract: box + linear inequalities.
// ---------------------------------------------------------------------------

const CONSTRAINED_FIXTURES: &[&str] = &[
    "qp-linear-2d-general-q-001.toml",
    "qp-linear-2d-infeasible-001.toml",
    "qp-linear-2d-psd-singular-discriminator-001.toml",
    "qp-linear-2d-psd-singular-negative-pivot-001.toml",
    "qp-linear-2d-psd-singular-tolerance-001.toml",
    "qp-linear-2d-review-054-001.toml",
    "qp-linear-2d-single-active-001.toml",
    "qp-linear-2d-three-halfspaces-001.toml",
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

/// The effective `(Q, c)` in flat row-major form, regardless of which
/// objective form the fixture used (RFC 058 S1) -- mirrors
/// `xtask`'s `ConstrainedFixture::objective_matrices`.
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

fn to_array<const K: usize>(values: &[f64]) -> [f64; K] {
    <[f64; K]>::try_from(values)
        .unwrap_or_else(|_| panic!("expected {K} values, found {}", values.len()))
}

struct DeviceQp<const N: usize, const M: usize, const NN: usize, const MN: usize> {
    q: FixedMatrix<f64, N, N, NN>,
    c: FixedVector<f64, N>,
    lo: FixedVector<f64, N>,
    hi: FixedVector<f64, N>,
    a: FixedMatrix<f64, M, N, MN>,
    b: FixedVector<f64, M>,
}

impl<const N: usize, const M: usize, const NN: usize, const MN: usize> QuadraticObjective<f64>
    for DeviceQp<N, M, NN, MN>
{
    type Hessian = FixedMatrix<f64, N, N, NN>;
    type Linear = FixedVector<f64, N>;
    fn hessian(&self) -> &Self::Hessian {
        &self.q
    }
    fn linear_term(&self) -> &Self::Linear {
        &self.c
    }
}

impl<const N: usize, const M: usize, const NN: usize, const MN: usize> BoxBounds<f64>
    for DeviceQp<N, M, NN, MN>
{
    type Bound = FixedVector<f64, N>;
    fn lower_bounds(&self) -> &Self::Bound {
        &self.lo
    }
    fn upper_bounds(&self) -> &Self::Bound {
        &self.hi
    }
}

impl<const N: usize, const M: usize, const NN: usize, const MN: usize> LinearInequalities<f64>
    for DeviceQp<N, M, NN, MN>
{
    type Constraints = FixedMatrix<f64, M, N, MN>;
    type Rhs = FixedVector<f64, M>;
    fn constraint_matrix(&self) -> &Self::Constraints {
        &self.a
    }
    fn constraint_rhs(&self) -> &Self::Rhs {
        &self.b
    }
}

#[derive(Debug)]
struct Solved {
    status: SolveStatus,
    termination: loeres::TerminationReason,
    x: [f64; 16],
    n: usize,
    projection_cap_hits: u32,
    max_constraint_violation: f64,
}

fn run_shape<const N: usize, const M: usize, const NN: usize, const MN: usize>(
    f: &ConstrainedFixture,
    sweeps: u32,
) -> Result<Solved, SolverError> {
    let (q_flat, c_flat) = objective_matrices(f.dimension, &f.problem);
    let problem = DeviceQp::<N, M, NN, MN> {
        q: FixedMatrix::from_row_major_array(to_array::<NN>(&q_flat)),
        c: FixedVector::from_array(to_array::<N>(&c_flat)),
        lo: FixedVector::from_array(to_array::<N>(&f.problem.lower)),
        hi: FixedVector::from_array(to_array::<N>(&f.problem.upper)),
        a: FixedMatrix::from_row_major_array(to_array::<MN>(&f.problem.constraint_matrix)),
        b: FixedVector::from_array(to_array::<M>(&f.problem.constraint_rhs)),
    };
    let mut x = FixedVector::from_array(to_array::<N>(&f.problem.initial));
    let mut workspace = ConstrainedProjectedWorkspace::<f64, N, M>::new(
        FixedVector::from_array([0.0; N]),
        FixedVector::from_array([0.0; N]),
        FixedVector::from_array([0.0; N]),
        FixedVector::from_array([0.0; M]),
        FixedVector::from_array([0.0; M]),
    );
    let config = ConstrainedSolveConfig {
        max_iterations: f.config.max_iterations,
        tolerance: f.config.tolerance,
        timing_mode: TimingMode::EarlyExitAllowed,
        projection_max_sweeps: sweeps,
        projection_tolerance: f.config.projection_tolerance,
    };
    let report = solve_constrained_projected_first_order(
        &problem,
        f.config.step_scale,
        &mut x,
        &mut workspace,
        &config,
    )?;
    let mut padded = [0.0; 16];
    padded[..N].copy_from_slice(x.as_slice());
    Ok(Solved {
        status: report.status(),
        termination: report.core().termination(),
        x: padded,
        n: N,
        projection_cap_hits: report.projection_cap_hits(),
        max_constraint_violation: report.max_constraint_violation(),
    })
}

/// The `(dimension, constraints)` shapes this crate's `device-reference-smoke`
/// fixtures actually need (measured when this file was written): `device_shape_supported`'s
/// own, wider list (also `(4, 4)` and `(5, 5)`) is `xtask`'s to carry, not this
/// package's -- those shapes have no fixture in this crate's own copy.
fn run_device(f: &ConstrainedFixture, sweeps: u32) -> Result<Solved, SolverError> {
    match (f.dimension, f.constraints) {
        (2, 1) => run_shape::<2, 1, 4, 2>(f, sweeps),
        (2, 2) => run_shape::<2, 2, 4, 4>(f, sweeps),
        (2, 3) => run_shape::<2, 3, 4, 6>(f, sweeps),
        (3, 1) => run_shape::<3, 1, 9, 3>(f, sweeps),
        (3, 2) => run_shape::<3, 2, 9, 6>(f, sweeps),
        (3, 3) => run_shape::<3, 3, 9, 9>(f, sweeps),
        (n, m) => panic!(
            "{}: no device instantiation in this test for dimension {n}, constraints {m}",
            f.fixture_id
        ),
    }
}

#[test]
fn constrained_fixtures_match_their_expectations() {
    let mut failures = Vec::new();
    for name in CONSTRAINED_FIXTURES {
        let fixture: ConstrainedFixture = read_fixture(name);
        let sweeps = fixture.config.projection_max_sweeps;
        let result = run_device(&fixture, sweeps);

        if fixture.expected.error != "none" {
            let expected_error = match fixture.expected.error.as_str() {
                "numerical-domain" => SolverError::NumericalDomain,
                "invalid-input" => SolverError::InvalidInput,
                "non-finite-input" => SolverError::NonFiniteInput,
                other => panic!("{}: unknown expected error `{other}`", fixture.fixture_id),
            };
            match result {
                Err(error) if error == expected_error => {}
                other => failures.push(format!(
                    "{}: expected error {expected_error:?}, got {other:?}",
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
            for (i, (&got, &want)) in solved.x[..solved.n]
                .iter()
                .zip(&fixture.expected.solution)
                .enumerate()
            {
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
        }
        if let Some(min) = fixture.expected.violation_min {
            let longer = sweeps.saturating_mul(10);
            match run_device(&fixture, longer) {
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
fn the_packaged_fixture_set_is_exactly_the_device_reference_smoke_group() {
    let mut names: Vec<_> = fs::read_dir(fixtures_dir())
        .expect("tests/conformance/smoke must exist")
        .map(|entry| entry.expect("readable directory entry").file_name())
        .map(|name| name.to_string_lossy().into_owned())
        .collect();
    names.sort();
    let mut expected: Vec<String> = DIAGONAL_FIXTURES
        .iter()
        .chain(CONSTRAINED_FIXTURES)
        .map(|s| s.to_string())
        .collect();
    expected.sort();
    assert_eq!(
        names, expected,
        "tests/conformance/smoke must hold exactly the 20 fixtures this test exercises, no more and no fewer"
    );
}
