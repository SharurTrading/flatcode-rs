use super::snapshot::invalid;
use crate::application::transactions::Library;
use std::{fs, io, path::Path};

macro_rules! embedded {
    ($path:literal) => {
        include_str!(concat!("../../../examples/catalog/", $path))
    };
}

pub(super) fn source(pin: &str) -> io::Result<&'static str> {
    match pin {
        "backend.backoff@0.1.0" => Ok(embedded!("backend/backoff.rs")),
        "backend.batch_buffer@0.1.0" => Ok(embedded!("backend/batch_buffer.rs")),
        "backend.bounded_queue@0.1.0" => Ok(embedded!("backend/bounded_queue.rs")),
        "backend.circuit_breaker@0.1.0" => Ok(embedded!("backend/circuit_breaker.rs")),
        "backend.concurrency_limit@0.1.0" => Ok(embedded!("backend/concurrency_limit.rs")),
        "backend.debounce@0.1.0" => Ok(embedded!("backend/debounce.rs")),
        "backend.expiring_cache@0.1.0" => Ok(embedded!("backend/expiring_cache.rs")),
        "backend.expiry@0.1.0" => Ok(embedded!("backend/expiry.rs")),
        "backend.idempotency@0.1.0" => Ok(embedded!("backend/idempotency.rs")),
        "backend.keyed_throttle@0.1.0" => Ok(embedded!("backend/keyed_throttle.rs")),
        "backend.lru_cache@0.1.0" => Ok(embedded!("backend/lru_cache.rs")),
        "backend.progress@0.1.0" => Ok(embedded!("backend/progress.rs")),
        "backend.rate_limit@0.1.0" => Ok(embedded!("backend/rate_limit.rs")),
        "backend.retry_budget@0.1.0" => Ok(embedded!("backend/retry_budget.rs")),
        "backend.retry_plan@0.1.0" => Ok(embedded!("backend/retry_plan.rs")),
        "backend.revision_gate@0.1.0" => Ok(embedded!("backend/revision_gate.rs")),
        "backend.ring_buffer@0.1.0" => Ok(embedded!("backend/ring_buffer.rs")),
        "backend.throttle@0.1.0" => Ok(embedded!("backend/throttle.rs")),
        "backend.time_window@0.1.0" => Ok(embedded!("backend/time_window.rs")),
        "data.chunk_ranges@0.1.0" => Ok(embedded!("data/chunk_ranges.rs")),
        "data.equal_range@0.1.0" => Ok(embedded!("data/equal_range.rs")),
        "data.frequency_rank@0.1.0" => Ok(embedded!("data/frequency_rank.rs")),
        "data.group_by_key@0.1.0" => Ok(embedded!("data/group_by_key.rs")),
        "data.intersect_sorted@0.1.0" => Ok(embedded!("data/intersect_sorted.rs")),
        "data.latest_by_key@0.1.0" => Ok(embedded!("data/latest_by_key.rs")),
        "data.lower_bound@0.1.0" => Ok(embedded!("data/lower_bound.rs")),
        "data.merge_ranges@0.1.0" => Ok(embedded!("data/merge_ranges.rs")),
        "data.merge_sorted@0.1.0" => Ok(embedded!("data/merge_sorted.rs")),
        "data.page_count@0.1.0" => Ok(embedded!("data/page_count.rs")),
        "data.page_range@0.1.0" => Ok(embedded!("data/page_range.rs")),
        "data.partition_by@0.1.0" => Ok(embedded!("data/partition_by.rs")),
        "data.peak_window@0.1.0" => Ok(embedded!("data/peak_window.rs")),
        "data.prefix_range@0.1.0" => Ok(embedded!("data/prefix_range.rs")),
        "data.rolling_sums@0.1.0" => Ok(embedded!("data/rolling_sums.rs")),
        "data.run_lengths@0.1.0" => Ok(embedded!("data/run_lengths.rs")),
        "data.sliding_ranges@0.1.0" => Ok(embedded!("data/sliding_ranges.rs")),
        "data.stable_unique@0.1.0" => Ok(embedded!("data/stable_unique.rs")),
        "data.top_k@0.1.0" => Ok(embedded!("data/top_k.rs")),
        "data.top_k_by_group@0.1.0" => Ok(embedded!("data/top_k_by_group.rs")),
        "ui.egui.empty_state@0.1.0" => Ok(embedded!("egui/empty_state.rs")),
        "ui.egui.filter_tabs@0.1.0" => Ok(embedded!("egui/filter_tabs.rs")),
        "ui.egui.progress_track@0.1.0" => Ok(embedded!("egui/progress_track.rs")),
        "ui.egui.search_field@0.1.0" => Ok(embedded!("egui/search_field.rs")),
        "ui.egui.status_badge@0.1.0" => Ok(embedded!("egui/status_badge.rs")),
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
