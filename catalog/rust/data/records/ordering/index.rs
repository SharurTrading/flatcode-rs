modules! {
    "data.move_visible@0.1.0" => "move_visible.rs" {
        binding: stringify!(use app_components::move_visible::move_visible;),
        interface: "move_visible(rows: &[T], index: usize, direction: Direction, visible) -> Option<usize>",
        name: "Reorder a filtered list",
        purpose: "Move a selected row up or down past hidden records while keeping hidden slots fixed.",
        assumption: "Select by physical index. Return the new index or None for a hidden, missing or immovable row.",
        example: "move_visible(&mut rows, selected, direction, matches)",
        requires: &[],
        aliases: &["move visible item", "swap filtered rows", "move selection", "filtered reorder"],
    }
    "data.reorder_visible@0.1.0" => "reorder_visible.rs" {
        binding: stringify!(use app_components::reorder_visible::reorder_visible;),
        interface: "reorder_visible(rows: &[T], source: usize, target: usize, visible) -> bool",
        name: "Filtered drag and drop",
        purpose: "Insert a visible row at another visible position, shifting only visible slots.",
        assumption: "Both indices refer to the original physical slice. Reject missing or hidden endpoints without mutation.",
        example: "reorder_visible(&mut tasks, source, target, matches)",
        requires: &[],
        aliases: &["drag filtered rows", "insert visible list item", "preserve hidden order"],
    }
    "data.visible_selection@0.1.0" => "visible_selection.rs" {
        binding: stringify!(use app_components::visible_selection::visible_selection;),
        interface: "visible_selection(rows: &[T], selected: Option<&K>, key, visible) -> Option<&T>",
        name: "Selection after filtering",
        purpose: "Keep a visible selection by identity or choose its closest visible neighbor.",
        assumption: "Rows have unique keys. Prefer the following row at equal distance. A missing key falls back to the first visible row.",
        example: "visible_selection(&rows, selected, key, matches)",
        requires: &[],
        aliases: &["filtered selection", "nearest visible record", "selection fallback"],
    }
    "data.sorted_visible@0.1.0" => "sorted_visible.rs" {
        binding: stringify!(use app_components::sorted_visible::sorted_visible;),
        interface: "sorted_visible(rows: &[T], visible, key)",
        name: "Sort only visible rows",
        purpose: "Sort matching records in place while preserving hidden slots and stable ties.",
        assumption: "Visibility and key callbacks must be deterministic. Only matching records need to be compared. No record cloning.",
        example: "sorted_visible(&mut rows, matches, order)",
        requires: &[],
        aliases: &["filtered stable sort", "preserve hidden slots", "sort matching records"],
    }
    "data.move_selected@0.1.0" => "move_selected.rs" {
        binding: stringify!(use app_components::move_selected::move_selected;),
        interface: "move_selected(rows: &[T], direction: Direction, selected) -> usize",
        name: "Reorder selected row groups",
        purpose: "Move each contiguous run of selected records one slot toward the requested edge.",
        assumption: "Preserve selection order and unselected order. Runs already against the requested edge stay put. Return the number of moved rows.",
        example: "move_selected(&mut rows, direction, selected)",
        requires: &["data.move_visible@0.1.0"],
        aliases: &["multi selection", "move block", "stable group reorder"],
    }
    "data.stable_multi_sort@0.1.0" => "stable_multi_sort.rs" {
        binding: stringify!(use app_components::stable_multi_sort::cmp_opt_key;),
        interface: "cmp_with_dir(l, r, SortDir), cmp_opt_key(l: Option<&T>, r: Option<&T>, SortDir, NullOrder), stable_sort_indices(rows, cmp) -> Vec<usize>",
        name: "Multi-key sort with null placement",
        purpose: "Compose deterministic ascending/descending comparators with explicit nulls-first or nulls-last ordering and stable tie breaks.",
        assumption: "NullOrder stays independent of SortDir. stable_sort_indices breaks remaining ties by original row position.",
        example: "cmp_opt_key(a.1.as_ref(), b.1.as_ref(), SortDir::Asc, NullOrder::Last)",
        requires: &[],
        aliases: &["nulls last", "nulls first", "multi column sort", "stable sort permutation"],
    }
}
