//! Matrix access traits and the core borrowed row-major matrix views.
//!
//! Layout-agnostic fallible access ([`MatrixAccess`] / [`MatrixAccessMut`]), an
//! optional contiguous row-major fast path ([`ContiguousMatrixAccess`]), and
//! slice-backed reference views ([`MatrixView`] / [`MatrixViewMut`]). The views
//! are **simple contiguous row-major** only; column-major, strided, and
//! sub-matrix views are deferred to the backends (RFC 004 / 007). RFC 002 §3.4,
//! §3.6, §3.8.

#[cfg(feature = "fixed-point-hooks")]
mod psd_fixed;
#[cfg(feature = "fixed-point-hooks")]
pub use psd_fixed::require_positive_semidefinite_fixed;

use super::mismatch;
use crate::dimension::{Dim2, DimensionKind};
use crate::error::{Extent, Fault, Input, InputFault, SolverError};
use crate::scalar::{BaseScalar, FloatScalar};

/// Read access to a two-dimensional array of scalars, independent of layout.
///
/// A conforming backend may be row-major, column-major, strided, block, or
/// sparse; callers must not infer layout from conformance. Element access is
/// fallible.
pub trait MatrixAccess {
    /// The element type, constrained to the base scalar capability tier.
    type Scalar: BaseScalar;

    /// The shape as a row/column pair.
    fn dims(&self) -> Dim2;

    /// Whether the shape is known at compile time or at run time.
    fn dimension_kind(&self) -> DimensionKind;

    /// The element at `(row, col)`, or [`SolverError::DimensionMismatch`] if the
    /// coordinate is out of range. Bounds are checked row first, then column: the
    /// payload's `extent` is `Rows` or `Columns`, `expected` the number of them
    /// and `actual` the coordinate.
    fn get(&self, row: usize, col: usize) -> Result<Self::Scalar, SolverError>;
}

/// Mutable element access over a [`MatrixAccess`] array.
pub trait MatrixAccessMut: MatrixAccess {
    /// Write `value` at `(row, col)`, under the same bounds contract as
    /// [`MatrixAccess::get`].
    fn set(&mut self, row: usize, col: usize, value: Self::Scalar) -> Result<(), SolverError>;
}

/// Optional fast path: dense matrix storage with a row-major contiguous backing
/// (length `rows * cols`), for kernels such as a Hessian mat-vec.
pub trait ContiguousMatrixAccess: MatrixAccess {
    /// The row-major contiguous backing of length `rows * cols`, or `None` if
    /// storage is not row-major contiguous.
    fn as_row_major(&self) -> Option<&[Self::Scalar]>;
}

/// A matrix that had to be square and is not.
const NOT_SQUARE: SolverError =
    SolverError::InvalidDimension(InputFault::new(Input::Matrix, Fault::NotSquare));

/// A declared shape whose element count does not fit `usize`.
const TOO_LARGE: SolverError =
    SolverError::InvalidDimension(InputFault::new(Input::Matrix, Fault::TooLarge));

/// Validate a row-major backing for the declared shape (RFC 002 §3.6, A1).
///
/// `rows * cols` is computed with overflow checking; an overflow is an invalid
/// declared shape. The slice length must equal that product **exactly** — both
/// undersized and oversized slices are rejected, so a wrong-size backing fails
/// at construction rather than silently becoming a prefix window.
#[inline]
fn validate_row_major(len: usize, rows: usize, cols: usize) -> Result<(), SolverError> {
    let required = rows.checked_mul(cols).ok_or(TOO_LARGE)?;
    if len != required {
        return Err(mismatch(Input::Matrix, Extent::Length, required, len));
    }
    Ok(())
}

