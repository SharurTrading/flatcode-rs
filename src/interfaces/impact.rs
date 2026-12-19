use std::collections::BTreeSet;

use crate::application::{
    catalog::Item,
    transactions::ProjectTools,
    verification::{Plan, plan},
};

const USAGE: &str = "expected impact --snapshot or impact [--since FILE] [--json] [MODULE...]";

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
    let mut requested = BTreeSet::new();
    while let Some(arg) = args.next() {
        match arg.as_str() {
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
    if structured {
        return Ok(serde_json::json!({
            "advisory": true,
            "waves": plan.waves,
            "unchanged": plan.unchanged,
            "retired": plan.retired,
        })
        .to_string());
    }
    Ok(render(&plan))
}

fn render(plan: &Plan) -> String {
    let batches = plan.waves.iter().flatten();
    let scheduled = batches.clone().count();
    let tests: usize = batches.clone().map(|batch| batch.tests.len()).sum();
    let proofs: usize = batches.clone().map(|batch| batch.proofs.len()).sum();
    let benchmarks: usize = batches.map(|batch| batch.benchmarks.len()).sum();
    let mut lines = vec![
        "Advisory validation plan. No checks ran and no evidence was approved.".to_owned(),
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
    if !plan.retired.is_empty() {
        lines.push("Retired modules".into());
        lines.extend(plan.retired.iter().map(|pin| format!("  {pin}")));
    }
    lines.join("\n")
}
