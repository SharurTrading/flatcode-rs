//! Describe bindings at the call site so an author can work from the blueprint alone.

use crate::domain::blueprint::{Blueprint, Pattern};
use std::fmt::Write as _;

/// A plan that only exports modules, with nothing for a program to wire.
pub(super) fn library(plan: &Blueprint) -> bool {
    !plan.exports.is_empty()
        && plan.console.is_none()
        && plan
            .contracts
            .keys()
            .all(|module| plan.exports.contains(module))
        && plan.services.is_empty()
        && plan.factories.is_empty()
        && plan.workflows.is_empty()
}

pub(super) fn crate_docs(plan: &Blueprint) -> String {
    let mut guide = String::new();
    append(&mut guide, plan);
    if guide.is_empty() {
        return guide;
    }
    let mut docs = String::from("//! # Workflow bindings\n//!\n//! ```text\n");
    for line in guide.trim().lines() {
        let _ = writeln!(docs, "//! {line}");
    }
    docs.push_str("//! ```\n");
    docs
}

pub(super) const TEST_GUIDANCE: &str = "Cross each rule branch with its thresholds and near misses. Check below, at and above each boundary, including an ordinary value beyond a cap. Assert an outcome that changes if the rule is wrong.";

pub(super) fn append(report: &mut String, plan: &Blueprint) {
    if !plan.tables.is_empty() {
        report.push_str("\nImplement command and query bodies only. The generated session publishes staged changes on Some(()) and discards them on None.");
    } else if let Some(module) = &plan.console {
        let _ = write!(
            report,
            "\nThe generated console calls {module}::Session. Implement src/{module}.rs only for command handling."
        );
    }
    for name in &plan.module_order {
        let _ = write!(
            report,
            "\nImplement src/{name}.rs (task module.{name}). Run cargo test --test flatcode_modules rule_{name}::"
        );
    }
    for module in &plan.exports {
        if !plan.tables.is_empty() && plan.console.as_ref() == Some(module) {
            continue;
        }
        let _ = write!(
            report,
            "\nPublic module {module} is registered. Edit src/{module}.rs and leave src/lib.rs unchanged."
        );
    }
    if !plan.exports.is_empty() {
        let _ = write!(report, "\n{TEST_GUIDANCE}");
    }
    if plan.workflows.is_empty() && !plan.services.is_empty() {
        for (name, service) in &plan.services {
            let _ = write!(report, "\n{}", service_call(&plan.project, name, service));
        }
        if let Some((name, _)) = plan.services.iter().find(|(_, service)| {
            matches!(
                service.pattern,
                Pattern::Lookup
                    | Pattern::Latest
                    | Pattern::Consensus
                    | Pattern::History
                    | Pattern::Changes
            )
        }) {
            let _ = write!(
                report,
                "\nKeep input records alive. In tests own the rows locally: let rows = [first, second]; let selected = {}::services::{name}(&rows); Test the real selection and your rule together. Never leak fixtures or return references to local data.",
                plan.project
            );
        }
    }
    if plan.workflows.is_empty() && plan.policies.is_empty() && plan.contracts.is_empty() {
        return;
    }
    let package = &plan.project;
    if !plan.records.is_empty() {
        let wiring = if plan.exports.is_empty() && plan.modules.is_empty() {
            format!(
                "Use {package}::domain for records. Wire src/main.rs. Put calculations in a named sibling module."
            )
        } else {
            format!(
                "Use crate::domain inside exported modules and {package}::domain in src/main.rs."
            )
        };
        let _ = write!(report, "\n{wiring}");
    }
    for (name, workflow) in &plan.workflows {
        workflow_call(report, plan, name, workflow);
    }
    contracts(report, plan);
    for (name, policy) in &plan.policies {
        let _ = write!(
            report,
            "\nsrc/policies/{name}.rs (&{}) -> bool | {}",
            policy.input, policy.intent
        );
    }
    if plan.services.values().any(|s| s.pattern == Pattern::Search) {
        report.push_str("\nSearch borrows the snapshot. Whole Unicode alphanumeric words lowercased, any match, distinct terms then frequency then ID. Blank browses by ID. Pages start at 0.");
    }
    if plan
        .services
        .values()
        .any(|s| s.pattern == Pattern::Schedule)
    {
        report.push_str("\nWaves are earliest first. On success plan.blocked lists all reachable missing or excluded IDs and cycle members.\nErr means the remaining graph still has missing inputs or cycles after filtering.");
    }
    report.push_str("\nTest your rules and integration separately.");
    if !plan.services.is_empty() || !plan.factories.is_empty() || !plan.workflows.is_empty() {
        report.push_str(" See tests/blueprint.rs for binding checks.");
    }
}

