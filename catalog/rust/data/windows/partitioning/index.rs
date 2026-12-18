modules! {
    "data.chunk_ranges@0.1.0" => "chunk_ranges.rs" {
        binding: stringify!(use app_components::chunk_ranges::chunk_ranges;),
        interface: "chunk_ranges(item_count: usize, chunk_size: NonZeroUsize) -> impl Iterator<Item = Range<usize>>",
        name: "Nonoverlapping batches",
        purpose: "Iterate over disjoint ranges including a short final batch.",
        assumption: "Positive chunk size. Use the actual slice length for indexing.",
        example: "Process rows in batches of 500.",
        requires: &[],
        aliases: &["chunks", "batch ranges", "split into batches"],
    }
    "data.sliding_ranges@0.1.0" => "sliding_ranges.rs" {
        binding: stringify!(use app_components::sliding_ranges::sliding_ranges;),
        interface: "sliding_ranges(item_count: usize, window_size: NonZeroUsize) -> impl Iterator<Item = Range<usize>>",
        name: "Sliding window ranges",
        purpose: "Iterate lazily over all complete overlapping windows with a stride of one.",
        assumption: "Positive window size. Use the actual slice length for indexing.",
        example: "Inspect rolling windows of recent readings.",
        requires: &[],
        aliases: &["sliding windows", "overlapping ranges", "rolling windows"],
    }
}
