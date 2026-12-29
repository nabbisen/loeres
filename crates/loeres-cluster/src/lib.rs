#![cfg_attr(docsrs, feature(doc_cfg))]
//! `loeres-cluster` — server-side solving.
//!
//! `std`, heap allocation, and parallel or async execution behind features.
//! Server-only: edge crates must never depend on it, and its dynamic dispatch must
//! not leak into the `loeres` contracts that device code uses.
//!
//! - [`model`] and [`solve`]: two kernels over dynamic storage. A projected
//!   first-order method over a box ([`solve_box`]), and the
//!   same method over a box with linear inequalities `Ax <= b`, for a
//!   [`loeres::QuadraticProgram`]
//!   ([`solve_constrained`]).
//! - [`solve`] and [`batch`]: batches of [`ClusterJob`]s, each item with its own
//!   outcome, so that one failure does not fail the batch. A
//!   [`BatchItemOutcome::Finished`] item carries the solution and the
//!   [`ItemReport`], which is the report a direct call returns.
//! - [`runtime`]: batch configuration, cancellation and validation policy. The
//!   `parallel-rayon` feature runs a batch on a thread pool, and `async-tokio`
//!   adds `solve_batch_async`.
//! - [`observe`]: per-item telemetry events made of bounded categories only.
//! - [`validation_cache`]: evidence that a model's data has been checked, so that
//!   a later box solve need not scan it again.
//! - [`gateway`]: categories for a boundary to other solvers, and
//!   [`gateway::MockGatewayJob`]. No adapter to a native solver ships, and the
//!   `ffi-gateway` feature is reserved and adds nothing.
//!
//! # Using it
//!
//! Everything it takes to write a problem, call a solve, and read what it
//! returns or refuses is at this crate's root, vectors and dense matrices
//! included:
//!
//! ```
//! use loeres_cluster::{
//!     BoxBounds, BoxConfig, BoxWorkspace, ClusterCancellationToken, ClusterExecutionContext,
//!     ClusterValidationPolicy, DenseMatrix, DenseVector, Input, NoInequalities,
//!     QuadraticObjective, SolveStatus, SolverError, Step, solve_box,
//! };
//!
//! /// Minimize `x² − 2x` over `0 <= x <= 2`.
//! struct Problem {
//!     q: DenseMatrix<f64>,
//! }
//!
//! impl QuadraticObjective for Problem {
//!     type Hessian = DenseMatrix<f64>;
//!     fn hessian(&self) -> &Self::Hessian { &self.q }
//!     fn linear_term(&self) -> &[f64] { &[-2.0] }
//! }
//!
//! impl BoxBounds for Problem {
//!     type Inequalities = NoInequalities;
//!     fn lower_bounds(&self) -> &[f64] { &[0.0] }
//!     fn upper_bounds(&self) -> &[f64] { &[2.0] }
//! }
//!
//! fn main() -> Result<(), SolverError> {
//!     let problem = Problem { q: DenseMatrix::from_row_major_vec(1, 1, vec![2.0])? };
//!     let mut x = DenseVector::from_vec(vec![0.0])?;
//!     let mut workspace = BoxWorkspace::new(1)?;
//!     let context = ClusterExecutionContext::new(
//!         ClusterCancellationToken::new(),
//!         0,
//!         ClusterValidationPolicy::ValidateAllInputs,
//!     );
//!
//!     let mut config = BoxConfig::new(Step::Uniform(0.25), 1e-9);
//!     let record = solve_box(&problem, &mut x, &mut workspace, &config, &context)?;
//!     match record.report().status() {
//!         SolveStatus::Converged => assert!((x.as_slice()[0] - 1.0).abs() < 1e-6),
//!         status => panic!("{status:?}"),
//!     }
//!
//!     config.tolerance = -1.0;
//!     let refused = solve_box(&problem, &mut x, &mut workspace, &config, &context);
//!     assert!(matches!(
//!         refused,
//!         Err(SolverError::InvalidInput(fault)) if fault.input() == Input::Tolerance
//!     ));
//!     Ok(())
//! }
//! ```
//!
//! Sparse matrices are not among them: they come from `loeres-backend-std`,
//! with its `sparse` feature.
#![forbid(unsafe_code)]

pub mod batch;
mod convexity;
mod fault;
pub mod gateway;
pub mod model;
pub mod observe;
pub mod runtime;
pub mod solve;
pub mod validation_cache;

// What it takes to write a problem, call a solve, and read all it returns or
// refuses is exported here (RFC 082 §3.2).
pub use batch::{BatchItemOutcome, BatchSolveReport, BatchSummary, ClusterSolution, ItemReport};
pub use gateway::{
    GatewayBackendKind, GatewayFailureKind, GatewayThreadSafety, MockGatewayJob,
    MockGatewayResponse, solver_error_from_gateway_failure,
};
pub use loeres::{
    AccumulateScalar, AsCoreReport, BaseScalar, BoxBounds, BoxConfig, BoxOnly, BoxReport,
    ConstrainedConfig, ConstrainedReport, CurvatureBounds, Dim2, DimensionKind, DivisibleScalar,
    Extent, Fault, FiniteScalar, HasInequalities, InequalityKind, Input, InputFault,
    IterationReport, LinearInequalities, MatrixAccess, MatrixView, MetricScalar, Narrowed,
    NoInequalities, Objective, OrderedScalar, Position, ProgramShape, QuadraticObjective,
    QuadraticProgram, ScalarOf, SlopeFact, SlopeQuery, SolveReport, SolveStatus, SolverError, Step,
    TerminationReason,
};
// What a validation policy and a record are made of.
pub use loeres::validation::{
    FiniteCoverage, SemidefinitenessCoverage, SymmetryCoverage, TrustKind, TrustToken,
    TrustedByCaller, ValidationCoverage, ValidationScope, ValidationState,
};
// The vectors and dense matrices a server solve is given.
pub use loeres_backend_std::{DenseIngestOptions, DenseMatrix, DenseVector};
pub use model::{BoxWorkspace, ClusterRecord, FiniteEvidence};
pub use observe::{
    DimensionBucket, ElapsedBucket, IterationsBucket, NoopObserver, OutcomeKind, ProblemClassId,
    SolveObservationContext, SolveObserver, SolveTelemetryEvent, SolverFamilyId,
    observe_batch_report, observe_batch_report_with_metadata, outcome_kind_from_item,
    outcome_kind_from_solver_error, solve_batch_observed, telemetry_event_from_item,
};
pub use runtime::{
    BatchExecutionPolicy, ClusterCancellationToken, ClusterError, ClusterSolveConfig,
    ClusterValidationPolicy, MissingCoverage,
};
pub use solve::{
    BoxCacheOptions, BoxJob, ClusterExecutionContext, ClusterJob, ConstrainedJob,
    ConstrainedWorkspace, solve_batch, solve_box, solve_box_cached, solve_constrained,
};

#[cfg(feature = "async-tokio")]
#[cfg_attr(docsrs, doc(cfg(feature = "async-tokio")))]
pub use solve::solve_batch_async;
pub use validation_cache::{
    CacheableBoxProblem, CachedValidationEvidence, ModelIdentity, MutationEpoch,
    ProblemClassId as ValidationProblemClassId, ProvidedValidationEvidence, ScalarFamilyId,
    SolverFamilyId as ValidationSolverFamilyId, ValidationEvidenceCache, ValidationEvidenceKey,
    ValidationEvidenceLookup,
};
