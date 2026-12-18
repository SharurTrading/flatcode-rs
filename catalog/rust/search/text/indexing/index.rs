modules! {
    "search.all_terms@0.1.0" => "all_terms.rs" {
        binding: stringify!(use app_components::all_terms::all_terms;),
        interface: "all_terms(index:&TermPostings,query:&str)->BTreeSet<u64>",
        name: "All-word document lookup",
        purpose: "Intersect postings for distinct words, starting with the rarest term.",
        assumption: "Lowercased alphanumeric words. Empty or punctuation-only input has no results.",
        example: "all_terms(&index, \"blue moon\")",
        requires: &["search.term_locations@0.1.0", "search.term_postings@0.1.0"],
        aliases: &["boolean and query", "conjunctive retrieval", "intersection of terms"],
    }
    "search.search_page@0.1.0" => "search_page.rs" {
        binding: stringify!(use app_components::search_page::search_page;),
        interface: "search_page(index:&TermPostings,query:&str,page:usize,size:NonZeroUsize)->(usize,Vec<u64>)",
        name: "Ranked local search page",
        purpose: "Page any-word results by distinct matches, then total occurrences and ascending document ID.",
        assumption: "In-memory postings. Zero-based page. Returns total matching documents even beyond the final page.",
        example: "search_page(&index, \"export status\", 0, size)",
        requires: &["search.term_postings@0.1.0", "search.term_scores@0.1.0", "data.ranked_page@0.1.0"],
        aliases: &["paginated full text search", "local document results"],
    }
    "search.suggest_terms@0.1.0" => "suggest_terms.rs" {
        binding: stringify!(use app_components::suggest_terms::suggest_terms;),
        interface: "suggest_terms<'a>(index:&'a TermPostings,prefix:&'a str,limit:usize)->Vec<(&'a str,usize)>",
        name: "Popular prefix suggestions",
        purpose: "Rank matching terms by distinct document count with lexical ties.",
        assumption: "Single lowercase prefix. Empty prefix considers every indexed word. Scans all matching terms.",
        example: "suggest_terms(&index, \"pay\", 5)",
        requires: &["search.term_postings@0.1.0", "data.top_k@0.1.0"],
        aliases: &["autocomplete", "word suggestions", "prefix popularity"],
    }
    "search.term_postings@0.1.0" => "term_postings.rs" {
        binding: stringify!(use app_components::term_postings::TermPostings;),
        interface: "TermPostings::default(), replace(id: u64, text: &str), remove(id), counts(lowercase_word) -> Option<&BTreeMap<u64, usize>>, prefix(prefix)",
        name: "Updatable inverted word index",
        purpose: "Replace and remove keyed documents while retaining counts for each original term.",
        assumption: "One live document per key. Exact lowercase word keys. No stemming, normalization or persistence.",
        example: "let mut index = TermPostings::default(); index.replace(1, \"blue moon\");",
        requires: &["search.term_locations@0.1.0"],
        aliases: &["inverted index", "replace document", "posting lists"],
    }
    "search.term_scores@0.1.0" => "term_scores.rs" {
        binding: stringify!(use app_components::term_scores::term_scores;),
        interface: "term_scores(index:&TermPostings,query:&str)->BTreeMap<u64,(usize,usize)>",
        name: "Distinct word relevance",
        purpose: "Score documents by distinct matching words then total term occurrences.",
        assumption: "Repeated query words count once. Totals saturate at usize::MAX. Empty query returns no scores.",
        example: "term_scores(&index, \"invoice paid\")",
        requires: &["search.term_locations@0.1.0", "search.term_postings@0.1.0"],
        aliases: &["ranked text search", "word frequency ranking", "any word match"],
    }
}
