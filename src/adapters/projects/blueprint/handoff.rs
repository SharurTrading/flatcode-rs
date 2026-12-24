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
    entries: &BTreeMap<String, String>,
    name: Option<&str>,
) -> io::Result<String> {
    crate::application::navigation::select_binding(
        command,
        entries.iter().map(|(k, v)| (k.as_str(), v.as_str())),
        name,
    )
    .map_err(invalid)
}

fn fields(plan: &Blueprint, record: &str) -> String {
    plan.records[record]
        .iter()
        .map(|(name, ty)| format!("{name}: {}", render::field_type(*ty)))
        .collect::<Vec<_>>()
        .join(", ")
}

pub(super) fn task(plan: &Blueprint, name: Option<&str>) -> io::Result<String> {
    select("task", &assignments(plan)?, name)
}

pub(super) fn assignments(plan: &Blueprint) -> io::Result<BTreeMap<String, String>> {
    render::validate_names(plan)?;
    let mut entries = BTreeMap::new();
    super::commands::tasks(plan, &mut entries);
    if plan.console.is_none() && !super::guide::library(plan) {
        entries.insert(
            "module.main".into(),
            "src/main.rs | Wire the application entry point.".into(),
        );
    }
    for (name, rule) in &plan.modules {
        let mut detail = format!(
            "src/{name}.rs | {}\n{}\n{} {{ {} }}",
            rule.responsibility,
            super::assignments::signature(name, rule),
            rule.input,
            fields(plan, &rule.input)
        );
        if let Some(charge) = &rule.charge {
            let _ = write!(
                detail,
                "\nCharge {} * {}. Add {} once for positive {}. Saturate at u64::MAX.",
                charge.quantity,
                charge.unit_price,
                charge.fee.unwrap_or_default(),
                charge.quantity
            );
            if let Some(flag) = &charge.waive_if {
                let _ = write!(detail, " Waive only the fee when {flag} is true.");
            }
        }
        for dependency in &rule.uses {
            let call = if let Some(peer) = dependency.strip_prefix("module.") {
                super::assignments::binding("crate", peer, &plan.modules[peer])
            } else if let Some(service) = dependency.strip_prefix("service.") {
                guide::service_call("crate", service, &plan.services[service])
            } else {
                return Err(invalid("unknown module dependency"));
            };
            let _ = write!(detail, "\nUse {call}");
        }
        for (case, example) in &rule.examples {
            let _ = write!(
                detail,
                "\n{case}: {} -> {}",
                serde_json::to_string(&example.given)?,
                serde_json::to_string(&example.expected)?
            );
        }
        let _ = write!(
            detail,
            "\nImplement the body only. Test the real function with cargo test --test flatcode_modules rule_{name}::"
        );
        entries.insert(format!("module.{name}"), detail);
    }
    for (module, contract) in &plan.contracts {
        let mut detail = String::new();
        guide::assignment(&mut detail, module, contract);
        entries.insert(format!("module.{module}"), detail.trim_start().to_owned());
    }
    for module in &plan.exports {
        if plan.console.as_ref() == Some(module) {
            if !plan.tables.is_empty() {
                continue;
            }
            if !plan.commands.is_empty() || !plan.queries.is_empty() {
                entries.insert(format!("module.{module}"),format!("src/{module}.rs | Define shared Session state. Preserve crate::commands::dispatch(self, line) and its Read(String) and Write(bool) replies. Keep storage in the application."));
                continue;
            }
            entries.insert(format!("module.{module}"),format!("src/{module}.rs | Implement Session::open() -> std::io::Result<Self> and execute(&mut self, line: &str) -> std::io::Result<String>. Return one reply per line. The driver owns stdin and stdout."));
            continue;
        }
        let task = entries
            .entry(format!("module.{module}"))
            .or_insert_with(|| format!("src/{module}.rs"));
        let _ = write!(
            task,
            " | Exported by src/lib.rs. Implement in src/{module}.rs. {}",
            guide::TEST_GUIDANCE
        );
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
    Ok(entries)
}

pub(super) fn show(resolved: &ResolvedBlueprint, name: Option<&str>) -> io::Result<String> {
    let bindings = calls(resolved)?;
    if let Some(workflow) = name.and_then(|key| key.strip_prefix("handoff.")) {
        return handoff(resolved.design(), workflow, &bindings);
    }
    // Keep advisory results out of the persisted binding digests.
    let mut view = bindings;
    for item in resolved.roots() {
        let key = format!("pattern.{}", library::module(item.pin)?);
        if let Some(detail) = view.get_mut(&key) {
            let _ = write!(detail, "\n{}", item.evidence());
        }
    }
    select("show", &view, name)
}

pub(super) fn calls(resolved: &ResolvedBlueprint) -> io::Result<BTreeMap<String, String>> {
    let plan = resolved.design();
    render::validate_names(plan)?;
    let package = &plan.project;
    let mut entries = BTreeMap::new();
    for (name, rule) in &plan.modules {
        entries.insert(
            format!("module.{name}"),
            super::assignments::binding(package, name, rule),
        );
    }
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
        entries.insert(
            format!("service.{service}"),
            guide::service_call(package, service, definition),
        );
    }
    for (factory, queue) in &plan.factories {
        entries.insert(format!("factory.{factory}"), format!(
            "{package}::factories::{factory}() -> Result<BoundedQueue<{}>, ZeroCapacity> | capacity {}",
            queue.record, queue.capacity
        ));
    }
    let namespace = format!("{package}::patterns::");
    for item in resolved.roots() {
        let module = library::module(item.pin)?;
        let detail = format!("{}\n{}\n{}", item.binding, item.interface, item.assumption);
        entries.insert(
            format!("pattern.{module}"),
            detail.replace("app_components::", &namespace),
        );
    }
    Ok(entries)
}

