//! What an error prints (RFC 082 §3.5): one line, lower case, no final full
//! stop. No allocation and no panic; a build that formats no error carries
//! none of it.

use core::fmt;

use super::{Extent, Fault, Input, InputFault, Position, SolverError};

/// The words for an input. The names are those of the fields.
const fn input_name(input: Input) -> &'static str {
    match input {
        Input::Variables => "number of variables",
        Input::Hessian => "quadratic matrix",
        Input::LinearTerm => "linear term",
        Input::LowerBound => "lower bound",
        Input::UpperBound => "upper bound",
        Input::ConstraintMatrix => "constraint matrix",
        Input::ConstraintRhs => "constraint right-hand side",
        Input::Start => "starting point",
        Input::Point => "point",
        Input::Gradient => "gradient",
        Input::Step => "step",
        Input::MaxIterations => "max_iterations",
        Input::Tolerance => "tolerance",
        Input::MaxObjectiveGap => "max_objective_gap",
        Input::ProjectionMaxSweeps => "projection_max_sweeps",
        Input::ProjectionTolerance => "projection_tolerance",
        Input::Workspace => "workspace",
        Input::ValidationEvidence => "validation evidence",
        Input::Matrix => "matrix",
        Input::Vector => "vector",
        Input::Unspecified => "input",
    }
}

/// The words for the rule that was broken.
const fn fault_words(fault: Fault) -> &'static str {
    match fault {
        Fault::NotFinite => "not a finite number",
        Fault::NotPositive => "must be greater than zero",
        Fault::Negative => "must not be negative",
        Fault::LowerAboveUpper => "above the upper bound",
        Fault::ZeroRow => "every entry of the row is zero",
        Fault::StepTooLarge => {
            "too large, the solve can diverge (at or above 2 divided by the largest diagonal entry)"
        }
        Fault::Unavailable => "not available for this objective",
        Fault::NotRepresentable => "cannot be represented in this number type",
        Fault::NotSquare => "not a square matrix",
        Fault::TooLarge => "too large to hold",
        Fault::OverElementLimit => "over the element limit",
        Fault::DuplicateEntry => "the same entry is given twice",
        Fault::IndexOutOfRange => "index out of range",
        Fault::EvidenceMismatch => "does not match this solve",
        Fault::NotSymmetric => "not symmetric",
        Fault::NotPositiveSemidefinite => "not positive semidefinite",
        Fault::TooLargeToCheck => "too large for the convexity check",
        Fault::Rejected => "rejected, with no further detail",
    }
}

/// The words for which size disagrees.
const fn extent_name(extent: Extent) -> &'static str {
    match extent {
        Extent::Length => "length",
        Extent::Rows => "row count",
        Extent::Columns => "column count",
        Extent::Variables => "variable count",
        Extent::Constraints => "constraint count",
    }
}

/// `<input>: <fault>`, with the place between them where there is one, counted
/// from zero.
impl fmt::Display for InputFault {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(input_name(self.input()))?;
        match self.position() {
            None => {}
            Some(Position::Element(element)) => write!(f, ", element {element}")?,
            Some(Position::Row(row)) => write!(f, ", row {row}")?,
            Some(Position::Entry { row, column }) => write!(f, ", row {row}, column {column}")?,
        }
        f.write_str(": ")?;
        // A matrix or vector with no name is refused as not positive for a size
        // of it, which the words for the fault alone would not say.
        if matches!(
            (self.input(), self.fault()),
            (Input::Matrix | Input::Vector, Fault::NotPositive)
        ) {
            f.write_str("a size ")?;
        }
        f.write_str(fault_words(self.fault()))
    }
}

impl fmt::Display for SolverError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let line = match self {
            Self::DimensionMismatch {
                input,
                extent,
                expected,
                actual,
            } => {
                return write!(
                    f,
                    "{}: {} is {actual}, where {expected} is required",
                    input_name(*input),
                    extent_name(*extent),
                );
            }
            Self::InvalidDimension(fault)
            | Self::InvalidInput(fault)
            | Self::NonFiniteInput(fault) => return fault.fmt(f),
            Self::UnsupportedProblemStructure => "this problem's structure is not supported",
            Self::SingularMatrix => "the matrix is singular",
            Self::IllConditioned => "the problem is too badly conditioned for this solver",
            Self::NumericalDomain => "the computation produced a value the solver cannot use",
            Self::Overflow => "a value does not fit the number type",
            Self::WorkspaceTooSmall => "the workspace is too small",
            Self::Cancelled => "the solve was cancelled",
            Self::BackendUnavailable => "a required backend is not available",
            Self::InternalInvariantViolation => "internal error in the library; please report it",
        };
        f.write_str(line)
    }
}

impl core::error::Error for SolverError {}

#[cfg(test)]
mod tests;
