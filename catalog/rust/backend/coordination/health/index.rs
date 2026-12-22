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
}
