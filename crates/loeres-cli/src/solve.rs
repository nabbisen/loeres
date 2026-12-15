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

/// RFC 072 §2.1 row 1: the kernel's own crossed-bounds refusal
/// (`crates/loeres-cluster/src/solve/projected_first_order.rs:195`) carries
/// no payload beyond `SolverError::InvalidInput`, diagnosed here from
/// `problem.lower`/`problem.upper` after the fact. The offending
/// `(i, lower[i], upper[i])` is a `SecondClause::BoundViolation`, appended
/// separately by this crate's `diagnose` function, not part of this
/// constant.
pub const CROSSED_BOUNDS_DETAIL: &str = "`lower` is greater than `upper` for at least one \
    variable, so the box this file describes contains no point at all — a transposed pair of \
    bound arrays is the commonest cause";

/// RFC 072 §2.1 row 2: `ProjectedFirstOrderConfig::validate`'s
/// `max_iterations == 0` check (`crates/loeres-cluster/src/model.rs:120`).
pub const ZERO_MAX_ITERATIONS_DETAIL: &str = "`[config].max_iterations` is `0`, so the solve is \
    asked to stop before it takes a step; omit the key for this door's default of `5000`";

/// RFC 072 §2.1 row 3: the same `validate`'s `tolerance <= 0` check
/// (`:126`), reached only once `tolerance` is already known finite --
/// non-finite `tolerance` is a different code, diagnosed in S2.
pub const NON_POSITIVE_TOLERANCE_DETAIL: &str = "`[config].tolerance` is not positive, and a \
    convergence test against a non-positive tolerance can never be met; omit the key for this \
    door's default of `1e-10`";

/// RFC 072 §2.1 row 4 / §2.2: the kernel's own `step_scale <= 0` check
/// (`crates/loeres-cluster/src/solve/constrained.rs:655` -- architect
/// review 182 N2 / RFC 072 `## 0.3 Amendment 2` restated this from the
/// unconstrained kernel's site this doc comment first, wrongly, cited).
/// Reached only when `step_scale_origin == STEP_SCALE_FROM_FILE` --
/// `suggested_step_scale_is_always_positive_when_not_all_zero` (below, in
/// `tests`) pins that the suggested branch cannot produce a non-positive
/// value, so this string never blames a number the user did not write.
pub const NON_POSITIVE_STEP_SCALE_DETAIL: &str = "`[config].step_scale` is not positive, and a \
    step of zero or less cannot make progress; omit the key to let this door compute one from \
    the problem";

/// RFC 072 `## 0.3 Amendment 2` row: `constrained.rs:109`'s `||`, second
/// half -- `projection_max_sweeps == 0`, checked by the same `validate` call
/// as `ZERO_MAX_ITERATIONS_DETAIL`, immediately after it.
pub const ZERO_PROJECTION_MAX_SWEEPS_DETAIL: &str = "`[config].projection_max_sweeps` is `0`, \
    so each projection is asked to stop before it takes a sweep; omit the key for this door's \
    default of `100000`";

/// RFC 072 `## 0.3 Amendment 2` row: `constrained.rs:116`'s loop, second
/// element -- `projection_tolerance <= 0`, reached only once it is already
/// known finite (non-finite is S2's). The convergence criterion named here
/// is `ConstrainedProjectedConfig::projection_tolerance`'s own doc comment
/// (`crates/loeres-cluster/src/solve/constrained.rs:90-98`): a projection is
/// converged only when the iterate's change, the multipliers' change, and
/// the terminal constraint violation are all within it in the same sweep.
pub const NON_POSITIVE_PROJECTION_TOLERANCE_DETAIL: &str = "`[config].projection_tolerance` is \
    not positive, and a projection is converged only when the iterate's change, the \
    multipliers' change, and the terminal constraint violation are all within it in the same \
    sweep; omit the key for this door's default of `1e-10`";

/// RFC 072 `## 0.3 Amendment 2` row: `constrained.rs:695`'s RFC 032 check,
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
    by the largest diagonal entry of `quadratic` (or `quadratic_diag`), where a projected \
    gradient step is provably divergent (RFC 032); omit the key to let this door compute one \
    from the problem";

/// RFC 072 `## 0.3 Amendment 2` row: `constrained.rs:728`'s row-norm check,
/// the `sum_sq <= 0` arm -- a constraint row that is all zero (the `NaN` and
/// `Infinite` arms immediately above it are `NumericalDomain` and
/// `Overflow`, different codes `diagnose` never reaches this string from).
/// `m == 0` (no constraint rows at all) never enters this check's loop, so a
/// file with no `constraint_matrix` cannot reach this string either.
pub const ZERO_CONSTRAINT_ROW_DETAIL: &str = "a row of `constraint_matrix` is all zeros, and \
    this door's projection needs every row to have a direction; a row that constrains nothing \
    is removed rather than written as zeros";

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
        Err(error) => return refused(error, problem, config, None),
    };
    let shape = match program.shape() {
        Ok(shape) => shape,
        Err(error) => return refused(error, problem, config, None),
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
            Err(error) => return refused(error, problem, config, None),
        },
    };

    let mut x = match DenseVector::from_vec(problem.initial.clone()) {
        Ok(x) => x,
        Err(error) => {
            return refused(
                error,
                problem,
                config,
                Some((step_scale, step_scale_origin)),
            );
        }
    };
    let mut workspace = match ClusterConstrainedWorkspace::new(shape.variables, shape.constraints) {
        Ok(workspace) => workspace,
        Err(error) => {
            return refused(
                error,
                problem,
                config,
                Some((step_scale, step_scale_origin)),
            );
        }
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
        Err(error) => refused(
            error,
            problem,
            config,
            Some((step_scale, step_scale_origin)),
        ),
    }
}

