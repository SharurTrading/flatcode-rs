modules! {
    "data.median_absolute_deviation@0.1.0" => "median_absolute_deviation.rs" {
        binding: stringify!(use app_components::median_absolute_deviation::median_absolute_deviation;),
        interface: "median_absolute_deviation(values: &[i64]) -> Option<u64>",
        name: "Median absolute deviation",
        purpose: "Calculate a lower-median absolute deviation from the lower median.",
        assumption: "Uses exact integer values and the lower of two middle values for even sample counts.",
        example: "median_absolute_deviation(&values)",
        requires: &[],
        aliases: &["median absolute deviation"],
    }
    "data.trimmed_integer_mean@0.1.0" => "trimmed_integer_mean.rs" {
        binding: stringify!(use app_components::trimmed_integer_mean::trimmed_integer_mean;),
        interface: "trimmed_integer_mean(values: &[i64], trim_each_end: usize) -> Option<i64>",
        name: "Trimmed integer mean",
        purpose: "Compute the integer arithmetic mean after trimming equally many extreme observations from both ends.",
        assumption: "Truncates the mean toward zero; at least one observation must remain.",
        example: "trimmed_integer_mean(&values, trim_each_end)",
        requires: &[],
        aliases: &["trimmed integer mean"],
    }
    "data.midhinge@0.1.0" => "midhinge.rs" {
        binding: stringify!(use app_components::midhinge::midhinge;),
        interface: "midhinge(values: &[i64]) -> Option<i64>",
        name: "Midhinge",
        purpose: "Compute a robust integer midhinge using medians of the lower and upper halves.",
        assumption: "For odd lengths the central observation is excluded from each half; medians and result round toward zero.",
        example: "midhinge(&values)",
        requires: &[],
        aliases: &["midhinge"],
    }
    "data.interquartile_range@0.1.0" => "interquartile_range.rs" {
        binding: stringify!(use app_components::interquartile_range::interquartile_range;),
        interface: "interquartile_range(values: &[i64]) -> Option<u64>",
        name: "Interquartile range",
        purpose: "Compute the distance between lower-median hinges of the sorted halves.",
        assumption: "For odd lengths excludes the middle observation; requires at least two observations.",
        example: "interquartile_range(&values)",
        requires: &[],
        aliases: &["interquartile range"],
    }
    "data.root_mean_square_error_floor@0.1.0" => "root_mean_square_error_floor.rs" {
        binding: stringify!(use app_components::root_mean_square_error_floor::root_mean_square_error_floor;),
        interface: "root_mean_square_error_floor(actual: &[i32], expected: &[i32]) -> Option<u64>",
        name: "Root mean square error floor",
        purpose: "Calculate the floor of the root mean square error for equal-length integer samples.",
        assumption: "Rejects empty samples or length mismatches; uses widened integer squared errors.",
        example: "root_mean_square_error_floor(&actual, &expected)",
        requires: &[],
        aliases: &["root mean square error floor"],
    }
    "data.concordant_pair_counts@0.1.0" => "concordant_pair_counts.rs" {
        binding: stringify!(use app_components::concordant_pair_counts::concordant_pair_counts;),
        interface: "concordant_pair_counts(left: &[i64], right: &[i64]) -> Option<(u128, u128, u128)>",
        name: "Concordant pair counts",
        purpose: "Count concordant, discordant and tied observation pairs across two paired sequences.",
        assumption: "Equal values in either sequence produce tied pairs; samples must have equal lengths.",
        example: "concordant_pair_counts(&left, &right)",
        requires: &[],
        aliases: &["concordant pair counts"],
    }
    "data.rank_average_twice@0.1.0" => "rank_average_twice.rs" {
        binding: stringify!(use app_components::rank_average_twice::rank_average_twice;),
        interface: "rank_average_twice<T: Ord>(values: &[T]) -> Vec<u128>",
        name: "Rank average twice",
        purpose: "Assign each observation twice its one-based average rank, with tied values sharing a rank.",
        assumption: "Ranks ascend by value; output preserves observation positions.",
        example: "rank_average_twice(&values)",
        requires: &[],
        aliases: &["rank average twice"],
    }
    "data.fraction_above_threshold@0.1.0" => "fraction_above_threshold.rs" {
        binding: stringify!(use app_components::fraction_above_threshold::fraction_above_threshold;),
        interface: "fraction_above_threshold(values: &[i64], threshold: i64) -> Option<(usize, usize)>",
        name: "Fraction above threshold",
        purpose: "Return an exact rational count of observations strictly above a threshold.",
        assumption: "Denominator is sample size; equality does not count; empty input has no rate.",
        example: "fraction_above_threshold(&values, threshold)",
        requires: &[],
        aliases: &["fraction above threshold"],
    }
    "data.aggregate_confusion_matrix@0.1.0" => "aggregate_confusion_matrix.rs" {
        binding: stringify!(use app_components::aggregate_confusion_matrix::aggregate_confusion_matrix;),
        interface: "aggregate_confusion_matrix<const N: usize>(pairs: &[(usize, usize)]) -> Option<[[u64; N]; N]>",
        name: "Aggregate confusion matrix",
        purpose: "Create a fixed-size multiclass confusion matrix from expected and observed class pairs.",
        assumption: "Both class indexes must be in zero through N-exclusive; count overflow is rejected.",
        example: "aggregate_confusion_matrix(&pairs)",
        requires: &[],
        aliases: &["aggregate confusion matrix"],
    }
    "data.jaccard_counts@0.1.0" => "jaccard_counts.rs" {
        binding: stringify!(use app_components::jaccard_counts::jaccard_counts;),
        interface: "jaccard_counts<T: Ord>(left: &[T], right: &[T]) -> (usize, usize)",
        name: "Jaccard counts",
        purpose: "Return exact intersection and union cardinalities of two sets of observations.",
        assumption: "Repeated observations count once; two empty sets yield zero intersection and union.",
        example: "jaccard_counts(&left, &right)",
        requires: &[],
        aliases: &["jaccard counts"],
    }
    "data.multiset_intersection_count@0.1.0" => "multiset_intersection_count.rs" {
        binding: stringify!(use app_components::multiset_intersection_count::multiset_intersection_count;),
        interface: "multiset_intersection_count<T: Ord>(left: &[T], right: &[T]) -> usize",
        name: "Multiset intersection count",
        purpose: "Count shared occurrences of two collections taking item multiplicity into account.",
        assumption: "An item contributes at most the minimum of its two occurrence counts.",
        example: "multiset_intersection_count(&left, &right)",
        requires: &[],
        aliases: &["multiset intersection count"],
    }
    "data.isotonic_integer_blocks@0.1.0" => "isotonic_integer_blocks.rs" {
        binding: stringify!(use app_components::isotonic_integer_blocks::isotonic_integer_blocks;),
        interface: "isotonic_integer_blocks(samples:&[(i32,NonZeroU32)])->Option<Vec<IsotonicBlock>>",
        name: "Isotonic integer blocks",
        purpose: "Fit nondecreasing weighted means to ordered observations using adjacent-violator pooling.",
        assumption: "Every sample has a positive weight; output blocks are contiguous and expressed as exact weighted sums over positive weight sums.",
        example: "isotonic_integer_blocks(&samples)",
        requires: &[],
        aliases: &["isotonic integer blocks"],
    }
    "data.total_pairwise_absolute_distance@0.1.0" => "total_pairwise_absolute_distance.rs" {
        binding: stringify!(use app_components::total_pairwise_absolute_distance::total_pairwise_absolute_distance;),
        interface: "total_pairwise_absolute_distance(values: &[i64]) -> Option<u128>",
        name: "Total pairwise absolute distance",
        purpose: "Sum absolute differences over all unordered observation pairs using a sorted prefix accumulation.",
        assumption: "Repeated values contribute zero difference to each other; checked widened arithmetic rejects unrepresentable totals.",
        example: "total_pairwise_absolute_distance(&values)",
        requires: &[],
        aliases: &["total pairwise absolute distance"],
    }
    "data.empirical_cumulative_counts@0.1.0" => "empirical_cumulative_counts.rs" {
        binding: stringify!(use app_components::empirical_cumulative_counts::empirical_cumulative_counts;),
        interface: "empirical_cumulative_counts<T: Ord>(values: &[T]) -> Vec<(&T, usize)>",
        name: "Empirical cumulative counts",
        purpose: "Return distinct sorted observations paired with their cumulative occurrence count.",
        assumption: "Equal observations share one output point; counts use full sample multiplicity.",
        example: "empirical_cumulative_counts(&values)",
        requires: &[],
        aliases: &["empirical cumulative counts"],
    }
    "data.shortest_nonnegative_sum_span@0.1.0" => "shortest_nonnegative_sum_span.rs" {
        binding: stringify!(use app_components::shortest_nonnegative_sum_span::shortest_nonnegative_sum_span;),
        interface: "shortest_nonnegative_sum_span(values: &[u64], target: u128) -> Option<std::ops::Range<usize>>",
        name: "Shortest nonnegative sum span",
        purpose: "Find the shortest contiguous segment whose nonnegative sum reaches the target.",
        assumption: "Earlier ranges win length ties; zero target returns an empty range at zero.",
        example: "shortest_nonnegative_sum_span(&values, target)",
        requires: &[],
        aliases: &["shortest nonnegative sum span"],
    }
    "data.longest_nonnegative_sum_within@0.1.0" => "longest_nonnegative_sum_within.rs" {
        binding: stringify!(use app_components::longest_nonnegative_sum_within::longest_nonnegative_sum_within;),
        interface: "longest_nonnegative_sum_within(values: &[u64], ceiling: u128) -> std::ops::Range<usize>",
        name: "Longest nonnegative sum within",
        purpose: "Find the longest contiguous segment whose nonnegative sum is no greater than a limit.",
        assumption: "Earlier ranges win length ties; zero-valued samples may extend a zero-budget window.",
        example: "longest_nonnegative_sum_within(&values, ceiling)",
        requires: &[],
        aliases: &["longest nonnegative sum within"],
    }
}
