modules! {
    "search.faceted_record_index@0.1.0" => "faceted_record_index.rs" {
        architecture: true,
        binding: stringify!(use app_components::faceted_record_index::FacetedRecordIndex;),
        interface: "FacetedRecordIndex<T, K:Ord>::default() · replace(id:u64, record:T, text:&str, tags:IntoIterator<Item=K>), remove(id), get(id), page(query:&str, filters:&[Vec<K>], page:usize, size:NonZeroUsize) -> FacetedRecordPage { total, ids, counts }",
        name: "Search and filter tagged records",
        purpose: "Own records, index their text and tags together, and page through matches with facet counts.",
        assumption: "Stable IDs, fresh text and exact tags on replacement. Match all words and any tag per nonempty group. Blank query browses. Counts cover all matches. Pages start at zero in ascending ID order.",
        example: "products.page(query, &[colors, sizes], 0, size)",
        requires: &["search.term_postings@0.1.0", "search.faceted_search@0.1.0", "data.page_range@0.1.0"],
        aliases: &["faceted records", "tagged record search", "filterable record list", "catalog search filters", "search records with tags", "facet counts", "faceted search with pagination"],
    }
    "search.record_index@0.1.0" => "record_index.rs" {
        binding: stringify!(use app_components::record_index::RecordIndex;),
        interface: "RecordIndex<T> · replace, remove, get, page",
        name: "Search records by keyword",
        purpose: "Index text once and page through ranked matches.",
        assumption: "Use stable IDs and refresh text on replacement. Blank queries browse by ID.",
        example: "orders.page(query, 0, size)",
        requires: &["search.term_postings@0.1.0", "search.search_page@0.1.0", "data.page_range@0.1.0"],
        aliases: &["fast search", "searchable records", "in memory search", "ranked record search", "keyword search with pagination", "inverted index for records"],
    }
}
