//! The step the file does not state, and the solve itself (RFC 064 §3.2/§3.3).

use loeres::{
    BoxBounds, LinearInequalities, MatrixAccess, MatrixView, QuadraticObjective, QuadraticProgram,
    RefusalClass, SolveStatus, SolverError, VectorView, refusal_class,
    require_positive_semidefinite, require_symmetric,
};
use loeres_backend_std::DenseVector;
use loeres_cluster::{
    ClusterCancellationToken, ClusterConstrainedWorkspace, ClusterExecutionContext,
    ClusterValidationPolicy, ConstrainedProjectedConfig, ConstrainedSolveRecord,
    solve_constrained_projected_first_order_dyn,
};

use crate::read::{Config, Problem};

/// `step_scale`'s origin, printed beside its value (RFC 064 §3.2: "the user
/// is never left to infer which step produced their answer").
pub const STEP_SCALE_FROM_FILE: &str = "the file's `[config].step_scale`";
pub const STEP_SCALE_SUGGESTED: &str = "`suggested_step_scale` (no `step_scale` in `[config]`)";

/// RFC 064 D-c: an all-zero objective has no curvature-derived step, and
/// guessing one would make a linear objective either fail to converge or
/// appear to, invisibly to the user who wrote the file.
pub const ALL_ZERO_OBJECTIVE_DETAIL: &str = "this objective has no curvature (`quadratic` or \
    `quadratic_diag` is all zero), so there is no safe step to suggest; supply `step_scale` in \
    `[config]`";

/// RFC 071 §2.1: `require_symmetric`'s refusal detail, following
/// `ALL_ZERO_OBJECTIVE_DETAIL`'s shape. The offending `(row, col)` is not
/// part of this constant -- a `&'static str` cannot hold a runtime value --
/// and is appended separately by this crate's `solve` function via a
/// `Refusal` field, found on the refusal path only. Text fixed verbatim at
/// architect review 180 §4, which rewrote the wording (it had said
/// `Hessian`, a word the door chapter never defines) and left the constant's
/// name alone -- unlike its sibling, the predicate this one names was
/// already the predicate tested.
pub const ASYMMETRIC_QUADRATIC_DETAIL: &str = "`quadratic` is not symmetric, and this project \
    solves only problems where it is — a transposition typo, or a row and a column swapped, is \
    the commonest cause";

/// RFC 071 §2.1: `require_positive_semidefinite`'s refusal detail. Names no
/// index, deliberately -- the check returns a verdict, not a factor (RFC 061
/// Amendment 2 A2.4), so there is no offending entry to report. Text fixed
/// verbatim at architect review 180 §4, which also renamed this constant
/// from `INDEFINITE_QUADRATIC_DETAIL`: the check refuses everything outside
/// positive semidefinite, not only the indefinite case, and the old name and
/// wording both misdescribed the predicate actually tested (review 180 N1(a)
/// -- a negative definite `Q` is refused by this same check but is not
/// indefinite).
pub const NOT_POSITIVE_SEMIDEFINITE_DETAIL: &str = "`quadratic` (or `quadratic_diag`) is not \
    positive semidefinite, and this project solves only problems where it is — outside that \
    class a solve can stop at a point that is not a minimum and report it as solved; a single \
    sign error is the commonest cause";

/// RFC 064 §3.3: the process exit numbers a door-side, exhaustive match
/// assigns to each [`RefusalClass`] -- not a kernel concept, so they live
/// here rather than in `loeres`.
pub const EXIT_SOLVED: i32 = 0;
pub const EXIT_NOT_CONVERGED: i32 = 1;
/// `clap`'s own usage-error exit, inherited rather than set for a malformed
/// invocation -- and, by decision (architect review 152 §8), also what
/// `main.rs` returns directly for a `FILE` path that does not exist: a
/// mistyped filename is the commonest mistake a stranger makes, and
/// grouping it with `EXIT_OPERATIONAL`'s environmental failures would
/// invite a retry that cannot help. Status `2` therefore now has two
/// producers, not one.
pub const EXIT_FILE_NOT_FOUND: i32 = 2;
pub const EXIT_SCOPE: i32 = 3;
pub const EXIT_PRECISION: i32 = 4;
pub const EXIT_OPERATIONAL: i32 = 5;

/// RFC 064 §3.3's table, read the other way: `Scope -> 3, Precision -> 4,
/// Operational -> 5`. Exhaustive, no wildcard arm -- `RefusalClass` is not
/// `#[non_exhaustive]`, so a class this match forgot is a compile error.
#[must_use]
pub fn exit_status_for_class(class: RefusalClass) -> i32 {
    match class {
        RefusalClass::Scope => EXIT_SCOPE,
        RefusalClass::Precision => EXIT_PRECISION,
        RefusalClass::Operational => EXIT_OPERATIONAL,
    }
}

