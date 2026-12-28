//! Allocation-free error topology for `loeres` (RFC 003).
//!
//! [`SolverError`] is the canonical, copyable, allocation-free error returned by
//! every fallible core API. It is a [`core::error::Error`], and it and
//! [`InputFault`] print one line each, without allocating: lower case, no final
//! full stop, naming the input and what was wrong with it. A build that formats
//! no error carries none of that text.
//!
//! A variant that rejects input says which input was wrong and how: an
//! [`InputFault`], or, for two sizes that disagree, the input, the extent and
//! both numbers (RFC 082 §3.5).
//!
//! Non-convergence is **not** an error here. A bounded loop that reaches its
//! iteration cap returns `Ok` with `SolveStatus::NotConverged` (RFC 014).

mod display;
mod input;

pub use input::{Extent, Fault, Input, InputFault, Position};

/// Allocation-free, copyable error categories shared across every Loeres crate.
///
/// Marked `#[non_exhaustive]`: downstream `match`es must include a wildcard arm,
/// so future solvers can add categories without a breaking change.
#[non_exhaustive]
#[derive(Copy, Clone, Debug, Eq, PartialEq)]
pub enum SolverError {
    /// Two sizes that had to agree did not.
    DimensionMismatch {
        /// The input that was given with the wrong size.
        input: Input,
        /// Which of its sizes.
        extent: Extent,
        /// What the program's size requires.
        expected: u32,
        /// What was given.
        actual: u32,
    },
    /// A size was itself invalid: zero, too large to hold, or a matrix that had
    /// to be square and is not.
    InvalidDimension(InputFault),
    /// Input violated a declared domain or problem contract.
    InvalidInput(InputFault),
    /// An input was NaN or infinite before the solve began. A value found
    /// non-finite during the loop is [`NumericalDomain`](Self::NumericalDomain).
    NonFiniteInput(InputFault),
    /// The problem is well-formed but unsupported by the selected solver/profile.
    UnsupportedProblemStructure,
    /// The system matrix was singular under the selected solver.
    SingularMatrix,
    /// Conditioning exceeded the solver's declared stability threshold.
    IllConditioned,
    /// An operation would leave the solver's valid numerical domain — division by
    /// zero, square root of a negative, or logarithm of a non-positive value.
    NumericalDomain,
    /// A checked scalar or storage operation overflowed.
    Overflow,
    /// The caller-provided workspace cannot hold the required scratch state.
    WorkspaceTooSmall,
    /// A cluster cancellation token was observed.
    Cancelled,
    /// An optional backend was unavailable.
    BackendUnavailable,
    /// A library invariant was violated — a bug, surfaced as an error rather than
    /// a panic so device callers can fail closed.
    InternalInvariantViolation,
}

// RFC 003 §3.3: a bloated error bloats every `Result<T, SolverError>` return
// path and raises device stack pressure. Keep it small, forever.
const _: () = assert!(core::mem::size_of::<SolverError>() <= 16);

impl SolverError {
    /// True for malformed *caller input* — bad dimensions, or non-finite /
    /// otherwise invalid values supplied to a public entry point.
    #[inline]
    #[must_use]
    pub const fn is_input_error(self) -> bool {
        matches!(
            self,
            Self::DimensionMismatch { .. }
                | Self::InvalidDimension(_)
                | Self::InvalidInput(_)
                | Self::NonFiniteInput(_)
        )
    }

    /// True for numerical failures encountered while solving.
    #[inline]
    #[must_use]
    pub const fn is_numerical_error(self) -> bool {
        matches!(
            self,
            Self::SingularMatrix | Self::IllConditioned | Self::NumericalDomain | Self::Overflow
        )
    }

    /// True for resource / availability failures (workspace, cancellation, backend).
    #[inline]
    #[must_use]
    pub const fn is_resource_error(self) -> bool {
        matches!(
            self,
            Self::WorkspaceTooSmall | Self::Cancelled | Self::BackendUnavailable
        )
    }
}

/// Map an error to a stable, allocation-free `snake_case` identifier.
///
/// Intended for host-side logging and diagnostics. The mapping is part of the
/// public contract and is pinned by tests; renaming a code is a reviewed change.
#[inline]
#[must_use]
pub const fn error_code_to_str(err: SolverError) -> &'static str {
    match err {
        SolverError::DimensionMismatch { .. } => "dimension_mismatch",
        SolverError::InvalidDimension(_) => "invalid_dimension",
        SolverError::InvalidInput(_) => "invalid_input",
        SolverError::NonFiniteInput(_) => "non_finite_input",
        SolverError::UnsupportedProblemStructure => "unsupported_problem_structure",
        SolverError::SingularMatrix => "singular_matrix",
        SolverError::IllConditioned => "ill_conditioned",
        SolverError::NumericalDomain => "numerical_domain",
        SolverError::Overflow => "overflow",
        SolverError::WorkspaceTooSmall => "workspace_too_small",
        SolverError::Cancelled => "cancelled",
        SolverError::BackendUnavailable => "backend_unavailable",
        SolverError::InternalInvariantViolation => "internal_invariant_violation",
    }
}

