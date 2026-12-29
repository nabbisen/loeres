use loeres::{Extent, Input, SolverError};

use super::{Case, box_on_cluster, box_on_device, constrained_on_cluster, constrained_on_device};

/// One thing wrong with a case. No two neighbours below write the same value,
/// so a case can carry both.
type Break = (&'static str, fn(&mut Case));

const MAX_ITERATIONS: Break = ("max_iterations", |c| c.max_iterations = 0);
const SWEEPS: Break = ("projection_max_sweeps", |c| c.sweeps = 0);
const TOLERANCE: Break = ("tolerance", |c| c.tolerance = -1.0);
const PROJECTION_TOLERANCE: Break = ("projection_tolerance", |c| c.projection_tolerance = -1.0);
const STEP: Break = ("step", |c| c.step = -1.0);
const LOWER_LENGTH: Break = ("length of lower", |c| c.lower.push(0.0));
const UPPER_LENGTH: Break = ("length of upper", |c| c.upper.push(1.0));
const RHS_LENGTH: Break = ("length of b", |c| c.b.push(1.0));
const X_LENGTH: Break = ("length of x", |c| c.x.push(0.0));
const WORKSPACE_ROWS: Break = ("workspace rows", |c| c.workspace_rows = 2);
const C_NAN: Break = ("c not finite", |c| c.c[0] = f64::NAN);
const Q_NAN: Break = ("Q not finite", |c| c.q[0] = f64::NAN);
const LOWER_NAN: Break = ("lower not finite", |c| c.lower[1] = f64::NAN);
const UPPER_NAN: Break = ("upper not finite", |c| c.upper[1] = f64::NAN);
const A_NAN: Break = ("A not finite", |c| c.a[1] = f64::NAN);
const B_NAN: Break = ("b not finite", |c| c.b[0] = f64::NAN);
const X_NAN: Break = ("x not finite", |c| c.x[1] = f64::NAN);
const DIAGONAL: Break = ("negative diagonal", |c| c.q[3] = -1.0);
const STEP_TOO_LARGE: Break = ("step too large", |c| c.step = 10.0);
const CROSSED: Break = ("lower above upper", |c| c.lower[0] = 2.0);
const ZERO_ROW: Break = ("zero row", |c| c.a.fill(0.0));
const VETO: Break = ("the problem's own check", |c| c.veto = true);

/// The order both sides check in, one break for each thing checked.
const CONSTRAINED: &[Break] = &[
    MAX_ITERATIONS,
    SWEEPS,
    TOLERANCE,
    PROJECTION_TOLERANCE,
    STEP,
    LOWER_LENGTH,
    UPPER_LENGTH,
    RHS_LENGTH,
    X_LENGTH,
    WORKSPACE_ROWS,
    C_NAN,
    Q_NAN,
    LOWER_NAN,
    UPPER_NAN,
    A_NAN,
    B_NAN,
    X_NAN,
    DIAGONAL,
    STEP_TOO_LARGE,
    CROSSED,
    ZERO_ROW,
    VETO,
];

/// A box solve sees no `A` or `b`, and its workspace has `x`'s length on a
/// device, so a wrong workspace is not something both sides can be given. It
/// scans `c` and `Q` after the bounds and `x`, in the convexity check.
const BOX: &[Break] = &[
    MAX_ITERATIONS,
    TOLERANCE,
    STEP,
    LOWER_LENGTH,
    UPPER_LENGTH,
    X_LENGTH,
    LOWER_NAN,
    UPPER_NAN,
    X_NAN,
    C_NAN,
    Q_NAN,
    DIAGONAL,
    CROSSED,
    VETO,
];

type Solve = fn(&Case) -> Result<(), SolverError>;

fn broken(breaks: &[Break]) -> Case {
    let mut case = Case::valid();
    for (_, apply) in breaks {
        apply(&mut case);
    }
    case
}

fn every_neighbouring_pair_names_the_first(order: &[Break], sides: [(&str, Solve); 2]) {
    for (side, solve) in sides {
        assert_eq!(solve(&Case::valid()), Ok(()), "{side}: the valid case");
    }
    let device = sides[0].1;
    for pair in order.windows(2) {
        let (first, second) = (pair[0], pair[1]);
        let expected = device(&broken(&[first]));
        assert!(expected.is_err(), "{} is not refused", first.0);
        // Were the two refused alike, the pair would show no order.
        assert_ne!(expected, device(&broken(&[second])), "{}", second.0);
        // The later break is applied first, so that the earlier one survives.
        let both = broken(&[second, first]);
        for (side, solve) in sides {
            let names = (first.0, second.0);
            assert_eq!(solve(&broken(&[first])), expected, "{side}: {names:?}");
            assert_eq!(solve(&both), expected, "{side}: {names:?}");
        }
    }
}

#[test]
fn a_constrained_solve_checks_in_one_order_on_both_sides() {
    every_neighbouring_pair_names_the_first(
        CONSTRAINED,
        [
            ("device", constrained_on_device),
            ("cluster", constrained_on_cluster),
        ],
    );
}

#[test]
fn a_box_solve_checks_in_one_order_on_both_sides() {
    every_neighbouring_pair_names_the_first(
        BOX,
        [("device", box_on_device), ("cluster", box_on_cluster)],
    );
}

/// The pairs above compare the two sides with each other. This pins what they
/// agree on where their orders differed before.
#[test]
fn a_box_solve_names_the_bounds_length_before_the_length_of_x() {
    let case = broken(&[X_LENGTH, LOWER_LENGTH]);
    let expected = SolverError::DimensionMismatch {
        input: Input::LowerBound,
        extent: Extent::Length,
        expected: 2,
        actual: 3,
    };
    assert_eq!(box_on_device(&case), Err(expected));
    assert_eq!(box_on_cluster(&case), Err(expected));
}

#[test]
fn a_value_of_c_or_q_that_is_not_finite_is_named_alike_by_all_four_solves() {
    for broken_value in [C_NAN, Q_NAN] {
        let case = broken(&[broken_value]);
        let expected = box_on_device(&case);
        assert!(matches!(expected, Err(SolverError::NonFiniteInput(_))));
        for solve in [
            box_on_cluster,
            constrained_on_device,
            constrained_on_cluster,
        ] {
            assert_eq!(solve(&case), expected, "{}", broken_value.0);
        }
    }
}

/// Symmetry is the cluster's alone to check (RFC 081 §7), after the rows and
/// before the problem's own check. A device leaves it to the caller.
#[test]
fn the_cluster_checks_symmetry_after_the_rows_and_before_the_problems_own_check() {
    const ASYMMETRIC: Break = ("Q not symmetric", |c| c.q[1] = 0.5);
    for (cluster, device, earlier) in [
        (
            constrained_on_cluster as Solve,
            constrained_on_device as Solve,
            ZERO_ROW,
        ),
        (box_on_cluster as Solve, box_on_device as Solve, CROSSED),
    ] {
        let asymmetric = cluster(&broken(&[ASYMMETRIC]));
        assert!(matches!(asymmetric, Err(SolverError::InvalidInput(_))));
        assert_eq!(device(&broken(&[ASYMMETRIC])), Ok(()));
        assert_eq!(cluster(&broken(&[ASYMMETRIC, VETO])), asymmetric);
        let first = cluster(&broken(&[earlier]));
        assert_ne!(first, asymmetric);
        assert_eq!(
            cluster(&broken(&[ASYMMETRIC, earlier])),
            first,
            "{}",
            earlier.0
        );
    }
}
