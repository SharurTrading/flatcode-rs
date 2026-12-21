modules! {
    "data.normalized_range_set@0.1.0" => "normalized_range_set.rs" {
        binding: stringify!(use app_components::normalized_range_set::NormalizedRangeSet;),
        interface: "NormalizedRangeSet::default(), insert(Range<u64>), remove(Range<u64>), contains(u64), ranges(), covered_length()",
        name: "Normalized range set",
        purpose: "Maintain a normalized union of half-open integer ranges across insertion and subtraction.",
        assumption: "Stored ranges are nonempty, sorted and separated by positive gaps. Touching intervals are merged. Inverted updates are rejected without mutation.",
        example: "NormalizedRangeSet::default()",
        requires: &[],
        aliases: &["normalized range set"],
    }
}
