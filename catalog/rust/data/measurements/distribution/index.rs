modules! {
    "data.bucket_counts@0.1.0" => "bucket_counts.rs" {
        binding: stringify!(use app_components::bucket_counts::bucket_counts;),
        interface: "bucket_counts<T:Ord>(samples:&[T],limits:&[T])->Option<Vec<usize>>",
        name: "Inclusive histogram bins",
        purpose: "Bucket numeric observations by sorted upper limits with an explicit overflow bin.",
        assumption: "Limits must be strictly increasing. Each observation contributes once. Last bin counts values above the final limit.",
        example: "bucket_counts(&latencies, &[20,50,200])",
        requires: &[],
        aliases: &["histogram frequencies", "bucket distribution", "count by thresholds"],
    }
    "data.competition_positions@0.1.0" => "competition_positions.rs" {
        binding: stringify!(use app_components::competition_positions::competition_positions;),
        interface: "competition_positions<T,K:Ord>(rows:&[T],score:impl Fn(&T)->K)->Vec<(usize,&T)>",
        name: "Competition ranking with ties",
        purpose: "Assign one-based competition ranks to every row, leaving gaps after tied leaders.",
        assumption: "Higher scores rank first. Tied rows share a rank and retain their input order.",
        example: "competition_positions(&rows, |row| row.score)",
        requires: &[],
        aliases: &["competition placement", "joint ranks", "ties with skipped places"],
    }
    "data.latency_profile@0.1.0" => "latency_profile.rs" {
        binding: stringify!(use app_components::latency_profile::latency_profile;),
        interface: "latency_profile(latencies: &[u64], latency_limits: &[u64]) -> Option<LatencyProfile> with count: usize, min_ticks, median_ticks, p95_ticks, p99_ticks, max_ticks: u64 and bins: Vec<usize>",
        name: "Latency distribution summary",
        purpose: "Summarize request latency with exact extrema, three nearest-rank percentiles and counts per inclusive upper limit followed by one overflow bin.",
        assumption: "Use one unit for all nonnegative latencies and limits. Empty samples or non-increasing bucket limits return None.",
        example: "latency_profile(&latencies, &[100,500,1000])",
        requires: &["data.percentile_ranks@0.1.0", "data.bucket_counts@0.1.0"],
        aliases: &["request latency report", "response time distribution"],
    }
    "data.percentile_ranks@0.1.0" => "percentile_ranks.rs" {
        binding: stringify!(use app_components::percentile_ranks::percentile_ranks;),
        interface: "percentile_ranks<T:Ord+Copy>(samples:&[T],percents:&[u8])->Option<Vec<T>>",
        name: "Nearest-rank percentiles",
        purpose: "Resolve several whole-percent quantiles in one sort without interpolation.",
        assumption: "Percentiles 1 through 100 inclusive. Invalid requests fail even for empty input. Empty samples yield no values.",
        example: "percentile_ranks(&micros, &[50,95,99])",
        requires: &[],
        aliases: &["latency percentiles", "nearest rank", "median p95 p99"],
    }
}
