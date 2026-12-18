modules! {
    "backend.admission_tracker@0.1.0" => "admission_tracker.rs" {
        binding: stringify!(use app_components::admission_tracker::AdmissionTracker;),
        interface: "AdmissionTracker::new(capacity), admit(), drain(), complete(ticket), abort(), phase()",
        name: "Bounded admission and drain tracker",
        purpose: "Close admission without losing active tickets, mark drained only after each accepted ticket completes and return abandoned tickets on abort.",
        assumption: "Single ownership; positive active-work cap. Caller performs actual cancellation and cleanup.",
        example: "Track accepted work for a graceful shutdown that cannot count duplicate completions.",
        requires: &["backend.fence_counter@0.1.0"],
        aliases: &["drain tracker", "graceful lifecycle state", "shutdown admission gate", "in flight completion tracker"],
    }
    "backend.correlation_table@0.1.0" => "correlation_table.rs" {
        binding: stringify!(use app_components::correlation_table::CorrelationTable;),
        interface: "CorrelationTable::new(capacity), register(context), resolve(id, result), cancel(id)",
        name: "Bounded one-time request correlation",
        purpose: "Register unique request contexts, match out-of-order results once and preserve unknown result payloads.",
        assumption: "One in-memory table; IDs not reused within its lifetime. Caller handles expired contexts.",
        example: "Match protocol responses to pending requests even if completions arrive out of order.",
        requires: &["backend.fence_counter@0.1.0"],
        aliases: &["request correlation", "pending request map", "idempotent result correlation", "match response IDs"],
    }
    "backend.coalescing_work@0.1.0" => "coalescing_work.rs" {
        binding: stringify!(use app_components::coalescing_work::CoalescingWork;),
        interface: "CoalescingWork::new(capacity), submit(key, value), dispatch(), complete(&key, fence)",
        name: "Keyed active and superseding work coalescer",
        purpose: "Keep one active job per key plus at most one newer pending input, using attempt fences for completion and FIFO ready keys.",
        assumption: "Positive distinct-key cap; single owner. Worker completion must identify its issued generation.",
        example: "When a resource changes during refresh, process only its latest follow-up input.",
        requires: &["backend.fence_counter@0.1.0"],
        aliases: &["coalesce active jobs", "latest pending work", "coalescing per key", "dirty while running"],
    }
}
