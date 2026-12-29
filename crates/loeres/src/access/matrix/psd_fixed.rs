//! Semidefiniteness over [`Q32`] (RFC 077 §4.4).
//!
//! [`require_positive_semidefinite`](super::require_positive_semidefinite)
//! scales its tolerance by `epsilon`, which assumes a step relative to the
//! magnitude. A `Q32` step is absolute, so no repair of the arithmetic makes
//! that formula mean anything. Every `Q32` value converts to `f64` exactly, and
//! this check decides in `f64`.

use crate::access::MatrixAccess;
use crate::error::SolverError;
use crate::scalar::Q32;

/// Refuse a `Q32` matrix that is indefinite beyond its own resolution.
///
/// Factors `Q + τI`, `τ = n·2^-FRAC_BITS`, as `LDLᵀ`, and accepts exactly when
/// every pivot is positive. It therefore accepts when `λ_min(Q) > -τ`, up to a
/// rounding margin of the order of `n·2^-22` of `τ`. A semidefinite matrix
/// rounded to `Q32` moves its eigenvalues by at most `τ/2`, so it is still
/// accepted, singular or not.
///
/// **`τ` does not cover the diagonal** (RFC 081 Amendment 3). Any diagonal entry
/// below zero is refused, by one unit as by more. Where it is rounding noise,
/// write zero.
///
/// It is a setup check you call: no solve runs it, where a cluster solve runs
/// the float one. It uses `f64`, which is software arithmetic on a device
/// without a double-precision unit. `O(n³)` time; `n*n` values of `workspace`,
/// whose contents afterwards are not meaningful.
///
/// **Symmetry is a precondition, not checked here.** Only the lower triangle is
/// read; see [`require_symmetric`](super::require_symmetric).
///
/// # Errors
///
/// [`SolverError::InvalidDimension`] if `m` is not square.
/// [`SolverError::WorkspaceTooSmall`] if `workspace.len() < n*n`.
/// [`SolverError::InvalidInput`],
/// [`Fault::NotPositiveSemidefinite`](crate::Fault::NotPositiveSemidefinite): at
/// the first diagonal entry below zero; and with no position if a pivot of
/// `Q + τI` is not positive. Element-access errors propagate unchanged.
pub fn require_positive_semidefinite_fixed<M, const F: u32>(
    m: &M,
    workspace: &mut [f64],
) -> Result<(), SolverError>
where
    M: MatrixAccess<Scalar = Q32<F>>,
{
    let dims = m.dims();
    if dims.rows != dims.cols {
        return Err(super::NOT_SQUARE);
    }
    let n = dims.rows;
    let required = n.checked_mul(n).ok_or(super::TOO_LARGE)?;
    let a = workspace
        .get_mut(..required)
        .ok_or(SolverError::WorkspaceTooSmall)?;

    for i in 0..n {
        if m.get(i, i)?.to_f64() < 0.0 {
            return Err(super::negative_diagonal(i));
        }
    }

    let shift = (n as f64) * Q32::<F>::from_raw(1).to_f64();
    for i in 0..n {
        for j in 0..=i {
            let value = m.get(i, j)?.to_f64();
            let value = if i == j { value + shift } else { value };
            store(a, i * n + j, value)?;
        }
    }

    // Column by column: `a[k][k]` becomes the pivot `d_k`, and the entries
    // below it the column `k` of `L`.
    for k in 0..n {
        let mut pivot = load(a, k * n + k)?;
        for p in 0..k {
            let l = load(a, k * n + p)?;
            pivot -= l * l * load(a, p * n + p)?;
        }
        if pivot.is_nan() || pivot <= 0.0 {
            return Err(super::NOT_SEMIDEFINITE);
        }
        store(a, k * n + k, pivot)?;

        for i in (k + 1)..n {
            let mut entry = load(a, i * n + k)?;
            for p in 0..k {
                entry -= load(a, i * n + p)? * load(a, k * n + p)? * load(a, p * n + p)?;
            }
            store(a, i * n + k, entry / pivot)?;
        }
    }
    Ok(())
}

/// `a[index]`. Every index formed here is below `n*n`; a failure is a library
/// bug, reported and not panicked on.
#[inline]
fn load(a: &[f64], index: usize) -> Result<f64, SolverError> {
    a.get(index)
        .copied()
        .ok_or(SolverError::InternalInvariantViolation)
}

#[inline]
fn store(a: &mut [f64], index: usize, value: f64) -> Result<(), SolverError> {
    *a.get_mut(index)
        .ok_or(SolverError::InternalInvariantViolation)? = value;
    Ok(())
}

#[cfg(test)]
mod tests;
