use std::{collections::BTreeSet, fmt::Write as _, io};

use super::super::snapshot::invalid;
use super::render::{Project, record_module};
use crate::domain::blueprint::{Blueprint, Pattern, Workflow};

pub(super) fn render(project: &mut Project, plan: &Blueprint) -> io::Result<()> {
    let mut sources = BTreeSet::new();
    let mut ports = String::new();
    let mut adapters = String::new();
    let mut workflows = String::new();
    for (name, flow) in &plan.workflows {
        let source = &flow.source;
        let result = &flow.result;
        let record = flow.input(plan).map_err(invalid)?;
        if sources.insert(source) {
            let module = record_module(source);
            let _ = writeln!(ports, "mod {module};\npub use {module}::{source};");
            let _ = writeln!(adapters, "mod {module};\npub use {module}::Memory{source};");
            project.add(
                format!("src/ports/{module}.rs"),
                format!(
                    r"
/// One consistent snapshot for the complete workflow.
pub trait {source} {{
    fn records(&self) -> &[crate::domain::{record}];
}}
"
                ),
            );
            project.add(
                format!("src/adapters/{module}.rs"),
                format!(
                    r"
use crate::domain::{record};

#[derive(Debug, Default)]
pub struct Memory{source} {{
    pub records: Vec<{record}>,
}}

impl crate::ports::{source} for Memory{source} {{
    fn records(&self) -> &[{record}] {{
        &self.records
    }}
}}
"
                ),
            );
        }
        let _ = writeln!(
            workflows,
            "mod {name};\npub use {name}::{{{name}, {result}}};"
        );
        project.required.insert(format!(
            "workflows::{name}::tests::empty_source_produces_empty_service_results"
        ));
        project.add(
            format!("src/workflows/{name}.rs"),
            workflow(plan, name, flow, record)?,
        );
    }
    project.add("src/ports/mod.rs", ports);
    project.add("src/adapters/mod.rs", adapters);
    project.add("src/workflows/mod.rs", workflows);
    Ok(())
}

fn workflow(plan: &Blueprint, name: &str, flow: &Workflow, record: &str) -> io::Result<String> {
    let mut fields = String::new();
    let mut calls = String::new();
    let mut checks = String::new();
    let mut selections = String::new();
    let mut processing = String::new();
    let selectors: BTreeSet<_> = flow
        .outputs
        .iter()
        .filter_map(|name| plan.services.get(name)?.from.as_deref())
        .collect();
    for selector in &selectors {
        let _ = writeln!(
            selections,
            "let selected_{selector} = crate::services::{selector}(records);"
        );
    }
    let mut methods = String::new();
    for (module, total) in plan.scheduled_totals() {
        if total.schedule.workflow == name {
            methods.push_str(&super::total::method(
                plan,
                module,
                total,
                total.selection(plan).map_err(invalid)?,
            ));
        }
    }
    let mut borrows = false;
    for service in &flow.outputs {
        let pattern = plan
            .services
            .get(service)
            .ok_or_else(|| invalid("missing workflow service"))?
            .pattern;
        borrows |= pattern != Pattern::Schedule;
        let (ty, check) = field(pattern, record, service);
        let _ = writeln!(fields, "pub {service}: {ty},");
        let call = if let Some(from) = plan.services.get(service).and_then(|s| s.from.as_deref()) {
            let operation = if pattern == Pattern::Changes {
                format!("from_history(&selected_{from})")
            } else {
                format!("from_selected(selected_{from}.values().copied())")
            };
            let _ = writeln!(
                processing,
                "let output_{service} = crate::services::{service}::{operation};"
            );
            format!("output_{service}")
        } else if selectors.contains(service.as_str()) {
            format!("selected_{service}")
        } else {
            format!("crate::services::{service}(records)")
        };
        let _ = writeln!(calls, "{service}: {call},");
        let _ = writeln!(checks, "{check}");
    }
    let (generic, lifetime) = if borrows { ("<'a>", "<'_>") } else { ("", "") };
    let Workflow { source, result, .. } = flow;
    Ok(format!(
        r"
pub struct {result}{generic} {{
    {fields}
}}

/// Run all services over the same source snapshot.
pub fn {name}(source: &impl crate::ports::{source}) -> {result}{lifetime} {{
    let records = source.records();
    {selections}
    {processing}
    {result} {{ {calls} }}
}}

{methods}
#[cfg(test)]
mod tests {{
    #[test]
    fn empty_source_produces_empty_service_results() {{
        let source = crate::adapters::Memory{source}::default();
        let report = super::{name}(&source);
        {checks}
    }}
}}
"
    ))
}

fn field(pattern: Pattern, record: &str, service: &str) -> (String, String) {
    match pattern {
        Pattern::History => (
            format!("std::collections::BTreeMap<u64, Vec<&'a crate::domain::{record}>>"),
            format!("assert!(report.{service}.is_empty());")
        ),
        Pattern::Changes => (
            format!("Vec<(&'a crate::domain::{record}, &'a crate::domain::{record})>"),
            format!("assert!(report.{service}.is_empty());")
        ),
        Pattern::Lookup | Pattern::Latest => (
            format!("std::collections::BTreeMap<u64,&'a crate::domain::{record}>"),
            format!("assert!(report.{service}.is_empty());")
        ),
        Pattern::Consensus => (
            format!("(std::collections::BTreeMap<u64,&'a crate::domain::{record}>,std::collections::BTreeSet<u64>)"),
            format!("assert!(report.{service}.0.is_empty() && report.{service}.1.is_empty());")
        ),
        Pattern::Search => (
            format!("crate::search::SearchResults<'a, crate::domain::{record}>"),
            format!(r#"assert_eq!(report.{service}.page("", 0, std::num::NonZeroUsize::MIN).0,0);"#)
        ),
        Pattern::Schedule => (
            "Result<crate::patterns::partial_plan::PartialPlan<u64>,crate::patterns::partial_plan::PlanError<u64>>".into(),
            format!("assert!(report.{service}.is_ok_and(|plan|plan.waves.is_empty() && plan.blocked.is_empty()));")
        ),
    }
}
