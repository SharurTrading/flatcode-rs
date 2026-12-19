modules! {
    "search.match_fields@0.1.0" => "match_fields.rs" {
        binding: stringify!(use app_components::match_fields::match_fields;),
        interface: "match_fields(fields: impl IntoIterator<Item = &str>, query: &str) -> bool",
        name: "Case insensitive substring in separate fields",
        purpose: "Search a title or description without crossing field boundaries.",
        assumption: "Lowercase each Unicode scalar. Trim the query. A blank query matches everything, including no fields.",
        example: "match_fields([title, notes], query)",
        requires: &[],
        aliases: &["search committed fields", "case insensitive filter", "partial text", "field search"],
    }
    "search.substring_spans@0.1.0" => "substring_spans.rs" {
        binding: stringify!(use app_components::substring_spans::substring_spans;),
        interface: "substring_spans(text: &str, query: &str) -> Vec<Range<usize>>",
        name: "Case insensitive substring highlights",
        purpose: "Map overlapping lowercase matches back to byte ranges in the original UTF-8 text.",
        assumption: "Lowercase per Unicode scalar. Include full scalars even for partial expansions. An empty query has no spans.",
        example: "substring_spans(text, query)",
        requires: &[],
        aliases: &["highlight original text", "case insensitive matches", "utf8 byte ranges"],
    }
    "search.trigram_index@0.1.0" => "trigram_index.rs" {
        binding: stringify!(use app_components::trigram_index::trigram_index;),
        interface: "trigram_index(documents: impl IntoIterator<Item = (u64, &str)>) -> TrigramIndex, find(query: &str) -> Vec<u64>",
        name: "In memory trigram index",
        purpose: "Index documents for exact substring search with verified candidates.",
        assumption: "Case sensitive byte trigrams. A short query scans all documents. Empty matches all. Last text wins duplicate IDs.",
        example: "trigram_index(documents).find(query)",
        requires: &[],
        aliases: &["indexed substring", "accelerate substring search", "document index"],
    }
}
