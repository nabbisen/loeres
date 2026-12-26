use super::*;
use loeres::{Extent, Fault, Input, InputFault, SolverError};

/// The mismatch an operation is expected to report.
fn reported(input: Input, extent: Extent, expected: u32, actual: u32) -> SolverError {
    SolverError::DimensionMismatch {
        input,
        extent,
        expected,
        actual,
    }
}

#[test]
fn a_mismatch_carries_both_sizes_or_is_too_large() {
    assert_eq!(
        mismatch(Input::Vector, Extent::Length, 7, 0),
        SolverError::DimensionMismatch {
            input: Input::Vector,
            extent: Extent::Length,
            expected: 7,
            actual: 0,
        }
    );
    #[cfg(target_pointer_width = "64")]
    assert_eq!(
        mismatch(Input::Vector, Extent::Length, u32::MAX as usize + 1, 0),
        SolverError::InvalidDimension(InputFault::new(Input::Vector, Fault::TooLarge))
    );
}

#[test]
fn static_dim2_carries_shape() {
    let d = static_dim2::<2, 3>();
    assert_eq!(d.rows, 2);
    assert_eq!(d.cols, 3);
}

#[test]
fn static_kind_is_static() {
    assert!(matches!(STATIC_KIND, DimensionKind::Static));
}

#[test]
fn vector_get_in_bounds() {
    let data = [1.0_f64, 2.0, 3.0];
    assert_eq!(vector_get(&data, 1).unwrap(), 2.0);
}

#[test]
fn vector_get_oob_maps_dimension_mismatch() {
    let data = [1.0_f64, 2.0, 3.0];
    assert_eq!(
        vector_get(&data, 3),
        Err(reported(Input::Vector, Extent::Length, 3, 3))
    );
}

#[test]
fn vector_set_round_trip_and_oob() {
    let mut data = [1.0_f64, 2.0, 3.0];
    vector_set(&mut data, 0, 9.0).unwrap();
    assert_eq!(data[0], 9.0);
    assert_eq!(
        vector_set(&mut data, 5, 0.0),
        Err(reported(Input::Vector, Extent::Length, 3, 5))
    );
}

#[test]
fn checked_offset_row_major() {
    assert_eq!(checked_offset(1, 2, 2, 3).unwrap(), 5);
    assert_eq!(checked_offset(0, 0, 2, 3).unwrap(), 0);
}

#[test]
fn checked_offset_row_checked_before_col() {
    // RFC 002 B1: row axis is checked first; a bad row reports {row, rows}
    // even when the column is also out of range.
    assert_eq!(
        checked_offset(2, 9, 2, 3),
        Err(reported(Input::Matrix, Extent::Rows, 2, 2))
    );
    assert_eq!(
        checked_offset(0, 3, 2, 3),
        Err(reported(Input::Matrix, Extent::Columns, 3, 3))
    );
}

#[test]
fn matrix_get_set_round_trip() {
    let mut data = [0.0_f64; 6]; // 2x3 row-major
    matrix_set(&mut data, 1, 2, 2, 3, 7.0).unwrap();
    assert_eq!(matrix_get(&data, 1, 2, 2, 3).unwrap(), 7.0);
    assert_eq!(data[5], 7.0);
}