/// Compute the row-major offset for `(row, col)`, applying the §3.4/§5.1 bounds
/// contract (row then column) and checked arithmetic.
///
/// Out-of-range coordinates return [`SolverError::DimensionMismatch`]. Arithmetic
/// overflow cannot occur for a view whose construction invariant holds
/// (`rows * cols` did not overflow and `row < rows`, `col < cols`), so it is
/// surfaced as [`SolverError::InternalInvariantViolation`] — a library bug,
/// failed closed rather than panicked.
#[inline]
fn checked_offset(row: usize, col: usize, rows: usize, cols: usize) -> Result<usize, SolverError> {
    if row >= rows {
        return Err(mismatch(Input::Matrix, Extent::Rows, rows, row));
    }
    if col >= cols {
        return Err(mismatch(Input::Matrix, Extent::Columns, cols, col));
    }
    row.checked_mul(cols)
        .and_then(|base| base.checked_add(col))
        .ok_or(SolverError::InternalInvariantViolation)
}

/// Refuse an asymmetric `Q` (RFC 058 S2). `O(n²)`, allocation-free, exact
/// equality (the mechanical errors this exists to catch — a transposition
/// typo, a row/column mix-up — produce an exact mismatch, not a near one).
///
/// Opt-in: nothing calls this automatically. A caller who does not call it
/// sees no change — in particular it never runs inside a solve loop.
///
/// # Errors
/// [`SolverError::InvalidDimension`] if `m` is not square.
/// [`SolverError::UnsupportedProblemStructure`] if `m[i][j] != m[j][i]` for
/// some `i != j` — an asymmetric matrix is not a problem in the class this
/// checks for (RFC 058 §4.3).
pub fn require_symmetric<M: MatrixAccess>(m: &M) -> Result<(), SolverError> {
    let dims = m.dims();
    let (rows, cols) = (dims.rows, dims.cols);
    if rows != cols {
        return Err(NOT_SQUARE);
    }
    for i in 0..rows {
        for j in (i + 1)..cols {
            if m.get(i, j)? != m.get(j, i)? {
                return Err(SolverError::UnsupportedProblemStructure);
            }
        }
    }
    Ok(())
}

/// `a[i * n + j]`, or [`SolverError::InternalInvariantViolation`] if a prior
/// invariant [`require_positive_semidefinite`] maintains (every index it
/// forms here is `< n`) did not hold — a library bug, failed closed rather
/// than panicked, exactly as `checked_offset` does for [`MatrixView`].
#[inline]
fn flat_get<S: BaseScalar>(a: &[S], i: usize, j: usize, n: usize) -> Result<S, SolverError> {
    a.get(i * n + j)
        .copied()
        .ok_or(SolverError::InternalInvariantViolation)
}

/// Write `value` at `a[i * n + j]`, under the same invariant as [`flat_get`].
#[inline]
fn flat_set<S: BaseScalar>(
    a: &mut [S],
    i: usize,
    j: usize,
    n: usize,
    value: S,
) -> Result<(), SolverError> {
    match a.get_mut(i * n + j) {
        Some(slot) => {
            *slot = value;
            Ok(())
        }
        None => Err(SolverError::InternalInvariantViolation),
    }
}

/// Multiply `a` by the power of two that brings its largest magnitude into
/// `[1, 2)` (RFC 078 §3.1). An all-zero `a` is left as it is.
///
/// Exact for every element that stays in range. One that underflows is below
/// the largest by more than the type's whole exponent range, far under any
/// tolerance the check applies. Every element must be finite.
fn scale_to_unit<S: FloatScalar>(a: &mut [S]) -> Result<(), SolverError> {
    let mut largest = a.iter().fold(S::zero(), |largest, v| largest.max(v.abs()));
    if largest.is_zero() {
        return Ok(());
    }
    let one = S::one();
    let two = one.add(one);
    let step = if largest < one {
        two
    } else {
        one.checked_div(two)?
    };
    let multiply = |a: &mut [S], factor: S| {
        for value in a.iter_mut() {
            *value = value.mul(factor);
        }
    };
    let mut factor = one;
    while largest < one || largest >= two {
        largest = largest.mul(step);
        let next = factor.mul(step);
        if next.is_finite() {
            factor = next;
        } else {
            // The whole factor does not fit the type: apply it in parts.
            multiply(a, factor);
            factor = step;
        }
    }
    multiply(a, factor);
    Ok(())
}

