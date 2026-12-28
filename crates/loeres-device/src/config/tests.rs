use super::TimingMode;

#[test]
fn timing_mode_early_exit_is_copy_eq() {
    let m = TimingMode::EarlyExitAllowed;
    assert_eq!(m, TimingMode::EarlyExitAllowed);
}

#[cfg(feature = "constant-iteration")]
#[test]
fn constant_iteration_available_under_feature() {
    assert_ne!(TimingMode::ConstantIteration, TimingMode::EarlyExitAllowed);
}
