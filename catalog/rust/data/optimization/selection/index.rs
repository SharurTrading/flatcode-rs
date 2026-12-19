modules! {
    "data.knapsack_selection@0.1.0" => "knapsack_selection.rs" {
        binding: stringify!(use app_components::knapsack_selection::knapsack_selection;),
        interface: "knapsack_selection(items: &[(usize, u64)], capacity: usize, max_cells: usize) -> Result<KnapsackSelection, KnapsackError>",
        name: "Exact capacity-constrained item selection",
        purpose: "Select a maximum-value subset of distinct items within a resource budget and recover its original indices.",
        assumption: "Each item is (weight, value); zero weights allowed. Ties omit the later item. Caller budgets (item count + 1) times (capacity + 1) u128 cells and row overhead.",
        example: "Choose which independent jobs fit a fixed storage or execution budget to maximize total value.",
        requires: &[],
        aliases: &["zero one knapsack", "0/1 knapsack", "dynamic programming subset", "optimal resource selection"],
    }
}
