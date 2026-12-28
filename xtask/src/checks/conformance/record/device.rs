//! The generated problems on the device kernels.

use loeres::scalar::Q32;
use loeres::{
    BoxBounds, BoxConfig, ConstrainedConfig, HasInequalities, LinearInequalities, NoInequalities,
    QuadraticObjective, Step,
};
use loeres_backend_static::array::{FixedMatrix, FixedVector};
use loeres_device::config::TimingMode;
use loeres_device::solve::{
    ConstrainedProjectedWorkspace, ProjectedFirstOrderWorkspace,
    solve_constrained_projected_first_order, solve_projected_first_order,
};

use super::cases::Problem;
use super::scalar::RecordScalar;
use super::{Finished, Outcome, line};

struct BoxQp<S, const N: usize, const NN: usize> {
    q: FixedMatrix<S, N, N, NN>,
    c: FixedVector<S, N>,
    lower: FixedVector<S, N>,
    upper: FixedVector<S, N>,
}

impl<S: RecordScalar, const N: usize, const NN: usize> QuadraticObjective for BoxQp<S, N, NN> {
    type Hessian = FixedMatrix<S, N, N, NN>;
    fn hessian(&self) -> &Self::Hessian {
        &self.q
    }
    fn linear_term(&self) -> &[S] {
        self.c.as_slice()
    }
}

impl<S: RecordScalar, const N: usize, const NN: usize> BoxBounds for BoxQp<S, N, NN> {
    type Inequalities = NoInequalities;
    fn lower_bounds(&self) -> &[S] {
        self.lower.as_slice()
    }
    fn upper_bounds(&self) -> &[S] {
        self.upper.as_slice()
    }
}

/// `values` as a fixed array. The generator gives every array its length.
fn array<S: RecordScalar, const K: usize>(values: &[i32]) -> Result<[S; K], String> {
    let values: &[i32; K] = values
        .try_into()
        .map_err(|_| format!("{} values where {K} are needed", values.len()))?;
    Ok(values.map(S::from_units))
}

fn vector<S: RecordScalar, const K: usize>(values: &[i32]) -> Result<FixedVector<S, K>, String> {
    Ok(FixedVector::from_array(array(values)?))
}

fn solve_box<S: RecordScalar, const N: usize, const NN: usize>(
    name: &str,
    problem: &Problem,
) -> Result<String, String> {
    let qp = BoxQp::<S, N, NN> {
        q: FixedMatrix::from_row_major_array(array(&problem.q)?),
        c: vector(&problem.c)?,
        lower: vector(&problem.lower)?,
        upper: vector(&problem.upper)?,
    };
    let mut x: FixedVector<S, N> = vector(&problem.start)?;
    let mut workspace = ProjectedFirstOrderWorkspace::new(vector(&vec![0; N])?);
    let step = Step::Uniform(S::from_units(problem.step));
    let mut config = BoxConfig::new(step, S::from_units(problem.tolerance));
    config.max_iterations = problem.max_iterations;
    let timing = TimingMode::EarlyExitAllowed;
    let result =
        solve_projected_first_order(&qp, &mut x, &mut workspace, &config, timing).map(|report| {
            Finished {
                report: report.core(),
                constraints: None,
            }
        });
    Ok(line(
        &format!("{name}/device/{}", S::NAME),
        &Outcome {
            result,
            x: x.as_slice().to_vec(),
        },
    ))
}

struct ConstrainedQp<S, const N: usize, const M: usize, const NN: usize, const MN: usize> {
    q: FixedMatrix<S, N, N, NN>,
    c: FixedVector<S, N>,
    lower: FixedVector<S, N>,
    upper: FixedVector<S, N>,
    a: FixedMatrix<S, M, N, MN>,
    b: FixedVector<S, M>,
}

impl<S: RecordScalar, const N: usize, const M: usize, const NN: usize, const MN: usize>
    QuadraticObjective for ConstrainedQp<S, N, M, NN, MN>
{
    type Hessian = FixedMatrix<S, N, N, NN>;
    fn hessian(&self) -> &Self::Hessian {
        &self.q
    }
    fn linear_term(&self) -> &[S] {
        self.c.as_slice()
    }
}

impl<S: RecordScalar, const N: usize, const M: usize, const NN: usize, const MN: usize> BoxBounds
    for ConstrainedQp<S, N, M, NN, MN>
{
    type Inequalities = HasInequalities;
    fn lower_bounds(&self) -> &[S] {
        self.lower.as_slice()
    }
    fn upper_bounds(&self) -> &[S] {
        self.upper.as_slice()
    }
}

