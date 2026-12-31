//! A `Q`-format signed fixed-point scalar baseline (RFC 041), behind
//! `fixed-point-hooks`.
//!
//! [`Q32`] is a signed `Q`-format number over an `i32` representation, with the
//! fractional bit count a const parameter (`FRAC_BITS`) so the type is not
//! wired to one precision. The raw integer `r` represents the real value
//! `r / 2^FRAC_BITS`. `FRAC_BITS` must leave room for the sign bit and for
//! [`BaseScalar::one`] to be representable: `1 <= FRAC_BITS <= 30`.
//!
//! **This range is enforced at compile time** (RFC 044), unlike
//! [`OrderedScalar::clamp`]'s `lo <= hi` — that distinction is worth keeping,
//! not erasing: `clamp`'s bounds are ordinary runtime values with no way to
//! check them before the call exists, while `FRAC_BITS` is a const generic
//! the compiler already has in hand at every instantiation. `Q32::<F>`'s
//! `VALID_FRAC_BITS` associated const asserts the range and is forced by
//! everything that produces a value without being given one (`zero`, `one`,
//! `epsilon`, `from_raw`, `from_f64`, and [`AccumulateScalar`]'s `narrow` and
//! `narrow_up`); an out-of-range `FRAC_BITS` fails to compile with
//! `evaluation panicked: Q32's FRAC_BITS must satisfy 1 <= FRAC_BITS <= 30`,
//! not a silent wrong answer at runtime. `Q32<64>` and above already failed
//! this way regardless (the scale shift itself overflows); this closes the
//! `31..=63` window that previously compiled and silently had no
//! multiplicative identity.
//!
//! ```
//! use loeres::scalar::{AccumulateScalar, MetricScalar, Q32};
//! let _ = <Q32<30> as AccumulateScalar>::narrow(5);
//! let _ = <Q32<1> as AccumulateScalar>::narrow_up(5);
//! let _ = <Q32<30> as MetricScalar>::epsilon();
//! ```
//!
//! ```compile_fail
//! use loeres::scalar::{AccumulateScalar, Q32};
//! let _ = <Q32<0> as AccumulateScalar>::narrow(5);
//! ```
//!
//! ```compile_fail
//! use loeres::scalar::{AccumulateScalar, Q32};
//! let _ = <Q32<31> as AccumulateScalar>::narrow(5);
//! ```
//!
//! ```compile_fail
//! use loeres::scalar::{AccumulateScalar, Q32};
//! let _ = <Q32<31> as AccumulateScalar>::narrow_up(5);
//! ```
//!
//! ```compile_fail
//! use loeres::scalar::{MetricScalar, Q32};
//! let _ = <Q32<31> as MetricScalar>::epsilon();
//! ```
//!
//! **Arithmetic discipline: saturating.** RFC 001 §100 permits exactly one
//! device-facing discipline for a type whose ordinary arithmetic cannot be
//! allowed to panic: wrapping silently returns a wrong answer, panicking is
//! forbidden outright, and "range-proven by construction" cannot be claimed
//! for general solver input. [`BaseScalar::add`], [`BaseScalar::sub`],
//! [`BaseScalar::neg`] and [`MetricScalar::abs`] all saturate to
//! `[i32::MIN, i32::MAX]` rather than overflow. [`BaseScalar::mul`] computes
//! the full `i64` product, shifts it back down by `FRAC_BITS` (an arithmetic
//! shift, so it rounds toward negative infinity, not to nearest), and then
//! saturates the result into range.
//!
//! **Tier disposition**, stated per RFC 041 §3.1 and exit criterion 3:
//!
//! | Tier | Disposition |
//! |---|---|
//! | [`BaseScalar`] | **satisfied**, saturating (above) |
//! | [`OrderedScalar`] | **satisfied** — a total order, the ordinary integer extrema (RFC 001 §124) |
//! | [`FiniteScalar`] | **satisfied, vacuously** — see below |
//! | [`DivisibleScalar`] | **satisfied**, with its own overflow disposition (see below) |
//! | [`MetricScalar`] | **satisfied** |
//! | [`AccumulateScalar`] | **satisfied**, exactly: an `i128` accumulator narrowed once (RFC 077) |
//! | [`AdvancedNumericalScalar`] | **not satisfied** — see below |
//! | [`FloatScalar`] | **not satisfied**: a step is absolute, not relative to the value |
//!
//! **`FiniteScalar` is vacuous.** `Q32` has no NaN and no infinity, so
//! [`FiniteScalar::is_finite`] is the constant `true`,
//! [`FiniteScalar::is_nan`] and [`FiniteScalar::is_infinite`] are the constant
//! `false` — `FiniteScalar`'s own doc comment anticipates exactly this ("for
//! fixed-point / bounded integer-like scalars these may be trivial
//! constants", RFC 041 Amendment 1). A finiteness check therefore never
//! detects anything over `Q32`.
//!
//! **What detects a value that does not fit is [`AccumulateScalar`]** (RFC
//! 077). The kernels, [`QuadraticObjective::gradient_into`] and the curvature
//! methods compute each sum of products exactly and narrow it once, and refuse
//! with `Overflow` where it does not fit. The one clamp they apply is the
//! projection onto the box. [`BaseScalar`]'s own operations still saturate: code
//! that calls them on a `Q32`, an oracle of yours included, gets no signal.
//!
//! **`DivisibleScalar::checked_div`'s documented trigger cannot arise here,
//! and `Overflow` is still the honest answer when it would have.** The trait
//! documents `Overflow` for "finite operands whose quotient is non-finite" —
//! a condition that cannot occur for a type with no non-finite values. What
//! *can* occur is the true quotient's magnitude exceeding what `Q32` can
//! represent (e.g. a small divisor driving the result far outside
//! `[i32::MIN, i32::MAX]`). `checked_div` returns `Overflow` for that case
//! too, deliberately not silently saturating a division and reporting `Ok`
//! (RFC 041 §0.3): a caller already treats `Overflow` as "the answer does not
//! fit", which remains true even though the documented float-shaped trigger
//! never applies.
//!
//! **`AdvancedNumericalScalar` is not implemented.** `checked_sqrt`,
//! `checked_ln` and `checked_exp` need real numerical algorithms for a
//! fixed-point representation (a lookup table, CORDIC, or similar) — that is
//! "a general fixed-point arithmetic library", explicitly out of scope for
//! this baseline (RFC 041 §4), and S2's box kernel demonstration needs none of
//! them.
//!
//! **`checked_add`/`checked_sub`/`checked_mul` are inherent methods, not a
//! trait (RFC 043 S5).** They are for a caller who uses this type directly and
//! wants one operation at a time: `Option<Self>` where the exact result would
//! not fit `i32`, rather than the clamped value `add`/`sub`/`mul` return.
//! **No kernel calls them**; the kernels use [`AccumulateScalar`], which also
//! keeps a sum's intermediate values exact. `checked_mul` checks the
//! **shift**, not the product: see its own doc comment for why the `i64`
//! intermediate product can never be what overflows.
//!
//! **What was measured for the constrained kernel** (RFC 077 §8.5;
//! `xtask/src/checks/fixed_point_constrained.rs`). This is a measurement of one
//! corpus against one kernel, not a property of `Q32`: 332 problems with
//! `n = 4`, `m` in `{1, 2, 3}` and data of order one (300 random, 16 feasible
//! nearly-parallel slivers, 16 infeasible nearly-parallel pairs), each solved
//! at every `FRAC_BITS` with both tolerances at `4·2^-FRAC_BITS`, and over
//! `f64` with `1e-10`.
//!
//! Every `Converged` point over `Q32` kept its box and was within the
//! projection tolerance of every row, in exact arithmetic on the quantized
//! data. **Refused** is an error in place of a report. The last two columns
//! compare the solves that did return one with `f64`.
//!
//! | `FRAC_BITS` | refused | `Converged` where `f64` is not | `Infeasible` over `f64` alone |
//! |---|---|---|---|
//! | `1` | 5 | 27 | 16 |
//! | `2` | 1 | 11 | 16 |
//! | `3` | 4 | 11 | 0 |
//! | `4..=8` | 0 | 11 | 0 |
//! | `9..=11` | 0 | 15 | 0 |
//! | `12` | 0 | 11 | 0 |
//! | `13..=15` | 0 | 13 | 0 |
//! | `16, 17` | 0 | 5 | 0 |
//! | `18` | 0 | 10 | 0 |
//! | `19` | 0 | 5 | 0 |
//! | `20..=23` | 0 | 1 | 0 |
//! | `24` | 4 | 1 | 0 |
//! | `25..=27` | 16 | 1 | 0 |
//! | `28, 29` | 32 | 0 | 0 |
//! | `30` | 332 | 0 | (nothing returned) |
//!
//! - **`Converged` where `f64` is not** follows the tolerance: `4·2^-FRAC_BITS`
//!   is coarse at few fraction bits, and such a point is that close to every row
//!   and no closer. These are the slivers, and at `FRAC_BITS = 1`, where the
//!   tolerance is `2`, the infeasible pairs too.
//! - **Refusals** at `1..=3` are rows that quantize away. From `24` the
//!   infeasible pairs' multipliers leave the range before a proof is found. From
//!   `28` the data of the slivers and the infeasible pairs does not fit (bounds
//!   of `±10` against a range of `±8`), and at `30` (`±2`) nothing does.
//!
//! **The range of a proof.** `Infeasible` over `Q32` is proved from the
//! quantized data (RFC 081 §5). The weights and `Aᵀλ` must fit; the sum made of
//! them is compared in the wide accumulator and need not. The multipliers, and
//! the box's correction that grows with them, can still leave the range before
//! the first test, at sweep 64: a set empty by a very wide margin then returns
//! `Err(SolverError::Overflow)`. A `projection_max_sweeps` below 64 tries the
//! weights at its last sweep, and can prove such a set.
//!
//! [`AccumulateScalar`]: crate::scalar::AccumulateScalar
//! [`FloatScalar`]: crate::scalar::FloatScalar
//! [`QuadraticObjective::gradient_into`]: crate::problem::QuadraticObjective::gradient_into

