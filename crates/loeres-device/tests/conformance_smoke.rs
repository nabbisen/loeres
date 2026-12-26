//! RFC 067 S4: this crate's own copy of `conformance/smoke`'s
//! `device-reference-smoke` fixtures, run against this crate's own public
//! API. `xtask`'s `conformance` gate asserts the packaged copy under
//! `tests/conformance/smoke` is byte-identical to the tracked source; this
//! test asserts the copy actually solves. No cross-backend comparison,
//! difficulty scoring, or RFC-016 identity check -- RFC 067 §5 asks each
//! carrying crate to assert the groups *it* can, not reproduce the full
//! `xtask` corpus runner's fidelity.
//!
//! The solving tests need `owned-arrays`: both kernels under test
//! (`solve_projected_first_order`, `solve_constrained_projected_first_order`)
//! are gated behind it in `src/solve.rs`. Architect review 165 N1: this file
//! must still compile, and still run *something*, without that feature --
//! `cargo test -p loeres-device --test conformance_smoke` with no feature
//! flag must not report `0 passed` at exit `0`, since that is
//! indistinguishable from the corpus never running at all. See
//! `conformance_smoke_requires_owned_arrays` below.
//!
//! Architect review 165 N2: this crate is an `EDGE_CRATES` member, so its
//! fixture reader is hand-rolled rather than carrying `toml`/`serde` as
//! dev-dependencies -- the same choice RFC 030 §4.2/§5 made for differential
//! testing. The reader fails closed: an unrecognized key, a missing required
//! key, or a value that will not parse as the type that key names is a hard
//! error, never a silent skip. `Fields::finish` is where "unrecognized key"
//! is caught -- every `require`/`optional` call removes that key, so
//! whatever is left when a fixture's own fields are exhausted is unknown.

use std::collections::BTreeMap;
use std::fs;
use std::path::PathBuf;

fn fixtures_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/conformance/smoke")
}

// ---------------------------------------------------------------------------
// The fixture sets this crate carries (measured: RFC 067 Amendment 1 A1.2).
// No feature dependency -- both the solving tests below and the always-on
// directory-listing test use these.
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

/// Architect review 165 N1: a stranger who runs this crate's tests without
/// `owned-arrays` must see a loud failure naming the command, never a quiet
/// `0 passed`. This is the one test in the file that does not need the
/// feature, so it is the one that reports when the rest did not run.
#[test]
#[cfg(not(feature = "owned-arrays"))]
fn conformance_smoke_requires_owned_arrays() {
    panic!(
        "the device conformance corpus needs the `owned-arrays` feature: run \
         `cargo test -p loeres-device --features owned-arrays --test conformance_smoke`"
    );
}

// ---------------------------------------------------------------------------
// A hand-rolled, fail-closed reader for this fixture shape (review 165 N2).
//
// A fixture is a sequence of `key = value` lines, optionally grouped under
// `[section]` headers, with blank lines and whole-line `#` comments ignored
// (confirmed by reading all 20 of this crate's own fixtures: no trailing
// same-line comment, no multi-line array, no escape sequence). `Fields`
// holds one section's (or the top level's) keys as raw, unparsed text;
// `require`/`optional` each remove the key they read, and `finish` demands
// the map be empty afterward -- so a key this reader never asked for is
// exactly a key that fails the gate, rather than one silently ignored.
// ---------------------------------------------------------------------------

struct Fields {
    path: String,
    section: String,
    raw: BTreeMap<String, String>,
}

impl Fields {
    fn require(&mut self, key: &str) -> String {
        self.raw.remove(key).unwrap_or_else(|| {
            panic!(
                "{}: [{}] is missing required key `{key}`",
                self.path, self.section
            )
        })
    }

    fn optional(&mut self, key: &str) -> Option<String> {
        self.raw.remove(key)
    }

