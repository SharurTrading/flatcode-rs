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
        interface: "composite_filter(terms, scope, range: Option<(&RangeFilter<K>, R)>, query, lookup_text) -> CompositeOutcome { matched, field_filters, issues }",
        name: "Structured search filter pipeline",
        purpose: "Evaluate parsed query clauses, exact phrases, exclusions and range bounds together with deferred field filters and diagnostics.",
        assumption: "lookup_text reflects the same snapshot as terms. Exclusions always win. Unhandled field:value pairs are returned for caller policies.",
        example: "composite_filter(&terms, &scope, Some((&years, bounds)), query, lookup)",
        requires: &["search.all_terms@0.1.0", "search.phrase_candidates@0.1.0", "search.query_clauses@0.1.0", "search.range_filter@0.1.0", "search.term_locations@0.1.0", "search.term_postings@0.1.0"],
        aliases: &["combined search filter", "query pipeline", "phrase and range search"],
    }
    "search.geo_bbox_filter@0.1.0" => "geo_bbox_filter.rs" {
        binding: stringify!(use app_components::geo_bbox_filter::GeoBboxFilter;),
        interface: "GeoPoint::new(lat_micro, lon_micro), GeoBbox::new(min_lat, max_lat, west_lon, east_lon), GeoBboxFilter::default() · replace(id, point), remove(id), get(id), within_bbox(bbox) -> Vec<u64>",
        name: "Micro-degree geo bounding-box filter",
        purpose: "Index validated integer micro-degree coordinates and query inclusive bounding boxes with exact antimeridian wrap and no floats.",
        assumption: "Latitude in -90M..=90M, longitude in -180M..=180M. west > east wraps across ±180°. Results are sorted by ascending ID.",
        example: "filter.within_bbox(bbox)",
        requires: &[],
        aliases: &["geo filter", "bounding box search", "antimeridian bbox", "lat lon filter"],
    }
    "search.facet_range_buckets@0.1.0" => "facet_range_buckets.rs" {
        binding: stringify!(use app_components::facet_range_buckets::facet_range_buckets;),
        interface: "facet_range_buckets(values: impl IntoIterator<Item = i64>, boundaries: &[i64]) -> Result<RangeBucketCounts, RangeBucketError>",
        name: "Ordered range facet buckets",
        purpose: "Aggregate i64 values across strictly ascending split boundaries into explicit underflow, half-open [lo, hi) bins, overflow, and exact totals.",
        assumption: "Boundaries must be non-empty and strictly ascending. Handles i64::MIN and i64::MAX without overflow.",
        example: "facet_range_buckets(prices, &[0, 100, 500])",
        requires: &[],
        aliases: &["range facets", "histogram buckets", "numeric facet counts", "bucket boundaries"],
    }
}
