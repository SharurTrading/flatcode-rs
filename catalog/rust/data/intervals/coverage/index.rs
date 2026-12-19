modules! {
    "data.coverage@0.1.0" => "coverage.rs" {
        binding: stringify!(use app_components::coverage::coverage;),
        interface: "coverage(ranges: &[Range<u64>], bounds: Range<u64>) -> Result<Coverage, InvalidRange>",
        name: "Clipped interval coverage",
        purpose: "Merge busy intervals within bounds and count covered ticks once.",
        assumption: "Half-open ranges. Reject reversed inputs even outside bounds.",
        example: "Read blocks and covered_ticks for the observed period.",
        requires: &["data.merge_ranges@0.1.0"],
        aliases: &[
            "bounded union",
            "occupied time",
            "total duration",
            "overlap",
            "clip ranges",
        ],
    }
    "data.merge_ranges@0.1.0" => "merge_ranges.rs" {
        boundary: Exclusive,
        binding: stringify!(use app_components::merge_ranges::merge_ranges;),
        interface: "merge_ranges(ranges: &[Range<u64>]) -> Result<Vec<Range<u64>>, InvalidRange>",
        name: "Merge overlapping intervals",
        purpose: "Combine overlapping or touching half-open ranges into sorted disjoint blocks.",
        assumption: "Unsigned 64-bit endpoints. Ignore empty ranges and reject reversed endpoints.",
        example: "Consolidate periods of machine activity before computing utilisation.",
        requires: &[],
        aliases: &[
            "merge intervals",
            "interval union",
            "merge reservation ranges",
            "range merge",
            "coalesce ranges",
            "overlapping time intervals",
            "union of intervals",
            "combine adjacent ranges",
        ],
    }
}
