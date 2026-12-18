modules! {
    "data.frequency_rank@0.1.0" => "frequency_rank.rs" {
        binding: stringify!(use app_components::frequency_rank::frequency_rank;),
        interface: "frequency_rank<T: Ord>(items: &[T]) -> Vec<(&T, usize)>",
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
        binding: stringify!(use app_components::top_k::top_k;),
        interface: "top_k<'a, T, K: Ord>(items: &'a [T], k: usize, rank: impl FnMut(&'a T) -> K) -> Vec<&'a T>",
        name: "Highest ranked items",
        purpose: "Select up to k highest ranked values with deterministic ties.",
        assumption: "Use a consistent ordering. Equal ranks keep their input order.",
        example: "Return the top five search suggestions.",
        requires: &[],
        aliases: &["top k", "largest values", "rank results", "leaderboard"],
    }
    "data.top_k_by_group@0.1.0" => "top_k_by_group.rs" {
        binding: stringify!(use app_components::top_k_by_group::top_k_by_group;),
        interface: "top_k_by_group(items: &[T], k: usize, group: FnMut(&T) -> K, rank: FnMut(&T) -> R) -> BTreeMap<K, Vec<&T>>",
        name: "Top K per group",
        purpose: "Keep the highest ranked records in each group, resolving ties in input order.",
        assumption: "Groups ascend. Pass only the score as rank to keep ties stable, even at the cutoff. Adding an ID changes which records win. Zero k yields an empty map.",
        example: "top_k_by_group(&rows, 3, |r| r.category, |r| r.score)",
        requires: &[],
        aliases: &[
            "rank by group",
            "grouped leaderboard",
            "top k per key",
            "best in each category",
            "stable ties preserve input order",
            "select winners by category",
            "keep repeated entries",
        ],
    }
}
