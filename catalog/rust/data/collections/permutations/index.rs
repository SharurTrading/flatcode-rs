modules! {
    "data.inverse_permutation@0.1.0" => "inverse_permutation.rs" {
        binding: stringify!(use app_components::inverse_permutation::inverse_permutation;),
        interface: "inverse_permutation(order: &[usize]) -> Option<Vec<usize>>",
        name: "Inverse permutation",
        purpose: "Compute the inverse of a complete zero-based permutation.",
        assumption: "Every index must occur exactly once in 0..length.",
        example: "inverse_permutation(&order)",
        requires: &[],
        aliases: &["inverse permutation"],
    }
    "data.compose_permutations@0.1.0" => "compose_permutations.rs" {
        binding: stringify!(use app_components::compose_permutations::compose_permutations;),
        interface: "compose_permutations(first: &[usize], second: &[usize]) -> Option<Vec<usize>>",
        name: "Compose permutations",
        purpose: "Compose two zero-based reorders so the first is applied before the second.",
        assumption: "Both must be complete valid permutations of identical length.",
        example: "compose_permutations(&first, &second)",
        requires: &["data.inverse_permutation@0.1.0"],
        aliases: &["compose permutations"],
    }
    "data.borrow_permuted@0.1.0" => "borrow_permuted.rs" {
        binding: stringify!(use app_components::borrow_permuted::borrow_permuted;),
        interface: "borrow_permuted<'a, T>(values: &'a [T], order: &[usize]) -> Option<Vec<&'a T>>",
        name: "Borrow permuted",
        purpose: "Borrow original values in a new order after validating a complete permutation.",
        assumption: "Permutation length must equal input length and every position must occur exactly once.",
        example: "borrow_permuted(&values, &order)",
        requires: &["data.inverse_permutation@0.1.0"],
        aliases: &["borrow permuted"],
    }
    "data.permutation_cycles@0.1.0" => "permutation_cycles.rs" {
        binding: stringify!(use app_components::permutation_cycles::permutation_cycles;),
        interface: "permutation_cycles(order: &[usize]) -> Option<Vec<Vec<usize>>>",
        name: "Permutation cycles",
        purpose: "Decompose a validated zero-based permutation into disjoint cycles.",
        assumption: "Cycles begin at their smallest index and appear in ascending order of their first index.",
        example: "permutation_cycles(&order)",
        requires: &["data.inverse_permutation@0.1.0"],
        aliases: &["permutation cycles"],
    }
    "data.next_lexicographic_permutation@0.1.0" => "next_lexicographic_permutation.rs" {
        binding: stringify!(use app_components::next_lexicographic_permutation::next_lexicographic_permutation;),
        interface: "next_lexicographic_permutation<T: Ord>(values: &mut [T]) -> bool",
        name: "Next lexicographic permutation",
        purpose: "Advance a sequence to the next distinct lexicographic permutation in place.",
        assumption: "Returns false without mutation for the lexicographically final ordering.",
        example: "next_lexicographic_permutation(&mut values)",
        requires: &[],
        aliases: &["next lexicographic permutation"],
    }
    "data.k_way_merge_sorted@0.1.0" => "k_way_merge_sorted.rs" {
        binding: stringify!(use app_components::k_way_merge_sorted::k_way_merge_sorted;),
        interface: "k_way_merge_sorted<'a, T: Ord>(inputs: &[&'a [T]]) -> Option<Vec<&'a T>>",
        name: "K way merge sorted",
        purpose: "Merge multiple ascending slices using a heap of current heads.",
        assumption: "All slices must be sorted; equal values retain slice order then within-slice order.",
        example: "k_way_merge_sorted(&inputs)",
        requires: &[],
        aliases: &["k way merge sorted"],
    }
    "data.stable_multiset_subtract@0.1.0" => "stable_multiset_subtract.rs" {
        binding: stringify!(use app_components::stable_multiset_subtract::stable_multiset_subtract;),
        interface: "stable_multiset_subtract<'a, T: Ord>(source: &'a [T], removed: &[T]) -> Vec<&'a T>",
        name: "Stable multiset subtract",
        purpose: "Remove at most one source occurrence for each matching removal occurrence.",
        assumption: "Removes earliest matching source occurrences; preserves relative order of survivors.",
        example: "stable_multiset_subtract(&source, &removed)",
        requires: &[],
        aliases: &["stable multiset subtract"],
    }
    "data.exact_systematic_sample_positions@0.1.0" => "exact_systematic_sample_positions.rs" {
        binding: stringify!(use app_components::exact_systematic_sample_positions::exact_systematic_sample_positions;),
        interface: "exact_systematic_sample_positions(population: usize, count: usize) -> Option<Vec<usize>>",
        name: "Exact systematic sample positions",
        purpose: "Choose a deterministic evenly spread sample of distinct positions over an index population.",
        assumption: "Sample size must not exceed population; positions use the center of equal-width rational strata rounded down.",
        example: "exact_systematic_sample_positions(population, count)",
        requires: &[],
        aliases: &["exact systematic sample positions"],
    }
    "data.apply_permutation_in_place@0.1.0" => "apply_permutation_in_place.rs" {
        binding: stringify!(use app_components::apply_permutation_in_place::apply_permutation_in_place;),
        interface: "apply_permutation_in_place<T>(values: &mut [T], order: &[usize]) -> bool",
        name: "Apply permutation in place",
        purpose: "Reorder uniquely owned values in place from a validated zero-based permutation.",
        assumption: "Order maps each output position to an original position; invalid orders return false without changing values.",
        example: "apply_permutation_in_place(&mut values, &order)",
        requires: &["data.inverse_permutation@0.1.0"],
        aliases: &["apply permutation in place"],
    }
    "data.stable_sort_permutation@0.1.0" => "stable_sort_permutation.rs" {
        binding: stringify!(use app_components::stable_sort_permutation::stable_sort_permutation;),
        interface: "stable_sort_permutation<T: Ord>(values: &[T]) -> Vec<usize>",
        name: "Stable sort permutation",
        purpose: "Calculate original indexes arranged by ascending value with original-position tie breaking.",
        assumption: "Values remain borrowed and unchanged; equal values retain input order.",
        example: "stable_sort_permutation(&values)",
        requires: &[],
        aliases: &["stable sort permutation"],
    }
}
