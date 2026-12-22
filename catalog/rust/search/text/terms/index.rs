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
    "search.fuzzy_term_match@0.1.0" => "fuzzy_term_match.rs" {
        binding: stringify!(use app_components::fuzzy_term_match::fuzzy_rank_terms;),
        interface: "osa_distance_within(query: &str, candidate: &str, max_distance: usize) -> Option<usize>, fuzzy_rank_terms(query: &str, candidates: &[&str], max_distance: usize, limit: usize) -> Vec<FuzzyMatch>",
        name: "Bounded fuzzy term matcher",
        purpose: "Compute optimal string alignment edit distance with early exit and rank typo-tolerant candidates.",
        assumption: "Adjacent transposition counts as one edit. Unicode case-insensitive ranking preserves original candidate text.",
        example: "fuzzy_rank_terms(\"flie\", &[\"file\", \"flag\"], 1, 5)",
        requires: &[],
        aliases: &["fuzzy search", "typo tolerance", "damerau levenshtein", "command palette match"],
    }
    "search.normalized_tokens@0.1.0" => "normalized_tokens.rs" {
        binding: stringify!(use app_components::normalized_tokens::normalized_tokens;),
        interface: "normalized_tokens(text: &str, options: &TokenOptions) -> Vec<NormalizedToken>",
        name: "Stop-word aware tokenizer",
        purpose: "Tokenize alphanumeric runs with lowercase normalization, stop-word exclusion, minimum scalar length and original byte spans.",
        assumption: "Stop words are supplied pre-lowercased. Spans always slice the original UTF-8 text safely.",
        example: "normalized_tokens(\"The Book of Rust\", &opts)",
        requires: &["search.term_spans@0.1.0"],
        aliases: &["stop word tokenizer", "search tokenization", "minimum token length"],
    }
    "search.synonym_expander@0.1.0" => "synonym_expander.rs" {
        binding: stringify!(use app_components::synonym_expander::SynonymExpander;),
        interface: "SynonymExpander::default() · add_directed(from, to), add_symmetric(left, right), expand(term, max_hops, decay_bps) -> Result<Vec<(String, u16)>, SynonymError>",
        name: "Bounded synonym expander",
        purpose: "Expand terms over validated directed and symmetric synonym rules with cycle-safe BFS and basis-point weight decay.",
        assumption: "Terms are trimmed and lowercased. Empty terms, self-rules, and decay_bps > 10000 are rejected.",
        example: "synonyms.expand(\"car\", 2, 8_000)",
        requires: &[],
        aliases: &["synonym expansion", "query expansion", "thesaurus graph", "related terms"],
    }
    "search.phonetic_soundex@0.1.0" => "phonetic_soundex.rs" {
        binding: stringify!(use app_components::phonetic_soundex::soundex;),
        interface: "soundex(input: &str) -> Option<[char; 4]>, soundex_matches(left: &str, right: &str) -> bool",
        name: "ASCII Soundex encoder",
        purpose: "Encode ASCII alphabetic strings to deterministic four-character American Soundex codes and compare phonetic equivalence.",
        assumption: "Ignores punctuation, whitespace, digits, and non-ASCII characters. Applies vowel and H/W separation rules.",
        example: "soundex(\"Robert\")",
        requires: &[],
        aliases: &["soundex", "phonetic search", "phonetic matching", "sounds like"],
    }
}
