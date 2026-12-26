#![cfg_attr(docsrs, feature(doc_cfg))]
//! `loeres-cluster` — server-side solving.
//!
//! `std`, heap allocation, and parallel or async execution behind features.
//! Server-only: edge crates must never depend on it, and its dynamic dispatch must
//! not leak into the `loeres` contracts that device code uses.
//!
//! - [`model`] and [`solve`]: two kernels over dynamic storage. A projected
//!   first-order method over a box ([`solve_projected_first_order_dyn`]), and the
//!   same method over a box with linear inequalities `Ax <= b`, for a
//!   [`loeres::QuadraticProgram`]
//!   ([`solve_constrained_projected_first_order_dyn`]).
//! - [`solve`] and [`batch`]: batches of [`ClusterJob`]s, each item with its own
//!   outcome, so that one failure does not fail the batch. A
//!   [`BatchItemOutcome::Solved`] item carries the solution and the report, and,
//!   for a problem with inequalities, a [`batch::ConstrainedBatchDetail`].
//! - [`runtime`]: batch configuration, cancellation and validation policy. The
//!   `parallel-rayon` feature runs a batch on a thread pool, and `async-tokio`
//!   adds `solve_batch_async`.
//! - [`observe`]: per-item telemetry events made of bounded categories only.
//! - [`validation_cache`]: evidence that a model's data has been checked, so that
//!   a later box solve need not scan it again.
//! - [`gateway`]: categories for a boundary to other solvers, and
//!   [`gateway::MockGatewayJob`]. No adapter to a native solver ships, and the
//!   `ffi-gateway` feature is reserved and adds nothing.
#![forbid(unsafe_code)]

pub mod batch;
mod fault;
pub mod gateway;
pub mod model;
pub mod observe;
pub mod runtime;
pub mod solve;
pub mod validation_cache;

pub use batch::{BatchItemOutcome, BatchSolveReport, BatchSummary, ClusterSolution};
pub use gateway::{
    GatewayBackendKind, GatewayFailureKind, GatewayThreadSafety, MockGatewayJob,
    MockGatewayResponse, solver_error_from_gateway_failure,
};
pub use model::{
    ClusterProjectedFirstOrderProblem, ClusterProjectedFirstOrderWorkspace,
    ProjectedFirstOrderConfig, ProjectedFirstOrderFiniteEvidence, ProjectedFirstOrderSolveRecord,
};
pub use observe::{
    DimensionBucket, ElapsedBucket, IterationsBucket, NoopObserver, OutcomeKind, ProblemClassId,
    SolveObservationContext, SolveObserver, SolveTelemetryEvent, SolverFamilyId,
    observe_batch_report, observe_batch_report_with_metadata, outcome_kind_from_item,
    outcome_kind_from_solver_error, solve_batch_observed, telemetry_event_from_item,
};
pub use runtime::{
    BatchExecutionPolicy, ClusterCancellationToken, ClusterError, ClusterSolveConfig,
    ClusterValidationPolicy, DispatchPolicy, MissingCoverage,
};
pub use solve::{
    ClusterConstrainedJob, ClusterConstrainedWorkspace, ClusterExecutionContext, ClusterJob,
    ClusterProjectedFirstOrderJob, ConstrainedProjectedConfig, ConstrainedSolveRecord,
    ProjectedFirstOrderSolveOptions, solve_batch, solve_constrained_projected_first_order_dyn,
    solve_projected_first_order_dyn, solve_projected_first_order_dyn_cached,
};

#[cfg(feature = "async-tokio")]
#[cfg_attr(docsrs, doc(cfg(feature = "async-tokio")))]
pub use solve::solve_batch_async;
pub use validation_cache::{
    CacheableProjectedFirstOrderProblem, CachedValidationEvidence, ModelIdentity, MutationEpoch,
    ProblemClassId as ValidationProblemClassId, ProvidedValidationEvidence, ScalarFamilyId,
    SolverFamilyId as ValidationSolverFamilyId, ValidationEvidenceCache, ValidationEvidenceKey,
    ValidationEvidenceLookup,
};
