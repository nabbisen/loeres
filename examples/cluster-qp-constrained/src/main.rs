//! A constrained quadratic program on the server path.
//!
//! What this example demonstrates (RFC 027 Amendment 1):
//!
//! - implementing the `loeres::problem` contract — `QuadraticObjective`,
//!   `BoxBounds` and `LinearInequalities`, which together give a
//!   `QuadraticProgram` — over dynamic dense storage,
//! - solving it through the typed cluster entrypoint and reading the **terminal
//!   constraint violation beside the status**, for a slack and an active
//!   polyhedron, and for an infeasible one the weights that prove it has no
//!   point (RFC 081 §5); its `x` is not a solution, so neither it nor its
//!   violation is printed,
//! - a batch giving that same report (RFC 082): a finished item holds an
//!   `ItemReport`, and for a constrained job it is the `ConstrainedReport` a
//!   direct call returns, cap hits and violation included. The weights of a
//!   proof are in the workspace, so only a direct call gives them.
//!
//! The problem is `minimize ½ xᵀQx + cᵀx` over `0 ≤ x ≤ 10` and `Ax ≤ b`, with
//! `Q = [[2, 0.5], [0.5, 1]]` and `c = (−4, −2)`. `Q` must be symmetric positive
//! semidefinite; a cluster solve checks that before its first step.
//!
//! What this example does **not** show: an LP (`Q = 0`), which this kernel takes
//! without a convergence guarantee (RFC 039) — a different case from the one
//! here, not demonstrated by it; an empty polyhedron too nearly feasible to be
//! proved empty, which reads `not converged`; or any numeric rate claim. See
//! RFC 027 §11.6, RFC 039 and RFC 081 §5.

use loeres::{
    BoxBounds, ConstrainedConfig, HasInequalities, LinearInequalities, QuadraticObjective,
    QuadraticProgram, SolveStatus, Step, TerminationReason, VectorAccess,
};
use loeres_backend_std::{DenseMatrix, DenseVector};
use loeres_cluster::{
    BatchItemOutcome, ClusterCancellationToken, ClusterError, ClusterExecutionContext, ClusterJob,
    ClusterSolution, ClusterSolveConfig, ClusterValidationPolicy, ConstrainedJob,
    ConstrainedWorkspace, ItemReport, solve_batch, solve_constrained,
};

/// Step scale for the outer gradient step. The caller's responsibility, as in
/// RFC 006 and RFC 016: `0 < α < 2 / λ_max(Q)`, and `λ_max ≈ 2.28` here.
const STEP_SCALE: f64 = 0.4;

/// A dynamic QP with `Q = [[2, 0.5], [0.5, 1]]`, `c = (−4, −2)` and a box of
/// `[0, 10]²`; the halfspaces `Ax ≤ b` are the only thing that varies.
#[derive(Clone)]
struct Program {
    q: DenseMatrix<f64>,
    c: DenseVector<f64>,
    lower: DenseVector<f64>,
    upper: DenseVector<f64>,
    a: DenseMatrix<f64>,
    b: DenseVector<f64>,
}

impl Program {
    /// `rows` are the halfspaces, each `(a₀, a₁, bᵢ)` meaning `a₀x₀ + a₁x₁ ≤ bᵢ`.
    fn new(rows: &[(f64, f64, f64)]) -> Self {
        Self {
            q: matrix(2, 2, vec![2.0, 0.5, 0.5, 1.0]),
            c: dense(&[-4.0, -2.0]),
            lower: dense(&[0.0, 0.0]),
            upper: dense(&[10.0, 10.0]),
            a: matrix(
                rows.len(),
                2,
                rows.iter().flat_map(|&(a0, a1, _)| [a0, a1]).collect(),
            ),
            b: dense(&rows.iter().map(|&(_, _, b)| b).collect::<Vec<_>>()),
        }
    }
}

