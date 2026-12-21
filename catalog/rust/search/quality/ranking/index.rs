modules! {
    "search.precision_recall_counts_at_k@0.1.0" => "precision_recall_counts_at_k.rs" {
        binding: stringify!(use app_components::precision_recall_counts_at_k::precision_recall_counts_at_k;),
        interface: "precision_recall_counts_at_k<T: Ord>(ranked: &[T], relevant: &[T], k: usize) -> Option<(usize,usize,usize)>",
        name: "Precision recall counts at k",
        purpose: "Return exact true-positive, retrieved and relevant cardinalities for a ranked result prefix.",
        assumption: "Distinct result and relevance identities are required to avoid double-counting; prefix is clamped to available results.",
        example: "precision_recall_counts_at_k(&ranked, &relevant, k)",
        requires: &[],
        aliases: &["precision recall counts at k"],
    }
    "search.rank_displacement_counts@0.1.0" => "rank_displacement_counts.rs" {
        binding: stringify!(use app_components::rank_displacement_counts::rank_displacement_counts;),
        interface: "rank_displacement_counts<T: Ord>(before: &[T], after: &[T]) -> Option<Vec<(usize,usize)>>",
        name: "Rank displacement counts",
        purpose: "Report old and new rank positions for identities present in both ranked sequences.",
        assumption: "Each sequence must contain unique identities; output follows original rank order and excludes items absent from either sequence.",
        example: "rank_displacement_counts(&before, &after)",
        requires: &[],
        aliases: &["rank displacement counts"],
    }
}
