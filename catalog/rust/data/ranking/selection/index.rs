modules! {
    "data.frequency_rank@0.1.0" => "frequency_rank.rs" {
        interface: "frequency_rank(items) -> list of (reference, count)",
        name: "Frequency ranking",
        purpose: "Rank distinct values by occurrence count, breaking ties by first appearance.",
        assumption: "Consistent ordering defines equivalence. The result borrows the first instance of each value.",
        example: "Find the most common search queries.",
        requires: &[],
        aliases: &[
            "most frequent values",
            "count occurrences",
            "frequency table",
            "histogram",
            "mode",
        ],
    }
    "data.top_k@0.1.0" => "top_k.rs" {
        interface: "top_k(items, k, rank)",
        name: "Highest ranked items",
        purpose: "Select up to k highest ranked values with deterministic ties.",
        assumption: "Use a consistent ordering. Equal ranks keep their input order.",
        example: "Return the top five search suggestions.",
        requires: &[],
        aliases: &["top k", "largest values", "rank results", "leaderboard"],
    }
    "data.top_k_by_group@0.1.0" => "top_k_by_group.rs" {
        interface: "top_k_by_group(items, k, group, rank) -> ordered map of reference lists",
        name: "Top K per group",
        purpose: "Keep the highest ranked records in each group, resolving ties in input order.",
        assumption: "Ordered groups and ranks. A zero limit yields an empty map.",
        example: "Show three leading entries for each category.",
        requires: &[],
        aliases: &[
            "rank by group",
            "grouped leaderboard",
            "top k per key",
            "best in each category",
        ],
    }
}
