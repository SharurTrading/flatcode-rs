modules! {
    "data.maximum_bipartite_matching@0.1.0" => "maximum_bipartite_matching.rs" {
        binding: stringify!(use app_components::maximum_bipartite_matching::maximum_bipartite_matching;),
        interface: "maximum_bipartite_matching(left_size: usize, right_size: usize, edges: &[(usize, usize)]) -> Option<Vec<(usize, usize)>>",
        name: "Maximum bipartite matching",
        purpose: "Find a maximum-cardinality one-to-one matching using augmenting paths.",
        assumption: "Visit left vertices in ascending order and their neighbors in input order. Duplicate edges are allowed. Out-of-range indexes return None.",
        example: "maximum_bipartite_matching(workers.len(), tasks.len(), &eligible)",
        requires: &[],
        aliases: &["one to one assignment", "augmenting paths"],
    }
    "data.first_fit_decreasing_bins@0.1.0" => "first_fit_decreasing_bins.rs" {
        binding: stringify!(use app_components::first_fit_decreasing_bins::first_fit_decreasing_bins;),
        interface: "first_fit_decreasing_bins(items: &[u64], capacity: std::num::NonZeroU64) -> Option<Vec<Vec<usize>>>",
        name: "First fit decreasing bins",
        purpose: "Pack items into bins by largest-first first-fit decreasing order.",
        assumption: "Items cannot exceed capacity; zero sizes are allowed; output identifies original item indexes; heuristic does not guarantee optimal bin count.",
        example: "first_fit_decreasing_bins(&items, capacity)",
        requires: &[],
        aliases: &["first fit decreasing bins"],
    }
    "data.minimum_denominations@0.1.0" => "minimum_denominations.rs" {
        binding: stringify!(use app_components::minimum_denominations::minimum_denominations;),
        interface: "minimum_denominations(amount: usize, denominations: &[std::num::NonZeroUsize], max_cells: usize) -> Result<Option<Vec<usize>>,DenominationError>",
        name: "Minimum denominations",
        purpose: "Find a minimum-count multiset of unlimited integer denominations summing exactly to an amount.",
        assumption: "Amount plus one must fit the table cell budget; ties favor earlier denominations. Unreachable amounts produce a valid absent result; exceeded budgets and unavailable storage produce typed errors.",
        example: "minimum_denominations(amount, &denominations, max_cells)",
        requires: &[],
        aliases: &["minimum denominations", "coin change"],
    }
    "data.weighted_interval_selection@0.1.0" => "weighted_interval_selection.rs" {
        binding: stringify!(use app_components::weighted_interval_selection::weighted_interval_selection;),
        interface: "weighted_interval_selection(jobs: &[(u64, u64, u64)]) -> Option<Vec<usize>>",
        name: "Weighted interval selection",
        purpose: "Choose a maximum total weight subset of nonoverlapping intervals.",
        assumption: "Jobs are (start, end, weight), half-open and nonempty; ties retain the previous best selection.",
        example: "weighted_interval_selection(&jobs)",
        requires: &[],
        aliases: &["weighted interval selection"],
    }
}
