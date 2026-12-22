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
    "backend.drain_coordinator@0.1.0" => "drain_coordinator.rs" {
        binding: stringify!(use app_components::drain_coordinator::DrainCoordinator;),
        interface: "DrainCoordinator::try_enter() -> Option<DrainPermit>, exit(permit), begin_drain(), is_drained(), close(), in_flight(), state()",
        name: "Graceful drain coordinator",
        purpose: "Stop admitting new work, wait for in-flight permits to exit, then close.",
        assumption: "Callers exit each permit exactly once; unknown or duplicate exits return false.",
        example: "Drain a service on shutdown and close only once handlers finish.",
        requires: &[],
        aliases: &["graceful drain", "shutdown coordinator", "in-flight tracker", "connection draining"],
    }
    "backend.dependency_readiness@0.1.0" => "dependency_readiness.rs" {
        binding: stringify!(use app_components::dependency_readiness::DependencyReadiness;),
        interface: "DependencyReadiness::require(key), report_ready(&key) -> ReadyReport, report_unready(&key), is_ready(), unready()",
        name: "Dependency readiness gate",
        purpose: "Open only when every required dependency has reported ready, and close when one reports unready.",
        assumption: "An empty requirement set is never ready. Readiness is explicit caller reporting, not probing.",
        example: "Refuse traffic until database, cache, and queue all report ready.",
        requires: &[],
        aliases: &["dependency readiness", "readiness gate", "startup dependencies"],
    }
    "backend.generation_guard@0.1.0" => "generation_guard.rs" {
        binding: stringify!(use app_components::generation_guard::GenerationGuard;),
        interface: "GenerationGuard::new(), begin() -> Generation, current() -> Generation, is_current(token) -> bool",
        name: "Generation guard",
        purpose: "Invalidate earlier work tokens whenever a newer generation begins.",
        assumption: "Beginning a generation invalidates every earlier token. The counter saturates.",
        example: "Ignore search results that belong to an older keystroke.",
        requires: &[],
        aliases: &["generation token", "stale result rejection", "epoch guard"],
    }
    "backend.service_lifecycle@0.1.0" => "service_lifecycle.rs" {
        binding: stringify!(use app_components::service_lifecycle::ServiceLifecycle;),
        interface: "ServiceLifecycle::begin_start(), start_succeeded(), begin_stop(), stop_succeeded(), fail(), reset(), state(), history()",
        name: "Service lifecycle states",
        purpose: "Move a service through named start, run, stop, and failure states, rejecting illegal moves.",
        assumption: "History records every entered state for the service's lifetime.",
        example: "Guard service start and shutdown sequencing.",
        requires: &[],
        aliases: &["service lifecycle", "lifecycle states", "start stop states"],
    }
    "backend.startup_readiness_gate@0.1.0" => "startup_readiness_gate.rs" {
        binding: stringify!(use app_components::startup_readiness_gate::StartupReadinessGate;),
        interface: "StartupReadinessGate::new(), require(key), begin_start(), report_ready(&key) -> GateReport, state(), fail_start()",
        name: "Startup readiness gate",
        purpose: "Move a service from starting to running exactly when its dependencies report ready.",
        assumption: "Losing readiness while running is reported, not acted on; stopping stays the caller's decision.",
        example: "Open traffic only after database and cache report ready.",
        requires: &["backend.dependency_readiness@0.1.0", "backend.service_lifecycle@0.1.0"],
        aliases: &["startup gate", "readiness lifecycle", "start when ready"],
    }
}
