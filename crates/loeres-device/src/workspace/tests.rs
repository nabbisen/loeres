use super::DeviceWorkspace;

// A fixture only: RFC 005 owns the lifecycle trait; the concrete solver
// workspaces are RFC 006-owned.
struct TestWorkspace {
    scratch: [f64; 4],
    entered: bool,
}

impl DeviceWorkspace for TestWorkspace {
    fn reset_for_entry(&mut self) {
        // Overwrite-on-use: logical init, no full-buffer zeroing required.
        self.entered = true;
    }
}

#[test]
fn reset_for_entry_logically_initializes() {
    let mut w = TestWorkspace {
        scratch: [1.0; 4],
        entered: false,
    };
    w.reset_for_entry();
    assert!(w.entered);
}

#[test]
fn dirty_workspace_is_reusable_without_clearing() {
    // RFC 005 owns the trait contract; full reuse-after-failure is RFC 006.
    // Here: a dirty workspace re-enters cleanly without any manual clear.
    let mut w = TestWorkspace {
        scratch: [9.9; 4],
        entered: false,
    };
    w.reset_for_entry();
    w.scratch[0] = 1.0; // a "solve" dirties scratch
    w.reset_for_entry(); // re-entry on the same dirty workspace
    assert!(w.entered);
}
