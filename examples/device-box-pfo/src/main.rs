//! Fixed-size box-constrained projected first-order solve on the edge path.
//!
//! What this example demonstrates (RFC 023 §11.3):
//!
//! - a box/bound-constrained problem over fixed-size static storage,
//! - a **caller-owned typed workspace**, sized by the shared const generic `N`
//!   so a wrong-sized workspace is a compile error rather than a runtime check,
//! - **workspace reuse across calls** — the same workspace solves three
//!   problems with no allocation between them,
//! - non-convergence at the iteration cap arriving as an `Ok` status, not an
//!   error.
//!
//! What it does **not** demonstrate: bare-metal buildability. This is a host
//! program and its own `main` uses `std`; that is permitted and changes nothing
//! about the edge crates, which are `#![no_std]` with no `alloc`. The
//! bare-metal claim belongs to `cargo xtask no-std`, which builds the edge
//! crates for `thumbv7em-none-eabihf`. What this example establishes is
//! **dependency reachability**: no server-side crate enters its graph, which
//! `cargo xtask examples` asserts against the resolved graph rather than
//! against the manifest.

use loeres::{BoxBounds, BoxConfig, NoInequalities, Objective, SolveStatus, SolverError, Step};
use loeres_backend_static::array::FixedVector;
use loeres_device::config::TimingMode;
use loeres_device::solve::{ProjectedFirstOrderWorkspace, solve_projected_first_order};

/// Problem dimension. One const generic ties the iterate, the gradient scratch,
/// and the bounds together at compile time.
const N: usize = 3;

/// Separable quadratic `f(x) = ½ Σ qᵢ (xᵢ − cᵢ)²` over a box.
///
/// Gradient `qᵢ (xᵢ − cᵢ)`; unconstrained optimum `cᵢ`; box-constrained optimum
/// `clamp(cᵢ, loᵢ, hiᵢ)`. Small and separable on purpose — the example is about
/// the calling contract, not about the objective.
struct BoxQuadratic {
    lower: FixedVector<f64, N>,
    upper: FixedVector<f64, N>,
    quadratic_diag: [f64; N],
    center: [f64; N],
}

impl BoxQuadratic {
    /// The objective value, which the solve does not need and `main` prints.
    fn objective(&self, x: &[f64]) -> f64 {
        let mut total = 0.0;
        for ((&xi, &q), &c) in x.iter().zip(&self.quadratic_diag).zip(&self.center) {
            let d = xi - c;
            total += 0.5 * q * d * d;
        }
        total
    }
}

/// What a solve needs of the objective: how many variables, and the gradient.
impl Objective for BoxQuadratic {
    type Scalar = f64;

    fn variables(&self) -> usize {
        N
    }

    fn gradient_into(&self, x: &[f64], grad: &mut [f64]) -> Result<(), SolverError> {
        // No indexing: the same panic-averse discipline the crates hold
        // themselves to (requirements PANIC-004).
        let terms = self.quadratic_diag.iter().zip(&self.center);
        for ((gi, &xi), (&q, &c)) in grad.iter_mut().zip(x).zip(terms) {
            *gi = q * (xi - c);
        }
        Ok(())
    }
}

/// The box. `NoInequalities` says there are no linear constraints besides it.
impl BoxBounds for BoxQuadratic {
    type Inequalities = NoInequalities;

    fn lower_bounds(&self) -> &[f64] {
        self.lower.as_slice()
    }

    fn upper_bounds(&self) -> &[f64] {
        self.upper.as_slice()
    }
}

/// One labelled case: a problem, a step size, a starting iterate, and the
/// iteration cap.
struct Case {
    label: &'static str,
    problem: BoxQuadratic,
    step_scale: f64,
    initial: [f64; N],
    max_iterations: u32,
}

fn main() -> Result<(), SolverError> {
    // The caller owns the workspace. It carries only scratch — the iterate is a
    // separate `&mut x` — and is built once here, then reused for every case
    // below. On a device this buffer would live in a static or on the caller's
    // stack; nothing in the solve path allocates.
    let mut workspace = ProjectedFirstOrderWorkspace::new(FixedVector::from_array([0.0; N]));

    for case in cases() {
        let mut config = BoxConfig::new(Step::Uniform(case.step_scale), 1e-9);
        config.max_iterations = case.max_iterations;
        // `EarlyExitAllowed` returns as soon as the iterate stops moving.
        // The `constant-iteration` feature adds a timing-stabilized mode;
        // it stabilizes the iteration *count*, and is not constant-time
        // execution in the cryptographic sense.
        let timing = TimingMode::EarlyExitAllowed;

        let mut x = FixedVector::from_array(case.initial);
        let report =
            solve_projected_first_order(&case.problem, &mut x, &mut workspace, &config, timing)?;

        // Non-convergence at the cap is a *status*, not an error: the solve
        // returned `Ok` and `x` holds the last projected iterate.
        let verdict = match report.status() {
            SolveStatus::Converged => "converged",
            SolveStatus::NotConverged => "not converged (iteration cap reached)",
            // `SolveStatus` is `#[non_exhaustive]` downstream, so a new variant
            // is a future addition to name, never a panic here.
            _ => "unrecognized status (this build of loeres is newer than this example)",
        };
        println!(
            "{:<22} {verdict} in {} iteration(s); x = {:?}, f(x) = {:.6e}",
            case.label,
            report.iterations_executed(),
            x.as_slice(),
            case.problem.objective(x.as_slice()),
        );
    }

    Ok(())
}

fn cases() -> [Case; 3] {
    [
        // The optimum is interior, so the box never binds.
        Case {
            label: "interior optimum:",
            problem: BoxQuadratic {
                lower: FixedVector::from_array([-10.0; N]),
                upper: FixedVector::from_array([10.0; N]),
                quadratic_diag: [1.0, 2.0, 0.5],
                center: [1.5, -2.0, 4.0],
            },
            step_scale: 0.4,
            initial: [0.0; N],
            max_iterations: 2_000,
        },
        // The unconstrained optimum lies outside the box, so the solution sits
        // on the boundary: `clamp(center, lower, upper)`.
        Case {
            label: "bounds active:",
            problem: BoxQuadratic {
                lower: FixedVector::from_array([-1.0; N]),
                upper: FixedVector::from_array([1.0; N]),
                quadratic_diag: [1.0, 1.0, 1.0],
                center: [5.0, -5.0, 0.25],
            },
            step_scale: 0.5,
            initial: [0.0; N],
            max_iterations: 2_000,
        },
        // A cap far below what this problem needs. The solve still returns
        // `Ok`; only the status says the criterion was not met.
        Case {
            label: "cap reached:",
            problem: BoxQuadratic {
                lower: FixedVector::from_array([-10.0; N]),
                upper: FixedVector::from_array([10.0; N]),
                quadratic_diag: [1.0, 1.0, 1.0],
                center: [9.0, 9.0, 9.0],
            },
            step_scale: 0.01,
            initial: [0.0; N],
            max_iterations: 5,
        },
    ]
}
