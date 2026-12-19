modules! {
    "data.linear_samples@0.1.0" => "linear_samples.rs" {
        binding: stringify!(use app_components::linear_samples::linear_samples;),
        interface: "linear_samples(samples:&[(u64,u64)],queries:&[u64],max_gap:u64)->Result<Vec<Option<u64>>,InterpolationError>",
        name: "Bounded linear interpolation",
        purpose: "Align timestamp queries against bracketing observations; suppress interpolated values across long gaps.",
        assumption: "Observation times strictly increasing; query order arbitrary. Values unsigned; interpolation floors mathematical result.",
        example: "Estimate chart points between closely spaced readings.",
        requires: &[],
        aliases: &["linear interpolation", "resample series"],
    }
    "data.regular_ticks@0.1.0" => "regular_ticks.rs" {
        binding: stringify!(use app_components::regular_ticks::regular_ticks;),
        interface: "regular_ticks(start,end,step:NonZeroU64,limit:usize)->Result<Vec<u64>,GridError>",
        name: "Bounded regular observation grid",
        purpose: "Construct an inclusive tick grid with positive step and maximum sample count, protecting arithmetic at clock boundaries.",
        assumption: "Ticks use one unit; start must not exceed end; final grid tick at or before end.",
        example: "Build intended report sampling timestamps.",
        requires: &[],
        aliases: &["regular sample grid", "time axis"],
    }
    "data.resampled_series@0.1.0" => "resampled_series.rs" {
        binding: stringify!(use app_components::resampled_series::resampled_series;),
        interface: "resampled_series(samples,start,end,step,limit,max_gap)->Result<Vec<(u64,Option<u64>)>,ResampleError>",
        name: "Regular bounded interpolated series",
        purpose: "Combine regular grid planning and bounded interpolation to return explicit unknown samples.",
        assumption: "Unsigned observations strictly increase in time; sampling step positive; limits apply to grid and interpolation gap.",
        example: "Prepare a regular chart series with missing-value gaps.",
        requires: &["data.regular_ticks@0.1.0", "data.linear_samples@0.1.0"],
        aliases: &["regular resampling", "interpolated time series"],
    }
    "data.nearest_samples@0.1.0" => "nearest_samples.rs" {
        binding: stringify!(use app_components::nearest_samples::nearest_samples;),
        interface: "nearest_samples(samples,queries,max_distance)->Result<Vec<Option<&T>>,usize>",
        name: "Nearest observation alignment",
        purpose: "Select nearest reading for each query without exceeding a caller-defined time distance.",
        assumption: "Source ticks strictly increasing; arbitrary query order; equal distance favors earlier reading.",
        example: "Match telemetry to irregular inspection timestamps.",
        requires: &[],
        aliases: &["nearest timestamp join", "nearest observation", "nearest sample", "time distance limit", "earlier reading on ties"],
    }
    "data.sample_age@0.1.0" => "sample_age.rs" {
        binding: stringify!(use app_components::sample_age::sample_age;),
        interface: "sample_age(observed:&[u64],queries:&[u64])->Result<Vec<Option<u64>>,usize>",
        name: "Observation staleness diagnostics",
        purpose: "Report age of the latest available observation for arbitrary query times, including explicit absence before first observation.",
        assumption: "Source observations strictly increasing; queries arbitrary; exact match has age zero.",
        example: "Report telemetry age instead of filling stale values silently.",
        requires: &[],
        aliases: &["sample recency", "age of last observation"],
    }
    "data.hold_integral@0.1.0" => "hold_integral.rs" {
        binding: stringify!(use app_components::hold_integral::hold_integral;),
        interface: "hold_integral(samples,start,end,max_hold)->Result<HeldIntegral,IntegralError>",
        name: "Time-weighted held measurements",
        purpose: "Integrate observed piecewise-constant unsigned values over time, reporting covered duration and weighted sum separately.",
        assumption: "Strictly increasing observations; values held from observation until next reading or max hold, clipped to requested half-open span.",
        example: "Compute time-weighted temperature or queue depth with explicit gaps.",
        requires: &[],
        aliases: &["step integral", "time weighted sample"],
    }
    "data.held_mean@0.1.0" => "held_mean.rs" {
        binding: stringify!(use app_components::held_mean::held_mean;),
        interface: "held_mean(samples,start,end,max_hold,min_covered)->Result<Option<u64>,IntegralError>",
        name: "Coverage-aware time-weighted mean",
        purpose: "Compute floor time-weighted mean from held observations only when minimum covered duration is satisfied.",
        assumption: "Max hold and coverage use same ticks. No observed time means absent mean.",
        example: "Report a time-weighted mean only with enough observations.",
        requires: &["data.hold_integral@0.1.0"],
        aliases: &["time weighted average", "coverage threshold"],
    }
    "data.period_counter_totals@0.1.0" => "period_counter_totals.rs" {
        binding: stringify!(use app_components::period_counter_totals::counter_periods;),
        interface: "counter_periods(samples: &[(u64,u64)], origin: u64, width: NonZeroU64) -> Result<Vec<CounterPeriod>, PeriodCounterError>. Fields: period_index: u64, total_increase: u128, reset_count: usize.",
        name: "Reset-aware counter totals by time period",
        purpose: "Aggregate (tick, cumulative value) by endpoint. Return occupied zero-based period indices in order. For start ticks use period_counter_totals(samples, origin, width) -> Result<BTreeMap<u64,(u128,usize)>, PeriodCounterError>.",
        assumption: "Ticks strictly increase. First sample is a baseline and may precede origin. A drop counts from zero. Gaps omitted. Errors Order, Origin, Overflow lack row indices. Check rows first for stricter rules. O(n log(b+1)) time for n samples in b periods.",
        example: "counter_periods(&samples, origin_tick, width_ticks)",
        requires: &["data.counter_deltas@0.1.0", "data.time_buckets@0.1.0"],
        aliases: &["counter buckets", "period counter increase", "counter increments by interval end", "counter periods", "counters by time period", "reset-aware counter aggregation by period", "counter deltas by period"],
    }
}
