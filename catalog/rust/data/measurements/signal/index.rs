modules! {
    "data.linear_convolution_i32@0.1.0" => "linear_convolution_i32.rs" {
        binding: stringify!(use app_components::linear_convolution_i32::linear_convolution_i32;),
        interface: "linear_convolution_i32(signal: &[i32], kernel: &[i32], max_output: usize) -> Option<Vec<i128>>",
        name: "Linear convolution i32",
        purpose: "Compute a full discrete linear convolution of integer signal and kernel.",
        assumption: "Returns an empty result if either input is empty; output element count is bounded by the caller.",
        example: "linear_convolution_i32(&signal, &kernel, max_output)",
        requires: &[],
        aliases: &["linear convolution i32"],
    }
    "data.cross_correlation_valid@0.1.0" => "cross_correlation_valid.rs" {
        binding: stringify!(use app_components::cross_correlation_valid::cross_correlation_valid;),
        interface: "cross_correlation_valid(signal: &[i32], pattern: &[i32]) -> Option<Vec<i128>>",
        name: "Cross correlation valid",
        purpose: "Calculate the unnormalized dot product at every full pattern alignment.",
        assumption: "Pattern must be nonempty and fit entirely inside the signal.",
        example: "cross_correlation_valid(&signal, &pattern)",
        requires: &[],
        aliases: &["cross correlation valid"],
    }
    "data.moving_median_i64@0.1.0" => "moving_median_i64.rs" {
        binding: stringify!(use app_components::moving_median_i64::moving_median_i64;),
        interface: "moving_median_i64(samples: &[i64], window: std::num::NonZeroUsize) -> Vec<i64>",
        name: "Moving median i64",
        purpose: "Calculate the lower median over each full observation window.",
        assumption: "Even window lengths use the lower middle observation; no partial boundary windows.",
        example: "moving_median_i64(&samples, window)",
        requires: &[],
        aliases: &["moving median i64"],
    }
    "data.zero_crossing_indexes@0.1.0" => "zero_crossing_indexes.rs" {
        binding: stringify!(use app_components::zero_crossing_indexes::zero_crossing_indexes;),
        interface: "zero_crossing_indexes(samples: &[i64]) -> Vec<usize>",
        name: "Zero crossing indexes",
        purpose: "Identify sign changes in a series, ignoring intervening zero observations.",
        assumption: "Reports the first nonzero index with a sign opposite to the prior nonzero sample.",
        example: "zero_crossing_indexes(&samples)",
        requires: &[],
        aliases: &["zero crossing indexes"],
    }
    "data.strict_local_extrema@0.1.0" => "strict_local_extrema.rs" {
        binding: stringify!(use app_components::strict_local_extrema::strict_local_extrema;),
        interface: "strict_local_extrema(samples: &[i64]) -> Vec<(usize, bool)>",
        name: "Strict local extrema",
        purpose: "Locate strict interior local maxima and minima.",
        assumption: "Returns `(index, is_maximum)`; equal adjacent values cannot form strict extrema.",
        example: "strict_local_extrema(&samples)",
        requires: &[],
        aliases: &["strict local extrema"],
    }
    "data.plateau_peak_ranges@0.1.0" => "plateau_peak_ranges.rs" {
        binding: stringify!(use app_components::plateau_peak_ranges::plateau_peak_ranges;),
        interface: "plateau_peak_ranges(samples: &[i64]) -> Vec<std::ops::Range<usize>>",
        name: "Plateau peak ranges",
        purpose: "Locate maximal flat plateaus strictly higher than the preceding and following samples.",
        assumption: "Single-point peaks are included; boundary plateaus are excluded.",
        example: "plateau_peak_ranges(&samples)",
        requires: &[],
        aliases: &["plateau peak ranges"],
    }
    "data.integer_signal_energy@0.1.0" => "integer_signal_energy.rs" {
        binding: stringify!(use app_components::integer_signal_energy::integer_signal_energy;),
        interface: "integer_signal_energy(samples: &[i32]) -> u128",
        name: "Integer signal energy",
        purpose: "Calculate total squared energy of signed integer samples.",
        assumption: "All samples use the same unit; empty input gives zero.",
        example: "integer_signal_energy(&samples)",
        requires: &[],
        aliases: &["integer signal energy"],
    }
    "data.quantize_signal@0.1.0" => "quantize_signal.rs" {
        binding: stringify!(use app_components::quantize_signal::quantize_signal;),
        interface: "quantize_signal(value: i64, step: std::num::NonZeroU32) -> Option<i64>",
        name: "Quantize signal",
        purpose: "Quantize a signed measurement to the nearest multiple of a positive step.",
        assumption: "Ties move away from zero; returns None if the rounded value exceeds i64.",
        example: "quantize_signal(value, step)",
        requires: &[],
        aliases: &["quantize signal"],
    }
    "data.sign_run_sums@0.1.0" => "sign_run_sums.rs" {
        binding: stringify!(use app_components::sign_run_sums::sign_run_sums;),
        interface: "sign_run_sums(samples: &[i64]) -> Vec<i128>",
        name: "Sign run sums",
        purpose: "Sum maximal contiguous runs of the same sign, treating zero as a separate sign.",
        assumption: "Every sample belongs to exactly one run, and order is preserved.",
        example: "sign_run_sums(&samples)",
        requires: &[],
        aliases: &["sign run sums"],
    }
}
