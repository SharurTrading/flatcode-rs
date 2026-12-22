//! Compact project views for agents. Names and locations double as selectors.
use crate::application::navigation::{AppliedPattern, Call, Entry, ProjectIndex};
use std::fmt::Write as _;

pub(super) const HELP: &str = "In a generated project (read only):
    flatcode map                  Applied design and local files
    flatcode find 'TERMS'         Names, contracts, paths or a reported symptom
    flatcode find ID@VERSION      Applied pattern, generated calls and local candidates
    flatcode show NAME            Current declaration, intent and direct references
    flatcode read NAME [NAME ...] Current source for declarations or files
    flatcode context NAME         Assignment, implementation, inputs and related checks
    flatcode trace NAME           Dependencies in the design and current source
    flatcode impact NAME          Possible downstream callers and tests
    flatcode tests NAME           Related test declarations
    flatcode evidence NAME        Declared obligations and evidence limits
    flatcode changes              Files differing from the scaffold
    flatcode diagnose 'PATH:LINE' Source and check locations for a pasted diagnostic
    flatcode issues               Changed, missing, starter or unreadable source
    NAME can also be a path or path:line from find. References use syntax, not type resolution.";

pub(super) fn query(index: &ProjectIndex, action: &str, name: &str) -> Result<String, String> {
    let mut report = String::new();
    if action == "task" || (action == "show" && name.is_empty()) {
        let bindings = index
            .entries()
            .filter_map(|f| f.source.binding.as_ref())
            .filter(|b| b.starter.is_some() == (action == "task"))
            .map(|b| (b.name.as_str(), b.detail.as_str()));
        return crate::application::navigation::select_binding(
            action,
            bindings,
            (!name.is_empty()).then_some(name),
        );
    }
    match action {
        "map" => overview(index, &mut report),
        "changes" => return Ok(super::project_diagnostics::changes(index)),
        "diagnose" => return super::project_diagnostics::diagnose(index, name),
        "trace" => return super::project_trace::trace(index, name),
        "context" | "tests" | "evidence" => {
            return super::project_context::query(index, action, name);
        }
        "issues" => {
            for issue in &index.issues {
                let _ = writeln!(report, "{issue}");
            }
            if report.is_empty() {
                report.push_str("No file drift, unchanged starters or parse errors detected.\n");
            }
            report.push_str("Inspection only. No checks run.");
        }
        "find" if let Some(pattern) = index.pattern(name.trim())? => {
            pattern_locations(index, pattern, &mut report);
        }
        "find" => {
            let mut results = index.find(name);
            if results.is_empty() {
                results = index.source_matches(name);
                if !results.is_empty() {
                    report.push_str("All words in the same file. No declaration matched.\n");
                }
            }
            if results.is_empty() {
                results = index.symptom_matches(name);
                if results.is_empty() {
                    return Err(format!("no project match for {name:?}"));
                }
                report.push_str("Partial word matches. Inspect these candidates.\n");
            }
            for entry in results.iter().take(16) {
                let _ = writeln!(
                    report,
                    "{} {} {}{}",
                    entry.kind(),
                    entry.name(),
                    entry.location(),
                    index
                        .patterns
                        .iter()
                        .find(|p| p.path == entry.path)
                        .map_or_else(String::new, |p| format!(" {}", p.pin))
                );
            }
            if results.len() > 16 {
                let _ = writeln!(report, "16 of {}. Narrow the query.", results.len());
            }
        }
        "show" | "impact" => detail(index, index.resolve(name)?, action == "impact", &mut report),
        _ => return Err("unknown project view".into()),
    }
    if action != "issues" && !index.issues.is_empty() {
        let _ = write!(report, "{} notices | flatcode issues", index.issues.len());
    }
    Ok(report.trim_end().to_owned())
}

fn call_location(report: &mut String, kind: &str, name: &str, path: &str, call: &Call) {
    let _ = writeln!(
        report,
        "{kind} {name} {path}:{}-{} column {}",
        call.line, call.end_line, call.column
    );
}

