//! Compile every development component with the repository's lint profile.
#[path = "../catalog/rust/data/intervals/availability/availability.rs"]
pub mod availability;
#[path = "../catalog/rust/data/intervals/availability/available_slots.rs"]
pub mod available_slots;
#[path = "../catalog/rust/backend/control/retries/backoff.rs"]
pub mod backoff;
#[path = "../catalog/rust/backend/buffering/queues/batch_buffer.rs"]
pub mod batch_buffer;
#[path = "../catalog/rust/backend/buffering/queues/bounded_queue.rs"]
pub mod bounded_queue;
#[path = "../catalog/rust/data/windows/partitioning/chunk_ranges.rs"]
pub mod chunk_ranges;
#[path = "../catalog/rust/backend/control/retries/circuit_breaker.rs"]
pub mod circuit_breaker;
#[path = "../catalog/rust/data/intervals/availability/common_availability.rs"]
pub mod common_availability;
#[path = "../catalog/rust/backend/control/limits/concurrency_limit.rs"]
pub mod concurrency_limit;
#[path = "../catalog/rust/data/intervals/coverage/coverage.rs"]
pub mod coverage;
#[path = "../catalog/rust/data/records/revisions/current_ranked_page.rs"]
pub mod current_ranked_page;
#[path = "../catalog/rust/data/records/revisions/current_records.rs"]
pub mod current_records;
#[path = "../catalog/rust/data/records/revisions/current_top_by_group.rs"]
pub mod current_top_by_group;
#[path = "../catalog/rust/backend/time/events/debounce.rs"]
pub mod debounce;
#[path = "../catalog/rust/ui/egui/feedback/empty_state.rs"]
pub mod empty_state;
#[path = "../catalog/rust/search/sorted_slice/bounds/equal_range.rs"]
pub mod equal_range;
#[path = "../catalog/rust/backend/caching/eviction/expiring_cache.rs"]
pub mod expiring_cache;
#[path = "../catalog/rust/backend/time/events/expiry.rs"]
pub mod expiry;
#[path = "../catalog/rust/ui/egui/filters/filter_bar.rs"]
pub mod filter_bar;
#[path = "../catalog/rust/ui/egui/filters/filter_tabs.rs"]
pub mod filter_tabs;
#[path = "../catalog/rust/data/ranking/selection/frequency_rank.rs"]
pub mod frequency_rank;
#[path = "../catalog/rust/data/collections/grouping/group_by_key.rs"]
pub mod group_by_key;
#[path = "../catalog/rust/backend/state/updates/idempotency.rs"]
pub mod idempotency;
#[path = "../catalog/rust/data/collections/sorted/intersect_sorted.rs"]
pub mod intersect_sorted;
#[path = "../catalog/rust/backend/control/limits/keyed_throttle.rs"]
pub mod keyed_throttle;
#[path = "../catalog/rust/data/records/revisions/latest_by_key.rs"]
pub mod latest_by_key;
#[path = "../catalog/rust/search/sorted_slice/bounds/lower_bound.rs"]
pub mod lower_bound;
#[path = "../catalog/rust/backend/caching/eviction/lru_cache.rs"]
pub mod lru_cache;
#[path = "../catalog/rust/data/intervals/coverage/merge_ranges.rs"]
pub mod merge_ranges;
#[path = "../catalog/rust/data/collections/sorted/merge_sorted.rs"]
pub mod merge_sorted;
#[path = "../catalog/rust/ui/egui/results/page_controls.rs"]
pub mod page_controls;
#[path = "../catalog/rust/data/ranking/pages/page_range.rs"]
pub mod page_range;
#[path = "../catalog/rust/data/windows/aggregation/peak_window.rs"]
pub mod peak_window;
#[path = "../catalog/rust/search/text/prefix/prefix_range.rs"]
pub mod prefix_range;
#[path = "../catalog/rust/backend/state/updates/progress.rs"]
pub mod progress;
#[path = "../catalog/rust/ui/egui/feedback/progress_track.rs"]
pub mod progress_track;
#[path = "../catalog/rust/data/ranking/pages/ranked_page.rs"]
pub mod ranked_page;
#[path = "../catalog/rust/backend/control/limits/rate_limit.rs"]
pub mod rate_limit;
#[path = "../catalog/rust/ui/egui/results/results_view.rs"]
pub mod results_view;
#[path = "../catalog/rust/backend/control/retries/retry_budget.rs"]
pub mod retry_budget;
#[path = "../catalog/rust/backend/control/retries/retry_plan.rs"]
pub mod retry_plan;
#[path = "../catalog/rust/backend/control/retries/retry_times.rs"]
pub mod retry_times;
#[path = "../catalog/rust/backend/state/updates/revision_gate.rs"]
pub mod revision_gate;
#[path = "../catalog/rust/backend/buffering/queues/ring_buffer.rs"]
pub mod ring_buffer;
#[path = "../catalog/rust/data/windows/aggregation/rolling_sums.rs"]
pub mod rolling_sums;
#[path = "../catalog/rust/data/collections/grouping/run_lengths.rs"]
pub mod run_lengths;
#[path = "../catalog/rust/ui/egui/filters/search_field.rs"]
pub mod search_field;
#[path = "../catalog/rust/data/windows/partitioning/sliding_ranges.rs"]
pub mod sliding_ranges;
#[path = "../catalog/rust/data/collections/grouping/stable_unique.rs"]
pub mod stable_unique;
#[path = "../catalog/rust/ui/egui/feedback/status_badge.rs"]
pub mod status_badge;
#[path = "../catalog/rust/backend/control/limits/throttle.rs"]
pub mod throttle;
#[path = "../catalog/rust/backend/time/events/time_window.rs"]
pub mod time_window;
#[path = "../catalog/rust/data/ranking/selection/top_k.rs"]
pub mod top_k;
#[path = "../catalog/rust/data/ranking/selection/top_k_by_group.rs"]
pub mod top_k_by_group;
#[path = "../catalog/rust/backend/control/retries/unblocked_retries.rs"]
pub mod unblocked_retries;

// Resolve every advertised import against the same modules that run the contracts.
extern crate self as app_components;

macro_rules! modules {
    ($($pin:literal => $file:literal {
        binding: stringify!(use $path:path;), $($rest:tt)*
    })*) => {
        $(pub use $path;)*
    };
}

macro_rules! folders {
    ($($folder:literal,)*) => {
        $(include!(concat!($folder, "/index.rs"));)*
    };
}

include!("../catalog/rust/index.rs");
