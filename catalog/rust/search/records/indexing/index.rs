modules! {
    "search.snapshot_index@0.1.0" => "snapshot_index.rs" {
        binding: stringify!(use app_components::snapshot_index::SnapshotIndex;),
        interface: "SnapshotIndex<'a, T> · new, get, page",
        name: "Search a borrowed record snapshot",
        purpose: "Index selected text fields once and return ranked pages of IDs with a full match count.",
        assumption: "Keep the source alive. The last row wins duplicate IDs. Blank queries browse by ID. Other queries rank whole words by distinct matches, frequency and ascending ID.",
        example: "SnapshotIndex::new(orders, |order| order.id, |order| [order.title.as_str()])",
        requires: &["data.ranked_page@0.1.0", "data.page_range@0.1.0"],
        aliases: &["immutable keyword index", "read only record search", "borrowed search"],
    }
    "search.faceted_record_index@0.1.0" => "faceted_record_index.rs" {
        architecture: true,
        binding: stringify!(use app_components::faceted_record_index::FacetedRecordIndex;),
        interface: "FacetedRecordIndex<T, K:Ord>::default() · replace(id:u64, record:T, text:&str, tags:IntoIterator<Item=K>), remove(id), get(id), page(query:&str, filters:&[Vec<K>], page:usize, size:NonZeroUsize) -> FacetedRecordPage { total, ids, counts }",
        name: "Search and filter tagged records",
        purpose: "Own records, index their text and tags together, and page through matches with facet counts.",
        assumption: "Replace text and tags together by ID. Match all lowercase alphanumeric words. Whitespace browses, punctuation alone matches nothing. Match any exact tag per nonempty group and require every group. Distinguish fields in the tag key. Counts include zero for live tags across all matches. Pages start at zero in ID order.",
        example: "products.page(query, &[colors, sizes], 0, size)",
        requires: &["search.term_postings@0.1.0", "search.faceted_search@0.1.0", "data.page_range@0.1.0"],
        aliases: &["faceted records", "tagged record search", "filterable record list", "catalog search filters", "search records with tags", "facet counts", "faceted search with pagination", "mutable faceted search index", "grouped tag filters", "paged text search with counts"],
    }
    "search.record_index@0.1.0" => "record_index.rs" {
        binding: stringify!(use app_components::record_index::RecordIndex;),
        interface: "RecordIndex<T> · replace, remove, get, page",
        name: "Search records by keyword",
        purpose: "Index text once, update records and return a ranked page of matching IDs with the total count.",
        assumption: "Use stable IDs and refresh text on replacement. Blank queries browse by ID.",
        example: "orders.page(query, 0, size)",
        requires: &["search.term_postings@0.1.0", "search.search_page@0.1.0", "data.page_range@0.1.0"],
        aliases: &["fast search", "searchable records", "in memory search", "ranked record search", "keyword search with pagination", "inverted index for records"],
    }
    "search.searchable_history_index@0.1.0" => "searchable_history_index.rs" {
        architecture: true,
        binding: stringify!(use app_components::searchable_history_index::SearchableHistoryIndex;),
        interface: "SearchableHistoryIndex<T>::default() · upsert(id, revision, record, text) -> ApplyOutcome, delete(id, revision) -> ApplyOutcome, revision_of(id), get(id), page(query, page, size)",
        name: "Versioned searchable record store",
        purpose: "Keep a ranked search index synchronized against out-of-order ingestion and tombstones so stale writes never resurrect deleted records.",
        assumption: "Strictly increasing revisions replace or delete records; equal or older revisions are ignored. Retains tombstone revision numbers in memory.",
        example: "index.upsert(1, 2, record, \"blue lamp\")",
        requires: &["search.record_index@0.1.0"],
        aliases: &["versioned search index", "tombstone search", "out of order ingestion", "monotonic record index"],
    }
    "search.search_batch_transaction@0.1.0" => "search_batch_transaction.rs" {
        binding: stringify!(use app_components::search_batch_transaction::SearchBatchTransaction;),
        interface: "SearchBatchTransaction<'a, T>::new(&mut index) · upsert(id, record, text), delete(id), rollback(), commit() -> Result<BatchCommitSummary, BatchCommitError<T>>, commit_with(validate)",
        name: "Atomic batch search transaction",
        purpose: "Stage upsert and delete operations against a RecordIndex, validating duplicate IDs and caller predicates before committing any mutation.",
        assumption: "At most one staged operation per record ID. Failed commits leave the index unchanged and return ownership of staged operations.",
        example: "SearchBatchTransaction::new(&mut index)",
        requires: &["search.record_index@0.1.0"],
        aliases: &["batch search update", "atomic record index", "staged index transaction"],
    }
}
