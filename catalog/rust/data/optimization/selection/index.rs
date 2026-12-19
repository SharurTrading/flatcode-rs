modules! {
    "data.knapsack_selection@0.1.0" => "knapsack_selection.rs" {
        binding: stringify!(use app_components::knapsack_selection::knapsack_selection;),
        interface: "knapsack_selection(items: &[(usize, u64)], capacity: usize, max_cells: usize) -> Result<KnapsackSelection, KnapsackError>",
        name: "Exact capacity-constrained item selection",
        purpose: "Maximize total value at fixed capacity. Returns ascending input indices, used weight (usize) and total value (u128).",
        assumption: "Each (weight, value) is eligible once, even at zero weight. Ties omit later items. Time and space scale with (len + 1) × (capacity + 1) u128 cells. Check the budget before allocating. Errors: TableLimit, ValueOverflow.",
        example: "Choose which independent jobs fit a fixed storage or execution budget to maximize total value.",
        requires: &[],
        aliases: &["zero one knapsack", "0/1 knapsack", "dynamic programming subset", "optimal resource selection"],
    }
}
