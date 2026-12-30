//! Every conformance fixture that reaches a kernel, on each side it runs on.

use loeres::{SolveReport, SolverError, error_code_to_str};

use super::super::constrained::{
    identity_policies, run_cluster as run_constrained_cluster, run_constrained_m0,
    run_device as run_constrained_device, run_rfc016,
};
use super::super::{
    ExecutionMode, FixtureContract, RunOutcome, load_constrained_fixtures, load_fixtures,
    run_cluster, run_cluster_cached, run_device,
};
use super::scalar::RecordScalar;

fn values(x: &[f64]) -> String {
    let bits: Vec<String> = x.iter().map(|value| value.bits()).collect();
    bits.join(",")
}

fn solved(report: SolveReport) -> String {
    format!(
        "{:?} {:?} it={}",
        report.status(),
        report.termination(),
        report.iterations_executed()
    )
}

fn failed(error: SolverError) -> String {
    format!("error={}", error_code_to_str(error))
}

/// A box fixture's run. The runner keeps no iterate after an error.
fn box_line(name: &str, outcome: &RunOutcome) -> String {
    match (
        outcome.error,
        outcome.report,
        outcome.iterations,
        outcome.solution,
    ) {
        (Some(error), ..) => format!("{name} {}", failed(error)),
        (None, Some((status, termination)), Some(iterations), Some(x)) => {
            format!(
                "{name} {status:?} {termination:?} it={iterations} x={}",
                values(&x)
            )
        }
        _ => format!("{name} no-outcome"),
    }
}

fn box_fixtures(lines: &mut Vec<String>) -> Result<(), String> {
    for fixture in load_fixtures("smoke")? {
        let cache = fixture.fixture_contract == FixtureContract::Cache;
        // A cache insertion solves nothing.
        if cache && fixture.execution_mode()? == ExecutionMode::CacheInsert {
            continue;
        }
        let name = format!("fixture/{}", fixture.fixture_id);
        // A cached fixture that expects an error runs the cached path alone.
        if !cache || fixture.expected.error == "none" {
            lines.push(box_line(&format!("{name}/device"), &run_device(&fixture)?));
            lines.push(box_line(
                &format!("{name}/cluster"),
                &run_cluster(&fixture)?,
            ));
        }
        if cache {
            let outcome = run_cluster_cached(&fixture)?;
            lines.push(box_line(&format!("{name}/cluster-cached"), &outcome));
        }
        // The `m = 0` identity runs, on both cluster kernels.
        for (policy_name, policy) in identity_policies() {
            for (kernel, result) in [
                ("cluster-box", run_rfc016(&fixture, policy)?),
                ("cluster-m0", run_constrained_m0(&fixture, policy)?),
            ] {
                let what = match result {
                    Ok((report, x)) => format!("{} x={}", solved(report), values(&x)),
                    Err(error) => failed(error),
                };
                lines.push(format!("{name}/{kernel}/{policy_name} {what}"));
            }
        }
    }
    Ok(())
}

fn constrained_fixtures(lines: &mut Vec<String>) -> Result<(), String> {
    for suite in ["smoke", "extended", "adversarial"] {
        for fixture in load_constrained_fixtures(suite)? {
            let sweeps = fixture.projection_max_sweeps();
            let mut runs = vec![("cluster", run_constrained_cluster(&fixture, sweeps)?)];
            if fixture.has_device() {
                runs.push(("device", run_constrained_device(&fixture, sweeps)?));
            }
            for (side, run) in runs {
                let what = match run.result {
                    Ok(done) => format!(
                        "{} viol={} hits={}{} x={}",
                        solved(done.report),
                        done.max_constraint_violation.bits(),
                        done.projection_cap_hits,
                        done.infeasibility_weights
                            .as_ref()
                            .map_or_else(String::new, |w| format!(" weights={}", values(w))),
                        values(&done.x)
                    ),
                    Err(error) => failed(error),
                };
                lines.push(format!("fixture/{}/{side} {what}", fixture.fixture_id));
            }
        }
    }
    Ok(())
}

pub(super) fn lines() -> Result<Vec<String>, String> {
    let mut lines = Vec::new();
    box_fixtures(&mut lines)?;
    constrained_fixtures(&mut lines)?;
    Ok(lines)
}
