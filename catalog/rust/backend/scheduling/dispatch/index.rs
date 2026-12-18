modules! {
    "backend.fair_dispatch@0.1.0" => "fair_dispatch.rs" {
        binding: stringify!(use app_components::fair_dispatch::FairDispatch;),
        interface: "FairDispatch::new(backlog, per_key, parallelism), enqueue(key, value), dispatch(), complete(&key, fence), is_idle()",
        name: "Fair bounded dispatch with key exclusivity",
        purpose: "Schedule round-robin keyed work while capping active keys and reject stale completion generations.",
        assumption: "Single owner; positive queue and active bounds. Worker completes exactly its issued key/fence or caller handles lost work separately.",
        example: "Run multiple jobs concurrently while serializing each resource's updates.",
        requires: &["backend.fair_queue@0.1.0", "backend.fence_counter@0.1.0"],
        aliases: &["fair worker scheduler", "per key concurrent limit", "key exclusive dispatch", "keyed parallel work scheduler"],
    }
    "backend.partition_rebalance@0.1.0" => "partition_rebalance.rs" {
        binding: stringify!(use app_components::partition_rebalance::partition_rebalance;),
        interface: "partition_rebalance(current: &[Option<K>], workers: &[K]) -> Result<Vec<K>, RebalanceError>",
        name: "Balanced partition reassignment",
        purpose: "Balance partition counts across unique available workers while minimizing ownership changes and resolving ties deterministically.",
        assumption: "All partitions have equal weight; previous owners may be missing or unavailable. Ordered cloneable worker identifiers.",
        example: "Redistribute queue partitions after a worker joins or leaves.",
        requires: &[],
        aliases: &["rebalance partitions", "partition assignment", "balanced worker assignment", "minimize movement"],
    }
}
