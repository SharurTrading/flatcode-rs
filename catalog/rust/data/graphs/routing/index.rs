modules! {
    "data.weighted_route@0.1.0" => "weighted_route.rs" {
        binding: stringify!(use app_components::weighted_route::weighted_route;),
        interface: "weighted_route(adjacency: &[Vec<(usize, u64)>], start: usize, target: usize) -> Result<Option<WeightedRoute>, RouteError>",
        name: "Minimum-cost weighted route",
        purpose: "Find a least-cost directed path from one source to one target, including its vertices and exact accumulated weight.",
        assumption: "Nonnegative weights in a consistent caller-chosen unit. Adjacency row is source; edge is (destination, cost). Retains first equal-cost route discovered. Includes both endpoints and reports unreachable distinctly. Validates all edges, then searches until the target is settled or the heap is empty. Worst-case O(V + E log(E+1)) work and O(V + E) memory for V vertices and E edges, including path reconstruction.",
        example: "Choose the least costly route between two numbered stops.",
        requires: &[],
        aliases: &["Dijkstra algorithm", "weighted shortest path", "least cost path", "route reconstruction", "source to target", "path between two vertices", "single destination path", "path to one target"],
    }
    "data.weighted_distances@0.1.0" => "weighted_distances.rs" {
        binding: stringify!(use app_components::weighted_distances::weighted_distances;),
        interface: "weighted_distances<E>(adjacency: &[Vec<E>], start: usize, project: impl Fn(&E) -> (usize, u64)) -> Result<Vec<Option<u128>>, DistanceError>",
        name: "Single-source weighted distances",
        purpose: "One source to many destinations. Run Dijkstra once, then look up each cost by vertex.",
        assumption: "Stable projection to (destination, u64 cost). Same units throughout. Start costs zero. None means unreachable. Checks every edge. DistanceError: UnknownVertex(usize), InvalidEdge { from, edge_index, to }, CostOverflow. O(V + E log(E+1)) time, O(V + E) space for constant-time projection.",
        example: "Compute shortest distances from one depot to every numbered stop once, then look up each requested destination by index.",
        requires: &[],
        aliases: &["one to many shortest paths", "single source shortest paths", "one source many destinations", "shortest path distances", "graph distances from one source", "Dijkstra distances", "one source to all vertices", "all destinations from one vertex"],
    }
    "data.heuristic_route@0.1.0" => "heuristic_route.rs" {
        binding: stringify!(use app_components::heuristic_route::heuristic_route;),
        interface: "heuristic_route(adjacency: &[Vec<(usize, u64)>], estimates: &[u64], start: usize, target: usize) -> Result<Option<WeightedRoute>, HeuristicRouteError>",
        name: "Heuristic weighted route",
        purpose: "Find a least-cost directed path guided by validated remaining-cost estimates.",
        assumption: "Nonnegative costs and estimates in matching units. One estimate per vertex, target estimate zero, each edge satisfies consistency. Memory for vertex tables and queued relaxations.",
        example: "Guide route selection toward the destination with consistent distance estimates.",
        requires: &["data.weighted_route@0.1.0"],
        aliases: &["A star", "A*", "A* search", "A* pathfinding", "informed pathfinding", "consistent heuristic"],
    }
    "data.all_pairs_costs@0.1.0" => "all_pairs_costs.rs" {
        binding: stringify!(use app_components::all_pairs_costs::all_pairs_costs;),
        interface: "all_pairs_costs(adjacency: &[Vec<(usize, i64)>]) -> Result<Vec<Vec<Option<i128>>>, PairCostError>",
        name: "All-pairs signed path costs",
        purpose: "Return a matrix of minimum signed costs for every ordered pair of vertices.",
        assumption: "Every source to every target. Signed weights in one unit. Reject negative cycles. Matrix entries are None if unreachable. O(V²) memory and O(V³ + E) work.",
        example: "Compare minimum transfer costs across every pair of nodes when individual links can apply credits.",
        requires: &[],
        aliases: &["Floyd Warshall", "distance matrix", "all pairs shortest paths", "negative weighted edges", "every pair", "all sources to all destinations"],
    }
}
