modules! {
    "data.offset_window@0.1.0" => "offset_window.rs" {
        binding: stringify!(use app_components::offset_window::offset_window;),
        interface: "offset_window(offset: usize, limit: usize) -> Result<OffsetWindow, OffsetOverflow>",
        name: "Checked offset and limit",
        purpose: "Validate pagination bounds before reading any rows.",
        assumption: "Zero limit is valid. Clip both endpoints to the supplied total.",
        example: "offset_window(offset, limit)?.within(rows.len())",
        requires: &[],
        aliases: &["page range overflow", "checked pagination", "zero limit"],
    }
    "data.ranked_offset@0.1.0" => "ranked_offset.rs" {
        binding: stringify!(use app_components::ranked_offset::ranked_offset;),
        interface: "ranked_offset(items: impl IntoIterator<Item = &T>, rank, window: &OffsetWindow) -> RankedPage { rows: Vec<&T>, total: usize }",
        name: "Stable ranked offset slice",
        purpose: "Rank descending and return borrowed rows with the total before slicing.",
        assumption: "Precheck offset_window(offset, limit). Rank runs once per row. Input order breaks ties.",
        example: "ranked_offset(&rows, score, &window)",
        requires: &["data.offset_window@0.1.0", "data.ranked_page@0.1.0"],
        aliases: &["score offset limit", "stable descending ranking", "arbitrary offset"],
    }
}
