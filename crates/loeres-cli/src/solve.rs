//! The step the file does not state, and the solve itself (RFC 064 §3.2/§3.3).

use loeres::{
    BoxBounds, ConstrainedConfig, ConstrainedReport, Fault, HasInequalities, Input, InputFault,
    LinearInequalities, MatrixAccess, MatrixView, Position, QuadraticObjective, QuadraticProgram,
    RefusalClass, SolveStatus, SolverError, Step, TerminationReason, refusal_class,
    require_positive_semidefinite, require_symmetric, validation::ValidationScope,
};
use loeres_backend_std::DenseVector;
use loeres_cluster::{
    ClusterCancellationToken, ClusterExecutionContext, ClusterRecord, ClusterValidationPolicy,
    ConstrainedWorkspace, TrustToken, TrustedByCaller, solve_constrained,
};

use crate::cli::DEFAULT_MAX_WORK;
use crate::read::{Config, Problem, input_of_key};

/// `step_scale`'s origin, printed beside its value (RFC 064 §3.2: "the user
/// is never left to infer which step produced their answer").
pub const STEP_SCALE_FROM_FILE: &str = "from the file's `[config].step_scale`";
pub const STEP_SCALE_SUGGESTED: &str =
    "computed from the problem; set `[config].step_scale` to choose your own";
/// The whole step line of a run answered by the second solve (RFC 081 §6).
pub const STEP_PER_VARIABLE: &str =
    "step = per variable (computed from the problem; one step for all did not converge)";

