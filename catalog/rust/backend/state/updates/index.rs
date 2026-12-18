modules! {
    "backend.idempotency@0.1.0" => "idempotency.rs" {
        binding: stringify!(use app_components::idempotency::IdempotencyKeys;),
        interface: "IdempotencyKeys::new(capacity, max_key_bytes), claim(key), forget(key)",
        name: "Bounded idempotency keys",
        purpose: "Detect repeated requests with a capacity and a maximum key length.",
        assumption: "Process-local memory only. Forgetting a key permits reuse.",
        example: "Ignore a duplicate submission while its key is retained.",
        requires: &[],
        aliases: &[
            "deduplicate requests",
            "duplicate submission",
            "idempotency key",
        ],
    }
    "backend.progress@0.1.0" => "progress.rs" {
        binding: stringify!(use app_components::progress::Progress;),
        interface: "Progress::new(total), advance_to(completed)",
        name: "Monotonic progress",
        purpose: "Advance completed units toward a fixed total without regression or overshoot.",
        assumption: "One owner supplies absolute counts, not increments.",
        example: "Reject a progress report that moves a job backwards.",
        requires: &[],
        aliases: &["progress counter", "completed units", "reject regressions"],
    }
    "backend.revision_gate@0.1.0" => "revision_gate.rs" {
        binding: stringify!(use app_components::revision_gate::RevisionGate;),
        interface: "RevisionGate::new(revision, snapshot), apply(revision, snapshot)",
        name: "Snapshot revision gate",
        purpose: "Accept a newer snapshot and reject old or repeated revisions.",
        assumption: "Revisions must identify the same stream.",
        example: "Keep late replies from reverting the displayed job state.",
        requires: &[],
        aliases: &[
            "ignore stale updates",
            "optimistic version",
            "out of order snapshots",
        ],
    }
}
