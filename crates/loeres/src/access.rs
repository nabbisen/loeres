//! Storage-agnostic vector and matrix access contracts.
//!
//! These traits describe **dimensions and fallible element access only**. They
//! do not define heavy linear-algebra kernels (matrix multiplication,
//! factorization, sparse assembly, BLAS-style routines) and commit to no memory
//! layout: a conforming backend may be row-major, column-major, strided, block,
//! or sparse, and a caller must not infer layout from trait conformance. The
//! module is named `access`, not `linalg`, to make that boundary explicit.
//!
//! Reference implementations live here as borrowed views over caller memory:
//! [`VectorView`] / [`VectorViewMut`] and a simple contiguous row-major
//! [`MatrixView`] / [`MatrixViewMut`]. Advanced views — column-major, strided,
//! and sub-matrix — are not part of this core baseline; they belong to
//! `loeres-backend-static` (RFC 004) and `loeres-backend-std`. An optional
//! contiguous fast path ([`ContiguousVectorAccess`], [`ContiguousMatrixAccess`],
//! and the mutable vector variant) lets a kernel drop into a tight branch-free
//! loop when a backend exposes contiguous storage, and fall back to fallible
//! per-element access when it does not.
//!
//! Defined by RFC 002 (Storage-Agnostic Matrix and Vector Access Contracts).

mod matrix;
mod vector;

#[cfg(test)]
mod tests;

#[cfg(feature = "fixed-point-hooks")]
pub use matrix::require_positive_semidefinite_fixed;
pub use matrix::{
    ContiguousMatrixAccess, MatrixAccess, MatrixAccessMut, MatrixView, MatrixViewMut,
    require_positive_semidefinite, require_symmetric,
};
pub(crate) use matrix::{first_asymmetry, require_positive_semidefinite_while};
pub use vector::{
    ContiguousVectorAccess, ContiguousVectorAccessMut, VectorAccess, VectorAccessMut, VectorView,
    VectorViewMut,
};

use crate::error::{Extent, Fault, Input, InputFault, SolverError};

/// Two sizes that disagree, **without silent truncation** (RFC 002 §5.1, patch
/// B4): [`SolverError::DimensionMismatch`], or, where either number does not fit
/// the payload's `u32`, [`SolverError::InvalidDimension`] as too large.
#[inline]
pub(crate) fn mismatch(
    input: Input,
    extent: Extent,
    expected: usize,
    actual: usize,
) -> SolverError {
    match (u32::try_from(expected), u32::try_from(actual)) {
        (Ok(expected), Ok(actual)) => SolverError::DimensionMismatch {
            input,
            extent,
            expected,
            actual,
        },
        _ => SolverError::InvalidDimension(InputFault::new(input, Fault::TooLarge)),
    }
}
/// The refusal of an index a vector does not have. An index that does not fit
/// the payload's `u32` is left out of it.
pub(crate) const fn no_element(index: usize) -> SolverError {
    let fault = InputFault::new(Input::Vector, Fault::IndexOutOfRange);
    SolverError::InvalidInput(fault.at_element(index))
}

/// The refusal of an entry a matrix does not have, with the coordinates asked
/// for.
pub(crate) const fn no_entry(row: usize, column: usize) -> SolverError {
    let fault = InputFault::new(Input::Matrix, Fault::IndexOutOfRange);
    SolverError::InvalidInput(fault.at_entry(row, column))
}
