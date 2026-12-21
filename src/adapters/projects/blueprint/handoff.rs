//! Read-only views of the resolved design, including implicit policies and expanded features.

use super::{guide, render};
use crate::{
    adapters::projects::{library, snapshot::invalid},
    application::blueprint::ResolvedBlueprint,
    domain::blueprint::Blueprint,
};
use std::{collections::BTreeMap, fmt::Write as _, io};

fn select(
    command: &str,
    mut entries: BTreeMap<String, String>,
    name: Option<&str>,
) -> io::Result<String> {
    let Some(name) = name else {
        return Ok(entries
            .keys()
            .map(String::as_str)
            .collect::<Vec<_>>()
            .join("\n"));
    };
    if let Some(detail) = entries.remove(name) {
        return Ok(detail);
    }
    let mut matching = entries
        .into_iter()
        .filter(|(key, _)| key.rsplit_once('.').is_some_and(|(_, short)| short == name));
    let Some((first, detail)) = matching.next() else {
        return Err(invalid(format!(
            "unknown name {name:?}, list names with flatcode {command}"
        )));
    };
    if let Some((second, _)) = matching.next() {
        return Err(invalid(format!(
            "ambiguous name {name:?}, use {first} or {second}"
        )));
    }
    Ok(detail)
}

fn fields(plan: &Blueprint, record: &str) -> String {
    plan.records[record]
        .iter()
        .map(|(name, ty)| format!("{name}: {}", render::field_type(*ty)))
        .collect::<Vec<_>>()
        .join(", ")
}

pub(super) fn task(plan: &Blueprint, name: Option<&str>) -> io::Result<String> {
    render::validate_names(plan)?;
    let mut entries = BTreeMap::new();
    entries.insert(
        "module.main".into(),
        "src/main.rs | Wire the application entry point.".into(),
    );
    for (module, contract) in &plan.contracts {
        let mut detail = String::new();
        guide::assignment(&mut detail, module, contract);
        entries.insert(format!("module.{module}"), detail.trim_start().to_owned());
    }
    for (caller, service) in &plan.services {
        let Some(policy) = &service.policy else {
            continue;
        };
        let detail = entries.entry(format!("policy.{policy}")).or_insert_with(|| {
            let record = &service.record;
            let intent = plan.policies.get(policy).map_or(
                "Ask the architect for the eligibility rule before implementing.",
                |rule| rule.intent.as_str()
            );
            format!(
                "src/policies/{policy}.rs | {intent}\nuse crate::domain::{record};\npub fn {policy}(record: &{record}) -> bool\n{record} {{ {} }}\nUsed by:",
                fields(plan, record)
            )
        });
        let _ = write!(detail, " {caller}");
    }
    select("task", entries, name)
}

pub(super) fn show(resolved: &ResolvedBlueprint, name: Option<&str>) -> io::Result<String> {
    let plan = resolved.design();
    render::validate_names(plan)?;
    let package = &plan.project;
    let mut entries = BTreeMap::new();
    for record in plan.records.keys() {
        entries.insert(
            format!("record.{record}"),
            format!(
                "use {package}::domain::{record};\n{record} {{ {} }}",
                fields(plan, record)
            ),
        );
    }
    for (workflow, flow) in &plan.workflows {
        let mut detail = format!(
            "use {package}::domain::{};",
            flow.input(plan).map_err(invalid)?
        );
        guide::workflow_call(&mut detail, plan, workflow, flow);
        entries.insert(format!("workflow.{workflow}"), detail);
    }
    for (service, definition) in &plan.services {
        let mut detail = format!(
            "{package}::services::{service}(&[{}]) | ",
            definition.record
        );
        guide::service_details(&mut detail, definition);
        entries.insert(format!("service.{service}"), detail);
    }
    for (factory, queue) in &plan.factories {
        entries.insert(format!("factory.{factory}"), format!(
            "{package}::factories::{factory}() -> Result<BoundedQueue<{}>, ZeroCapacity> | capacity {}",
            queue.record, queue.capacity
        ));
    }
    let namespace = format!("{package}::patterns::");
    for item in resolved.library().roots() {
        let module = library::module(item.pin)?;
        let detail = format!("{}\n{}\n{}", item.binding, item.interface, item.assumption);
        entries.insert(
            format!("pattern.{module}"),
            detail.replace("app_components::", &namespace),
        );
    }
    select("show", entries, name)
}
