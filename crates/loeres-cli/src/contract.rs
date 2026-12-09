//! The door's own contract values (RFC 047 §3.1, RFC 064 I6 item 3): the
//! `[problem]` grammar, the `[config]` defaults, and the six exit statuses.
//! `xtask`'s `doc-currency` gate asserts the book against these, rather than
//! against a resemblance of them -- the reason this module is public while
//! `cli`, `read` and `solve` are not (0.29.0 item A). Exactly these eleven;
//! nothing is re-exported here for convenience.

pub use crate::read::{
    DEFAULT_MAX_ITERATIONS, DEFAULT_PROJECTION_MAX_SWEEPS, DEFAULT_PROJECTION_TOLERANCE,
    DEFAULT_TOLERANCE, PROBLEM_KEYS,
};
pub use crate::solve::{
    EXIT_FILE_NOT_FOUND, EXIT_NOT_CONVERGED, EXIT_OPERATIONAL, EXIT_PRECISION, EXIT_SCOPE,
    EXIT_SOLVED,
};
