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
    "backend.heartbeat_tracker@0.1.0" => "heartbeat_tracker.rs" {
        binding: stringify!(use app_components::heartbeat_tracker::HeartbeatTracker;),
        interface: "HeartbeatTracker::beat(key, now_tick), last_seen(&key), stale_keys(now_tick, timeout_ticks), age_ticks(&key, now_tick), remove(&key)",
        name: "Heartbeat liveness tracker",
        purpose: "Track the latest heartbeat per key and list keys silent past a timeout.",
        assumption: "An older beat never replaces a newer one. A future last-seen tick is never stale. Stale key order is unspecified.",
        example: "Find workers that stopped beating 30 ticks ago.",
        requires: &[],
        aliases: &["heartbeat monitor", "liveness tracker", "last-seen registry", "stale node detection"],
    }
    "backend.flap_detector@0.1.0" => "flap_detector.rs" {
        binding: stringify!(use app_components::flap_detector::FlapDetector;),
        interface: "FlapDetector::new(transition_threshold, window_ticks), record(is_up, now_tick), is_flapping(now_tick), transitions_in_window(now_tick)",
        name: "Flap detector",
        purpose: "Detect rapid up/down oscillation within a trailing window.",
        assumption: "Caller supplies nondecreasing ticks. The first record sets state without counting a transition.",
        example: "Suppress alerts while an endpoint oscillates between up and down.",
        requires: &[],
        aliases: &["flap detection", "oscillation detector", "instability detector"],
    }
    "backend.recovery_tracker@0.1.0" => "recovery_tracker.rs" {
        binding: stringify!(use app_components::recovery_tracker::RecoveryTracker;),
        interface: "RecoveryTracker::new(successes_to_recover, probe_interval_ticks), mark_down(key, now), probe_due(&key, now), record_probe(&key, success, now)",
        name: "Probe-based recovery tracker",
        purpose: "Keep resources down until they pass enough spaced health probes in a row.",
        assumption: "One failed probe resets recovery progress. Unknown keys are neither up nor down.",
        example: "Return a replica to rotation only after three good probes.",
        requires: &[],
        aliases: &["recovery probes", "probe-based recovery", "health restoration"],
    }
    "backend.health_aggregator@0.1.0" => "health_aggregator.rs" {
        binding: stringify!(use app_components::health_aggregator::HealthAggregator;),
        interface: "HealthAggregator::new(transition_threshold, flap_window_ticks, stale_timeout_ticks), report(key, is_up, now), health(&key, now) -> Health",
        name: "Per-key health aggregator",
        purpose: "Combine heartbeats and flap detection into one health verdict per key.",
        assumption: "Precedence: unknown, then stale, then flapping, then last reported up or down.",
        example: "Summarize fleet health from heartbeat streams.",
        requires: &["backend.heartbeat_tracker@0.1.0", "backend.flap_detector@0.1.0"],
        aliases: &["health aggregator", "fleet health", "health verdict"],
    }
    "backend.metrics_registry@0.1.0" => "metrics_registry.rs" {
        binding: stringify!(use app_components::metrics_registry::MetricsRegistry;),
        interface: "MetricsRegistry::increment(name, by) -> u64, set_gauge(name, value), adjust_gauge(name, delta), counter(name), gauge(name), snapshot()",
        name: "Named metrics registry",
        purpose: "Hold named counters and gauges and snapshot them in sorted order.",
        assumption: "One name may hold both a counter and a gauge. Counts saturate; gauges clamp on adjust.",
        example: "Expose request and queue metrics under stable names.",
        requires: &[],
        aliases: &["metrics registry", "counters and gauges", "metric snapshot"],
    }
    "backend.latency_histogram@0.1.0" => "latency_histogram.rs" {
        binding: stringify!(use app_components::latency_histogram::LatencyHistogram;),
        interface: "LatencyHistogram::new(bucket_bounds), record(value), count(), bucket_counts(), percentile_bound(p_bp), mean_floor()",
        name: "Fixed-bucket latency histogram",
        purpose: "Count values into caller-chosen buckets and answer percentile bounds from them.",
        assumption: "Percentiles return the bucket upper bound, so precision follows the chosen bounds.",
        example: "Report p95 latency without storing every sample.",
        requires: &[],
        aliases: &["latency histogram", "percentile buckets", "latency distribution"],
    }
    "backend.uptime_tracker@0.1.0" => "uptime_tracker.rs" {
        binding: stringify!(use app_components::uptime_tracker::UptimeTracker;),
        interface: "UptimeTracker::new(start_tick, starts_up), record(is_up, now), uptime_bp(now), uptime_ticks(now), current_streak_ticks(now)",
        name: "Streaming uptime tracker",
        purpose: "Accumulate up and down durations from a stream of health reports.",
        assumption: "Durations use saturating tick differences; the open interval counts up to the query tick.",
        example: "Report rolling availability from live probes.",
        requires: &[],
        aliases: &["uptime tracker", "availability tracker", "up down durations"],
    }
    "backend.dependency_health_rollup@0.1.0" => "dependency_health_rollup.rs" {
        binding: stringify!(use app_components::dependency_health_rollup::DependencyHealthRollup;),
        interface: "DependencyHealthRollup::register(key, critical), report(&key, is_up, now), overall(now) -> RollupHealth, health_of(&key, now)",
        name: "Dependency health rollup",
        purpose: "Roll per-dependency health into one verdict where critical failures outweigh optional ones.",
        assumption: "Only registered dependencies count. Unknown critical state degrades rather than passes.",
        example: "Refuse readiness when a critical dependency is down.",
        requires: &["backend.health_aggregator@0.1.0", "backend.flap_detector@0.1.0"],
        aliases: &["health rollup", "dependency verdict", "critical dependency health"],
    }
}