impl QuadraticObjective for Program {
    type Hessian = DenseMatrix<f64>;
    fn hessian(&self) -> &Self::Hessian {
        &self.q
    }
    fn linear_term(&self) -> &[f64] {
        self.c.as_slice()
    }
}

impl BoxBounds for Program {
    type Inequalities = HasInequalities;
    fn lower_bounds(&self) -> &[f64] {
        self.lower.as_slice()
    }
    fn upper_bounds(&self) -> &[f64] {
        self.upper.as_slice()
    }
}

impl LinearInequalities for Program {
    type Constraints = DenseMatrix<f64>;
    fn constraint_matrix(&self) -> &Self::Constraints {
        &self.a
    }
    fn constraint_rhs(&self) -> &[f64] {
        self.b.as_slice()
    }
}

fn main() -> Result<(), ClusterError> {
    println!("typed entrypoint — status beside the terminal constraint violation:\n");
    for (label, program) in cases() {
        println!("{label:<20} {}", solve_typed(&program));
    }

    // The batch seam erases a constrained solve to `BatchItemOutcome`, which
    // carries the terminal violation and the cap-hit count alongside the report
    // (RFC 042) — the same report the typed entrypoint above returns.
    println!("\nbatch seam — the same detail, erased:\n");
    let mut labels = Vec::new();
    let mut jobs: Vec<Box<dyn ClusterJob<f64>>> = Vec::new();
    for (label, program) in cases() {
        labels.push(label);
        jobs.push(Box::new(ConstrainedJob::new(
            program,
            dense(&[0.0, 0.0]),
            config(),
        )));
    }
    let report = solve_batch(
        jobs,
        ClusterSolveConfig::default(),
        ClusterCancellationToken::new(),
    )?;
    for (label, outcome) in labels.iter().zip(&report.outcomes) {
        println!("{label:<20} {}", describe(outcome));
    }
    Ok(())
}

/// Three polyhedra over the same objective and box.
///
/// - **slack:** `x₀ + x₁ ≤ 5` does not bind; the optimum is the unconstrained
///   `Q⁻¹(4, 2) = (12/7, 8/7)`.
/// - **active:** `x₀ + x₁ ≤ 2` binds; the KKT point is `(1.5, 0.5)` with
///   multiplier `0.75`.
/// - **infeasible:** `x₀ ≤ −1` cannot hold together with `x₀ ≥ 0`.
fn cases() -> Vec<(&'static str, Program)> {
    vec![
        ("slack halfspace:", Program::new(&[(1.0, 1.0, 5.0)])),
        ("active halfspace:", Program::new(&[(1.0, 1.0, 2.0)])),
        ("infeasible:", Program::new(&[(1.0, 0.0, -1.0)])),
    ]
}

/// The step size, the two tolerances and the two caps are all runtime
/// configuration. The sweep cap has a default, and it must suit
/// `projection_tolerance`.
fn config() -> ConstrainedConfig<f64> {
    let mut config = ConstrainedConfig::new(Step::Uniform(STEP_SCALE), 1e-10, 1e-10);
    config.max_iterations = 5_000;
    config.projection_max_sweeps = 500;
    config
}

fn solve_typed(program: &Program) -> String {
    let shape = match program.shape() {
        Ok(shape) => shape,
        Err(e) => return format!("rejected: {e}"),
    };
    let mut x = dense(&[0.0, 0.0]);
    let mut workspace = match ConstrainedWorkspace::new(shape.variables, shape.constraints) {
        Ok(workspace) => workspace,
        Err(e) => return format!("workspace rejected: {e}"),
    };
    let context = ClusterExecutionContext::new(
        ClusterCancellationToken::new(),
        0,
        ClusterValidationPolicy::ValidateAllInputs,
    );
    match solve_constrained(program, &mut x, &mut workspace, &config(), &context) {
        Ok(record) => {
            let report = record.report();
            let proof = match workspace.infeasibility_weights() {
                Some(weights) => format!("; proved by weights {weights:?}"),
                None => String::new(),
            };
            format!(
                "{} in {} iteration(s); {}projection cap hits = {}{proof}",
                verdict(report.status(), report.termination()),
                report.iterations_executed(),
                point(report.status(), &render(&x), report.max_constraint_violation()),
                report.projection_cap_hits(),
            )
        }
        Err(e) => format!("failed: {e}"),
    }
}