fn pattern_locations(index: &ProjectIndex, pattern: &AppliedPattern, report: &mut String) {
    let _ = writeln!(report, "{} pattern.{}", pattern.pin, pattern.module);
    if pattern.component {
        report.push_str("Selected component\n");
    }
    for parent in &index.patterns {
        if parent.requires.contains(&pattern.pin) {
            let _ = writeln!(report, "Required by {}", parent.pin);
        }
    }
    let definition = index.current_generated(&pattern.path);
    if let Some(source) = definition {
        for symbol in &source.symbols {
            if !symbol.test && pattern.declarations.contains(&symbol.name) {
                let _ = writeln!(
                    report,
                    "definition {} {}:{}-{}",
                    symbol.qualified, pattern.path, symbol.line, symbol.end_line
                );
            }
        }
    } else {
        let _ = writeln!(report, "definition unavailable or changed {}", pattern.path);
    }
    for (path, target) in &pattern.consumers {
        let Some(target) = target else {
            let _ = writeln!(report, "indirect selection {path}");
            continue;
        };
        let mut calls = index.generated_calls(pattern, path, target).peekable();
        if calls.peek().is_none() {
            let _ = writeln!(
                report,
                "applied selection {path} (call unavailable or changed)"
            );
        }
        for (symbol, call) in calls {
            call_location(report, "generated call", &symbol.qualified, path, call);
        }
    }
    for (caller, call) in index.candidate_calls(pattern) {
        let kind = match caller.kind() {
            "generated" => "dependency candidate",
            "test" => "test candidate",
            _ => "local candidate",
        };
        call_location(report, kind, caller.name(), caller.path, call);
    }
}

fn overview(index: &ProjectIndex, report: &mut String) {
    let tests = index
        .files
        .values()
        .flat_map(|f| &f.symbols)
        .filter(|s| s.test)
        .count();
    let _ = writeln!(
        report,
        "{} | {} source files | {tests} test declarations",
        index.project,
        index.files.len()
    );
    for file in index.entries() {
        if let Some(binding) = &file.source.binding {
            let _ = write!(report, "{} {}", file.kind(), binding.name);
            if !binding.uses.is_empty() {
                let _ = write!(report, " -> {}", binding.uses.join(" "));
            }
            if !file.source.managed {
                let _ = write!(report, " {}", file.path);
            }
            report.push('\n');
        } else if !file.source.managed {
            let _ = writeln!(report, "{} {}", file.kind(), file.path);
        }
    }
}

fn detail(index: &ProjectIndex, entry: Entry<'_>, recursive: bool, report: &mut String) {
    let _ = writeln!(report, "{} {}", entry.kind(), entry.location());
    if let Some(symbol) = entry.symbol {
        let _ = writeln!(report, "{}", symbol.signature);
    } else {
        for s in entry.source.symbols.iter().filter(|s| !s.test) {
            let _ = writeln!(report, "{}:{} {}", entry.path, s.line, s.signature);
        }
    }
    for issue in index
        .issues
        .iter()
        .filter(|msg| msg.starts_with(entry.path))
    {
        let _ = writeln!(report, "! {issue}");
    }
    if let Some(binding) = &entry.source.binding {
        let summary = binding
            .detail
            .split_once("\nUsed by:")
            .map_or(binding.detail.as_str(), |(rule, _)| rule);
        let _ = writeln!(report, "Applied {} | {summary}", binding.name);
        if !binding.uses.is_empty() {
            let _ = writeln!(report, "Uses {}", binding.uses.join(" "));
        }
        for file in index.entries() {
            if let Some(caller) = &file.source.binding
                && caller.uses.contains(&binding.name)
            {
                let _ = writeln!(report, "Planned caller {}", caller.name);
            }
        }
    }
    if !recursive {
        let dependencies = index.dependencies(entry);
        if !dependencies.is_empty() {
            let _ = writeln!(report, "Possible dependencies: {}", dependencies.len());
            for dependency in &dependencies {
                let _ = writeln!(report, "- {} {}", dependency.name(), dependency.location());
            }
        }
    }
    let affected = index.affected(entry, recursive);
    let _ = writeln!(report, "Possible references by name: {}", affected.len());
    for (depth, caller) in affected {
        let _ = writeln!(
            report,
            "+{depth} {} {} {}",
            caller.kind(),
            caller.name(),
            caller.location()
        );
    }
}
