modules! {
    "data.merge_histograms@0.1.0" => "merge_histograms.rs" {
        binding: stringify!(use app_components::merge_histograms::merge_histograms;),
        interface: "merge_histograms(left_bounds,left,right_bounds,right)->Result<Vec<u64>,HistogramMergeError>",
        name: "Compatible histogram merging",
        purpose: "Add histogram bin counts only when bucket boundaries exactly agree and shape is valid.",
        assumption: "Bounds strictly increase and bins include one overflow bin; counters checked.",
        example: "Merge worker-local distributions without averaging percentiles.",
        requires: &[],
        aliases: &["merge bins", "combine histograms"],
    }
    "data.histogram_quantile_bin@0.1.0" => "histogram_quantile_bin.rs" {
        binding: stringify!(use app_components::histogram_quantile_bin::histogram_quantile_bin;),
        interface: "histogram_quantile_bin(bounds,bins,basis_points)->Result<Option<QuantileBin>,QuantileError>",
        name: "Histogram quantile bin",
        purpose: "Find the bucket containing the nearest-rank quantile, reporting finite upper bound or overflow.",
        assumption: "Bins have strict ascending inclusive upper bounds and one overflow bin. Quantile in basis points 1 through 10000.",
        example: "Locate a percentile's bucket without claiming an exact value.",
        requires: &[],
        aliases: &["histogram quantile", "bounded percentile"],
    }
    "data.merged_histogram_quantile@0.1.0" => "merged_histogram_quantile.rs" {
        binding: stringify!(use app_components::merged_histogram_quantile::merged_histogram_quantile;),
        interface: "merged_histogram_quantile(bounds,left,right,basis_points)->Result<Option<QuantileBin>,MergedQuantileError>",
        name: "Merged histogram quantile",
        purpose: "Merge two compatible histogram count sets, then locate their combined quantile bucket.",
        assumption: "Exact compatible bucket bounds and valid quantile rank required; counts checked before selection.",
        example: "Report a fleet-wide quantile bucket from worker counts.",
        requires: &["data.merge_histograms@0.1.0", "data.histogram_quantile_bin@0.1.0"],
        aliases: &["aggregate histogram percentile", "merged distribution"],
    }
    "data.weighted_moments@0.1.0" => "weighted_moments.rs" {
        binding: stringify!(use app_components::weighted_moments::WeightedMoments;),
        interface: "WeightedMoments::default(); observe(value,weight), merge(&other), mean()",
        name: "Mergeable weighted mean state",
        purpose: "Accumulate exact unsigned weighted sums and total weights with checked, atomic state updates.",
        assumption: "Values and weights use consistent units; mean floor; zero total weight means absent.",
        example: "Aggregate weighted measures across independent partitions.",
        requires: &[],
        aliases: &["weighted mean accumulator", "mergeable weighted sums"],
    }
    "data.weighted_quantile@0.1.0" => "weighted_quantile.rs" {
        binding: stringify!(use app_components::weighted_quantile::weighted_quantile;),
        interface: "weighted_quantile(items:&[(T,u64)],basis_points:u16)->Result<Option<&T>,WeightedQuantileError>",
        name: "Weighted nearest-rank quantile",
        purpose: "Choose a nearest-rank quantile by cumulative weight rather than repeated samples.",
        assumption: "Positive rank in basis points; zero-weight observations ignored; weights summed in widened arithmetic.",
        example: "Find latency bucket rank when samples carry multiplicities.",
        requires: &[],
        aliases: &["weighted percentile", "frequency quantile"],
    }
    "data.mean_absolute_error@0.1.0" => "mean_absolute_error.rs" {
        binding: stringify!(use app_components::mean_absolute_error::mean_absolute_error;),
        interface: "mean_absolute_error(actual:&[u64],predicted:&[u64])->Result<Option<u64>,PairError>",
        name: "Paired absolute forecast error",
        purpose: "Compute a floor mean absolute error only for equal-length observed and predicted sequences.",
        assumption: "Values in common unsigned unit; empty paired input yields absent mean; arithmetic widened.",
        example: "Compare an estimated service volume to observed volume.",
        requires: &[],
        aliases: &["forecast error", "paired difference metric"],
    }
    "data.confusion_counts@0.1.0" => "confusion_counts.rs" {
        binding: stringify!(use app_components::confusion_counts::confusion_counts;),
        interface: "confusion_counts(actual:&[bool],predicted:&[bool])->Result<ConfusionCounts,PairLength>",
        name: "Binary classification outcome counts",
        purpose: "Count all four observed and predicted boolean combinations, rejecting unequal vector lengths.",
        assumption: "Actual and predicted values align by position; true denotes caller-defined positive outcome.",
        example: "Evaluate a binary incident-alert classifier against reviewed outcomes.",
        requires: &[],
        aliases: &["confusion matrix", "classification report"],
    }
    "data.classification_rates@0.1.0" => "classification_rates.rs" {
        binding: stringify!(use app_components::classification_rates::classification_rates;),
        interface: "classification_rates(counts:&ConfusionCounts)->ClassificationRates",
        name: "Precision and recall report",
        purpose: "Compute precision and recall in floor basis points, preserving undefined ratios.",
        assumption: "Counts describe disjoint observations; absent denominator results in None; no unpaired rows.",
        example: "Compare incident alert quality across reports.",
        requires: &["data.confusion_counts@0.1.0"],
        aliases: &["precision recall", "classification precision"],
    }
}
