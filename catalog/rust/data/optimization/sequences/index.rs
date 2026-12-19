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
}
