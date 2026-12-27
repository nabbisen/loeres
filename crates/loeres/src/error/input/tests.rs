use super::*;
use crate::error::SolverError;

const UPPER: InputFault = InputFault::new(Input::UpperBound, Fault::NotFinite);

#[test]
fn a_fault_says_its_input_its_rule_and_its_place() {
    assert_eq!(UPPER.input(), Input::UpperBound);
    assert_eq!(UPPER.fault(), Fault::NotFinite);
    assert_eq!(UPPER.position(), None);
    assert_eq!(UPPER.at_element(3).position(), Some(Position::Element(3)));
    assert_eq!(UPPER.at_row(1).position(), Some(Position::Row(1)));
    assert_eq!(
        UPPER.at_entry(1, 2).position(),
        Some(Position::Entry { row: 1, column: 2 })
    );
    // A place replaces the one before it.
    assert_eq!(
        UPPER.at_entry(1, 2).at_element(0).position(),
        Some(Position::Element(0))
    );
}

#[test]
fn faults_that_differ_only_in_their_place_differ() {
    assert_ne!(UPPER.at_element(1), UPPER.at_row(1));
    assert_ne!(UPPER.at_element(1), UPPER.at_element(2));
    assert_ne!(UPPER.at_entry(0, 1), UPPER.at_entry(1, 0));
}

#[test]
fn a_fault_can_be_put_on_another_input_and_keeps_its_place() {
    const RENAMED: InputFault = UPPER.at_element(3).with_input(Input::Start);
    assert_eq!(
        RENAMED,
        InputFault::new(Input::Start, Fault::NotFinite).at_element(3)
    );
    for found in [
        UPPER,
        UPPER.at_element(3),
        UPPER.at_row(1),
        UPPER.at_entry(1, 2),
    ] {
        let renamed = found.with_input(Input::Hessian);
        assert_eq!(renamed.input(), Input::Hessian);
        assert_eq!(renamed.fault(), found.fault());
        assert_eq!(renamed.position(), found.position());
    }
}

#[cfg(target_pointer_width = "64")]
#[test]
fn an_index_that_does_not_fit_leaves_the_place_out() {
    let past = u32::MAX as usize + 1;
    let last = u32::MAX as usize;
    assert_eq!(
        UPPER.at_element(last).position(),
        Some(Position::Element(u32::MAX))
    );
    for fault in [
        UPPER.at_element(past),
        UPPER.at_row(past),
        UPPER.at_entry(past, 0),
        UPPER.at_entry(0, past),
        // And does not keep an earlier place.
        UPPER.at_element(1).at_row(past),
    ] {
        assert_eq!(fault.position(), None);
    }
}

#[test]
fn the_error_stays_small_and_copyable() {
    assert!(core::mem::size_of::<SolverError>() <= 16);
    assert!(core::mem::size_of::<InputFault>() <= 12);
}
