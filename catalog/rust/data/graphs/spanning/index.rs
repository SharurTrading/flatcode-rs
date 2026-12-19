modules! {
    "data.disjoint_sets@0.1.0" => "disjoint_sets.rs" {
        binding: stringify!(use app_components::disjoint_sets::DisjointSets;),
        interface: "DisjointSets::new(count: usize), merge(left: usize, right: usize) -> Result<bool, UnknownElement>, representative(element: usize) -> Result<usize, UnknownElement>, component_size(element: usize) -> Result<usize, UnknownElement>, component_count() -> usize",
        name: "Incremental disjoint sets",
        purpose: "Maintain component membership as undirected connections are added, detecting repeated or cyclic merges.",
        assumption: "Fixed universe 0..count. Roots may change after merges. Reserve memory proportional to count.",
        example: "Join neighboring cells while tracking the number and sizes of connected regions.",
        requires: &[],
        aliases: &["union find", "DSU", "disjoint set union", "incremental connectivity", "component size"],
    }
    "data.minimum_spanning_forest@0.1.0" => "minimum_spanning_forest.rs" {
        binding: stringify!(use app_components::minimum_spanning_forest::minimum_spanning_forest;),
        interface: "minimum_spanning_forest(vertices: usize, edges: &[(usize, usize, u64)]) -> Result<SpanningForest, ForestError>",
        name: "Minimum spanning forest",
        purpose: "Choose least-cost links that span every connected component without introducing a cycle.",
        assumption: "Undirected weighted edges over 0..vertices. Returns original edge indices in weight and input order, exact u128 total, and count including isolated vertices. Memory proportional to vertices and edges.",
        example: "Find the cable links needed to connect a collection of sites where possible.",
        requires: &["data.disjoint_sets@0.1.0"],
        aliases: &["Kruskal algorithm", "Kruskal", "MST", "minimum spanning tree", "minimal network", "least cost connectivity"],
    }
    "data.single_link_clusters@0.1.0" => "single_link_clusters.rs" {
        binding: stringify!(use app_components::single_link_clusters::single_link_clusters;),
        interface: "single_link_clusters(vertices: usize, edges: &[(usize, usize, u64)], clusters: usize) -> Result<Vec<Vec<usize>>, ClusterError>",
        name: "Single-link clustering",
        purpose: "Group vertices into a fixed number of clusters by joining the cheapest available links.",
        assumption: "Undirected dissimilarity edges over 0..vertices. Reject impossible counts and disconnected graphs that require more clusters. Ties follow input edge order. Requires graph-sized memory.",
        example: "Group locations by low-cost connections while leaving expensive connections between clusters.",
        requires: &["data.disjoint_sets@0.1.0", "data.minimum_spanning_forest@0.1.0"],
        aliases: &["agglomerative clustering", "hierarchical single linkage", "cut spanning tree"],
    }
}
