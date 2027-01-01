//! The steps of [`Step::PerVariable`](loeres::Step) for both device kernels
//! (RFC 081 §6, Amendment 10), made once, before the loop.
//!
//! The cluster kernels have the same rules over their own storage. A box solve
//! passes a matrix of no rows.

use loeres::{
    AccumulateScalar, BoxBounds, DivisibleScalar, Fault, FiniteScalar, Input, InputFault,
    MatrixAccess, MetricScalar, SlopeFact, SlopeQuery, SolverError,
};

use super::stopping::value;

/// The step of each variable, as a kernel takes it.
#[derive(Copy, Clone)]
pub(super) enum Stride<'a, S> {
    /// One for all.
    Uniform(S),
    /// Each its own.
    PerVariable(&'a [S]),
}

impl<S: Copy> Stride<'_, S> {
    /// The step of variable `j`.
    pub(super) fn at(self, j: usize) -> Result<S, SolverError> {
        match self {
            Self::Uniform(step) => Ok(step),
            Self::PerVariable(steps) => steps
                .get(j)
                .copied()
                .ok_or(SolverError::InternalInvariantViolation),
        }
    }
}

/// `a·d`, as the projection moves a variable of step `d` for a coefficient `a`;
/// `None` where it does not fit.
pub(super) fn weighted<S>(a: S, d: S) -> Option<S>
where
    S: FiniteScalar + MetricScalar + AccumulateScalar,
{
    value(S::narrow(S::wide_add_product(S::zero().widen(), a, d)))
}

/// Write the step of each variable into `steps`, of length `n`, and into
/// `norms`, of the length `m` of `a`'s rows, each row's `Σⱼ (aᵢⱼ dⱼ) aᵢⱼ`.
///
/// `norms` holds, on the way, each row's weight over the variables the
/// objective gave a step, from which the others take theirs.
pub(super) fn per_variable<P, A, S>(
    problem: &P,
    a: &A,
    norms: &mut [S],
    steps: &mut [S],
) -> Result<(), SolverError>
where
    P: BoxBounds<Scalar = S>,
    A: MatrixAccess<Scalar = S>,
    S: FiniteScalar + MetricScalar + DivisibleScalar + AccumulateScalar,
{
    let zero = S::zero();
    for step in steps.iter_mut() {
        *step = zero;
    }
    problem.per_variable_steps_into(steps)?;
    for (j, &step) in steps.iter().enumerate() {
        if !step.is_finite() {
            let fault = InputFault::new(Input::Step, Fault::NotFinite).at_element(j);
            return Err(SolverError::NonFiniteInput(fault));
        }
        if step < zero {
            let fault = InputFault::new(Input::Step, Fault::Negative).at_element(j);
            return Err(SolverError::InvalidInput(fault));
        }
    }

    // A variable written zero takes the smallest of what its box and its rows
    // allow (Amendment 10, rule 1). Every row's weight is found first, so that
    // none of these steps counts another.
    for (i, norm) in norms.iter_mut().enumerate() {
        *norm = row_norm(a, i, steps)?.unwrap_or(zero);
    }
    let lower = problem.lower_bounds();
    let upper = problem.upper_bounds();
    if lower.len() != steps.len() || upper.len() != steps.len() {
        return Err(SolverError::InternalInvariantViolation);
    }
    for (j, (slot, (&low, &high))) in steps.iter_mut().zip(lower.iter().zip(upper)).enumerate() {
        if !slot.is_zero() {
            continue;
        }
        let mut least: Option<S> = None;
        // A candidate that is not positive and finite, or a division that
        // fails, is left out.
        let mut consider = |candidate: Result<S, SolverError>| {
            if let Ok(found) = candidate {
                if found > zero && found.is_finite() {
                    least = Some(least.map_or(found, |held| held.min(found)));
                }
            }
        };
        let rate = problem.slope_facts(SlopeQuery::Rate { variable: j })?;
        if let SlopeFact::Quadratic { linear, .. } = rate {
            if !linear.is_zero() {
                consider(high.sub(low).checked_div(linear.abs()));
            }
        }
        for (i, &weight) in norms.iter().enumerate() {
            let coefficient = a.get(i, j)?;
            if !coefficient.is_zero() && weight > zero {
                let size = coefficient.abs();
                consider(weight.checked_div(size).and_then(|q| q.checked_div(size)));
            }
        }
        *slot = least.unwrap_or_else(S::one);
    }

    for (i, norm) in norms.iter_mut().enumerate() {
        match row_norm(a, i, steps)? {
            Some(found) if found > zero => *norm = found,
            _ => {
                let fault = InputFault::new(Input::Step, Fault::NotRepresentable).at_row(i);
                return Err(SolverError::InvalidInput(fault));
            }
        }
    }
    Ok(())
}

/// `Σⱼ (aᵢⱼ dⱼ) aᵢⱼ`, or `None` where a term or the sum does not fit.
fn row_norm<A, S>(a: &A, i: usize, steps: &[S]) -> Result<Option<S>, SolverError>
where
    A: MatrixAccess<Scalar = S>,
    S: FiniteScalar + MetricScalar + AccumulateScalar,
{
    let mut sum = S::zero().widen();
    let mut fits = true;
    for (j, &step) in steps.iter().enumerate() {
        let coefficient = a.get(i, j)?;
        match weighted(coefficient, step) {
            Some(term) => sum = S::wide_add_product(sum, term, coefficient),
            None => fits = false,
        }
    }
    Ok(value(S::narrow(sum)).filter(|_| fits))
}
