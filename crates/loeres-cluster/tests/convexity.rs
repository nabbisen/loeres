//! RFC 081 §7 and Amendment 2: a cluster solve refuses a `Q` that is visibly
//! not convex, unless the caller vouched for it.

use std::marker::PhantomData;
use std::sync::atomic::{AtomicUsize, Ordering};

use loeres::scalar::Q32;
use loeres_backend_std::{SparseIngestOptions, SparseMatrix};
use loeres_cluster::{
    BoxBounds, BoxCacheOptions, BoxConfig, BoxWorkspace, CacheableBoxProblem,
    CachedValidationEvidence, ClusterCancellationToken, ClusterExecutionContext,
    ClusterValidationPolicy, ConstrainedConfig, ConstrainedWorkspace, DenseMatrix, DenseVector,
    Fault, FiniteEvidence, HasInequalities, InequalityKind, Input, InputFault, LinearInequalities,
    MatrixAccess, NoInequalities, Objective, ProvidedValidationEvidence, QuadraticObjective,
    SolverError, Step, TrustToken, TrustedByCaller, ValidationEvidenceCache, ValidationScope,
    solve_box, solve_box_cached, solve_constrained,
};

const FINITE: ValidationScope = ValidationScope::FINITE;
const CONFIG: ValidationScope = ValidationScope::PROBLEM_CONFIG;
const SYMMETRY: ValidationScope = ValidationScope::SYMMETRY;
const PSD: ValidationScope = ValidationScope::POSITIVE_SEMIDEFINITE;

const GOOD: [f64; 4] = [2.0, 1.0, 1.0, 2.0];
const ASYMMETRIC: [f64; 4] = [1.0, 0.5, 0.0, 1.0];
const INDEFINITE: [f64; 4] = [1.0, 2.0, 2.0, 1.0];
const SINGULAR: [f64; 4] = [1.0, 1.0, 1.0, 1.0];

/// `½ xᵀQx` in the box `[-1, 1]ⁿ`.
struct Boxed<M: MatrixAccess> {
    q: M,
    c: Vec<M::Scalar>,
    lo: Vec<M::Scalar>,
    hi: Vec<M::Scalar>,
}

/// The same with no rows, for a constrained solve.
struct Rowless<M: MatrixAccess> {
    boxed: Boxed<M>,
    a: DenseMatrix<M::Scalar>,
}

impl<M> QuadraticObjective for Boxed<M>
where
    M: MatrixAccess,
    M::Scalar: loeres_cluster::AccumulateScalar,
{
    type Hessian = M;
    fn hessian(&self) -> &M {
        &self.q
    }
    fn linear_term(&self) -> &[M::Scalar] {
        &self.c
    }
}

impl<M> BoxBounds for Boxed<M>
where
    M: MatrixAccess,
    M::Scalar: loeres_cluster::AccumulateScalar,
{
    type Inequalities = NoInequalities;
    fn lower_bounds(&self) -> &[M::Scalar] {
        &self.lo
    }
    fn upper_bounds(&self) -> &[M::Scalar] {
        &self.hi
    }
}

impl<M> QuadraticObjective for Rowless<M>
where
    M: MatrixAccess,
    M::Scalar: loeres_cluster::AccumulateScalar,
{
    type Hessian = M;
    fn hessian(&self) -> &M {
        &self.boxed.q
    }
    fn linear_term(&self) -> &[M::Scalar] {
        &self.boxed.c
    }
}

impl<M> BoxBounds for Rowless<M>
where
    M: MatrixAccess,
    M::Scalar: loeres_cluster::AccumulateScalar,
{
    type Inequalities = HasInequalities;
    fn lower_bounds(&self) -> &[M::Scalar] {
        &self.boxed.lo
    }
    fn upper_bounds(&self) -> &[M::Scalar] {
        &self.boxed.hi
    }
}

impl<M> LinearInequalities for Rowless<M>
where
    M: MatrixAccess,
    M::Scalar: loeres_cluster::AccumulateScalar,
{
    type Constraints = DenseMatrix<M::Scalar>;
    fn constraint_matrix(&self) -> &Self::Constraints {
        &self.a
    }
    fn constraint_rhs(&self) -> &[M::Scalar] {
        &[]
    }
}

fn boxed<M>(q: M) -> Boxed<M>
where
    M: MatrixAccess<Scalar = f64>,
{
    let n = q.dims().rows;
    Boxed {
        q,
        c: vec![0.0; n],
        lo: vec![-1.0; n],
        hi: vec![1.0; n],
    }
}

