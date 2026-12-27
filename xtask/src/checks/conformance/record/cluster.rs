//! The generated problems on the cluster kernels.

use loeres::scalar::Q32;
use loeres::{
    BoxBounds, LinearInequalities, MatrixView, QuadraticObjective, SolverError, VectorAccess,
};
use loeres_backend_std::{DenseMatrix, DenseVector};
use loeres_cluster::{
    ClusterCancellationToken, ClusterConstrainedWorkspace, ClusterExecutionContext,
    ClusterProjectedFirstOrderProblem, ClusterProjectedFirstOrderWorkspace,
    ClusterValidationPolicy, ConstrainedProjectedConfig, ProjectedFirstOrderConfig,
    solve_constrained_projected_first_order_dyn, solve_projected_first_order_dyn,
};

use super::cases::Problem;
use super::scalar::RecordScalar;
use super::{Finished, Outcome, line};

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
    step: S,
}

impl<S: RecordScalar> QuadraticObjective<S> for BoxQp<S> {
    type Hessian = DenseMatrix<S>;
    type Linear = DenseVector<S>;
    fn hessian(&self) -> &Self::Hessian {
        &self.q
    }
    fn linear_term(&self) -> &Self::Linear {
        &self.c
    }
}

impl<S: RecordScalar> ClusterProjectedFirstOrderProblem<S> for BoxQp<S> {
    fn dimension(&self) -> usize {
        self.c.len()
    }
    fn bounds(&self) -> (&DenseVector<S>, &DenseVector<S>) {
        (&self.lower, &self.upper)
    }
    fn gradient_at(
        &self,
        x: &DenseVector<S>,
        grad: &mut DenseVector<S>,
    ) -> Result<(), SolverError> {
        QuadraticObjective::gradient_into(self, x, grad)
    }
    fn step_scale(&self) -> S {
        self.step
    }
}

fn solve_box<S: RecordScalar>(name: &str, problem: &Problem) -> Result<String, String> {
    let qp = BoxQp::<S> {
        q: matrix(problem.n, &problem.q)?,
        c: dense(&problem.c)?,
        lower: dense(&problem.lower)?,
        upper: dense(&problem.upper)?,
        step: S::from_units(problem.step),
    };
    let mut x = dense::<S>(&problem.start)?;
    let mut workspace =
        ClusterProjectedFirstOrderWorkspace::new(problem.n).map_err(|error| format!("{error}"))?;
    let config = ProjectedFirstOrderConfig {
        max_iterations: problem.max_iterations,
        tolerance: S::from_units(problem.tolerance),
    };
    let result = solve_projected_first_order_dyn(&qp, &mut x, &mut workspace, &config, &context())
        .map(|record| Finished {
            report: record.report,
            constraints: None,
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
    b: loeres::VectorView<'a, S>,
}

impl<S: RecordScalar> QuadraticObjective<S> for ConstrainedQp<'_, S> {
    type Hessian = DenseMatrix<S>;
    type Linear = DenseVector<S>;
    fn hessian(&self) -> &Self::Hessian {
        &self.q
    }
    fn linear_term(&self) -> &Self::Linear {
        &self.c
    }
}

impl<S: RecordScalar> BoxBounds<S> for ConstrainedQp<'_, S> {
    type Bound = DenseVector<S>;
    fn lower_bounds(&self) -> &Self::Bound {
        &self.lower
    }
    fn upper_bounds(&self) -> &Self::Bound {
        &self.upper
    }
}

impl<'a, S: RecordScalar> LinearInequalities<S> for ConstrainedQp<'a, S> {
    type Constraints = MatrixView<'a, S>;
    type Rhs = loeres::VectorView<'a, S>;
    fn constraint_matrix(&self) -> &Self::Constraints {
        &self.a
    }
    fn constraint_rhs(&self) -> &Self::Rhs {
        &self.b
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
        b: loeres::VectorView::from_slice(&b),
    };
    let mut x = dense::<S>(&problem.start)?;
    let mut workspace = ClusterConstrainedWorkspace::new(problem.n, problem.rows.len())
        .map_err(|error| format!("{error}"))?;
    let config = ConstrainedProjectedConfig {
        max_iterations: problem.max_iterations,
        tolerance: S::from_units(problem.tolerance),
        projection_max_sweeps: problem.projection_max_sweeps,
        projection_tolerance: S::from_units(problem.projection_tolerance),
    };
    let result = solve_constrained_projected_first_order_dyn(
        &qp,
        S::from_units(problem.step),
        &mut x,
        &mut workspace,
        &config,
        &context(),
    )
    .map(|record| Finished {
        report: record.report,
        constraints: Some((
            record.max_constraint_violation,
            record.projection_cap_hits,
            record.infeasibility_evidence,
        )),
    });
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
