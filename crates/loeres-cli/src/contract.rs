//! The door's own contract values (RFC 047 §3.1, RFC 064 I6 item 3): the
//! `[problem]` grammar, the `[config]` defaults, the two size limits, and the
//! six exit statuses.
//! `xtask`'s `doc-currency` gate asserts the book against these, rather than
//! against a resemblance of them -- the reason this module is public while
//! `cli`, `read` and `solve` are not (0.29.0 item A). Exactly these
//! thirty-six; nothing is re-exported here for convenience.

pub use crate::cli::PROBLEM_STATEMENT;
pub use crate::read::{
    CONFIG_KEYS, DEFAULT_MAX_ITERATIONS, DEFAULT_PROJECTION_MAX_SWEEPS,
    DEFAULT_PROJECTION_TOLERANCE, DEFAULT_TOLERANCE, MAX_PROBLEM_FILE_BYTES, MAX_VARIABLES,
    PROBLEM_KEYS,
};
pub use crate::solve::{
    ALL_ZERO_OBJECTIVE_DETAIL, ASYMMETRIC_QUADRATIC_DETAIL, CROSSED_BOUNDS_DETAIL,
    DERIVED_CONSTRAINT_ROW_OVERFLOW_DETAIL, DERIVED_CONSTRAINT_ROW_UNDERFLOW_DETAIL,
    DERIVED_CURVATURE_OVERFLOW_DETAIL, DERIVED_STEP_OVERFLOW_DETAIL, DIVERGENT_STEP_SCALE_DETAIL,
    EXIT_FILE_NOT_FOUND, EXIT_NOT_CONVERGED, EXIT_OPERATIONAL, EXIT_PRECISION, EXIT_SCOPE,
    EXIT_SOLVED, NON_FINITE_ENTRY_DETAIL, NON_POSITIVE_PROJECTION_TOLERANCE_DETAIL,
    NON_POSITIVE_STEP_SCALE_DETAIL, NON_POSITIVE_TOLERANCE_DETAIL,
    NOT_POSITIVE_SEMIDEFINITE_DETAIL, NUMERICAL_DOMAIN_DETAIL, SUGAR_DERIVATION_OVERFLOW_DETAIL,
    UNEXPLAINED_ERROR_DETAIL, ZERO_CONSTRAINT_ROW_DETAIL, ZERO_MAX_ITERATIONS_DETAIL,
    ZERO_PROJECTION_MAX_SWEEPS_DETAIL, ZERO_VARIABLES_DETAIL,
};

/// The traits the door chapter's §7, *"If you outgrow this door,"* names as
/// what a reader gets by moving from the `[problem]` TOML to the Rust path
/// (RFC 065 §3; moved here by RFC 066 S2 because `xtask` cannot read a
/// crate's own `tests/` directory to compare against the literal it replaces,
/// `TRAITS_SECTION_7_MUST_NAME`). Checked in both directions: the compiler
/// direction stays in `tests/door_chapter.rs`'s own `where`-bound function,
/// now bounding exactly these traits' namesakes; the chapter direction moved
/// to `doc-currency`, which scans §7 for `loeres::`-prefixed identifiers and
/// compares the set against this constant.
pub const DOOR_EXIT_TRAITS: &[&str] = &[
    "QuadraticObjective",
    "BoxBounds",
    "LinearInequalities",
    "QuadraticProgram",
];
