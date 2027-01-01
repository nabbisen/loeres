//! The steps of a quadratic against the rule computed with a square root.

extern crate std;

use crate::access::{MatrixAccess, MatrixView};
use crate::dimension::{Dim2, DimensionKind};
use crate::error::{Fault, Input, InputFault, SolverError};
use crate::problem::{Objective, QuadraticObjective};
use crate::scalar::AccumulateScalar;

struct Quadratic<'a, H: MatrixAccess> {
    q: H,
    c: &'a [H::Scalar],
}

impl<H> QuadraticObjective for Quadratic<'_, H>
where
    H: MatrixAccess,
    H::Scalar: AccumulateScalar,
{
    type Hessian = H;
    fn hessian(&self) -> &H {
        &self.q
    }
    fn linear_term(&self) -> &[H::Scalar] {
        self.c
    }
}

/// `n` variables of curvature `diag`, every pair coupled by `off`, without
/// storing `n²` values.
struct Coupled<S> {
    n: usize,
    diag: S,
    off: S,
}

impl<S: crate::scalar::BaseScalar> MatrixAccess for Coupled<S> {
    type Scalar = S;
    fn dims(&self) -> Dim2 {
        Dim2 {
            rows: self.n,
            cols: self.n,
        }
    }
    fn dimension_kind(&self) -> DimensionKind {
        DimensionKind::Dynamic
    }
    fn get(&self, row: usize, col: usize) -> Result<S, SolverError> {
        Ok(if row == col { self.diag } else { self.off })
    }
}

/// Numbers in `[0, 1)`, the same at every run.
struct Draws(u64);

impl Draws {
    fn next(&mut self) -> f64 {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        (self.0 >> 11) as f64 / (1_u64 << 53) as f64
    }
}

const N: usize = 6;

/// A symmetric matrix whose variables are `10^low` to `10^high` apart in their
/// units, each pair coupled by up to `rho` of what their curvatures allow.
fn hessian(draws: &mut Draws, low: f64, high: f64, rho: f64) -> [f64; N * N] {
    let scale: [f64; N] = core::array::from_fn(|_| 10_f64.powf(low + (high - low) * draws.next()));
    let mut q = [0.0; N * N];
    for j in 0..N {
        q[j * N + j] = scale[j] * scale[j];
        for k in 0..j {
            let value = rho * (2.0 * draws.next() - 1.0) * scale[j] * scale[k];
            q[j * N + k] = value;
            q[k * N + j] = value;
        }
    }
    q
}

/// `1 / (Qⱼⱼ sⱼ)`, with a square root.
fn by_the_rule(q: &[f64], j: usize) -> f64 {
    let mut s = 1.0;
    for k in 0..N {
        if k != j && q[j * N + k] != 0.0 && q[k * N + k] > 0.0 {
            let ratio = q[j * N + k].abs() / (q[j * N + j] * q[k * N + k]).sqrt();
            s += ratio.min(1.0);
        }
    }
    1.0 / (q[j * N + j] * s)
}

#[test]
fn over_floating_point_the_steps_are_the_rule_s_to_rounding() -> Result<(), SolverError> {
    let mut draws = Draws(0x57E9);
    for case in 0..2_000 {
        let rho = [1.0, 0.99, 0.5, 1e-3, 1e-6][case % 5];
        let q = hessian(&mut draws, -3.0, 3.0, rho);
        let problem = Quadratic {
            q: MatrixView::from_row_major(&q, N, N)?,
            c: &[0.0; N],
        };
        let mut steps = [0.0_f64; N];
        problem.per_variable_steps_into(&mut steps)?;
        for (j, &step) in steps.iter().enumerate() {
            let off = step / by_the_rule(&q, j) - 1.0;
            assert!(off.abs() < 1e-13, "case {case} variable {j}: {off:e}");
        }

        let single = q.map(|v| v as f32);
        let problem = Quadratic {
            q: MatrixView::from_row_major(&single, N, N)?,
            c: &[0.0_f32; N],
        };
        let mut steps = [0.0_f32; N];
        problem.per_variable_steps_into(&mut steps)?;
        let held = single.map(f64::from);
        for (j, &step) in steps.iter().enumerate() {
            let off = f64::from(step) / by_the_rule(&held, j) - 1.0;
            assert!(off.abs() < 1e-6, "case {case} variable {j}: {off:e}");
        }
    }
    Ok(())
}

/// A thousand variables, each coupled to every other by a millionth: the sum of
/// the ratios is `0.000999`, and each ratio is found in full.
#[test]
fn a_weak_coupling_is_counted_for_what_it_is() -> Result<(), SolverError> {
    const VARIABLES: usize = 1_000;
    let linear = [0.0_f64; VARIABLES];
    let problem = Quadratic {
        q: Coupled {
            n: VARIABLES,
            diag: 1.0_f64,
            off: 1e-6,
        },
        c: &linear,
    };
    let mut steps = [0.0_f64; VARIABLES];
    problem.per_variable_steps_into(&mut steps)?;
    let exact = 1.0 / (1.0 + 999.0 * 1e-6);
    assert!(steps.iter().all(|step| (step / exact - 1.0).abs() < 1e-12));

    let linear = [0.0_f32; VARIABLES];
    let problem = Quadratic {
        q: Coupled {
            n: VARIABLES,
            diag: 1.0_f32,
            off: 1e-6,
        },
        c: &linear,
    };
    let mut steps = [0.0_f32; VARIABLES];
    problem.per_variable_steps_into(&mut steps)?;
    // The rounding of a sum of a thousand terms in `f32`. A ratio cut off at
    // twelve iterations would give 0.80 of the step.
    let most = 1_000.0 * f64::from(f32::EPSILON);
    assert!(
        steps
            .iter()
            .all(|&step| (f64::from(step) / exact - 1.0).abs() < most)
    );
    Ok(())
}