pub(super) fn impact(report: &mut String, plan: &Blueprint, changes: &super::sync::Report) {
    use crate::application::blueprint::{QUEUE, depends_on_change, pattern_id};
    use std::collections::BTreeSet;

    if changes.initial || changes.changed.is_empty() {
        return;
    }
    let touched =
        |group: &str, name: &str| changes.changed.contains(&format!("src/{group}/{name}.rs"));
    let shared = ["Cargo.lock", "Cargo.toml", "rust-toolchain.toml"]
        .iter()
        .any(|path| changes.changed.contains(*path));
    let helper_changed = |pin: &str| {
        let Ok(module) = super::super::library::module(pin) else {
            return true;
        };
        touched("patterns", module) || changes.changed.contains(&format!("proofs/{module}.verus"))
    };
    let mut roots = std::collections::BTreeMap::new();
    for (name, factory) in &plan.factories {
        if shared
            || touched("factories", name)
            || touched("domain", &super::render::record_module(&factory.record))
            || depends_on_change(QUEUE, helper_changed)
        {
            let _ = write!(report, "\nRecheck factory {name}.");
        }
    }
    let mut affected = BTreeSet::new();
    let mut policies = BTreeSet::new();
    for (name, service) in &plan.services {
        let id = pattern_id(service.pattern);
        if shared
            || *roots
                .entry(id)
                .or_insert_with(|| depends_on_change(id, helper_changed))
            || (service.pattern == Pattern::Search && changes.changed.contains("src/search.rs"))
            || touched("services", name)
            || touched("domain", &super::render::record_module(&service.record))
        {
            affected.insert(name);
        }
    }
    for (name, service) in &plan.services {
        if service
            .from
            .as_ref()
            .is_some_and(|input| affected.contains(input))
        {
            affected.insert(name);
        }
        if affected.contains(name)
            && let Some(policy) = &service.policy
        {
            policies.insert(policy.as_str());
        }
    }
    if !affected.is_empty() {
        let names = affected
            .iter()
            .map(|name| name.as_str())
            .collect::<Vec<_>>();
        let _ = write!(
            report,
            "\nRecheck service bindings for {}.",
            names.join(", ")
        );
    }
    let mut review = Vec::new();
    for (name, flow) in &plan.workflows {
        let port = super::render::record_module(&flow.source);
        if shared
            || touched("ports", &port)
            || touched("adapters", &port)
            || touched("workflows", name)
            || flow.outputs.iter().any(|output| affected.contains(output))
        {
            review.push(name.as_str());
        }
    }
    workflow_impact(report, plan, changes, &review);
    if !policies.is_empty() {
        let _ = write!(
            report,
            "\nReview application policies {}.",
            policies.into_iter().collect::<Vec<_>>().join(", ")
        );
    }
}

fn workflow_impact(
    report: &mut String,
    plan: &Blueprint,
    changes: &super::sync::Report,
    review: &[&str],
) {
    if !review.is_empty() {
        let _ = write!(
            report,
            "\nRecheck workflow acceptance for {}.",
            review.join(", ")
        );
    }
    for (module, total) in plan.scheduled_totals() {
        if review.contains(&total.schedule.workflow.as_str())
            || review.contains(&total.consensus.workflow.as_str())
            || changes.changed.contains("src/scheduled_total.rs")
        {
            let _ = write!(
                report,
                "\nRecheck {module} with scheduled records and accepted matches."
            );
        }
    }
}

fn contracts(report: &mut String, plan: &Blueprint) {
    for (module, contract) in &plan.contracts {
        assignment(report, module, contract);
    }
}

// Keep example text inside the rustdoc code fence.
fn display_value(value: &crate::domain::contracts::Value) -> String {
    serde_json::json!(value)
        .to_string()
        .replace('`', "\\u0060")
        .replace('~', "\\u007e")
}