/// Refuse an indefinite `Q` and accept a positive semidefinite one, possibly
/// **singular** (RFC 061 S1) — the other half of §2.2's precondition
/// [`require_symmetric`] does not check. `O(n³)` time, `LDLᵗ` with symmetric
/// diagonal pivoting, over a caller-provided `n*n` scratch workspace —
/// `O(n²)` space.
///
/// **Pivoting is required, not an optimization**: RFC 061 Amendment 2 A2.3
/// measured unpivoted `LDLᵗ` leaving pivots 5× to 107× further negative than
/// pivoted on singular matrices. Pivot on the largest remaining diagonal
/// magnitude, swapping rows and columns **physically** in the workspace — a
/// permutation array would need `usize` slots a `&mut [S]` cannot hold, and
/// is unneeded because this returns a verdict, not a factor (Amendment 2
/// A2.4). `n*n`, not more: this is the one place this check costs a caller
/// something (RFC 061 §10.1).
///
/// **Symmetry is a precondition of this check, not re-checked by it.**
/// [`require_symmetric`] exists for that; `LDLᵗ` over an asymmetric matrix is
/// meaningless. Two checks, two names.
///
/// A pivot `d` is accepted iff `d ≥ -(n · S::epsilon() · maxᵢ|Qᵢᵢ|)` (RFC 061
/// Amendment 2 A2.2): scaled by `n` because round-off growth with dimension
/// would otherwise refuse the singular-but-PSD class this check exists to
/// accept (an unscaled tolerance refused a real 10×10 rank-7 singular PSD
/// matrix), and scaled by `maxᵢ|Qᵢᵢ|` so the verdict is invariant to the
/// units `Q` is written in.
///
/// **A near-zero pivot needs its row checked, not just skipped.** For a
/// positive semidefinite matrix, a zero diagonal entry forces its entire row
/// to zero (the `2×2` principal-minor determinant `aₖₖaᵢᵢ - aₖᵢ² ≥ 0`
/// collapses to `-aₖᵢ² ≥ 0` when `aₖₖ = 0`, which holds only at `aₖᵢ = 0`).
/// A pivot within the tolerance band above — including a pivot that is
/// exactly zero, or one landed on only by floating-point cancellation from
/// an earlier step — is treated as "nothing left to eliminate" **only**
/// after every remaining entry `aₖⱼ` in its row passes the same Cauchy–
/// Schwarz-derived bound (`aₖⱼ² ≤ tolerance · maxᵢ|Qᵢᵢ|`, chosen to avoid a
/// square root, which this tier's bound does not provide): large enough to
/// pass is proof the matrix was never semidefinite at this tolerance, small
/// enough is exactly the rounding residue a genuinely singular PSD matrix
/// leaves behind (RFC 061 Amendment 2 A2.6 found this the hard way — a
/// construction treating "the numerator happens to be exactly zero" as the
/// only safe skip condition wrongly refused real rank-deficient matrices
/// whose residue rounded to a nonzero float). Otherwise, dividing by a pivot
/// already known to be safely nonzero is unconditional.
///
/// **This row bound has a limit, measured and accepted, not an oversight**
/// (RFC 061 Amendment 3 A3.2): because it inherits a square root, it admits
/// indefiniteness of order `√(n·ε)·maxᵢ|Qᵢᵢ|` — not the tighter `n·ε·maxᵢ|Qᵢᵢ|`
/// the pivot tolerance above gives — when **two or more diagonals vanish
/// together**. A sharper bound against the companion diagonal `aⱼⱼ` instead
/// of `maxᵢ|Qᵢᵢ|` was measured rather than assumed and is worse: 0 false
/// accepts either way on 1000 random indefinite matrices, but the sharper
/// bound false-refuses 215 of 1000 random singular PSD matrices against this
/// one's 0 — the same mistake A2.2 avoided by measuring first. RFC 047
/// §2.2's mandatory `lo ≤ x ≤ hi` keeps the feasible set compact, so a
/// residue of that order cannot produce unbounded descent.
///
/// Opt-in: nothing calls this automatically, and it never runs inside a
/// solve loop, exactly as [`require_symmetric`] does not.
///
/// **The size of the units `Q` is written in does not decide the verdict**
/// (RFC 078 §3.1). The workspace copy is first multiplied by the power of two
/// that brings its largest magnitude into `[1, 2)`, so no product inside the
/// factorization underflows or overflows because of the units alone.
/// Multiplying `Q` by a power of two leaves the verdict unchanged, if no element
/// is rounded by doing so. Another change of units rounds the elements, which
/// can matter for a matrix at the edge of the tolerance.
///
/// **It takes a floating-point scalar only** (RFC 077 §4.4). The tolerance
/// scales `epsilon` by the matrix's magnitude, and a fixed-point step does not
/// scale. For `Q32` use `require_positive_semidefinite_fixed`, behind the
/// `fixed-point-hooks` feature.
#[cfg_attr(
    feature = "fixed-point-hooks",
    doc = r"