/// `exit_status_for_class` composed with [`refusal_class`], for a
/// [`SolverError`] directly.
#[must_use]
pub fn exit_status_for_error(error: SolverError) -> i32 {
    exit_status_for_class(refusal_class(error))
}

/// A door-format problem borrowing its storage from a [`Problem`], so an
/// `m = 0` problem (no constraint rows) is representable: unlike
/// `loeres_backend_std::DenseMatrix`, [`MatrixView`] does not reject a
/// zero-row matrix.
struct BorrowedProgram<'a> {
    quadratic: MatrixView<'a, f64>,
    linear: VectorView<'a, f64>,
    lower: VectorView<'a, f64>,
    upper: VectorView<'a, f64>,
    constraints: MatrixView<'a, f64>,
    rhs: VectorView<'a, f64>,
}

impl<'a> BorrowedProgram<'a> {
    fn new(problem: &'a Problem) -> Result<Self, SolverError> {
        Ok(Self {
            quadratic: MatrixView::from_row_major(&problem.quadratic, problem.n, problem.n)?,
            linear: VectorView::from_slice(&problem.linear),
            lower: VectorView::from_slice(&problem.lower),
            upper: VectorView::from_slice(&problem.upper),
            constraints: MatrixView::from_row_major(
                &problem.constraint_matrix,
                problem.m,
                problem.n,
            )?,
            rhs: VectorView::from_slice(&problem.constraint_rhs),
        })
    }
}

impl<'a> QuadraticObjective<f64> for BorrowedProgram<'a> {
    type Hessian = MatrixView<'a, f64>;
    type Linear = VectorView<'a, f64>;
    fn hessian(&self) -> &Self::Hessian {
        &self.quadratic
    }
    fn linear_term(&self) -> &Self::Linear {
        &self.linear
    }
}

impl<'a> BoxBounds<f64> for BorrowedProgram<'a> {
    type Bound = VectorView<'a, f64>;
    fn lower_bounds(&self) -> &Self::Bound {
        &self.lower
    }
    fn upper_bounds(&self) -> &Self::Bound {
        &self.upper
    }
}

impl<'a> LinearInequalities<f64> for BorrowedProgram<'a> {
    type Constraints = MatrixView<'a, f64>;
    type Rhs = VectorView<'a, f64>;
    fn constraint_matrix(&self) -> &Self::Constraints {
        &self.constraints
    }
    fn constraint_rhs(&self) -> &Self::Rhs {
        &self.rhs
    }
}

/// A refusal: the [`SolverError`] that decides the exit status, and the
/// detail actually printed. `detail` overrides `refusal_vocabulary_case`'s
/// generic text when the refusal has something more specific to say (D-c's
/// all-zero objective, for instance); `None` falls back to it.
pub struct Refusal {
    pub error: SolverError,
    pub detail: Option<&'static str>,
    /// RFC 071 §2.1: the first offending `(row, col)` with
    /// `quadratic[row][col] != quadratic[col][row]`, found on the refusal
    /// path only, where `require_symmetric` has already decided the
    /// verdict. `None` for every other refusal, including the
    /// semidefiniteness one -- that check returns a verdict and not a
    /// factor (RFC 061 Amendment 2 A2.4), so there is no entry to name.
    pub index: Option<(usize, usize)>,
}

/// A completed solve: everything RFC 064 §3.2's output contract requires.
pub struct Solved {
    pub x: DenseVector<f64>,
    pub record: ConstrainedSolveRecord<f64>,
    pub step_scale: f64,
    pub step_scale_origin: &'static str,
}

pub enum Outcome {
    Solved(Box<Solved>),
    Refused(Refusal),
}

