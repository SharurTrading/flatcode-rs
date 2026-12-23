modules! {
    "data.group_by_key@0.1.0" => "group_by_key.rs" {
        binding: stringify!(use app_components::group_by_key::group_by_key;),
        interface: "group_by_key<'a, T, K: Ord>(items: &'a [T], key: impl FnMut(&'a T) -> K) -> BTreeMap<K, Vec<&'a T>>",
        name: "Group by key",
        purpose: "Collect records under a key while preserving input order within each group.",
        assumption: "The caller supplies the grouping key.",
        example: "Group orders by customer.",
        requires: &[],
        aliases: &["group by", "bucket records", "index by key"],
    }
    "data.run_lengths@0.1.0" => "run_lengths.rs" {
        binding: stringify!(use app_components::run_lengths::run_lengths;),
        interface: "run_lengths(items)",
        name: "Adjacent run lengths",
        purpose: "Iterate over consecutive equal values and their counts.",
        assumption: "Adjacent equality defines each run. The iterator borrows the first element of each run.",
        example: "Count consecutive repeated values in a sensor feed.",
        requires: &[],
        aliases: &["run length encoding", "streaks", "consecutive duplicates"],
    }
    "data.stable_unique@0.1.0" => "stable_unique.rs" {
        binding: stringify!(use app_components::stable_unique::stable_unique;),
        interface: "stable_unique<T: Ord>(items: &[T]) -> Vec<&T>",
        name: "Remove duplicates in order",
        purpose: "Keep the first occurrence of each distinct value and preserve input order.",
        assumption: "Equality must consistently identify duplicates.",
        example: "Remove repeated job IDs without changing their order.",
        requires: &[],
        aliases: &["dedup", "deduplicate", "stable unique", "distinct values"],
    }
    "data.saturating_totals@0.1.0" => "saturating_totals.rs" {
        binding: stringify!(use app_components::saturating_totals::saturating_totals;),
        interface: "saturating_totals(entries: IntoIterator<Item = (K, u64)>) -> BTreeMap<K, u64>",
        name: "Saturating totals by key",
        purpose: "Sum nonnegative contributions in one pass, retaining one capped total per key.",
        assumption: "Every entry counts. Filter and deduplicate first. Use when totals beyond u64::MAX are equivalent.",
        example: "saturating_totals(payments.map(|p| (p.job, p.amount)))",
        requires: &[],
        aliases: &["payment aggregation", "grouped sum", "saturating sum by key"],
    }
}
