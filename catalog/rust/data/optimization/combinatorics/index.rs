modules! {
    "data.lexicographic_permutation_rank@0.1.0" => "lexicographic_permutation_rank.rs" {
        binding: stringify!(use app_components::lexicographic_permutation_rank::lexicographic_permutation_rank;),
        interface: "lexicographic_permutation_rank(order: &[usize]) -> Option<u64>",
        name: "Lexicographic permutation rank",
        purpose: "Determine the zero-based lexicographic rank of a complete permutation of up to 20 positions.",
        assumption: "Order must contain every index exactly once; size is bounded to keep factorial ranks representable.",
        example: "lexicographic_permutation_rank(&order)",
        requires: &["data.inverse_permutation@0.1.0"],
        aliases: &["lexicographic permutation rank"],
    }
    "data.permutation_from_rank@0.1.0" => "permutation_from_rank.rs" {
        binding: stringify!(use app_components::permutation_from_rank::permutation_from_rank;),
        interface: "permutation_from_rank(size: usize, mut rank: u64) -> Option<Vec<usize>>",
        name: "Permutation from rank",
        purpose: "Recover the permutation at a zero-based lexicographic rank.",
        assumption: "Supports sizes up to 20; ranks outside the size factorial are invalid.",
        example: "permutation_from_rank(size, rank)",
        requires: &[],
        aliases: &["permutation from rank"],
    }
    "data.next_combination_indexes@0.1.0" => "next_combination_indexes.rs" {
        binding: stringify!(use app_components::next_combination_indexes::next_combination_indexes;),
        interface: "next_combination_indexes(indexes: &mut [usize], population: usize) -> Option<bool>",
        name: "Next combination indexes",
        purpose: "Advance a strictly increasing combination of positions to the next lexicographic combination.",
        assumption: "Indexes must be distinct, sorted and within population; returns false without mutation at the final combination.",
        example: "next_combination_indexes(&mut indexes, population)",
        requires: &[],
        aliases: &["next combination indexes"],
    }
    "data.combination_rank@0.1.0" => "combination_rank.rs" {
        binding: stringify!(use app_components::combination_rank::combination_rank;),
        interface: "combination_rank(indexes: &[u32], population: u32) -> Option<u64>",
        name: "Combination rank",
        purpose: "Find the zero-based colexicographic rank of a fixed-size subset.",
        assumption: "Indexes must be strictly increasing and within a population of at most 64.",
        example: "combination_rank(&indexes, population)",
        requires: &["data.binomial_coefficient@0.1.0"],
        aliases: &["combination rank"],
    }
    "data.bounded_cartesian_indexes@0.1.0" => "bounded_cartesian_indexes.rs" {
        binding: stringify!(use app_components::bounded_cartesian_indexes::bounded_cartesian_indexes;),
        interface: "bounded_cartesian_indexes(lengths: &[usize], max_outputs: usize) -> Option<Vec<Vec<usize>>>",
        name: "Bounded cartesian indexes",
        purpose: "Enumerate Cartesian-product positions in lexicographic order subject to an output count budget.",
        assumption: "An empty set of dimensions yields one empty tuple; any zero-sized dimension yields no tuples. Unrepresentable products, exceeded tuple budgets or unavailable output storage are rejected.",
        example: "bounded_cartesian_indexes(&lengths, max_outputs)",
        requires: &[],
        aliases: &["bounded cartesian indexes"],
    }
}
