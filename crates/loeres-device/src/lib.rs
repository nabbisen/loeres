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
//!   [`loeres::BoxBounds`] problem (`solve_projected_first_order`), and the same
//!   method over a box with `M >= 1` linear inequalities `Ax <= b`, for a
//!   [`loeres::QuadraticProgram`] (`solve_constrained_projected_first_order`).
//!
//! **The kernels need the `owned-arrays` feature**: their workspaces are fixed
//! arrays.
#![cfg_attr(not(test), no_std)]
#![forbid(unsafe_code)]

#[cfg(feature = "owned-arrays")]
mod boundary;
pub mod config;
pub mod solve;
pub mod workspace;
