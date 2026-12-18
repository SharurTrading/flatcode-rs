modules! {
    "backend.backoff@0.1.0" => "backoff.rs" {
        interface: "Backoff::new(initial_ms, max_ms), delay_ms(retry_index)",
        name: "Capped exponential backoff",
        purpose: "Calculate a doubling retry delay in milliseconds up to a configured maximum.",
        assumption: "Zero-based retry index. The caller schedules the wait.",
        example: "Delay a reconnect after a failed attempt.",
        requires: &[],
        aliases: &["retry delay", "exponential backoff", "reconnect"],
    }
    "backend.circuit_breaker@0.1.0" => "circuit_breaker.rs" {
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
        interface: "RetryBudget::new(max_retries, max_elapsed_ms, started_at_ms), reserve_retry(now_ms, delay_ms)",
        name: "Retry budget",
        purpose: "Reserve retries within both an attempt limit and an inclusive elapsed time limit.",
        assumption: "Use one clock in milliseconds. Only reservations count.",
        example: "Stop retrying before a request deadline.",
        requires: &[],
        aliases: &["retry policy", "limit attempts", "retry deadline"],
    }
    "backend.retry_plan@0.1.0" => "retry_plan.rs" {
        interface: "retry_plan(initial_ms, max_delay_ms, max_retries, budget_ms) -> iterator of offsets",
        name: "Bounded retry schedule",
        purpose: "Plan cumulative retry offsets within a time budget, with capped doubling delays.",
        assumption: "Milliseconds. Offsets include the budget boundary. The caller executes the attempts.",
        example: "Plan reconnect times for a limited retry period.",
        requires: &[],
        aliases: &[
            "retry plan",
            "backoff schedule",
            "retry offsets",
            "exponential delay budget",
        ],
    }
}
