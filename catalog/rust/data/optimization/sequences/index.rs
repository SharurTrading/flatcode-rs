modules! {
    "data.lcs_matches@0.1.0" => "lcs_matches.rs" {
        binding: stringify!(use app_components::lcs_matches::lcs_matches;),
        interface: "lcs_matches<T: Eq>(left: &[T], right: &[T], max_cells: usize) -> Result<Vec<(usize, usize)>, MatchTableLimit>",
        name: "Longest common subsequence matches",
        purpose: "Find the longest ordered set of corresponding equal elements with original indexes in both inputs.",
        assumption: "Preserves order with gaps allowed. Deterministic backtracking on equal-length alternatives. Caller budgets (left length + 1) times (right length + 1) cells.",
        example: "Recover unchanged lines from two revisions that inserted or removed other lines.",
        requires: &[],
        aliases: &["LCS", "common subsequence", "ordered alignment", "dynamic programming matches"],
    }
    "data.sequence_diff@0.1.0" => "sequence_diff.rs" {
        binding: stringify!(use app_components::sequence_diff::sequence_diff;),
        interface: "sequence_diff<T: Eq>(before: &[T], after: &[T], max_cells: usize) -> Result<Vec<SequenceEdit>, MatchTableLimit>",
        name: "Minimal insertion and removal script",
        purpose: "Describe an ordered transformation between two sequences with minimum insertions and removals.",
        assumption: "Operations refer to original indices; the caller supplies the after values. A replacement is one removal and one insertion. Requires a bounded matching table and memory for the script.",
        example: "Present original and revised lines as keeps, deletions and insertions.",
        requires: &["data.lcs_matches@0.1.0"],
        aliases: &["sequence edit script", "line diff", "insertion deletion distance", "minimal diff", "insert and remove", "sequence comparison"],
    }
    "data.levenshtein_distance@0.1.0" => "levenshtein_distance.rs" {
        binding: stringify!(use app_components::levenshtein_distance::levenshtein_distance;),
        interface: "levenshtein_distance<T: Eq>(left: &[T], right: &[T], max_cells: usize) -> Option<usize>",
        name: "Levenshtein distance",
        purpose: "Compute the minimum count of insertions, deletions and substitutions between sequences.",
        assumption: "Every edit costs one; caller bounds the full dynamic-programming cell count.",
        example: "levenshtein_distance(&left, &right, max_cells)",
        requires: &[],
        aliases: &["levenshtein distance"],
    }
    "data.sequence_subsequence_indexes@0.1.0" => "sequence_subsequence_indexes.rs" {
        binding: stringify!(use app_components::sequence_subsequence_indexes::sequence_subsequence_indexes;),
        interface: "sequence_subsequence_indexes<T: Eq>(pattern: &[T], sequence: &[T]) -> Option<Vec<usize>>",
        name: "Sequence subsequence indexes",
        purpose: "Locate the earliest positions forming a requested subsequence.",
        assumption: "Pattern positions may be separated by unrelated elements and must match in order.",
        example: "sequence_subsequence_indexes(&pattern, &sequence)",
        requires: &[],
        aliases: &["sequence subsequence indexes"],
    }
}
