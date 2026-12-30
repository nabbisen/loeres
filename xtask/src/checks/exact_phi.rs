//! Whether weights prove a problem infeasible, decided **exactly** (RFC 081 §5,
//! §0.9): the harness's check of every `Infeasible` a kernel reports.
//!
//! ```text
//! φ = Σⱼ min(aⱼ loⱼ, aⱼ hiⱼ) − λᵀb,   a = Aᵀλ
//! ```
//!
//! must be above `projection_tolerance · Σᵢ λᵢ`, with no rounding anywhere. An
//! `f64` is an integer times a power of two, so sums of products of them can be
//! held exactly; every `f32` and `Q32` value is exactly an `f64`.
//!
//! No kernel is read here.

/// The lowest power of two a product of three finite `f64` values can have is
/// `−3 × 1074`.
const BIAS: i32 = 3_300;
/// Digits of 32 bits: the highest product is below `2^3072`, and `BIAS` more,
/// with room for carries.
const DIGITS: usize = 205;

/// An exact sum of products of up to three finite `f64` values.
#[derive(Clone)]
pub struct Exact {
    digits: [i64; DIGITS],
    /// Terms added since the digits were last carried.
    pending: u32,
}

/// `value = sign · mantissa · 2^exponent`, the mantissa below `2^53`.
fn parts(value: f64) -> (i64, u64, i32) {
    let bits = value.to_bits();
    let sign = if bits >> 63 == 0 { 1 } else { -1 };
    let exponent = ((bits >> 52) & 0x7ff) as i32;
    let fraction = bits & ((1_u64 << 52) - 1);
    if exponent == 0 {
        (sign, fraction, -1074)
    } else {
        (sign, fraction | (1_u64 << 52), exponent - 1075)
    }
}

impl Default for Exact {
    fn default() -> Self {
        Self {
            digits: [0; DIGITS],
            pending: 0,
        }
    }
}

impl Exact {
    /// Add `x · y · z`. Every factor is finite.
    pub fn add(&mut self, x: f64, y: f64, z: f64) {
        assert!(x.is_finite() && y.is_finite() && z.is_finite());
        let ((sx, mx, ex), (sy, my, ey), (sz, mz, ez)) = (parts(x), parts(y), parts(z));
        let sign = sx * sy * sz;
        // `mx · my` in two limbs of 53 bits and more, each times `mz`.
        let xy = u128::from(mx) * u128::from(my);
        let shift = ex + ey + ez + BIAS;
        for limb in 0..4 {
            let part = (xy >> (32 * limb)) & 0xffff_ffff;
            self.add_at(sign, part * u128::from(mz), shift + 32 * limb);
        }
        self.pending += 1;
        // A digit takes `2^30` terms of 32 bits before it can overflow.
        if self.pending == 1 << 20 {
            self.carry();
        }
    }

    /// `sign · value · 2^(shift − BIAS)`, the value below `2^85`.
    fn add_at(&mut self, sign: i64, value: u128, shift: i32) {
        if value == 0 {
            return;
        }
        let shift = usize::try_from(shift).expect("no product is below 2^-3300");
        let (mut at, mut rest) = (shift / 32, value << (shift % 32));
        while rest != 0 {
            self.digits[at] += sign * (rest & 0xffff_ffff) as i64;
            rest >>= 32;
            at += 1;
        }
    }

    /// Bring every digit into `0..2^32` and return what is carried out.
    fn carry(&mut self) -> i64 {
        let mut carry = 0;
        for digit in &mut self.digits {
            let value = *digit + carry;
            *digit = value & 0xffff_ffff;
            carry = value >> 32;
        }
        self.pending = 0;
        // The top digit keeps what is above it.
        self.digits[DIGITS - 1] += carry << 32;
        carry
    }

    /// Whether the sum is above zero.
    pub fn is_positive(&self) -> bool {
        let mut sum = self.clone();
        sum.carry() >= 0 && sum.digits.iter().any(|&digit| digit != 0)
    }

    /// Whether the sum is below zero.
    pub fn is_negative(&self) -> bool {
        self.clone().carry() < 0
    }
}

/// A problem's rows and bounds, row-major, as `f64`.
pub struct System<'a> {
    pub a: &'a [f64],
    pub b: &'a [f64],
    pub lower: &'a [f64],
    pub upper: &'a [f64],
}

impl System<'_> {
    /// Whether `weights`, one a row and none negative, prove exactly that no
    /// point within the bounds breaks no row by more than `tolerance`.
    #[must_use]
    pub fn proved_by(&self, weights: &[f64], tolerance: f64) -> bool {
        let (m, n) = (self.b.len(), self.lower.len());
        if weights.len() != m || !weights.iter().all(|w| w.is_finite() && *w >= 0.0) {
            return false;
        }
        let mut excess = Exact::default();
        for j in 0..n {
            let mut column = Exact::default();
            for (i, &w) in weights.iter().enumerate() {
                column.add(self.a[i * n + j], w, 1.0);
            }
            let bound = if column.is_negative() {
                self.upper[j]
            } else {
                self.lower[j]
            };
            for (i, &w) in weights.iter().enumerate() {
                excess.add(self.a[i * n + j], w, bound);
            }
        }
        for (&w, &b) in weights.iter().zip(self.b) {
            excess.add(-w, b, 1.0);
            excess.add(-w, tolerance, 1.0);
        }
        excess.is_positive()
    }

    /// Whether `point` is within the bounds and breaks no row, exactly.
    #[cfg(test)]
    #[must_use]
    pub fn has_point(&self, point: &[f64]) -> bool {
        let n = self.lower.len();
        let within = point
            .iter()
            .zip(self.lower.iter().zip(self.upper))
            .all(|(x, (lo, hi))| lo <= x && x <= hi);
        within
            && self.b.iter().enumerate().all(|(i, &b)| {
                let mut over = Exact::default();
                for (j, &x) in point.iter().enumerate() {
                    over.add(self.a[i * n + j], x, 1.0);
                }
                over.add(-b, 1.0, 1.0);
                !over.is_positive()
            })
    }
}

#[cfg(test)]
mod corpus;
#[cfg(test)]
mod tests;
