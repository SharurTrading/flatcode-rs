modules! {
    "data.session_ranges@0.1.0" => "session_ranges.rs" {
        binding: stringify!(use app_components::session_ranges::session_ranges;),
        interface: "session_ranges(ticks:&[u64],idle:u64)->Result<Vec<Range<usize>>,usize>",
        name: "Idle-separated sessions",
        purpose: "Partition nondecreasing timestamps at gaps greater than a caller-defined idle duration.",
        assumption: "Ticks share a unit; duplicate timestamps allowed; returned ranges half-open.",
        example: "Partition event logs into activity sessions.",
        requires: &[],
        aliases: &["sessionization", "idle gaps"],
    }
    "data.session_summary@0.1.0" => "session_summary.rs" {
        binding: stringify!(use app_components::session_summary::session_summary;),
        interface: "session_summary(ticks,idle)->Result<Vec<SessionSummary>,usize>",
        name: "Session activity summaries",
        purpose: "Apply idle-separated session boundaries and return each session's observed first tick, last tick and count.",
        assumption: "Timestamps nondecreasing and same unit; observed duration is not inferred beyond final event.",
        example: "Report activity duration and event count together.",
        requires: &["data.session_ranges@0.1.0"],
        aliases: &["session statistics", "session report"],
    }
    "data.trailing_time_ranges@0.1.0" => "trailing_time_ranges.rs" {
        binding: stringify!(use app_components::trailing_time_ranges::trailing_time_ranges;),
        interface: "trailing_time_ranges(ticks:&[u64],lookback:u64)->Result<Vec<Range<usize>>,usize>",
        name: "Trailing time observation ranges",
        purpose: "Find every observation's trailing inclusive time window with a monotonic cursor.",
        assumption: "Input timestamps are nondecreasing; only events at or before the observation position included, including tied prior timestamps.",
        example: "Locate observations contributing to trailing metrics.",
        requires: &[],
        aliases: &["rolling time window", "event lookback"],
    }
    "data.rolling_distinct@0.1.0" => "rolling_distinct.rs" {
        binding: stringify!(use app_components::rolling_distinct::rolling_distinct;),
        interface: "rolling_distinct<T:Ord>(items:&[T],width:NonZeroUsize)->Vec<usize>",
        name: "Rolling distinct category counts",
        purpose: "Maintain exact category multiplicities as a fixed-size window advances.",
        assumption: "Only complete windows emitted; positive width; equality follows Ord.",
        example: "Estimate active customer diversity by moving event count.",
        requires: &[],
        aliases: &["sliding distinct count", "window cardinality"],
    }
    "data.rolling_extrema@0.1.0" => "rolling_extrema.rs" {
        binding: stringify!(use app_components::rolling_extrema::rolling_extrema;),
        interface: "rolling_extrema<T:Ord>(items:&[T],width:NonZeroUsize)->Vec<(&T,&T)>",
        name: "Rolling minimum and maximum",
        purpose: "Maintain monotonic candidate queues to produce extrema of full overlapping windows.",
        assumption: "Positive width; values compared by Ord; windows shorter than width omitted.",
        example: "Track observed min and max across adjacent readings.",
        requires: &[],
        aliases: &["moving min max", "window envelope"],
    }
    "data.rolling_missing@0.1.0" => "rolling_missing.rs" {
        binding: stringify!(use app_components::rolling_missing::rolling_missing;),
        interface: "rolling_missing<T>(items:&[Option<T>],width:NonZeroUsize)->Vec<(usize,usize)>",
        name: "Rolling observed coverage",
        purpose: "Count observed and missing cells in overlapping full windows without treating missing values as zero.",
        assumption: "None denotes missing; only complete position windows emitted; width positive.",
        example: "Assess completeness before comparing moving metrics.",
        requires: &[],
        aliases: &["rolling missing count", "window coverage"],
    }
    "data.rolling_observed_means@0.1.0" => "rolling_observed_means.rs" {
        binding: stringify!(use app_components::rolling_observed_means::rolling_observed_means;),
        interface: "rolling_observed_means(items,width,min_observed)->Result<Vec<Option<u64>>,MeanWindowError>",
        name: "Coverage-gated moving means",
        purpose: "Combine window coverage and exact widened sums, suppress means for insufficient measured observations.",
        assumption: "Missing cells excluded; positive window width and minimum observations; means floor unsigned values.",
        example: "Display moving means only when enough samples exist.",
        requires: &["data.rolling_missing@0.1.0"],
        aliases: &["coverage cutoff", "moving average missing samples"],
    }
    "data.budget_windows@0.1.0" => "budget_windows.rs" {
        binding: stringify!(use app_components::budget_windows::budget_windows;),
        interface: "budget_windows(costs:&[u64],budget:u64)->Vec<Range<usize>>",
        name: "Budget-constrained contiguous windows",
        purpose: "Find maximal half-open contiguous windows of nonnegative costs whose sum fits a budget, starting at every position.",
        assumption: "Inputs use common unsigned units; an individually over-budget item yields an empty range.",
        example: "Find consecutive import chunks under a byte budget.",
        requires: &[],
        aliases: &["two pointer windows", "cost bounded ranges"],
    }
    "data.tumbling_window_stats@0.1.0" => "tumbling_window_stats.rs" {
        binding: stringify!(use app_components::tumbling_window_stats::tumbling_window_stats;),
        interface: "tumbling_window_stats(events: &[(u64, i128)], width: NonZeroU64, watermark: Option<u64>) -> Result<TumblingWindowReport, TumblingWindowError>",
        name: "Tumbling window aggregations",
        purpose: "Aggregate timestamp-value observations into aligned half-open tumbling buckets tracking count, checked i128 sum, min, max, and late-event count.",
        assumption: "Buckets align to multiples of width. Events strictly before the supplied watermark are counted as late and excluded from buckets.",
        example: "Compute per-minute counts, sums, and extrema over out-of-order telemetry.",
        requires: &[],
        aliases: &[
            "tumbling window",
            "time bucket stats",
            "late event count",
            "aligned window aggregate",
        ],
    }
    "data.watermark_buffer@0.1.0" => "watermark_buffer.rs" {
        binding: stringify!(use app_components::watermark_buffer::WatermarkBuffer;),
        interface: "WatermarkBuffer::new(); push(timestamp, payload) -> Result<WatermarkIngest<T>, SequenceOverflow<T>>; advance_watermark(tick) -> Result<Vec<SequencedEvent<T>>, WatermarkError>",
        name: "Event-time watermark buffer",
        purpose: "Buffer out-of-order events until advance_watermark releases ready events in (timestamp, arrival_seq) order while flagging late events.",
        assumption: "Watermark starts at 0 and must advance monotonically. Events with timestamp < watermark are rejected as late; events equal to watermark remain buffered.",
        example: "Reorder out-of-order stream events deterministically by event time and arrival sequence.",
        requires: &[],
        aliases: &[
            "watermark buffer",
            "out of order events",
            "event time ordering",
            "late event rejection",
        ],
    }
    "data.ewma_anomaly_detector@0.1.0" => "ewma_anomaly_detector.rs" {
        binding: stringify!(use app_components::ewma_anomaly_detector::EwmaAnomalyDetector;),
        interface: "EwmaAnomalyDetector::new(EwmaConfig::new(alpha_bps, warmup, threshold_bps, min_deviation)?) · observe(value) -> Result<EwmaReading, EwmaOverflowError>, reset()",
        name: "Integer EWMA anomaly detector",
        purpose: "Track fixed-point EWMA mean and mean absolute deviation to flag spikes against prior state without floating-point drift or overflow corruption.",
        assumption: "Alpha and threshold are expressed in basis points (10_000 = 1.0). Evaluates each sample before updating state; overflow leaves state unchanged.",
        example: "detector.observe(150)",
        requires: &[],
        aliases: &[
            "ewma anomaly",
            "spike detector",
            "exponential moving average",
            "integer drift monitor",
        ],
    }
}
