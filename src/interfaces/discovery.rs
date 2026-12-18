use crate::application::{
    catalog::{
        Attribute, Catalog, Compatibility, Completion, Constraint, Item, Parameter, ParameterKind,
        Recipe, SearchReport, SearchRequest, SearchResult,
    },
    transactions::{self, Build},
};

const USAGE: &str = "expected search [--modules] [--architectures] [--completion sync|async] [--folder PATH] [--json | --details] [--slot TARGET] [--limit N] [--offset N] QUERY";

fn route(item: &SearchResult<'_>) -> &'static str {
    if item.compatibility != Compatibility::Compatible {
        return "unresolved";
    }
    let pin = item.package.pin.to_string();
    if Item::lookup(&pin).is_some() {
        return "module";
    }
    match Build::select(&pin, &[]) {
        Ok(Build::Library(_)) => "module",
        Ok(Build::Application(_)) => "application",
        Ok(Build::Pages(_)) => "binding",
        Err(_) => "component only",
    }
}

fn parameter_json(spec: &Parameter) -> serde_json::Value {
    let constraints = match spec.kind {
        ParameterKind::Duration { min_ms } => {
            serde_json::json!({"type":"duration", "min_ms":min_ms, "units":["ms","s","min"], "default_unit":"ms"})
        }
        ParameterKind::Text { max_chars } => {
            serde_json::json!({"type":"text", "max_chars":max_chars,"single_line":true, "min_chars":1})
        }
    };
    serde_json::json!({
        "key": spec.key, "alias":spec.alias, "constraints":constraints,
        "description":spec.description, "default":spec.default, "example":spec.example,
        "slot":spec.slot.as_ref().map(|slot|slot.address),
        "required_check_when_set":spec.slot.as_ref().map(|slot|slot.check)
    })
}

fn json(item: &SearchResult<'_>) -> serde_json::Value {
    let values = |kind| {
        item.variant
            .facts
            .iter()
            .filter_map(|fact| match fact {
                Constraint::Attribute { attribute, value } if *attribute == kind => Some(value),
                _ => None,
            })
            .collect::<Vec<_>>()
    };
    serde_json::json!({
        "pin":item.package.pin.to_string(),
        "folder":Item::folder(&item.package.pin.to_string()),
        "variant":item.variant.name,
        "proof_available":item.proof_available(),
        "kind":format!("{:?}",item.package.kind),
        "completion":item.variant.facts.iter().find_map(|fact| match fact {
            Constraint::Completion(Completion::Synchronous) => Some("sync"),
            Constraint::Completion(Completion::Asynchronous) => Some("async"),
            _ => None,
        }),
        "executors":values(Attribute::Executor),
        "dependencies":values(Attribute::Dependency),
        "required_checks":item.variant.required_checks.iter().chain(
            item.required_children.iter().filter_map(|child| child.variant)
                .flat_map(|variant| &variant.required_checks)
        ).collect::<std::collections::BTreeSet<_>>(),
        "name":item.package.name,
        "purpose":item.package.purpose,
        "interfaces":values(Attribute::Interface),
        "assumptions":values(Attribute::Assumption),
        "parameters":Recipe::lookup(&item.package.pin.to_string()).into_iter()
            .flat_map(|recipe| recipe.parameters).map(parameter_json).collect::<Vec<_>>(),
        "use":route(item),
        "compatibility":format!("{:?}",item.compatibility),
        "availability":item.variant.availability.to_string(),
        "reasons":item.findings.iter().map(ToString::to_string).collect::<Vec<_>>(),
        "requires":item.required_children.iter().map(|part|format!("{}#{}",part.child.pin,part.child.variant)).collect::<Vec<_>>(),
        "open_slots":item.open_slots.iter().map(|slot|&slot.address).collect::<Vec<_>>(),
    })
}

fn find(report: &SearchReport<'_>) -> Result<String, String> {
    let Some((first, alternatives)) = report.results.split_first() else {
        return Ok("No matching module. Try a different description or use Rust directly.".into());
    };
    if route(first) != "module" {
        return Ok(report.to_string());
    }
    let mut brief =
        transactions::brief(&first.package.pin.to_string()).map_err(|error| error.to_string())?;
    let pins = alternatives
        .iter()
        .filter(|item| route(item) == "module")
        .map(|item| format!("{} ({})", item.package.pin, item.package.name))
        .collect::<Vec<_>>();
    if !pins.is_empty() {
        brief.push_str("\nOther matches for flatcode brief: ");
        brief.push_str(&pins.join(", "));
    }
    Ok(brief)
}

pub(super) fn search(action: &str, args: &[String]) -> Result<String, String> {
    let browse = action == "catalog";
    let best = action == "find";
    let mut words = args;
    let mut limit = if browse { usize::MAX } else { 12 };
    let mut offset = 0;
    let mut slot = None;
    let mut modules_only = best;
    let mut architectures = false;
    let mut completion = None;
    let mut folder = None;
    let mut details = false;
    let mut structured = false;
    while let [flag, rest @ ..] = words {
        if !flag.starts_with("--") {
            break;
        }
        words = rest;
        match flag.as_str() {
            "--modules" => modules_only = true,
            "--architectures" => architectures = true,
            "--json" if !details && !best => structured = true,
            "--details" if !structured && !best => details = true,
            "--limit" | "--offset" | "--slot" | "--folder" | "--completion" => {
                let [value, rest @ ..] = words else {
                    return Err(USAGE.into());
                };
                words = rest;
                match flag.as_str() {
                    "--folder" if folder.is_none() => {
                        if value.split('/').any(|part| matches!(part, "" | "." | "..")) {
                            return Err("expected a catalog folder such as ui/egui".into());
                        }
                        folder = Some(value.clone());
                        modules_only = true;
                    }
                    "--completion" if completion.is_none() => {
                        completion = Some(match value.as_str() {
                            "sync" => Completion::Synchronous,
                            "async" => Completion::Asynchronous,
                            _ => return Err("expected --completion sync or async".into()),
                        });
                    }
                    _ if best => return Err(USAGE.into()),
                    "--slot" if slot.is_none() => slot = Some(value),
                    "--limit" => {
                        limit = value
                            .parse()
                            .ok()
                            .filter(|n| *n > 0)
                            .ok_or("expected positive result limit")?;
                    }
                    "--offset" => offset = value.parse().map_err(|_| "expected result offset")?,
                    _ => return Err(USAGE.into()),
                }
            }
            _ => return Err(USAGE.into()),
        }
    }
    let query = words.join(" ");
    if query.trim().is_empty() && !browse {
        return Err(USAGE.into());
    }
    let mut request = match slot {
        Some(target) => SearchRequest::for_slot(&query, target).map_err(|e| e.to_string())?,
        None => SearchRequest::new(&query),
    };
    request.folder = folder;
    request.modules_only = modules_only;
    request.completion = completion;
    request.architectures_only = architectures;
    request.limit = if best { 3 } else { limit };
    request.offset = offset;
    let catalog = Catalog::pilot().map_err(|e| e.to_string())?;
    let report = catalog.search(&request);
    if best {
        return find(&report);
    }
    Ok(render(&report, &request, structured, details))
}

fn render(
    report: &SearchReport<'_>,
    request: &SearchRequest,
    structured: bool,
    details: bool,
) -> String {
    let offset = request.offset;
    if structured {
        return serde_json::json!({
            "total":report.total_matches,
            "offset":offset,
            "conflicts":report.conflicts.iter().map(ToString::to_string).collect::<Vec<_>>(),
            "results":report.results.iter().map(json).collect::<Vec<_>>()
        })
        .to_string();
    }
    if details || request.target().is_some() || report.results.is_empty() {
        return report.to_string();
    }
    let mut rows = vec![format!(
        "{} matches · local, unpublished",
        report.total_matches
    )];
    for item in &report.results {
        if request.modules_only {
            rows.push(format!("{} · {}", item.package.pin, item.package.purpose));
            continue;
        }
        rows.push(format!(
            "{} [{}]  {} · {:?} · {}",
            item.package.pin,
            item.variant.name,
            item.package.name,
            item.compatibility,
            route(item)
        ));
    }
    let next = offset.saturating_add(report.results.len());
    if next < report.total_matches {
        rows.push(format!("More results with --offset {next}"));
    }
    rows.join("\n")
}
