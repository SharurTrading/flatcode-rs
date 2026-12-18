modules! {
    "data.merge_sorted@0.1.0" => "merge_sorted.rs" {
        binding: stringify!(use app_components::merge_sorted::merge_sorted;),
        interface: "merge_sorted<'a, T: Ord>(left: &'a [T], right: &'a [T]) -> Result<Vec<&'a T>, UnsortedInput>",
        name: "Merge sorted slices",
        purpose: "Merge two ascending inputs, keeping duplicates and preferring the left on ties.",
        assumption: "Both inputs must be sorted. The result borrows the originals.",
        example: "Combine two chronological event lists.",
        requires: &[],
        aliases: &["merge sorted", "merge two lists", "stable merge"],
    }
    "data.intersect_sorted@0.1.0" => "intersect_sorted.rs" {
        binding: stringify!(use app_components::intersect_sorted::intersect_sorted;),
        interface: "intersect_sorted<'a, T: Ord>(left: &'a [T], right: &[T]) -> Result<Vec<&'a T>, UnsortedInput>",
        name: "Sorted multiset intersection",
        purpose: "Return common values from the left input, matching each occurrence once.",
        assumption: "Both inputs must be sorted. The result borrows the left input.",
        example: "Find common timestamps across two sensor feeds.",
        requires: &[],
        aliases: &["intersection", "common elements", "overlap of sorted lists"],
    }
}
