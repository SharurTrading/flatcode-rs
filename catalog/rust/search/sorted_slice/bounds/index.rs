modules! {
    "data.equal_range@0.1.0" => "equal_range.rs" {
        interface: "equal_range(items, needle)",
        name: "All equal values",
        purpose: "Find the range occupied by one key, including duplicates.",
        assumption: "Input must already be sorted in ascending order.",
        example: "Fetch every event with the same timestamp.",
        requires: &[],
        aliases: &[
            "binary search duplicates",
            "equal range",
            "all matches",
            "sorted slice",
        ],
    }
    "data.lower_bound@0.1.0" => "lower_bound.rs" {
        interface: "lower_bound(items, needle)",
        name: "Sorted insertion point",
        purpose: "Find the first position whose value is at least the target.",
        assumption: "Input must already be sorted in ascending order.",
        example: "Locate the first price at or above a threshold.",
        requires: &[],
        aliases: &[
            "binary search",
            "lower bound",
            "first match",
            "sorted slice",
        ],
    }
}
