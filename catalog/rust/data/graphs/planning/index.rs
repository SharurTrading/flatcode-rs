modules! {
    "data.change_schedule@0.1.0" => "change_schedule.rs" {
        overflow: Reject,
        architecture: true,
        binding: stringify!(use app_components::change_schedule::change_schedule;),
        interface: "change_schedule<K:Ord+Copy>(requires:&BTreeMap<K,BTreeSet<K>>, durations:&BTreeMap<K,u64>, changes:&BTreeSet<K>)->Result<Schedule<K>,ChangeScheduleError<K>>. Same module exports Schedule{layers:Vec<Vec<K>>,times:BTreeMap<K,TaskTime>,finish:u64}, TaskTime{start,finish,slack} in u64 ticks.",
        name: "Incremental dependency schedule",
        purpose: "Plan exactly the changed nodes and their transitive consumers, with dependency layers, earliest task windows, total slack and critical path duration for that work.",
        assumption: "Unlimited workers, tick zero, unaffected inputs cached. Affected layers sorted by key. Unused durations ignored. Empty finish zero. Errors in order are global Undefined(BTreeMap<K,BTreeSet<K>> missing inputs to consumers), Cycles(BTreeSet<K> exact members), UnknownChanges(BTreeSet<K>), then Missing(K) or Overflow(K) by induced layer and key.",
        example: "let plan = change_schedule(&requires, &durations, &changes)?;",
        requires: &["data.cycle_plan@0.1.0", "data.affected_consumers@0.1.0", "data.task_schedule@0.1.0"],
        aliases: &["incremental critical path", "affected tasks with timings", "change impact schedule", "incremental parallel dependency plan", "reschedule invalidated work", "incremental build timings"],
    }
    "data.critical_path@0.1.0" => "critical_path.rs" {
        overflow: Reject,
        binding: stringify!(use app_components::critical_path::critical_path;),
        interface: "critical_path<K:Ord+Copy>(requires:&BTreeMap<K,BTreeSet<K>>,ticks:&BTreeMap<K,u64>)->Result<BTreeMap<K,u64>,TimingError<K>>",
        name: "Critical path duration",
        purpose: "Compute the earliest finish of each task with unlimited parallelism and explicit durations.",
        assumption: "Nonnegative ticks. Extra durations ignored. app_components::critical_path::TimingError reports Plan first, then the first Missing(id) or Overflow(id) by dependency layer and ascending ID within each layer.",
        example: "critical_path(&requires, &duration_ticks)?",
        requires: &["data.dependency_layers@0.1.0"],
        aliases: &["longest path in dag", "earliest completion", "project makespan", "task completion times", "dependency graph scheduling"],
    }
    "data.dependency_layers@0.1.0" => "dependency_layers.rs" {
        binding: stringify!(use app_components::dependency_layers::dependency_layers;),
        interface: "dependency_layers<K:Ord+Copy>(requires:&BTreeMap<K,BTreeSet<K>>)->Result<Vec<Vec<K>>,PlanError<K>>",
        name: "Parallel dependency layers",
        purpose: "Plan deterministic parallel waves of tasks, releasing a task only after all prerequisites finish.",
        assumption: "Every node must be declared. A cycle blocks the cycle and its consumers. Empty input has no waves.",
        example: "dependency_layers(&prerequisites)?",
        requires: &["data.reverse_dependencies@0.1.0", "data.missing_dependencies@0.1.0"],
        aliases: &["topological sort", "dag planning", "build waves", "parallel task ordering"],
    }
    "data.execution_frontier@0.1.0" => "execution_frontier.rs" {
        binding: stringify!(use app_components::execution_frontier::execution_frontier;),
        interface: "execution_frontier<K:Copy+Ord>(requires:&BTreeMap<K,BTreeSet<K>>,done:&BTreeSet<K>,running:&BTreeSet<K>,capacity:usize)->Result<Vec<K>,FrontierError<K>>",
        name: "Restartable dependency execution",
        purpose: "Select ready tasks up to remaining capacity after validating running and completed work.",
        assumption: "Running tasks occupy slots. Only completed dependencies permit a start. Lower task IDs win. No implicit cancellation.",
        example: "execution_frontier(&requires, &done, &running, 4)?",
        requires: &["data.dependency_layers@0.1.0"],
        aliases: &["resume task graph", "ready queue", "dependency concurrency"],
    }
    "data.rebuild_plan@0.1.0" => "rebuild_plan.rs" {
        architecture: true,
        binding: stringify!(use app_components::rebuild_plan::rebuild_plan;),
        interface: "rebuild_plan<K: Ord+Copy>(requires:&BTreeMap<K,BTreeSet<K>>, changes:impl IntoIterator<Item=K>)->Result<Vec<Vec<K>>,PlanError<K>>",
        name: "Incremental rebuild planner",
        purpose: "Schedule only changed nodes and their dependents in dependency order after checking the selected build graph.",
        assumption: "Unchanged inputs must have current evidence. Changes outside the graph are ignored. A malformed graph fails before any work starts.",
        example: "rebuild_plan(&prerequisites, [changed])?",
        requires: &["data.affected_consumers@0.1.0", "data.dependency_layers@0.1.0"],
        aliases: &["incremental build graph", "affected tasks in parallel", "recheck affected components"],
    }
}
