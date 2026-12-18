modules! {
    "backend.fair_queue@0.1.0" => "fair_queue.rs" {
        binding: stringify!(use app_components::fair_queue::FairQueue;),
        interface: "FairQueue::new(total, per_key), try_push(key, value), pop(), pop_matching(eligible), has_matching(eligible), len()",
        name: "Bounded per-key fair queue",
        purpose: "Preserve FIFO order per key while rotating eligible keys in round robin with explicit total and per-key admission rejection.",
        assumption: "Positive capacity bounds. Small comparable cloneable keys; eligibility is caller-defined. In-memory exclusive access.",
        example: "Service requests from several tenants without giving one key all queue turns.",
        requires: &[],
        aliases: &["round robin per key", "fair backlog", "per tenant queue", "keyed FIFO", "bounded fair scheduler"],
    }
    "backend.coalescing_queue@0.1.0" => "coalescing_queue.rs" {
        binding: stringify!(use app_components::coalescing_queue::CoalescingQueue;),
        interface: "CoalescingQueue::new(capacity), submit(key, value), pop(), cancel(&key)",
        name: "Bounded latest-value coalescing queue",
        purpose: "Keep at most one pending value per key and replace superseded work without losing original scheduling position.",
        assumption: "Positive distinct-key cap. In-memory pending work only; no active-task tracking.",
        example: "Coalesce repeated device refresh requests until dispatch.",
        requires: &[],
        aliases: &["coalesce pending jobs", "latest per key queue", "deduplicated work queue", "replace pending value"],
    }
    "backend.priority_queue@0.1.0" => "priority_queue.rs" {
        binding: stringify!(use app_components::priority_queue::PriorityQueue;),
        interface: "PriorityQueue::new(capacity), try_push(priority, item), next_priority(), pop()",
        name: "Bounded stable priority queue",
        purpose: "Dispatch lower priorities first, with FIFO tie-breaking and payload recovery on full admission.",
        assumption: "Positive capacity and ordered cloneable priorities. Strict priority may starve low-priority work.",
        example: "Prioritize interactive operations over queued maintenance requests.",
        requires: &[],
        aliases: &["bounded priority queue", "stable priority scheduling", "priority FIFO", "task priority"],
    }
    "backend.scheduled_queue@0.1.0" => "scheduled_queue.rs" {
        binding: stringify!(use app_components::scheduled_queue::ScheduledQueue;),
        interface: "ScheduledQueue::new(capacity), schedule(ready_at: u64, item), next_due(), pop_due(now: u64)",
        name: "Bounded delayed-work queue",
        purpose: "Dispatch items only when their absolute ready time arrives; preserve FIFO order at equal timestamps.",
        assumption: "One caller-supplied clock, inclusive ready times. Positive capacity.",
        example: "Schedule retry work for later without blocking until its deadline.",
        requires: &["backend.priority_queue@0.1.0"],
        aliases: &["delayed work queue", "scheduled jobs", "ready time queue", "deferred retry queue"],
    }
    "backend.weighted_queue@0.1.0" => "weighted_queue.rs" {
        binding: stringify!(use app_components::weighted_queue::WeightedQueue;),
        interface: "WeightedQueue::new(capacity), try_push(weight: NonZeroUsize, item), pop(), weight()",
        name: "Weight-bounded FIFO queue",
        purpose: "Limit total pending cost and distinguish permanent oversized rejection from temporary capacity pressure.",
        assumption: "All weights and capacity are positive and share a caller-defined unit.",
        example: "Bound queued payload bytes rather than item count.",
        requires: &[],
        aliases: &["weighted queue", "byte capacity queue", "cost based backpressure", "weight budget"],
    }
    "backend.deadline_queue@0.1.0" => "deadline_queue.rs" {
        binding: stringify!(use app_components::deadline_queue::DeadlineQueue;),
        interface: "DeadlineQueue::new(capacity), try_push(DeadlineItem { ready_at, expires_at, value }), pop(now) -> Option<DeadlineDispatch<T>>",
        name: "Bounded earliest-deadline queue",
        purpose: "Return expired work explicitly and otherwise dispatch the earliest deadline among ready jobs.",
        assumption: "One clock. Half-open nonempty eligibility windows; FIFO deadline ties.",
        example: "Dispatch time-sensitive tasks only before their expiration.",
        requires: &[],
        aliases: &["earliest deadline first", "expired queue items", "deadline work scheduler", "ready time expiration"],
    }
}
