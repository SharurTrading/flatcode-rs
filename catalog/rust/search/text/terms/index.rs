modules! {
    "search.phrase_spans@0.1.0" => "phrase_spans.rs" {
        binding: stringify!(use app_components::phrase_spans::phrase_spans;),
        interface: "phrase_spans(text:&str,query:&str)->Vec<Range<usize>>",
        name: "Consecutive word matching",
        purpose: "Find complete phrases with overlapping matches across arbitrary separators.",
        assumption: "Compare lowercased alphanumeric runs. A match includes the original separators. Empty queries never match.",
        example: "phrase_spans(title, \"red alert\")",
        requires: &["search.term_spans@0.1.0"],
        aliases: &["phrase search", "overlapping word sequences"],
    }
    "search.term_locations@0.1.0" => "term_locations.rs" {
        binding: stringify!(use app_components::term_locations::term_locations;),
        interface: "term_locations(text:&str)->BTreeMap<String,Vec<Range<usize>>>",
        name: "Normalized term locations",
        purpose: "Build a per-document map from lowercase terms to their original byte spans.",
        assumption: "Token boundaries are Unicode alphanumeric runs. Lowercase does not perform Unicode normalization.",
        example: "term_locations(\"Café CAFÉ\")",
        requires: &["search.term_spans@0.1.0"],
        aliases: &["index words", "case insensitive word offsets"],
    }
    "search.term_spans@0.1.0" => "term_spans.rs" {
        binding: stringify!(use app_components::term_spans::term_spans;),
        interface: "term_spans(text:&str)->Vec<Range<usize>>",
        name: "UTF-8 search term spans",
        purpose: "Extract word locations for matching and highlighting with original byte offsets.",
        assumption: "Maximal Unicode alphanumeric runs. Underscores, combining marks and punctuation are separators.",
        example: "term_spans(\"tag:α_2\")",
        requires: &[],
        aliases: &["token offsets", "unicode words", "word boundaries"],
    }
}
