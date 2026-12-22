modules! {
    "backend.backoff@0.1.0" => "backoff.rs" {
        binding: stringify!(use app_components::backoff::Backoff;),
        interface: "Backoff::new(initial_ticks, max_ticks), delay_ticks(retry_index)",
        name: "Capped exponential backoff",
        purpose: "Calculate a doubling retry delay in ticks up to a configured maximum.",
        assumption: "Zero-based retry index. The caller schedules the wait.",
        example: "Delay a reconnect after a failed attempt.",
        requires: &[],
        aliases: &["retry delay", "exponential backoff", "reconnect"],
    }
    "backend.circuit_breaker@0.1.0" => "circuit_breaker.rs" {
        binding: stringify!(use app_components::circuit_breaker::CircuitBreaker;),
        interface: "CircuitBreaker::new(failure_threshold, cooldown_ticks), call(now_tick, operation)",
        name: "Circuit breaker",
        purpose: "Suspend calls after consecutive failures and permit a recovery probe after cooldown.",
        assumption: "Serial synchronous calls. Use one monotonic clock and tick unit.",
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
        interface: "RetryBudget::new(max_retries, max_elapsed_ticks, started_at), reserve_retry(now_tick, delay_ticks)",
        name: "Retry budget",
        purpose: "Reserve retries within both an attempt limit and an inclusive elapsed time limit.",
        assumption: "Use one clock and unit. Only reservations count.",
        example: "Stop retrying before a request deadline.",
        requires: &[],
        aliases: &["retry policy", "limit attempts", "retry deadline"],
    }
    "backend.retry_plan@0.1.0" => "retry_plan.rs" {
        boundary: Inclusive,
        binding: stringify!(use app_components::retry_plan::retry_plan;),
        interface: "retry_plan(initial_ticks: u64, max_delay_ticks: u64, max_retries: u32, budget_ticks: u64) -> impl Iterator<Item = u64>",
        name: "Bounded retry schedule",
        purpose: "Plan cumulative retry offsets within a time budget, with capped doubling delays.",
        assumption: "Use a single tick unit. Offsets include the budget boundary. The caller executes the attempts.",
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
        interface: "retry_times(start_tick: u64, initial_ticks: u64, max_delay_ticks: u64, max_retries: u32, budget_ticks: u64) -> impl Iterator<Item = u64>",
        name: "Absolute retry timestamps",
        purpose: "Apply capped exponential backoff to a start time and stop at the retry count, elapsed budget or timestamp overflow.",
        assumption: "Use a single tick unit. The budget is inclusive. Zero delays preserve repeated timestamps. The original attempt is excluded.",
        example: "retry_times(100, 3, 5, 4, 13) yields 103, 108, 113.",
        requires: &["backend.retry_plan@0.1.0"],
        aliases: &["absolute retry times", "exponential backoff timestamps", "schedule retries from origin", "retry timestamps with overflow"],
    }
    "backend.unblocked_retries@0.1.0" => "unblocked_retries.rs" {
        binding: stringify!(use app_components::unblocked_retries::unblocked_retries;),
        interface: "unblocked_retries(start_tick: u64, initial_ticks: u64, max_delay_ticks: u64, max_retries: u32, budget_ticks: u64, blocked: &[Range<u64>]) -> Result<impl Iterator<Item = u64>, InvalidRange>",
        name: "Absolute retry schedule with blackout windows",
        purpose: "Skip blocked retry timestamps during capped exponential backoff without shifting or replacing attempts.",
        assumption: "Absolute half-open intervals in ticks. Any reversed input fails. Budget inclusive. Zero delays repeat, or stop immediately if blocked. Stop on overflow.",
        example: "unblocked_retries(start, delay, cap, count, budget, &blocks)?.take(n) limits allowed retries.",
        requires: &["backend.retry_times@0.1.0", "data.merge_ranges@0.1.0"],
        aliases: &[
            "retry schedule excluding blackout intervals",
            "retries outside quiet hours",
            "exponential backoff with quiet periods",
            "skip blocked time ranges",
            "maintenance windows",
            "retry timestamps with exclusions",
        ],
    }
    "backend.deadline_backoff@0.1.0" => "deadline_backoff.rs" {
        binding: stringify!(use app_components::deadline_backoff::DeadlineBackoff;),
        interface: "DeadlineBackoff::new(first_delay_ticks, max_delay_ticks, deadline_tick), next_attempt_tick(failed_at_tick) -> Option<u64>, attempts_made()",
        name: "Deadline-bounded backoff",
        purpose: "Double retry delays up to a cap and stop instead of scheduling past a deadline.",
        assumption: "Deterministic and jitter-free. An attempt exactly at the deadline still runs.",
        example: "Retry a downstream call only while the request deadline allows another attempt.",
        requires: &[],
        aliases: &["deadline backoff", "bounded retry schedule", "retry until deadline"],
    }
    "backend.full_jitter@0.1.0" => "full_jitter.rs" {
        binding: stringify!(use app_components::full_jitter::full_jitter_delay;),
        interface: "full_jitter_delay(cap_ticks, random) -> u64, equal_jitter_delay(cap_ticks, random) -> u64",
        name: "Full and equal jitter delays",
        purpose: "Map caller randomness into a retry delay spread below a cap, or in its upper half.",
        assumption: "The caller supplies a uniform random u64. A zero cap yields zero; results never exceed the cap.",
        example: "Spread retries from many clients so they do not stampede together.",
        requires: &[],
        aliases: &["full jitter", "equal jitter", "randomized backoff delay", "thundering herd"],
    }
    "backend.budgeted_retry_scheduler@0.1.0" => "budgeted_retry_scheduler.rs" {
        binding: stringify!(use app_components::budgeted_retry_scheduler::BudgetedRetryScheduler;),
        interface: "BudgetedRetryScheduler::new(retry_budget, deadline_backoff), next_attempt_tick(failed_at_tick) -> Option<u64>",
        name: "Budgeted retry scheduler",
        purpose: "Schedule retries that must satisfy both a shared retry budget and a deadline backoff.",
        assumption: "Budget is consumed only when an attempt is actually scheduled.",
        example: "Stop retrying when the service-wide retry budget or the deadline runs out.",
        requires: &["backend.retry_budget@0.1.0", "backend.deadline_backoff@0.1.0"],
        aliases: &["budgeted retries", "retry budget scheduler", "deadline retry budget"],
    }
    "backend.retry_queue@0.1.0" => "retry_queue.rs" {
        binding: stringify!(use app_components::retry_queue::RetryQueue;),
        interface: "RetryQueue::new(first_delay, max_delay, deadline), schedule(key, item, failed_at), record_failure(&key, failed_at), due(now), take_exhausted()",
        name: "Per-item backoff retry queue",
        purpose: "Hold failed items each with its own deadline backoff until due or exhausted.",
        assumption: "Exhausted items move aside for the caller instead of being dropped silently.",
        example: "Retry failed deliveries on independent schedules.",
        requires: &["backend.deadline_backoff@0.1.0"],
        aliases: &["retry queue", "backoff queue", "scheduled retries"],
    }
    "backend.retry_storm_guard@0.1.0" => "retry_storm_guard.rs" {
        binding: stringify!(use app_components::retry_storm_guard::RetryStormGuard;),
        interface: "RetryStormGuard::new(capacity_tokens, refill_tokens_per_tick, now), allow_retry(now), available(now)",
        name: "Retry storm guard",
        purpose: "Spend one refilling token per retry so failures cannot amplify into a retry storm.",
        assumption: "The bucket starts full as an initial burst allowance and refills with time, not successes.",
        example: "Cap client retries while a downstream service is down.",
        requires: &["backend.token_bucket@0.1.0"],
        aliases: &["retry storm guard", "retry throttling", "retry budget"],
    }
}
