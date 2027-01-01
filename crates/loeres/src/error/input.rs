//! What an input error says: which input, what it broke, and where (RFC 082
//! §3.5).
//!
//! Plain `Copy` data with no strings and no allocation, so that
//! [`SolverError`](super::SolverError) stays at most 16 bytes.

/// Which input of the caller's an error is about.
///
/// A kernel names the part of the problem. A backend or a view cannot know
/// what its storage is used for, and says [`Matrix`](Self::Matrix) or
/// [`Vector`](Self::Vector).
#[non_exhaustive]
#[derive(Copy, Clone, Debug, Eq, PartialEq)]
pub enum Input {
    /// The number of variables of the program.
    Variables,
    /// The quadratic matrix `Q`.
    Hessian,
    /// The linear term `c`.
    LinearTerm,
    /// The lower bound of the box.
    LowerBound,
    /// The upper bound of the box.
    UpperBound,
    /// The constraint matrix `A`.
    ConstraintMatrix,
    /// The constraint right-hand side `b`.
    ConstraintRhs,
    /// The starting point of a solve.
    Start,
    /// A point handed to a gradient directly.
    Point,
    /// The buffer a gradient is written into, or the gradient itself.
    Gradient,
    /// The step (`step_scale`).
    Step,
    /// The config field `max_iterations`.
    MaxIterations,
    /// The config field `tolerance`.
    Tolerance,
    /// The config field `projection_max_sweeps`.
    ProjectionMaxSweeps,
    /// The config field `projection_tolerance`.
    ProjectionTolerance,
    /// The config field `max_objective_gap`.
    MaxObjectiveGap,
    /// The workspace.
    Workspace,
    /// Cached or supplied validation evidence.
    ValidationEvidence,
    /// A matrix whose role is not known.
    Matrix,
    /// A vector whose role is not known.
    Vector,
    /// An input that nothing names more closely.
    Unspecified,
}

/// The rule an input broke.
#[non_exhaustive]
#[derive(Copy, Clone, Debug, Eq, PartialEq)]
pub enum Fault {
    /// Not a finite number.
    NotFinite,
    /// Must be greater than zero. On [`Input::Matrix`] and [`Input::Vector`]
    /// it is about a size of the matrix or vector, not about its entries.
    NotPositive,
    /// Must not be negative.
    Negative,
    /// A lower bound above the upper bound.
    LowerAboveUpper,
    /// Every entry of a row is zero.
    ZeroRow,
    /// A step at which the solve can diverge: at or above 2 divided by the
    /// largest diagonal entry of `Q`.
    StepTooLarge,
    /// The objective gives no steps for
    /// [`Step::PerVariable`](crate::Step::PerVariable).
    Unavailable,
    /// A value a solve needs cannot be held in the number type: it comes out
    /// zero, not finite or out of range.
    NotRepresentable,
    /// Not a square matrix.
    NotSquare,
    /// Too large to hold.
    TooLarge,
    /// Over a caller's element limit.
    OverElementLimit,
    /// The same entry is given twice.
    DuplicateEntry,
    /// An index past the end.
    IndexOutOfRange,
    /// Validation evidence that does not match this solve.
    EvidenceMismatch,
    /// An entry that does not equal its mirror across the diagonal.
    NotSymmetric,
    /// A matrix that is not positive semidefinite.
    NotPositiveSemidefinite,
    /// More variables than a solve checks for convexity, unless the caller
    /// vouches for the matrix.
    TooLargeToCheck,
    /// Rejected, with no further detail.
    Rejected,
}

/// Which size of an input disagrees, in
/// [`SolverError::DimensionMismatch`](super::SolverError::DimensionMismatch).
#[non_exhaustive]
#[derive(Copy, Clone, Debug, Eq, PartialEq)]
pub enum Extent {
    /// The length of a vector or a backing slice.
    Length,
    /// The number of rows of a matrix.
    Rows,
    /// The number of columns of a matrix.
    Columns,
    /// The number of variables something was built for.
    Variables,
    /// The number of constraints something was built for.
    Constraints,
}

