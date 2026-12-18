modules! {
    "data.affected_consumers@0.1.0" => "affected_consumers.rs" {
        binding: stringify!(use app_components::affected_consumers::affected_consumers;),
        interface: "affected_consumers<K:Ord+Copy>(requires:&BTreeMap<K,BTreeSet<K>>,changes:impl IntoIterator<Item=K>)->BTreeSet<K>",
        name: "Change impact across dependencies",
        purpose: "Invalidate changed modules and all downstream consumers without invalidating siblings.",
        assumption: "Input edges go from consumers to prerequisites. Unknown changed IDs remain in the result.",
        example: "affected_consumers(&imports, [changed_pin])",
        requires: &["data.reverse_dependencies@0.1.0", "data.reachable_nodes@0.1.0"],
        aliases: &["incremental invalidation", "blast radius", "affected dependents"],
    }
    "data.dependency_slice@0.1.0" => "dependency_slice.rs" {
        binding: stringify!(use app_components::dependency_slice::dependency_slice;),
        interface: "dependency_slice<K:Copy+Ord>(requires:&BTreeMap<K,BTreeSet<K>>,roots:impl IntoIterator<Item=K>)->Result<BTreeMap<K,BTreeSet<K>>,BTreeSet<K>>",
        name: "Selected dependency subgraph",
        purpose: "Select only roots and their transitive inputs, rejecting every missing reference in the selected portion.",
        assumption: "Unrelated broken branches are ignored. Cycles are preserved for a planner to diagnose.",
        example: "dependency_slice(&manifest, [root])?",
        requires: &["data.reachable_nodes@0.1.0"],
        aliases: &["select subgraph", "dependency closure", "trim unused graph"],
    }
    "data.missing_dependencies@0.1.0" => "missing_dependencies.rs" {
        binding: stringify!(use app_components::missing_dependencies::missing_dependencies;),
        interface: "missing_dependencies<K:Ord+Copy>(requires:&BTreeMap<K,BTreeSet<K>>)->BTreeMap<K,BTreeSet<K>>",
        name: "Unresolved dependency diagnostics",
        purpose: "List every undeclared prerequisite with all direct referring nodes.",
        assumption: "Every declared node, including leaves, must appear as a key.",
        example: "missing_dependencies(&manifest)",
        requires: &["data.reverse_dependencies@0.1.0"],
        aliases: &["missing imports", "dangling references", "unresolved graph edges"],
    }
    "data.redundant_edges@0.1.0" => "redundant_edges.rs" {
        binding: stringify!(use app_components::redundant_edges::redundant_edges;),
        interface: "redundant_edges<K:Ord+Copy>(requires:&BTreeMap<K,BTreeSet<K>>)->Result<Vec<(K,K)>,PlanError<K>>",
        name: "Redundant dependency audit",
        purpose: "Find direct prerequisites already implied by another path without changing the graph.",
        assumption: "Only valid directed acyclic graphs. Applicability depends on edges carrying ordering alone.",
        example: "redundant_edges(&requires)?",
        requires: &["data.dependency_layers@0.1.0", "data.reachable_nodes@0.1.0"],
        aliases: &["transitive reduction", "redundant graph links", "audit task edges"],
    }
    "data.reverse_dependencies@0.1.0" => "reverse_dependencies.rs" {
        binding: stringify!(use app_components::reverse_dependencies::reverse_dependencies;),
        interface: "reverse_dependencies<K:Ord+Copy>(requires:&BTreeMap<K,BTreeSet<K>>)->BTreeMap<K,BTreeSet<K>>",
        name: "Reverse dependency index",
        purpose: "Map each prerequisite to its direct consumers, retaining isolated nodes and missing targets.",
        assumption: "The input maps consumers to prerequisites. Self edges are preserved.",
        example: "reverse_dependencies(&imports)",
        requires: &[],
        aliases: &["reverse graph", "dependents index", "incoming edges"],
    }
}
