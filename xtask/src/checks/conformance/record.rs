//! RFC 082 §6: what every solve computes, one line a case, to the bit.
//!
//! `record.txt` was written on `0.33.0`'s names, before the traits, configs,
//! reports, names, workspaces and order of checks of `0.34.0` changed. The
//! calls in this module follow those changes; **the file is never written
//! again**, so a difference is a change of a computed number. S4 retires both.

mod cases;
mod cluster;
mod device;
mod fixtures;
mod scalar;

use loeres::{SolveReport, SolverError, error_code_to_str};

use scalar::RecordScalar;

/// The recorded lines.
const RECORD: &str = include_str!("record/record.txt");

/// What one solve left behind.
struct Outcome<S> {
    result: Result<Finished<S>, SolverError>,
    /// The iterate after the call, after an error too (RFC 078 §3.5).
    x: Vec<S>,
}

struct Finished<S> {
    report: SolveReport,
    /// The violation, the cap-hit count and the infeasibility flag.
    constraints: Option<(S, u32, bool)>,
}

fn line<S: RecordScalar>(name: &str, outcome: &Outcome<S>) -> String {
    let head = match &outcome.result {
        Ok(done) => {
            let report = done.report;
            let mut head = format!(
                "{:?} {:?} it={}",
                report.status(),
                report.termination(),
                report.iterations_executed()
            );
            if let Some((violation, cap_hits, evidence)) = done.constraints {
                head.push_str(&format!(
                    " viol={} hits={cap_hits} evidence={}",
                    violation.bits(),
                    u8::from(evidence)
                ));
            }
            head
        }
        Err(error) => format!("error={}", error_code_to_str(*error)),
    };
    let x: Vec<String> = outcome.x.iter().map(|value| value.bits()).collect();
    format!("{name} {head} x={}", x.join(","))
}

/// Every case, in a fixed order.
fn lines() -> Result<Vec<String>, String> {
    let mut lines = fixtures::lines()?;
    for (index, problem) in cases::box_problems().iter().enumerate() {
        lines.extend(device::box_lines(&format!("box/{index:03}"), problem)?);
        lines.extend(cluster::box_lines(&format!("box/{index:03}"), problem)?);
    }
    for (index, problem) in cases::constrained_problems().iter().enumerate() {
        let name = format!("constrained/{index:03}");
        // A device has no solve without constraints.
        if !problem.rows.is_empty() {
            lines.extend(device::constrained_lines(&name, problem)?);
        }
        lines.extend(cluster::constrained_lines(&name, problem)?);
    }
    Ok(lines)
}

#[cfg(test)]
mod tests;
