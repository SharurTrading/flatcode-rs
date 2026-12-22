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
    "backend.token_bucket@0.1.0" => "token_bucket.rs" {
        binding: stringify!(use app_components::token_bucket::TokenBucket;),
        interface: "TokenBucket::new(capacity_tokens, refill_tokens_per_tick, now_tick), try_acquire(cost_tokens, now_tick) -> Result<bool, TokenBucketError>, available_tokens(now_tick)",
        name: "Token bucket rate limiter",
        purpose: "Refill a starting-full token bucket over caller ticks and spend tokens per operation.",
        assumption: "Caller supplies nondecreasing ticks. Positive capacity and refill rate. A cost above capacity is an error, never a wait.",
        example: "Allow bursts up to capacity while bounding sustained request rate.",
        requires: &[],
        aliases: &["token bucket", "burst allowance", "refill rate limit"],
    }
    "backend.sliding_window_limit@0.1.0" => "sliding_window_limit.rs" {
        binding: stringify!(use app_components::sliding_window_limit::SlidingWindowLimiter;),
        interface: "SlidingWindowLimiter::new(limit, window_ticks), try_acquire(now_tick) -> Result<bool, ClockMovedBackward>, current_count(now_tick)",
        name: "Sliding window limiter",
        purpose: "Admit at most a fixed number of events in any trailing time window.",
        assumption: "Caller supplies nondecreasing ticks. An event exactly one window old stops counting. Stored ticks are bounded by the limit.",
        example: "Admit at most 100 calls in any trailing minute.",
        requires: &[],
        aliases: &["sliding window limiter", "trailing window quota", "rolling rate limit"],
    }
    "backend.bulkheads@0.1.0" => "bulkheads.rs" {
        binding: stringify!(use app_components::bulkheads::Bulkheads;),
        interface: "Bulkheads::register(partition, limit), try_enter(&partition) -> Result<BulkheadPermit<K>, EnterError>, exit(permit) -> Result<(), BulkheadPermit<K>>, active(&partition)",
        name: "Per-partition bulkheads",
        purpose: "Cap concurrent use independently per named partition so one dependency cannot starve the others.",
        assumption: "Register partitions before entering. Exit non-clonable permits on their issuing registry; a foreign exit returns the original permit. Dropping one leaks its slot.",
        example: "Give the database and the payment API separate concurrency caps.",
        requires: &[],
        aliases: &["bulkhead isolation", "partition concurrency limit", "per-tenant semaphore"],
    }
    "backend.cost_budget@0.1.0" => "cost_budget.rs" {
        binding: stringify!(use app_components::cost_budget::CostBudget;),
        interface: "CostBudget::new(total_units), try_spend(units) -> Result<u64, InsufficientBudget>, refund(units), remaining(), reset(total_units)",
        name: "Cost unit budget",
        purpose: "Spend and refund abstract cost units from one fixed pool.",
        assumption: "Units are fungible and caller-priced. Refunds cap at the pool total.",
        example: "Bound the total query cost one request may spend.",
        requires: &[],
        aliases: &["cost budget", "spend quota", "credit pool", "unit allowance"],
    }
    "backend.keyed_token_buckets@0.1.0" => "keyed_token_buckets.rs" {
        binding: stringify!(use app_components::keyed_token_buckets::KeyedTokenBuckets;),
        interface: "KeyedTokenBuckets::new(capacity_tokens, refill_tokens_per_tick, max_keys), try_acquire(&key, cost_tokens, now_tick) -> Result<KeyedAcquire, TokenBucketError>, remove_key(&key)",
        name: "Keyed token buckets",
        purpose: "Give each key its own token bucket under one shared refill policy and a bound on tracked keys.",
        assumption: "Caller supplies nondecreasing ticks. New keys at the key limit are denied without creating a bucket.",
        example: "Rate-limit each API client independently.",
        requires: &["backend.token_bucket@0.1.0"],
        aliases: &["keyed token buckets", "per-key rate limit", "per-client token bucket"],
    }
    "backend.leaky_bucket@0.1.0" => "leaky_bucket.rs" {
        binding: stringify!(use app_components::leaky_bucket::LeakyBucket;),
        interface: "LeakyBucket::new(capacity_units, leak_units_per_tick, now_tick), try_admit(units, now_tick) -> Result<Option<u64>, LeakyBucketError>, level(now_tick)",
        name: "Leaky bucket traffic shaper",
        purpose: "Admit work up to a water level that drains at a fixed rate, reporting when admitted units fully drain.",
        assumption: "Caller supplies nondecreasing ticks. Denied admission still advances draining to the current tick.",
        example: "Smooth a bursty producer into a steady send rate.",
        requires: &[],
        aliases: &["leaky bucket", "traffic shaping", "smooth outflow"],
    }
    "backend.dynamic_limit@0.1.0" => "dynamic_limit.rs" {
        binding: stringify!(use app_components::dynamic_limit::DynamicLimit;),
        interface: "DynamicLimit::new(limit), try_acquire() -> Option<LimitPermit>, release(&permit) -> bool, set_limit(new_limit), active()",
        name: "Adjustable concurrency limit",
        purpose: "Change a concurrency limit at runtime while in-flight permits finish under the old allowance.",
        assumption: "Lowering the limit blocks new acquires until active work drains below it. Only live permit ids issued by this limiter can be released; a foreign release leaves the permit usable by its issuer.",
        example: "Tune worker concurrency live under load.",
        requires: &[],
        aliases: &["dynamic limit", "adjustable concurrency", "live limit change"],
    }
}
