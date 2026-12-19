modules! {
    "data.shortest_routes@0.1.0" => "shortest_routes.rs" {
        binding: stringify!(use app_components::shortest_routes::shortest_routes;),
        interface: "shortest_routes(edges: &BTreeMap<K, BTreeSet<K>>, start: K, end: K) -> Vec<BTreeSet<K>>",
        name: "All shortest route nodes",
        purpose: "Find every node on any shortest directed route between two nodes.",
        assumption: "Return ordered layers from start through destination. No layers for disconnected endpoints.",
        example: "shortest_routes(&edges, start, end)",
        requires: &["data.dependency_fronts@0.1.0"],
        aliases: &["shortest path dag", "alternative paths", "equal length routes"],
    }
    "data.path_corridor@0.1.0" => "path_corridor.rs" {
        binding: stringify!(use app_components::path_corridor::path_corridor;),
        interface: "path_corridor(edges: &BTreeMap<K, BTreeSet<K>>, sources: impl IntoIterator<Item = K>, sinks: impl IntoIterator<Item = K>) -> BTreeSet<K>",
        name: "Directed path corridor",
        purpose: "Find every node reachable from a start that can also reach a destination.",
        assumption: "Includes endpoints and detours on cycles. Walks may revisit nodes.",
        example: "path_corridor(&edges, sources, sinks)",
        requires: &["data.reverse_dependencies@0.1.0", "data.reachable_nodes@0.1.0"],
        aliases: &["between roots and targets", "reachable subgraph", "all walks"],
    }
    "data.common_inputs@0.1.0" => "common_inputs.rs" {
        binding: stringify!(use app_components::common_inputs::common_inputs;),
        interface: "common_inputs(requires: &BTreeMap<K, BTreeSet<K>>, roots: impl IntoIterator<Item = K>) -> BTreeSet<K>",
        name: "Shared transitive prerequisites",
        purpose: "Find prerequisites reachable from every requested graph root.",
        assumption: "Each root counts as reachable from itself. No roots yield an empty set.",
        example: "common_inputs(&requires, targets)",
        requires: &["data.reachable_nodes@0.1.0"],
        aliases: &["dependency intersection", "common ancestors", "shared dependencies"],
    }
    "data.dependency_fronts@0.1.0" => "dependency_fronts.rs" {
        binding: stringify!(use app_components::dependency_fronts::dependency_fronts;),
        interface: "dependency_fronts(edges: &BTreeMap<K, BTreeSet<K>>, goals: impl IntoIterator<Item = K>) -> Vec<BTreeSet<K>>",
        name: "Prerequisite depth layers",
        purpose: "Find all prerequisites by minimum edge distance from a set of goals.",
        assumption: "First layer is the deduplicated goals. Missing inputs are leaves. Visit cyclic nodes once.",
        example: "dependency_fronts(&edges, [task])",
        requires: &["data.bounded_distances@0.1.0"],
        aliases: &["breadth first traversal", "minimum distance", "dependency depth"],
    }
}