/// The step the reported solve took.
#[derive(Clone, Copy, Debug)]
pub enum StepTaken {
    /// One for all, with where it came from.
    Uniform { scale: f64, origin: &'static str },
    /// Each variable its own, computed by the library.
    PerVariable,
}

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
    class a solve can stop at a point that is not a minimum and report it as converged; a single \
    sign error is the commonest cause";

/// RFC 072 §2.1 row 1: the constrained kernel's crossed-bounds refusal,
/// `InvalidInput` on `LowerBound`, `LowerAboveUpper`, at the element. The
/// values there, `(i, lower[i], upper[i])`, are a
/// `SecondClause::BoundViolation`, appended separately by this crate's
/// `diagnose` function, not part of this constant.
pub const CROSSED_BOUNDS_DETAIL: &str = "`lower` is greater than `upper` for at least one \
    variable, so the box this file describes contains no point at all — a transposed pair of \
    bound arrays is the commonest cause";

/// RFC 072 §2.1 row 2: `ConstrainedConfig::validate`'s
/// `max_iterations == 0` check.
pub const ZERO_MAX_ITERATIONS_DETAIL: &str = "`[config].max_iterations` is `0`, so the solve is \
    asked to stop before it takes a step; omit the key for this door's default of `5000`";

/// RFC 072 §2.1 row 3: `tolerance <= 0`, which this door refuses itself
/// (`refuse_non_positive_tolerance`), reached only once `tolerance` is
/// already known finite -- non-finite `tolerance` is a different code,
/// diagnosed in S2.
pub const NON_POSITIVE_TOLERANCE_DETAIL: &str = "`[config].tolerance` is not positive, and a \
    convergence test against a non-positive tolerance can never be met; omit the key for this \
    door's default of `1e-10`";

/// RFC 072 §2.1 row 4 / §2.2: the constrained kernel's own `step_scale <= 0`
/// check.
/// Reached only when `step_scale_origin == STEP_SCALE_FROM_FILE` --
/// `suggested_step_scale_is_always_positive_when_not_all_zero` (below, in
/// `tests`) pins that the suggested branch cannot produce a non-positive
/// value, so this string never blames a number the user did not write.
pub const NON_POSITIVE_STEP_SCALE_DETAIL: &str = "`[config].step_scale` is not positive, and a \
    step of zero or less cannot make progress; omit the key to let this door compute one from \
    the problem";

/// RFC 072 `## 0.3 Amendment 2` row: `projection_max_sweeps == 0`, checked by
/// the same `validate` call as `ZERO_MAX_ITERATIONS_DETAIL`, immediately
/// after it.
pub const ZERO_PROJECTION_MAX_SWEEPS_DETAIL: &str = "`[config].projection_max_sweeps` is `0`, \
    so each projection is asked to stop before it takes a sweep; omit the key for this door's \
    default of `100000`";

/// RFC 072 `## 0.3 Amendment 2` row: `projection_tolerance <= 0`, refused by
/// the same function, reached only once it is already known finite
/// (non-finite is S2's). The convergence criterion named here is
/// `ConstrainedConfig::projection_tolerance`'s own doc comment
/// (`crates/loeres/src/config.rs`): a projection is
/// converged only when the iterate's change, the multipliers' change, and
/// the terminal constraint violation are all within it in the same sweep.
pub const NON_POSITIVE_PROJECTION_TOLERANCE_DETAIL: &str = "`[config].projection_tolerance` is \
    not positive, and a projection is converged only when the iterate's change, the \
    multipliers' change, and the terminal constraint violation are all within it in the same \
    sweep; omit the key for this door's default of `1e-10`";

/// RFC 072 `## 0.3 Amendment 2` row: the constrained kernel's RFC 032 check,
/// `step_scale * largest_diagonal >= 2`. Reached only when
/// `step_scale_origin == STEP_SCALE_FROM_FILE` -- the same origin gate as
/// `NON_POSITIVE_STEP_SCALE_DETAIL`, for the same reason: the corrections
/// handoff's §6 proof 3 is this constant's sibling pin, proving the
/// suggested branch can never trip this bound either. Deliberately does not
/// print "too large" and stop: the bound is computable by the reader from
/// their own file (`2` divided by `quadratic`'s largest diagonal entry), so
/// naming it, rather than only the symptom, is the whole point (corrections
/// handoff §1). The two raw numbers a reader needs to decide which one to
/// change -- `step_scale` itself and the largest diagonal entry, not their
/// product, which cannot be disentangled back into either -- are the second
/// clause, `SecondClause::DivergentStepScale`.
///
/// Review 183 N2: names `` `quadratic` (or `quadratic_diag`) `` rather than
/// `quadratic` alone -- `NOT_POSITIVE_SEMIDEFINITE_DETAIL`'s own precedent,
/// for the same reason: a file written in the sugar form has no `quadratic`
/// key at all, even though the number reported is that form's derived `Q`'s.
pub const DIVERGENT_STEP_SCALE_DETAIL: &str = "`[config].step_scale` is at or above `2` divided \
    by the largest diagonal entry of `quadratic` (or `quadratic_diag`). A step that large can \
    diverge, so this door refuses it, even where a bound would have held it (RFC 032); omit the \
    key to let this door compute one from the problem";

/// RFC 072 `## 0.3 Amendment 2` row: the constrained kernel's row-norm check,
/// which refuses a constraint row that is all zero as `InvalidInput` on
/// `ConstraintMatrix`, `ZeroRow`, at the row (its other refusals there are
/// `NumericalDomain` and `Overflow`, codes `diagnose` never reaches this
/// string from). `m == 0` (no constraint rows at all) never enters the loop, so a
/// file with no `constraint_matrix` cannot reach this string either.
pub const ZERO_CONSTRAINT_ROW_DETAIL: &str = "a row of `constraint_matrix` is all zeros, and \
    this door's projection needs every row to have a direction; a row that constrains nothing \
    is removed rather than written as zeros";

/// RFC 072 S2, §2.1 row *a non-finite value in the file*: a value `diagnose`
/// itself found not finite, in the file's own vocabulary
/// (`SecondClause::NonFiniteEntry`) rather than the kernel's -- the general
/// half of the sentence; the key and index are the specific half, appended
/// separately because a `&'static str` cannot hold either (same shape as
/// `CROSSED_BOUNDS_DETAIL`/`BoundViolation`).
pub const NON_FINITE_ENTRY_DETAIL: &str = "this project solves only problems whose data is \
    finite, and a value in this file is not";

/// RFC 072 §1.2 / `## 0.4 Amendment 3`: the strongest single item in this
/// RFC, and the reason S2 was authorized at all -- a file whose every value
/// is finite, refused as though it were not, because the file's own
/// `quadratic_diag` and `center` are not what overflowed; the *derived*
/// linear term `c = -(quadratic_diag ⊙ center)` is (`docs/src/cli.md`
/// states the same derivation). No second clause: this string only fires
/// once both factors are already confirmed finite
/// (`SugarObjectiveTrace::derivation_overflowed`), so there is no index left
/// to name.
pub const SUGAR_DERIVATION_OVERFLOW_DETAIL: &str = "every value in this file is finite, but the \
    linear term this door derives from them is not: `c = -(quadratic_diag ⊙ center)` overflowed, \
    so the problem cannot be represented even though the file can";

/// RFC 072 §2.1 row *zero variables*: `n == 0`, the only `InvalidDimension`
/// this door's own reader can produce once a file parses -- `read.rs`'s own
/// `require_len` calls already keep every other array's length consistent
/// with `n` and `m` before a `Problem` exists at all, so no other
/// `InvalidDimension` is reachable through this door.
pub const ZERO_VARIABLES_DETAIL: &str =
    "`[problem]` describes zero variables, so there is nothing to solve";

/// RFC 072 `## 0.4 Amendment 3` origin (i): `curvature_bounds`'s own
/// row-sum overflow (`crates/loeres/src/problem.rs`), recomputed
/// here since `diagnose` cannot call that function and learn which row
/// failed it -- only that one did. Reached only when `step_scale` is absent
/// from the file, the one condition under which `suggested_step_scale`
/// calls `curvature_bounds` at all.
pub const DERIVED_CURVATURE_OVERFLOW_DETAIL: &str = "every value in this file is finite, but the \
    curvature bound this door derives from `quadratic` is not: one row's sum of absolute values \
    overflows, so no step size can be derived from it";

/// RFC 072 `## 0.4 Amendment 3` origin (ii): the same function's reciprocal
/// overflow -- every row sum finite, but `1` divided by the
/// largest one is not representable.
pub const DERIVED_STEP_OVERFLOW_DETAIL: &str = "every value in this file is finite, but \
    `quadratic`'s curvature is so small that the step this door would suggest — `1` divided by \
    that curvature bound — is not representable; supply `step_scale` in `[config]`";

/// RFC 072 `## 0.4 Amendment 3` origin (iii): the kernel's own
/// row-squared-norm computation over `constraint_matrix`
/// (the `is_infinite` arm of the row-norm check `ZERO_CONSTRAINT_ROW_DETAIL`
/// names), reached at the final kernel
/// call regardless of `step_scale`'s origin.
pub const DERIVED_CONSTRAINT_ROW_OVERFLOW_DETAIL: &str = "every value in this file is finite, \
    but the squared norm of one `constraint_matrix` row is not: its entries' squares sum past \
    what a number can hold, so the projection cannot use that row";

/// RFC 080 M1: the opposite fault of the constant above. The sum of the squares
/// of a row's entries is below `f64::MIN_POSITIVE`: it is `0`, which the kernel
/// refuses at once, or subnormal, which can fail the solve. Either way the
/// remedy is a larger row, so this takes the place of
/// [`NUMERICAL_DOMAIN_DETAIL`].
pub const DERIVED_CONSTRAINT_ROW_UNDERFLOW_DETAIL: &str = "every value in this file is finite, \
    but one `constraint_matrix` row is so small that the sum of its entries' squares rounds to \
    zero or loses its digits, so the projection cannot use that row; multiply the row and its \
    `constraint_rhs` entry by the same large number, which leaves the constraint as it is";

/// RFC 079 §3.8: what is printed for an error this door has no sentence for.
/// No file is known to reach it, so reaching it is this project's fault; it
/// follows the error's code, which a report needs.
pub const UNEXPLAINED_ERROR_DETAIL: &str = "this door has no explanation for it, which is a bug \
    in this project: please report it, with the problem file that produced it";

/// RFC 072 `## 0.5 Amendment 4`, the fifth class: nine in-loop finiteness
/// guards in `crates/loeres-cluster/src/solve/constrained.rs`, all reached
/// only once every value
/// in the file, and everything this door derives from it, is already known
/// finite -- what overflows is a value computed *during* an iteration, never
/// a key. Deliberately has no second clause: the iteration state is gone by
/// the time `refused` runs, and recovering it would be mechanism (b), which
/// RFC 072 §0 does not authorize. One sentence covers all nine sites because
/// all nine mean the same thing (architect review 184 §2).
pub const NUMERICAL_DOMAIN_DETAIL: &str = "every value in this file is finite, and so is \
    everything this door derives from it, but a value computed during the solve is not: this \
    problem's numbers are too large for this door's arithmetic to carry through an iteration — \
    scale the problem down, or narrow `lower` and `upper`";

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

/// A door-format problem borrowing its storage from a [`Problem`]. An `m = 0`
/// problem (no constraint rows) is a [`MatrixView`] over an empty slice.
struct BorrowedProgram<'a> {
    quadratic: MatrixView<'a, f64>,
    linear: &'a [f64],
    lower: &'a [f64],
    upper: &'a [f64],
    constraints: MatrixView<'a, f64>,
    rhs: &'a [f64],
}