fn rowless<M>(q: M) -> Rowless<M>
where
    M: MatrixAccess<Scalar = f64>,
{
    let n = q.dims().rows;
    Rowless {
        boxed: boxed(q),
        a: DenseMatrix::from_row_major_vec(0, n, Vec::new()).unwrap(),
    }
}

fn dense(q: &[f64]) -> DenseMatrix<f64> {
    let n = q.len().isqrt();
    DenseMatrix::from_row_major_vec(n, n, q.to_vec()).unwrap()
}

fn context(policy: ClusterValidationPolicy) -> ClusterExecutionContext {
    ClusterExecutionContext::new(ClusterCancellationToken::new(), 0, policy)
}

fn trusting(scope: ValidationScope) -> ClusterValidationPolicy {
    let token = TrustToken::new(1);
    ClusterValidationPolicy::TrustedByCaller(TrustedByCaller::caller_assertion(scope, token, None))
}

/// The record's scope from a box solve and from a constrained one.
fn both<M>(q: impl Fn() -> M, policy: ClusterValidationPolicy) -> [Outcome; 2]
where
    M: MatrixAccess<Scalar = f64>,
{
    let context = context(policy);
    let n = q().dims().rows;
    let mut x = DenseVector::from_vec(vec![0.0; n]).unwrap();
    let mut workspace = BoxWorkspace::new(n).unwrap();
    let config = BoxConfig::new(Step::Uniform(0.25), 1e-9);
    let first = solve_box(&boxed(q()), &mut x, &mut workspace, &config, &context)
        .map(|record| record.checked_scope());

    let mut x = DenseVector::from_vec(vec![0.0; n]).unwrap();
    let mut workspace = ConstrainedWorkspace::new(n, 0).unwrap();
    let config = ConstrainedConfig::new(Step::Uniform(0.25), 1e-9, 1e-9);
    let second = solve_constrained(&rowless(q()), &mut x, &mut workspace, &config, &context)
        .map(|record| record.checked_scope());
    [first, second]
}

type Outcome = Result<ValidationScope, SolverError>;

fn refused(fault: InputFault) -> [Outcome; 2] {
    [Err(SolverError::InvalidInput(fault)); 2]
}

fn accepted(scope: ValidationScope) -> [Outcome; 2] {
    [Ok(scope); 2]
}

fn hessian(broke: Fault) -> InputFault {
    InputFault::new(Input::Hessian, broke)
}

#[test]
fn a_negative_diagonal_entry_is_refused_under_every_policy() {
    let expected = refused(hessian(Fault::Negative).at_entry(0, 0));
    for policy in [
        ClusterValidationPolicy::ValidateAllInputs,
        ClusterValidationPolicy::RespectBackendValidationState,
        trusting(ValidationScope::ALL),
    ] {
        assert_eq!(both(|| dense(&[-1.0]), policy), expected, "{policy:?}");
    }
}

#[test]
fn where_finiteness_is_trusted_a_value_that_is_not_finite_is_found_by_the_loop() {
    let outcomes = both(|| dense(&[f64::NAN]), trusting(FINITE));
    assert_eq!(outcomes, [Err(SolverError::NumericalDomain); 2]);
}

#[test]
fn an_asymmetric_or_indefinite_matrix_is_refused_unless_vouched_for() {
    let cases = [
        (ASYMMETRIC, hessian(Fault::NotSymmetric).at_entry(0, 1)),
        (INDEFINITE, hessian(Fault::NotPositiveSemidefinite)),
    ];
    for (q, fault) in cases {
        for policy in [
            ClusterValidationPolicy::ValidateAllInputs,
            ClusterValidationPolicy::RespectBackendValidationState,
            trusting(FINITE),
        ] {
            assert_eq!(both(|| dense(&q), policy), refused(fault), "{policy:?}");
        }
        // Vouched for, and finiteness still scanned: nothing is recorded as
        // checked that was not.
        assert_eq!(
            both(|| dense(&q), trusting(SYMMETRY | PSD)),
            accepted(CONFIG | FINITE),
        );
    }
}

/// Each of symmetry and semidefiniteness counts for itself.
#[test]
fn vouching_for_one_check_leaves_the_other() {
    assert_eq!(
        both(|| dense(&INDEFINITE), trusting(SYMMETRY)),
        refused(hessian(Fault::NotPositiveSemidefinite))
    );
    assert_eq!(
        both(|| dense(&ASYMMETRIC), trusting(PSD)),
        refused(hessian(Fault::NotSymmetric).at_entry(0, 1))
    );
    assert_eq!(
        both(|| dense(&INDEFINITE), trusting(PSD)),
        accepted(CONFIG | FINITE | SYMMETRY)
    );
}

