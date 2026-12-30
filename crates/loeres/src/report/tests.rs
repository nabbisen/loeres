use super::*;

#[test]
fn a_box_report_projects_onto_its_core() {
    let core = SolveReport::not_converged_cap(7);
    let report = BoxReport::<f64>::new(core);
    assert_eq!(report.core(), core);
    assert_eq!(report.as_core_report(), core);
    assert_eq!(report.status(), SolveStatus::NotConverged);
    assert_eq!(report.iterations_executed(), 7);
    assert_eq!(report.termination(), TerminationReason::IterationCap);
}

#[test]
fn a_constrained_report_carries_its_fields() {
    let core = SolveReport::converged_early(3);
    let report = ConstrainedReport::new(core, 2, 0.25_f64);
    assert_eq!(report.core(), core);
    assert_eq!(report.as_core_report(), core);
    assert_eq!(report.status(), SolveStatus::Converged);
    assert_eq!(report.iterations_executed(), 3);
    assert_eq!(
        report.termination(),
        TerminationReason::ConvergenceCriterion
    );
    assert_eq!(report.projection_cap_hits(), 2);
    assert_eq!(report.max_constraint_violation(), 0.25);
    assert_eq!(report.objective_gap_bound(), None);
}

#[test]
fn an_infeasible_report_says_so_in_both_parts() {
    let core = SolveReport::infeasible(0);
    let report = ConstrainedReport::new(core, 0, 1.0_f64);
    assert_eq!(report.status(), SolveStatus::Infeasible);
    assert_eq!(report.termination(), TerminationReason::InfeasibilityProved);
    assert_eq!(report.iterations_executed(), 0);
    assert!(!report.status().is_converged());
}
