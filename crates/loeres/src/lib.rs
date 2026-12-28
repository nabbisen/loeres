#![cfg_attr(docsrs, feature(doc_cfg))]
//! `loeres` — the shared mathematical vocabulary of the Loeres family.
//!
//! `#![no_std]`, no `alloc`, no dependencies. It owns no storage, runtime or OS
//! assumptions. The server crates (`loeres-cluster`, `loeres-backend-std`) and the
//! edge crates (`loeres-device`, `loeres-backend-static`) both build on these
//! contracts, and the edge crates never depend on the server ones.
//!
//! - [`scalar`]: capability tiers for number types, and, with the
//!   `fixed-point-hooks` feature, the `Q32` fixed-point type.
//! - [`access`]: vector and matrix access, borrowed views over caller-owned
//!   memory, and the opt-in checks [`require_symmetric`] and
//!   [`require_positive_semidefinite`].
//! - [`dimension`]: a row and column pair, and whether an extent is fixed at
//!   compile time or at run time.
//! - [`problem`]: what a problem is, as traits that say what it is and not how
//!   it is stored or solved.
//! - [`config`]: what a solve is asked to do.
//! - [`solver`]: status and termination.
//! - [`report`]: what a solve reports.
//! - [`error`]: [`SolverError`] and the classification of refusals.
//! - [`diagnostic`]: compact numeric diagnostic types.
//! - [`validation`]: a record of which input checks have been performed. It runs
//!   none itself.
#![cfg_attr(not(test), no_std)]
#![forbid(unsafe_code)]

pub mod access;
pub mod config;
pub mod diagnostic;
pub mod dimension;
pub mod error;
pub mod problem;
pub mod report;
pub mod scalar;
pub mod solver;
pub mod validation;

#[cfg(feature = "fixed-point-hooks")]
pub use access::require_positive_semidefinite_fixed;
pub use access::{
    ContiguousMatrixAccess, ContiguousVectorAccess, ContiguousVectorAccessMut, MatrixAccess,
    MatrixAccessMut, MatrixView, MatrixViewMut, VectorAccess, VectorAccessMut, VectorView,
    VectorViewMut, require_positive_semidefinite, require_symmetric,
};
pub use config::{BoxConfig, ConstrainedConfig, Step};
pub use diagnostic::{DiagnosticCode, DiagnosticSnapshot};
pub use dimension::{Dim2, DimensionKind};
pub use error::{
    Extent, Fault, Input, InputFault, Position, RefusalClass, SolverError, error_code_to_str,
    refusal_class, refusal_vocabulary_case,
};
pub use problem::{
    BoxBounds, BoxOnly, CurvatureBounds, HasInequalities, InequalityKind, LinearInequalities,
    NoInequalities, Objective, ProgramShape, QuadraticObjective, QuadraticProgram, ScalarOf,
};
pub use report::{BoxReport, ConstrainedReport};
pub use scalar::{
    AccumulateScalar, AdvancedNumericalScalar, BaseScalar, DivisibleScalar, FiniteScalar,
    FloatScalar, MetricScalar, Narrowed, OrderedScalar,
};
pub use solver::{
    AsCoreReport, IterationReport, SolveReport, SolveStatus, StepOutcome, TerminationReason,
};
pub use validation::{
    FiniteCoverage, TrustKind, TrustToken, TrustedByCaller, ValidationCoverage, ValidationScope,
    ValidationState,
};
