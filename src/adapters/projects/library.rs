use super::snapshot::invalid;
use crate::application::transactions::Library;
use std::{fs, io, path::Path};

pub(super) fn source(pin: &str) -> io::Result<&'static str> {
    match pin {
        "data.rolling_sums@0.1.0" => Ok(include_str!(
            "../../../examples/catalog/data/rolling_sums.rs"
        )),
        "data.page_count@0.1.0" => Ok(include_str!("../../../examples/catalog/data/page_count.rs")),
        "data.page_range@0.1.0" => Ok(include_str!("../../../examples/catalog/data/page_range.rs")),
        "data.lower_bound@0.1.0" => Ok(include_str!(
            "../../../examples/catalog/data/lower_bound.rs"
        )),
        "data.equal_range@0.1.0" => Ok(include_str!(
            "../../../examples/catalog/data/equal_range.rs"
        )),
        "data.prefix_range@0.1.0" => Ok(include_str!(
            "../../../examples/catalog/data/prefix_range.rs"
        )),
        "data.stable_unique@0.1.0" => Ok(include_str!(
            "../../../examples/catalog/data/stable_unique.rs"
        )),
        "data.group_by_key@0.1.0" => Ok(include_str!(
            "../../../examples/catalog/data/group_by_key.rs"
        )),
        "data.top_k@0.1.0" => Ok(include_str!("../../../examples/catalog/data/top_k.rs")),
        "backend.backoff@0.1.0" => Ok(include_str!("../../../examples/catalog/backend/backoff.rs")),
        "backend.retry_budget@0.1.0" => Ok(include_str!(
            "../../../examples/catalog/backend/retry_budget.rs"
        )),
        "backend.rate_limit@0.1.0" => Ok(include_str!(
            "../../../examples/catalog/backend/rate_limit.rs"
        )),
        "backend.debounce@0.1.0" => Ok(include_str!(
            "../../../examples/catalog/backend/debounce.rs"
        )),
        "backend.expiry@0.1.0" => Ok(include_str!("../../../examples/catalog/backend/expiry.rs")),
        "backend.revision_gate@0.1.0" => Ok(include_str!(
            "../../../examples/catalog/backend/revision_gate.rs"
        )),
        "backend.progress@0.1.0" => Ok(include_str!(
            "../../../examples/catalog/backend/progress.rs"
        )),
        "backend.idempotency@0.1.0" => Ok(include_str!(
            "../../../examples/catalog/backend/idempotency.rs"
        )),
        "ui.egui.search_field@0.1.0" => Ok(include_str!(
            "../../../examples/catalog/egui/search_field.rs"
        )),
        "ui.egui.empty_state@0.1.0" => Ok(include_str!(
            "../../../examples/catalog/egui/empty_state.rs"
        )),
        "ui.egui.status_badge@0.1.0" => Ok(include_str!(
            "../../../examples/catalog/egui/status_badge.rs"
        )),
        "ui.egui.progress_track@0.1.0" => Ok(include_str!(
            "../../../examples/catalog/egui/progress_track.rs"
        )),
        "ui.egui.filter_tabs@0.1.0" => Ok(include_str!(
            "../../../examples/catalog/egui/filter_tabs.rs"
        )),
        "data.merge_sorted@0.1.0" => Ok(include_str!(
            "../../../examples/catalog/data/merge_sorted.rs"
        )),
        "data.intersect_sorted@0.1.0" => Ok(include_str!(
            "../../../examples/catalog/data/intersect_sorted.rs"
        )),
        "data.partition_by@0.1.0" => Ok(include_str!(
            "../../../examples/catalog/data/partition_by.rs"
        )),
        "data.run_lengths@0.1.0" => Ok(include_str!(
            "../../../examples/catalog/data/run_lengths.rs"
        )),
        "data.chunk_ranges@0.1.0" => Ok(include_str!(
            "../../../examples/catalog/data/chunk_ranges.rs"
        )),
        "data.sliding_ranges@0.1.0" => Ok(include_str!(
            "../../../examples/catalog/data/sliding_ranges.rs"
        )),
        "backend.time_window@0.1.0" => Ok(include_str!(
            "../../../examples/catalog/backend/time_window.rs"
        )),
        "backend.bounded_queue@0.1.0" => Ok(include_str!(
            "../../../examples/catalog/backend/bounded_queue.rs"
        )),
        "backend.ring_buffer@0.1.0" => Ok(include_str!(
            "../../../examples/catalog/backend/ring_buffer.rs"
        )),
        "backend.lru_cache@0.1.0" => Ok(include_str!(
            "../../../examples/catalog/backend/lru_cache.rs"
        )),
        "backend.concurrency_limit@0.1.0" => Ok(include_str!(
            "../../../examples/catalog/backend/concurrency_limit.rs"
        )),
        "backend.circuit_breaker@0.1.0" => Ok(include_str!(
            "../../../examples/catalog/backend/circuit_breaker.rs"
        )),
        "backend.throttle@0.1.0" => Ok(include_str!(
            "../../../examples/catalog/backend/throttle.rs"
        )),
        _ => Err(invalid(format!("no local source for {pin}"))),
    }
}

fn module(pin: &str) -> io::Result<&str> {
    let (id, _) = pin
        .split_once('@')
        .ok_or_else(|| invalid("missing version"))?;
    id.rsplit_once('.')
        .map(|(_, name)| name)
        .ok_or_else(|| invalid("missing module name"))
}

pub(super) fn materialize(src: &Path, library: &Library) -> io::Result<String> {
    let mut modules = Vec::new();
    let mut ui = false;
    for pin in library.pins() {
        let name = module(pin)?;
        let implementation = source(pin)?;
        if modules.contains(&name) {
            return Err(invalid("duplicate output module"));
        }
        fs::write(src.join(format!("{name}.rs")), implementation)?;
        modules.push(name);
        ui |= pin.starts_with("ui.egui.");
    }
    modules.sort_unstable();
    let declarations = modules
        .iter()
        .map(|name| format!("pub mod {name};"))
        .collect::<Vec<_>>()
        .join("\n");
    fs::write(
        src.join("lib.rs"),
        format!("//! Application components.\n\n{declarations}\n"),
    )?;
    let deps = if ui { super::files::UI_DEPENDENCY } else { "" };
    Ok(format!(
        r#"[package]
name = "app_components"
version = "0.1.0"
edition = "2024"

[workspace]

[dependencies]
{deps}
"#
    ))
}

pub(super) fn contract_case(check: &str) -> io::Result<String> {
    let pin = check
        .strip_suffix(".contract")
        .ok_or_else(|| invalid("unsupported component check"))?;
    source(pin)?;
    Ok(format!("{}::tests::contract", module(pin)?))
}