pub(super) fn workflow_call(
    report: &mut String,
    plan: &Blueprint,
    name: &str,
    workflow: &crate::domain::blueprint::Workflow,
) {
    let package = &plan.project;
    let source = &workflow.source;
    let result = &workflow.result;
    let Some(first) = workflow.outputs.first() else {
        return;
    };
    let record = &plan.services[first].record;
    let _ = write!(
        report,
        "\nrecords: Vec<{record}>\nlet source = {package}::adapters::Memory{source} {{ records }};\nlet result = {package}::workflows::{name}(&source); // {result}"
    );
    for (module, total) in plan.scheduled_totals() {
        if total.schedule.workflow == name {
            let offers = &total.consensus.workflow;
            let review = if offers == name {
                "result"
            } else {
                let feed = &plan.workflows[offers].source;
                let record = &plan.services[&total.consensus.service].record;
                let _ = write!(
                    report,
                    "\n  offers: Vec<{record}>\n  let offer_source = {package}::adapters::Memory{feed} {{ records: offers }};\n  let review = {package}::workflows::{offers}(&offer_source);"
                );
                "review"
            };
            let rule = &total.rule;
            let _ = write!(
                report,
                "\n  let amounts = result.{module}(&{review}, {module}::{rule}).map_err(|error| format!(\"{{error:?}}\"))?; // amounts.total, amounts.missing"
            );
        }
    }
    for field in &workflow.outputs {
        let service = &plan.services[field];
        if service.pattern == Pattern::Search {
            let _ = write!(
                report,
                "\n  let (total, ids) = result.{field}.page(query, page, size); // query: &str, page: usize, size: NonZeroUsize\n  result.{field}.get(id) -> Option<&{}>",
                service.record
            );
            details(report, service);
            continue;
        }
        let _ = write!(report, "\n  result.{field} ");
        service_details(report, service);
        match service.pattern {
            Pattern::Schedule => {
                let _ = write!(
                    report,
                    "\n  let plan = result.{field}.as_ref().map_err(|error| format!(\"{{error:?}}\"))?; // plan.waves, plan.blocked"
                );
            }
            Pattern::Consensus => {
                let _ = write!(
                    report,
                    "\n  let (agreed, disputed) = &result.{field};\n  let rows: Vec<&{}> = agreed.values().copied().collect();",
                    service.record
                );
            }
            _ => {}
        }
    }
}

pub(super) fn service_call(
    package: &str,
    name: &str,
    service: &crate::domain::blueprint::Service,
) -> String {
    let mut call = format!("{package}::services::{name}(&[{}]) | ", service.record);
    service_details(&mut call, service);
    call
}

pub(super) fn service_details(report: &mut String, service: &crate::domain::blueprint::Service) {
    let shape = match service.pattern {
        Pattern::Lookup => "BTreeMap<u64, &Record>, first row per ID",
        Pattern::History => "BTreeMap<u64, Vec<&Record>>, oldest first, first tie",
        Pattern::Changes => "Vec<(&Record, &Record)>, consecutive revisions per ID",
        Pattern::Latest => "BTreeMap<u64, &Record>, highest revision, first tie",
        Pattern::Consensus => {
            "(BTreeMap<u64, &Record>, BTreeSet<u64>) winners and disputed IDs, no fallback. Reuse the winners across views"
        }
        Pattern::Search => {
            "page(&str, usize, NonZeroUsize) -> (total, Vec<u64>), .get(id) -> Option<&Record>"
        }
        Pattern::Schedule => {
            "Result<PartialPlan, PlanError>, .waves Vec<Vec<u64>>, .blocked BTreeMap<u64, BTreeSet<u64>>"
        }
    };
    report.push_str(&shape.replace("Record", &service.record));
    details(report, service);
}

fn details(report: &mut String, service: &crate::domain::blueprint::Service) {
    if let Some(from) = &service.from {
        let _ = write!(report, " | from {from}");
    } else {
        let _ = write!(report, " | key {}", service.key);
    }
    if let Some(revision) = &service.revision {
        let _ = write!(report, " | revision {revision}");
    }
    if !service.agree.is_empty() {
        let _ = write!(report, " | agree {}", service.agree.join(", "));
    }
    if let Some(requires) = &service.requires {
        let _ = write!(report, " | requires {requires}");
    }
    if !service.text.is_empty() {
        let _ = write!(report, " | text {}", service.text.join(", "));
    }
    if let Some(policy) = &service.policy {
        let _ = write!(
            report,
            " | edit src/policies/{policy}.rs (&{}) -> bool",
            service.record
        );
    }
}

pub(super) fn assignment(
    report: &mut String,
    module: &str,
    contract: &crate::domain::contracts::Contract,
) {
    let _ = write!(report, "\nsrc/{module}.rs | {}", contract.responsibility);
    if let Some(total) = &contract.scheduled_total {
        let signature = super::total::signature(total);
        let _ = write!(
            report,
            "\n{signature}\nCalculate one item only. The workflow selects scheduled records, matches accepted offers and sums the amounts.\nWhole-application checks (the reviewer runs these separately)"
        );
    }
    for (name, check) in &contract.checks {
        let _ = write!(
            report,
            "\n  {} {name} | {}",
            check.kind.label(),
            check.ensures
        );
        if let (Some(input), Some(expected)) = (&check.given, &check.expected) {
            let _ = write!(
                report,
                " | {} -> {}",
                display_value(input),
                display_value(expected)
            );
        }
    }
}