/// Which RFC 058 S3 refusal case this error represents.
///
/// RFC 047 Property D names two error-shaped cases — "an out-of-scope file"
/// and "an unrepresentable precision" — distinguished here from operational
/// / environmental failures, which are not part of that vocabulary. RFC 058
/// S1 adds two file-level cases that both surface as
/// [`UnsupportedProblemStructure`](SolverError::UnsupportedProblemStructure):
/// both objective forms present, and an asymmetric `Q`, as the command line
/// reports them. The library's own check of `Q` says
/// [`InvalidInput`](SolverError::InvalidInput) (RFC 081 §7).
///
/// Exhaustive by construction (no wildcard arm): adding a variant to
/// `SolverError` without extending this match is a compile error — "no
/// producible refusal goes unnamed" enforced by the compiler, not by a count
/// that can drift. (A non-converged solve and the two cases absent from the
/// design — equality rows, free variables — are not `SolverError` variants at
/// all and so are not covered here; see `conformance/README.md`.)
#[inline]
#[must_use]
pub const fn refusal_vocabulary_case(err: SolverError) -> &'static str {
    match err {
        SolverError::InvalidInput(_) => "an out-of-scope file",
        SolverError::DimensionMismatch { .. } => {
            "an out-of-scope file: a declared shape the data does not match"
        }
        SolverError::InvalidDimension(_) => "an out-of-scope file: an invalid dimension",
        SolverError::UnsupportedProblemStructure => {
            "both objective forms present, or an asymmetric Q, or a problem outside this class"
        }
        SolverError::NonFiniteInput(_) => "an unrepresentable precision",
        SolverError::NumericalDomain => "an unrepresentable precision",
        SolverError::Overflow => "an unrepresentable precision",
        SolverError::SingularMatrix => {
            "an unrepresentable precision: the system matrix is singular"
        }
        SolverError::IllConditioned => {
            "an unrepresentable precision: conditioning exceeds the solver's stability threshold"
        }
        SolverError::WorkspaceTooSmall
        | SolverError::Cancelled
        | SolverError::BackendUnavailable
        | SolverError::InternalInvariantViolation => "operational, not a scope/precision refusal",
    }
}

/// RFC 064 §3.3: which of a front door's three refusal-shaped exit statuses
/// a [`SolverError`] belongs to. `Scope` and `Precision` are RFC 047
/// property D's two error-shaped cases; `Operational` covers the
/// environmental/resource failures outside that vocabulary.
///
/// Lives here, not in `loeres-cli`, because `SolverError` is
/// `#[non_exhaustive]` — exhaustive matching on it is only possible inside
/// the crate that defines it (RFC 058 A5.1 recorded an implementer meeting
/// `E0004` the hard way). A door-side `match` would need a wildcard arm,
/// silently classifying any future variant instead of failing to compile.
#[derive(Copy, Clone, Debug, Eq, PartialEq)]
pub enum RefusalClass {
    /// The file or data presented is out of this project's scope.
    Scope,
    /// The requested precision is unrepresentable.
    Precision,
    /// An environmental or resource failure, not a claim about the input.
    Operational,
}

/// The assignment is RFC 064 §3.3's table, copied variant by variant rather
/// than derived from [`refusal_vocabulary_case`]'s strings: that function
/// returns eight distinct strings, one of them (for
/// `UnsupportedProblemStructure`) naming no group at all, so a mapping read
/// off its prose would misfile exactly the case RFC 058 S1 exists to
/// produce. `UnsupportedProblemStructure` is `Scope` **by decision**.
///
/// Exhaustive, no wildcard arm: adding a `SolverError` variant without
/// deciding its class is a compile error, the same "no producible refusal
/// goes unnamed" guarantee `refusal_vocabulary_case` already gives.
#[inline]
#[must_use]
pub const fn refusal_class(err: SolverError) -> RefusalClass {
    match err {
        SolverError::InvalidInput(_)
        | SolverError::DimensionMismatch { .. }
        | SolverError::InvalidDimension(_)
        | SolverError::UnsupportedProblemStructure => RefusalClass::Scope,
        SolverError::NonFiniteInput(_)
        | SolverError::NumericalDomain
        | SolverError::Overflow
        | SolverError::SingularMatrix
        | SolverError::IllConditioned => RefusalClass::Precision,
        SolverError::WorkspaceTooSmall
        | SolverError::Cancelled
        | SolverError::BackendUnavailable
        | SolverError::InternalInvariantViolation => RefusalClass::Operational,
    }
}

#[cfg(test)]
mod tests;