use core::cmp::Ordering;

use crate::error::{Fault, Input, InputFault, SolverError};
use crate::scalar::{BaseScalar, DivisibleScalar, FiniteScalar, MetricScalar, OrderedScalar};

/// A signed `Q`-format fixed-point number: the raw `i32` `r` represents the
/// real value `r / 2^FRAC_BITS`. See the module doc for the full tier
/// disposition and the saturating arithmetic discipline.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Q32<const FRAC_BITS: u32>(i32);

impl<const FRAC_BITS: u32> Q32<FRAC_BITS> {
    /// `2^FRAC_BITS`, the scaling factor between the raw representation and
    /// the real value it denotes.
    const SCALE: i64 = 1i64 << FRAC_BITS;

    /// Compile-time proof that `FRAC_BITS` is in the documented range
    /// (module doc): `1 <= FRAC_BITS <= 30`. **Declaring this enforces
    /// nothing by itself — only evaluating it does**, which is why every
    /// route below that produces a `Self` without consuming one forces it with
    /// `let () = Self::VALID_FRAC_BITS;`: `zero`, `one`, `epsilon`, `from_raw`,
    /// `from_f64`, `narrow` and `narrow_up`. Every other route needs a `Self`
    /// first, so forcing it at these closes the set (RFC 044; RFC 077
    /// Amendment 1).
    ///
    /// `Q32<64>` and above already fails earlier and unconditionally, at
    /// `SCALE`'s own shift (`1i64 << FRAC_BITS` overflows the shift amount,
    /// `E0080`, regardless of whether anything reads `SCALE`). This assert
    /// closes the silent window this project found between `31` and `63`,
    /// where `one()` is negative or zero and every arithmetic invariant
    /// quietly fails without it.
    const VALID_FRAC_BITS: () = assert!(
        FRAC_BITS >= 1 && FRAC_BITS <= 30,
        "Q32's FRAC_BITS must satisfy 1 <= FRAC_BITS <= 30"
    );