/// Where in an input a fault is. **All indices count from zero.**
#[non_exhaustive]
#[derive(Copy, Clone, Debug, Eq, PartialEq)]
pub enum Position {
    /// An element of a vector.
    Element(u32),
    /// A row of a matrix.
    Row(u32),
    /// An entry of a matrix.
    Entry {
        /// The row.
        row: u32,
        /// The column.
        column: u32,
    },
}

/// Which variant of [`Position`] the two words of an [`InputFault`] hold. An
/// `Option<Position>` in their place would make the error 20 bytes.
#[derive(Copy, Clone, Eq, PartialEq)]
enum Tag {
    None,
    Element,
    Row,
    Entry,
}

/// Which input was wrong, what rule it broke, and where.
///
/// The variants of [`SolverError`](super::SolverError) that reject input carry
/// one. It has a public constructor, for backends and for a problem's own
/// checks:
///
/// ```
/// use loeres::{Fault, Input, InputFault, Position, SolverError};
///
/// let fault = InputFault::new(Input::UpperBound, Fault::NotFinite).at_element(3);
/// let error = SolverError::NonFiniteInput(fault);
/// assert_eq!(fault.position(), Some(Position::Element(3)));
/// assert!(error.is_input_error());
/// ```
#[non_exhaustive]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct InputFault {
    input: Input,
    fault: Fault,
    tag: Tag,
    first: u32,
    second: u32,
}

/// `index` as the `u32` a position holds, or `None`: nothing is truncated.
const fn narrow(index: usize) -> Option<u32> {
    if index as u64 <= u32::MAX as u64 {
        Some(index as u32)
    } else {
        None
    }
}

impl InputFault {
    /// A fault of `input` with no position.
    #[inline]
    #[must_use]
    pub const fn new(input: Input, fault: Fault) -> Self {
        Self {
            input,
            fault,
            tag: Tag::None,
            first: 0,
            second: 0,
        }
    }

    const fn placed(self, tag: Tag, first: u32, second: u32) -> Self {
        Self {
            input: self.input,
            fault: self.fault,
            tag,
            first,
            second,
        }
    }

    /// The same fault at element `index`, counted from zero. An index that
    /// does not fit `u32` leaves the position out.
    #[inline]
    #[must_use]
    pub const fn at_element(self, index: usize) -> Self {
        match narrow(index) {
            Some(index) => self.placed(Tag::Element, index, 0),
            None => self.placed(Tag::None, 0, 0),
        }
    }

    /// The same fault at row `row`, counted from zero. A row that does not fit
    /// `u32` leaves the position out.
    #[inline]
    #[must_use]
    pub const fn at_row(self, row: usize) -> Self {
        match narrow(row) {
            Some(row) => self.placed(Tag::Row, row, 0),
            None => self.placed(Tag::None, 0, 0),
        }
    }

    /// The same fault at entry (`row`, `column`), counted from zero. If either
    /// does not fit `u32`, the position is left out.
    #[inline]
    #[must_use]
    pub const fn at_entry(self, row: usize, column: usize) -> Self {
        match (narrow(row), narrow(column)) {
            (Some(row), Some(column)) => self.placed(Tag::Entry, row, column),
            _ => self.placed(Tag::None, 0, 0),
        }
    }

    /// The same fault at the same place, on `input`: for a caller that knows
    /// what a value is for, where the refusal says only [`Input::Matrix`] or
    /// [`Input::Vector`].
    #[inline]
    #[must_use]
    pub const fn with_input(self, input: Input) -> Self {
        Self { input, ..self }
    }

    /// Which input.
    #[inline]
    #[must_use]
    pub const fn input(&self) -> Input {
        self.input
    }

    /// What rule it broke.
    #[inline]
    #[must_use]
    pub const fn fault(&self) -> Fault {
        self.fault
    }

    /// Where, if the fault has a place.
    #[inline]
    #[must_use]
    pub const fn position(&self) -> Option<Position> {
        match self.tag {
            Tag::None => None,
            Tag::Element => Some(Position::Element(self.first)),
            Tag::Row => Some(Position::Row(self.first)),
            Tag::Entry => Some(Position::Entry {
                row: self.first,
                column: self.second,
            }),
        }
    }
}

impl core::fmt::Debug for InputFault {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct("InputFault")
            .field("input", &self.input)
            .field("fault", &self.fault)
            .field("position", &self.position())
            .finish()
    }
}

#[cfg(test)]
mod tests;