#[test]
fn what_was_checked_is_recorded() {
    let policy = ClusterValidationPolicy::ValidateAllInputs;
    for q in [GOOD, SINGULAR] {
        assert_eq!(
            both(|| dense(&q), policy),
            accepted(CONFIG | FINITE | SYMMETRY | PSD),
            "{q:?}"
        );
    }
    assert_eq!(
        both(|| dense(&GOOD), trusting(FINITE)),
        accepted(CONFIG | SYMMETRY | PSD)
    );
}

fn evidence(scope: ValidationScope) -> CachedValidationEvidence {
    CachedValidationEvidence {
        model_checked_scope: scope,
        finite: FiniteEvidence::Scanned,
    }
}

fn cached_solve(
    problem: &CacheableBoxProblem<Boxed<DenseMatrix<f64>>>,
    options: &BoxCacheOptions<'_>,
    policy: ClusterValidationPolicy,
) -> Outcome {
    let mut x = DenseVector::from_vec(vec![0.0; 2]).unwrap();
    let mut workspace = BoxWorkspace::new(2).unwrap();
    let config = BoxConfig::new(Step::Uniform(0.25), 1e-9);
    solve_box_cached(
        problem,
        &mut x,
        &mut workspace,
        &config,
        &context(policy),
        options,
    )
    .map(|record| record.checked_scope())
}

/// Evidence stands for the checks it names, where the solve accepts it.
#[test]
fn cached_evidence_vouches_for_the_checks_it_covers() {
    let problem = CacheableBoxProblem::new(boxed(dense(&INDEFINITE))).unwrap();
    let respect = ClusterValidationPolicy::RespectBackendValidationState;
    let refused = Err(SolverError::InvalidInput(hessian(
        Fault::NotPositiveSemidefinite,
    )));

    let finite_only = ProvidedValidationEvidence {
        key: problem.evidence_key(),
        evidence: evidence(FINITE),
    };
    let options = BoxCacheOptions {
        provided_evidence: Some(&finite_only),
        cache: None,
    };
    assert_eq!(cached_solve(&problem, &options, respect), refused);

    let all = ProvidedValidationEvidence {
        key: problem.evidence_key(),
        evidence: evidence(FINITE | SYMMETRY | PSD),
    };
    let options = BoxCacheOptions {
        provided_evidence: Some(&all),
        cache: None,
    };
    assert_eq!(
        cached_solve(&problem, &options, respect),
        Ok(CONFIG | FINITE | SYMMETRY | PSD)
    );
    // Under another policy evidence stands for nothing.
    assert_eq!(
        cached_solve(
            &problem,
            &options,
            ClusterValidationPolicy::ValidateAllInputs
        ),
        refused
    );

    let mut cache = ValidationEvidenceCache::new();
    cache
        .insert(problem.evidence_key(), evidence(FINITE | SYMMETRY | PSD))
        .unwrap();
    let options = BoxCacheOptions {
        provided_evidence: None,
        cache: Some(&cache),
    };
    assert_eq!(
        cached_solve(&problem, &options, respect),
        Ok(CONFIG | FINITE | SYMMETRY | PSD)
    );
}

fn identity(n: usize) -> SparseMatrix<f64> {
    let triplets: Vec<_> = (0..n).map(|i| (i, i, 1.0)).collect();
    SparseMatrix::from_triplets(n, n, &triplets, SparseIngestOptions::default()).unwrap()
}

fn too_large() -> [Outcome; 2] {
    let fault = InputFault::new(Input::Variables, Fault::TooLargeToCheck);
    [Err(SolverError::InvalidDimension(fault)); 2]
}

#[test]
fn a_problem_above_4096_variables_is_refused_unless_vouched_for() {
    let policy = ClusterValidationPolicy::ValidateAllInputs;
    assert_eq!(both(|| identity(4097), policy), too_large());
    assert_eq!(
        both(|| identity(4097), trusting(SYMMETRY | PSD)),
        accepted(CONFIG | FINITE)
    );
}

#[test]
fn a_sparse_problem_of_50_000_variables_is_refused_at_once() {
    assert_eq!(both(|| identity(50_000), trusting(FINITE)), too_large());
}

