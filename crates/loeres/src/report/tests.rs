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
    assert!(!report.infeasibility_evidence());
    assert!(
        report
            .with_infeasibility_evidence(true)
            .infeasibility_evidence()
    );
}
