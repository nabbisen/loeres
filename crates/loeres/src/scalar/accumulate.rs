//! The exact-accumulation tier (RFC 077 §4.1).
//!
//! [`BaseScalar`] arithmetic has no failure channel (RFC 001), so over a bounded
//! scalar it clamps, and a clamped number is indistinguishable from a computed
//! one. RFC 001 reserves overflow detection for a separate tier; this is it.
//!
//! **The rule the kernels follow (RFC 077):** a value may be clamped only where
//! clamping is the mathematics — projection onto the box, `max(0, ·)`. Anywhere
//! else, a result that does not fit is [`SolverError::Overflow`](crate::SolverError::Overflow).
//! Sums of products are accumulated in [`AccumulateScalar::Wide`] and narrowed
//! once, so a sum that fits is not refused because a partial sum did not.

use super::BaseScalar;

/// Where a wide value lies relative to the scalar's range.
#[must_use]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Narrowed<S> {
    /// The value fits, rounded as the narrowing method says.
    Within(S),
    /// The value is above the largest representable one.
    Above,
    /// The value is below the smallest representable one.
    Below,
}

/// Sums of products in which no intermediate value is lost.
///
/// There is **no default implementation**: a bounded scalar must say how it
/// detects overflow. An implementation reports [`Narrowed::Above`] or
/// [`Narrowed::Below`] for a value outside its range and never clamps.
///
/// Subtraction has its own methods so that no caller has to negate a value
/// first; a two's-complement minimum has no negation.
pub trait AccumulateScalar: BaseScalar {
    /// The accumulator.
    type Wide: Copy;

    /// `self`, as an accumulator.
    fn widen(self) -> Self::Wide;

    /// `acc + value`.
    fn wide_add(acc: Self::Wide, value: Self) -> Self::Wide;

    /// `acc - value`.
    fn wide_sub(acc: Self::Wide, value: Self) -> Self::Wide;

    /// `acc + a·b`.
    fn wide_add_product(acc: Self::Wide, a: Self, b: Self) -> Self::Wide;

    /// `acc - a·b`.
    fn wide_sub_product(acc: Self::Wide, a: Self, b: Self) -> Self::Wide;

    /// Round to the nearest representable value.
    fn narrow(acc: Self::Wide) -> Narrowed<Self>;

    /// Round toward positive infinity, for a quantity that must not be
    /// understated.
    fn narrow_up(acc: Self::Wide) -> Narrowed<Self>;

    /// What rounding can have put into a sum whose terms add up to `magnitude`
    /// in size, taken as `units` units (RFC 081 §8). A unit is what one
    /// operation can lose: over a binary floating-point type `epsilon` relative
    /// to `magnitude`, over a fixed-point type one step, whatever the magnitude.
    ///
    /// The result must not be understated by more than its own rounding.
    fn rounding_allowance(magnitude: Self, units: u32) -> Self;

    /// What `units` products can have lost by falling below the range in which
    /// the type keeps its full precision (RFC 081 §5): over a binary
    /// floating-point type, `units` times the smallest positive normal number.
    ///
    /// **Zero says that products and sums are exact in [`Wide`](Self::Wide)**,
    /// so that only [`narrow`](Self::narrow) rounds, by no more than one unit,
    /// `rounding_allowance(one, 1)`. A type whose sums round must not return
    /// zero: a claim made from its sums would then allow nothing for them.
    fn underflow_allowance(units: u32) -> Self;
}
