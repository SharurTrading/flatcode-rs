modules! {
    "data.bipartition_graph@0.1.0" => "bipartition_graph.rs" {
        binding: stringify!(use app_components::bipartition_graph::bipartition_graph;),
        interface: "bipartition_graph(vertices: usize, edges: &[(usize, usize)]) -> Result<Option<Vec<bool>>,BipartitionError>",
        name: "Bipartition graph",
        purpose: "Partition an undirected graph into two colors so every edge connects opposite colors.",
        assumption: "Odd cycles produce a valid absent coloring; invalid endpoints and unavailable storage produce typed errors.",
        example: "bipartition_graph(vertices, &edges)",
        requires: &[],
        aliases: &["bipartition graph"],
    }
    "data.undirected_degrees@0.1.0" => "undirected_degrees.rs" {
        binding: stringify!(use app_components::undirected_degrees::undirected_degrees;),
        interface: "undirected_degrees(vertices: usize, edges: &[(usize, usize)]) -> Option<Vec<usize>>",
        name: "Undirected degrees",
        purpose: "Count incident edges of every vertex in an undirected multigraph.",
        assumption: "Parallel edges count separately and a self-loop contributes two to its vertex degree. Invalid endpoints or unavailable vertex-table storage return None.",
        example: "undirected_degrees(vertices, &edges)",
        requires: &[],
        aliases: &["undirected degrees"],
    }
    "data.directed_edge_degrees@0.1.0" => "directed_edge_degrees.rs" {
        binding: stringify!(use app_components::directed_edge_degrees::directed_edge_degrees;),
        interface: "directed_edge_degrees(vertices: usize, edges: &[(usize, usize)]) -> Option<Vec<(usize, usize)>>",
        name: "Directed edge degrees",
        purpose: "Count incoming and outgoing arcs per vertex in a directed multigraph.",
        assumption: "Returns (incoming, outgoing) counts; loops contribute to both counts. Invalid endpoints or unavailable vertex-table storage return None.",
        example: "directed_edge_degrees(vertices, &edges)",
        requires: &[],
        aliases: &["directed edge degrees"],
    }
    "data.undirected_triangle_count@0.1.0" => "undirected_triangle_count.rs" {
        binding: stringify!(use app_components::undirected_triangle_count::undirected_triangle_count;),
        interface: "undirected_triangle_count(vertices: usize, edges: &[(usize, usize)]) -> Option<u128>",
        name: "Undirected triangle count",
        purpose: "Count distinct three-vertex triangles in a simple undirected graph.",
        assumption: "Rejects self-loops and repeated undirected edges. Only vertices incident to edges require adjacency storage.",
        example: "undirected_triangle_count(vertices, &edges)",
        requires: &[],
        aliases: &["undirected triangle count"],
    }
    "data.matching_greedy_by_priority@0.1.0" => "matching_greedy_by_priority.rs" {
        binding: stringify!(use app_components::matching_greedy_by_priority::matching_greedy_by_priority;),
        interface: "matching_greedy_by_priority(left_size: usize, right_size: usize, edges: &[(usize, usize)]) -> Option<Vec<(usize, usize)>>",
        name: "Matching greedy by priority",
        purpose: "Build a maximal bipartite matching by selecting compatible edges in supplied priority order.",
        assumption: "Edges are ordered highest priority first; result is maximal, not necessarily maximum cardinality. Storage is proportional to the claimed vertices and output edges rather than declared vertex ranges.",
        example: "matching_greedy_by_priority(left_size, right_size, &edges)",
        requires: &[],
        aliases: &["matching greedy by priority"],
    }
    "data.euler_undirected_trail@0.1.0" => "euler_undirected_trail.rs" {
        binding: stringify!(use app_components::euler_undirected_trail::euler_undirected_trail;),
        interface: "euler_undirected_trail(vertices: usize, edges: &[(usize, usize)]) -> Result<Option<Vec<usize>>,TrailError>",
        name: "Euler undirected trail",
        purpose: "Find a deterministic walk consuming every edge of an undirected multigraph exactly once.",
        assumption: "Loops and parallel edges are allowed; an empty edge collection produces an empty trail. A valid graph without a trail produces an absent result; invalid endpoints or unavailable storage produce typed errors.",
        example: "euler_undirected_trail(vertices, &edges)",
        requires: &[],
        aliases: &["euler undirected trail"],
    }
    "data.topological_order_unique@0.1.0" => "topological_order_unique.rs" {
        binding: stringify!(use app_components::topological_order_unique::topological_order_unique;),
        interface: "topological_order_unique(vertices: usize, edges: &[(usize, usize)]) -> Result<Option<(Vec<usize>,bool)>,TopologicalError>",
        name: "Topological order unique",
        purpose: "Find a deterministic topological ordering and identify whether the ordering is unique.",
        assumption: "Edges point from predecessor to successor and may repeat. Cycles produce a valid absent ordering; invalid endpoints or unavailable storage produce typed errors.",
        example: "topological_order_unique(vertices, &edges)",
        requires: &[],
        aliases: &["topological order unique", "unique topological sort"],
    }
    "data.undirected_k_core@0.1.0" => "undirected_k_core.rs" {
        binding: stringify!(use app_components::undirected_k_core::undirected_k_core;),
        interface: "undirected_k_core(vertices: usize, edges: &[(usize,usize)], minimum_degree: usize) -> Option<Vec<usize>>",
        name: "Undirected k core",
        purpose: "Find the maximal induced subgraph whose vertices each have at least the requested number of neighbors.",
        assumption: "Graph must be simple and undirected; output lists surviving node indexes in ascending order. The caller supplies a feasible vertex count for dense adjacency and output.",
        example: "undirected_k_core(vertices, &edges, minimum_degree)",
        requires: &[],
        aliases: &["undirected k core"],
    }
    "data.articulation_vertices@0.1.0" => "articulation_vertices.rs" {
        binding: stringify!(use app_components::articulation_vertices::articulation_vertices;),
        interface: "articulation_vertices(vertices: usize, edges: &[(usize,usize)], scan_limit: usize) -> Option<Vec<usize>>",
        name: "Articulation vertices",
        purpose: "Find vertices whose deletion increases the number of connected undirected components.",
        assumption: "Edges can repeat and loops are allowed; caller bounds repeated component scans by (vertices + 1) * (vertices + 2 * edges).",
        example: "articulation_vertices(vertices, &edges, scan_limit)",
        requires: &[],
        aliases: &["articulation vertices"],
    }
}
