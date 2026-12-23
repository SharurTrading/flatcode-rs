//! Read declarations and architectural context from a single working-tree index.
use crate::application::navigation::{Entry, ProjectIndex};
use std::{
    collections::{BTreeMap, BTreeSet},
    fmt::Write as _,
};

const LIST_LIMIT: usize = 12;
const CONTEXT_SOURCE_LINES: usize = 32;

pub(super) fn query(index: &ProjectIndex, action: &str, name: &str) -> Result<String, String> {
    let entry = index.resolve(name)?;
    let mut report = format!("{} | {}\n", entry.name(), entry.location());
    if matches!(action, "context" | "evidence")
        && index.current_generated(entry.path).is_some()
        && let Some(pattern) = index
            .patterns
            .iter()
            .find(|pattern| pattern.path == entry.path)
        && let Some(item) = crate::application::catalog::Item::lookup(&pattern.pin)
    {
        let _ = writeln!(
            report,
            "{} | {} (catalog only)",
            pattern.pin,
            item.evidence()
        );
    }
    match action {
        "context" => context(index, entry, &mut report),
        "tests" => tests(index, entry, &mut report, None),
        "evidence" => evidence(index, entry, &mut report),
        _ => return Err("unknown project context view".into()),
    }
    Ok(report.trim_end().to_owned())
}

fn source(entry: Entry<'_>) -> Result<&str, String> {
    if !entry.source.readable {
        return Err(format!("source unavailable: {}", entry.path));
    }
    let text = &entry.source.text;
    let selected = match entry.symbol {
        Some(symbol) => text.get(symbol.range.clone()),
        None => Some(text.as_str()),
    };
    selected.ok_or_else(|| format!("source range unavailable: {}", entry.location()))
}

pub(super) fn read(index: &ProjectIndex, names: &[String]) -> Result<String, String> {
    if let [name] = names {
        return source(index.resolve(name)?).map(str::to_owned);
    }
    let mut report = String::new();
    for name in names {
        let entry = index.resolve(name)?;
        let _ = writeln!(report, "== {} ==", entry.location());
        report.push_str(source(entry)?);
        if !report.ends_with('\n') {
            report.push('\n');
        }
    }
    Ok(report)
}

