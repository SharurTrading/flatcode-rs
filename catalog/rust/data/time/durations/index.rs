modules! {
    "data.sample_count_duration_ns@0.1.0" => "sample_count_duration_ns.rs" {
        binding: stringify!(use app_components::sample_count_duration_ns::sample_count_duration_ns;),
        interface: "sample_count_duration_ns(samples: u64, rate_hz: std::num::NonZeroU32) -> Option<u64>",
        name: "Sample count duration ns",
        purpose: "Calculate the ceiling duration in nanoseconds for a sample count at a fixed rate.",
        assumption: "Uses exact integer conversion and rejects results exceeding u64.",
        example: "sample_count_duration_ns(samples, rate_hz)",
        requires: &[],
        aliases: &["sample count duration ns"],
    }
    "data.sample_index_at_time_ns@0.1.0" => "sample_index_at_time_ns.rs" {
        binding: stringify!(use app_components::sample_index_at_time_ns::sample_index_at_time_ns;),
        interface: "sample_index_at_time_ns(nanoseconds: u64, rate_hz: std::num::NonZeroU32) -> Option<u64>",
        name: "Sample index at time ns",
        purpose: "Compute the last sample index at or before a time offset.",
        assumption: "Samples start at offset zero; time is in nanoseconds; returns None if index exceeds u64.",
        example: "sample_index_at_time_ns(nanoseconds, rate_hz)",
        requires: &[],
        aliases: &["sample index at time ns"],
    }
    "data.elapsed_without_pauses@0.1.0" => "elapsed_without_pauses.rs" {
        binding: stringify!(use app_components::elapsed_without_pauses::elapsed_without_pauses;),
        interface: "elapsed_without_pauses(start: u64, end: u64, pauses: &[(u64, u64)]) -> Option<u64>",
        name: "Elapsed without pauses",
        purpose: "Calculate elapsed ticks after excluding ordered nonoverlapping paused intervals.",
        assumption: "All pause intervals are half-open and must lie wholly within start through end.",
        example: "elapsed_without_pauses(start, end, &pauses)",
        requires: &[],
        aliases: &["elapsed without pauses"],
    }
}