    fn finish(self) {
        if !self.raw.is_empty() {
            let keys: Vec<&String> = self.raw.keys().collect();
            panic!(
                "{}: [{}] carries unrecognized key(s) {keys:?}; the reader must fail closed \
                 rather than skip an unknown field",
                self.path, self.section
            );
        }
    }

    fn as_f64(&self, key: &str, raw: &str) -> f64 {
        raw.trim().parse().unwrap_or_else(|error| {
            panic!(
                "{}: [{}] key `{key}` = `{raw}` is not a valid number: {error}",
                self.path, self.section
            )
        })
    }

    fn as_u32(&self, key: &str, raw: &str) -> u32 {
        raw.trim().parse().unwrap_or_else(|error| {
            panic!(
                "{}: [{}] key `{key}` = `{raw}` is not a valid u32: {error}",
                self.path, self.section
            )
        })
    }

    fn as_usize(&self, key: &str, raw: &str) -> usize {
        raw.trim().parse().unwrap_or_else(|error| {
            panic!(
                "{}: [{}] key `{key}` = `{raw}` is not a valid usize: {error}",
                self.path, self.section
            )
        })
    }

    fn as_bool(&self, key: &str, raw: &str) -> bool {
        match raw.trim() {
            "true" => true,
            "false" => false,
            other => panic!(
                "{}: [{}] key `{key}` = `{other}` is not `true` or `false`",
                self.path, self.section
            ),
        }
    }

    fn as_string(&self, key: &str, raw: &str) -> String {
        let text = raw.trim();
        if text.len() >= 2 && text.starts_with('"') && text.ends_with('"') {
            text[1..text.len() - 1].to_owned()
        } else {
            panic!(
                "{}: [{}] key `{key}` = `{raw}` is not a quoted string",
                self.path, self.section
            )
        }
    }

    fn as_vec_f64(&self, key: &str, raw: &str) -> Vec<f64> {
        let text = raw.trim();
        let inner = text
            .strip_prefix('[')
            .and_then(|s| s.strip_suffix(']'))
            .unwrap_or_else(|| {
                panic!(
                    "{}: [{}] key `{key}` = `{raw}` is not a bracketed array",
                    self.path, self.section
                )
            })
            .trim();
        if inner.is_empty() {
            return Vec::new();
        }
        inner
            .split(',')
            .map(|part| self.as_f64(key, part))
            .collect()
    }

    fn as_vec_string(&self, key: &str, raw: &str) -> Vec<String> {
        let text = raw.trim();
        let inner = text
            .strip_prefix('[')
            .and_then(|s| s.strip_suffix(']'))
            .unwrap_or_else(|| {
                panic!(
                    "{}: [{}] key `{key}` = `{raw}` is not a bracketed array",
                    self.path, self.section
                )
            })
            .trim();
        if inner.is_empty() {
            return Vec::new();
        }
        inner
            .split(',')
            .map(|part| self.as_string(key, part))
            .collect()
    }

    // Combined require-and-parse / optional-and-parse helpers. `require`
    // takes `&mut self` (it removes the key) and the `as_*` conversions take
    // `&self`; keeping each pair in its own method avoids ever holding both
    // borrows in one expression at a call site.

    fn require_f64(&mut self, key: &str) -> f64 {
        let raw = self.require(key);
        self.as_f64(key, &raw)
    }

    fn require_u32(&mut self, key: &str) -> u32 {
        let raw = self.require(key);
        self.as_u32(key, &raw)
    }

    fn require_usize(&mut self, key: &str) -> usize {
        let raw = self.require(key);
        self.as_usize(key, &raw)
    }

    fn require_string(&mut self, key: &str) -> String {
        let raw = self.require(key);
        self.as_string(key, &raw)
    }

    fn require_vec_f64(&mut self, key: &str) -> Vec<f64> {
        let raw = self.require(key);
        self.as_vec_f64(key, &raw)
    }

    fn require_vec_string(&mut self, key: &str) -> Vec<String> {
        let raw = self.require(key);
        self.as_vec_string(key, &raw)
    }

