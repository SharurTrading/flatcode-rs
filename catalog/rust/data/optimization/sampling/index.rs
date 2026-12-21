modules! {
    "data.weighted_choice_index@0.1.0" => "weighted_choice_index.rs" {
        binding: stringify!(use app_components::weighted_choice_index::weighted_choice_index;),
        interface: "weighted_choice_index(weights: &[u64], draw: u128) -> Option<usize>",
        name: "Weighted choice index",
        purpose: "Select a weighted category by mapping a caller-supplied exact draw into cumulative weights.",
        assumption: "Draw must be below the total positive weight; zero-weight categories are never selected.",
        example: "weighted_choice_index(&weights, draw)",
        requires: &[],
        aliases: &["weighted choice index"],
    }
    "data.shuffle_permutation@0.1.0" => "shuffle_permutation.rs" {
        binding: stringify!(use app_components::shuffle_permutation::shuffle_permutation;),
        interface: "shuffle_permutation(length: usize, mut draw: impl FnMut(std::num::NonZeroUsize) -> Option<usize>) -> Option<Vec<usize>>",
        name: "Shuffle permutation",
        purpose: "Generate a Fisher-Yates reorder plan using caller-provided bounded draws.",
        assumption: "Each draw must fall in the supplied exclusive bound; a uniform independent source gives each permutation equal probability. Unavailable output storage is rejected before drawing.",
        example: "shuffle_permutation(length, draw)",
        requires: &[],
        aliases: &["shuffle permutation"],
    }
    "data.reservoir_sample_positions@0.1.0" => "reservoir_sample_positions.rs" {
        binding: stringify!(use app_components::reservoir_sample_positions::reservoir_sample_positions;),
        interface: "reservoir_sample_positions(length: usize, count: usize, mut draw: impl FnMut(std::num::NonZeroUsize) -> Option<usize>) -> Option<Vec<usize>>",
        name: "Reservoir sample positions",
        purpose: "Select a fixed-size reservoir of positions using caller-provided bounded draws.",
        assumption: "Count must not exceed length; each draw is from 0..current_seen_count; uniform independent draws yield uniform sampling without replacement. Unavailable output storage is rejected before drawing.",
        example: "reservoir_sample_positions(length, count, draw)",
        requires: &[],
        aliases: &["reservoir sample positions"],
    }
    "data.stratified_round_robin_positions@0.1.0" => "stratified_round_robin_positions.rs" {
        binding: stringify!(use app_components::stratified_round_robin_positions::stratified_round_robin_positions;),
        interface: "stratified_round_robin_positions(groups: &[usize], count: usize) -> Option<Vec<(usize, usize)>>",
        name: "Stratified round robin positions",
        purpose: "Select up to the requested total count by round-robin position across disjoint strata.",
        assumption: "Group lengths are caller supplied; returns the available positions if total data is smaller than count. Unavailable output storage is rejected.",
        example: "stratified_round_robin_positions(&groups, count)",
        requires: &[],
        aliases: &["stratified round robin positions"],
    }
}
