modules! {
    "data.dependency_rows@0.1.0" => "dependency_rows.rs" {
        binding: stringify!(use app_components::dependency_rows::dependency_rows;),
        interface: "dependency_rows(rows: &[T], id, inputs -> IntoIterator<Item=K>) -> Result<BTreeMap<K, BTreeSet<K>>, BTreeSet<K>>",
        name: "Graph from dependency records",
        purpose: "Build an adjacency map from caller records and report duplicate task IDs.",
        assumption: "Set semantics for repeated edges. Keep missing inputs for a separate graph validation pass.",
        example: "dependency_rows(&tasks, identity, inputs)",
        requires: &[],
        aliases: &["duplicate nodes", "task list to graph", "dependency records"],
    }
    "data.task_plan@0.1.0" => "task_plan.rs" {
        binding: stringify!(use app_components::task_plan::task_plan;),
        interface: "task_plan(rows: &[T], id, inputs -> IntoIterator<Item=K>) -> Result<Vec<Vec<K>>, TaskFault<K>>",
        name: "Parallel plan from task records",
        purpose: "Validate task identities and references, then schedule dependency waves or report exact cycles.",
        assumption: "Check duplicates first, then missing inputs, then cycle membership. Stable ascending IDs within waves.",
        example: "task_plan(&tasks, id, prerequisites)",
        requires: &["data.dependency_rows@0.1.0", "data.cycle_plan@0.1.0"],
        aliases: &["task records", "duplicate task ids", "topological planner", "cycle diagnostics"],
    }
    "data.edge_cycle@0.1.0" => "edge_cycle.rs" {
        binding: stringify!(use app_components::edge_cycle::edge_cycle;),
        interface: "edge_cycle(edges: &BTreeMap<K, BTreeSet<K>>, task: K, input: K) -> Option<Vec<K>>",
        name: "Validate a prospective dependency",
        purpose: "Explain whether adding a dependency would create a cycle through the new edge.",
        assumption: "Return a closed path beginning with the proposed edge. Ignore unrelated cycles. Absent nodes have no inputs.",
        example: "edge_cycle(&graph, task, new_input)",
        requires: &["data.shortest_chain@0.1.0"],
        aliases: &["proposed edge", "prevent circular reference", "link validation"],
    }
    "data.dependency_issues@0.1.0" => "dependency_issues.rs" {
        binding: stringify!(use app_components::dependency_issues::dependency_issues;),
        interface: "dependency_issues(requires: &BTreeMap<K, BTreeSet<K>>) -> DependencyIssues<K> { missing, cycles, dependents }",
        name: "Dependency graph diagnostics",
        purpose: "Find missing references, separate cycle groups and all affected dependents in one report.",
        assumption: "Declare leaves as keys. Edges point to inputs. Missing maps to direct users. Dependents exclude cycle members and missing IDs.",
        example: "dependency_issues(&requires)",
        requires: &["data.strong_components@0.1.0", "data.missing_dependencies@0.1.0", "data.affected_consumers@0.1.0"],
        aliases: &["dependency issues", "diagnose dependencies", "missing dependencies and cycles", "broken dependency graph", "dependency failure propagation", "dependency blockage", "transitively blocked dependents", "missing references and cycle groups", "cycles and blocked nodes"],
    }
    "data.root_blockers@0.1.0" => "root_blockers.rs" {
        binding: stringify!(use app_components::root_blockers::root_blockers;),
        interface: "root_blockers(requires: &BTreeMap<K, BTreeSet<K>>) -> BTreeMap<K, BTreeSet<K>>",
        name: "Transitive blockers per task",
        purpose: "Trace every task back to missing inputs and cyclic prerequisites.",
        assumption: "Include a cycle member among its own causes. Omit unblocked tasks. Report missing identifiers as causes only.",
        example: "root_blockers(&requires)",
        requires: &["data.cycle_members@0.1.0", "data.missing_dependencies@0.1.0", "data.reverse_dependencies@0.1.0", "data.reachable_nodes@0.1.0"],
        aliases: &["failure impact", "blocked by", "why blocked"],
    }
    "data.partial_plan@0.1.0" => "partial_plan.rs" {
        binding: stringify!(use app_components::partial_plan::partial_plan;),
        interface: "partial_plan<K: Ord + Copy>(requires: &BTreeMap<K, BTreeSet<K>>) -> Result<PartialPlan<K>, PlanError<K>>. Fields: waves: Vec<Vec<K>>, blocked: BTreeMap<K, BTreeSet<K>>.",
        name: "Plan unblocked tasks with root causes",
        purpose: "Schedule every unblocked task in its earliest dependency wave while reporting missing inputs and cycle members for each blocked task.",
        assumption: "Declare leaves as keys. Edges point to prerequisites. Ascending IDs within waves. Missing IDs appear only as causes; each reachable cycle member counts separately, including itself.",
        example: "partial_plan(&requires)",
        requires: &["data.root_blockers@0.1.0", "data.dependency_layers@0.1.0"],
        aliases: &["partial execution plan", "schedule healthy tasks", "schedule despite cycles", "schedule despite missing dependencies", "mixed invalid graph", "runnable and blocked tasks"],
    }
    "data.target_plan@0.1.0" => "target_plan.rs" {
        binding: stringify!(use app_components::target_plan::target_plan;),
        interface: "target_plan(requires: &BTreeMap<K, BTreeSet<K>>, targets: impl IntoIterator<Item = K>) -> Result<Vec<Vec<K>>, TargetFault<K>>",
        name: "Plan only requested targets",
        purpose: "Plan selected tasks with all transitive prerequisites, isolating unrelated errors.",
        assumption: "Unknown targets and missing reachable inputs share an error. Cycles outside the selected graph are ignored.",
        example: "target_plan(&graph, targets)",
        requires: &["data.dependency_slice@0.1.0", "data.cycle_plan@0.1.0"],
        aliases: &["selective build", "partial plan", "required subgraph"],
    }
}