/// Build the program, pick `step_scale`, and solve (RFC 064 §3.2/§3.3).
pub fn solve(problem: &Problem, config: &Config) -> Outcome {
    let program = match BorrowedProgram::new(problem) {
        Ok(program) => program,
        Err(error) => return refused(error),
    };
    let shape = match program.shape() {
        Ok(shape) => shape,
        Err(error) => return refused(error),
    };

    // RFC 071 §2: after `shape()` so a wrong-length `quadratic` is still
    // refused as a dimension problem rather than a class problem; before
    // `suggested_step_scale()` because RFC 064 §3.2 proves that function's
    // bound only for symmetric positive semidefinite `Q`. Symmetry first:
    // `require_positive_semidefinite`'s own doc comment forbids the other
    // order -- `LDLᵗ` over an asymmetric matrix is meaningless.
    if let Err(error) = require_symmetric(program.hessian()) {
        // Architect review 180 §5 (N3): `require_symmetric` returns
        // `InvalidDimension` for a non-square `m` and
        // `UnsupportedProblemStructure` for asymmetry (both documented at
        // its own `# Errors`), and only the latter is this constant's claim.
        // `shape()`, above, has already required a square Hessian, so the
        // `InvalidDimension` arm cannot be reached today -- but matching on
        // the error, rather than asserting a reason in prose, means that
        // stays true even if that guarantee ever moved.
        return Outcome::Refused(match error {
            SolverError::UnsupportedProblemStructure => Refusal {
                error,
                detail: Some(ASYMMETRIC_QUADRATIC_DETAIL),
                index: first_asymmetric_pair(program.hessian()),
            },
            _ => Refusal {
                error,
                detail: None,
                index: None,
            },
        });
    }
    let mut psd_workspace = vec![0.0_f64; shape.variables * shape.variables];
    if let Err(error) = require_positive_semidefinite(program.hessian(), &mut psd_workspace) {
        return Outcome::Refused(Refusal {
            error,
            detail: Some(NOT_POSITIVE_SEMIDEFINITE_DETAIL),
            index: None,
        });
    }

    let (step_scale, step_scale_origin) = match config.step_scale {
        Some(value) => (value, STEP_SCALE_FROM_FILE),
        None => match program.suggested_step_scale() {
            Ok(value) => (value, STEP_SCALE_SUGGESTED),
            Err(SolverError::NumericalDomain) => {
                // RFC 064 D-c: an all-zero objective is a limit on what the
                // door accepts (D-c's "extent rule is scoped as its own
                // later slice"), not a claim that *this* precision cannot
                // be represented -- `UnsupportedProblemStructure` (exit `3`),
                // not the kernel's own `NumericalDomain` (exit `4`).
                return Outcome::Refused(Refusal {
                    error: SolverError::UnsupportedProblemStructure,
                    detail: Some(ALL_ZERO_OBJECTIVE_DETAIL),
                    index: None,
                });
            }
            Err(error) => return refused(error),
        },
    };

    let mut x = match DenseVector::from_vec(problem.initial.clone()) {
        Ok(x) => x,
        Err(error) => return refused(error),
    };
    let mut workspace = match ClusterConstrainedWorkspace::new(shape.variables, shape.constraints) {
        Ok(workspace) => workspace,
        Err(error) => return refused(error),
    };
    let context = ClusterExecutionContext::new(
        ClusterCancellationToken::new(),
        0,
        ClusterValidationPolicy::ValidateAllInputs,
    );
    let kernel_config = ConstrainedProjectedConfig {
        max_iterations: config.max_iterations,
        tolerance: config.tolerance,
        projection_max_sweeps: config.projection_max_sweeps,
        projection_tolerance: config.projection_tolerance,
    };

    match solve_constrained_projected_first_order_dyn(
        &program,
        step_scale,
        &mut x,
        &mut workspace,
        &kernel_config,
        &context,
    ) {
        Ok(record) => Outcome::Solved(Box::new(Solved {
            x,
            record,
            step_scale,
            step_scale_origin,
        })),
        Err(error) => refused(error),
    }
}

fn refused(error: SolverError) -> Outcome {
    Outcome::Refused(Refusal {
        error,
        detail: None,
        index: None,
    })
}

/// RFC 071 §2.1: on the refusal path only, called after `require_symmetric`
/// has returned `Err(UnsupportedProblemStructure)` -- which it only reaches
/// once its own dimension check has passed (it returns `InvalidDimension`
/// first otherwise, `crates/loeres/src/access/matrix.rs:115-117`), so the
/// matrix is square here. The scan below uses the same order
/// `require_symmetric` itself scans in
/// (`crates/loeres/src/access/matrix.rs:118-124`), so "first" names the same
/// pair here as there. An access error (which cannot happen for a matrix
/// already known square) is treated as "not this pair" rather than
/// propagated -- this function only ever adds detail to a refusal that is
/// already decided, and never changes the verdict.
fn first_asymmetric_pair(hessian: &MatrixView<'_, f64>) -> Option<(usize, usize)> {
    let dims = hessian.dims();
    for i in 0..dims.rows {
        for j in (i + 1)..dims.cols {
            if let (Ok(upper), Ok(lower)) = (hessian.get(i, j), hessian.get(j, i)) {
                if upper != lower {
                    return Some((i, j));
                }
            }
        }
    }
    None
}

/// RFC 064 A1.2: status `0` requires `SolveReport::status() ==
/// SolveStatus::Converged` **and** that the projection stayed under its
/// sweep cap **and** that the terminal violation is within
/// `projection_tolerance`. A1.2's "only if" states a condition *on top of*
/// the kernel's own convergence claim, not a replacement for it -- without
/// `matches!(record.report.status(), SolveStatus::Converged)` here, an
/// outer loop that exhausted `max_iterations` without ever stabilizing
/// could still be reported `0`, which is exactly the wrong answer A1.2 was
/// written to prevent.
#[must_use]
pub fn reports_success(record: &ConstrainedSolveRecord<f64>, projection_tolerance: f64) -> bool {
    matches!(record.report.status(), SolveStatus::Converged)
        && record.projection_cap_hits == 0
        && record.max_constraint_violation <= projection_tolerance
}

#[cfg(test)]
mod tests;