/// RFC 072 §2: the one seam every no-detail refusal passes through.
/// `diagnose` runs **after** the refusal is already decided and cannot
/// change it -- it is given `error` and returns only text and an optional
/// `SecondClause`, never a different [`SolverError`]. `exit_status_for_
/// error(refusal.error)` downstream still reads the same `error` the
/// kernel returned, so no exit status can move by adding a diagnosis here
/// (RFC 072 §2, the structural difference from mechanism (a), which RFC 071
/// §2.3's N4 measured moving one).
fn refused(
    error: SolverError,
    problem: &Problem,
    config: &Config,
    step_scale: Option<(f64, &'static str)>,
) -> Outcome {
    let (detail, second_clause) = diagnose(error, problem, config, step_scale);
    Outcome::Refused(Refusal {
        error,
        detail,
        second_clause,
    })
}

/// RFC 072 §1.1 / §2: `error` is the only input that decides *whether* to
/// refuse; `problem`, `config` and `step_scale` are read here only to say
/// *why*, and only for the one error code (`InvalidInput`) this slice
/// diagnoses. Every other code returns `(None, None)` -- the fallback that
/// keeps today's line (RFC 072 §2.3 third bullet / handoff trap 4) -- which
/// is also what keeps this seam safe to call from every refusal site, not
/// only the ones this slice's conditions can reach.
///
/// The eight checks below run in the order
/// `crates/loeres-cluster/src/solve/constrained.rs`'s own `InvalidInput`
/// sites do -- **not** `projected_first_order.rs`'s, the unconstrained
/// kernel's own sites, which the first version of this function and of RFC
/// 072 §1.1 both wrongly read (architect review 182 N2 / RFC 072
/// `## 0.3 Amendment 2`): `:109`'s pair (`max_iterations`, then
/// `projection_max_sweeps`), `:116`'s loop (`tolerance`, then
/// `projection_tolerance`), `:655`'s non-positive `step_scale`, `:695`'s
/// divergent `step_scale`, `:706`'s crossed bounds, `:728`'s all-zero
/// constraint row. So when more than one condition holds at once, "first"
/// names the one the kernel itself stopped on rather than an arbitrary
/// other truth.
fn diagnose(
    error: SolverError,
    problem: &Problem,
    config: &Config,
    step_scale: Option<(f64, &'static str)>,
) -> (Option<&'static str>, Option<SecondClause>) {
    if error != SolverError::InvalidInput {
        return (None, None);
    }
    if config.max_iterations == 0 {
        return (Some(ZERO_MAX_ITERATIONS_DETAIL), None);
    }
    if config.projection_max_sweeps == 0 {
        return (Some(ZERO_PROJECTION_MAX_SWEEPS_DETAIL), None);
    }
    if config.tolerance <= 0.0 {
        return (Some(NON_POSITIVE_TOLERANCE_DETAIL), None);
    }
    if config.projection_tolerance <= 0.0 {
        return (Some(NON_POSITIVE_PROJECTION_TOLERANCE_DETAIL), None);
    }
    // RFC 072 §2.2 / corrections handoff §1-2: only `[config].step_scale`
    // can be non-positive or divergent here.
    // `suggested_step_scale_is_always_positive_when_not_all_zero` (in
    // `tests`) pins that the suggested branch can be neither, so both arms
    // are gated on the origin rather than on the value alone -- blaming
    // `[config].step_scale` for a number the user never wrote would be a
    // fresh instance of the defect this RFC repairs.
    if let Some((value, origin)) = step_scale {
        if origin == STEP_SCALE_FROM_FILE {
            if value <= 0.0 {
                return (Some(NON_POSITIVE_STEP_SCALE_DETAIL), None);
            }
            if let Some(largest_diagonal) = largest_diagonal(problem) {
                if value * largest_diagonal >= 2.0 {
                    return (
                        Some(DIVERGENT_STEP_SCALE_DETAIL),
                        Some(SecondClause::DivergentStepScale {
                            step_scale: value,
                            largest_diagonal,
                        }),
                    );
                }
            }
        }
    }
    for i in 0..problem.lower.len().min(problem.upper.len()) {
        let (lower, upper) = (problem.lower[i], problem.upper[i]);
        if lower.is_finite() && upper.is_finite() && lower > upper {
            return (
                Some(CROSSED_BOUNDS_DETAIL),
                Some(SecondClause::BoundViolation {
                    index: i,
                    lower,
                    upper,
                }),
            );
        }
    }
    // Review 183 N4: `chunks_exact(problem.n)` cannot index out of range,
    // unlike the `i * n..(i + 1) * n` slicing this replaced -- the same
    // argument `largest_diagonal`'s doc comment makes in prose, made
    // structural here instead of argued a second time.
    for (i, row) in problem
        .constraint_matrix
        .chunks_exact(problem.n)
        .enumerate()
        .take(problem.m)
    {
        if row.iter().all(|entry| *entry == 0.0) {
            return (
                Some(ZERO_CONSTRAINT_ROW_DETAIL),
                Some(SecondClause::ZeroConstraintRow(i)),
            );
        }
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
