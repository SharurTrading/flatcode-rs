modules! {
    "backend.aging_priority@0.1.0" => "aging_priority.rs" {
        binding: stringify!(use app_components::aging_priority::aging_priority;),
        interface: "aging_priority(items: &[AgingItem], now: u64, period: NonZeroU64) -> Option<usize>",
        name: "Stable priority selection with aging",
        purpose: "Select the eligible item with best effective priority, improving it by one per full wait period and saturating at zero.",
        assumption: "Common caller clock. Lower numeric priority wins. Stable input order resolves ties.",
        example: "Promote long-waiting work toward high priority.",
        requires: &[],
        aliases: &["priority aging", "prevent starvation priority", "aged priority", "fair priority selection"],
    }
    "backend.overload_gate@0.1.0" => "overload_gate.rs" {
        binding: stringify!(use app_components::overload_gate::OverloadGate;),
        interface: "OverloadGate::new(low, high), observe(occupancy) -> bool",
        name: "Overload admission hysteresis",
        purpose: "Close admission at high occupancy and reopen only after occupancy reaches the lower threshold.",
        assumption: "Integer occupancy and low strictly below high. Gate starts open; caller supplies measurements.",
        example: "Avoid admission flapping while a queue drains.",
        requires: &[],
        aliases: &["high low watermark", "overload backpressure", "hysteresis admission", "queue saturation"],
    }
    "backend.next_periodic_tick@0.1.0" => "next_periodic_tick.rs" {
        proof: ("next_periodic_tick.verus", "the next aligned deadline or overflow"),
        boundary: Exclusive,
        overflow: ReturnNone,
        binding: stringify!(use app_components::next_periodic_tick::next_periodic_tick;),
        interface: "next_periodic_tick(origin: u64, now: u64, period: NonZeroU64) -> Option<u64>",
        name: "Phase-aligned next periodic timestamp",
        purpose: "Return the first periodic tick strictly after now, skipping missed ticks and reporting timestamp overflow.",
        assumption: "Common caller clock and positive period; origin is the first scheduled tick.",
        example: "Schedule the next periodic refresh without a catch-up burst.",
        requires: &[],
        aliases: &["periodic deadline", "recurring deadlines", "recurring schedule", "recurring interval", "periodic schedule", "skip missed periods", "next interval", "phase aligned tick"],
    }
    "backend.jittered_delay@0.1.0" => "jittered_delay.rs" {
        proof: ("jittered_delay.verus", "exact integer interpolation or rejection of reversed bounds or unrepresentable arithmetic"),
        binding: stringify!(use app_components::jittered_delay::jittered_delay;),
        interface: "jittered_delay(minimum: u64, maximum: u64, sample: u64) -> Option<u64>",
        name: "Explicit bounded delay jitter",
        purpose: "Map a supplied entropy sample monotonically into an inclusive delay range without overflow and preserve endpoints.",
        assumption: "Caller supplies entropy and units. Returns none for reversed bounds; no random source or waiting.",
        example: "Spread retries across a capped delay interval.",
        requires: &[],
        aliases: &["retry jitter", "randomized delay", "bounded jitter", "explicit entropy delay"],
    }
    "backend.retry_credit@0.1.0" => "retry_credit.rs" {
        binding: stringify!(use app_components::retry_credit::RetryCredit;),
        interface: "RetryCredit::new(maximum, initial, per_success, retry_cost), record_success(), reserve_retry(), available()",
        name: "Success-replenished retry credit",
        purpose: "Share one capped retry budget, replenishing credits only after reported successful operations.",
        assumption: "Common integer credit units and positive retry cost; caller selects replenishment ratio and reports successes.",
        example: "Limit aggregate retries during a downstream outage.",
        requires: &[],
        aliases: &["retry credits", "global retry budget", "retry throttling", "success based retry allowance"],
    }
    "backend.budgeted_chunks@0.1.0" => "budgeted_chunks.rs" {
        binding: stringify!(use app_components::budgeted_chunks::budgeted_chunks;),
        interface: "budgeted_chunks(weights: &[usize], budget: NonZeroUsize) -> Result<Vec<Range<usize>>, OversizedItem>",
        name: "Contiguous cost-budgeted batches",
        purpose: "Greedily split ordered inputs into maximal contiguous batches within total weight bound, rejecting individually oversized items.",
        assumption: "Common weight units; zero weights valid; all inputs checked before returning ranges.",
        example: "Group requests into payload-size-limited upload batches.",
        requires: &[],
        aliases: &["batch by cost", "byte limited batches", "weight partition", "budgeted chunk ranges"],
    }
    "backend.adaptive_batch_size@0.1.0" => "adaptive_batch_size.rs" {
        binding: stringify!(use app_components::adaptive_batch_size::AdaptiveBatchSize;),
        interface: "AdaptiveBatchSize::new(min, max, initial, increase_step), current(), record_success(), record_failure()",
        name: "Adaptive batch size",
        purpose: "Grow batch size additively on success and halve it on failure within bounds.",
        assumption: "Failure halves with integer division floored at the minimum.",
        example: "Tune bulk-write batches to what a store currently accepts.",
        requires: &[],
        aliases: &["adaptive batch size", "aimd batching", "batch tuning"],
    }
    "backend.quota_scheduler@0.1.0" => "quota_scheduler.rs" {
        binding: stringify!(use app_components::quota_scheduler::DrrScheduler;),
        interface: "DrrScheduler::new(quantum), register(queue, weight), next(queue_len, item_cost) -> Option<K>",
        name: "Deficit round-robin scheduler",
        purpose: "Serve weighted queues fairly by deficit counters carried between rounds.",
        assumption: "Empty queues lose their deficit. One item is served per call, deficits carry over.",
        example: "Share a link fairly between tenants with different weights.",
        requires: &[],
        aliases: &["deficit round robin", "quota scheduler", "weighted fair queueing"],
    }
}
