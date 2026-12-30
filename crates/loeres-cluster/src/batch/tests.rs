use super::*;
use loeres::{
    AsCoreReport, BoxReport, ConstrainedReport, SolveReport, SolveStatus, TerminationReason,
};

fn dense(v: &[f64]) -> ClusterSolution<f64> {
    ClusterSolution::DenseVector(DenseVector::from_vec(v.to_vec()).unwrap())
}

fn solved(converged: bool) -> BatchItemOutcome<f64> {
    let report = if converged {
        SolveReport::converged_early(3)
    } else {
        SolveReport::not_converged_cap(10)
    };
    BatchItemOutcome::finished(dense(&[1.0, 2.0]), ItemReport::Box(BoxReport::new(report)))
}

#[test]
fn empty_report_has_zero_summary() {
    let report = BatchSolveReport::<f64>::empty();
    assert!(report.outcomes.is_empty());
    assert_eq!(report.summary, BatchSummary::default());
    assert_eq!(report.summary.total(), 0);
}

#[test]
fn from_outcomes_tallies_each_category() {
    let outcomes = vec![
        solved(true),
        solved(false),
        solved(true),
        BatchItemOutcome::Failed {
            error: loeres::SolverError::SingularMatrix,
        },
        BatchItemOutcome::Cancelled,
        BatchItemOutcome::Panicked,
    ];
    let report = BatchSolveReport::from_outcomes(outcomes);
    assert_eq!(report.summary.converged, 2);
    assert_eq!(report.summary.not_converged, 1);
    assert_eq!(report.summary.failed, 1);
    assert_eq!(report.summary.cancelled, 1);
    assert_eq!(report.summary.panicked, 1);
    assert_eq!(report.summary.total(), 6);
}

#[test]
fn an_infeasible_item_is_counted_on_its_own() {
    let infeasible = BatchItemOutcome::finished(
        dense(&[1.0, 2.0]),
        ItemReport::Box(BoxReport::new(SolveReport::infeasible(0))),
    );
    let report = BatchSolveReport::from_outcomes(vec![solved(false), infeasible]);
    assert_eq!(report.summary.infeasible, 1);
    assert_eq!(report.summary.not_converged, 1);
    assert_eq!(report.summary.converged, 0);
    assert_eq!(report.summary.total(), 2);
}

#[test]
fn outcomes_preserve_submission_order() {
    let outcomes = vec![solved(true), BatchItemOutcome::Cancelled, solved(false)];
    let report = BatchSolveReport::from_outcomes(outcomes);
    assert!(matches!(
        report.outcomes[0],
        BatchItemOutcome::Finished { .. }
    ));
    assert!(matches!(report.outcomes[1], BatchItemOutcome::Cancelled));
    assert!(matches!(
        report.outcomes[2],
        BatchItemOutcome::Finished { .. }
    ));
}

#[test]
fn only_a_finished_item_has_a_report() {
    let finished = solved(true);
    assert_eq!(
        finished.report().map(ItemReport::status),
        Some(SolveStatus::Converged)
    );
    let failed = BatchItemOutcome::<f64>::Failed {
        error: loeres::SolverError::SingularMatrix,
    };
    assert_eq!(failed.report(), None);
    assert_eq!(BatchItemOutcome::<f64>::Cancelled.report(), None);
    assert_eq!(BatchItemOutcome::<f64>::Panicked.report(), None);
}

#[test]
fn an_item_report_answers_for_either_kind() {
    let core = SolveReport::not_converged_stalled(7);
    for report in [
        ItemReport::Box(BoxReport::new(core)),
        ItemReport::Constrained(ConstrainedReport::new(core, 3, 2.6e-5)),
    ] {
        assert_eq!(report.core(), core);
        assert_eq!(report.as_core_report(), core);
        assert_eq!(report.status(), SolveStatus::NotConverged);
        assert_eq!(report.iterations_executed(), 7);
        assert_eq!(report.termination(), TerminationReason::NoProgress);
    }
}
