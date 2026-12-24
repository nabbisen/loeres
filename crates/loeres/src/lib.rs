#![cfg_attr(docsrs, feature(doc_cfg))]
//! `loeres` — the shared mathematical vocabulary of the Loeres family.
//!
//! Environment: `#![no_std]`, no `alloc`. It owns no storage, runtime, or OS
//! assumptions. Besides contracts it ships the symmetry and semidefiniteness
//! checks ([`require_symmetric`], [`require_positive_semidefinite`]) and, under
//! the `fixed-point-hooks` feature, the `Q32` scalar. Both the server (`loeres-cluster` /
//! `loeres-backend-std`) and edge (`loeres-device` / `loeres-backend-static`)
//! halves implement these same contracts without importing each other.
//!
//! Public module topography (external design §1.5):
//! `scalar`, `access`, `problem`, `solver`, `error`, `diagnostic`, `dimension`,
//! `validation`.
//!
//! Milestone 1: the [`scalar`] capability tiers (RFC 001), the [`error`] and
//! [`diagnostic`] topologies (RFC 003), the [`solver`] outcome/status taxonomy
//! (RFC 014), and the [`access`] / [`dimension`] storage-agnostic contracts
//! (RFC 002) are implemented. RFC 027 fills [`problem`] with the storage-agnostic
//! quadratic-program contract.
#![cfg_attr(not(test), no_std)]
#![forbid(unsafe_code)]

pub mod access;
pub mod diagnostic;
pub mod dimension;
pub mod error;
pub mod problem;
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
pub use diagnostic::{DiagnosticCode, DiagnosticSnapshot};
pub use dimension::{Dim2, DimensionKind};
pub use error::{
    RefusalClass, SolverError, error_code_to_str, refusal_class, refusal_vocabulary_case,
};
pub use problem::{
    BoxBounds, CurvatureBounds, LinearInequalities, ProgramShape, QuadraticObjective,
    QuadraticProgram,
};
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
