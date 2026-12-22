modules! {
    "backend.debounce@0.1.0" => "debounce.rs" {
        binding: stringify!(use app_components::debounce::Debouncer;),
        interface: "Debouncer::new(quiet_ticks), trigger(now_tick), poll(now_tick), cancel()",
        name: "Trailing debounce",
        purpose: "Coalesce events and report readiness after a quiet interval.",
        assumption: "The caller supplies monotonic ticks and polls for readiness.",
        example: "Wait until a user stops typing to search.",
        requires: &[],
        aliases: &[
            "debounce input",
            "quiet period",
            "coalesce events",
            "delay input",
        ],
    }
    "backend.expiry@0.1.0" => "expiry.rs" {
        boundary: Inclusive,
        overflow: Reject,
        binding: stringify!(use app_components::expiry::Expiry;),
        interface: "Expiry::new(created_at, ttl_ticks), is_expired(now_tick), remaining_ticks(now_tick)",
        name: "Expiry deadline",
        purpose: "Check a time to live and remaining ticks against a checked deadline.",
        assumption: "Expiry starts at the deadline, including equality. Reject timestamp overflow. Use one clock and unit.",
        example: "Expire a cached search result after its TTL.",
        requires: &[],
        aliases: &["ttl", "time to live", "cache expiration", "expiry"],
    }
    "backend.time_window@0.1.0" => "time_window.rs" {
        proof: ("time_window.verus", "inclusive membership without timestamp wraparound"),
        boundary: Inclusive,
        overflow: Saturate,
        binding: stringify!(use app_components::time_window::within_window;),
        interface: "within_window(start_tick, now_tick, duration_ticks)",
        name: "Inclusive time window",
        purpose: "Check elapsed time against an inclusive duration without timestamp overflow.",
        assumption: "Use the same clock and unit for all inputs. Zero duration includes only the start.",
        example: "Check whether an event falls within a reporting interval.",
        requires: &[],
        aliases: &[
            "time window",
            "inclusive lookahead window",
            "elapsed time",
            "timestamp interval",
            "inclusive deadline",
        ],
    }
    "backend.throttled_notifier@0.1.0" => "throttled_notifier.rs" {
        binding: stringify!(use app_components::throttled_notifier::ThrottledNotifier;),
        interface: "ThrottledNotifier::new(interval_ticks), notify(now_tick) -> bool, poll(now_tick) -> bool, pending()",
        name: "Leading/trailing throttled notifier",
        purpose: "Fire at most once per interval, coalescing bursts into one trailing notification.",
        assumption: "Backward ticks count as not yet elapsed. The first notification fires immediately.",
        example: "Refresh a status view at most twice a second under bursty updates.",
        requires: &[],
        aliases: &["throttle notifications", "leading trailing throttle", "coalesced trailing call"],
    }
    "backend.session_window@0.1.0" => "session_window.rs" {
        binding: stringify!(use app_components::session_window::SessionWindow;),
        interface: "SessionWindow::new(gap_ticks), record(now_tick) -> SessionEvent, close_if_idle(now_tick), current_session()",
        name: "Session window tracker",
        purpose: "Group activity into sessions separated by gaps longer than a caller timeout.",
        assumption: "A backward tick counts as no gap. Starting a session reports the previous closed one.",
        example: "Split a click stream into visits.",
        requires: &[],
        aliases: &["session window", "sessionization", "activity sessions"],
    }
}
