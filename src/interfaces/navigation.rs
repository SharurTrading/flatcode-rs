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

pub(super) fn guide() -> String {
    let targets = Item::proof_targets().take(6).collect::<Vec<_>>().join(" ");

    format!("Build with Flatcode · local modules

{}

Proof targets include {targets}

Search and filter silently. Summarize once when the task is complete.

Use plain Rust for simple operations. Search by programming concept with flatcode find, browse a folder with flatcode explore or look up a known ID directly. Check assumptions and prefer a matching composition. Related suggestions are optional.

  flatcode find 'merge overlapping intervals'
  flatcode explore backend/scheduling
  flatcode select data.merge_ranges 'merge intervals and find gaps'
  flatcode catalog --modules --architectures
  flatcode catalog --proof

Filter by --completion sync|async, --boundary inclusive|exclusive or --overflow reject|saturate|return_none. --proof means a check is available. Run flatcode prove with Verus on PATH.

Compare via flatcode search --modules or flatcode brief data.merge_ranges@0.1.0. Use preview for editable Rust and tests. For reuse, add app_components as a Cargo path dependency. Keep the assembled files unchanged for replay.
  flatcode assemble data.merge_ranges@0.1.0 ../components --with data.page_range@0.1.0

Assembly prints imports. Name them in the caller, e.g. use app_components::merge_ranges::merge_ranges as merge_shifts;
Keep inputs, unit conversions, business rules and outputs in your app. Edited copies need fresh checks. Test a business case and a boundary. Run cargo test and cargo clippy. Fix failures or report them.",map(false))
}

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
