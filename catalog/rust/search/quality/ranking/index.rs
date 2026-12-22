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
    "search.ndcg_basis_points@0.1.0" => "ndcg_basis_points.rs" {
        binding: stringify!(use app_components::ndcg_basis_points::ndcg_basis_points_at_k;),
        interface: "ndcg_basis_points_at_k(observed_grades: &[u32], ideal_grades: &[u32], k: usize) -> Option<u16>",
        name: "NDCG@k in basis points",
        purpose: "Measure ranking quality against an ideal grade order scaled deterministically to 0..=10000 basis points.",
        assumption: "Grades above 30 are capped to avoid exponent overflow. Returns None instead of NaN when k is zero or ideal DCG is zero.",
        example: "ndcg_basis_points_at_k(&[3, 2, 1], &[3, 2, 1], 3)",
        requires: &[],
        aliases: &["ndcg", "ranking quality metric", "dcg evaluation", "search evaluation"],
    }
}
