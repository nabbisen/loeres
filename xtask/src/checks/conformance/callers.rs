//! What a caller outside the crates writes against the problem description (RFC
//! 082, `0.34.0` S3a handoff §8). Compiling is most of what these tests show.
//!
//! The names come from the crate roots, which re-export what the solves name.

use loeres_device::{
    BoxBounds, FixedMatrix, FixedVector, HasInequalities, LinearInequalities, NoInequalities,
    Objective, QuadraticObjective, SolverError,
};

use loeres::validation::ValidationScope;
use loeres::{DivisibleScalar, FiniteScalar, MetricScalar, ScalarOf, SlopeFact, SlopeQuery};

/// `½ xᵀQx + cᵀx` in a box with one row, written once for both crates.
pub(super) struct Portfolio {
    pub(super) q: FixedMatrix<f64, 2, 2, 4>,
    pub(super) c: FixedVector<f64, 2>,
    pub(super) lower: FixedVector<f64, 2>,
    pub(super) upper: FixedVector<f64, 2>,
    pub(super) a: FixedMatrix<f64, 1, 2, 2>,
    pub(super) b: FixedVector<f64, 1>,
}

impl Portfolio {
    pub(super) fn new() -> Self {
        Self {
            q: FixedMatrix::from_row_major_array([2.0, 0.0, 0.0, 2.0]),
            c: FixedVector::from_array([-2.0, -2.0]),
            lower: FixedVector::from_array([0.0, 0.0]),
            upper: FixedVector::from_array([2.0, 2.0]),
            a: FixedMatrix::from_row_major_array([1.0, 1.0]),
            b: FixedVector::from_array([1.0]),
        }
    }
}

impl QuadraticObjective for Portfolio {
    type Hessian = FixedMatrix<f64, 2, 2, 4>;
    fn hessian(&self) -> &Self::Hessian {
        &self.q
    }
    fn linear_term(&self) -> &[f64] {
        self.c.as_slice()
    }
}

impl BoxBounds for Portfolio {
    type Inequalities = HasInequalities;
    fn lower_bounds(&self) -> &[f64] {
        self.lower.as_slice()
    }
    fn upper_bounds(&self) -> &[f64] {
        self.upper.as_slice()
    }
}

impl LinearInequalities for Portfolio {
    type Constraints = FixedMatrix<f64, 1, 2, 2>;
    fn constraint_matrix(&self) -> &Self::Constraints {
        &self.a
    }
    fn constraint_rhs(&self) -> &[f64] {
        self.b.as_slice()
    }
}

/// `Σ (xᵢ − tᵢ)⁴ / 4` in a box: an objective that is not quadratic.
pub(super) struct Quartic {
    pub(super) target: [f64; 2],
    pub(super) lower: [f64; 2],
    pub(super) upper: [f64; 2],
}

impl Objective for Quartic {
    type Scalar = f64;

    fn variables(&self) -> usize {
        2
    }

    fn gradient_into(&self, x: &[f64], gradient: &mut [f64]) -> Result<(), SolverError> {
        for ((g, &xi), &t) in gradient.iter_mut().zip(x).zip(&self.target) {
            let d = xi - t;
            *g = d * d * d;
        }
        Ok(())
    }
}

impl BoxBounds for Quartic {
    type Inequalities = NoInequalities;
    fn lower_bounds(&self) -> &[f64] {
        &self.lower
    }
    fn upper_bounds(&self) -> &[f64] {
        &self.upper
    }
}

/// A wrapper generic over a quadratic it holds: the one extra bound is
/// `BoxBounds<Scalar = ScalarOf<P::Hessian>>`.
pub(super) struct Wrapped<P>(pub(super) P);

impl<P: QuadraticObjective> QuadraticObjective for Wrapped<P> {
    type Hessian = P::Hessian;
    fn hessian(&self) -> &Self::Hessian {
        self.0.hessian()
    }
    fn linear_term(&self) -> &[ScalarOf<P::Hessian>] {
        self.0.linear_term()
    }
    fn quadratic_gradient_into(
        &self,
        x: &[ScalarOf<P::Hessian>],
        gradient: &mut [ScalarOf<P::Hessian>],
    ) -> Result<(), SolverError> {
        self.0.quadratic_gradient_into(x, gradient)
    }
}

impl<P> BoxBounds for Wrapped<P>
where
    P: QuadraticObjective + BoxBounds<Scalar = ScalarOf<P::Hessian>>,
{
    type Inequalities = P::Inequalities;
    fn lower_bounds(&self) -> &[Self::Scalar] {
        self.0.lower_bounds()
    }
    fn upper_bounds(&self) -> &[Self::Scalar] {
        self.0.upper_bounds()
    }
    fn validate(&self) -> Result<(), SolverError> {
        self.0.validate()
    }
}

impl<P> LinearInequalities for Wrapped<P>
where
    P: QuadraticObjective
        + LinearInequalities
        + BoxBounds<Scalar = ScalarOf<P::Hessian>, Inequalities = HasInequalities>,
{
    type Constraints = P::Constraints;
    fn constraint_matrix(&self) -> &Self::Constraints {
        self.0.constraint_matrix()
    }
    fn constraint_rhs(&self) -> &[Self::Scalar] {
        self.0.constraint_rhs()
    }
}

/// A wrapper generic over any objective it holds, quadratic or not.
pub(super) struct Forwarded<P>(pub(super) P);

impl<P: Objective> Objective for Forwarded<P> {
    type Scalar = P::Scalar;
    fn variables(&self) -> usize {
        self.0.variables()
    }
    fn gradient_into(
        &self,
        x: &[P::Scalar],
        gradient: &mut [P::Scalar],
    ) -> Result<(), SolverError> {
        self.0.gradient_into(x, gradient)
    }
    fn check_convexity(
        &self,
        trusted: ValidationScope,
        scratch: &mut [P::Scalar],
        go_on: &mut dyn FnMut() -> bool,
    ) -> Result<ValidationScope, SolverError>
    where
        P::Scalar: FiniteScalar + MetricScalar,
    {
        self.0.check_convexity(trusted, scratch, go_on)
    }
    fn per_variable_steps_into(&self, steps: &mut [P::Scalar]) -> Result<(), SolverError>
    where
        P::Scalar: FiniteScalar + MetricScalar + DivisibleScalar,
    {
        self.0.per_variable_steps_into(steps)
    }
    fn slope_facts(
        &self,
        query: SlopeQuery<'_, P::Scalar>,
    ) -> Result<SlopeFact<P::Scalar>, SolverError>
    where
        P::Scalar: MetricScalar,
    {
        self.0.slope_facts(query)
    }
}

impl<P: BoxBounds> BoxBounds for Forwarded<P> {
    type Inequalities = P::Inequalities;
    fn lower_bounds(&self) -> &[P::Scalar] {
        self.0.lower_bounds()
    }
    fn upper_bounds(&self) -> &[P::Scalar] {
        self.0.upper_bounds()
    }
    fn validate(&self) -> Result<(), SolverError> {
        self.0.validate()
    }
}

#[cfg(test)]
mod tests;
