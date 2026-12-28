#![cfg_attr(docsrs, feature(doc_cfg))]
//! `loeres-device` — bounded, allocation-free solving at the edge.
//!
//! `#![no_std]`, no `alloc`. Bounded iteration, fixed memory and panic-averse
//! solve paths. It depends on `loeres`, and for the kernels on
//! `loeres-backend-static`; never on `loeres-cluster`, `loeres-backend-std`, an
//! async runtime, threads, logging or FFI.
//!
//! - [`config`]: the [`config::TimingMode`] a solve runs under. Its caps and
//!   tolerances are [`loeres::BoxConfig`] and [`loeres::ConstrainedConfig`].
//! - [`workspace`]: the lifecycle of a workspace the caller owns.
//! - [`solve`]: a projected first-order kernel over a box, for a
//!   [`loeres::BoxBounds`] problem (`solve_box`), and the same
//!   method over a box with `M >= 1` linear inequalities `Ax <= b`, for a
//!   [`loeres::QuadraticProgram`] (`solve_constrained`).
//!
//! **The kernels need the `owned-arrays` feature**: their workspaces are fixed
//! arrays.
//!
//! The crate root re-exports what a caller needs to write a problem and solve it:
//! the [`loeres`] traits, configs, reports and error that the solves name, and,
//! with `owned-arrays`, [`FixedVector`], [`FixedMatrix`] and
//! [`WorkspaceFootprint`].
#![cfg_attr(not(test), no_std)]
#![forbid(unsafe_code)]

#[cfg(feature = "owned-arrays")]
mod boundary;
pub mod config;
pub mod solve;
pub mod workspace;

// What the solves' signatures name, and what a problem passed to them implements.
pub use loeres::{
    AccumulateScalar, BoxBounds, BoxConfig, BoxOnly, BoxReport, ConstrainedConfig,
    ConstrainedReport, DivisibleScalar, FiniteScalar, HasInequalities, LinearInequalities,
    MetricScalar, NoInequalities, Objective, QuadraticObjective, QuadraticProgram, SolverError,
    Step,
};
#[cfg(feature = "owned-arrays")]
#[cfg_attr(docsrs, doc(cfg(feature = "owned-arrays")))]
pub use loeres_backend_static::array::{FixedMatrix, FixedVector};
#[cfg(feature = "owned-arrays")]
#[cfg_attr(docsrs, doc(cfg(feature = "owned-arrays")))]
pub use loeres_backend_static::workspace::WorkspaceFootprint;
