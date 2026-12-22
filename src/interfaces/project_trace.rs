//! Forward dependencies from the applied design and current source.

use crate::application::{
    navigation::ProjectIndex,
    project_trace::{MAX_DEPTH, MAX_STEPS, Relation, Target, Trace, walk},
};
use std::fmt::Write as _;

pub(super) fn trace(index: &ProjectIndex, name: &str) -> Result<String, String> {
    let start = index.resolve(name)?;
    let mut report = format!("Trace {} {}\n", start.name(), start.location());
    report.push_str("Planned dependencies (applied design):\n");
    append(
        &mut report,
        &walk(index, start, Relation::Planned),
        "None recorded.",
    );
    report.push_str("Possible source dependencies (name references):\n");
    append(
        &mut report,
        &walk(index, start, Relation::Source),
        "None found.",
    );
    report.push_str(
        "Inspection only. Source references use syntax, not type resolution. No checks run.",
    );
    if !index.issues.is_empty() {
        let _ = write!(report, "\n{} notices | flatcode issues", index.issues.len());
    }
    Ok(report)
}

fn append(report: &mut String, trace: &Trace<'_>, empty: &str) {
    if trace.steps.is_empty() {
        let _ = writeln!(report, "  {empty}");
    }
    for step in &trace.steps {
        let _ = write!(
            report,
            "+{} {} {} -> ",
            step.depth,
            step.from.name(),
            step.from.location(),
        );
        match step.target {
            Target::Known(entry) => {
                let _ = write!(report, "{} {}", entry.name(), entry.location());
                if !entry.source.readable {
                    report.push_str(" (source unavailable)");
                }
                if step.visited {
                    report.push_str(" (already visited)");
                }
                report.push('\n');
            }
            Target::Unresolved { name, reason } => {
                let _ = writeln!(report, "{name} ({reason})");
            }
        }
    }
    if trace.truncated {
        let _ = writeln!(
            report,
            "  Trace limit reached (depth {MAX_DEPTH}, {MAX_STEPS} edges). Select a dependency to continue."
        );
    }
}
