//! RFC 082 §6: what every solve computes, one line a case, to the bit.
//!
//! `record.txt` was first written on `0.33.0`'s names, and held through the
//! changes of shape of `0.34.0` without being written again. RFC 081 changed
//! when a solve says it has `converged`, and it was written once more: before
//! that, every case was run capped at its recorded iteration count with the new
//! test switched off, and every `x`, violation and cap-hit count was the same to
//! the bit. A difference now is a change of a computed number.
//!
//! It was written again when a projection came to meet the rows it holds
//! (RFC 081 §0.7): constrained solves whose projection now sweeps on end at
//! another point, and every box line stayed as it was. And again when a sweep
//! that changes nothing came to end the projection (§0.8), for fixed-point
//! constrained lines alone.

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
