//! The generated problems on the cluster kernels.

use loeres::scalar::Q32;
use loeres::{
    BoxBounds, BoxConfig, ConstrainedConfig, HasInequalities, LinearInequalities, MatrixView,
    NoInequalities, QuadraticObjective, Step, VectorAccess,
};
use loeres_backend_std::{DenseMatrix, DenseVector};
use loeres_cluster as cluster;
use loeres_cluster::{
    BoxWorkspace, ClusterCancellationToken, ClusterExecutionContext, ClusterValidationPolicy,
    ConstrainedWorkspace,
};

use super::cases::Problem;
use super::scalar::RecordScalar;
use super::{Finished, Outcome, check_proof, line};

fn scalars<S: RecordScalar>(values: &[i32]) -> Vec<S> {
    values.iter().map(|value| S::from_units(*value)).collect()
}

fn dense<S: RecordScalar>(values: &[i32]) -> Result<DenseVector<S>, String> {
    DenseVector::from_vec(scalars(values)).map_err(|error| format!("{error}"))
}

fn matrix<S: RecordScalar>(n: usize, values: &[i32]) -> Result<DenseMatrix<S>, String> {
    DenseMatrix::from_row_major_vec(n, n, scalars(values)).map_err(|error| format!("{error}"))
}

fn taken<S: RecordScalar>(x: &DenseVector<S>) -> Result<Vec<S>, String> {
    (0..x.len())
        .map(|index| x.get(index).map_err(|error| format!("{error}")))
        .collect()
}

fn context() -> ClusterExecutionContext {
    ClusterExecutionContext::new(
        ClusterCancellationToken::new(),
        0,
        ClusterValidationPolicy::ValidateAllInputs,
    )
}

struct BoxQp<S> {
    q: DenseMatrix<S>,
    c: DenseVector<S>,
    lower: DenseVector<S>,
    upper: DenseVector<S>,
}

impl<S: RecordScalar> QuadraticObjective for BoxQp<S> {
    type Hessian = DenseMatrix<S>;
    fn hessian(&self) -> &Self::Hessian {
        &self.q
    }
    fn linear_term(&self) -> &[S] {
        self.c.as_slice()
    }
}

impl<S: RecordScalar> BoxBounds for BoxQp<S> {
    type Inequalities = NoInequalities;
    fn lower_bounds(&self) -> &[S] {
        self.lower.as_slice()
    }
    fn upper_bounds(&self) -> &[S] {
        self.upper.as_slice()
    }
}

fn solve_box<S: RecordScalar>(name: &str, problem: &Problem) -> Result<String, String> {
    let qp = BoxQp::<S> {
        q: matrix(problem.n, &problem.q)?,
        c: dense(&problem.c)?,
        lower: dense(&problem.lower)?,
        upper: dense(&problem.upper)?,
    };
    let mut x = dense::<S>(&problem.start)?;
    let mut workspace = BoxWorkspace::new(problem.n).map_err(|error| format!("{error}"))?;
    let step = Step::Uniform(S::from_units(problem.step));
    let mut config = BoxConfig::new(step, S::from_units(problem.tolerance));
    config.max_iterations = problem.max_iterations;
    let result =
        cluster::solve_box(&qp, &mut x, &mut workspace, &config, &context()).map(|record| {
            Finished {
                report: record.report().core(),
                constraints: None,
                weights: None,
            }
        });
    Ok(line(
        &format!("{name}/cluster/{}", S::NAME),
        &Outcome {
            result,
            x: taken(&x)?,
        },
    ))
}

struct ConstrainedQp<'a, S: RecordScalar> {
    q: DenseMatrix<S>,
    c: DenseVector<S>,
    lower: DenseVector<S>,
    upper: DenseVector<S>,
    a: MatrixView<'a, S>,
    b: &'a [S],
}

impl<S: RecordScalar> QuadraticObjective for ConstrainedQp<'_, S> {
    type Hessian = DenseMatrix<S>;
    fn hessian(&self) -> &Self::Hessian {
        &self.q
    }
    fn linear_term(&self) -> &[S] {
        self.c.as_slice()
    }
}

impl<S: RecordScalar> BoxBounds for ConstrainedQp<'_, S> {
    type Inequalities = HasInequalities;
    fn lower_bounds(&self) -> &[S] {
        self.lower.as_slice()
    }
    fn upper_bounds(&self) -> &[S] {
        self.upper.as_slice()
    }
}

impl<'a, S: RecordScalar> LinearInequalities for ConstrainedQp<'a, S> {
    type Constraints = MatrixView<'a, S>;
    fn constraint_matrix(&self) -> &Self::Constraints {
        &self.a
    }
    fn constraint_rhs(&self) -> &[S] {
        self.b
    }
}

fn solve_constrained<S: RecordScalar>(name: &str, problem: &Problem) -> Result<String, String> {
    let a: Vec<S> = scalars(&problem.rows.concat());
    let b: Vec<S> = scalars(&problem.b);
    let qp = ConstrainedQp {
        q: matrix(problem.n, &problem.q)?,
        c: dense(&problem.c)?,
        lower: dense(&problem.lower)?,
        upper: dense(&problem.upper)?,
        a: MatrixView::from_row_major(&a, problem.rows.len(), problem.n)
            .map_err(|error| format!("{error}"))?,
        b: &b,
    };
    let mut x = dense::<S>(&problem.start)?;
    let mut workspace = ConstrainedWorkspace::new(problem.n, problem.rows.len())
        .map_err(|error| format!("{error}"))?;
    let mut config = ConstrainedConfig::new(
        Step::Uniform(S::from_units(problem.step)),
        S::from_units(problem.tolerance),
        S::from_units(problem.projection_tolerance),
    );
    config.max_iterations = problem.max_iterations;
    config.projection_max_sweeps = problem.projection_max_sweeps;
    let result = cluster::solve_constrained(&qp, &mut x, &mut workspace, &config, &context()).map(
        |record| Finished {
            report: record.report().core(),
            constraints: Some((
                record.report().max_constraint_violation(),
                record.report().projection_cap_hits(),
            )),
            weights: workspace.infeasibility_weights().map(<[S]>::to_vec),
        },
    );
    check_proof(name, problem, workspace.infeasibility_weights())?;
    Ok(line(
        &format!("{name}/cluster/{}", S::NAME),
        &Outcome {
            result,
            x: taken(&x)?,
        },
    ))
}

pub(super) fn box_lines(name: &str, problem: &Problem) -> Result<[String; 3], String> {
    Ok([
        solve_box::<f64>(name, problem)?,
        solve_box::<f32>(name, problem)?,
        solve_box::<Q32<16>>(name, problem)?,
    ])
}

pub(super) fn constrained_lines(name: &str, problem: &Problem) -> Result<[String; 3], String> {
    Ok([
        solve_constrained::<f64>(name, problem)?,
        solve_constrained::<f32>(name, problem)?,
        solve_constrained::<Q32<16>>(name, problem)?,
    ])
}
