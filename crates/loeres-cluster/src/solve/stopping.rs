//! The test of `converged` (RFC 081 §3), for both cluster kernels.
//!
//! A variable is judged by its slope `r_j = ∂f/∂x_j + Σ a_ij λ_i`, how the
//! objective changes as `x_j` alone moves, with the prices `λ_i ≥ 0` of the
//! rows at their limits. A row has one price, the same for every variable, and
//! it is zero unless the row's slack is at most
//! `projection_tolerance + tolerance · |a_ij|` for every `a_ij` that is not zero
//! (RFC 081 §0.6).
//!
//! The device kernels have the same test over their own storage; this one also
//! polls for cancellation, between variables and between passes, and is held to
//! a deadline and a work limit (RFC 083): what it reads is counted, and a pass
//! of the refinement and a gradient a custom objective is asked for do not
//! start once a limit is reached. **A test cut short has not passed.** A box
//! solve passes a matrix of no rows.
//!
//! **A value that does not fit or is not finite fails the test. It is never an
//! error.** Only an error of the objective or of a matrix access is returned.

mod bound;

use loeres::{
    AccumulateScalar, BaseScalar, DivisibleScalar, FiniteScalar, MatrixAccess, MetricScalar,
    Narrowed, Objective, OrderedScalar, SlopeFact, SlopeQuery, SolverError,
};

use crate::solve::ClusterExecutionContext;
use crate::solve::meter::Meter;

/// How often the prices are moved when the test fails at a point that has
/// stopped.
const REFINEMENT_PASSES: u32 = 16;
/// Units of `|c_j|` that rounding may explain in a priced linear variable.
const LINEAR_UNITS: u32 = 8;
/// Units of `Σ |a_ij| λ_i` that rounding may explain: a price carries the
/// projection's error too.
const PRICE_UNITS: u32 = 64;
/// Units of `|b_i| + Σ |a_ij x_j|` that rounding may explain in the shortfall
/// of a row the projection holds.
const HELD_UNITS: u32 = 8;

/// The number types a test is made over.
pub(super) trait Scalar: FiniteScalar + MetricScalar + AccumulateScalar {}
impl<S: FiniteScalar + MetricScalar + AccumulateScalar> Scalar for S {}

/// Whether cancellation was requested, asked every `poll_interval` items.
pub(super) fn poll_cancelled(ctx: &ClusterExecutionContext, index: u32) -> bool {
    let poll = ctx.poll_interval();
    (poll == 0 || index % poll == 0) && ctx.is_cancelled()
}

/// The value, where it fits and is finite.
pub(super) fn value<S: Scalar>(narrowed: Narrowed<S>) -> Option<S> {
    match narrowed {
        Narrowed::Within(value) if value.is_finite() => Some(value),
        _ => None,
    }
}

/// Whether a wide value is at most zero, rounded up so that it is not
/// understated.
fn not_above_zero<S: Scalar>(wide: S::Wide) -> bool {
    match S::narrow_up(wide) {
        Narrowed::Within(value) => value <= S::zero(),
        Narrowed::Below => true,
        Narrowed::Above => false,
    }
}

/// `acc + |a·b|`.
pub(super) fn add_magnitude<S: Scalar>(acc: S::Wide, a: S, b: S) -> S::Wide {
    if (a >= S::zero()) == (b >= S::zero()) {
        S::wide_add_product(acc, a, b)
    } else {
        S::wide_sub_product(acc, a, b)
    }
}

fn element<S: Copy>(values: &[S], index: usize) -> Result<S, SolverError> {
    values
        .get(index)
        .copied()
        .ok_or(SolverError::InternalInvariantViolation)
}

fn set<S>(values: &mut [S], index: usize, value: S) -> Result<(), SolverError> {
    let slot = values
        .get_mut(index)
        .ok_or(SolverError::InternalInvariantViolation)?;
    *slot = value;
    Ok(())
}

/// The rows `A x ≤ b`, with the price of each.
pub(super) struct Rows<'a, A, S> {
    pub(super) a: &'a A,
    pub(super) b: &'a [S],
    /// The projection's multipliers, then the prices made of them.
    pub(super) prices: &'a mut [S],
}