impl<'a> BorrowedProgram<'a> {
    fn new(problem: &'a Problem) -> Result<Self, SolverError> {
        Ok(Self {
            quadratic: MatrixView::from_row_major(&problem.quadratic, problem.n, problem.n)?,
            linear: &problem.linear,
            lower: &problem.lower,
            upper: &problem.upper,
            constraints: MatrixView::from_row_major(
                &problem.constraint_matrix,
                problem.m,
                problem.n,
            )?,
            rhs: &problem.constraint_rhs,
        })
    }
}

impl<'a> QuadraticObjective for BorrowedProgram<'a> {
    type Hessian = MatrixView<'a, f64>;
    fn hessian(&self) -> &Self::Hessian {
        &self.quadratic
    }
    fn linear_term(&self) -> &[f64] {
        self.linear
    }
}

impl BoxBounds for BorrowedProgram<'_> {
    type Inequalities = HasInequalities;
    fn lower_bounds(&self) -> &[f64] {
        self.lower
    }
    fn upper_bounds(&self) -> &[f64] {
        self.upper
    }
}

impl<'a> LinearInequalities for BorrowedProgram<'a> {
    type Constraints = MatrixView<'a, f64>;
    fn constraint_matrix(&self) -> &Self::Constraints {
        &self.constraints
    }
    fn constraint_rhs(&self) -> &[f64] {
        self.rhs
    }
}