/// The sparse identity, whose gradient is written from what it is: the product
/// with `Q` reads all `n²` entries, which at 50,000 is minutes of a test build.
struct Identity<K> {
    q: SparseMatrix<f64>,
    c: Vec<f64>,
    lo: Vec<f64>,
    hi: Vec<f64>,
    a: DenseMatrix<f64>,
    rows: PhantomData<K>,
}

impl<K> Identity<K> {
    fn new(n: usize) -> Self {
        Self {
            q: identity(n),
            c: vec![0.0; n],
            lo: vec![-1.0; n],
            hi: vec![1.0; n],
            a: DenseMatrix::from_row_major_vec(0, n, Vec::new()).unwrap(),
            rows: PhantomData,
        }
    }
}

impl<K> QuadraticObjective for Identity<K> {
    type Hessian = SparseMatrix<f64>;
    fn hessian(&self) -> &SparseMatrix<f64> {
        &self.q
    }
    fn linear_term(&self) -> &[f64] {
        &self.c
    }
    fn quadratic_gradient_into(&self, x: &[f64], gradient: &mut [f64]) -> Result<(), SolverError> {
        gradient.copy_from_slice(x);
        Ok(())
    }
    fn quadratic_term_sizes_into(&self, x: &[f64], sizes: &mut [f64]) -> Result<(), SolverError> {
        for (size, x) in sizes.iter_mut().zip(x) {
            *size = x.abs();
        }
        Ok(())
    }
}

impl<K: InequalityKind> BoxBounds for Identity<K> {
    type Inequalities = K;
    fn lower_bounds(&self) -> &[f64] {
        &self.lo
    }
    fn upper_bounds(&self) -> &[f64] {
        &self.hi
    }
}

impl LinearInequalities for Identity<HasInequalities> {
    type Constraints = DenseMatrix<f64>;
    fn constraint_matrix(&self) -> &DenseMatrix<f64> {
        &self.a
    }
    fn constraint_rhs(&self) -> &[f64] {
        &[]
    }
}

#[test]
fn a_sparse_problem_of_50_000_variables_is_solved_when_vouched_for() {
    let n = 50_000;
    let context = context(trusting(FINITE | SYMMETRY | PSD));

    let mut x = DenseVector::from_vec(vec![0.0; n]).unwrap();
    let mut workspace = BoxWorkspace::new(n).unwrap();
    let config = BoxConfig::new(Step::Uniform(0.25), 1e-9);
    let problem = Identity::<NoInequalities>::new(n);
    let record = solve_box(&problem, &mut x, &mut workspace, &config, &context).unwrap();
    assert_eq!(record.checked_scope(), CONFIG);

    let mut workspace = ConstrainedWorkspace::new(n, 0).unwrap();
    let config = ConstrainedConfig::new(Step::Uniform(0.25), 1e-9, 1e-9);
    let problem = Identity::<HasInequalities>::new(n);
    let record = solve_constrained(&problem, &mut x, &mut workspace, &config, &context).unwrap();
    assert_eq!(record.checked_scope(), CONFIG);
}

/// An objective of its own that asks for the whole scratch, and says what it
/// was given.
struct Asks {
    n: usize,
    lo: Vec<f64>,
    hi: Vec<f64>,
    given: AtomicUsize,
    at: AtomicUsize,
}

impl Asks {
    fn new(n: usize) -> Self {
        Self {
            n,
            lo: vec![-1.0; n],
            hi: vec![1.0; n],
            given: AtomicUsize::new(0),
            at: AtomicUsize::new(0),
        }
    }

    fn solve(&self, workspace: &mut BoxWorkspace<f64>) -> Outcome {
        let mut x = DenseVector::from_vec(vec![0.0; self.n]).unwrap();
        let config = BoxConfig::new(Step::Uniform(0.25), 1e-9);
        let context = context(ClusterValidationPolicy::ValidateAllInputs);
        solve_box(self, &mut x, workspace, &config, &context).map(|record| record.checked_scope())
    }
}

impl Objective for Asks {
    type Scalar = f64;
    fn variables(&self) -> usize {
        self.n
    }
    fn gradient_into(&self, _: &[f64], gradient: &mut [f64]) -> Result<(), SolverError> {
        gradient.fill(0.0);
        Ok(())
    }
    fn check_convexity(
        &self,
        _: ValidationScope,
        scratch: &mut [f64],
        _: &mut dyn FnMut() -> bool,
    ) -> Result<ValidationScope, SolverError> {
        if scratch.is_empty() {
            return Ok(ValidationScope::EMPTY);
        }
        if scratch.len() < self.n * self.n {
            return Err(SolverError::WorkspaceTooSmall);
        }
        self.given.store(scratch.len(), Ordering::Relaxed);
        self.at.store(scratch.as_ptr() as usize, Ordering::Relaxed);
        Ok(SYMMETRY)
    }
}

