modules! {
    "data.prefix_range@0.1.0" => "prefix_range.rs" {
        binding: stringify!(use app_components::prefix_range::prefix_range;),
        interface: "prefix_range<S: AsRef<str>>(items: &[S], prefix: &str) -> Result<Range<usize>, UnsortedInput>",
        name: "Sorted prefix lookup",
        purpose: "Find the contiguous range of strings that begin with a prefix.",
        assumption: "Sorted strings in the same case-sensitive order as the lookup.",
        example: "Find names starting with the typed letters.",
        requires: &[],
        aliases: &[
            "autocomplete",
            "prefix search",
            "starts with",
            "typeahead",
            "sorted text",
        ],
    }
    "search.prefix_trie@0.1.0" => "prefix_trie.rs" {
        binding: stringify!(use app_components::prefix_trie::PrefixTrie;),
        interface: "PrefixTrie<V>::default() · insert(key: &str, value: V), get(key), remove(key), longest_prefix(text) -> Option<(&str, &V)>, complete(prefix, limit) -> Vec<(String, &V)>",
        name: "Mutable UTF-8 prefix trie",
        purpose: "Maintain an updatable character trie with bounded prefix completion and longest-prefix lookup.",
        assumption: "Exact Unicode scalar matching. Empty keys are supported. Removal prunes empty branches.",
        example: "trie.complete(\"billing/\", 10)",
        requires: &[],
        aliases: &["trie", "mutable autocomplete", "longest prefix match", "prefix dictionary"],
    }
    "search.radix_route_table@0.1.0" => "radix_route_table.rs" {
        binding: stringify!(use app_components::radix_route_table::RadixRouteTable;),
        interface: "RadixRouteTable<V>::default() · insert(pattern: &str, value: V) -> Result<(), RouteError>, match_path(path: &str) -> Option<RouteMatch<'_, '_, V>>, len(), is_empty()",
        name: "Specificity-ordered route matcher",
        purpose: "Match literal, :param, and trailing *wildcard path segments with deterministic precedence, backtracking, and conflict rejection.",
        assumption: "Patterns start with '/' and have no empty interior or trailing segments. Wildcards capture one or more segments.",
        example: "routes.match_path(\"/users/42\")",
        requires: &[],
        aliases: &["route matcher", "radix router", "path parameters", "wildcard routing"],
    }
    "search.weighted_autocomplete@0.1.0" => "weighted_autocomplete.rs" {
        binding: stringify!(use app_components::weighted_autocomplete::WeightedAutocomplete;),
        interface: "WeightedAutocomplete::default() · insert(key, weight, recency), get(key), remove(key), complete(prefix, limit) -> Vec<(String, CompletionScore)>",
        name: "Weighted prefix autocomplete",
        purpose: "Store popularity weight and optional recency in a PrefixTrie and return top-k completions sorted by weight, recency, and lexical order.",
        assumption: "Exact Unicode scalar prefix matching. Scans all matching entries before ranking so late high-weight keys are preserved.",
        example: "index.complete(\"billing/\", 5)",
        requires: &["search.prefix_trie@0.1.0"],
        aliases: &["weighted autocomplete", "ranked typeahead", "popular prefix completions"],
    }
    "search.query_suggestion_ranker@0.1.0" => "query_suggestion_ranker.rs" {
        architecture: true,
        binding: stringify!(use app_components::query_suggestion_ranker::QuerySuggestionRanker;),
        interface: "QuerySuggestionRanker::default() · insert(term, popularity), get(term), remove(term), suggest(query, max_distance, limit) -> Vec<QuerySuggestion<'_>>",
        name: "Prefix and fuzzy suggestion ranker",
        purpose: "Combine PrefixTrie exact prefix completion with bounded fuzzy fallback, popularity weighting and deduplication across tiers.",
        assumption: "Exact prefixes rank first. Fuzzy matching compares whole terms. Case-insensitive Unicode lowercase matching preserves caller casing.",
        example: "ranker.suggest(\"billng/invoices\", 1, 5)",
        requires: &["search.prefix_trie@0.1.0", "search.fuzzy_term_match@0.1.0"],
        aliases: &["query suggestions", "typo tolerant autocomplete", "command palette suggestions", "typeahead ranker"],
    }
}
