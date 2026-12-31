//! Bounded execution policy (RFC 005).
//!
//! The caps and tolerances of a solve are [`loeres::BoxConfig`] and
//! [`loeres::ConstrainedConfig`], the same on a device and on a server. What is
//! a device's own is how long a solve may take: [`TimingMode`], an argument of
//! each device solve.

/// Execution timing policy.
///
/// `EarlyExitAllowed` is always available. The `ConstantIteration` variant is
/// gated behind the `constant-iteration` feature, so requesting constant-iteration
/// without that feature fails at compile time (decision M5). `TimingMode` is
/// `#[non_exhaustive]`, so downstream `match`es must include a wildcard arm and
/// stay robust regardless of which features compiled the variant in.
#[non_exhaustive]
#[derive(Copy, Clone, Debug, Eq, PartialEq)]
pub enum TimingMode {
    /// Bounded run that may exit early once converged.
    EarlyExitAllowed,
    /// Fixed iteration counts for timing stability (requires
    /// `constant-iteration`): exactly `max_iterations` iterations and, in the
    /// constrained kernel, exactly `projection_max_sweeps` sweeps in each
    /// (RFC 078 §3.4). Every solve takes as long as the longest one could.
    /// Not a constant-time claim. An error still returns at once, except that
    /// nothing met after a proof of infeasibility is one.
    ///
    /// The caps [`loeres::ConstrainedConfig::new`] sets are bounds on a solve
    /// that exits early, not a plan for this mode: with them, every solve runs
    /// 5,000 iterations of 100,000 sweeps. Set both caps to what the deadline
    /// allows.
    #[cfg(feature = "constant-iteration")]
    #[cfg_attr(docsrs, doc(cfg(feature = "constant-iteration")))]
    ConstantIteration,
}

#[cfg(test)]
mod tests;