```
use loeres::{MatrixView, require_positive_semidefinite_fixed, scalar::Q32};
let q = [Q32::<16>::from_raw(1 << 16)];
let q = MatrixView::from_row_major(&q, 1, 1)?;
assert_eq!(require_positive_semidefinite_fixed(&q, &mut [0.0; 1]), Ok(()));
# Ok::<(), loeres::SolverError>(())
```

```compile_fail
use loeres::{MatrixView, require_positive_semidefinite, scalar::Q32};
let q = [Q32::<16>::from_raw(1 << 16)];
let q = MatrixView::from_row_major(&q, 1, 1)?;
let mut workspace = [Q32::<16>::from_raw(0); 1];
let _ = require_positive_semidefinite(&q, &mut workspace);
# Ok::<(), loeres::SolverError>(())
```"
)]
///
/// # Errors
/// [`SolverError::InvalidDimension`] if `m` is not square.
/// [`SolverError::WorkspaceTooSmall`] if `workspace.len() < n*n`.
/// [`SolverError::NonFiniteInput`] if an element is NaN or infinite.
/// [`SolverError::UnsupportedProblemStructure`] if a pivot is negative beyond
/// the tolerance above, a near-zero pivot's row fails the bound above, or a
/// pivot or an updated entry is not finite —
/// an indefinite matrix is not a problem in the class this checks for, the
/// same variant [`require_symmetric`] uses for "not a problem in the class
/// this checks for" (RFC 058 §4.3's convention: prefer an existing variant
/// over a new one).
///
/// A finite matrix is never answered with [`SolverError::Overflow`]: a
/// semidefinite matrix cannot overflow the factorization after scaling, so an
/// overflow is part of the verdict (RFC 078 Amendment 1).
pub fn require_positive_semidefinite<M, S>(m: &M, workspace: &mut [S]) -> Result<(), SolverError>
where
    M: MatrixAccess<Scalar = S>,
    S: FloatScalar,
{
    let dims = m.dims();
    let (rows, cols) = (dims.rows, dims.cols);
    if rows != cols {
        return Err(NOT_SQUARE);
    }
    let n = rows;
    let required = n.checked_mul(n).ok_or(TOO_LARGE)?;
    if workspace.len() < required {
        return Err(SolverError::WorkspaceTooSmall);
    }
    let a = &mut workspace[..required];
    for i in 0..n {
        for j in 0..n {
            let value = m.get(i, j)?;
            if !value.is_finite() {
                let fault = InputFault::new(Input::Matrix, Fault::NotFinite).at_entry(i, j);
                return Err(SolverError::NonFiniteInput(fault));
            }
            flat_set(a, i, j, n, value)?;
        }
    }
    scale_to_unit(a)?;

    let mut max_diag = S::zero();
    for i in 0..n {
        let d = flat_get(a, i, i, n)?.abs();
        if d > max_diag {
            max_diag = d;
        }
    }
    // `n * S::epsilon()`, by repeated addition — `BaseScalar` has no
    // integer-literal constructor beyond `zero`/`one`.
    let mut n_epsilon = S::zero();
    for _ in 0..n {
        n_epsilon = n_epsilon.add(S::epsilon());
    }
    let tolerance = n_epsilon.mul(max_diag);
    let refuse_below = tolerance.neg();

    for k in 0..n {
        // Pivot: the largest remaining diagonal magnitude (Amendment 2
        // A2.3). Ties keep the lowest index.
        let mut pivot_row = k;
        let mut pivot_mag = flat_get(a, k, k, n)?.abs();
        for i in (k + 1)..n {
            let mag = flat_get(a, i, i, n)?.abs();
            if mag > pivot_mag {
                pivot_mag = mag;
                pivot_row = i;
            }
        }
        if pivot_row != k {
            // Swap rows `k`/`pivot_row`, then columns `k`/`pivot_row` — a
            // symmetric permutation, physically in the workspace (A2.4): no
            // permutation array is built or returned.
            for j in 0..n {
                let (lhs, rhs) = (flat_get(a, k, j, n)?, flat_get(a, pivot_row, j, n)?);
                flat_set(a, k, j, n, rhs)?;
                flat_set(a, pivot_row, j, n, lhs)?;
            }
            for i in 0..n {
                let (lhs, rhs) = (flat_get(a, i, k, n)?, flat_get(a, i, pivot_row, n)?);
                flat_set(a, i, k, n, rhs)?;
                flat_set(a, i, pivot_row, n, lhs)?;
            }
        }

        let d = flat_get(a, k, k, n)?;
        if !d.is_finite() || d < refuse_below {
            return Err(SolverError::UnsupportedProblemStructure);
        }

        if d.abs() <= tolerance {
            // See the function doc: a pivot this close to zero cannot be
            // safely divided by. Accept it as "nothing left to eliminate"
            // only once every remaining entry in its row is small enough
            // that a genuinely semidefinite matrix could have left it there
            // as rounding residue.
            let bound = tolerance.mul(max_diag);
            for j in (k + 1)..n {
                let entry = flat_get(a, k, j, n)?;
                if entry.mul(entry) > bound {
                    return Err(SolverError::UnsupportedProblemStructure);
                }
            }
            continue;
        }

        for i in (k + 1)..n {
            let numerator = flat_get(a, i, k, n)?;
            // `d` is not zero here, so the one failure is a quotient past
            // the range.
            let l = numerator
                .checked_div(d)
                .map_err(|_| SolverError::UnsupportedProblemStructure)?;
            for j in (k + 1)..n {
                let pivot_row_entry = flat_get(a, k, j, n)?;
                let current = flat_get(a, i, j, n)?;
                let updated = current.sub(l.mul(pivot_row_entry));
                if !updated.is_finite() {
                    return Err(SolverError::UnsupportedProblemStructure);
                }
                flat_set(a, i, j, n, updated)?;
            }
        }
    }
    Ok(())
}