#[test]
fn a_variable_without_curvature_is_left_to_the_solve() -> Result<(), SolverError> {
    let q = [4.0, 0.0, 2.0, 0.0, 0.0, 0.0, 2.0, 0.0, 1.0];
    let problem = Quadratic {
        q: MatrixView::from_row_major(&q, 3, 3)?,
        c: &[0.0; 3],
    };
    let mut steps = [9.0_f64; 3];
    problem.per_variable_steps_into(&mut steps)?;
    // The coupling of 2 against curvatures of 4 and 1 is a full one.
    assert_eq!(steps, [1.0 / 8.0, 0.0, 1.0 / 2.0]);
    Ok(())
}

/// An objective that writes nothing of its own.
struct Custom;

impl Objective for Custom {
    type Scalar = f64;
    fn variables(&self) -> usize {
        1
    }
    fn gradient_into(&self, _: &[f64], _: &mut [f64]) -> Result<(), SolverError> {
        Ok(())
    }
}

#[test]
fn an_objective_without_the_method_has_no_steps() {
    let refused = InputFault::new(Input::Step, Fault::Unavailable);
    assert_eq!(
        Custom.per_variable_steps_into(&mut [0.0]),
        Err(SolverError::InvalidInput(refused))
    );
}

#[test]
fn a_step_the_type_cannot_hold_names_its_variable() -> Result<(), SolverError> {
    let refused = InputFault::new(Input::Step, Fault::NotRepresentable).at_element(1);
    // `1 / q` is past the end of `f64`.
    let q = [1.0, 0.0, 0.0, 5e-324];
    let problem = Quadratic {
        q: MatrixView::from_row_major(&q, 2, 2)?,
        c: &[0.0; 2],
    };
    assert_eq!(
        problem.per_variable_steps_into(&mut [0.0; 2]),
        Err(SolverError::InvalidInput(refused))
    );
    Ok(())
}

#[cfg(feature = "fixed-point-hooks")]
mod fixed {
    use super::*;
    use crate::scalar::Q32;

    type Q16 = Q32<16>;
    const ONE: f64 = 65_536.0;

    fn raw(value: f64) -> Q16 {
        Q16::from_raw((value * ONE).round() as i32)
    }

    /// The step is the rule's or smaller, but for what rounding can add: a unit
    /// a coupling in `sⱼ`. A weak coupling counts for more than it is.
    #[test]
    fn over_fixed_point_a_step_is_not_above_the_rule_s_beyond_rounding() -> Result<(), SolverError>
    {
        let mut draws = Draws(0x16);
        for case in 0..4_000 {
            let rho = [1.0, 0.99, 0.5, 1e-3, 1e-6][case % 5];
            let q = hessian(&mut draws, -1.5, 1.5, rho).map(raw);
            let held = q.map(|v| f64::from(v.to_raw()) / ONE);
            let problem = Quadratic {
                q: MatrixView::from_row_major(&q, N, N)?,
                c: &[Q16::from_raw(0); N],
            };
            let mut steps = [Q16::from_raw(0); N];
            problem.per_variable_steps_into(&mut steps)?;
            for (j, step) in steps.iter().enumerate() {
                let found = f64::from(step.to_raw());
                let exact = by_the_rule(&held, j) * ONE;
                let most = exact * (1.0 + N as f64 / ONE);
                // `sⱼ` is at most `N` where the rule's is at least one.
                let least = exact / N as f64 - 2.0;
                assert!(
                    found <= most && found >= least,
                    "case {case} variable {j}: {found} for {exact}"
                );
            }
        }
        Ok(())
    }

    /// `1 / 2⁻¹⁶` does not fit `Q32<16>`.
    #[test]
    fn a_step_past_the_range_is_refused() -> Result<(), SolverError> {
        let q = [Q16::from_raw(1)];
        let problem = Quadratic {
            q: MatrixView::from_row_major(&q, 1, 1)?,
            c: &[Q16::from_raw(0)],
        };
        let refused = InputFault::new(Input::Step, Fault::NotRepresentable).at_element(0);
        assert_eq!(
            problem.per_variable_steps_into(&mut [Q16::from_raw(0)]),
            Err(SolverError::InvalidInput(refused))
        );
        Ok(())
    }
}

/// A diagonal that is not finite breaks a caller's promise that it is: it is the
/// numerical domain, as it is from a solve's loop, and not a step the type
/// cannot hold.
#[test]
fn a_diagonal_that_is_not_finite_is_the_numerical_domain() {
    for bad in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        let q = [1.0, 0.0, 0.0, bad];
        let view = MatrixView::from_row_major(&q, 2, 2);
        let problem = Quadratic {
            q: view.expect("two by two"),
            c: &[0.0; 2],
        };
        let mut steps = [0.0; 2];
        let refused = problem.per_variable_steps_into(&mut steps);
        assert_eq!(refused, Err(SolverError::NumericalDomain), "{bad}");
    }
}