fn owner(entry: Entry<'_>) -> &'static str {
    if entry.source.managed {
        "generated (managed)"
    } else if entry.source.binding.is_some() {
        "application (assigned)"
    } else {
        "application (local)"
    }
}

fn warnings(index: &ProjectIndex, entry: Entry<'_>, report: &mut String) {
    path_warnings(index, entry.path, report);
}

fn path_warnings(index: &ProjectIndex, path: &str, report: &mut String) {
    for warning in index.issues.iter().filter(|warning| {
        warning
            .strip_prefix(path)
            .is_some_and(|tail| tail.starts_with(' '))
    }) {
        let _ = writeln!(report, "! {warning}");
    }
}

fn context(index: &ProjectIndex, entry: Entry<'_>, report: &mut String) {
    let _ = writeln!(report, "Owner: {}", owner(entry));
    warnings(index, entry, report);
    if let Some(symbol) = entry.symbol {
        let _ = writeln!(report, "{} | {}", symbol.qualified, symbol.signature);
    } else {
        let declarations: Vec<_> = entry.source.symbols.iter().filter(|s| !s.test).collect();
        for symbol in declarations.iter().take(LIST_LIMIT) {
            let _ = writeln!(
                report,
                "{}:{} {}",
                entry.path, symbol.line, symbol.signature
            );
        }
        omitted(report, declarations.len());
    }
    implementation(entry, report);
    if let Some(binding) = &entry.source.binding {
        let _ = writeln!(report, "Applied {} | {}", binding.name, binding.detail);
        for file in index.entries() {
            if let Some(input) = &file.source.binding {
                if binding.uses.contains(&input.name) {
                    let _ = writeln!(report, "Planned input {} {}", input.name, file.path);
                    if input.name.starts_with("record.") {
                        for detail in input.detail.lines() {
                            if !binding.detail.lines().any(|line| line == detail) {
                                let _ = writeln!(report, "{detail}");
                            }
                        }
                    }
                    warnings(index, file, report);
                }
                if input.uses.contains(&binding.name) {
                    let _ = writeln!(report, "Planned caller {} {}", input.name, file.path);
                }
            }
        }
        planned_workflows(index, &binding.name, report);
    }
    let dependencies = index.dependencies(entry);
    let _ = writeln!(
        report,
        "Possible dependencies by syntax: {}",
        dependencies.len()
    );
    for dependency in dependencies.iter().take(LIST_LIMIT) {
        let _ = writeln!(report, "- {} {}", dependency.name(), dependency.location());
    }
    omitted(report, dependencies.len());
    let callers: Vec<_> = index
        .affected(entry, false)
        .into_iter()
        .filter(|(_, caller)| !caller.symbol.is_some_and(|s| s.test))
        .collect();
    let _ = writeln!(report, "Possible callers by syntax: {}", callers.len());
    for (_, caller) in callers.iter().take(LIST_LIMIT) {
        let _ = writeln!(report, "- {} {}", caller.name(), caller.location());
        usage(bound_symbol(entry), *caller, report);
    }
    omitted(report, callers.len());
    tests(index, entry, report, Some(LIST_LIMIT));
}

fn planned_workflows(index: &ProjectIndex, root: &str, report: &mut String) {
    let mut seen = BTreeSet::from([root]);
    let mut pending = vec![root];
    while let Some(name) = pending.pop() {
        for file in index.entries() {
            if let Some(caller) = &file.source.binding
                && caller.uses.iter().any(|used| used == name)
                && seen.insert(&caller.name)
            {
                pending.push(&caller.name);
            }
        }
    }
    let workflows: Vec<_> = index
        .entries()
        .filter_map(|file| {
            let binding = file.source.binding.as_ref()?;
            (binding.name.starts_with("workflow.")
                && binding.name != root
                && seen.contains(binding.name.as_str())
                && !binding.uses.iter().any(|used| used == root))
            .then_some((binding.name.as_str(), file.path))
        })
        .collect();
    for (name, path) in workflows.iter().take(LIST_LIMIT) {
        let _ = writeln!(report, "Downstream planned workflow {name} {path}");
    }
    omitted(report, workflows.len());
}

fn bound_symbol(entry: Entry<'_>) -> Entry<'_> {
    if entry.symbol.is_some() {
        return entry;
    }
    if let Some(binding) = &entry.source.binding
        && let Some((_, name)) = binding.name.rsplit_once('.')
    {
        let mut symbols = entry.source.symbols.iter().filter(|s| s.name == name);
        if let (Some(symbol), None) = (symbols.next(), symbols.next()) {
            return Entry {
                symbol: Some(symbol),
                ..entry
            };
        }
    }
    entry
}

fn usage(target: Entry<'_>, caller: Entry<'_>, report: &mut String) {
    let Some(line) = caller.reference_line(target) else {
        return;
    };
    let Some(source) = caller.source.text.lines().nth(line.saturating_sub(1)) else {
        return;
    };
    let mut chars = source.chars();
    let excerpt: String = chars.by_ref().take(240).collect();
    let suffix = if chars.next().is_some() { "…" } else { "" };
    let _ = writeln!(
        report,
        "  Possible use {}:{line} | {excerpt}{suffix}",
        caller.path
    );
}

fn implementation(entry: Entry<'_>, report: &mut String) {
    let selected = if entry.source.text.lines().count() > CONTEXT_SOURCE_LINES {
        bound_symbol(entry)
    } else {
        entry
    };
    let Ok(text) = source(selected) else {
        return;
    };
    let _ = writeln!(report, "Current source {}", selected.location());
    let mut truncated = false;
    for line in text.lines().take(CONTEXT_SOURCE_LINES) {
        let shortened: String = line.chars().take(240).collect();
        truncated |= shortened.len() < line.len();
        let _ = writeln!(report, "{shortened}");
    }
    if truncated || text.lines().count() > CONTEXT_SOURCE_LINES {
        let _ = writeln!(
            report,
            "Source excerpt truncated. flatcode read {}",
            selected.location()
        );
    }
}

fn omitted(report: &mut String, count: usize) {
    if count > LIST_LIMIT {
        let _ = writeln!(report, "{LIST_LIMIT} of {count} shown.");
    }
}

fn tests(index: &ProjectIndex, entry: Entry<'_>, report: &mut String, limit: Option<usize>) {
    let mut found = BTreeMap::new();
    for symbol in &entry.source.symbols {
        if symbol.test
            && entry
                .symbol
                .is_none_or(|selected| std::ptr::eq(selected, symbol))
        {
            found.insert(
                (entry.path, symbol.line, symbol.name.as_str()),
                (
                    Entry {
                        symbol: Some(symbol),
                        ..entry
                    },
                    0,
                ),
            );
        }
    }
    for (depth, test) in index.affected(entry, true) {
        if let Some(symbol) = test.symbol.filter(|s| s.test) {
            found
                .entry((test.path, symbol.line, symbol.name.as_str()))
                .or_insert((test, depth));
        }
    }
    let mut found: Vec<_> = found.into_values().collect();
    found.sort_by_key(|(_, distance)| *distance);
    let _ = writeln!(report, "Test declarations: {}", found.len());
    let include_usage = limit.is_some();
    let limit = limit.unwrap_or(found.len());
    for (test, distance) in found.iter().take(limit) {
        let relation = match distance {
            0 => "selected file or test".to_owned(),
            1 => "possible direct reference".to_owned(),
            hops => format!("possible downstream reference ({hops} steps)"),
        };
        let _ = writeln!(
            report,
            "- {} {} | {relation} | {}",
            test.name(),
            test.location(),
            owner(*test)
        );
        if include_usage && *distance <= 1 {
            usage(bound_symbol(entry), *test, report);
        }
    }
    if found.len() > limit {
        let _ = writeln!(
            report,
            "{limit} of {} shown. flatcode tests {}",
            found.len(),
            entry.location()
        );
    }
    report.push_str("Syntax-based candidates and declarations. No tests run.\n");
}

fn evidence(index: &ProjectIndex, entry: Entry<'_>, report: &mut String) {
    let _ = writeln!(report, "Owner: {}", owner(entry));
    warnings(index, entry, report);
    if let Some(binding) = &entry.source.binding {
        let _ = writeln!(
            report,
            "Applied design (declarations) {} | {}",
            binding.name, binding.detail
        );
    }
    if let Some(specification) = &entry.source.proof_spec {
        let _ = writeln!(
            report,
            "Declared proof specification (unverified artifact): {specification}"
        );
        path_warnings(index, specification, report);
    }
    tests(index, entry, report, None);
    report.push_str("Evidence scope: current working-tree source inspection. No matching execution result for these inputs is available from this index. Scaffold validation is scoped to staged generation. Application acceptance requires independent checks. No proof claimed.\n");
}
