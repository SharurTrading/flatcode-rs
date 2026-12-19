modules! {
    "data.task_slack@0.1.0" => "task_slack.rs" {
        binding: stringify!(use app_components::task_slack::task_slack;),
        interface: "task_slack(requires: &BTreeMap<K, BTreeSet<K>>, ticks: &BTreeMap<K, u64>) -> Result<BTreeMap<K, u64>, TimingError<K>>",
        name: "Total scheduling slack",
        purpose: "Calculate how far each task can slip without delaying the project finish.",
        assumption: "All tasks start as early as possible with unlimited workers and fixed durations. Zero slack identifies critical tasks.",
        example: "task_slack(&requires, &duration)",
        requires: &["data.critical_path@0.1.0", "data.reverse_dependencies@0.1.0"],
        aliases: &["critical path slack", "float time", "scheduling flexibility"],
    }
    "data.task_windows@0.1.0" => "task_windows.rs" {
        binding: stringify!(use app_components::task_windows::task_windows;),
        interface: "task_windows(requires: &BTreeMap<K, BTreeSet<K>>, ticks: &BTreeMap<K, u64>) -> Result<BTreeMap<K, Range<u64>>, TimingError<K>>",
        name: "Earliest task start and finish",
        purpose: "Compute a half-open execution window per task using the longest prerequisite time.",
        assumption: "Tick zero origin and unlimited workers. Zero duration gives an empty window.",
        example: "task_windows(&edges, &ticks)",
        requires: &["data.critical_path@0.1.0"],
        aliases: &["gantt intervals", "earliest schedule", "dependency timeline"],
    }
    "data.limited_waves@0.1.0" => "limited_waves.rs" {
        binding: stringify!(use app_components::limited_waves::limited_waves;),
        interface: "limited_waves(requires: &BTreeMap<K, BTreeSet<K>>, workers: NonZeroUsize) -> Result<Vec<Vec<K>>, PlanError<K>>",
        name: "Concurrency limited dependency rounds",
        purpose: "Plan deterministic unit duration waves subject to a worker limit.",
        assumption: "At each barrier prefer the smallest ready IDs. A greedy schedule need not finish in the fewest rounds.",
        example: "limited_waves(&requires, workers)",
        requires: &["data.dependency_layers@0.1.0", "data.reverse_dependencies@0.1.0"],
        aliases: &["bounded parallelism", "worker capacity", "limited execution plan"],
    }
}
