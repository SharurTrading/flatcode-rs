modules! {
    "data.split_equal_chunks@0.1.0" => "split_equal_chunks.rs" {
        binding: stringify!(use app_components::split_equal_chunks::split_equal_chunks;),
        interface: "split_equal_chunks(total: u64, parts: std::num::NonZeroUsize, index: usize) -> Option<std::ops::Range<u64>>",
        name: "Split equal chunks",
        purpose: "Find one of a fixed number of nearly equal contiguous integer chunks without allocating the entire distribution.",
        assumption: "Chunk indexes are zero-based; extra units go to earlier chunks.",
        example: "split_equal_chunks(total, parts, index)",
        requires: &[],
        aliases: &["split equal chunks"],
    }
}
