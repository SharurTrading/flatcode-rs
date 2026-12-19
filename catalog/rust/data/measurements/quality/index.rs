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
        interface: "threshold_runs<T:Ord>(values:&[T],threshold:&T,minimum:NonZeroUsize)->Vec<Range<usize>>; consecutive_runs<T>(items:&[T],minimum:NonZeroU64,index_if_eligible:impl FnMut(&T)->Option<u64>)->Vec<&[T]>",
        name: "Sustained threshold breaches",
        purpose: "Locate maximal runs at or above a threshold in dense values, or group eligible indexed observations into consecutive runs.",
        assumption: "threshold_runs returns half-open sample positions and assumes dense input. consecutive_runs projects each item once in order and returns original subslices; None, gaps, repeats and reversals break runs, with no index wrapping. Minimum counts observations.",
        example: "threshold_runs(&values, &ceiling, minimum); consecutive_runs(&samples, minimum_count, |&(index, value)| (value >= ceiling).then_some(index))",
        requires: &[],
        aliases: &["streak detection", "alert intervals", "consecutive failures", "consecutive runs", "sparse observations", "indexed runs"],
    }
}
