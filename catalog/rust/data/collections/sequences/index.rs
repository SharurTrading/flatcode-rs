modules! {
    "data.inversion_count@0.1.0" => "inversion_count.rs" {
        binding: stringify!(use app_components::inversion_count::inversion_count;),
        interface: "inversion_count<T: Ord + Copy>(values: &[T]) -> u128",
        name: "Inversion count",
        purpose: "Count pairs of values that appear in reverse sorted order.",
        assumption: "Equal values are not inversions; uses merge counting with O(n log n) comparisons.",
        example: "inversion_count(&values)",
        requires: &[],
        aliases: &["inversion count"],
    }
    "data.longest_increasing_subsequence_len@0.1.0" => "longest_increasing_subsequence_len.rs" {
        binding: stringify!(use app_components::longest_increasing_subsequence_len::longest_increasing_subsequence_len;),
        interface: "longest_increasing_subsequence_len<T: Ord>(values: &[T]) -> usize",
        name: "Longest increasing subsequence len",
        purpose: "Compute the length of the longest strictly increasing subsequence.",
        assumption: "Nonadjacent elements may be selected; equal values do not extend a subsequence.",
        example: "longest_increasing_subsequence_len(&values)",
        requires: &[],
        aliases: &["longest increasing subsequence len"],
    }
    "data.max_subarray_sum@0.1.0" => "max_subarray_sum.rs" {
        binding: stringify!(use app_components::max_subarray_sum::max_subarray_sum;),
        interface: "max_subarray_sum(values: &[i64]) -> Option<(i128, std::ops::Range<usize>)>",
        name: "Max subarray sum",
        purpose: "Find a nonempty contiguous subarray with maximal integer sum.",
        assumption: "Ties use earliest start then earliest end; empty input has no subarray.",
        example: "max_subarray_sum(&values)",
        requires: &[],
        aliases: &["max subarray sum"],
    }
    "data.longest_constant_run@0.1.0" => "longest_constant_run.rs" {
        binding: stringify!(use app_components::longest_constant_run::longest_constant_run;),
        interface: "longest_constant_run<T: Eq>(values: &[T]) -> Option<std::ops::Range<usize>>",
        name: "Longest constant run",
        purpose: "Find the longest consecutive run of equal observations.",
        assumption: "Earlier runs win ties; empty input has no run.",
        example: "longest_constant_run(&values)",
        requires: &[],
        aliases: &["longest constant run"],
    }
    "data.majority_element@0.1.0" => "majority_element.rs" {
        binding: stringify!(use app_components::majority_element::majority_element;),
        interface: "majority_element<T: Eq>(values: &[T]) -> Option<&T>",
        name: "Majority element",
        purpose: "Find an element occurring in strictly more than half the positions.",
        assumption: "Verifies the cancellation candidate before returning it.",
        example: "majority_element(&values)",
        requires: &[],
        aliases: &["majority element"],
    }
    "data.longest_unique_range@0.1.0" => "longest_unique_range.rs" {
        binding: stringify!(use app_components::longest_unique_range::longest_unique_range;),
        interface: "longest_unique_range<T: Ord>(values: &[T]) -> std::ops::Range<usize>",
        name: "Longest unique range",
        purpose: "Find the longest contiguous segment containing no repeated elements.",
        assumption: "Earlier starts win ties; empty input gives an empty range.",
        example: "longest_unique_range(&values)",
        requires: &[],
        aliases: &["longest unique range"],
    }
    "data.lower_median_pair_sums@0.1.0" => "lower_median_pair_sums.rs" {
        binding: stringify!(use app_components::lower_median_pair_sums::lower_median_pair_sums;),
        interface: "lower_median_pair_sums(left: &[u32], right: &[u32]) -> Result<Option<u64>,UnsortedPairInput>",
        name: "Lower median pair sums",
        purpose: "Find the lower median of all pairwise sums without forming the Cartesian product.",
        assumption: "Both slices must be ascending; duplicate values count with multiplicity. An empty product produces a valid absent median; a descending input produces a typed error.",
        example: "lower_median_pair_sums(&left, &right)",
        requires: &[],
        aliases: &["lower median pair sums"],
    }
    "data.cyclic_shift_match@0.1.0" => "cyclic_shift_match.rs" {
        binding: stringify!(use app_components::cyclic_shift_match::cyclic_shift_match;),
        interface: "cyclic_shift_match<T: Eq>(source: &[T], target: &[T]) -> Result<Option<usize>,RotationLengthMismatch>",
        name: "Cyclic shift match",
        purpose: "Find the smallest left rotation offset transforming one sequence into another.",
        assumption: "The empty pair matches at offset zero; equal-length nonrotations produce a valid absent result and unequal lengths produce a typed error.",
        example: "cyclic_shift_match(&source, &target)",
        requires: &[],
        aliases: &["cyclic shift match"],
    }
    "data.prefix_function@0.1.0" => "prefix_function.rs" {
        binding: stringify!(use app_components::prefix_function::prefix_function;),
        interface: "prefix_function<T: Eq>(pattern: &[T]) -> Vec<usize>",
        name: "Prefix function",
        purpose: "Compute longest proper prefix also matching a suffix at each pattern position.",
        assumption: "Each entry is strictly shorter than the represented prefix.",
        example: "prefix_function(&pattern)",
        requires: &[],
        aliases: &["prefix function"],
    }
    "data.smallest_missing_positive@0.1.0" => "smallest_missing_positive.rs" {
        binding: stringify!(use app_components::smallest_missing_positive::smallest_missing_positive;),
        interface: "smallest_missing_positive(values: &[u64]) -> Option<u64>",
        name: "Smallest missing positive",
        purpose: "Find the smallest positive integer not present in a set of observations.",
        assumption: "Zero and duplicate values do not occupy positive identifiers.",
        example: "smallest_missing_positive(&values)",
        requires: &[],
        aliases: &["smallest missing positive"],
    }
    "data.first_difference@0.1.0" => "first_difference.rs" {
        binding: stringify!(use app_components::first_difference::first_difference;),
        interface: "first_difference<T: PartialEq>(left: &[T], right: &[T]) -> Option<usize>",
        name: "First difference",
        purpose: "Find the first mismatched position including a length difference.",
        assumption: "Returns None for exactly equal sequences.",
        example: "first_difference(&left, &right)",
        requires: &[],
        aliases: &["first difference"],
    }
}
