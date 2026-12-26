use super::*;
use loeres::{Fault, Input, InputFault, SolverError};

/// RFC 082 §3.5, rule 3: the refusal of an index the vector does not have.
fn no_element(index: usize) -> SolverError {
    let fault = InputFault::new(Input::Vector, Fault::IndexOutOfRange);
    SolverError::InvalidInput(fault.at_element(index))
}

/// RFC 082 §3.5, rule 3: the refusal of an entry the matrix does not have,
/// with the coordinates asked for.
fn no_entry(row: usize, column: usize) -> SolverError {
    let fault = InputFault::new(Input::Matrix, Fault::IndexOutOfRange);
    SolverError::InvalidInput(fault.at_entry(row, column))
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
fn vector_get_oob_maps_invalid_input() {
    let data = [1.0_f64, 2.0, 3.0];
    assert_eq!(vector_get(&data, 3), Err(no_element(3)));
}

#[test]
fn vector_set_round_trip_and_oob() {
    let mut data = [1.0_f64, 2.0, 3.0];
    vector_set(&mut data, 0, 9.0).unwrap();
    assert_eq!(data[0], 9.0);
    assert_eq!(vector_set(&mut data, 5, 0.0), Err(no_element(5)));
}

#[test]
fn checked_offset_row_major() {
    assert_eq!(checked_offset(1, 2, 2, 3).unwrap(), 5);
    assert_eq!(checked_offset(0, 0, 2, 3).unwrap(), 0);
}

#[test]
fn checked_offset_refuses_a_row_or_column_out_of_range() {
    // RFC 002 B1: row axis is checked first; a bad row reports {row, rows}
    // even when the column is also out of range.
    assert_eq!(checked_offset(2, 9, 2, 3), Err(no_entry(2, 9)));
    assert_eq!(checked_offset(0, 3, 2, 3), Err(no_entry(0, 3)));
}

#[test]
fn matrix_get_set_round_trip() {
    let mut data = [0.0_f64; 6]; // 2x3 row-major
    matrix_set(&mut data, 1, 2, 2, 3, 7.0).unwrap();
    assert_eq!(matrix_get(&data, 1, 2, 2, 3).unwrap(), 7.0);
    assert_eq!(data[5], 7.0);
}

#[cfg(target_pointer_width = "64")]
#[test]
fn an_index_past_u32_is_out_of_range_and_left_out() {
    let fault = InputFault::new(Input::Vector, Fault::IndexOutOfRange);
    assert_eq!(
        vector_get(&[1.0_f64], u32::MAX as usize + 1),
        Err(SolverError::InvalidInput(fault))
    );
}
