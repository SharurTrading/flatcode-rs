use crate::application::catalog::{
    Boundary, Catalog, Completion, Item, Overflow, SearchRequest, SearchResult,
};

pub(super) fn map(structured: bool) -> String {
    let branches = Item::map();
    if structured {
        return serde_json::json!({"folders":branches.keys().collect::<Vec<_>>(), "children":branches}).to_string();
    }
    branches
        .into_iter()
        .map(|(area, children)| {
            format!(
                "{area} / {}",
                children.into_iter().collect::<Vec<_>>().join(" ")
            )
        })
        .collect::<Vec<_>>()
        .join("\n")
}

pub(super) fn handoff(
    build: &crate::application::transactions::Build,
    modules: &[String],
) -> Result<String, String> {
    let selected = crate::application::context::feature_modules(build, modules)?;
    let mut lines = vec![
        "Feature interfaces · local, unpublished · checks not rerun".to_owned(),
        "Edit only assigned caller files. Keep shared contracts and parts unchanged. Report mismatches to the architect. Test feature behavior and failures.".to_owned(),
    ];
    for item in selected {
        lines.push(format!("{} [{}]", item.pin, summary(item)));
        lines.push(item.binding.to_owned());
        lines.push(item.interface.to_owned());
        lines.push(item.assumption.to_owned());
        lines.push(item.example.to_owned());
    }
    Ok(lines.join("\n"))
}

pub(super) fn guide() -> String {
    let targets = Item::proof_targets().take(6).collect::<Vec<_>>().join(" ");

    format!("Build with Flatcode · local modules

{}

Proof targets include {targets}

Search and filter silently. Summarize once when the task is complete.

Search by programming concept. Split a large request into mechanisms, one per --find.
  flatcode guide --find 'merge intervals' --find 'page boundaries'
Check each interface and its assumptions. Reuse the parts that fit. Use plain Rust for simple operations.

Search for alternatives by concept or exact type. Use --type for interface mentions.
  flatcode search 'I need a fast search'
  flatcode search --modules --type Range intervals
  flatcode find 'merge overlapping intervals'
  flatcode brief data.merge_ranges@0.1.0

Read source with preview if needed. Before --with, check for a fitting composition.
  flatcode search --uses dependency_layers affected_consumers
  flatcode select data.rebuild_plan

Filter with --completion sync|async, --boundary, --overflow or --proof. Run flatcode prove with Verus for evidence.
Add app_components as a Cargo path dependency. Keep assembled files unchanged for replay.
  flatcode assemble data.merge_ranges@0.1.0 ../components --with data.page_range@0.1.0

For a team, the architect assembles once. Give each agent its files, acceptance cases and assigned interfaces.
  flatcode handoff ../components data.page_range

Assembly prints imports. Name them in the caller, e.g. use app_components::merge_ranges::merge_ranges as merge_shifts;
Keep inputs, units, business rules and outputs in the caller. Test decisions, boundaries and integration. Reuse the module checks instead of copying them. Edited copies need fresh checks. Run cargo test and cargo clippy. Fix failures or report them.",map(false))
}

pub(super) const TASK_GUIDE: &str = "Search and filter silently. Summarize once when the task is complete.
Local, unpublished. Check assumptions. Prefer a fitting composition. Use Rust for simple operations.
Choose only what fits. flatcode assemble ID parts [--with ID]... prints imports. Add app_components as a path dependency. For nested parts, add parts to the parent [workspace] exclude list.
Keep parts unchanged for replay. Reuse module checks. Write business rules and make app edits in the caller. Test boundaries, ties, errors and integration. Run cargo test and cargo clippy.";

pub(super) fn boundary(value: Boundary) -> &'static str {
    match value {
        Boundary::Exclusive => "exclusive",
        Boundary::Inclusive => "inclusive",
    }
}

pub(super) fn overflow(value: Overflow) -> &'static str {
    match value {
        Overflow::Reject => "reject",
        Overflow::Saturate => "saturate",
        Overflow::ReturnNone => "return_none",
    }
}

pub(super) fn completion(mode: Completion) -> &'static str {
    match mode {
        Completion::Synchronous => "sync",
        Completion::Asynchronous => "async",
    }
}

pub(super) fn summary(item: &Item) -> String {
    let mut facts = vec![completion(item.completion).to_owned()];
    if let Some(rule) = item.boundary {
        facts.push(format!("boundary={}", boundary(rule)));
    }
    if let Some(rule) = item.overflow {
        facts.push(format!("overflow={}", overflow(rule)));
    }
    if item.proof.is_some() {
        facts.push("proof available".into());
    }
    facts.join(" · ")
}

pub(super) fn suggestions(
    catalog: &Catalog,
    first: &SearchResult<'_>,
    request: &SearchRequest,
) -> Vec<&'static Item> {
    catalog
        .related(first, request)
        .iter()
        .filter_map(|hit| Item::lookup(&hit.package.pin.to_string()))
        .collect()
}

pub(super) fn append_related(brief: &mut String, related: &[&Item]) {
    for item in related {
        let suggestion = format!(
            "\nRelated (optional) {} [{}] · {} · {}",
            item.pin,
            summary(item),
            item.interface,
            item.assumption
        );
        brief.push_str(&suggestion);
    }
}