impl BoxBounds for Asks {
    type Inequalities = NoInequalities;
    fn lower_bounds(&self) -> &[f64] {
        &self.lo
    }
    fn upper_bounds(&self) -> &[f64] {
        &self.hi
    }
}

#[test]
fn a_custom_check_is_given_up_to_4096_squared_and_no_more() {
    let at_the_limit = Asks::new(4096);
    let mut workspace = BoxWorkspace::new(4096).unwrap();
    assert_eq!(
        at_the_limit.solve(&mut workspace),
        Ok(CONFIG | FINITE | SYMMETRY)
    );
    assert_eq!(at_the_limit.given.load(Ordering::Relaxed), 4096 * 4096);

    let past_it = Asks::new(4097);
    let mut workspace = BoxWorkspace::new(4097).unwrap();
    assert_eq!(past_it.solve(&mut workspace), too_large()[0]);
    assert_eq!(past_it.given.load(Ordering::Relaxed), 0);
}

#[test]
fn the_workspace_keeps_its_scratch() {
    let problem = Asks::new(3);
    let mut workspace = BoxWorkspace::new(3).unwrap();
    problem.solve(&mut workspace).unwrap();
    let first = problem.at.load(Ordering::Relaxed);
    problem.solve(&mut workspace).unwrap();
    assert_eq!(problem.given.load(Ordering::Relaxed), 9);
    assert_eq!(problem.at.load(Ordering::Relaxed), first);
}

/// An objective that writes no check is not refused, at any size.
#[test]
fn a_custom_objective_without_a_check_is_solved_at_any_size() {
    struct Flat {
        lo: Vec<f64>,
        hi: Vec<f64>,
    }
    impl Objective for Flat {
        type Scalar = f64;
        fn variables(&self) -> usize {
            self.lo.len()
        }
        fn gradient_into(&self, _: &[f64], gradient: &mut [f64]) -> Result<(), SolverError> {
            gradient.fill(0.0);
            Ok(())
        }
    }
    impl BoxBounds for Flat {
        type Inequalities = NoInequalities;
        fn lower_bounds(&self) -> &[f64] {
            &self.lo
        }
        fn upper_bounds(&self) -> &[f64] {
            &self.hi
        }
    }
    let problem = Flat {
        lo: vec![-1.0; 10_000],
        hi: vec![1.0; 10_000],
    };
    let mut x = DenseVector::from_vec(vec![0.0; 10_000]).unwrap();
    let mut workspace = BoxWorkspace::new(10_000).unwrap();
    let config = BoxConfig::new(Step::Uniform(0.25), 1e-9);
    let context = context(ClusterValidationPolicy::ValidateAllInputs);
    let record = solve_box(&problem, &mut x, &mut workspace, &config, &context).unwrap();
    assert_eq!(record.checked_scope(), CONFIG | FINITE);
}

/// Fixed point has no check for semidefiniteness, and the record does not claim
/// one.
#[test]
fn a_fixed_point_solve_records_symmetry_and_not_semidefiniteness() {
    type Q = Q32<16>;
    let q = |v: f64| Q::from_f64(v).unwrap();
    let solve = |values: [f64; 4]| {
        let problem = Boxed {
            q: DenseMatrix::from_row_major_vec(2, 2, values.map(q).to_vec()).unwrap(),
            c: vec![q(0.0); 2],
            lo: vec![q(-1.0); 2],
            hi: vec![q(1.0); 2],
        };
        let mut x = DenseVector::from_vec(vec![q(0.0); 2]).unwrap();
        let mut workspace = BoxWorkspace::new(2).unwrap();
        let config = BoxConfig::new(Step::Uniform(q(0.25)), q(0.001));
        let context = context(ClusterValidationPolicy::ValidateAllInputs);
        solve_box(&problem, &mut x, &mut workspace, &config, &context)
            .map(|record| record.checked_scope())
    };
    assert_eq!(solve(GOOD), Ok(CONFIG | FINITE | SYMMETRY));
    assert_eq!(solve(INDEFINITE), Ok(CONFIG | FINITE | SYMMETRY));
    assert_eq!(
        solve(ASYMMETRIC),
        Err(SolverError::InvalidInput(
            hessian(Fault::NotSymmetric).at_entry(0, 1)
        ))
    );
}