// Keep the trusted design separate from application files. Digests identify the applied bindings.
fn handoff(
    plan: &Blueprint,
    name: &str,
    bindings: &BTreeMap<String, String>,
) -> io::Result<String> {
    use crate::domain::blueprint::Pattern;
    use serde_json::json;
    let flow = plan
        .workflows
        .get(name)
        .ok_or_else(|| invalid("unknown workflow"))?;
    let record = flow.input(plan).map_err(invalid)?;
    let fields: BTreeMap<_, _> = plan.records[record]
        .iter()
        .map(|(field, kind)| (field, render::field_type(*kind)))
        .collect();
    let mut outputs = Vec::new();
    let mut borrowed = false;
    for output in &flow.outputs {
        let service = &plan.services[output];
        let mut description = String::new();
        guide::service_details(&mut description, service);
        borrowed |= service.pattern != Pattern::Schedule;
        outputs.push(json!({
            "name":output, "description":description,
            "consensus":service.pattern == Pattern::Consensus,
            "borrowed_map":matches!(service.pattern, Pattern::Lookup|Pattern::Latest|Pattern::Consensus),
            "key":service.key, "revision":service.revision,
        }));
    }
    let rates: BTreeMap<_, _> = plan
        .contracts
        .iter()
        .filter_map(|(module, contract)| {
            contract
                .grouped_rates
                .as_ref()
                .filter(|rule| rule.workflow == name)
                .map(|rule| (module, rule))
        })
        .collect();
    let mut hashes = BTreeMap::new();
    for binding in [format!("workflow.{name}"), format!("record.{record}")] {
        let detail = bindings
            .get(&binding)
            .ok_or_else(|| invalid("missing handoff binding"))?;
        hashes.insert(binding, super::sync::digest(detail.as_bytes()));
    }
    Ok(json!({
        "project":plan.project,"record":record,"fields":fields,"source":flow.source,
        "result":flow.result,"borrowed":borrowed,"outputs":outputs,"grouped_rates":rates,
        "bindings":hashes,
    })
    .to_string())
}