/// `Converged` is a test of the returned point (RFC 081 §3): every variable is
/// within `tolerance` of its best value, the others held, the rows at their limit
/// priced into the test, and every row is met within `projection_tolerance`. It
/// is no bound on the distance to the minimum. `Infeasible` is a proof that no
/// point within the bounds meets the rows. `NotConverged` with `NoProgress` is a
/// point that stopped moving without passing: an empty polyhedron that was not
/// proved empty reads so too.
fn verdict(status: SolveStatus, termination: TerminationReason) -> String {
    match (status, termination) {
        (SolveStatus::Converged, _) => "converged".to_owned(),
        (SolveStatus::Infeasible, _) => "infeasible".to_owned(),
        (SolveStatus::NotConverged, TerminationReason::NoProgress) => {
            "not converged (no progress: not feasible, or the projection was cut off)".to_owned()
        }
        (SolveStatus::NotConverged, _) => "not converged".to_owned(),
        // `#[non_exhaustive]` downstream: name a future variant, never panic.
        _ => "unrecognized status".to_owned(),
    }
}

fn describe(outcome: &BatchItemOutcome<f64>) -> String {
    match outcome {
        BatchItemOutcome::Finished {
            solution, report, ..
        } => {
            let solution = match solution {
                ClusterSolution::DenseVector(x) => render(x),
                _ => "solution shape not recognized by this example".to_owned(),
            };
            // A constrained job reports `Constrained`, over no rows too.
            let detail = match report {
                ItemReport::Constrained(report) => format!(
                    "{}projection cap hits = {}",
                    point(report.status(), &solution, report.max_constraint_violation()),
                    report.projection_cap_hits(),
                ),
                _ => "not a constrained report".to_owned(),
            };
            format!(
                "{} in {} iteration(s); {detail}",
                verdict(report.status(), report.termination()),
                report.iterations_executed(),
            )
        }
        BatchItemOutcome::Failed { error } => format!("failed: {error}"),
        BatchItemOutcome::Cancelled => "cancelled".to_owned(),
        BatchItemOutcome::NotStarted => "not started: the batch's timeout had passed".to_owned(),
        BatchItemOutcome::Panicked => "worker panic contained at the item boundary".to_owned(),
    }
}

/// The point and its violation, for a status that gives them a meaning. After
/// `Infeasible`, `x` is not a solution.
fn point(status: SolveStatus, x: &str, violation: f64) -> String {
    match status {
        SolveStatus::Infeasible => String::new(),
        _ => format!("x = {x}; violation = {violation:.3e}; "),
    }
}

/// Per-element fallible access, no indexing.
fn render(v: &DenseVector<f64>) -> String {
    let mut parts = Vec::with_capacity(v.len());
    for i in 0..v.len() {
        match v.get(i) {
            Ok(value) => parts.push(format!("{value:.6}")),
            Err(e) => parts.push(format!("<{e}>")),
        }
    }
    format!("[{}]", parts.join(", "))
}

/// `DenseVector::from_vec` is fallible in general; an example should not hide
/// that behind `unwrap`.
fn dense(values: &[f64]) -> DenseVector<f64> {
    match DenseVector::from_vec(values.to_vec()) {
        Ok(v) => v,
        Err(e) => panic!("example vector literal is not a valid dense vector: {e}"),
    }
}

fn matrix(rows: usize, cols: usize, data: Vec<f64>) -> DenseMatrix<f64> {
    match DenseMatrix::from_row_major_vec(rows, cols, data) {
        Ok(m) => m,
        Err(e) => panic!("example matrix literal is not a valid dense matrix: {e}"),
    }
}