    /// Builds a value from its raw underlying representation (an integer
    /// count of `2^-FRAC_BITS` units), with no scaling applied.
    #[inline]
    #[must_use]
    pub const fn from_raw(raw: i32) -> Self {
        let () = Self::VALID_FRAC_BITS;
        Self(raw)
    }

    /// The raw underlying representation.
    #[inline]
    #[must_use]
    pub const fn to_raw(self) -> i32 {
        self.0
    }

    /// Builds the value nearest `value`, ties away from zero. A value too
    /// small to represent rounds to zero.
    ///
    /// Not a [`BaseScalar`] operation and not a general `Q`-format conversion
    /// suite (RFC 041 §4) — a minimal adapter for building values from
    /// ordinary numeric literals.
    ///
    /// # Errors
    ///
    /// [`SolverError::NonFiniteInput`] for NaN or an infinity, and
    /// [`SolverError::Overflow`] for a value whose nearest step is outside the
    /// representable range (RFC 077 §4.5).
    pub fn from_f64(value: f64) -> Result<Self, SolverError> {
        let () = Self::VALID_FRAC_BITS;
        if !value.is_finite() {
            let fault = InputFault::new(Input::Unspecified, Fault::NotFinite);
            return Err(SolverError::NonFiniteInput(fault));
        }
        let scaled = value * (Self::SCALE as f64);
        // `f64::round` needs `std`/`libm`; round half away from zero with only
        // the arithmetic `core` already has, since `as` truncates toward zero.
        let nudged = if scaled >= 0.0 {
            scaled + 0.5
        } else {
            scaled - 0.5
        };
        // Open bounds, one past each end: truncation brings anything inside
        // them into `i32`. Both are exact in `f64`.
        if nudged >= f64::from(i32::MAX) + 1.0 || nudged <= f64::from(i32::MIN) - 1.0 {
            return Err(SolverError::Overflow);
        }
        Ok(Self(nudged as i32))
    }