/// A runtime value a `&'static str` detail cannot hold, appended as a
/// second clause (RFC 071 §2.1, RFC 072 §2.1) rather than embedded --
/// review 180's N8 and RFC 072's own rule that the actionable clause does
/// not trail the general one where a reorder is natural.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum SecondClause {
    /// The first `(row, col)` with `quadratic[row][col] != quadratic[col][row]`
    /// (RFC 071 §2.1), found on the refusal path only, in
    /// `require_symmetric`'s own scan order.
    MismatchedPair(usize, usize),
    /// The first `i` with `lower[i] > upper[i]`, both finite (RFC 072
    /// §2.1), with the two values that disagree.
    BoundViolation {
        index: usize,
        lower: f64,
        upper: f64,
    },
    /// `step_scale` and `quadratic`'s largest diagonal entry, raw -- not
    /// their product, which a reader cannot decompose back into "change
    /// which one" (RFC 072 `## 0.3 Amendment 2`, corrections handoff §2).
    DivergentStepScale {
        step_scale: f64,
        largest_diagonal: f64,
    },
    /// The first row of `constraint_matrix` whose every entry is zero (RFC
    /// 072 `## 0.3 Amendment 2`).
    ZeroConstraintRow(usize),
    /// A non-finite value, found at `key` -- the file's own vocabulary
    /// (`lower`, `upper`, `quadratic`, `quadratic_diag`, `center`,
    /// `linear`, `initial`, `constraint_matrix`, `constraint_rhs`, or a
    /// `[config]` float key), never the kernel's (RFC 072 `## 0.4 Amendment
    /// 3`, §3). `index` is `None` for a `[config]` scalar, which has none.
    NonFiniteEntry {
        key: &'static str,
        index: Option<usize>,
    },
    /// RFC 072 `## 0.4 Amendment 3` origin (i): the first row of `quadratic`
    /// whose sum of absolute values overflows, found only when `step_scale`
    /// is absent from the file -- the one condition under which
    /// `suggested_step_scale` calls `curvature_bounds` at all.
    CurvatureRowOverflow(usize),
    /// RFC 072 `## 0.4 Amendment 3` origin (ii): the curvature bound itself
    /// (finite, and small enough that `1` divided by it is not) -- raw, so
    /// a reader can see why the reciprocal is what overflowed rather than
    /// the curvature.
    SuggestedStepOverflow(f64),
    /// RFC 072 `## 0.4 Amendment 3` origin (iii): the first row of
    /// `constraint_matrix` whose squared norm overflows, found at the final
    /// kernel call regardless of `step_scale`'s origin.
    ConstraintRowOverflow(usize),
    /// The first row of `constraint_matrix` that is not all zero and whose
    /// squared norm is below `f64::MIN_POSITIVE` (RFC 080 M1).
    ConstraintRowUnderflow(usize),
}

/// A refusal: the [`SolverError`] that decides the exit status, and the
/// detail actually printed. `detail` overrides `refusal_vocabulary_case`'s
/// generic text when the refusal has something more specific to say (D-c's
/// all-zero objective, for instance); `None` falls back to it.
pub struct Refusal {
    pub error: SolverError,
    pub detail: Option<&'static str>,
    /// `None` for every refusal with nothing more specific to name,
    /// including the semidefiniteness one -- that check returns a verdict
    /// and not a factor (RFC 061 Amendment 2 A2.4), so there is no entry to
    /// report.
    pub second_clause: Option<SecondClause>,
}

/// The work limit each solve is given (RFC 083 §3.7).
#[derive(Clone, Copy)]
pub struct MaxWork {
    pub units: u64,
    /// Whether `--max-work` gave it.
    pub given: bool,
}

impl Default for MaxWork {
    fn default() -> Self {
        Self {
            units: DEFAULT_MAX_WORK,
            given: false,
        }
    }
}

/// A completed solve: everything RFC 064 §3.2's output contract requires.
pub struct Solved {
    pub x: DenseVector<f64>,
    /// The weights that prove an `Infeasible`, one a constraint.
    pub infeasibility_weights: Option<Vec<f64>>,
    pub record: ClusterRecord<ConstrainedReport<f64>>,
    pub step: StepTaken,
    /// Whether a second solve was made and stopped at the work limit, so that
    /// it is not reported.
    pub second_stopped: bool,
}

pub enum Outcome {
    Solved(Box<Solved>),
    Refused(Refusal),
}