impl<A, S> Rows<'_, A, S>
where
    S: Scalar,
    A: MatrixAccess<Scalar = S>,
{
    fn count(&self) -> usize {
        self.b.len()
    }

    /// `b_i − a_iᵀx`, rounded up; `None` where it does not fit.
    fn slack(&self, x: &[S], i: usize) -> Result<Option<S>, SolverError> {
        let mut wide = element(self.b, i)?.widen();
        for (j, &xj) in x.iter().enumerate() {
            wide = S::wide_sub_product(wide, self.a.get(i, j)?, xj);
        }
        Ok(value(S::narrow_up(wide)))
    }

    /// Whether every row the projection holds, one with `λ_i > 0`, is at its
    /// limit: its shortfall `b_i − a_iᵀx` is at most `tolerance`, or no more
    /// than rounding explains, 8 units of `|b_i| + Σ |a_ij x_j|` (RFC 081 §0.7).
    /// The prices here are the projection's multipliers.
    ///
    /// A shortfall that does not fit is a row not met, never an error, and a
    /// magnitude that does not fit gives no allowance.
    ///
    /// Cancellation is polled between rows.
    pub(super) fn held_met(
        &self,
        x: &[S],
        tolerance: S,
        ctx: &ClusterExecutionContext,
        meter: &Meter<'_>,
    ) -> Result<bool, SolverError> {
        meter.rows(1);
        let zero = S::zero();
        let mut met = true;
        let mut polled = 0_u32;
        for i in 0..self.count() {
            if poll_cancelled(ctx, polled) {
                return Err(SolverError::Cancelled);
            }
            polled = polled.wrapping_add(1);
            let held = element(self.prices, i)? > zero;
            if !held {
                continue;
            }
            let b = element(self.b, i)?;
            let mut short = b.widen();
            let mut size = magnitude(b);
            for (j, &xj) in x.iter().enumerate() {
                let a = self.a.get(i, j)?;
                short = S::wide_sub_product(short, a, xj);
                size = add_magnitude(size, a, xj);
            }
            let size = value(S::narrow_up(size));
            let close = value(S::narrow_up(short)).is_some_and(|short| {
                short <= tolerance
                    || size.is_some_and(|size| short <= S::rounding_allowance(size, HELD_UNITS))
            });
            met &= close;
        }
        Ok(met)
    }

    /// Whether no row is broken by more than `tolerance`.
    pub(super) fn met(
        &self,
        x: &[S],
        tolerance: S,
        meter: &Meter<'_>,
    ) -> Result<bool, SolverError> {
        meter.rows(1);
        let mut met = true;
        for i in 0..self.count() {
            let mut wide = S::zero().widen();
            for (j, &xj) in x.iter().enumerate() {
                wide = S::wide_add_product(wide, self.a.get(i, j)?, xj);
            }
            met &= match S::narrow_up(S::wide_sub(wide, element(self.b, i)?)) {
                Narrowed::Within(broken) => broken <= tolerance,
                Narrowed::Below => true,
                Narrowed::Above => false,
            };
        }
        Ok(met)
    }
}

/// The point to be judged and what it is judged against.
pub(super) struct Judge<'a, P: Objective + ?Sized> {
    pub(super) objective: &'a P,
    pub(super) x: &'a [P::Scalar],
    /// `∇f(x)`.
    pub(super) gradient: &'a [P::Scalar],
    pub(super) lower: &'a [P::Scalar],
    pub(super) upper: &'a [P::Scalar],
    pub(super) tolerance: P::Scalar,
    pub(super) projection_tolerance: P::Scalar,
    /// The step is within `tolerance`, or this is the last iteration.
    pub(super) stopped: bool,
    /// Do all the work, whatever it finds (RFC 078 §3.4).
    pub(super) every: bool,
    pub(super) ctx: &'a ClusterExecutionContext,
    pub(super) meter: &'a Meter<'a>,
}

