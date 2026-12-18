modules! {
    "data.bounded_distances@0.1.0" => "bounded_distances.rs" {
        binding: stringify!(use app_components::bounded_distances::bounded_distances;),
        interface: "bounded_distances<K:Ord+Copy>(edges:&BTreeMap<K,BTreeSet<K>>,seeds:impl IntoIterator<Item=K>,limit:usize)->BTreeMap<K,usize>",
        name: "Bounded graph distance",
        purpose: "Find the nearest seed distance for every node reachable within a hop limit.",
        assumption: "Unweighted directed edges. Seeds are at distance zero. Missing neighbors terminate a path.",
        example: "bounded_distances(&neighbors, [start], 3)",
        requires: &[],
        aliases: &["bounded breadth first", "neighborhood search", "hops from sources"],
    }
    "data.connected_islands@0.1.0" => "connected_islands.rs" {
        binding: stringify!(use app_components::connected_islands::connected_islands;),
        interface: "connected_islands<K:Ord+Copy>(links:&BTreeMap<K,BTreeSet<K>>)->Vec<BTreeSet<K>>",
        name: "Independent graph partitions",
        purpose: "Group related nodes into weakly connected components for independent work.",
        assumption: "Direction is ignored. Includes isolated nodes and references without definitions.",
        example: "connected_islands(&links)",
        requires: &["data.reverse_dependencies@0.1.0", "data.reachable_nodes@0.1.0"],
        aliases: &["connected components", "independent subgraphs", "graph islands"],
    }
    "data.reachable_nodes@0.1.0" => "reachable_nodes.rs" {
        binding: stringify!(use app_components::reachable_nodes::reachable_nodes;),
        interface: "reachable_nodes<K: Ord + Copy>(edges: &BTreeMap<K, BTreeSet<K>>, seeds: impl IntoIterator<Item=K>) -> BTreeSet<K>",
        name: "Reachable graph nodes",
        purpose: "Follow every outgoing edge from one or more starting nodes, including the starts.",
        assumption: "Missing adjacency is a leaf. Cycles and repeated paths visit each node once.",
        example: "reachable_nodes(&edges, [root])",
        requires: &[],
        aliases: &["transitive closure", "reachable dependencies", "graph traversal"],
    }
    "data.shortest_chain@0.1.0" => "shortest_chain.rs" {
        binding: stringify!(use app_components::shortest_chain::shortest_chain;),
        interface: "shortest_chain<K: Ord + Copy>(edges:&BTreeMap<K,BTreeSet<K>>,start:K,target:K)->Option<Vec<K>>",
        name: "Shortest dependency chain",
        purpose: "Explain why a target is included using a shortest path through directed edges.",
        assumption: "Unweighted edges. Visit smaller neighbors first to resolve ties. Includes both endpoints.",
        example: "shortest_chain(&imports, root, dependency)",
        requires: &[],
        aliases: &["why installed", "path between nodes", "breadth first path"],
    }
}
