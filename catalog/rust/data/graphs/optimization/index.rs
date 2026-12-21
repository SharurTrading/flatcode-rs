modules! {
    "data.shortest_signed_distances@0.1.0" => "shortest_signed_distances.rs" {
        binding: stringify!(use app_components::shortest_signed_distances::shortest_signed_distances;),
        interface: "shortest_signed_distances(vertices,edges:&[(usize,usize,i64)],source)->Result<Vec<Option<i128>>,PathError>",
        name: "Shortest signed distances",
        purpose: "Compute shortest directed path distances with signed edge weights.",
        assumption: "Returns an absent distance for unreachable vertices; a reachable negative-weight cycle invalidates the shortest-path result. An unavailable distance table is a typed capacity failure.",
        example: "shortest_signed_distances(vertices, &edges, source)",
        requires: &[],
        aliases: &["shortest signed distances"],
    }
    "data.minimum_bottleneck_distances@0.1.0" => "minimum_bottleneck_distances.rs" {
        binding: stringify!(use app_components::minimum_bottleneck_distances::minimum_bottleneck_distances;),
        interface: "minimum_bottleneck_distances(vertices: usize, edges: &[(usize, usize, u64)], source: usize) -> Option<Vec<Option<u64>>>",
        name: "Minimum bottleneck distances",
        purpose: "Find paths minimizing the largest edge weight encountered from one source.",
        assumption: "Edges are directed and use nonnegative costs; source path has bottleneck zero; unreachable distances are absent. The caller supplies a feasible vertex count for dense adjacency and output.",
        example: "minimum_bottleneck_distances(vertices, &edges, source)",
        requires: &[],
        aliases: &["minimum bottleneck distances"],
    }
    "data.maximum_directed_flow@0.1.0" => "maximum_directed_flow.rs" {
        binding: stringify!(use app_components::maximum_directed_flow::maximum_directed_flow;),
        interface: "maximum_directed_flow(vertices,edges:&[(usize,usize,u64)],source,sink,max_cells)->Result<FlowResult,FlowError>",
        name: "Maximum directed flow",
        purpose: "Compute maximum directed flow and the source side of a minimum cut.",
        assumption: "Uses a dense residual matrix with an explicit cell budget and a fallible reservation; parallel capacities are added; source and sink must be distinct.",
        example: "maximum_directed_flow(vertices, &edges, source, sink, max_cells)",
        requires: &[],
        aliases: &["maximum directed flow"],
    }
    "data.graph_bridge_edges@0.1.0" => "graph_bridge_edges.rs" {
        binding: stringify!(use app_components::graph_bridge_edges::graph_bridge_edges;),
        interface: "graph_bridge_edges(vertices: usize, edges: &[(usize, usize)], scan_limit: usize) -> Option<Vec<usize>>",
        name: "Graph bridge edges",
        purpose: "Identify undirected edge occurrences whose removal disconnects their own endpoints.",
        assumption: "Self-loops and parallel edges are accepted; caller bounds the product of edge count and adjacency scan size. An empty graph has no bridges regardless of vertex count.",
        example: "graph_bridge_edges(vertices, &edges, scan_limit)",
        requires: &[],
        aliases: &["graph bridge edges"],
    }
    "data.dag_path_count@0.1.0" => "dag_path_count.rs" {
        binding: stringify!(use app_components::dag_path_count::dag_path_count;),
        interface: "dag_path_count(vertices: usize, edges: &[(usize,usize)], source: usize, target: usize) -> Option<u128>",
        name: "DAG path count",
        purpose: "Count directed paths from source to target in a validated acyclic graph.",
        assumption: "Parallel directed edges count as separate path choices; a zero-edge path exists from a node to itself. Rejects invalid graphs or an unrepresentable source-to-target count.",
        example: "dag_path_count(vertices, &edges, source, target)",
        requires: &["data.topological_order_unique@0.1.0"],
        aliases: &["dag path count"],
    }
    "data.dag_longest_edge_distance@0.1.0" => "dag_longest_edge_distance.rs" {
        binding: stringify!(use app_components::dag_longest_edge_distance::dag_longest_edge_distance;),
        interface: "dag_longest_edge_distance(vertices: usize, edges: &[(usize,usize,i64)], source: usize) -> Option<Vec<Option<i128>>>",
        name: "DAG longest edge distance",
        purpose: "Calculate maximum signed edge-weight sums from a source to every reachable vertex in an acyclic graph.",
        assumption: "Negative edge weights are allowed; cycles and out-of-range vertices invalidate the result. The caller supplies a feasible vertex count for dense adjacency and output.",
        example: "dag_longest_edge_distance(vertices, &edges, source)",
        requires: &["data.topological_order_unique@0.1.0"],
        aliases: &["dag longest edge distance"],
    }
}
