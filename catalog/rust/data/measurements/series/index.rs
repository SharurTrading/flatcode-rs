modules! {
    "data.as_of_values@0.1.0" => "as_of_values.rs" {
        binding: stringify!(use app_components::as_of_values::as_of_values;),
        interface: "as_of_values<'a,T>(readings:&'a [(u64,T)],ticks:&[u64],max_age_ticks:u64)->Option<Vec<Option<&'a T>>>",
        name: "As-of observation join",
        purpose: "Align sorted query times with the last known observation, respecting a maximum age.",
        assumption: "Nondecreasing times on both sides. Use one clock and unit for times and age. The last observation wins timestamp ties. Expired or missing values stay absent.",
        example: "as_of_values(&readings, &ticks, max_age_ticks)",
        requires: &[],
        aliases: &["carry forward samples", "as of join", "align irregular time series"],
    }
    "data.bucket_envelope@0.1.0" => "bucket_envelope.rs" {
        binding: stringify!(use app_components::bucket_envelope::bucket_envelope;),
        interface: "bucket_envelope<T:Ord+Copy>(samples:&[(u64,T)],origin_tick:u64,width_ticks:NonZeroU64)->Option<Vec<(u64,T)>>",
        name: "Peak-preserving chart reduction",
        purpose: "Reduce each fixed time bucket to its extreme samples, preserving time order and original coordinates.",
        assumption: "Timestamps strictly increase. Width uses the same ticks. First occurrence wins ties. Constant buckets produce one sample.",
        example: "bucket_envelope(&series, origin_tick, width_ticks)",
        requires: &[],
        aliases: &["min max downsampling", "preserve spikes", "chart envelope"],
    }
    "data.counter_deltas@0.1.0" => "counter_deltas.rs" {
        binding: stringify!(use app_components::counter_deltas::counter_deltas;),
        interface: "counter_deltas(samples:&[(u64,u64)])->Option<Vec<CounterDelta>>",
        name: "Reset-aware counter deltas",
        purpose: "Recover per-interval increments from cumulative readings, flagging observed counter resets.",
        assumption: "Strictly increasing timestamps. The first reading is a baseline. A decrease means a reset to zero. Unobserved resets cannot be inferred.",
        example: "counter_deltas(&[(0,2),(10,8),(20,1)])",
        requires: &[],
        aliases: &["monotonic counter resets", "counter increase", "delta series", "cumulative counter increments"],
    }
    "data.counter_rates@0.1.0" => "counter_rates.rs" {
        binding: stringify!(use app_components::counter_rates::counter_rates;),
        interface: "counter_rates(samples:&[(u64,u64)])->Option<Vec<(u64,u128,bool)>>",
        name: "Reset-aware rates per second",
        purpose: "Compute floor rates per second for each consecutive counter interval using widened integer arithmetic.",
        assumption: "Strictly increasing timestamps in milliseconds. Decreases imply reset to zero. Reports the interval end time, rate and reset flag.",
        example: "counter_rates(&samples)",
        requires: &["data.counter_deltas@0.1.0"],
        aliases: &["requests per second", "counter throughput", "rate after reset"],
    }
    "data.latency_by_period@0.1.0" => "latency_by_period.rs" {
        binding: stringify!(use app_components::latency_by_period::latency_by_period;),
        interface: "latency_by_period(samples: &[(u64, u64)], origin_tick: u64, width_ticks: NonZeroU64, latency_limits: &[u64]) -> Option<BTreeMap<u64, LatencyProfile>> keyed by period start. Each profile has count, min_ticks, median_ticks, p95_ticks, p99_ticks, max_ticks and bins.",
        name: "Latency percentiles by time period",
        purpose: "Group (timestamp, latency) pairs into nonempty half-open periods. Return nearest-rank percentiles and counts per inclusive upper limit followed by one overflow bin.",
        assumption: "Use one unit for timestamps and widths, and one for latencies and limits. Pre-origin timestamps or limits that fail to increase strictly return None.",
        example: "latency_by_period(&events, start_tick, width_ticks, &latency_limits)",
        requires: &["data.time_buckets@0.1.0", "data.latency_profile@0.1.0"],
        aliases: &["latency time series", "latency buckets by time period", "p95 per interval", "histogram timeline"],
    }
    "data.sample_gaps@0.1.0" => "sample_gaps.rs" {
        binding: stringify!(use app_components::sample_gaps::sample_gaps;),
        interface: "sample_gaps(ticks:&[u64],max_gap_ticks:u64)->Option<Vec<(u64,u64)>>",
        name: "Stale sampling intervals",
        purpose: "Report observation gaps longer than a maximum separation and reject non-increasing input.",
        assumption: "Both endpoints are observed timestamps. Use the same unit for gaps and timestamps. Gaps equal to the limit are allowed.",
        example: "sample_gaps(&ticks, 1000)",
        requires: &[],
        aliases: &["telemetry gaps", "heartbeat outages", "missing samples"],
    }
    "data.time_buckets@0.1.0" => "time_buckets.rs" {
        binding: stringify!(use app_components::time_buckets::time_buckets;),
        interface: "time_buckets<T>(samples: &[(u64,T)], origin_tick: u64, width_ticks: NonZeroU64) -> Option<BTreeMap<u64,Vec<&T>>>; keys are bucket start ticks, indices = (start_tick - origin_tick) / width_ticks.",
        name: "Sparse timeline buckets",
        purpose: "Group unordered (timestamp, value) observations into sparse fixed-width buckets. Return occupied bucket starts in ascending order, each with its observations.",
        assumption: "Same units for timestamps, origin and width. Half-open buckets. Pre-origin samples return None. Input order is preserved within each bucket. O(n log(b + 1)) time and O(n + b) space for n samples and b occupied buckets.",
        example: "time_buckets(&samples, 100, width_ticks)",
        requires: &[],
        aliases: &["aligned time bins", "sparse chart buckets", "fixed intervals", "bucket start ticks", "time bucket indices", "fixed width time periods"],
    }
    "data.trapezoidal_twice_integral@0.1.0" => "trapezoidal_twice_integral.rs" {
        binding: stringify!(use app_components::trapezoidal_twice_integral::trapezoidal_twice_integral;),
        interface: "trapezoidal_twice_integral(samples: &[(u64, i64)], max_gap: u64) -> Option<(i128, u64)>",
        name: "Trapezoidal twice integral",
        purpose: "Integrate adjacent signed observations with trapezoids and return twice the signed integral plus covered duration.",
        assumption: "Ticks must be strictly increasing; intervals exceeding `max_gap` are omitted as unknown.",
        example: "trapezoidal_twice_integral(&samples, max_gap)",
        requires: &[],
        aliases: &["trapezoidal twice integral"],
    }
    "data.first_sustained_sign_change@0.1.0" => "first_sustained_sign_change.rs" {
        binding: stringify!(use app_components::first_sustained_sign_change::first_sustained_sign_change;),
        interface: "first_sustained_sign_change(samples: &[i64], minimum: std::num::NonZeroUsize) -> Option<usize>",
        name: "First sustained sign change",
        purpose: "Locate the first opposite-sign run sustained for a configured number of consecutive observations.",
        assumption: "The initial nonzero sample determines baseline sign; zero breaks candidate runs; returns the start of the first qualifying opposite run.",
        example: "first_sustained_sign_change(&samples, minimum)",
        requires: &[],
        aliases: &["first sustained sign change"],
    }
}