    fn optional_f64(&mut self, key: &str) -> Option<f64> {
        let raw = self.optional(key)?;
        Some(self.as_f64(key, &raw))
    }

    fn optional_bool(&mut self, key: &str) -> Option<bool> {
        let raw = self.optional(key)?;
        Some(self.as_bool(key, &raw))
    }

    fn optional_vec_f64(&mut self, key: &str) -> Option<Vec<f64>> {
        let raw = self.optional(key)?;
        Some(self.as_vec_f64(key, &raw))
    }
}

/// Splits one fixture's text into its top-level fields and each
/// `[section]`'s fields, as raw strings -- parsing into typed values is
/// `Fields`'s job, not this one's.
fn parse_raw(path: &str, source: &str) -> (Fields, BTreeMap<String, Fields>) {
    let mut top = BTreeMap::new();
    let mut sections: BTreeMap<String, BTreeMap<String, String>> = BTreeMap::new();
    let mut current: Option<String> = None;
    for line in source.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        if line.starts_with('[') && line.ends_with(']') {
            let name = line[1..line.len() - 1].to_owned();
            sections.entry(name.clone()).or_default();
            current = Some(name);
            continue;
        }
        let (key, value) = line
            .split_once('=')
            .unwrap_or_else(|| panic!("{path}: cannot parse line `{line}`: no `=`"));
        let key = key.trim().to_owned();
        let value = value.trim().to_owned();
        match &current {
            Some(section) => {
                sections.get_mut(section).unwrap().insert(key, value);
            }
            None => {
                top.insert(key, value);
            }
        }
    }
    let sections = sections
        .into_iter()
        .map(|(name, raw)| {
            (
                name.clone(),
                Fields {
                    path: path.to_owned(),
                    section: name,
                    raw,
                },
            )
        })
        .collect();
    (
        Fields {
            path: path.to_owned(),
            section: "top".to_owned(),
            raw: top,
        },
        sections,
    )
}

fn take_section(path: &str, sections: &mut BTreeMap<String, Fields>, name: &str) -> Fields {
    sections
        .remove(name)
        .unwrap_or_else(|| panic!("{path}: missing `[{name}]`"))
}

fn within_tolerance(actual: f64, expected: f64, abs: f64, rel: f64) -> bool {
    (actual - expected).abs() <= abs.max(rel * expected.abs())
}

#[cfg(feature = "owned-arrays")]
mod owned_arrays {
    use super::{
        CONSTRAINED_FIXTURES, DIAGONAL_FIXTURES, fixtures_dir, parse_raw, take_section,
        within_tolerance,
    };
    use std::fs;

    use loeres::{
        BoxBounds, Fault, Input, InputFault, LinearInequalities, QuadraticObjective, SolveStatus,
        SolverError, error_code_to_str,
    };
    use loeres_backend_static::array::{FixedMatrix, FixedVector};
    use loeres_device::config::{DeviceSolveConfig, TimingMode};
    use loeres_device::problem::ProjectedFirstOrderProblem;
    use loeres_device::solve::{
        ConstrainedProjectedWorkspace, ConstrainedSolveConfig, ProjectedFirstOrderWorkspace,
        solve_constrained_projected_first_order, solve_projected_first_order,
    };

    // -----------------------------------------------------------------------
    // 1. Diagonal box QP: the "baseline" and "cache" contracts.
    //
    // Device has no cache concept at all: the three cache fixtures this crate
    // carries are the ones whose outcome does not depend on cache behaviour
    // (`error == "none"`, confirmed when this file was written), so they
    // solve through the exact same plain kernel as the four baseline
    // fixtures.
    // -----------------------------------------------------------------------

    struct DiagonalFixture {
        fixture_id: String,
        max_iterations: u32,
        tolerance: f64,
        step_scale: f64,
        lower: Vec<f64>,
        upper: Vec<f64>,
        initial: Vec<f64>,
        quadratic_diag: Vec<f64>,
        center: Vec<f64>,
        status: String,
        termination: String,
        solution: Vec<f64>,
        error: String,
        solution_abs: f64,
        solution_rel: f64,
    }

