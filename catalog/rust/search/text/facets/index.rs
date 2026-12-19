modules! {
    "search.facet_index@0.1.0" => "facet_index.rs" {
        binding: stringify!(use app_components::facet_index::facet_index;),
        interface: "facet_index(assignments: impl IntoIterator<Item = (u64, K)>) -> BTreeMap<K, BTreeSet<u64>>",
        name: "Faceted document index",
        purpose: "Build an inverted index from filter values to matching document IDs.",
        assumption: "Deduplicate repeated values per document. Combine tags from multiple rows for the same ID.",
        example: "facet_index(assignments)",
        requires: &[],
        aliases: &["tag postings", "facet lookup", "multivalued attributes"],
    }
    "search.facet_filter@0.1.0" => "facet_filter.rs" {
        binding: stringify!(use app_components::facet_filter::facet_filter;),
        interface: "facet_filter(candidates: &BTreeSet<u64>, index: &BTreeMap<K, BTreeSet<u64>>, groups: &[Vec<K>]) -> BTreeSet<u64>",
        name: "Grouped faceted filtering",
        purpose: "Combine alternative tags within each group and require every selected group.",
        assumption: "Only narrow the initial candidates. Skip empty groups. Unknown tags match nothing.",
        example: "facet_filter(&candidates, &index, &[colors, sizes])",
        requires: &[],
        aliases: &["or within and across facets", "filter groups", "attribute selection"],
    }
    "search.facet_totals@0.1.0" => "facet_totals.rs" {
        binding: stringify!(use app_components::facet_totals::facet_totals;),
        interface: "facet_totals(index: &BTreeMap<K, BTreeSet<u64>>, results: &BTreeSet<u64>) -> BTreeMap<&K, usize>",
        name: "Facet counts for current results",
        purpose: "Count distinct matching documents for every tag within a candidate set.",
        assumption: "Retain known tags with zero matches. Unknown document IDs never contribute.",
        example: "facet_totals(&index, &results)",
        requires: &[],
        aliases: &["bucket counts", "filter options", "tag frequency"],
    }
    "search.faceted_search@0.1.0" => "faceted_search.rs" {
        binding: stringify!(use app_components::faceted_search::faceted_search;),
        interface: "faceted_search(words: &TermPostings, scope: &BTreeSet<u64>, tags: &BTreeMap<K, BTreeSet<u64>>, query: &str, filters: &[Vec<K>]) -> (BTreeSet<u64>, BTreeMap<&K, usize>)",
        name: "Filtered all-word search",
        purpose: "Intersect indexed word matches with grouped facet filters and report counts for the remaining IDs.",
        assumption: "Whitespace browses the supplied universe. Any tag in each nonempty group may match. Counts include every active filter.",
        example: "faceted_search(&words, &scope, &tags, query, &filters)",
        requires: &["search.facet_totals@0.1.0", "search.facet_filter@0.1.0", "search.term_postings@0.1.0", "search.all_terms@0.1.0"],
        aliases: &["tagged documents", "drill down search", "filter counts"],
    }
}
