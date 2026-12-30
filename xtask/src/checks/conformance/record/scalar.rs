//! The number types a case runs over, and how a case's values reach them.

use loeres::{AccumulateScalar, DivisibleScalar, FiniteScalar, MetricScalar, scalar::Q32};

/// A case states every value as a whole number of `2^-14`, which each of the
/// three types holds exactly at the sizes used here.
pub(super) const ONE: i32 = 1 << 14;

pub(super) trait RecordScalar:
    FiniteScalar + MetricScalar + DivisibleScalar + AccumulateScalar + Send + Sync + 'static
{
    const NAME: &'static str;

    /// `units · 2^-14`.
    fn from_units(units: i32) -> Self;

    /// The value, which `f64` holds exactly.
    fn value(self) -> f64;

    /// The value's bits, in hexadecimal.
    fn bits(self) -> String;
}

impl RecordScalar for f64 {
    const NAME: &'static str = "f64";

    fn from_units(units: i32) -> Self {
        f64::from(units) / f64::from(ONE)
    }

    fn value(self) -> f64 {
        self
    }

    fn bits(self) -> String {
        format!("{:016x}", self.to_bits())
    }
}

impl RecordScalar for f32 {
    const NAME: &'static str = "f32";

    fn from_units(units: i32) -> Self {
        units as f32 / ONE as f32
    }

    fn value(self) -> f64 {
        f64::from(self)
    }

    fn bits(self) -> String {
        format!("{:08x}", self.to_bits())
    }
}

impl RecordScalar for Q32<16> {
    const NAME: &'static str = "q32";

    fn from_units(units: i32) -> Self {
        Q32::from_raw(units * 4)
    }

    fn value(self) -> f64 {
        self.to_f64()
    }

    fn bits(self) -> String {
        format!("{:08x}", self.to_raw())
    }
}
