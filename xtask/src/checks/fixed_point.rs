//! RFC 041 S2 (+ S4): the device box kernel demonstrated over `Q32`, measured
//! against both the exact separable reference (`checks::exact::exact_optimum`,
//! reused as-is — no new numerical code, per the handoff) and the `f64` solve
//! of the same problem, at two precisions — `FRAC_BITS = 20` (RFC 041 S2's
//! own choice) and a second, coarser `FRAC_BITS = 12` (RFC 043 S4).
//!
//! **Not a gate, and not a reported command.** This is `#[cfg(test)]`-only,
//! exactly as the handoff says is the right home for the comparison: there is
//! nothing here `cargo xtask check` or `release-gate` should run, and no LP- or
//! bench-style figure is pinned (RFC 041 §3.2 asks for a measurement, not a
//! threshold).
//!
//! **The failure mode under hunt is a wrong answer that converges.** A box
//! kernel clamps to its bounds every iteration, so saturation at the bounds
//! may be benign — that is a hypothesis, and this module measures it rather
//! than asserting it, on a random corpus of separable box QPs.
//!
//! **The converged-but-wrong threshold is expressed in quantization steps,
//! not an absolute constant (RFC 043 S4, Amendment 3).** An absolute `1e-3`
//! was RFC 041 S2's original choice; at `FRAC_BITS = 20` that is comfortably
//! above the `≈47`-step worst deviation this module measures, but the *same*
//! `47` steps at `FRAC_BITS = 12` is `≈1.1e-2` — eleven times past `1e-3` —
//! which would misread a coarser, equally-good answer as wrong. `fn
//! quantization_step` and `WRONG_ANSWER_STEP_THRESHOLD` below replace the old
//! absolute guard with one stated relative to each precision's own step.

#![cfg(test)]

use loeres::{
    BaseScalar, BoxBounds, Fault, FiniteScalar, Input, InputFault, NoInequalities, Objective,
    OrderedScalar, SolverError, VectorAccess,
};
use loeres_backend_static::array::FixedVector;

use super::exact::{DenseQp, exact_optimum};

const N: usize = 3;

/// A separable box QP: `f(x) = ½ Σ qᵢ(xᵢ − cᵢ)²`, gradient `qᵢ(xᵢ − cᵢ)`,
/// generic over the scalar so the identical problem can be solved in `Q` and
/// in `f64` (the second reference).
struct BoxQuadratic<S> {
    lower: FixedVector<S, N>,
    upper: FixedVector<S, N>,
    quadratic_diag: [S; N],
    center: [S; N],
    step_scale: S,
}

impl<S: BaseScalar> Objective for BoxQuadratic<S> {
    type Scalar = S;

    fn variables(&self) -> usize {
        N
    }

    fn gradient_into(&self, x: &[S], grad: &mut [S]) -> Result<(), SolverError> {
        for (i, (gi, &xi)) in grad.iter_mut().zip(x).enumerate() {
            *gi = self.quadratic_diag[i].mul(xi.sub(self.center[i]));
        }
        Ok(())
    }
}

impl<S: BaseScalar + FiniteScalar + OrderedScalar> BoxBounds for BoxQuadratic<S> {
    type Inequalities = NoInequalities;

    fn lower_bounds(&self) -> &[S] {
        self.lower.as_slice()
    }

    fn upper_bounds(&self) -> &[S] {
        self.upper.as_slice()
    }

    fn validate(&self) -> Result<(), SolverError> {
        for i in 0..N {
            let lo = self.lower.get(i)?;
            let hi = self.upper.get(i)?;
            if !lo.is_finite() || !hi.is_finite() {
                let fault = InputFault::new(Input::LowerBound, Fault::NotFinite);
                return Err(SolverError::NonFiniteInput(fault));
            }
            if lo > hi {
                let fault = InputFault::new(Input::LowerBound, Fault::LowerAboveUpper);
                return Err(SolverError::InvalidInput(fault));
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests;
