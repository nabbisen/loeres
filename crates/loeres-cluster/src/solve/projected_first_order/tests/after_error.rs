//! RFC 078 §3.5: after any error `x` is the last completed iterate, or the
//! initial guess. The box kernel has no buffer to restore from, so a step
//! checks every value it will use before it writes any coordinate.

use std::cell::Cell;

use super::*;
use loeres::validation::ValidationScope;

/// Gradient `(1, 1)` until call `bad`, then `(1, NaN)`.
struct Failing {
    lo: DenseVector<f64>,
    hi: DenseVector<f64>,
    calls: Cell<u32>,
    bad: u32,
}

impl Objective for Failing {
    type Scalar = f64;
    fn variables(&self) -> usize {
        2
    }
    fn gradient_into(&self, _: &[f64], grad: &mut [f64]) -> Result<(), SolverError> {
        self.calls.set(self.calls.get() + 1);
        let second = if self.calls.get() >= self.bad {
            f64::NAN
        } else {
            1.0
        };
        grad.copy_from_slice(&[1.0, second]);
        Ok(())
    }
}

impl BoxBounds for Failing {
    type Inequalities = NoInequalities;
    fn lower_bounds(&self) -> &[f64] {
        self.lo.as_slice()
    }
    fn upper_bounds(&self) -> &[f64] {
        self.hi.as_slice()
    }
}

impl Stepped for Failing {
    fn step(&self) -> f64 {
        0.5
    }
}

/// The result and the bits of `x`, under `policy`.
fn solve(
    hi: [f64; 2],
    x0: [f64; 2],
    bad: u32,
    policy: ClusterValidationPolicy,
) -> (Result<(), SolverError>, Vec<u64>) {
    let problem = Failing {
        lo: dv(&[-10.0, -10.0]),
        hi: dv(&hi),
        calls: Cell::new(0),
        bad,
    };
    let mut x = dv(&x0);
    let mut workspace = ClusterProjectedFirstOrderWorkspace::new(2).unwrap();
    let result = solve_stepped(
        &problem,
        &mut x,
        &mut workspace,
        &cfg(10, 1e-9),
        &ctx(policy),
    );
    let after = (0..2).map(|i| x.get(i).unwrap().to_bits()).collect();
    (result.map(|_| ()), after)
}

fn bits(values: [f64; 2]) -> Vec<u64> {
    values.map(f64::to_bits).to_vec()
}

#[test]
fn a_step_that_fails_writes_no_coordinate() {
    for (bad, completed) in [(1, [0.0, 0.0]), (3, [-1.0, -1.0])] {
        let outcome = solve(
            [10.0, 10.0],
            [0.0, 0.0],
            bad,
            ClusterValidationPolicy::ValidateAllInputs,
        );
        assert_eq!(
            outcome,
            (Err(SolverError::NumericalDomain), bits(completed)),
            "bad call = {bad}"
        );
    }
}

/// Under `TrustedByCaller` a bound or a coordinate of `x` that is not finite is
/// met by the step itself, at the second coordinate here.
#[test]
fn a_step_that_meets_a_trusted_non_finite_value_writes_no_coordinate() {
    let trust = ClusterValidationPolicy::TrustedByCaller(TrustedByCaller::caller_assertion(
        ValidationScope::ALL,
        TrustToken::new(1),
        None,
    ));
    for (hi, x0) in [
        ([10.0, f64::NAN], [0.0, 0.0]),
        ([10.0, 10.0], [0.0, f64::NAN]),
    ] {
        assert_eq!(
            solve(hi, x0, u32::MAX, trust),
            (Err(SolverError::NumericalDomain), bits(x0)),
            "{hi:?} {x0:?}"
        );
    }
}