    /// The "cache" contract additionally carries `execution_mode` and
    /// `evidence_state` at the top level, and the "baseline" contract does
    /// not -- both are recognized but unused here, since this crate has no
    /// cache concept to assert against (RFC 067 §5: a carrying crate asserts
    /// the groups *it* can).
    fn read_diagonal(name: &str) -> DiagonalFixture {
        let path = fixtures_dir().join(name);
        let path_display = path.display().to_string();
        let source = fs::read_to_string(&path)
            .unwrap_or_else(|error| panic!("cannot read {path_display}: {error}"));
        let (mut top, mut sections) = parse_raw(&path_display, &source);

        let contract = top.require_string("fixture_contract");
        let fixture_id = top.require_string("fixture_id");
        top.require_string("suite");
        top.require_string("problem_class");
        top.require_string("solver_family");
        top.require_usize("dimension");
        top.require_string("scalar_family");
        top.require_string("validation_state");
        top.require_vec_string("conformance_groups");
        if contract == "cache" {
            top.require_string("execution_mode");
            top.require_string("evidence_state");
        }
        top.finish();

        let mut config = take_section(&path_display, &mut sections, "config");
        let max_iterations = config.require_u32("max_iterations");
        let tolerance = config.require_f64("tolerance");
        let step_scale = config.require_f64("step_scale");
        config.finish();

        let mut problem = take_section(&path_display, &mut sections, "problem");
        let lower = problem.require_vec_f64("lower");
        let upper = problem.require_vec_f64("upper");
        let initial = problem.require_vec_f64("initial");
        let quadratic_diag = problem.require_vec_f64("quadratic_diag");
        let center = problem.require_vec_f64("center");
        problem.finish();

        let mut expected = take_section(&path_display, &mut sections, "expected");
        let status = expected.require_string("status");
        let termination = expected.require_string("termination");
        let solution = expected.require_vec_f64("solution");
        let error = expected.require_string("error");
        expected.finish();

        let mut tolerance_section = take_section(&path_display, &mut sections, "tolerance");
        let solution_abs = tolerance_section.require_f64("solution_abs");
        let solution_rel = tolerance_section.require_f64("solution_rel");
        // Recognized but not of interest to this test: both are the string
        // "not-applicable" for every diagonal fixture in this crate's copy.
        tolerance_section.require_string("objective_abs");
        tolerance_section.require_string("residual_abs");
        tolerance_section.finish();

        if !sections.is_empty() {
            let names: Vec<&String> = sections.keys().collect();
            panic!("{path_display}: unrecognized section(s) {names:?}");
        }

        DiagonalFixture {
            fixture_id,
            max_iterations,
            tolerance,
            step_scale,
            lower,
            upper,
            initial,
            quadratic_diag,
            center,
            status,
            termination,
            solution,
            error,
            solution_abs,
            solution_rel,
        }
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
                    let fault = InputFault::new(Input::LowerBound, Fault::NotFinite);
                    return Err(SolverError::NonFiniteInput(fault));
                }
                if lo > hi {
                    let fault = InputFault::new(Input::LowerBound, Fault::LowerAboveUpper);
                    return Err(SolverError::InvalidInput(fault));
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
        <[f64; 2]>::try_from(values)
            .unwrap_or_else(|_| panic!("expected 2 values, found {values:?}"))
    }

