#![cfg_attr(docsrs, feature(doc_cfg))]
//! `loeres-backend-std` — dynamic, heap-backed storage for the server.
//!
//! `std`. Server-only: `loeres-device` and `loeres-backend-static` must never
//! depend on it.
//!
//! - `dense` (feature `dense`, on by default): `DenseVector` and a row-major
//!   `DenseMatrix`, each made from a `Vec` you supply.
//! - `sparse` (feature `sparse`): `SparseMatrix`, compressed sparse rows, built
//!   from triplets.
//!
//! All of them implement the `loeres` access contracts. Constructors check shape,
//! and, for triplets, range and duplicates. Finiteness is checked when you call
//! `validate_finite`.
#![forbid(unsafe_code)]

#[cfg(feature = "dense")]
#[cfg_attr(docsrs, doc(cfg(feature = "dense")))]
pub mod dense;
#[cfg(feature = "sparse")]
#[cfg_attr(docsrs, doc(cfg(feature = "sparse")))]
pub mod sparse;

#[cfg(any(feature = "dense", feature = "sparse"))]
pub(crate) mod internal;

#[cfg(feature = "dense")]
#[cfg_attr(docsrs, doc(cfg(feature = "dense")))]
pub use dense::{DenseIngestOptions, DenseMatrix, DenseVector};
#[cfg(feature = "sparse")]
#[cfg_attr(docsrs, doc(cfg(feature = "sparse")))]
pub use sparse::{SparseIngestOptions, SparseMatrix};
