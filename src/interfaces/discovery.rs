use std::{
    collections::BTreeMap,
    io::{self, IsTerminal},
};

use super::navigation;
use crate::application::{
    catalog::{
        Attribute, Boundary, Catalog, Compatibility, Completion, Constraint, Item, Overflow,
        PackagePin, Parameter, ParameterKind, Recipe, SearchReport, SearchRequest, SearchResult,
    },
    transactions::{self, Build},
};

const USAGE: &str = "expected a discovery command with flags before the query. See flatcode-dev --help. Usage: search [--type NAME] [--proof] [--modules] [--architectures] [--completion sync|async] [--folder PATH] [--json | --details] [--slot TARGET] [--limit N] [--offset N] (QUERY | --uses MODULE...)";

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
    let module = Item::lookup(&item.package.pin.to_string());
    serde_json::json!({
        "pin":item.package.pin.to_string(),
        "import":module.map(|item|item.binding),
        "boundary":module.and_then(|item|item.boundary).map(navigation::boundary),
        "overflow":module.and_then(|item|item.overflow).map(navigation::overflow),
        "folder":Item::folder(&item.package.pin.to_string()),
        "source_file":module.and_then(|item|Item::source_file(item.pin)),
        "tests":module.map(Item::tests),
        "evidence":module.map(Item::evidence),
        "variant":item.variant.name,
        "proof_available":item.proof_available(),
        "kind":format!("{:?}",item.package.kind),
        "completion":item.variant.facts.iter().find_map(|fact| match fact {
            Constraint::Completion(mode) => Some(mode.as_str()),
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

fn find(
    catalog: &Catalog,
    request: &SearchRequest,
    report: &SearchReport<'_>,
) -> Result<String, String> {
    let Some((first, alternatives)) = report.results.split_first() else {
        return Ok("No matching module".into());
    };
    if route(first) != "module" {
        return Ok(report.to_string());
    }
    let mut brief =
        transactions::brief(&first.package.pin.to_string()).map_err(|error| error.to_string())?;
    append_compositions(&mut brief, &catalog.compositions(first, request));
    let related = navigation::suggestions(catalog, first, request);
    navigation::append_related(&mut brief, &related);
    let pins = alternatives
        .iter()
        .filter(|item| {
            route(item) == "module" && !related.iter().any(|r| r.id() == item.package.pin.id)
        })
        .map(|item| item.package.pin.to_string())
        .collect::<Vec<_>>();
    if !pins.is_empty() {
        brief.push_str("\nOther matches ");
        brief.push_str(&pins.join(", "));
    }
    Ok(brief)
}

fn append_compositions(text: &mut String, parents: &[SearchResult<'_>]) {
    if !parents.is_empty() {
        text.push_str("\nUsed by (optional) · ");
        text.push_str(
            &parents
                .iter()
                .map(|hit| hit.package.pin.to_string())
                .collect::<Vec<_>>()
                .join(", "),
        );
    }
}

struct Options<'a> {
    request: SearchRequest,
    words: &'a [String],
    structured: bool,
    details: bool,
    uses: bool,
}

fn options<'a>(action: &str, args: &'a [String]) -> Result<Options<'a>, String> {
    let best = matches!(action, "find" | "get" | "add" | "stage");
    let usage = match action {
        "get" => "expected flatcode get 'feature' --out src/name.rs",
        _ => USAGE,
    };
    let mut request = SearchRequest::new("");
    request.modules_only = best || matches!(action, "select" | "explore");
    let mut limit = None;
    let mut details = false;
    let mut uses = false;
    let mut structured = false;
    let mut words = args;
    let mut slot = None;
    while let [flag, rest @ ..] = words {
        if !flag.starts_with("--") {
            break;
        }
        words = rest;
        match flag.as_str() {
            "--modules" => request.modules_only = true,
            "--uses" if action == "search" && !uses => {
                uses = true;
                request.modules_only = true;
            }
            "--architectures" => request.architectures_only = true,
            "--proof" if !request.proof_only => request.proof_only = true,
            "--json" if !details && !best => structured = true,
            "--details" if !structured && matches!(action, "catalog" | "search") => details = true,
            _ => {
                let [value, rest @ ..] = words else {
                    return Err(usage.into());
                };
                words = rest;
                match flag.as_str() {
                    "--type" if request.interface_name.is_none() => {
                        if !value.starts_with(|ch: char| ch.is_alphabetic() || ch == '_')
                            || !value.chars().all(|ch| ch.is_alphanumeric() || ch == '_')
                        {
                            return Err("expected one interface name such as Range".into());
                        }
                        request.interface_name = Some(value.clone());
                    }
                    "--folder" if request.folder.is_none() => set_folder(&mut request, value)?,
                    "--completion" if request.completion.is_none() => {
                        request.completion = Some(match value.as_str() {
                            "sync" => Completion::Synchronous,
                            "async" => Completion::Asynchronous,
                            _ => return Err("expected --completion sync or async".into()),
                        });
                    }
                    "--boundary" if request.boundary.is_none() => {
                        request.boundary = Some(match value.as_str() {
                            "inclusive" => Boundary::Inclusive,
                            "exclusive" => Boundary::Exclusive,
                            _ => return Err("expected --boundary inclusive or exclusive".into()),
                        });
                    }
                    "--overflow" if request.overflow.is_none() => {
                        request.overflow = Some(match value.as_str() {
                            "saturate" => Overflow::Saturate,
                            "reject" => Overflow::Reject,
                            "return_none" => Overflow::ReturnNone,
                            _ => {
                                return Err(
                                    "expected --overflow reject, saturate or return_none".into()
                                );
                            }
                        });
                    }
                    _ if best || action == "select" => return Err(usage.into()),
                    "--slot" if slot.is_none() && action != "explore" => slot = Some(value),
                    "--limit" => {
                        limit = Some(positive_limit(value)?);
                    }
                    "--offset" => {
                        request.offset = value.parse().map_err(|_| "expected result offset")?;
                    }
                    _ => return Err(usage.into()),
                }
            }
        }
    }
    request.limit = limit.unwrap_or(match action {
        "catalog" => usize::MAX,
        _ if best => 3,
        "search" if !structured && !details && !uses && slot.is_none() => 3,
        _ => request.limit,
    });
    if let Some(target) = slot {
        request.constrain_slot(target).map_err(|e| e.to_string())?;
    }
    Ok(Options {
        request,
        words,
        structured,
        details,
        uses,
    })
}

fn positive_limit(value: &str) -> Result<usize, String> {
    value
        .parse()
        .ok()
        .filter(|n| *n > 0)
        .ok_or_else(|| "expected positive result limit".into())
}

fn set_folder(request: &mut SearchRequest, value: &str) -> Result<(), String> {
    if value.split('/').any(|part| matches!(part, "" | "." | "..")) {
        return Err("expected a catalog folder such as ui/egui".into());
    }
    request.folder = Some(value.to_owned());
    request.modules_only = true;
    Ok(())
}

fn read_brief(input: Option<io::Stdin>) -> Result<String, String> {
    let input = input.ok_or("use stdin for only one --find query")?;
    if input.is_terminal() {
        return Err("pipe a brief into stdin".into());
    }
    let text = io::read_to_string(input).map_err(|e| format!("reading search input: {e}"))?;
    if text.trim().is_empty() {
        return Err("empty search input on stdin".into());
    }
    Ok(text)
}

fn resolved_module(hit: &SearchResult<'_>) -> Option<&'static Item> {
    if hit.compatibility != Compatibility::Compatible || !hit.open_slots.is_empty() {
        return None;
    }
    Item::lookup(&hit.package.pin.to_string())
}

pub(super) fn component(args: &[String]) -> Result<transactions::Library, String> {
    let mut request = addition_request(args, "get")?;
    let catalog = Catalog::pilot().map_err(|error| error.to_string())?;
    let item = if request.query == "-" {
        read_brief(Some(io::stdin()))?
            .trim()
            .clone_into(&mut request.query);
        catalog.select_brief(&request)?
    } else {
        catalog.addition(&request)?
    };
    transactions::Library::from_catalog(&catalog, item, Vec::new())
        .map_err(|error| error.to_string())
}

pub(super) fn additions(args: &[String]) -> Result<Vec<&'static Item>, String> {
    let catalog = Catalog::pilot().map_err(|error| error.to_string())?;
    args.split(|word| word == "--and")
        .map(|clause| catalog.addition(&addition_request(clause, "add")?))
        .collect()
}

pub(super) fn addition_request(args: &[String], action: &str) -> Result<SearchRequest, String> {
    let Options {
        mut request, words, ..
    } = options(action, args)?;
    let brief = action == "get" && matches!(words, [word] if word == "-");
    if words.is_empty()
        || (!brief && words.iter().any(|word| word.starts_with('-')))
        || args
            .iter()
            .any(|word| matches!(word.as_str(), "--offset" | "--limit"))
    {
        return Err(if action == "get" {
            "expected flatcode get 'feature' --out src/name.rs".into()
        } else {
            format!("expected flatcode-dev {action} [FILTERS] QUERY")
        });
    }
    request.query = words.join(" ");
    Ok(request)
}

pub(super) fn guide(args: &[String]) -> Result<String, String> {
    let Some((flag, queries)) = args.split_first() else {
        return Ok(navigation::GUIDE.into());
    };
    if flag != "--find" {
        return Err("expected guide [--find [FILTERS] QUERY]...".into());
    }
    let catalog = Catalog::pilot().map_err(|err| err.to_string())?;
    let mut tasks = Vec::new();
    let mut stdin = Some(io::stdin());
    for query in queries.split(|word| word == "--find") {
        let Options {
            mut request, words, ..
        } = options("find", query)?;
        if words.iter().any(|word| word.starts_with("--")) {
            return Err("put filters before the query".into());
        }
        // Parse flags first so command examples in a brief stay plain text.
        request.query = match words {
            [word] if word == "-" => read_brief(stdin.take())?,
            _ => words.join(" "),
        };
        if request.query.trim().is_empty() && request.interface_name.is_none() {
            return Err("expected a programming concept after --find".into());
        }
        let report = catalog.search(&request);
        tasks.push((request, report));
    }
    if let [(_, report)] = tasks.as_slice()
        && let Some(item) = report.results.first().and_then(resolved_module)
    {
        return Ok(navigation::candidate(item));
    }
    let composition = catalog.shared_module(&tasks);
    let shared = composition.as_ref().map(|(item, _)| *item);
    let header = if tasks.iter().all(|(_, report)| report.results.is_empty()) {
        "Local unpublished. Search and filter silently. Retry --find with a specific programming operation or type. Keep constraints. Use Rust for gaps."
    } else {
        navigation::TASK_GUIDE
    };
    let mut first_match = BTreeMap::new();
    for (number, (_, report)) in (1..).zip(&tasks) {
        if let Some(hit) = report.results.first()
            && hit.compatibility == Compatibility::Compatible
            && hit.open_slots.is_empty()
        {
            first_match.entry(&hit.package.pin).or_insert(number);
        }
    }
    let mut sections = vec![header.to_owned()];
    for (_, report) in &tasks {
        let number = sections.len();
        let result = task_match(report, shared, &first_match, number);
        sections.push(format!("{number}. {result}"));
    }
    if let Some((item, positions)) = composition {
        let combined = first_match
            .get(&item.package_pin())
            .map_or_else(|| task_contract(item), |index| format!("#{index}"));
        let scope = if positions.len() == tasks.len() {
            String::new()
        } else {
            let numbers = positions
                .iter()
                .map(|n| format!("#{n}"))
                .collect::<Vec<_>>();
            format!(" for {} only", numbers.join(", "))
        };
        sections.push(format!(
            "Optional composition{scope} (check API): {combined}"
        ));
    }
    Ok(sections.join("\n"))
}

fn task_contract(item: &Item) -> String {
    format!(
        "{} [{}]\n{}\n{}\n{}",
        item.pin,
        navigation::summary(item),
        item.evidence(),
        item.interface,
        navigation::portable(item, item.assumption)
    )
}

fn task_match(
    report: &SearchReport<'_>,
    shared: Option<&Item>,
    first_match: &BTreeMap<&PackagePin, usize>,
    number: usize,
) -> String {
    let Some((first, others)) = report.results.split_first() else {
        return "No matching module".into();
    };
    let Some(item) = resolved_module(first) else {
        return report.to_string();
    };
    let original = first_match
        .get(&first.package.pin)
        .copied()
        .unwrap_or(number);
    let mut result = if original == number {
        task_contract(item)
    } else {
        format!("same as #{original}")
    };
    append_alternatives(&mut result, others, first_match, shared);
    result
}

fn append_alternatives(
    result: &mut String,
    others: &[SearchResult<'_>],
    first_match: &BTreeMap<&PackagePin, usize>,
    shared: Option<&Item>,
) {
    let alternatives = others
        .iter()
        .filter(|hit| !first_match.contains_key(&hit.package.pin) && resolved_module(hit).is_some())
        .map(|hit| hit.package.pin.id.as_str())
        .filter(|id| shared.is_none_or(|module| module.id() != *id))
        .collect::<Vec<_>>();
    if !alternatives.is_empty() {
        result.push_str("\nalso ");
        result.push_str(&alternatives.join(", "));
    }
}

pub(super) fn search(action: &str, args: &[String]) -> Result<String, String> {
    let Options {
        mut request,
        words,
        structured,
        details,
        uses,
    } = options(action, args)?;
    if words.iter().any(|word| word.starts_with("--")) {
        return Err("put filters before the module ID, path or query".into());
    }
    if uses {
        if words.is_empty() {
            return Err("expected at least one module after --uses".into());
        }
        for name in words {
            let item = Item::select(name)
                .ok_or_else(|| format!("unknown or ambiguous module {name:?}"))?;
            request
                .includes
                .insert((item.package_pin(), "default".into()));
        }
    } else if action == "explore" {
        if args.is_empty() || args == ["--json"] {
            return Ok(navigation::map(structured));
        }
        match words {
            [] => {}
            [folder] if request.folder.is_none() => set_folder(&mut request, folder)?,
            _ => return Err("expected explore [FILTERS] [FOLDER]".into()),
        }
    } else if action == "select" {
        return select(request, words, structured);
    } else {
        request.query = words.join(" ");
        if request.query.trim().is_empty()
            && action != "catalog"
            && request.interface_name.is_none()
        {
            return Err(USAGE.into());
        }
    }
    let catalog = Catalog::pilot().map_err(|e| e.to_string())?;
    if action == "explore" {
        return Ok(explore(&catalog, &request, structured));
    }
    let report = catalog.shortlist(&request);
    if action == "find" {
        return find(&catalog, &request, &report);
    }
    // A one-row page must not hide a tie or turn a fallback into a selection.
    let selected = if structured
        && action == "search"
        && request.modules_only
        && request.offset == 0
        && !request.query.trim().is_empty()
        && request.target().is_none()
    {
        let mut selection = request.clone();
        selection.limit = 3;
        catalog.addition(&selection).ok().map(|module| module.pin)
    } else {
        None
    };
    let mut output = render(&report, &request, structured, details, selected);
    if details
        && report.total_matches == 1
        && let [hit] = report.results.as_slice()
        && route(hit) == "module"
    {
        append_compositions(&mut output, &catalog.compositions(hit, &request));
    }
    Ok(output)
}

fn explore(catalog: &Catalog, request: &SearchRequest, structured: bool) -> String {
    let mut all = request.clone();
    all.limit = usize::MAX;
    all.offset = 0;
    let matches = catalog.search(&all);
    let prefix = request
        .folder
        .as_deref()
        .map_or_else(String::new, |path| format!("{path}/"));
    let folders = matches
        .results
        .iter()
        .filter_map(|hit| {
            let folder = Item::folder(&hit.package.pin.to_string())?;
            let suffix = folder.strip_prefix(&prefix)?;
            let branch = suffix.split('/').next()?;
            Some(format!("{prefix}{branch}"))
        })
        .collect::<std::collections::BTreeSet<_>>();
    let page = matches
        .results
        .iter()
        .skip(request.offset)
        .take(request.limit);
    if structured {
        return serde_json::json!({
            "folders":folders, "total":matches.total_matches, "offset":request.offset,
            "results":page.map(json).collect::<Vec<_>>()
        })
        .to_string();
    }
    let mut lines = vec![format!(
        "{} modules · local, unpublished",
        matches.total_matches
    )];
    if !folders.is_empty() {
        lines.push(format!(
            "Explore · {}",
            folders.into_iter().collect::<Vec<_>>().join("  ")
        ));
    }
    for hit in page {
        if let Some(module) = Item::lookup(&hit.package.pin.to_string()) {
            lines.push(format!(
                "{} [{}] · {}",
                module.pin,
                navigation::summary(module),
                module.name
            ));
        }
    }
    let next = request.offset.saturating_add(request.limit);
    if next < matches.total_matches {
        lines.push(format!("--offset {next}"));
    }
    lines.join("\n")
}

fn select(
    mut request: SearchRequest,
    words: &[String],
    structured: bool,
) -> Result<String, String> {
    let [name, task @ ..] = words else {
        return Err("expected select MODULE [TASK]".into());
    };
    let item = Item::select(name)
        .ok_or("unknown or ambiguous module. Use its exact ID from flatcode-dev explore")?;
    let catalog = Catalog::pilot().map_err(|e| e.to_string())?;
    item.pin.clone_into(&mut request.query);
    let report = catalog.search(&request);
    let [selected] = report.results.as_slice() else {
        return Err(format!(
            "{} does not offer that combination. Available: {}",
            item.pin,
            navigation::summary(item)
        ));
    };
    let mut brief = transactions::brief(item.pin).map_err(|e| e.to_string())?;
    request.query = task.join(" ");
    let parents = catalog.compositions(selected, &request);
    let related = navigation::suggestions(&catalog, selected, &request);
    let proofs = selected
        .required_children
        .iter()
        .filter_map(|part| {
            Item::proof_for(&part.child.pin, part.variant?)?;
            Some(part.child.pin.to_string())
        })
        .collect::<Vec<_>>();
    if structured {
        let suggestions = related
            .iter()
            .map(|part| {
                serde_json::json!({
                        "pin":part.pin,
                        "interface":part.interface,
                "assumption":part.assumption,
                        "completion":part.completion.as_str(),
                        "boundary":part.boundary.map(navigation::boundary),
                        "overflow":part.overflow.map(navigation::overflow),
                        "evidence":part.evidence(),
                        "proof_available":part.proof
                    })
            })
            .collect::<Vec<_>>();
        return Ok(serde_json::json!({
            "selected":json(selected),
            "brief":brief,
            "included_proof_targets":proofs,
            "compositions":parents.iter().map(|hit|serde_json::json!({
                "pin":hit.package.pin.to_string(), "purpose":hit.package.purpose
            })).collect::<Vec<_>>(),
            "related":suggestions,
        })
        .to_string());
    }
    brief.push_str("\nContract · ");
    brief.push_str(&navigation::summary(item));
    if !proofs.is_empty() {
        brief.push_str("\nIncluded proof targets · ");
        brief.push_str(&proofs.join(", "));
    }
    append_compositions(&mut brief, &parents);
    navigation::append_related(&mut brief, &related);
    Ok(brief)
}

fn render(
    report: &SearchReport<'_>,
    request: &SearchRequest,
    structured: bool,
    details: bool,
    selected: Option<&str>,
) -> String {
    let offset = request.offset;
    if structured {
        return serde_json::json!({
            "total":report.total_matches,
            "selected":selected,
            "offset":offset,
            "conflicts":report.conflicts.iter().map(ToString::to_string).collect::<Vec<_>>(),
            "results":report.results.iter().map(json).collect::<Vec<_>>()
        })
        .to_string();
    }
    if details || request.target().is_some() || report.results.is_empty() {
        return report.to_string();
    }
    let count = report.total_matches;
    let next = offset.saturating_add(report.results.len());
    let mut header = if next < count {
        format!("local unpublished total={count} --offset {next}")
    } else {
        format!("local unpublished total={count}")
    };
    let phrase = request.query.contains(char::is_whitespace);
    if phrase && !request.modules_only {
        header.push_str(" | flatcode-dev preview ID");
    }
    let mut rows = vec![header];
    for (rank, hit) in report.results.iter().enumerate() {
        let pin = &hit.package.pin;
        let Some(module) = Item::lookup(&pin.to_string())
            .filter(|_| hit.compatibility == Compatibility::Compatible)
        else {
            rows.push(format!(
                "{pin}\t{}\t{:?}\t{}\t{}",
                hit.variant.name,
                hit.compatibility,
                route(hit),
                hit.package.name
            ));
            continue;
        };
        let description = if request.modules_only || (phrase && rank == 0) {
            &hit.package.purpose
        } else {
            &hit.package.name
        };
        let mut row = format!("{pin}\t{}\t{description}", module.completion.as_str());
        if !request.modules_only
            && !phrase
            && report.total_matches > 1
            && !hit.variant.required_children.is_empty()
        {
            let children = hit
                .variant
                .required_children
                .iter()
                .map(|part| part.pin.id.as_str())
                .collect::<Vec<_>>();
            row.push_str(" uses ");
            row.push_str(&children.join(", "));
        }
        rows.push(row);
    }
    rows.join("\n")
}
