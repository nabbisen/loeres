//! Tests for the dynamic sparse adapters (RFC 007).

use super::{SparseIngestOptions, SparseMatrix};
use loeres::{DimensionKind, Extent, Fault, Input, InputFault, MatrixAccess, SolverError};

/// The mismatch an operation is expected to report.
fn mismatch(input: Input, extent: Extent, expected: u32, actual: u32) -> SolverError {
    SolverError::DimensionMismatch {
        input,
        extent,
        expected,
        actual,
    }
}

fn sample() -> SparseMatrix<f64> {
    // 3x3 with stored entries at (0,0)=1, (0,2)=2, (2,1)=3, plus an explicit
    // stored zero at (1,1)=0 to exercise stored-vs-implicit.
    SparseMatrix::from_triplets(
        3,
        3,
        &[(0, 0, 1.0), (0, 2, 2.0), (2, 1, 3.0), (1, 1, 0.0)],
        SparseIngestOptions::default(),
    )
    .unwrap()
}

#[test]
fn sparse_dims_nnz_and_kind() {
    let m = sample();
    assert_eq!(m.dims().rows, 3);
    assert_eq!(m.dims().cols, 3);
    assert_eq!(m.nnz(), 4);
    assert_eq!(m.dimension_kind(), DimensionKind::Dynamic);
}

#[test]
fn sparse_get_stored_and_implicit_zero() {
    let m = sample();
    assert_eq!(m.get(0, 0).unwrap(), 1.0);
    assert_eq!(m.get(0, 2).unwrap(), 2.0);
    assert_eq!(m.get(2, 1).unwrap(), 3.0);
    // absent in-bounds entry reads as implicit zero
    assert_eq!(m.get(1, 0).unwrap(), 0.0);
    assert_eq!(m.get(2, 2).unwrap(), 0.0);
}

#[test]
fn sparse_get_out_of_bounds() {
    let m = sample();
    assert_eq!(
        m.get(3, 0).unwrap_err(),
        mismatch(Input::Matrix, Extent::Rows, 3, 3)
    );
    assert_eq!(
        m.get(0, 7).unwrap_err(),
        mismatch(Input::Matrix, Extent::Columns, 3, 7)
    );
}

#[test]
fn sparse_try_get_stored_distinguishes_stored_zero() {
    let m = sample();
    // explicitly stored zero at (1,1)
    assert_eq!(m.try_get_stored(1, 1).unwrap(), Some(0.0));
    // absent (implicit zero) at (1,0)
    assert_eq!(m.try_get_stored(1, 0).unwrap(), None);
    // stored nonzero
    assert_eq!(m.try_get_stored(0, 0).unwrap(), Some(1.0));
    // out-of-bounds
    assert_eq!(
        m.try_get_stored(9, 0).unwrap_err(),
        mismatch(Input::Matrix, Extent::Rows, 3, 9)
    );
}

#[test]
fn sparse_rejects_duplicates() {
    let err = SparseMatrix::from_triplets(
        2,
        2,
        &[(0, 0, 1.0), (0, 0, 2.0)],
        SparseIngestOptions::default(),
    )
    .unwrap_err();
    assert_eq!(
        err,
        SolverError::InvalidInput(
            InputFault::new(Input::Matrix, Fault::DuplicateEntry).at_entry(0, 0)
        )
    );
}

#[test]
fn sparse_rejects_out_of_bounds_triplet() {
    let err = SparseMatrix::from_triplets(
        2,
        2,
        &[(0, 0, 1.0), (5, 0, 2.0)],
        SparseIngestOptions::default(),
    )
    .unwrap_err();
    assert_eq!(err, mismatch(Input::Matrix, Extent::Rows, 2, 5));
}

#[test]
fn sparse_rejects_zero_dimensions() {
    assert_eq!(
        SparseMatrix::<f64>::from_triplets(0, 2, &[], SparseIngestOptions::default()).unwrap_err(),
        SolverError::InvalidDimension(InputFault::new(Input::Matrix, Fault::NotPositive))
    );
}

#[test]
fn sparse_rejects_overflow_rows() {
    // `rows + 1` would overflow `usize`; rejected before any allocation.
    assert_eq!(
        SparseMatrix::<f64>::from_triplets(usize::MAX, 1, &[], SparseIngestOptions::default())
            .unwrap_err(),
        SolverError::InvalidDimension(InputFault::new(Input::Matrix, Fault::TooLarge))
    );
}

#[test]
fn sparse_max_rows_limit() {
    let opts = SparseIngestOptions {
        max_entries: None,
        max_rows: Some(3),
    };
    // rows = 5 exceeds max_rows = 3 -> rejected before allocation
    let err = SparseMatrix::from_triplets(5, 2, &[(0, 0, 1.0)], opts).unwrap_err();
    assert_eq!(
        err,
        SolverError::InvalidInput(InputFault::new(Input::Matrix, Fault::OverElementLimit))
    );
    // rows = 3 is within the cap
    assert!(SparseMatrix::from_triplets(3, 2, &[(0, 0, 1.0)], opts).is_ok());
}

#[test]
fn sparse_memory_limit() {
    let opts = SparseIngestOptions {
        max_entries: Some(1),
        max_rows: None,
    };
    let err = SparseMatrix::from_triplets(2, 2, &[(0, 0, 1.0), (1, 1, 2.0)], opts).unwrap_err();
    assert_eq!(
        err,
        SolverError::InvalidInput(InputFault::new(Input::Matrix, Fault::OverElementLimit))
    );
    assert!(SparseMatrix::from_triplets(2, 2, &[(0, 0, 1.0)], opts).is_ok());
}

#[test]
fn sparse_validate_finite_scans_stored_only() {
    let ok = sample();
    assert!(ok.validate_finite().is_ok());
    let bad =
        SparseMatrix::from_triplets(2, 2, &[(0, 0, f64::NAN)], SparseIngestOptions::default())
            .unwrap();
    assert_eq!(
        bad.validate_finite().unwrap_err(),
        SolverError::NonFiniteInput(
            InputFault::new(Input::Matrix, Fault::NotFinite).at_entry(0, 0)
        )
    );
}

#[test]
fn sparse_scan_names_the_stored_entry_by_row_and_column() {
    let triplets = [(0, 0, 1.0), (2, 0, 1.0), (2, 2, f64::INFINITY)];
    let m = SparseMatrix::from_triplets(3, 3, &triplets, SparseIngestOptions::default()).unwrap();
    let fault = InputFault::new(Input::Matrix, Fault::NotFinite).at_entry(2, 2);
    assert_eq!(m.validate_finite(), Err(SolverError::NonFiniteInput(fault)));
}

#[test]
fn sparse_reservation_that_fails_is_too_large() {
    // `rows + 1` still fits `usize`, but no buffer of that length exists.
    let rows = usize::MAX - 1;
    assert_eq!(
        SparseMatrix::<f64>::from_triplets(rows, 1, &[], SparseIngestOptions::default())
            .unwrap_err(),
        SolverError::InvalidDimension(InputFault::new(Input::Matrix, Fault::TooLarge))
    );
}
