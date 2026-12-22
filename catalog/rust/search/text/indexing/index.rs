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
    "search.weighted_field_postings@0.1.0" => "weighted_field_postings.rs" {
        binding: stringify!(use app_components::weighted_field_postings::WeightedFieldPostings;),
        interface: "WeightedFieldPostings::new(weights: &[u64]) -> Result<Self, FieldIndexError> · replace(id: u64, texts: &[&str]) -> Result<(), FieldIndexError>, remove(id) -> bool, search(query: &str) -> Vec<WeightedFieldHit>",
        name: "Weighted multi-field inverted index",
        purpose: "Index separate weighted text fields per document and report ranked hits with matched field attribution.",
        assumption: "Positive field weights. Field count is fixed at construction; mismatched updates leave prior postings intact. Lowercase alphanumeric words.",
        example: "WeightedFieldPostings::new(&[3, 1])",
        requires: &["search.term_locations@0.1.0"],
        aliases: &["multi-field search", "title weight", "field boosting", "matched field attribution"],
    }
    "search.bm25_scores@0.1.0" => "bm25_scores.rs" {
        binding: stringify!(use app_components::bm25_scores::bm25_scores;),
        interface: "Bm25Params::new(k1_millis: u32, b_bps: u16) -> Result<Self, Bm25Error>, bm25_scores(index: &TermPostings, doc_lengths: &BTreeMap<u64, usize>, query: &str, params: Bm25Params) -> Vec<(u64, u64)>",
        name: "BM25 relevance scoring",
        purpose: "Score indexed documents with length-normalized BM25 (nonnegative Lucene IDF) scaled to integer micro-units.",
        assumption: "Caller supplies document lengths matching the index snapshot; Bm25Params validates b_bps <= 10000.",
        example: "bm25_scores(&index, &lengths, \"rust safety\", Bm25Params::STANDARD)",
        requires: &["search.term_locations@0.1.0", "search.term_postings@0.1.0"],
        aliases: &["bm25", "idf ranking", "length normalized search", "relevance score"],
    }
    "search.incremental_field_index@0.1.0" => "incremental_field_index.rs" {
        architecture: true,
        binding: stringify!(use app_components::incremental_field_index::IncrementalFieldIndex;),
        interface: "IncrementalFieldIndex<T, K>::new(weights: &[u64]) -> Result<Self, FieldIndexError> · len(), is_empty(), replace(id, record, texts, tags) -> Result<Option<T>, FieldReplaceError<T>>, remove(id), get(id), page(query, facet_groups, page, size) -> FieldSearchPage",
        name: "Weighted faceted record index",
        purpose: "Own records with synchronized weighted multi-field postings, grouped facet filters and paginated hits.",
        assumption: "Positive field weights and matching field count per update. Failed updates return the rejected record intact.",
        example: "index.page(\"rust\", &[vec![\"published\"]], 0, size)",
        requires: &["search.weighted_field_postings@0.1.0", "search.facet_filter@0.1.0", "data.page_range@0.1.0"],
        aliases: &["multi-field faceted search", "weighted record store", "paginated field search"],
    }
}
