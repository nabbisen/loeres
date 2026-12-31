//! The proof of `infeasible` (RFC 081 §5, §0.9), for the device kernel.
//!
//! For weights `λ ≥ 0`, one a row, and `a = Aᵀλ`:
//!
//! ```text
//! φ = Σⱼ min(aⱼ loⱼ, aⱼ hiⱼ) − λᵀb
//! ```
//!
//! A point within the bounds that breaks no row by more than
//! `projection_tolerance` makes `φ` at most `projection_tolerance · Σᵢ λᵢ`. So
//! a `φ` above that, and above what rounding and underflow can have put into it,
//! proves there is no such point.
//!
//! The cluster kernel has the same test over its own storage.
//!
//! **A weight or an `aⱼ` that does not fit, or anything that is not finite,
//! claims nothing. It is never an error.** Only an error of a matrix access is
//! returned. Over a floating type `φ` and the margin must fit too. Where sums
//! are exact, neither need: the margin is taken off `φ` in the wide accumulator,
//! and the sign of what is left is read.

use loeres::{BaseScalar, MatrixAccess, Narrowed, OrderedScalar, SolverError};

use super::stopping::{Scalar, add_magnitude, value};

/// Sweep of a projection that only remembers the multipliers.
const FIRST_MEMORY: u32 = 32;
/// Sweep of a projection that is the first to test them.
const FIRST_TEST: u32 = 64;

/// What the workspace of the last solve has to give.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub(super) enum Held {
    Nothing,
    /// The prices of `converged`.
    Prices,
    /// The weights of `infeasible`.
    Proof,
}

/// What a sweep does with the weights.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub(super) enum Due {
    Nothing,
    Remember,
    Test,
}

/// Which sweeps of one projection test the weights: 64, 128, 256 and so on, and
/// the last one the cap allows.
pub(super) struct Schedule {
    next: u32,
    cap: u32,
}

impl Schedule {
    pub(super) const fn new(cap: u32) -> Self {
        Self {
            next: FIRST_TEST,
            cap,
        }
    }

    /// What is due after `sweeps` sweeps, counted from one and asked in order.
    pub(super) fn due(&mut self, sweeps: u32) -> Due {
        if sweeps == self.next || sweeps == self.cap {
            self.next = self.next.saturating_mul(2);
            Due::Test
        } else if sweeps == FIRST_MEMORY {
            Due::Remember
        } else {
            Due::Nothing
        }
    }
}

/// What a set of weights is tried against.
pub(super) struct Claim<'a, A, S> {
    pub(super) a: &'a A,
    pub(super) b: &'a [S],
    pub(super) lower: &'a [S],
    pub(super) upper: &'a [S],
    /// `projection_tolerance`.
    pub(super) tolerance: S,
}