    /// The real value this represents, as an `f64`. See [`Q32::from_f64`].
    #[must_use]
    pub fn to_f64(self) -> f64 {
        (self.0 as f64) / (Self::SCALE as f64)
    }

    /// `self + rhs`, or `None` if the exact sum does not fit `i32` — the
    /// checked alternative to [`BaseScalar::add`]'s saturating discipline,
    /// for a caller who wants to detect a clamp rather than accept one
    /// (RFC 043 S5). **Inherent only, not a trait method**: no kernel in
    /// this crate calls this, and implementing a checked-arithmetic trait
    /// would commit `Q32` to something beyond what any kernel here needs —
    /// `BaseScalar`'s own arithmetic stays saturating (module doc).
    #[inline]
    #[must_use]
    pub const fn checked_add(self, rhs: Self) -> Option<Self> {
        match self.0.checked_add(rhs.0) {
            Some(raw) => Some(Self(raw)),
            None => None,
        }
    }

    /// `self - rhs`, or `None` if the exact difference does not fit `i32`.
    /// See [`Q32::checked_add`] for why this is inherent rather than a
    /// trait method.
    #[inline]
    #[must_use]
    pub const fn checked_sub(self, rhs: Self) -> Option<Self> {
        match self.0.checked_sub(rhs.0) {
            Some(raw) => Some(Self(raw)),
            None => None,
        }
    }

