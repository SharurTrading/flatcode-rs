modules! {
    "search.record_index@0.1.0" => "record_index.rs" {
        binding: stringify!(use app_components::record_index::RecordIndex;),
        interface: "RecordIndex<T> · replace, remove, get, page",
        name: "Search records by keyword",
        purpose: "Index text once and page through ranked matches.",
        assumption: "Use stable IDs and refresh text on replacement. Blank queries browse by ID.",
        example: "orders.page(query, 0, size)",
        requires: &["search.term_postings@0.1.0", "search.search_page@0.1.0", "data.page_range@0.1.0"],
        aliases: &["fast search", "searchable records", "in memory search"],
    }
}
