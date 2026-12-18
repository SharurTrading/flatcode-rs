modules! {
    "backend.backoff@0.1.0" => "backoff.rs" {
        binding: stringify!(use app_components::backoff::Backoff;),
        interface: "Backoff::new(initial_ms, max_ms), delay_ms(retry_index)",
        name: "Capped exponential backoff",
        purpose: "Calculate a doubling retry delay in milliseconds up to a configured maximum.",
        assumption: "Zero-based retry index. The caller schedules the wait.",
        example: "Delay a reconnect after a failed attempt.",
        requires: &[],
        aliases: &["retry delay", "exponential backoff", "reconnect"],
    }
    "backend.circuit_breaker@0.1.0" => "circuit_breaker.rs" {
        binding: stringify!(use app_components::circuit_breaker::CircuitBreaker;),
        interface: "CircuitBreaker::new(failure_threshold, cooldown_ms), call(now_ms, operation)",
        name: "Circuit breaker",
        purpose: "Suspend calls after consecutive failures and permit a recovery probe after cooldown.",
        assumption: "Serial synchronous calls with a monotonic millisecond clock.",
        example: "Pause requests to an unavailable service.",
        requires: &[],
        aliases: &[
            "circuit breaker",
            "cooldown",
            "half open",
            "failure threshold",
        ],
    }
    "backend.retry_budget@0.1.0" => "retry_budget.rs" {
        boundary: Inclusive,
        binding: stringify!(use app_components::retry_budget::RetryBudget;),
        interface: "RetryBudget::new(max_retries, max_elapsed_ms, started_at_ms), reserve_retry(now_ms, delay_ms)",
        name: "Retry budget",
        purpose: "Reserve retries within both an attempt limit and an inclusive elapsed time limit.",
        assumption: "Use one clock in milliseconds. Only reservations count.",
        example: "Stop retrying before a request deadline.",
        requires: &[],
        aliases: &["retry policy", "limit attempts", "retry deadline"],
    }
    "backend.retry_plan@0.1.0" => "retry_plan.rs" {
        boundary: Inclusive,
        binding: stringify!(use app_components::retry_plan::retry_plan;),
        interface: "retry_plan(initial_ms: u64, max_delay_ms: u64, max_retries: u32, budget_ms: u64) -> impl Iterator<Item = u64>",
        name: "Bounded retry schedule",
        purpose: "Plan cumulative retry offsets within a time budget, with capped doubling delays.",
        assumption: "Milliseconds. Offsets include the budget boundary. The caller executes the attempts.",
        example: "retry_plan(10, 25, 5, 55) yields offsets 10, 30, 55. Add the origin with checked_add for absolute times.",
        requires: &[],
        aliases: &[
            "retry plan",
            "backoff schedule",
            "retry offsets",
            "exponential delay budget",
        ],
    }
    "backend.retry_times@0.1.0" => "retry_times.rs" {
        boundary: Inclusive,
        binding: stringify!(use app_components::retry_times::retry_times;),
        interface: "retry_times(start_ms: u64, initial_ms: u64, max_delay_ms: u64, max_retries: u32, budget_ms: u64) -> impl Iterator<Item = u64>",
        name: "Absolute retry timestamps",
        purpose: "Apply capped exponential backoff to a start time and stop at the retry count, elapsed budget or timestamp overflow.",
        assumption: "Milliseconds. The budget is inclusive. Zero delays preserve repeated timestamps. The original attempt is excluded.",
        example: "retry_times(100, 3, 5, 4, 13) yields 103, 108, 113.",
        requires: &["backend.retry_plan@0.1.0"],
        aliases: &["absolute retry times", "schedule retries from origin", "retry timestamps with overflow"],
    }
    "backend.unblocked_retries@0.1.0" => "unblocked_retries.rs" {
        binding: stringify!(use app_components::unblocked_retries::unblocked_retries;),
        interface: "unblocked_retries(start_ms: u64, initial_ms: u64, max_delay_ms: u64, max_retries: u32, budget_ms: u64, blocked: &[Range<u64>]) -> Result<impl Iterator<Item = u64>, InvalidRange>",
        name: "Absolute retry schedule with blackout windows",
        purpose: "Skip blocked retry timestamps during capped exponential backoff without shifting or replacing attempts.",
        assumption: "Absolute half-open intervals in ms. Any reversed input fails. Budget inclusive. Zero delays repeat, or stop immediately if blocked. Stop on overflow.",
        example: "unblocked_retries(start, delay, cap, count, budget, &blocks)?.take(n) limits allowed retries.",
        requires: &["backend.retry_times@0.1.0", "data.merge_ranges@0.1.0"],
        aliases: &[
            "retry schedule excluding blackout intervals",
            "retries outside quiet hours",
            "skip blocked time ranges",
            "maintenance windows",
            "retry timestamps with exclusions",
        ],
    }
}
