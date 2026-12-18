modules! {
    "data.error_budget@0.1.0" => "error_budget.rs" {
        binding: stringify!(use app_components::error_budget::error_budget;),
        interface: "error_budget(total:u64,failed:u64,required_bps:u16)->Option<ErrorBudget>",
        name: "Exact failure allowance",
        purpose: "Compare observed failures with a required success fraction using integer counts and explicit overrun.",
        assumption: "Success target in basis points from 0 to 10000. No observations gives zero allowance and zero excess.",
        example: "error_budget(total, failed, 9990)",
        requires: &[],
        aliases: &["slo budget", "allowed failures", "basis points"],
    }
    "data.hysteresis_events@0.1.0" => "hysteresis_events.rs" {
        binding: stringify!(use app_components::hysteresis_events::hysteresis_events;),
        interface: "hysteresis_events<T:Ord>(values:&[T],low:&T,high:&T,mut active:bool)->Option<Vec<(usize,bool)>>",
        name: "Two-threshold state transitions",
        purpose: "Emit one activation on reaching the upper threshold and one recovery at the lower threshold, suppressing repeated crossings in between.",
        assumption: "Provide prior state and strictly increasing thresholds. Returned indices are zero based.",
        example: "hysteresis_events(&levels, &30, &80, false)",
        requires: &[],
        aliases: &["schmitt trigger", "alert recovery", "threshold chatter"],
    }
    "data.threshold_runs@0.1.0" => "threshold_runs.rs" {
        binding: stringify!(use app_components::threshold_runs::threshold_runs;),
        interface: "threshold_runs<T:Ord>(values:&[T],threshold:&T,minimum:NonZeroUsize)->Vec<Range<usize>>",
        name: "Sustained threshold breaches",
        purpose: "Locate maximal consecutive runs at or above a threshold with a minimum length.",
        assumption: "Returns half-open sample indices. Missing observations must already be handled by the caller.",
        example: "threshold_runs(&values, &ceiling, minimum)",
        requires: &[],
        aliases: &["streak detection", "alert intervals", "consecutive failures"],
    }
}
