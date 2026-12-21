modules! {
    "data.maximum_bipartite_matching@0.1.0" => "maximum_bipartite_matching.rs" {
        binding: stringify!(use app_components::maximum_bipartite_matching::maximum_bipartite_matching;),
        interface: "maximum_bipartite_matching(left_size: usize, right_size: usize, edges: &[(usize, usize)]) -> Option<Vec<(usize, usize)>>",
        name: "Maximum bipartite matching",
        purpose: "Find a maximum-cardinality one-to-one matching using augmenting paths.",
        assumption: "Visit left vertices in ascending order and their neighbors in input order. Duplicate edges are allowed. Out-of-range indexes return None.",
        example: "maximum_bipartite_matching(workers.len(), tasks.len(), &eligible)",
        requires: &[],
        aliases: &["one to one assignment", "augmenting paths"],
    }
}