/// Build the program, pick `step_scale`, and solve (RFC 064 §3.2/§3.3).
pub fn solve(problem: &Problem, config: &Config, max_work: MaxWork) -> Outcome {
    let program = match BorrowedProgram::new(problem) {
        Ok(program) => program,
        Err(error) => return refused(error, problem, None),
    };
    let shape = match program.shape() {
        Ok(shape) => shape,
        Err(error) => return refused(error, problem, None),
    };

    // RFC 079 §3.6: every number is judged finite before anything is asked
    // about what the values are.
    if let Some(clause) = first_non_finite(problem, config) {
        return Outcome::Refused(Refusal {
            error: SolverError::NonFiniteInput(non_finite_fault(&clause, problem.n)),
            detail: Some(NON_FINITE_ENTRY_DETAIL),
            second_clause: Some(clause),
        });
    }

    // RFC 071 §2: after `shape()` so a wrong-length `quadratic` is still
    // refused as a dimension problem rather than a class problem; before
    // `suggested_step_scale()` because RFC 064 §3.2 proves that function's
    // bound only for symmetric positive semidefinite `Q`. Symmetry first:
    // `require_positive_semidefinite`'s own doc comment forbids the other
    // order -- `LDLᵗ` over an asymmetric matrix is meaningless.
    if let Err(error) = require_symmetric(program.hessian()) {
        // Architect review 180 §5 (N3): `require_symmetric` returns
        // `InvalidDimension` for a non-square `m` and `InvalidInput`,
        // `NotSymmetric`, for asymmetry (both documented at its own
        // `# Errors`), and only the latter is this constant's claim.
        // `shape()`, above, has already required a square Hessian, so the
        // `InvalidDimension` arm cannot be reached today -- but matching on
        // the error, rather than asserting a reason in prose, means that
        // stays true even if that guarantee ever moved.
        return Outcome::Refused(match error {
            SolverError::InvalidInput(fault) if fault.fault() == Fault::NotSymmetric => Refusal {
                // To the tool an asymmetric `Q` is a problem of the wrong
                // class (RFC 079), where the library says which value broke.
                error: SolverError::UnsupportedProblemStructure,
                detail: Some(ASYMMETRIC_QUADRATIC_DETAIL),
                second_clause: first_asymmetric_pair(program.hessian())
                    .map(|pair| SecondClause::MismatchedPair(pair.0, pair.1)),
            },
            _ => Refusal {
                error,
                detail: None,
                second_clause: None,
            },
        });
    }
    let mut psd_workspace = vec![0.0_f64; shape.variables * shape.variables];
    if let Err(error) = require_positive_semidefinite(program.hessian(), &mut psd_workspace) {
        let error = match error {
            SolverError::InvalidInput(fault) if fault.fault() == Fault::NotPositiveSemidefinite => {
                SolverError::UnsupportedProblemStructure
            }
            other => other,
        };
        return Outcome::Refused(Refusal {
            error,
            detail: Some(NOT_POSITIVE_SEMIDEFINITE_DETAIL),
            second_clause: None,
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
                    second_clause: None,
                });
            }
            Err(error) => return refused(error, problem, None),
        },
    };

    let mut x = match DenseVector::from_vec(problem.initial.clone()) {
        Ok(x) => x,
        Err(error) => {
            return refused(error, problem, Some((step_scale, step_scale_origin)));
        }
    };
    let mut workspace = match ConstrainedWorkspace::new(shape.variables, shape.constraints) {
        Ok(workspace) => workspace,
        Err(error) => {
            return refused(error, problem, Some((step_scale, step_scale_origin)));
        }
    };
    // Symmetry and semidefiniteness are checked above, so the kernel is not
    // asked to check them again. Nothing else is vouched for: it still scans
    // that every value is finite.
    let checked_above = ValidationScope::SYMMETRY.union(ValidationScope::POSITIVE_SEMIDEFINITE);
    let context = ClusterExecutionContext::new(
        ClusterCancellationToken::new(),
        0,
        ClusterValidationPolicy::TrustedByCaller(TrustedByCaller::caller_assertion(
            checked_above,
            TrustToken::new(1),
            Some("checked by the command line"),
        )),
    )
    .with_work_limit(max_work.units);
    let mut kernel_config = ConstrainedConfig::new(
        Step::Uniform(step_scale),
        config.tolerance,
        config.projection_tolerance,
    );
    kernel_config.max_iterations = config.max_iterations;
    kernel_config.projection_max_sweeps = config.projection_max_sweeps;

    if let Err(error) = refuse_non_positive_tolerance(&kernel_config) {
        return refused(error, problem, Some((step_scale, step_scale_origin)));
    }

    match solve_constrained(&program, &mut x, &mut workspace, &kernel_config, &context) {
        Ok(record) => {
            let mut first = Solved {
                x,
                infeasibility_weights: workspace.infeasibility_weights().map(<[f64]>::to_vec),
                record,
                step: StepTaken::Uniform {
                    scale: step_scale,
                    origin: step_scale_origin,
                },
                second_stopped: false,
            };
            // A step the file states is the user's own: nothing else is tried.
            let again = config.step_scale.is_none()
                && first.record.report().status() == SolveStatus::NotConverged;
            if again {
                match solve_per_variable(problem, &program, &mut workspace, kernel_config, &context)
                {
                    Second::Answer(second) => return Outcome::Solved(second),
                    Second::Stopped => first.second_stopped = true,
                    Second::NoAnswer => {}
                }
            }
            Outcome::Solved(Box::new(first))
        }
        Err(error) => refused(error, problem, Some((step_scale, step_scale_origin))),
    }
}

/// What a second solve gave.
enum Second {
    /// It converged or proved the file infeasible: it is reported.
    Answer(Box<Solved>),
    /// The work limit stopped it: the first's status says so.
    Stopped,
    NoAnswer,
}

/// The same file, starting point, limits and tolerances with a step per
/// variable (RFC 081 §6). An error here is not the answer to the file, and is
/// not shown.
fn solve_per_variable(
    problem: &Problem,
    program: &BorrowedProgram<'_>,
    workspace: &mut ConstrainedWorkspace<f64>,
    mut kernel_config: ConstrainedConfig<f64>,
    context: &ClusterExecutionContext,
) -> Second {
    kernel_config.step = Step::PerVariable;
    let Ok(mut x) = DenseVector::from_vec(problem.initial.clone()) else {
        return Second::NoAnswer;
    };
    let Ok(record) = solve_constrained(program, &mut x, workspace, &kernel_config, context) else {
        return Second::NoAnswer;
    };
    if !matches!(
        record.report().status(),
        SolveStatus::Converged | SolveStatus::Infeasible
    ) {
        return if record.report().termination() == TerminationReason::WorkLimit {
            Second::Stopped
        } else {
            Second::NoAnswer
        };
    }
    Second::Answer(Box::new(Solved {
        x,
        infeasibility_weights: workspace.infeasibility_weights().map(<[f64]>::to_vec),
        record,
        step: StepTaken::PerVariable,
        second_stopped: false,
    }))
}

/// The library accepts a tolerance of zero; this door refuses one that is not
/// positive, since a file that asks for one asks for a test it can never meet
/// (RFC 082). Called immediately before the solve, after everything else the
/// door checks, and silent where a cap is zero, which the solve refuses first.
fn refuse_non_positive_tolerance(config: &ConstrainedConfig<f64>) -> Result<(), SolverError> {
    if config.max_iterations == 0 || config.projection_max_sweeps == 0 {
        return Ok(());
    }
    for (input, value) in [
        (Input::Tolerance, config.tolerance),
        (Input::ProjectionTolerance, config.projection_tolerance),
    ] {
        if value <= 0.0 {
            let fault = InputFault::new(input, Fault::NotPositive);
            return Err(SolverError::InvalidInput(fault));
        }
    }
    Ok(())
}

