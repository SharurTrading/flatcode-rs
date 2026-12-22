modules! {
    "search.include_exclude@0.1.0" => "include_exclude.rs" {
        binding: stringify!(use app_components::include_exclude::include_exclude;),
        interface: "include_exclude(index: &TermPostings, scope: &BTreeSet<u64>, required: &str, excluded: &str) -> BTreeSet<u64>",
        name: "Required and excluded words",
        purpose: "Find document IDs containing every required word and none of the excluded words.",
        assumption: "Start from caller supplied candidate IDs. Empty required words keep the candidates. Exclusions win ties.",
        example: "include_exclude(&index, &scope, required, forbidden)",
        requires: &["search.all_terms@0.1.0", "search.term_scores@0.1.0", "search.term_postings@0.1.0", "search.term_locations@0.1.0"],
        aliases: &["negative terms", "must not contain", "filtered search"],
    }
    "search.minimum_terms@0.1.0" => "minimum_terms.rs" {
        binding: stringify!(use app_components::minimum_terms::minimum_terms;),
        interface: "minimum_terms(index: &TermPostings, query: &str, minimum: NonZeroUsize) -> Vec<u64>",
        name: "Minimum term coverage",
        purpose: "Rank documents matching at least a minimum number of distinct query words.",
        assumption: "Order by distinct matches, then total hits and ascending ID. Repeated query words count once.",
        example: "minimum_terms(&index, query, minimum)",
        requires: &["search.term_scores@0.1.0", "search.term_postings@0.1.0"],
        aliases: &["match threshold", "minimum should match", "word coverage"],
    }
    "search.phrase_candidates@0.1.0" => "phrase_candidates.rs" {
        binding: stringify!(use app_components::phrase_candidates::phrase_candidates;),
        interface: "phrase_candidates(index: &TermPostings, query: &str, text: impl Fn(u64) -> Option<&str>) -> BTreeMap<u64, Vec<Range<usize>>>",
        name: "Indexed phrase matching",
        purpose: "Narrow by word postings and verify the complete phrase in each candidate text.",
        assumption: "Provide text from the same index snapshot. Ignore missing rows. Return every matching byte span keyed by document ID.",
        example: "phrase_candidates(&index, query, lookup)",
        requires: &["search.all_terms@0.1.0", "search.term_postings@0.1.0", "search.phrase_spans@0.1.0"],
        aliases: &["exact phrase search", "multi word highlights", "phrase verification"],
    }
    "search.query_clauses@0.1.0" => "query_clauses.rs" {
        binding: stringify!(use app_components::query_clauses::parse_query_clauses;),
        interface: "parse_query_clauses(input: &str) -> ParsedQuery { clauses: Vec<QueryClause>, issues: Vec<QueryIssue> }",
        name: "Structured query parser",
        purpose: "Parse optional, required (+), excluded (-), quoted phrase and field:value clauses while keeping syntax diagnostics.",
        assumption: "Zero-copy borrowing from input. Unclosed quotes and dangling operators emit explicit issues without dropping valid clauses.",
        example: "parse_query_clauses(\"status:open +rust -legacy\")",
        requires: &[],
        aliases: &["search query syntax", "query parser", "boolean query parser", "field qualifier"],
    }
    "search.range_filter@0.1.0" => "range_filter.rs" {
        binding: stringify!(use app_components::range_filter::RangeFilter;),
        interface: "RangeFilter<K>::default() · replace(id: u64, key: K), remove(id), ids_in_range(bounds), narrow(candidates, bounds)",
        name: "Sorted range filter index",
        purpose: "Maintain an updatable ordered key index for inclusive, exclusive and unbounded range filtering.",
        assumption: "One key per document ID. Reversed or empty bounds return empty sets without panicking.",
        example: "prices.narrow(&scope, (Bound::Included(100), Bound::Excluded(500)))",
        requires: &[],
        aliases: &["numeric range filter", "date range index", "ordered key filter"],
    }
    "search.composite_filter@0.1.0" => "composite_filter.rs" {
        architecture: true,
        binding: stringify!(use app_components::composite_filter::composite_filter;),
        interface: "composite_filter(terms, scope, range_index, range, query, lookup_text) -> CompositeOutcome { matched, field_filters, issues }",
        name: "Structured search filter pipeline",
        purpose: "Evaluate parsed query clauses, exact phrases, exclusions and range bounds together with deferred field filters and diagnostics.",
        assumption: "lookup_text reflects the same snapshot as terms. Exclusions always win. Unhandled field:value pairs are returned for caller policies.",
        example: "composite_filter(&terms, &scope, Some((&years, bounds)), query, lookup)",
        requires: &["search.all_terms@0.1.0", "search.phrase_candidates@0.1.0", "search.query_clauses@0.1.0", "search.range_filter@0.1.0", "search.term_locations@0.1.0", "search.term_postings@0.1.0"],
        aliases: &["combined search filter", "query pipeline", "phrase and range search"],
    }
}
