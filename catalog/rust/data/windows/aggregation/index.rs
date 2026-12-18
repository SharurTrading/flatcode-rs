modules! {
    "data.peak_window@0.1.0" => "peak_window.rs" {
        binding: stringify!(use app_components::peak_window::peak_window;),
        interface: "peak_window(items, width) -> optional (start, total)",
        name: "Peak moving total",
        purpose: "Find the earliest full sliding window with the largest saturated unsigned sum.",
        assumption: "Positive width. Unsigned samples and 64-bit capped totals. Short inputs have no result.",
        example: "Identify the busiest stretch of traffic.",
        requires: &[],
        aliases: &[
            "maximum rolling sum",
            "largest moving sum",
            "peak readings",
            "maximum window sum",
        ],
    }
    "data.rolling_sums@0.1.0" => "rolling_sums.rs" {
        binding: stringify!(use app_components::rolling_sums::rolling_sums;),
        interface: "rolling_sums(items, window_size)",
        name: "Rolling sums",
        purpose: "Yield the start index and capped unsigned total of each full overlapping window.",
        assumption: "Positive width and consistent unsigned conversion. Totals saturate independently at the 64-bit maximum.",
        example: "Compare moving totals of requests over adjacent intervals.",
        requires: &[],
        aliases: &[
            "moving sum",
            "window totals",
            "rolling totals",
            "sliding window sum",
        ],
    }
}
