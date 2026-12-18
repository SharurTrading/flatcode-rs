modules! {
    "data.page_range@0.1.0" => "page_range.rs" {
        proof: ("page_range.verus", "exact clipped page bounds, including overflowing offsets"),
        boundary: Exclusive,
        overflow: Saturate,
        binding: stringify!(use app_components::page_range::page_range;),
        interface: "page_range(item_count: usize, page_index: usize, page_size: NonZeroUsize) -> Range<usize>",
        name: "Page boundaries",
        purpose: "Select one zero-based page of a slice and clip its last index.",
        assumption: "Positive page size. Pages beyond the input are empty.",
        example: "Show the last three rows of a 23-row table at 10 rows per page.",
        requires: &[],
        aliases: &[
            "slice pagination",
            "page offset and limit",
            "page of results",
        ],
    }
    "data.ranked_page@0.1.0" => "ranked_page.rs" {
        binding: stringify!(use app_components::ranked_page::ranked_page;),
        interface: "ranked_page(items: IntoIterator<Item=&T>, rank, page_index: usize, page_size: NonZeroUsize) -> RankedPage { rows: Vec<&T>, total: usize }",
        name: "Page ranked results",
        purpose: "Rank borrowed items in descending order and return one page with the total count.",
        assumption: "Rank takes &T. Ties retain input order. Zero-based page, out of range yields empty rows.",
        example: "Page through scores from highest to lowest.",
        requires: &["data.page_range@0.1.0"],
        aliases: &[
            "leaderboard",
            "pagination",
            "sort and paginate",
            "stable ranking",
            "descending score",
        ],
    }
}
