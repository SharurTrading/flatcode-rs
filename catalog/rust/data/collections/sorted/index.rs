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
    "data.borrowed_sorted_merge@0.1.0" => "borrowed_sorted_merge.rs" {
        binding: stringify!(use app_components::borrowed_sorted_merge::BorrowedSortedMerge;),
        interface: "BorrowedSortedMerge<'a,T>::new(sources:&'a[&'a[T]],max_sources,max_items)->Result<Self,SortedMergeError>, Iterator<Item=&'a T>, ExactSizeIterator, FusedIterator",
        name: "Borrowed sorted merge",
        purpose: "Lazily merge multiple validated sorted borrowed slices using one heap head per source.",
        assumption: "Input slices must ascend and retain stable lawful ordering; duplicate values retain source order then within-source order; no complete result buffer is allocated.",
        example: "BorrowedSortedMerge::new(&sources, max_sources, max_items)",
        requires: &[],
        aliases: &["borrowed sorted merge", "zero copy merge"],
    }
    "data.sorted_cow_view@0.1.0" => "sorted_cow_view.rs" {
        binding: stringify!(use app_components::sorted_cow_view::sorted_cow_view;),
        interface: "sorted_cow_view(values:&[T],max_items)->Result<Cow<'_,[T]>,SortViewError> where T:Ord+Clone",
        name: "Sorted cow view",
        purpose: "Borrow an already sorted sequence or return an intentionally owned stable sorted snapshot when reordering is needed.",
        assumption: "All inputs are bounded by caller item limit. Equal values retain original order, and the source collection is never mutated.",
        example: "sorted_cow_view(&values, max_items)",
        requires: &[],
        aliases: &["sorted cow view"],
    }
}