/// RFC 072 §2: the one seam every no-detail refusal passes through.
/// `diagnose` runs **after** the refusal is already decided and cannot
/// change it -- it is given `error` and returns only text and an optional
/// `SecondClause`, never a different [`SolverError`]. `exit_status_for_
/// error(refusal.error)` downstream still reads the same `error` the
/// kernel returned, so no exit status can move by adding a diagnosis here
/// (RFC 072 §2, the structural difference from mechanism (a), which RFC 071
/// §2.3's N4 measured moving one).
pub(crate) fn refused(
    error: SolverError,
    problem: &Problem,
    step_scale: Option<(f64, &'static str)>,
) -> Outcome {
    let (detail, second_clause) = diagnose(error, problem, step_scale);
    Outcome::Refused(Refusal {
        error,
        detail,
        second_clause,
    })
}

/// RFC 072 §1.1 / §2 / `## 0.5 Amendment 4`: `error` is the only input that
/// decides *whether* to refuse; `problem` and `step_scale` are read here only
/// to say *why*. Every code besides the five this RFC
/// diagnoses returns `(None, None)` -- the fallback that keeps today's line
/// (RFC 072 §2.3 third bullet / handoff trap 4) -- which is also what keeps
/// this seam safe to call from every refusal site, not only the ones this
/// RFC's conditions can reach. `SolverError` is `#[non_exhaustive]`
/// (architect review 182's nit 1, declined for the same reason in `tests`),
/// so the wildcard arm is required, not a shortcut taken here.
///
/// Architect review 184 §1-2: this dispatcher's own four-way version is
/// exactly the defect `## 0.5 Amendment 4` records -- §1.3 was enumerated
/// from files a second time after §0.3 had already learned not to.
/// `NumericalDomain` has a fifth arm now, found the same way §0.3 insists
/// on: `grep -oE 'return Err\(SolverError::[A-Za-z]+\)'` over
/// `crates/loeres-cluster/src/solve/constrained.rs`, not a read of which
/// files happened to be on hand.
fn diagnose(
    error: SolverError,
    problem: &Problem,
    step_scale: Option<(f64, &'static str)>,
) -> (Option<&'static str>, Option<SecondClause>) {
    match error {
        SolverError::InvalidInput(fault) => diagnose_invalid_input(fault, problem, step_scale),
        SolverError::InvalidDimension(fault) => diagnose_invalid_dimension(fault),
        SolverError::NonFiniteInput(_) => diagnose_non_finite_input(problem),
        SolverError::Overflow => diagnose_overflow(problem, step_scale),
        SolverError::NumericalDomain => diagnose_numerical_domain(problem),
        _ => (None, None),
    }
}

/// A failure during the solve: which site fired does not survive to be read
/// here. A row too small to square is named (RFC 080 M1), because the general
/// sentence's advice is the opposite of its remedy. Otherwise one constant, no
/// second clause, for all the in-loop finiteness guards (RFC 072 `## 0.5
/// Amendment 4`).
fn diagnose_numerical_domain(problem: &Problem) -> (Option<&'static str>, Option<SecondClause>) {
    for (i, row) in problem
        .constraint_matrix
        .chunks_exact(problem.n)
        .enumerate()
        .take(problem.m)
    {
        let squared_norm: f64 = row.iter().map(|entry| entry * entry).sum();
        if squared_norm < f64::MIN_POSITIVE && row.iter().any(|entry| *entry != 0.0) {
            return (
                Some(DERIVED_CONSTRAINT_ROW_UNDERFLOW_DETAIL),
                Some(SecondClause::ConstraintRowUnderflow(i)),
            );
        }
    }
    (Some(NUMERICAL_DOMAIN_DETAIL), None)
}

/// RFC 072 §1.1 / §2, as RFC 082 §3.5 leaves it: the error says which rule was
/// broken and where, so nothing is worked out a second time. `problem` and
/// `step_scale` are read only for the numbers the second clause quotes.
///
/// A step that is not positive, or that can diverge, is blamed on
/// `[config].step_scale` only where the file wrote it: blaming it for a number
/// the user never wrote would be a fresh instance of the defect RFC 072
/// repairs.
fn diagnose_invalid_input(
    fault: InputFault,
    problem: &Problem,
    step_scale: Option<(f64, &'static str)>,
) -> (Option<&'static str>, Option<SecondClause>) {
    let written = step_scale.filter(|(_, origin)| *origin == STEP_SCALE_FROM_FILE);
    match (fault.input(), fault.fault(), fault.position()) {
        (Input::MaxIterations, Fault::NotPositive, _) => (Some(ZERO_MAX_ITERATIONS_DETAIL), None),
        (Input::ProjectionMaxSweeps, Fault::NotPositive, _) => {
            (Some(ZERO_PROJECTION_MAX_SWEEPS_DETAIL), None)
        }
        (Input::Tolerance, Fault::NotPositive, _) => (Some(NON_POSITIVE_TOLERANCE_DETAIL), None),
        (Input::ProjectionTolerance, Fault::NotPositive, _) => {
            (Some(NON_POSITIVE_PROJECTION_TOLERANCE_DETAIL), None)
        }
        (Input::Step, Fault::NotPositive, _) if written.is_some() => {
            (Some(NON_POSITIVE_STEP_SCALE_DETAIL), None)
        }
        (Input::Step, Fault::StepTooLarge, _) => match written.zip(largest_diagonal(problem)) {
            Some(((value, _), largest_diagonal)) => (
                Some(DIVERGENT_STEP_SCALE_DETAIL),
                Some(SecondClause::DivergentStepScale {
                    step_scale: value,
                    largest_diagonal,
                }),
            ),
            None => (None, None),
        },
        (Input::LowerBound, Fault::LowerAboveUpper, Some(Position::Element(element))) => {
            let index = element as usize;
            match problem.lower.get(index).zip(problem.upper.get(index)) {
                Some((&lower, &upper)) => (
                    Some(CROSSED_BOUNDS_DETAIL),
                    Some(SecondClause::BoundViolation {
                        index,
                        lower,
                        upper,
                    }),
                ),
                None => (None, None),
            }
        }
        (Input::ConstraintMatrix, Fault::ZeroRow, Some(Position::Row(row))) => (
            Some(ZERO_CONSTRAINT_ROW_DETAIL),
            Some(SecondClause::ZeroConstraintRow(row as usize)),
        ),
        _ => (None, None),
    }
}

/// RFC 072 §2.1 row *zero variables*: the only `InvalidDimension`
/// `read.rs`'s own `Problem` can produce (§3's proof, restated in
/// `ZERO_VARIABLES_DETAIL`'s own doc comment).
fn diagnose_invalid_dimension(fault: InputFault) -> (Option<&'static str>, Option<SecondClause>) {
    match (fault.input(), fault.fault()) {
        (Input::Variables, Fault::NotPositive) => (Some(ZERO_VARIABLES_DETAIL), None),
        _ => (None, None),
    }
}

/// The first non-finite entry in `quadratic`, named in the file's own
/// vocabulary: `quadratic_diag[row]` when the file used the sugar form and
/// the entry sits on the diagonal (the only place a sugar-form `quadratic`
/// can be non-finite -- every off-diagonal entry is `read.rs`'s own
/// `0.0`), `quadratic[flat index]` otherwise.
fn quadratic_non_finite_entry(problem: &Problem) -> Option<SecondClause> {
    let flat = problem
        .quadratic
        .iter()
        .position(|entry| !entry.is_finite())?;
    if problem.sugar_objective.is_some() {
        let row = flat / problem.n;
        if row == flat % problem.n {
            return Some(SecondClause::NonFiniteEntry {
                key: "quadratic_diag",
                index: Some(row),
            });
        }
    }
    Some(SecondClause::NonFiniteEntry {
        key: "quadratic",
        index: Some(flat),
    })
}

/// The input and place a [`SecondClause::NonFiniteEntry`] names, for the
/// error. The file gives a matrix as one flat array of `n` columns.
fn non_finite_fault(clause: &SecondClause, n: usize) -> InputFault {
    let SecondClause::NonFiniteEntry { key, index } = *clause else {
        return InputFault::new(Input::Unspecified, Fault::NotFinite);
    };
    let fault = InputFault::new(input_of_key(key), Fault::NotFinite);
    let Some(index) = index else { return fault };
    match key {
        "quadratic" | "constraint_matrix" => fault.at_entry(index / n, index % n),
        "quadratic_diag" => fault.at_entry(index, index),
        _ => fault.at_element(index),
    }
}

/// The first number of `[problem]` or `[config]` that is not finite, under the
/// key the file wrote it (RFC 072 §3): `[config]` first, then the objective,
/// the bounds, the constraints and `initial`. In the sugar form `quadratic`
/// and `linear` are derived, so it is `quadratic_diag` and `center` that are
/// named; a derivation that overflows from two finite factors is not a fault
/// of an entry, and is refused where it is found.
fn first_non_finite(problem: &Problem, config: &Config) -> Option<SecondClause> {
    let entry = |key, index| SecondClause::NonFiniteEntry { key, index };
    let first = |values: &[f64]| values.iter().position(|value| !value.is_finite());
    for (key, value) in [
        ("[config].step_scale", config.step_scale),
        ("[config].tolerance", Some(config.tolerance)),
        (
            "[config].projection_tolerance",
            Some(config.projection_tolerance),
        ),
    ] {
        if value.is_some_and(|value| !value.is_finite()) {
            return Some(entry(key, None));
        }
    }
    let objective = match problem.sugar_objective {
        Some(trace) => quadratic_non_finite_entry(problem).or_else(|| {
            trace
                .center_first_non_finite
                .map(|i| entry("center", Some(i)))
        }),
        None => first(&problem.linear)
            .map(|i| entry("linear", Some(i)))
            .or_else(|| quadratic_non_finite_entry(problem)),
    };
    objective.or_else(|| {
        [
            ("lower", &problem.lower),
            ("upper", &problem.upper),
            ("constraint_matrix", &problem.constraint_matrix),
            ("constraint_rhs", &problem.constraint_rhs),
            ("initial", &problem.initial),
        ]
        .into_iter()
        .find_map(|(key, values)| first(values).map(|i| entry(key, Some(i))))
    })
}

/// Every number in the file is already known finite (`first_non_finite`), so
/// what reaches this is the sugar form's derived linear term (RFC 072 §1.2).
fn diagnose_non_finite_input(problem: &Problem) -> (Option<&'static str>, Option<SecondClause>) {
    match problem.sugar_objective {
        Some(trace) if trace.derivation_overflowed => {
            (Some(SUGAR_DERIVATION_OVERFLOW_DETAIL), None)
        }
        _ => (None, None),
    }
}

/// RFC 079 §3.8: an `Overflow` with no cause in the setup happened during the
/// solve, and says what a non-finite value there says. Since RFC 077 the
/// kernels report one where a value does not fit.
///
/// RFC 072 `## 0.4 Amendment 3`'s three `overflow` origins, measured the
/// same way (obligation 5): origins (i) and (ii) are reached only through
/// `suggested_step_scale`'s `curvature_bounds` call (`step_scale: None`),
/// which `diagnose_curvature_overflow` recomputes since `diagnose` cannot
/// call that function and learn which row failed it, only that one did.
/// Origin (iii) is the kernel's own row-squared-norm scan over
/// `constraint_matrix`, reached at the final kernel call (`step_scale:
/// Some`) regardless of `step_scale`'s origin -- unlike (i)/(ii), nothing
/// about it depends on `suggested_step_scale` ever running.
fn diagnose_overflow(
    problem: &Problem,
    step_scale: Option<(f64, &'static str)>,
) -> (Option<&'static str>, Option<SecondClause>) {
    let cause = match step_scale {
        None => diagnose_curvature_overflow(problem),
        Some(_) => diagnose_constraint_row_overflow(problem),
    };
    match cause {
        (None, _) => diagnose_numerical_domain(problem),
        found => found,
    }
}

/// The kernel's row-squared-norm scan over `constraint_matrix`, recomputed.
fn diagnose_constraint_row_overflow(
    problem: &Problem,
) -> (Option<&'static str>, Option<SecondClause>) {
    for (i, row) in problem
        .constraint_matrix
        .chunks_exact(problem.n)
        .enumerate()
        .take(problem.m)
    {
        let squared_norm: f64 = row.iter().map(|entry| entry * entry).sum();
        if !squared_norm.is_finite() {
            return (
                Some(DERIVED_CONSTRAINT_ROW_OVERFLOW_DETAIL),
                Some(SecondClause::ConstraintRowOverflow(i)),
            );
        }
    }
    (None, None)
}

/// `curvature_bounds`'s own two overflow sites
/// (`crates/loeres/src/problem.rs`), recomputed rather than called:
/// `upper`, the max row sum of absolute values (origin (i) if that sum
/// itself overflows), and its reciprocal (origin (ii) if `upper` is finite
/// but small enough that `1.0 / upper` is not). `problem.n` is never `0`
/// here -- `n == 0` is `InvalidDimension`, caught at `program.shape()`
/// before any site this function is reached from can run (the same
/// invariant `largest_diagonal`'s own doc comment proves).
fn diagnose_curvature_overflow(problem: &Problem) -> (Option<&'static str>, Option<SecondClause>) {
    let mut upper = 0.0_f64;
    for (i, row) in problem
        .quadratic
        .chunks_exact(problem.n)
        .enumerate()
        .take(problem.n)
    {
        let row_sum: f64 = row.iter().map(|entry| entry.abs()).sum();
        if !row_sum.is_finite() {
            return (
                Some(DERIVED_CURVATURE_OVERFLOW_DETAIL),
                Some(SecondClause::CurvatureRowOverflow(i)),
            );
        }
        if row_sum > upper {
            upper = row_sum;
        }
    }
    if !(1.0_f64 / upper).is_finite() {
        return (
            Some(DERIVED_STEP_OVERFLOW_DETAIL),
            Some(SecondClause::SuggestedStepOverflow(upper)),
        );
    }
    (None, None)
}

/// `quadratic`'s largest diagonal entry, read as the flat row-major array
/// it already is -- `None` for `n == 0`, which cannot reach the
/// `InvalidInput` refusals `diagnose` reads this for (an empty `[problem]`
/// is `InvalidDimension`). `quadratic` is already known square by the time
/// any `InvalidInput` refusal is reached (`program.shape()` runs first), so
/// `i * problem.n + i` is always in bounds.
fn largest_diagonal(problem: &Problem) -> Option<f64> {
    (0..problem.n)
        .map(|i| problem.quadratic[i * problem.n + i])
        .fold(None, |running_max: Option<f64>, entry| {
            Some(running_max.map_or(entry, |m| m.max(entry)))
        })
}

/// RFC 071 §2.1: on the refusal path only, called after `require_symmetric`
/// has refused the matrix as not symmetric -- which it only reaches
/// once its own dimension check has passed (it returns `InvalidDimension`
/// first otherwise), so the matrix is square here. The scan below uses the
/// same order `require_symmetric` itself scans in
/// (`crates/loeres/src/access/matrix.rs`), so "first" names the same pair
/// here as there. An access error (which cannot happen for a matrix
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

/// Status `0` is the kernel's [`SolveStatus::Converged`]: the point returned
/// passed the test of RFC 081 §3, with every row within
/// `projection_tolerance`. A projection cut off on the way, or at the point
/// itself, does not refuse a point that passes.
#[must_use]
pub fn reports_success(report: &ConstrainedReport<f64>) -> bool {
    matches!(report.status(), SolveStatus::Converged)
}

#[cfg(test)]
mod tests;
