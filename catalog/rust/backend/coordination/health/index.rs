modules! {
    "backend.rolling_failure_window@0.1.0" => "rolling_failure_window.rs" {
        binding: stringify!(use app_components::rolling_failure_window::RollingFailureWindow;),
        interface: "RollingFailureWindow::new(sample_count, width), record(now, failed), counts(now) -> Result<FailureCounts, ReversedClock>",
        name: "Bounded sliding failure sample window",
        purpose: "Retain recent sampled outcomes up to a count and time bound while rejecting backwards timestamps.",
        assumption: "One caller clock, repeated timestamps allowed; outcomes age out at the width boundary.",
        example: "Compute a recent failure ratio for availability decisions.",
        requires: &[],
        aliases: &["sliding failure window", "recent failure count", "health sample window", "rolling operation outcomes"],
    }
    "backend.fault_threshold@0.1.0" => "fault_threshold.rs" {
        binding: stringify!(use app_components::fault_threshold::fault_threshold;),
        interface: "fault_threshold(counts: FailureCounts, minimum, numerator, denominator) -> Result<SampleHealth, InvalidFaultRatio>",
        name: "Exact sampled failure ratio threshold",
        purpose: "Classify sample-based health using a minimum sample count and exact inclusive rational failure threshold.",
        assumption: "Counts describe one sample set; numerator at most denominator, and denominator and minimum count positive.",
        example: "Open a policy gate when recent failures meet a chosen ratio.",
        requires: &["backend.rolling_failure_window@0.1.0"],
        aliases: &["failure percentage", "failure threshold ratio", "sampled health", "error rate threshold"],
    }
}