    /// `self * rhs`, or `None` if the exact product does not fit `i32` once
    /// scaled back down. See [`Q32::checked_add`] for why this is inherent
    /// rather than a trait method.
    ///
    /// **What this actually checks is the shift, not the multiplication.**
    /// The intermediate product `(self.0 as i64) * (rhs.0 as i64)` is
    /// computed in `i64`, exactly as [`BaseScalar::mul`] does, and two `i32`
    /// operands can never overflow that: the product's magnitude is at most
    /// `i32::MAX² < 2^62`, comfortably inside `i64`. The failure this
    /// reports is the **shifted** result (`product >> FRAC_BITS`) leaving
    /// `[i32::MIN, i32::MAX]` after rescaling — the same condition
    /// [`BaseScalar::mul`] saturates instead of reporting.
    #[inline]
    #[must_use]
    pub const fn checked_mul(self, rhs: Self) -> Option<Self> {
        let product = (self.0 as i64) * (rhs.0 as i64);
        let scaled = product >> FRAC_BITS;
        if scaled > i32::MAX as i64 || scaled < i32::MIN as i64 {
            None
        } else {
            Some(Self(scaled as i32))
        }
    }
}

impl<const FRAC_BITS: u32> BaseScalar for Q32<FRAC_BITS> {
    #[inline]
    fn zero() -> Self {
        let () = Self::VALID_FRAC_BITS;
        Self(0)
    }

    #[inline]
    fn one() -> Self {
        let () = Self::VALID_FRAC_BITS;
        Self(Self::SCALE as i32)
    }

    #[inline]
    fn add(self, rhs: Self) -> Self {
        Self(self.0.saturating_add(rhs.0))
    }

    #[inline]
    fn sub(self, rhs: Self) -> Self {
        Self(self.0.saturating_sub(rhs.0))
    }

    #[inline]
    fn mul(self, rhs: Self) -> Self {
        let product = (self.0 as i64) * (rhs.0 as i64);
        let scaled = product >> FRAC_BITS;
        Self(scaled.clamp(i32::MIN as i64, i32::MAX as i64) as i32)
    }

    #[inline]
    fn neg(self) -> Self {
        Self(self.0.saturating_neg())
    }
}

impl<const FRAC_BITS: u32> PartialOrd for Q32<FRAC_BITS> {
    #[inline]
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        self.0.partial_cmp(&other.0)
    }
}

impl<const FRAC_BITS: u32> OrderedScalar for Q32<FRAC_BITS> {
    #[inline]
    fn min(self, rhs: Self) -> Self {
        Self(self.0.min(rhs.0))
    }

    #[inline]
    fn max(self, rhs: Self) -> Self {
        Self(self.0.max(rhs.0))
    }
}

impl<const FRAC_BITS: u32> FiniteScalar for Q32<FRAC_BITS> {
    #[inline]
    fn is_finite(self) -> bool {
        true
    }

    #[inline]
    fn is_nan(self) -> bool {
        false
    }

    #[inline]
    fn is_infinite(self) -> bool {
        false
    }
}

impl<const FRAC_BITS: u32> DivisibleScalar for Q32<FRAC_BITS> {
    fn checked_div(self, rhs: Self) -> Result<Self, SolverError> {
        if rhs.is_zero() {
            return Err(SolverError::NumericalDomain);
        }
        let scaled_numerator = (self.0 as i64) << FRAC_BITS;
        let quotient = scaled_numerator / (rhs.0 as i64);
        if quotient > i32::MAX as i64 || quotient < i32::MIN as i64 {
            return Err(SolverError::Overflow);
        }
        Ok(Self(quotient as i32))
    }
}

impl<const FRAC_BITS: u32> MetricScalar for Q32<FRAC_BITS> {
    #[inline]
    fn abs(self) -> Self {
        Self(self.0.saturating_abs())
    }

    #[inline]
    fn epsilon() -> Self {
        let () = Self::VALID_FRAC_BITS;
        Self(1)
    }
}

mod accumulate;

#[cfg(test)]
mod tests;