/// A read-only, contiguous row-major matrix view borrowing a slice.
///
/// Element `(row, col)` maps to `data[row * cols + col]`. Reports
/// [`DimensionKind::Dynamic`].
#[derive(Copy, Clone, Debug)]
pub struct MatrixView<'a, S: BaseScalar> {
    data: &'a [S],
    rows: usize,
    cols: usize,
}

impl<'a, S: BaseScalar> MatrixView<'a, S> {
    /// Borrow `data` as a `rows`×`cols` row-major matrix view.
    ///
    /// The slice length must equal `rows * cols` exactly (overflow-checked);
    /// see ADR-020. To view a prefix of a larger buffer, pass
    /// `&data[..rows * cols]` explicitly.
    #[inline]
    pub fn from_row_major(data: &'a [S], rows: usize, cols: usize) -> Result<Self, SolverError> {
        validate_row_major(data.len(), rows, cols)?;
        Ok(Self { data, rows, cols })
    }
}

impl<S: BaseScalar> MatrixAccess for MatrixView<'_, S> {
    type Scalar = S;

    #[inline]
    fn dims(&self) -> Dim2 {
        Dim2::new(self.rows, self.cols)
    }

    #[inline]
    fn dimension_kind(&self) -> DimensionKind {
        DimensionKind::Dynamic
    }

    #[inline]
    fn get(&self, row: usize, col: usize) -> Result<S, SolverError> {
        let offset = checked_offset(row, col, self.rows, self.cols)?;
        match self.data.get(offset) {
            Some(&value) => Ok(value),
            None => Err(SolverError::InternalInvariantViolation),
        }
    }
}

