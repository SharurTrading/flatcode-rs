use crate::application::catalog::{Boundary, Catalog, Item, Overflow, SearchRequest, SearchResult};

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
        "Local unpublished · checks not rerun".to_owned(),
        "Code directly from the imports and contracts below. Skip listings and source reads unless a detail is missing. Edit only assigned callers. Preserve types, signatures and policy. Test boundaries and errors. Lint all targets. Report gaps.".to_owned(),
    ];
    for item in selected {
        lines.push(format!("{} [{}]", item.pin, summary(item)));
        lines.push(item.evidence());
        lines.push(item.purpose.to_owned());
        lines.push(item.binding.to_owned());
        lines.push(item.interface.to_owned());
        lines.push(item.assumption.to_owned());
        lines.push(item.caller_example().unwrap_or(item.example).to_owned());
    }
    Ok(lines.join("\n"))
}

pub(super) const PARTS_SETUP: &str = r#"Merge into Cargo.toml
[dependencies]
app_components = { path = "parts" }
If nested, merge into parent [workspace]
exclude = ["parts"]"#;

fn module_name(item: &Item) -> &str {
    item.id()
        .rsplit_once('.')
        .map_or(item.id(), |(_, name)| name)
}

// A portable file nests its helpers. The library form has them as siblings.
pub(super) fn portable(item: &Item, text: &str) -> String {
    let module = module_name(item);
    text.replace(
        &format!("app_components::{module}::"),
        &format!("{module}::"),
    )
    .replace("app_components::", &format!("{module}::"))
}

pub(super) fn candidate(item: &Item) -> String {
    let module = module_name(item);
    let example = item
        .caller_example()
        .map_or_else(String::new, |code| format!("\n{}", portable(item, code)));
    format!(
        "Local unpublished [{}]\n{}\n{}\n{}\n{}\nflatcode get {} --out src/{module}.rs\npub mod {module};\n{}{example}",
        summary(item),
        item.evidence(),
        item.purpose,
        item.interface,
        portable(item, item.assumption),
        item.pin,
        portable(item, item.binding),
    )
}

pub(super) const GUIDE: &str = "flatcode get 'fast search' --out src/search.rs
One file with helpers and tests. Check assumptions. Test your rules. Run cargo test and cargo clippy. Search silently. Summarize once.";

pub(super) const EXTENDED_GUIDE: &str = "Local unpublished. Search and filter silently. Summarize once when the task is complete.
Use flatcode get 'dependency cycle detection' --out src/scheduling/cycles.rs with your own request and new path. For a full brief, use flatcode get - --out PATH.rs < brief.md. Retry with an ID if needed. Start with the printed API and assumptions. Read source for missing details. Wire the module into your layout.
For a shared local library use flatcode-dev add 'fast search'. Combine requests with --and.
Search by programming concept or exact type. Include the outcome (e.g. rerun changed tasks), even if you know a helper. Check the contract against caller types. Use Rust for basics.
  flatcode-dev --find - < brief.md
  flatcode-dev guide --find 'merge intervals' --find 'page boundaries'
  flatcode-dev search --modules --type Range intervals
  flatcode-dev find 'merge overlapping intervals'
  flatcode-dev brief data.merge_ranges@0.1.0
  flatcode-dev search --uses data.page_range
  flatcode-dev explore
Filters: --completion sync|async --boundary --overflow --proof
Check assumptions. Use preview for missing details. Use flatcode-dev prove only for modules with a specification.
  flatcode-dev assemble data.merge_ranges@0.1.0 ../components --with data.page_range@0.1.0
  flatcode-dev handoff ../components data.merge_ranges
For assemble, use Cargo path app_components. Keep parts unchanged. Edited copies need fresh checks.
Reuse caller types and signatures. Caller owns rules and names, e.g. merge_ranges as merge_shifts.
Reuse the module checks. Test decisions, boundaries and integration. Run cargo test and cargo clippy --all-targets -- -D warnings.";

pub(super) const TASK_GUIDE: &str = "Local unpublished. Search and filter silently. Reuse caller types and signatures.
flatcode get ID --out PATH.rs includes helpers and tests. Run cargo test and cargo clippy --all-targets -- -D warnings.";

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

pub(super) fn summary(item: &Item) -> String {
    let mut facts = vec![item.completion.as_str().to_owned()];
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