impl<S: RecordScalar, const N: usize, const M: usize, const NN: usize, const MN: usize>
    LinearInequalities for ConstrainedQp<S, N, M, NN, MN>
{
    type Constraints = FixedMatrix<S, M, N, MN>;
    fn constraint_matrix(&self) -> &Self::Constraints {
        &self.a
    }
    fn constraint_rhs(&self) -> &[S] {
        self.b.as_slice()
    }
}

fn solve_constrained<
    S: RecordScalar,
    const N: usize,
    const M: usize,
    const NN: usize,
    const MN: usize,
>(
    name: &str,
    problem: &Problem,
) -> Result<String, String> {
    let qp = ConstrainedQp::<S, N, M, NN, MN> {
        q: FixedMatrix::from_row_major_array(array(&problem.q)?),
        c: vector(&problem.c)?,
        lower: vector(&problem.lower)?,
        upper: vector(&problem.upper)?,
        a: FixedMatrix::from_row_major_array(array(&problem.rows.concat())?),
        b: vector(&problem.b)?,
    };
    let mut x: FixedVector<S, N> = vector(&problem.start)?;
    let mut workspace: ConstrainedProjectedWorkspace<S, N, M> = ConstrainedProjectedWorkspace::new(
        vector(&vec![0; N])?,
        vector(&vec![0; N])?,
        vector(&vec![0; N])?,
        vector(&vec![0; M])?,
        vector(&vec![0; M])?,
    );
    let mut config = ConstrainedConfig::new(
        Step::Uniform(S::from_units(problem.step)),
        S::from_units(problem.tolerance),
        S::from_units(problem.projection_tolerance),
    );
    config.max_iterations = problem.max_iterations;
    config.projection_max_sweeps = problem.projection_max_sweeps;
    let result = solve_constrained_projected_first_order(
        &qp,
        &mut x,
        &mut workspace,
        &config,
        TimingMode::EarlyExitAllowed,
    )
    .map(|report| Finished {
        report: report.core(),
        constraints: Some((
            report.max_constraint_violation(),
            report.projection_cap_hits(),
            report.infeasibility_evidence(),
        )),
    });
    Ok(line(
        &format!("{name}/device/{}", S::NAME),
        &Outcome {
            result,
            x: x.as_slice().to_vec(),
        },
    ))
}

fn box_over<S: RecordScalar>(name: &str, problem: &Problem) -> Result<String, String> {
    match problem.n {
        1 => solve_box::<S, 1, 1>(name, problem),
        2 => solve_box::<S, 2, 4>(name, problem),
        3 => solve_box::<S, 3, 9>(name, problem),
        5 => solve_box::<S, 5, 25>(name, problem),
        8 => solve_box::<S, 8, 64>(name, problem),
        n => Err(format!("no device instantiation for {n} variables")),
    }
}

fn constrained_over<S: RecordScalar>(name: &str, problem: &Problem) -> Result<String, String> {
    match (problem.n, problem.rows.len()) {
        (1, 1) => solve_constrained::<S, 1, 1, 1, 1>(name, problem),
        (2, 1) => solve_constrained::<S, 2, 1, 4, 2>(name, problem),
        (2, 2) => solve_constrained::<S, 2, 2, 4, 4>(name, problem),
        (3, 2) => solve_constrained::<S, 3, 2, 9, 6>(name, problem),
        (3, 4) => solve_constrained::<S, 3, 4, 9, 12>(name, problem),
        (5, 4) => solve_constrained::<S, 5, 4, 25, 20>(name, problem),
        (5, 6) => solve_constrained::<S, 5, 6, 25, 30>(name, problem),
        (8, 2) => solve_constrained::<S, 8, 2, 64, 16>(name, problem),
        (8, 6) => solve_constrained::<S, 8, 6, 64, 48>(name, problem),
        (n, m) => Err(format!("no device instantiation for {n} by {m}")),
    }
}

pub(super) fn box_lines(name: &str, problem: &Problem) -> Result<[String; 3], String> {
    Ok([
        box_over::<f64>(name, problem)?,
        box_over::<f32>(name, problem)?,
        box_over::<Q32<16>>(name, problem)?,
    ])
}

pub(super) fn constrained_lines(name: &str, problem: &Problem) -> Result<[String; 3], String> {
    Ok([
        constrained_over::<f64>(name, problem)?,
        constrained_over::<f32>(name, problem)?,
        constrained_over::<Q32<16>>(name, problem)?,
    ])
}
