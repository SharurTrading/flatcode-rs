modules! {
    "data.strong_components@0.1.0" => "strong_components.rs" {
        binding: stringify!(use app_components::strong_components::strong_components;),
        interface: "strong_components(edges: &BTreeMap<K, BTreeSet<K>>) -> Vec<BTreeSet<K>>",
        name: "Strongly connected components",
        purpose: "Partition a directed graph into maximal mutually reachable groups without recursion.",
        assumption: "Include isolated and target-only nodes. Groups follow source to sink order.",
        example: "strong_components(&edges)",
        requires: &["data.reverse_dependencies@0.1.0"],
        aliases: &["kosaraju", "scc", "iterative SCC", "dependency graph SCC", "SCCs in directed graphs", "directed graph cycles"],
    }
    "data.cycle_members@0.1.0" => "cycle_members.rs" {
        binding: stringify!(use app_components::cycle_members::cycle_members;),
        interface: "cycle_members(edges: &BTreeMap<K, BTreeSet<K>>) -> BTreeSet<K>",
        name: "Exact cycle members",
        purpose: "Identify nodes that belong to directed cycles, excluding downstream consumers.",
        assumption: "Count self loops. Missing targets have no outgoing edges.",
        example: "cycle_members(&requires)",
        requires: &["data.strong_components@0.1.0"],
        aliases: &["cyclic tasks", "exclude blocked dependents", "cycle detection", "dependency cycle detection"],
    }
    "data.cycle_plan@0.1.0" => "cycle_plan.rs" {
        binding: stringify!(use app_components::cycle_plan::cycle_plan;),
        interface: "cycle_plan(requires: &BTreeMap<K, BTreeSet<K>>) -> Result<Vec<Vec<K>>, GraphFault<K>>",
        name: "Dependency waves or exact cycle members",
        purpose: "Plan parallel dependency layers with separate missing prerequisite and cycle diagnostics.",
        assumption: "Missing inputs take precedence. Blocked consumers outside cycles are excluded from errors.",
        example: "cycle_plan(&requires)",
        requires: &["data.dependency_layers@0.1.0", "data.cycle_members@0.1.0"],
        aliases: &["dependency planning", "cycle nodes", "parallel rounds", "identify cyclic tasks"],
    }
    "data.cycle_witness@0.1.0" => "cycle_witness.rs" {
        binding: stringify!(use app_components::cycle_witness::cycle_witness;),
        interface: "cycle_witness(edges: &BTreeMap<K, BTreeSet<K>>, start: K) -> Option<Vec<K>>",
        name: "Cycle path through a chosen node",
        purpose: "Show a shortest directed path back to the same task in a dependency cycle.",
        assumption: "Return both endpoints. Break ties by smallest successor. No cycle gives None.",
        example: "cycle_witness(&dependencies, task)",
        requires: &["data.shortest_chain@0.1.0"],
        aliases: &["explain circular dependency", "cycle trace", "return path"],
    }
    "data.condensation@0.1.0" => "condensation.rs" {
        binding: stringify!(use app_components::condensation::condensation;),
        interface: "condensation(edges: &BTreeMap<K, BTreeSet<K>>) -> BTreeMap<K, BTreeSet<K>>",
        name: "Condensed dependency graph",
        purpose: "Collapse mutually dependent nodes into a directed acyclic graph of groups.",
        assumption: "Each group is named by its least member. Retain target-only groups and deduplicate edges.",
        example: "condensation(&imports)",
        requires: &["data.strong_components@0.1.0"],
        aliases: &["component graph", "collapse cycles", "scc dag"],
    }
}
