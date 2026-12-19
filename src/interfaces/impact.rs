use std::collections::{BTreeMap, BTreeSet};

use crate::application::{
    catalog::Item,
    transactions::ProjectTools,
    verification::{CheckMode, Execution, Plan, execute, plan},
};

const USAGE: &str =
    "expected impact --snapshot or impact [--since FILE] [--run | --reuse] [--json] [MODULE...]";

pub(super) fn dispatch(args: &[String], projects: &impl ProjectTools) -> Result<String, String> {
    if args == ["--snapshot"] {
        let inputs = projects
            .validation_inputs(None)
            .map_err(|e| e.to_string())?;
        return serde_json::to_string(&inputs).map_err(|e| e.to_string());
    }

    let mut args = args.iter();
    let mut since = None;
    let mut structured = false;
    let mut mode = None;
    let mut requested = BTreeSet::new();
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--run" if mode.is_none() => mode = Some(CheckMode::Fresh),
            "--reuse" if mode.is_none() => mode = Some(CheckMode::Reuse),
            "--json" if !structured => structured = true,
            "--since" if since.is_none() => {
                let file = args
                    .next()
                    .filter(|file| !file.starts_with("--"))
                    .ok_or(USAGE)?;
                since = Some(file.as_str());
            }
            _ if arg.starts_with('-') => return Err(USAGE.into()),
            _ => {
                let item = Item::lookup(arg)
                    .ok_or_else(|| format!("unknown or ambiguous module {arg:?}"))?;
                requested.insert(item.pin.to_owned());
            }
        }
    }

    let current = projects
        .validation_inputs(None)
        .map_err(|e| e.to_string())?;
    let prior = since
        .map(|file| projects.validation_inputs(Some(file)))
        .transpose()
        .map_err(|e| e.to_string())?;
    let baseline = prior
        .as_ref()
        .or_else(|| (!requested.is_empty()).then_some(&current));
    let plan = plan(&current, baseline, &requested)?;
    let execution = mode
        .map(|mode| execute(&plan, &current, projects, mode))
        .transpose()?;
    let support = plan
        .unchanged
        .iter()
        .filter(|pin| {
            execution
                .as_ref()
                .is_some_and(|result| result.tests.contains_key(*pin))
        })
        .map(String::as_str)
        .collect::<Vec<_>>();
    if structured {
        return report(&plan, execution.as_ref(), &support);
    }
    Ok(render(&plan, execution.as_ref(), &support))
}

fn report(plan: &Plan, execution: Option<&Execution>, support: &[&str]) -> Result<String, String> {
    let mut output = serde_json::json!({
        "advisory": true,
        "waves": plan.waves,
        "unchanged": plan.unchanged,
        "retired": plan.retired,
    });
    if let Some(results) = execution {
        let proofs = results
            .proofs
            .iter()
            .map(|(pin, report)| {
                serde_json::from_str::<serde_json::Value>(report).map(|proof| (pin, proof))
            })
            .collect::<Result<BTreeMap<_, _>, _>>()
            .map_err(|error| error.to_string())?;
        output["execution"] = serde_json::json!({
            "status": if results.tests.is_empty() {"no_work"} else if results.reused {"reused"} else {"checked"},
            "tests": results.tests,
            "proofs": proofs,
            "pending_review": results.pending_review,
            "support": support,
        });
    }
    Ok(output.to_string())
}

fn render(plan: &Plan, execution: Option<&Execution>, support: &[&str]) -> String {
    let batches = plan.waves.iter().flatten();
    let scheduled = batches.clone().count();
    let tests: usize = batches.clone().map(|batch| batch.tests.len()).sum();
    let proofs: usize = batches.clone().map(|batch| batch.proofs.len()).sum();
    let benchmarks: usize = batches.map(|batch| batch.benchmarks.len()).sum();
    let status = match execution {
        None => "Advisory validation plan. No checks ran and no evidence was approved.".to_owned(),
        Some(run) if run.tests.is_empty() => {
            "No work selected. No checks ran. No evidence approved.".to_owned()
        }
        Some(run) => {
            let passed: usize = run.tests.values().map(Vec::len).sum();
            let status = if run.reused {
                "Reused local evidence. No checks ran"
            } else {
                "Local checks passed"
            };
            format!(
                "{status} · tests {passed} · isolated proofs {} · supporting modules {}. No certification.",
                run.proofs.len(),
                support.len()
            )
        }
    };
    let mut lines = vec![
        status,
        format!(
            "{scheduled} scheduled, {} unchanged, {} retired. Tests {tests} · proofs {proofs} · benchmarks {benchmarks}",
            plan.unchanged.len(),
            plan.retired.len()
        ),
    ];
    for (number, wave) in (1..).zip(&plan.waves) {
        lines.push(format!("Wave {number}"));
        lines.extend(wave.iter().map(|batch| {
            format!(
                "  {} [{:?}] · tests {} · proofs {} · benchmarks {}",
                batch.pin,
                batch.reason,
                batch.tests.len(),
                batch.proofs.len(),
                batch.benchmarks.len()
            )
        }));
    }
    if !support.is_empty() {
        lines.push(format!("Supporting modules · {}", support.join(", ")));
    }
    if let Some(run) = execution {
        lines.extend(
            run.pending_review
                .iter()
                .map(|review| format!("Pending review · {review}")),
        );
    }
    if !plan.retired.is_empty() {
        lines.push("Retired modules".into());
        lines.extend(plan.retired.iter().map(|pin| format!("  {pin}")));
    }
    lines.join("\n")
}
