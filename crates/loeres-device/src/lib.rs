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
//! # Using it
//!
//! Everything it takes to write a problem, call a solve, and read what it
//! returns or refuses is at this crate's root:
//!
//! ```
//! # #[cfg(feature = "owned-arrays")]
//! # mod example {
//! use loeres_device::{
//!     BoxBounds, BoxConfig, BoxWorkspace, FixedMatrix, FixedVector, Input, NoInequalities,
//!     QuadraticObjective, SolveStatus, SolverError, Step, TimingMode, solve_box,
//! };
//!
//! /// Minimize `x² − 2x` over `0 <= x <= 2`.
//! struct Problem {
//!     q: FixedMatrix<f64, 1, 1, 1>,
//! }
//!
//! impl QuadraticObjective for Problem {
//!     type Hessian = FixedMatrix<f64, 1, 1, 1>;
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
//! pub fn run() -> Result<(), SolverError> {
//!     let problem = Problem { q: FixedMatrix::from_row_major_array([2.0]) };
//!     let mut x = FixedVector::from_array([0.0]);
//!     let mut workspace = BoxWorkspace::filled(0.0);
//!     let timing = TimingMode::EarlyExitAllowed;
//!
//!     let mut config = BoxConfig::new(Step::Uniform(0.25), 1e-9);
//!     let report = solve_box(&problem, &mut x, &mut workspace, &config, timing)?;
//!     match report.status() {
//!         SolveStatus::Converged => assert!((x.as_slice()[0] - 1.0).abs() < 1e-6),
//!         status => panic!("{status:?}"),
//!     }
//!
//!     config.tolerance = -1.0;
//!     let refused = solve_box(&problem, &mut x, &mut workspace, &config, timing);
//!     assert!(matches!(
//!         refused,
//!         Err(SolverError::InvalidInput(fault)) if fault.input() == Input::Tolerance
//!     ));
//!     Ok(())
//! }
//! # }
//! # fn main() {
//! #     #[cfg(feature = "owned-arrays")]
//! #     assert_eq!(example::run(), Ok(()));
//! # }
//! ```
//!
//! The solves and their workspaces need `owned-arrays`, as [`FixedVector`],
//! [`FixedMatrix`] and [`WorkspaceFootprint`] do.
#![cfg_attr(not(test), no_std)]
#![forbid(unsafe_code)]

#[cfg(feature = "owned-arrays")]
mod boundary;
pub mod config;
pub mod solve;
pub mod workspace;

// What it takes to write a problem, call a solve, and read all it returns or
// refuses (RFC 082 §3.2).
pub use config::TimingMode;
pub use loeres::{
    AccumulateScalar, AsCoreReport, BaseScalar, BoxBounds, BoxConfig, BoxOnly, BoxReport,
    ConstrainedConfig, ConstrainedReport, CurvatureBounds, Dim2, DimensionKind, DivisibleScalar,
    Extent, Fault, FiniteScalar, HasInequalities, InequalityKind, Input, InputFault,
    IterationReport, LinearInequalities, MatrixAccess, MatrixView, MetricScalar, Narrowed,
    NoInequalities, Objective, OrderedScalar, Position, ProgramShape, QuadraticObjective,
    QuadraticProgram, ScalarOf, SlopeFact, SlopeQuery, SolveReport, SolveStatus, SolverError, Step,
    TerminationReason,
};
#[cfg(feature = "owned-arrays")]
#[cfg_attr(docsrs, doc(cfg(feature = "owned-arrays")))]
pub use loeres_backend_static::array::{FixedMatrix, FixedVector};
#[cfg(feature = "owned-arrays")]
#[cfg_attr(docsrs, doc(cfg(feature = "owned-arrays")))]
pub use loeres_backend_static::workspace::WorkspaceFootprint;
#[cfg(feature = "owned-arrays")]
#[cfg_attr(docsrs, doc(cfg(feature = "owned-arrays")))]
pub use solve::{BoxWorkspace, ConstrainedWorkspace, solve_box, solve_constrained};