impl<A, S> Claim<'_, A, S>
where
    S: Scalar,
    A: MatrixAccess<Scalar = S>,
{
    /// Whether the weights `weight(i)`, one a row, prove that no point within
    /// the bounds breaks no row by more than the tolerance.
    ///
    /// `φ` must exceed the sum of:
    ///
    /// - the tolerance, `tolerance · Σᵢ λᵢ`;
    /// - rounding: over floating point, `2 (m + n + 3)` units of
    ///   `Σⱼ (Σᵢ |aᵢⱼ| λᵢ) · max(|loⱼ|, |hiⱼ|) + Σᵢ |λᵢ bᵢ|`; where sums are
    ///   exact, one unit times `max(|loⱼ|, |hiⱼ|)` summed over `j`, the
    ///   narrowing of each `aⱼ`;
    /// - underflow: over floating point, `m·n + m + n` times the smallest
    ///   positive normal number, times the widest bound or 1.
    ///
    /// Every entry is read whatever the weights are.
    ///
    /// Not inlined: a device holds one copy of it.
    #[inline(never)]
    pub(super) fn proves<W>(&self, weight: W) -> Result<bool, SolverError>
    where
        W: Fn(usize) -> Result<S, SolverError>,
    {
        let (zero, one) = (S::zero(), S::one());
        let (m, n) = (self.b.len(), self.lower.len());
        // Exact products and sums: only the narrowing of each `aⱼ` rounds.
        let exact = S::underflow_allowance(1).is_zero();
        let step = S::rounding_allowance(one, 1);

        let mut sound = true;
        let mut phi = zero.widen();
        let mut margin = zero.widen();
        // What the terms of `φ` add up to in size.
        let mut summed = zero.widen();
        let mut widest = one;
        for j in 0..n {
            let (lo, hi) = (element(self.lower, j)?, element(self.upper, j)?);
            let mut column = zero.widen();
            let mut size = zero.widen();
            for i in 0..m {
                let (a, w) = (self.a.get(i, j)?, weight(i)?);
                column = S::wide_add_product(column, a, w);
                size = add_magnitude(size, a, w);
            }
            let column = value(S::narrow(column));
            sound &= column.is_some();
            let column = column.unwrap_or(zero);
            // The least `aⱼ xⱼ` within the bounds.
            phi = S::wide_add_product(phi, column, if column >= zero { lo } else { hi });
            let farthest = if lo.abs() >= hi.abs() { lo } else { hi };
            if exact {
                // Exact sums: the margin comes off `φ` as it goes.
                phi = sub_magnitude(phi, step, farthest);
            } else {
                let size = value(S::narrow_up(size));
                sound &= size.is_some();
                summed = add_magnitude(summed, size.unwrap_or(zero), farthest);
                widest = widest.max(farthest.abs());
            }
        }
        for i in 0..m {
            let (w, b) = (weight(i)?, element(self.b, i)?);
            sound &= w.is_finite() && w >= zero;
            phi = S::wide_sub_product(phi, w, b);
            if exact {
                phi = S::wide_sub_product(phi, self.tolerance, w);
            } else {
                margin = S::wide_add_product(margin, self.tolerance, w);
                summed = add_magnitude(summed, w, b);
            }
        }
        if !exact {
            let summed = value(S::narrow_up(summed));
            sound &= summed.is_some();
            let units = saturated(m.saturating_add(n).saturating_add(3)).saturating_mul(2);
            let products = saturated(m.saturating_mul(n).saturating_add(m).saturating_add(n));
            let rounding = S::rounding_allowance(summed.unwrap_or(zero), units);
            margin = S::wide_add(margin, rounding);
            margin = S::wide_add_product(margin, S::underflow_allowance(products), widest);
        }
        let exceeds = if exact {
            // `φ` less its margin, whether or not either fits.
            match S::narrow_up(phi) {
                Narrowed::Above => true,
                excess => value(excess).is_some_and(|excess| excess > zero),
            }
        } else {
            value(S::narrow(phi)).is_some()
                && value(S::narrow_up(margin)).is_some_and(|margin| {
                    value(S::narrow_up(S::wide_sub(phi, margin)))
                        .is_some_and(|excess| excess > zero)
                })
        };
        Ok(sound && exceeds)
    }

    /// Try the multipliers, and their growth since `kept` was written, which is
    /// `max(0, λᵢ − keptᵢ)`. Returns whether weights are proved, now or before.
    ///
    /// `kept` holds the multipliers of the last test until a proof is found, and
    /// from then on the weights of the first proof. With `found`, one already
    /// is: the same work is done and `kept` is left as it is.
    pub(super) fn test(
        &self,
        multipliers: &[S],
        kept: &mut [S],
        found: bool,
    ) -> Result<bool, SolverError> {
        // One closure for both, so that `proves` is compiled once.
        let mut proved = [false; 2];
        for (grown, answer) in [false, true].into_iter().zip(&mut proved) {
            *answer = self.proves(|i| {
                let now = element(multipliers, i)?;
                Ok(if grown {
                    growth(now, element(kept, i)?)
                } else {
                    now
                })
            })?;
        }
        let [by_itself, by_growth] = proved;
        for (slot, &now) in kept.iter_mut().zip(multipliers) {
            let then = *slot;
            *slot = if found {
                then
            } else if by_itself {
                now
            } else if by_growth {
                growth(now, then)
            } else {
                now
            };
        }
        Ok(found | by_itself | by_growth)
    }
}

/// Copy `from` into `to`; with `hold`, read both and leave `to` as it is, so
/// that the work does not depend on it.
pub(super) fn copy_unless<S: Copy>(from: &[S], to: &mut [S], hold: bool) {
    for (slot, &value) in to.iter_mut().zip(from) {
        *slot = if hold { *slot } else { value };
    }
}

/// `acc − |a·b|`.
fn sub_magnitude<S: Scalar>(acc: S::Wide, a: S, b: S) -> S::Wide {
    if (a >= S::zero()) == (b >= S::zero()) {
        S::wide_sub_product(acc, a, b)
    } else {
        S::wide_add_product(acc, a, b)
    }
}

/// `max(0, now − then)` of two multipliers, neither negative.
fn growth<S: BaseScalar + OrderedScalar>(now: S, then: S) -> S {
    now.sub(then).max(S::zero())
}

fn saturated(count: usize) -> u32 {
    u32::try_from(count).unwrap_or(u32::MAX)
}

fn element<S: Copy>(values: &[S], index: usize) -> Result<S, SolverError> {
    values
        .get(index)
        .copied()
        .ok_or(SolverError::InternalInvariantViolation)
}

#[cfg(test)]
mod tests;