impl<P> Judge<'_, P>
where
    P: Objective + ?Sized,
    P::Scalar: Scalar,
{
    /// Whether a row of this slack is at its limit for a coefficient `a`:
    /// `slack ≤ projection_tolerance + tolerance · |a|`.
    fn counts(&self, slack: P::Scalar, a: P::Scalar) -> bool {
        let wide = P::Scalar::wide_sub(slack.widen(), self.projection_tolerance);
        let wide = if a >= P::Scalar::zero() {
            P::Scalar::wide_sub_product(wide, a, self.tolerance)
        } else {
            P::Scalar::wide_add_product(wide, a, self.tolerance)
        };
        not_above_zero::<P::Scalar>(wide)
    }

    /// `start + Σ a_ij λ_i` and `Σ |a_ij| λ_i`, over the rows with a price.
    #[allow(clippy::type_complexity)]
    fn priced<A>(
        &self,
        rows: &Rows<'_, A, P::Scalar>,
        j: usize,
        start: P::Scalar,
    ) -> Result<(Option<P::Scalar>, Option<P::Scalar>), SolverError>
    where
        A: MatrixAccess<Scalar = P::Scalar>,
    {
        self.meter.column();
        let mut slope = start.widen();
        let mut size = P::Scalar::zero().widen();
        for i in 0..rows.count() {
            let price = element(rows.prices, i)?;
            let a = rows.a.get(i, j)?;
            if price.is_zero() {
                continue;
            }
            slope = P::Scalar::wide_add_product(slope, a, price);
            size = if a >= P::Scalar::zero() {
                P::Scalar::wide_add_product(size, a, price)
            } else {
                P::Scalar::wide_sub_product(size, a, price)
            };
        }
        Ok((
            value(P::Scalar::narrow(slope)),
            value(P::Scalar::narrow_up(size)),
        ))
    }

    /// Whether every variable passes. It stops at the first that does not,
    /// which `last_failed` then names, so that it is tried first next time.
    ///
    /// `trial` and `trial_gradient` are scratch of length `n`: a variable is
    /// moved in a copy, and `x` is never written.
    pub(super) fn variables<A>(
        &self,
        rows: &Rows<'_, A, P::Scalar>,
        trial: &mut [P::Scalar],
        trial_gradient: &mut [P::Scalar],
        last_failed: &mut usize,
    ) -> Result<bool, SolverError>
    where
        A: MatrixAccess<Scalar = P::Scalar>,
    {
        let n = self.x.len();
        // A custom objective costs a gradient for each variable tried, so it
        // is judged only once the point has stopped.
        if !self.stopped && !self.every {
            let rate = self
                .objective
                .slope_facts(SlopeQuery::Rate { variable: 0 })?;
            if !matches!(rate, SlopeFact::Quadratic { .. }) {
                return Ok(false);
            }
        }
        for (copy, &value) in trial.iter_mut().zip(self.x) {
            *copy = value;
        }
        let first = (*last_failed).min(n.saturating_sub(1));
        let mut all = true;
        let mut tried = 0_u32;
        for k in 0..n {
            if poll_cancelled(self.ctx, tried) {
                return Err(SolverError::Cancelled);
            }
            tried = tried.wrapping_add(1);
            // `first`, then the others in order.
            let j = match k {
                0 => first,
                k if k <= first => k - 1,
                k => k,
            };
            if !self.variable(rows, j, trial, trial_gradient)? {
                all = false;
                *last_failed = j;
                if !self.every {
                    break;
                }
            }
        }
        Ok(all)
    }

    /// Whether variable `j` passes: it has no more than `tolerance` of room
    /// against its slope, or what it is says so.
    fn variable<A>(
        &self,
        rows: &Rows<'_, A, P::Scalar>,
        j: usize,
        trial: &mut [P::Scalar],
        trial_gradient: &mut [P::Scalar],
    ) -> Result<bool, SolverError>
    where
        A: MatrixAccess<Scalar = P::Scalar>,
    {
        let zero = P::Scalar::zero();
        let gradient = element(self.gradient, j)?;
        let (slope, size) = self.priced(rows, j, gradient)?;
        // A slope that does not fit fails; with `every` the work below is done
        // all the same, on a slope of zero, and what it finds is dropped.
        let fits = slope.is_some() && size.is_some();
        if !fits && !self.every {
            return Ok(false);
        }
        let (slope, size) = (slope.unwrap_or(zero), size.unwrap_or(zero));
        let xj = element(self.x, j)?;
        let room = if slope > zero {
            xj.sub(element(self.lower, j)?)
        } else {
            element(self.upper, j)?.sub(xj)
        };
        let settled = slope.is_zero() || room <= self.tolerance;
        if settled && !self.every {
            return Ok(true);
        }

        let rate = self
            .objective
            .slope_facts(SlopeQuery::Rate { variable: j })?;
        let passes = if let SlopeFact::Quadratic { curvature, linear } = rate {
            self.quadratic_passes(slope, curvature, linear, size)
        } else if self.stopped || self.every {
            // The slope after a move of `tolerance` against it. A variable
            // with that little room, tried only under `every`, stops at its
            // bound: the objective is never asked for a point outside the box.
            let moved_to = if slope > zero {
                xj.sub(self.tolerance).max(element(self.lower, j)?)
            } else {
                xj.add(self.tolerance).min(element(self.upper, j)?)
            };
            set(trial, j, moved_to)?;
            let answer = self.objective.slope_facts(SlopeQuery::Value {
                variable: j,
                point: trial,
            })?;
            let moved_gradient = if let SlopeFact::Value(value) = answer {
                value
            } else if !self.meter.may_start()? {
                // The test is cut short, and has not passed.
                set(trial, j, xj)?;
                return Ok(false);
            } else {
                self.meter.gradient();
                self.objective.gradient_into(trial, trial_gradient)?;
                element(trial_gradient, j)?
            };
            set(trial, j, xj)?;
            match self.priced(rows, j, moved_gradient)?.0 {
                // The move shows no curvature: only a price excuses.
                Some(moved) if moved == slope => {
                    !size.is_zero() && self.within_rounding(slope, size, zero)
                }
                Some(moved) if slope > zero => moved <= zero,
                Some(moved) => moved >= zero,
                None => false,
            }
        } else {
            false
        };
        Ok(fits && (settled || passes))
    }

    /// `|slope| ≤ Q_jj · tolerance` for a variable with curvature, without
    /// rounding the product, and nothing excused. Without curvature the slope
    /// is the cost and the prices: what rounding can put into that balance, and
    /// nothing where there is no price.
    fn quadratic_passes(
        &self,
        slope: P::Scalar,
        curvature: P::Scalar,
        linear: P::Scalar,
        size: P::Scalar,
    ) -> bool {
        if !curvature.is_finite() || !linear.is_finite() {
            false
        } else if curvature.is_zero() {
            !size.is_zero() && self.within_rounding(slope, size, linear.abs())
        } else {
            let wide = P::Scalar::wide_sub_product(magnitude(slope), curvature, self.tolerance);
            not_above_zero::<P::Scalar>(wide)
        }
    }

    /// `|slope|` is within 8 units of `linear` and 64 of the price terms.
    fn within_rounding(&self, slope: P::Scalar, size: P::Scalar, linear: P::Scalar) -> bool {
        let mut wide = magnitude(slope);
        // A custom objective has no term of its own: `linear` is zero, and a
        // fixed-point unit of nothing is still a step, so it is left out.
        if !linear.is_zero() {
            let allowance = P::Scalar::rounding_allowance(linear, LINEAR_UNITS);
            wide = P::Scalar::wide_sub(wide, allowance);
        }
        let allowance = P::Scalar::rounding_allowance(size, PRICE_UNITS);
        not_above_zero::<P::Scalar>(P::Scalar::wide_sub(wide, allowance))
    }

    /// Turn the projection's multipliers into prices, in the objective's units:
    /// the step moves `x` by `−step · ∇f`, and the projection moves it back by
    /// `−Σ λ_i a_i`, so at a point that stays `∇f + Σ (λ_i / step) a_i = 0`
    /// inside the box. With a step per variable, `None`, the step is in both
    /// moves and the multipliers are the prices. A price that does not fit is
    /// zero, and so is that of a row which is not at its limit for every
    /// variable in it, or has none.
    pub(super) fn price_rows<A>(
        &self,
        rows: &mut Rows<'_, A, P::Scalar>,
        uniform: Option<P::Scalar>,
    ) -> Result<(), SolverError>
    where
        A: MatrixAccess<Scalar = P::Scalar>,
        P::Scalar: DivisibleScalar,
    {
        self.meter.rows(2);
        let zero = P::Scalar::zero();
        for i in 0..rows.count() {
            let multiplier = element(rows.prices, i)?;
            let price = match uniform.map_or(Ok(multiplier), |step| multiplier.checked_div(step)) {
                Ok(price) if price.is_finite() && price > zero => price,
                _ => zero,
            };
            // A slack that does not fit is not at its limit.
            let slack = rows.slack(self.x, i)?;
            let mut within = true;
            let mut any = false;
            for j in 0..self.x.len() {
                let a = rows.a.get(i, j)?;
                any |= !a.is_zero();
                within &= self.at_limit(slack, a);
            }
            let counts = any && within;
            set(rows.prices, i, if counts { price } else { zero })?;
        }
        Ok(())
    }

    /// Whether a row of this slack is at its limit for `a`, a coefficient of
    /// zero asking nothing. A slack that does not fit is at no limit.
    fn at_limit(&self, slack: Option<P::Scalar>, a: P::Scalar) -> bool {
        a.is_zero() || slack.is_some_and(|slack| self.counts(slack, a))
    }

    /// Whether `x_j` is farther than `tolerance` from both its bounds.
    fn inside(&self, j: usize) -> Result<bool, SolverError> {
        let xj = element(self.x, j)?;
        Ok(xj.sub(element(self.lower, j)?) > self.tolerance
            && element(self.upper, j)?.sub(xj) > self.tolerance)
    }

    /// Move the prices of the rows at their limits to cancel the slopes of the
    /// variables strictly inside their bounds, 16 times over. Any non-negative
    /// prices make a valid test, so this cannot make a wrong `converged`.
    ///
    /// `slopes` is scratch of length `n`. Where a slope leaves the range the
    /// refinement ends, and the test that follows fails on that variable. With
    /// `every`, all 16 passes run whatever happens. A pass does not start once
    /// a limit is reached, which the meter then names.
    pub(super) fn refine<A>(
        &self,
        rows: &mut Rows<'_, A, P::Scalar>,
        slopes: &mut [P::Scalar],
    ) -> Result<(), SolverError>
    where
        A: MatrixAccess<Scalar = P::Scalar>,
        P::Scalar: DivisibleScalar,
    {
        for (j, slot) in slopes.iter_mut().enumerate() {
            let gradient = element(self.gradient, j)?;
            match self.priced(rows, j, gradient)?.0 {
                Some(slope) => *slot = slope,
                None if self.every => *slot = gradient,
                None => return Ok(()),
            }
        }
        for _ in 0..REFINEMENT_PASSES {
            if self.ctx.is_cancelled() {
                return Err(SolverError::Cancelled);
            }
            if !self.meter.may_start()? {
                return Ok(());
            }
            self.meter.rows(3);
            for i in 0..rows.count() {
                if !self.move_price(rows, i, slopes)? && !self.every {
                    return Ok(());
                }
            }
        }
        Ok(())
    }

    /// One row of one pass: `λ_i ← max(0, λ_i − Σ a_ij r_j / Σ a_ij²)` over the
    /// variables inside their bounds, and the slopes that follow. `false` where
    /// a slope leaves the range.
    ///
    /// A row not at its limit has no price and takes none. It, a row with no
    /// variable inside its bounds, and one whose quotient does not fit keep
    /// their price: the same reads are made of them, and the change is zero.
    fn move_price<A>(
        &self,
        rows: &mut Rows<'_, A, P::Scalar>,
        i: usize,
        slopes: &mut [P::Scalar],
    ) -> Result<bool, SolverError>
    where
        A: MatrixAccess<Scalar = P::Scalar>,
        P::Scalar: DivisibleScalar,
    {
        let zero = P::Scalar::zero();
        let slack = rows.slack(self.x, i)?;
        let mut within = true;
        let mut against = zero.widen();
        let mut norm = zero.widen();
        for (j, &slope) in slopes.iter().enumerate() {
            let a = rows.a.get(i, j)?;
            within &= self.at_limit(slack, a);
            if self.inside(j)? {
                against = P::Scalar::wide_add_product(against, a, slope);
                norm = P::Scalar::wide_add_product(norm, a, a);
            }
        }
        let against = value(P::Scalar::narrow(against));
        let norm = value(P::Scalar::narrow(norm));
        // `None` with no variable to move for, or a quotient that does not fit.
        let by = match (against, norm) {
            (Some(against), Some(norm)) if within => against.checked_div(norm).ok(),
            _ => None,
        };
        let old = element(rows.prices, i)?;
        let new = match by {
            None => old,
            Some(by) => match value(P::Scalar::narrow(P::Scalar::wide_sub(old.widen(), by))) {
                Some(new) => new.max(zero),
                None => zero,
            },
        };
        // Both prices are non-negative, so their difference fits.
        let change = new.sub(old);
        set(rows.prices, i, new)?;
        let mut fits = true;
        for (j, slope) in slopes.iter_mut().enumerate() {
            let a = rows.a.get(i, j)?;
            let moved = P::Scalar::wide_add_product(slope.widen(), change, a);
            match value(P::Scalar::narrow(moved)) {
                Some(moved) => *slope = moved,
                None => fits = false,
            }
        }
        Ok(fits)
    }
}

/// `|value|`, wide, without forming the negation of a minimum.
fn magnitude<S: Scalar>(value: S) -> S::Wide {
    if value >= S::zero() {
        value.widen()
    } else {
        S::wide_sub(S::zero().widen(), value)
    }
}
