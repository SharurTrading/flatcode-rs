modules! {
    "backend.attempt_budget@0.1.0" => "attempt_budget.rs" {
        binding: stringify!(use app_components::attempt_budget::AttemptBudget;),
        interface: "AttemptBudget::new(maximum: NonZeroU64), begin(), exhausted(), used()",
        name: "Bounded delivery attempt counter",
        purpose: "Consume monotonically numbered dispatch attempts, including initial delivery, without wrapping or exceeding the configured maximum.",
        assumption: "Single message attempt budget; positive count bound; timing selected separately.",
        example: "Allow a message no more than three admitted dispatch attempts.",
        requires: &[],
        aliases: &["maximum delivery attempts", "attempt counter", "delivery retry cap", "attempt budget"],
    }
    "backend.dead_letter_queue@0.1.0" => "dead_letter_queue.rs" {
        binding: stringify!(use app_components::dead_letter_queue::DeadLetterQueue;),
        interface: "DeadLetterQueue::new(capacity), retain(letter), entries(), redrive(admit), pop()",
        name: "Bounded dead-letter retention and redrive",
        purpose: "Keep failed messages without silent eviction; restore the oldest letter when redrive admission rejects it.",
        assumption: "Single in-memory queue and positive cap. Callback must not panic and returns unchanged letter if rejected.",
        example: "Retain permanently failed deliveries for explicit reprocessing.",
        requires: &[],
        aliases: &["dead letter queue", "redrive failed message", "retain delivery failure", "dead letter retry"],
    }
    "backend.leased_delivery_queue@0.1.0" => "leased_delivery_queue.rs" {
        binding: stringify!(use app_components::leased_delivery_queue::LeasedDeliveryQueue;),
        interface: "LeasedDeliveryQueue::new(capacity, maximum_attempts), enqueue(due, value), claim(now, ttl), acknowledge(id, fence, now), retry(id, fence, now, next_due), take_exhausted(now)",
        name: "Leased bounded delivery retry queue",
        purpose: "Dispatch eligible retained messages, re-claim expired leases, reject stale acknowledgements and expose exhausted messages explicitly.",
        assumption: "Single owner, common nondecreasing clock, positive capacity and attempt cap. At-least-once semantics require recipient idempotency and external persistence for durability.",
        example: "Retry local queued events with processing leases and transfer exhausted payloads to dead-letter retention.",
        requires: &["backend.attempt_budget@0.1.0", "backend.fence_counter@0.1.0", "backend.lease_table@0.1.0"],
        aliases: &["leased outbox dispatch", "message redelivery", "lease based retries", "stale acknowledgement", "at least once dispatcher"],
    }
    "backend.ordered_emission@0.1.0" => "ordered_emission.rs" {
        binding: stringify!(use app_components::ordered_emission::OrderedEmission;),
        interface: "OrderedEmission::new(limit), reserve(), complete(ticket, value), cancel(ticket), pop()",
        name: "Bounded result reordering with explicit skipped positions",
        purpose: "Buffer out-of-order completions and emit only the earliest reserved result or explicit cancellation, rejecting duplicate and stale results.",
        assumption: "Positive bound includes pending and ready unconsumed slots. Single owner; cancellation is a visible ordered outcome.",
        example: "Run work concurrently but publish responses in request order.",
        requires: &["backend.fence_counter@0.1.0"],
        aliases: &["ordered completion buffer", "reorder results", "emit in issue order", "skip cancelled ticket"],
    }
    "backend.outbox_relay@0.1.0" => "outbox_relay.rs" {
        binding: stringify!(use app_components::outbox_relay::OutboxRelay;),
        interface: "OutboxRelay::new(max_attempts), enqueue(id, payload), lease_batch(max, now_tick, lease_ticks), ack(&id), nack(&id) -> NackOutcome, take_dead()",
        name: "Leased outbox relay",
        purpose: "Lease queued payloads in enqueue order with attempt counting, dead-lettering only on nack at the attempt limit.",
        assumption: "Caller supplies nondecreasing ticks. Lease expiry alone never dead-letters. Dead ids do not block re-enqueue.",
        example: "Relay transactional outbox rows to a broker with at-least-once delivery.",
        requires: &[],
        aliases: &["outbox relay", "leased outbox", "transactional outbox dispatch"],
    }
    "backend.inflight_window@0.1.0" => "inflight_window.rs" {
        binding: stringify!(use app_components::inflight_window::InflightWindow;),
        interface: "InflightWindow::new(capacity), try_send(key) -> Result<(), SendRejected<K>>, ack(&key), available(), in_flight()",
        name: "In-flight send window",
        purpose: "Bound unacknowledged sends, rejecting duplicates and fullness with the key returned.",
        assumption: "Each in-flight key is unique until acknowledged.",
        example: "Allow at most 32 unacknowledged requests per connection.",
        requires: &[],
        aliases: &["inflight window", "send window", "unacknowledged limit", "flow-control window"],
    }
    "backend.retrying_dispatcher@0.1.0" => "retrying_dispatcher.rs" {
        binding: stringify!(use app_components::retrying_dispatcher::RetryingDispatcher;),
        interface: "RetryingDispatcher::new(max_attempts, dead_letter_capacity), dispatch(item, send) -> DispatchOutcome<T, E>, pop_dead_letter()",
        name: "Retrying dispatcher with dead letters",
        purpose: "Retry each send up to a bound, then park the item as a dead letter or hand it back when parking is full.",
        assumption: "Retries are immediate; backoff timing belongs to the caller. The final error is kept with the dead letter.",
        example: "Send an email up to three times, then park it for operator review.",
        requires: &["backend.dead_letter_queue@0.1.0"],
        aliases: &["retrying dispatcher", "retry then dead-letter", "bounded redelivery"],
    }
    "backend.batch_dispatcher@0.1.0" => "batch_dispatcher.rs" {
        binding: stringify!(use app_components::batch_dispatcher::BatchDispatcher;),
        interface: "BatchDispatcher::new(max_items, max_age_ticks), offer(item, now_tick, send), poll(now_tick, send)",
        name: "Batching dispatcher",
        purpose: "Flush buffered items to a sender by size or age, returning failed batches to the caller.",
        assumption: "Failed batches are not rebuffered; the returned batch is the caller's to retry.",
        example: "Send telemetry in batches without losing a failed batch silently.",
        requires: &["backend.batch_buffer@0.1.0"],
        aliases: &["batch dispatcher", "batched send", "flush batches"],
    }
    "backend.outbox_dispatcher@0.1.0" => "outbox_dispatcher.rs" {
        binding: stringify!(use app_components::outbox_dispatcher::OutboxDispatcher;),
        interface: "OutboxDispatcher::new(max_attempts), enqueue(id, payload), dispatch_cycle(batch_size, now_tick, lease_ticks, send) -> DispatchReport",
        name: "Outbox dispatch cycle",
        purpose: "Lease one outbox batch, send each entry, and ack or nack it into retry or dead state.",
        assumption: "One leased batch per cycle. Send errors nack; dead-lettering follows the relay attempt limit.",
        example: "Pump a transactional outbox toward a broker in bounded cycles.",
        requires: &["backend.outbox_relay@0.1.0"],
        aliases: &["outbox dispatcher", "outbox pump", "relay cycle"],
    }
    "backend.deadline_dispatcher@0.1.0" => "deadline_dispatcher.rs" {
        binding: stringify!(use app_components::deadline_dispatcher::DeadlineDispatcher;),
        interface: "DeadlineDispatcher::new(window_capacity), try_dispatch(key, budget, now_tick), ack(&key), available()",
        name: "Deadline-aware dispatcher",
        purpose: "Refuse dispatch when the request budget expired or the in-flight window is full.",
        assumption: "Expiry is checked first, so dead work never consumes a window slot.",
        example: "Stop sending work whose client already timed out.",
        requires: &["backend.inflight_window@0.1.0", "runtime.deadline_budget@0.1.0"],
        aliases: &["deadline dispatcher", "budget-aware dispatch", "expired work rejection"],
    }
    "backend.scheduled_dispatcher@0.1.0" => "scheduled_dispatcher.rs" {
        binding: stringify!(use app_components::scheduled_dispatcher::ScheduledDispatcher;),
        interface: "ScheduledDispatcher::new(first_delay, max_delay, deadline), submit(key, item, failed_at), dispatch_due(now, send) -> DueReport, take_exhausted()",
        name: "Scheduled retry dispatcher",
        purpose: "Send due retry-queue items and reschedule or exhaust the failures.",
        assumption: "Due items are collected before sending so outcomes apply after each send completes.",
        example: "Pump due redeliveries each tick.",
        requires: &["backend.retry_queue@0.1.0"],
        aliases: &["scheduled dispatcher", "retry pump", "due dispatch"],
    }
}
