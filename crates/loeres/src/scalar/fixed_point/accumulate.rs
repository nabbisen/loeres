//! [`AccumulateScalar`] for [`Q32`] (RFC 077 §4.1).
//!
//! The accumulator is an `i128` holding a value with `2·FRAC_BITS` fraction
//! bits, which is the scale of a raw product.
//!
//! **It is exact, and the wrapping operations below never wrap.** A raw product
//! of two `i32` values has magnitude at most `2^62`, and a widened value at most
//! `2^61`. Leaving `i128` takes more than `2^64` such terms, which is more than
//! `usize` can index on any target this library builds for. Wrapping operations
//! are used because they cannot panic in a debug build and cost no check.

use super::Q32;
use crate::scalar::{AccumulateScalar, Narrowed};

impl<const FRAC_BITS: u32> Q32<FRAC_BITS> {
    /// A raw product, at the accumulator's scale.
    #[inline]
    fn product(a: Self, b: Self) -> i128 {
        i128::from(i64::from(a.0) * i64::from(b.0))
    }

    /// The raw value `shifted` (already at this type's scale), if it fits.
    #[inline]
    fn fit(shifted: i128) -> Narrowed<Self> {
        if shifted > i128::from(i32::MAX) {
            Narrowed::Above
        } else if shifted < i128::from(i32::MIN) {
            Narrowed::Below
        } else {
            Narrowed::Within(Self(shifted as i32))
        }
    }
}

impl<const FRAC_BITS: u32> AccumulateScalar for Q32<FRAC_BITS> {
    type Wide = i128;

    #[inline]
    fn widen(self) -> i128 {
        i128::from(self.0) << FRAC_BITS
    }

    #[inline]
    fn wide_add(acc: i128, value: Self) -> i128 {
        acc.wrapping_add(value.widen())
    }

    #[inline]
    fn wide_sub(acc: i128, value: Self) -> i128 {
        acc.wrapping_sub(value.widen())
    }

    #[inline]
    fn wide_add_product(acc: i128, a: Self, b: Self) -> i128 {
        acc.wrapping_add(Self::product(a, b))
    }

    #[inline]
    fn wide_sub_product(acc: i128, a: Self, b: Self) -> i128 {
        acc.wrapping_sub(Self::product(a, b))
    }

    /// Ties go toward positive infinity.
    #[inline]
    fn narrow(acc: i128) -> Narrowed<Self> {
        let () = Self::VALID_FRAC_BITS;
        let half = 1_i128 << (FRAC_BITS - 1);
        Self::fit(acc.saturating_add(half) >> FRAC_BITS)
    }

    #[inline]
    fn narrow_up(acc: i128) -> Narrowed<Self> {
        let () = Self::VALID_FRAC_BITS;
        let below_one_unit = (1_i128 << FRAC_BITS) - 1;
        Self::fit(acc.saturating_add(below_one_unit) >> FRAC_BITS)
    }

    /// `units` steps: a step is absolute, so the magnitude does not enter.
    #[inline]
    fn rounding_allowance(_magnitude: Self, units: u32) -> Self {
        Self::from_raw(i32::try_from(units).unwrap_or(i32::MAX))
    }

    /// Zero: a raw product and a sum of them are exact in `i128`.
    #[inline]
    fn underflow_allowance(_units: u32) -> Self {
        Self::from_raw(0)
    }
}

#[cfg(test)]
mod tests;