    #[test]
    fn diagonal_fixtures_match_their_expectations() {
        let mut failures = Vec::new();
        for name in DIAGONAL_FIXTURES {
            let fixture = read_diagonal(name);
            let problem = DiagonalProblemAdapter {
                lower: FixedVector::from_array(array2(&fixture.lower)),
                upper: FixedVector::from_array(array2(&fixture.upper)),
                q: array2(&fixture.quadratic_diag),
                center: array2(&fixture.center),
                step_scale: fixture.step_scale,
            };
            let mut x = FixedVector::from_array(array2(&fixture.initial));
            let mut workspace =
                ProjectedFirstOrderWorkspace::new(FixedVector::from_array([0.0, 0.0]));
            let config = DeviceSolveConfig {
                max_iterations: fixture.max_iterations,
                tolerance: fixture.tolerance,
                timing_mode: TimingMode::EarlyExitAllowed,
            };
            let result = solve_projected_first_order(&problem, &mut x, &mut workspace, &config);

            if fixture.error != "none" {
                let expected_error = match fixture.error.as_str() {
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
            let expected_status = match fixture.status.as_str() {
                "converged" => SolveStatus::Converged,
                "not-converged" => SolveStatus::NotConverged,
                other => panic!("{}: unknown expected status `{other}`", fixture.fixture_id),
            };
            let expected_termination = match fixture.termination.as_str() {
                "convergence-criterion" => loeres::TerminationReason::ConvergenceCriterion,
                "iteration-cap" => loeres::TerminationReason::IterationCap,
                "no-progress" => loeres::TerminationReason::NoProgress,
                other => panic!(
                    "{}: unknown expected termination `{other}`",
                    fixture.fixture_id
                ),
            };
            if report.status() != expected_status
                || report.core().termination() != expected_termination
            {
                failures.push(format!(
                    "{}: ({:?}, {:?}), expected ({expected_status:?}, {expected_termination:?})",
                    fixture.fixture_id,
                    report.status(),
                    report.core().termination()
                ));
                continue;
            }
            let abs = fixture.solution_abs;
            let rel = fixture.solution_rel;
            for (i, (&got, &want)) in x.as_slice().iter().zip(&fixture.solution).enumerate() {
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

    // -----------------------------------------------------------------------
    // 2. The "constrained" contract: box + linear inequalities.
    // -----------------------------------------------------------------------

    struct ConstrainedFixture {
        fixture_id: String,
        dimension: usize,
        constraints: usize,
        max_iterations: u32,
        tolerance: f64,
        step_scale: f64,
        projection_max_sweeps: u32,
        projection_tolerance: f64,
        lower: Vec<f64>,
        upper: Vec<f64>,
        initial: Vec<f64>,
        quadratic_diag: Option<Vec<f64>>,
        center: Option<Vec<f64>>,
        quadratic: Option<Vec<f64>>,
        linear: Option<Vec<f64>>,
        constraint_matrix: Vec<f64>,
        constraint_rhs: Vec<f64>,
        status: String,
        termination: String,
        solution: Vec<f64>,
        error: String,
        violation_max: Option<f64>,
        violation_min: Option<f64>,
        infeasibility_evidence: Option<bool>,
        solution_abs: f64,
        solution_rel: f64,
    }

    fn read_constrained(name: &str) -> ConstrainedFixture {
        let path = fixtures_dir().join(name);
        let path_display = path.display().to_string();
        let source = fs::read_to_string(&path)
            .unwrap_or_else(|error| panic!("cannot read {path_display}: {error}"));
        let (mut top, mut sections) = parse_raw(&path_display, &source);

        top.require_string("fixture_contract");
        let fixture_id = top.require_string("fixture_id");
        top.require_string("suite");
        top.require_string("problem_class");
        top.require_string("solver_family");
        let dimension = top.require_usize("dimension");
        let constraints = top.require_usize("constraints");
        top.require_string("scalar_family");
        top.require_string("validation_state");
        top.require_vec_string("conformance_groups");
        top.require_string("variant");
        top.finish();

        let mut config = take_section(&path_display, &mut sections, "config");
        let max_iterations = config.require_u32("max_iterations");
        let tolerance = config.require_f64("tolerance");
        let step_scale = config.require_f64("step_scale");
        let projection_max_sweeps = config.require_u32("projection_max_sweeps");
        let projection_tolerance = config.require_f64("projection_tolerance");
        config.finish();

        let mut problem = take_section(&path_display, &mut sections, "problem");
        let lower = problem.require_vec_f64("lower");
        let upper = problem.require_vec_f64("upper");
        let initial = problem.require_vec_f64("initial");
        let quadratic_diag = problem.optional_vec_f64("quadratic_diag");
        let center = problem.optional_vec_f64("center");
        let quadratic = problem.optional_vec_f64("quadratic");
        let linear = problem.optional_vec_f64("linear");
        let constraint_matrix = problem.require_vec_f64("constraint_matrix");
        let constraint_rhs = problem.require_vec_f64("constraint_rhs");
        problem.finish();
        if quadratic_diag.is_some() != center.is_some() {
            panic!("{path_display}: quadratic_diag and center must both be present or both absent");
        }
        if quadratic.is_some() != linear.is_some() {
            panic!("{path_display}: quadratic and linear must both be present or both absent");
        }
        if quadratic_diag.is_some() == quadratic.is_some() {
            panic!(
                "{path_display}: [problem] must carry exactly one of quadratic_diag/center or \
                 quadratic/linear"
            );
        }

        let mut expected = take_section(&path_display, &mut sections, "expected");
        let status = expected.require_string("status");
        let termination = expected.require_string("termination");
        let solution = expected.require_vec_f64("solution");
        let error = expected.require_string("error");
        let violation_max = expected.optional_f64("violation_max");
        let violation_min = expected.optional_f64("violation_min");
        let infeasibility_evidence = expected.optional_bool("infeasibility_evidence");
        expected.finish();

        let mut tolerance_section = take_section(&path_display, &mut sections, "tolerance");
        let solution_abs = tolerance_section.require_f64("solution_abs");
        let solution_rel = tolerance_section.require_f64("solution_rel");
        tolerance_section.finish();

        if !sections.is_empty() {
            let names: Vec<&String> = sections.keys().collect();
            panic!("{path_display}: unrecognized section(s) {names:?}");
        }

        ConstrainedFixture {
            fixture_id,
            dimension,
            constraints,
            max_iterations,
            tolerance,
            step_scale,
            projection_max_sweeps,
            projection_tolerance,
            lower,
            upper,
            initial,
            quadratic_diag,
            center,
            quadratic,
            linear,
            constraint_matrix,
            constraint_rhs,
            status,
            termination,
            solution,
            error,
            violation_max,
            violation_min,
            infeasibility_evidence,
            solution_abs,
            solution_rel,
        }
    }

    /// The effective `(Q, c)` in flat row-major form, regardless of which
    /// objective form the fixture used (RFC 058 S1) -- mirrors `xtask`'s
    /// `ConstrainedFixture::objective_matrices`.
    fn objective_matrices(n: usize, f: &ConstrainedFixture) -> (Vec<f64>, Vec<f64>) {
        if let (Some(diag), Some(center)) = (&f.quadratic_diag, &f.center) {
            let mut q = vec![0.0; n * n];
            for (i, d) in diag.iter().enumerate() {
                q[i * n + i] = *d;
            }
            let c: Vec<f64> = diag.iter().zip(center).map(|(q, t)| -(q * t)).collect();
            (q, c)
        } else {
            (
                f.quadratic.clone().unwrap_or_default(),
                f.linear.clone().unwrap_or_default(),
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
        infeasibility_evidence: bool,
    }

    fn run_shape<const N: usize, const M: usize, const NN: usize, const MN: usize>(
        f: &ConstrainedFixture,
        sweeps: u32,
    ) -> Result<Solved, SolverError> {
        let (q_flat, c_flat) = objective_matrices(f.dimension, f);
        let problem = DeviceQp::<N, M, NN, MN> {
            q: FixedMatrix::from_row_major_array(to_array::<NN>(&q_flat)),
            c: FixedVector::from_array(to_array::<N>(&c_flat)),
            lo: FixedVector::from_array(to_array::<N>(&f.lower)),
            hi: FixedVector::from_array(to_array::<N>(&f.upper)),
            a: FixedMatrix::from_row_major_array(to_array::<MN>(&f.constraint_matrix)),
            b: FixedVector::from_array(to_array::<M>(&f.constraint_rhs)),
        };
        let mut x = FixedVector::from_array(to_array::<N>(&f.initial));
        let mut workspace = ConstrainedProjectedWorkspace::<f64, N, M>::new(
            FixedVector::from_array([0.0; N]),
            FixedVector::from_array([0.0; N]),
            FixedVector::from_array([0.0; N]),
            FixedVector::from_array([0.0; M]),
            FixedVector::from_array([0.0; M]),
        );
        let config = ConstrainedSolveConfig {
            max_iterations: f.max_iterations,
            tolerance: f.tolerance,
            timing_mode: TimingMode::EarlyExitAllowed,
            projection_max_sweeps: sweeps,
            projection_tolerance: f.projection_tolerance,
        };
        let report = solve_constrained_projected_first_order(
            &problem,
            f.step_scale,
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
            infeasibility_evidence: report.infeasibility_evidence(),
        })
    }

    /// The `(dimension, constraints)` shapes this crate's `device-reference-smoke`
    /// fixtures actually need (measured when this file was written):
    /// `device_shape_supported`'s own, wider list (also `(4, 4)` and `(5, 5)`)
    /// is `xtask`'s to carry, not this package's -- those shapes have no
    /// fixture in this crate's own copy.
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
            let fixture = read_constrained(name);
            let sweeps = fixture.projection_max_sweeps;
            let result = run_device(&fixture, sweeps);

            if fixture.error != "none" {
                let expected_error = match fixture.error.as_str() {
                    "numerical-domain" => "numerical_domain",
                    "invalid-input" => "invalid_input",
                    "non-finite-input" => "non_finite_input",
                    other => panic!("{}: unknown expected error `{other}`", fixture.fixture_id),
                };
                match result {
                    Err(error) if error_code_to_str(error) == expected_error => {}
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

            let expected_status = match fixture.status.as_str() {
                "converged" => SolveStatus::Converged,
                "not-converged" => SolveStatus::NotConverged,
                other => panic!("{}: unknown expected status `{other}`", fixture.fixture_id),
            };
            let expected_termination = match fixture.termination.as_str() {
                "convergence-criterion" => loeres::TerminationReason::ConvergenceCriterion,
                "iteration-cap" => loeres::TerminationReason::IterationCap,
                "no-progress" => loeres::TerminationReason::NoProgress,
                other => panic!(
                    "{}: unknown expected termination `{other}`",
                    fixture.fixture_id
                ),
            };
            if solved.status != expected_status
                || solved.termination != expected_termination
                || fixture
                    .infeasibility_evidence
                    .is_some_and(|expected| expected != solved.infeasibility_evidence)
            {
                failures.push(format!(
                    "{}: ({:?}, {:?}, infeasibility_evidence {}), expected ({expected_status:?}, {expected_termination:?}, infeasibility_evidence {:?})",
                    fixture.fixture_id,
                    solved.status,
                    solved.termination,
                    solved.infeasibility_evidence,
                    fixture.infeasibility_evidence
                ));
                continue;
            }

            if !fixture.solution.is_empty() {
                let (abs, rel) = (fixture.solution_abs, fixture.solution_rel);
                for (i, (&got, &want)) in solved.x[..solved.n]
                    .iter()
                    .zip(&fixture.solution)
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

            if let Some(max) = fixture.violation_max {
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
            if let Some(min) = fixture.violation_min {
                let longer = sweeps.saturating_mul(10);
                match run_device(&fixture, longer) {
                    Ok(long) => {
                        if solved.projection_cap_hits == 0 || long.projection_cap_hits == 0 {
                            failures.push(format!(
                                "{}: an infeasible polyhedron must hit the projection cap (short {}, long {})",
                                fixture.fixture_id, solved.projection_cap_hits, long.projection_cap_hits
                            ));
                        }
                        if solved.max_constraint_violation < min
                            || long.max_constraint_violation < min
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
}