impl<S: BaseScalar> ContiguousMatrixAccess for MatrixView<'_, S> {
    #[inline]
    fn as_row_major(&self) -> Option<&[S]> {
        Some(self.data)
    }
}

/// A mutable, contiguous row-major matrix view borrowing a slice.
///
/// Contiguous and therefore injective: every `(row, col)` maps to a distinct
/// element, so [`set`](MatrixAccessMut::set) cannot alias. Overlapping or
/// broadcast mutable layouts are not part of the core baseline (RFC 002 §4.5).
#[derive(Debug)]
pub struct MatrixViewMut<'a, S: BaseScalar> {
    data: &'a mut [S],
    rows: usize,
    cols: usize,
}

impl<'a, S: BaseScalar> MatrixViewMut<'a, S> {
    /// Borrow `data` as a `rows`×`cols` row-major mutable matrix view, under the
    /// same exact-size validation as [`MatrixView::from_row_major`].
    #[inline]
    pub fn from_row_major_mut(
        data: &'a mut [S],
        rows: usize,
        cols: usize,
    ) -> Result<Self, SolverError> {
        validate_row_major(data.len(), rows, cols)?;
        Ok(Self { data, rows, cols })
    }
}

impl<S: BaseScalar> MatrixAccess for MatrixViewMut<'_, S> {
    type Scalar = S;

    #[inline]
    fn dims(&self) -> Dim2 {
        Dim2::new(self.rows, self.cols)
    }

    #[inline]
    fn dimension_kind(&self) -> DimensionKind {
        DimensionKind::Dynamic
    }

    #[inline]
    fn get(&self, row: usize, col: usize) -> Result<S, SolverError> {
        let offset = checked_offset(row, col, self.rows, self.cols)?;
        match self.data.get(offset) {
            Some(&value) => Ok(value),
            None => Err(SolverError::InternalInvariantViolation),
        }
    }
}

impl<S: BaseScalar> MatrixAccessMut for MatrixViewMut<'_, S> {
    #[inline]
    fn set(&mut self, row: usize, col: usize, value: S) -> Result<(), SolverError> {
        let offset = checked_offset(row, col, self.rows, self.cols)?;
        match self.data.get_mut(offset) {
            Some(slot) => {
                *slot = value;
                Ok(())
            }
            None => Err(SolverError::InternalInvariantViolation),
        }
    }
}

impl<S: BaseScalar> ContiguousMatrixAccess for MatrixViewMut<'_, S> {
    #[inline]
    fn as_row_major(&self) -> Option<&[S]> {
        Some(&*self.data)
    }
}
