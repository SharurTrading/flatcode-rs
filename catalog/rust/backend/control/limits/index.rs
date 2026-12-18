modules! {
    "backend.concurrency_limit@0.1.0" => "concurrency_limit.rs" {
        binding: stringify!(use app_components::concurrency_limit::ConcurrencyLimit;),
        interface: "ConcurrencyLimit::new(limit), try_acquire(), active()",
        name: "Concurrent work permits",
        purpose: "Try to reserve capacity without waiting and return it when the permit drops.",
        assumption: "Share one limiter and hold a permit for the duration of the work.",
        example: "Limit parallel file imports.",
        requires: &[],
        aliases: &[
            "concurrency limit",
            "parallelism",
            "semaphore",
            "nonblocking permit",
            "concurrent tasks",
        ],
    }
    "backend.keyed_throttle@0.1.0" => "keyed_throttle.rs" {
        binding: stringify!(use app_components::keyed_throttle::KeyedThrottle;),
        interface: "KeyedThrottle::new(capacity, interval_ticks), try_acquire(key, now_tick), prune(now_tick)",
        name: "Per-key throttle",
        purpose: "Limit each key independently and report retry delays without evicting active keys.",
        assumption: "Positive capacity and interval. Use one nondecreasing clock with a consistent tick unit for all keys.",
        example: "Limit notification frequency separately for each recipient.",
        requires: &[],
        aliases: &[
            "throttle by key",
            "per user rate limit",
            "per key cooldown",
            "per client throttle",
        ],
    }
    "backend.rate_limit@0.1.0" => "rate_limit.rs" {
        binding: stringify!(use app_components::rate_limit::FixedWindowRateLimiter;),
        interface: "FixedWindowRateLimiter::new(max_requests, window_ticks, now_tick), try_acquire(now_tick)",
        name: "Fixed window rate limiter",
        purpose: "Admit requests up to the configured quota in each anchored time window.",
        assumption: "Use a monotonic clock and one tick unit. State belongs to one limiter.",
        example: "Throttle submissions to a per-minute quota.",
        requires: &[],
        aliases: &[
            "rate limiting",
            "requests per second",
            "throttle",
            "fixed window",
        ],
    }
    "backend.throttle@0.1.0" => "throttle.rs" {
        binding: stringify!(use app_components::throttle::Throttle;),
        interface: "Throttle::new(interval_ticks), try_acquire(now_tick)",
        name: "Leading edge throttle",
        purpose: "Allow an immediate event then enforce a minimum delay between accepted events.",
        assumption: "Use a monotonic clock and a positive interval in the same ticks.",
        example: "Limit how often input events trigger a refresh.",
        requires: &[],
        aliases: &[
            "throttle events",
            "minimum interval",
            "leading edge",
            "limit refresh frequency",
        ],
    }
}
