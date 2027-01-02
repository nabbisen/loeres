//! The bound on the objective (RFC 081 §4):
//!
//! ```text
//! gap = Σⱼ max(rⱼ (xⱼ − loⱼ), rⱼ (xⱼ − hiⱼ))  +  Σᵢ λᵢ (bᵢ − aᵢᵀx)
//! ```
//!
//! Here `rⱼ = gⱼ + Σ a_ij λ_i` is taken over every row, unlike the slope of the
//! test, with the prices of the last test. For a convex `f` and any `λ ≥ 0`,
//! `f(x) − f* ≤ gap`.
//!
//! The margin added for rounding is `n + m + 4` units of the terms that make the
//! sum, not of its result: `rⱼ`'s terms times the width of the box, and a row's
//! terms times its price.

use loeres::{
    AccumulateScalar, BaseScalar, MatrixAccess, Narrowed, Objective, SlopeFact, SlopeQuery,
    SolverError,
};

use super::{Judge, Rows, Scalar, add_magnitude, element, magnitude, poll_cancelled, value};

/// `from − less`, rounded up; `None` where it does not fit.
fn difference<S: Scalar>(from: S, less: S) -> Option<S> {
    value(S::narrow_up(S::wide_sub(from.widen(), less)))
}

impl<P> Judge<'_, P>
where
    P: Objective + ?Sized,
    P::Scalar: Scalar,
{
    /// The bound at this point, with the prices in `rows`; `None` where a row is
    /// broken by more than `projection_tolerance`, or a value does not fit or is
    /// not finite.
    ///
    /// `sizes` is scratch of length `n`. With `every`, all the work is done
    /// whatever happens.
    pub(in crate::solve) fn bound<A>(
        &self,
        rows: &Rows<'_, A, P::Scalar>,
        sizes: &mut [P::Scalar],
    ) -> Result<Option<P::Scalar>, SolverError>
    where
        A: MatrixAccess<Scalar = P::Scalar>,
    {
        let zero = P::Scalar::zero();
        let count = self.x.len().saturating_add(rows.count()).saturating_add(4);
        let units = u32::try_from(count).unwrap_or(u32::MAX);
        let mut fits = rows.met(self.x, self.projection_tolerance, self.meter)?;
        if !fits && !self.every {
            return Ok(None);
        }
        // Whether the objective wrote how large the terms of its gradient are.
        // Where it does not know, the gradient itself is the term.
        let query = SlopeQuery::TermSizes {
            point: self.x,
            sizes,
        };
        let written = match self.objective.slope_facts(query) {
            Ok(fact) => {
                let written = matches!(fact, SlopeFact::Written);
                if written {
                    self.meter.gradient();
                }
                written
            }
            Err(SolverError::Overflow) => {
                self.meter.gradient();
                fits = false;
                false
            }
            Err(error) => return Err(error),
        };

        // The rows once for the slopes, a variable at a time, and once for
        // their slacks.
        self.meter.rows(2);
        let mut gap = zero.widen();
        let mut visited = 0_u32;
        for (j, &size) in sizes.iter().enumerate() {
            if poll_cancelled(self.ctx, visited) {
                return Err(SolverError::Cancelled);
            }
            visited = visited.wrapping_add(1);
            if !fits && !self.every {
                return Ok(None);
            }
            let gradient = element(self.gradient, j)?;
            let mut slope = gradient.widen();
            let mut terms = if written {
                size.widen()
            } else {
                magnitude(gradient)
            };
            for i in 0..rows.count() {
                let price = element(rows.prices, i)?;
                let a = rows.a.get(i, j)?;
                slope = P::Scalar::wide_add_product(slope, a, price);
                terms = add_magnitude(terms, a, price);
            }
            let slope = value(P::Scalar::narrow(slope));
            let terms = value(P::Scalar::narrow_up(terms));
            let xj = element(self.x, j)?;
            let lower = element(self.lower, j)?;
            let upper = element(self.upper, j)?;
            // The room toward the end the slope points away from.
            let room = if slope.is_some_and(|slope| slope > zero) {
                difference(xj, lower)
            } else {
                difference(upper, xj)
            };
            match (slope, terms, room, difference(upper, lower)) {
                (Some(slope), Some(terms), Some(room), Some(width)) => {
                    gap = if slope > zero {
                        P::Scalar::wide_add_product(gap, slope, room)
                    } else {
                        P::Scalar::wide_sub_product(gap, slope, room)
                    };
                    let margin = P::Scalar::rounding_allowance(terms, units);
                    gap = P::Scalar::wide_add_product(gap, margin, width);
                }
                _ => fits = false,
            }
        }

        for i in 0..rows.count() {
            if poll_cancelled(self.ctx, visited) {
                return Err(SolverError::Cancelled);
            }
            visited = visited.wrapping_add(1);
            let price = element(rows.prices, i)?;
            let b = element(rows.b, i)?;
            let mut slack = b.widen();
            let mut terms = magnitude(b);
            for (j, &xj) in self.x.iter().enumerate() {
                let a = rows.a.get(i, j)?;
                slack = P::Scalar::wide_sub_product(slack, a, xj);
                terms = add_magnitude(terms, a, xj);
            }
            let slack = value(P::Scalar::narrow_up(slack));
            let terms = value(P::Scalar::narrow_up(terms));
            match (slack, terms) {
                (Some(slack), Some(terms)) => {
                    gap = P::Scalar::wide_add_product(gap, price, slack);
                    let margin = P::Scalar::rounding_allowance(terms, units);
                    gap = P::Scalar::wide_add_product(gap, margin, price);
                }
                // A row without a price adds nothing, whatever its size.
                _ => fits &= price.is_zero(),
            }
        }

        let gap = match P::Scalar::narrow_up(gap) {
            Narrowed::Below => Some(zero),
            within => value(within).map(|gap| if gap > zero { gap } else { zero }),
        };
        Ok(gap.filter(|_| fits))
    }
}
