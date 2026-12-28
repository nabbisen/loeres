//! Caller-owned typed workspace lifecycle (RFC 005).
//!
//! [`DeviceWorkspace`] is the single lifecycle method, reset-on-entry. The
//! workspaces themselves are in [`solve`](crate::solve): each is built with
//! `filled(value)` and reports its size through `WorkspaceFootprint`.

/// Caller-owned solver workspace lifecycle.
///
/// A device workspace is owned by the caller, passed by unique `&mut`, and safe
/// to discard or immediately reuse after any solver outcome (poison-free reuse,
/// RFC 005 §7). The lifecycle core is a single logical initialization step.
pub trait DeviceWorkspace {
    /// Logically initialize the workspace for a fresh solve entry.
    ///
    /// Overwrite-on-use: this must not require zeroing the whole buffer unless a
    /// specific field must be initialized for correctness.
    fn reset_for_entry(&mut self);
}

#[cfg(test)]
mod tests;
