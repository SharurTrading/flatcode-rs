modules! {
    "backend.debounce@0.1.0" => "debounce.rs" {
        binding: stringify!(use app_components::debounce::Debouncer;),
        interface: "Debouncer::new(quiet_ms), trigger(now_ms), poll(now_ms), cancel()",
        name: "Trailing debounce",
        purpose: "Coalesce events and report readiness after a quiet interval.",
        assumption: "The caller supplies time in milliseconds and polls for readiness.",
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
        interface: "Expiry::new(created_at_ms, ttl_ms), is_expired(now_ms), remaining_ms(now_ms)",
        name: "Expiry deadline",
        purpose: "Check a time to live and remaining milliseconds against a checked deadline.",
        assumption: "Expiry starts at the deadline, including equality. Reject timestamp overflow. Use a common millisecond clock.",
        example: "Expire a cached search result after its TTL.",
        requires: &[],
        aliases: &["ttl", "time to live", "cache expiration", "expiry"],
    }
    "backend.time_window@0.1.0" => "time_window.rs" {
        proof: ("time_window.verus", "inclusive membership without timestamp wraparound"),
        boundary: Inclusive,
        overflow: Saturate,
        binding: stringify!(use app_components::time_window::within_window;),
        interface: "within_window(start_ms, now_ms, duration_ms)",
        name: "Inclusive time window",
        purpose: "Check elapsed time against an inclusive duration without timestamp overflow.",
        assumption: "All inputs use milliseconds on the same clock. Zero duration includes only the start.",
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
}
