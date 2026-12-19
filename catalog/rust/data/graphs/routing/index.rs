modules! {
    "data.weighted_route@0.1.0" => "weighted_route.rs" {
        binding: stringify!(use app_components::weighted_route::weighted_route;),
        interface: "weighted_route(adjacency: &[Vec<(usize, u64)>], start: usize, target: usize) -> Result<Option<WeightedRoute>, RouteError>",
        name: "Minimum-cost weighted route",
        purpose: "Find a least-cost directed path and its exact accumulated weight.",
        assumption: "Nonnegative weights. Adjacency row is source; edge is (destination, cost). Retains first equal-cost route discovered. Includes both endpoints and reports unreachable distinctly. Memory for vertex tables and queued relaxations.",
        example: "Choose the least costly route between two numbered stops.",
        requires: &[],
        aliases: &["Dijkstra algorithm", "weighted shortest path", "least cost path", "route reconstruction"],
    }
    "data.heuristic_route@0.1.0" => "heuristic_route.rs" {
        binding: stringify!(use app_components::heuristic_route::heuristic_route;),
        interface: "heuristic_route(adjacency: &[Vec<(usize, u64)>], estimates: &[u64], start: usize, target: usize) -> Result<Option<WeightedRoute>, HeuristicRouteError>",
        name: "Heuristic weighted route",
        purpose: "Find a least-cost directed path guided by validated remaining-cost estimates.",
        assumption: "Nonnegative costs and estimates in matching units. One estimate per vertex, target estimate zero, each edge satisfies consistency. Memory for vertex tables and queued relaxations.",
        example: "Guide route selection toward the destination with consistent distance estimates.",
        requires: &["data.weighted_route@0.1.0"],
        aliases: &["A star", "A* search", "informed pathfinding", "consistent heuristic"],
    }
    "data.all_pairs_costs@0.1.0" => "all_pairs_costs.rs" {
        binding: stringify!(use app_components::all_pairs_costs::all_pairs_costs;),
        interface: "all_pairs_costs(adjacency: &[Vec<(usize, i64)>]) -> Result<Vec<Vec<Option<i128>>>, PairCostError>",
        name: "All-pairs signed path costs",
        purpose: "Compute the minimum path cost for every ordered pair even with negative edge weights.",
        assumption: "Directed numbered vertices. Reject any negative cycle. Unreachable matrix entries are None. Caller budgets quadratic matrix memory and cubic work.",
        example: "Compare minimum transfer costs across every pair of nodes when individual links can apply credits.",
        requires: &[],
        aliases: &["Floyd Warshall", "distance matrix", "all pairs shortest paths", "negative weighted edges"],
    }
}
