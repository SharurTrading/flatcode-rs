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
    "backend.change_feed@0.1.0" => "change_feed.rs" {
        binding: stringify!(use app_components::change_feed::ChangeFeed;),
        interface: "ChangeFeed::new(capacity), publish(value) -> u64, read_since(cursor, max_entries) -> FeedBatch, latest_sequence()",
        name: "Bounded change feed",
        purpose: "Publish sequenced changes to a bounded ring and let readers resume from a cursor, flagging missed entries.",
        assumption: "Oldest entries are overwritten at capacity; lagged readers are told instead of silently skipping changes.",
        example: "Stream record changes to a projector that can fall behind safely.",
        requires: &[],
        aliases: &["change feed", "sequenced changes", "cursor feed", "change stream"],
    }
    "backend.feed_projector@0.1.0" => "feed_projector.rs" {
        binding: stringify!(use app_components::feed_projector::FeedProjector;),
        interface: "FeedProjector::new(), poll(feed, max_entries, apply) -> PollOutcome, resync(oldest_sequence), cursor()",
        name: "Change feed projector",
        purpose: "Apply change-feed entries in order from a cursor, refusing to skip entries lost to overwrite.",
        assumption: "A lagged poll applies nothing; the caller rebuilds state and resyncs before polling again.",
        example: "Keep a read model current from a bounded change feed safely.",
        requires: &["backend.change_feed@0.1.0"],
        aliases: &["feed projector", "change projection", "cursor projector"],
    }
    "backend.subscription_manager@0.1.0" => "subscription_manager.rs" {
        binding: stringify!(use app_components::subscription_manager::SubscriptionManager;),
        interface: "SubscriptionManager::subscribe(id), subscribe_latest(id, feed), poll(id, feed, max, apply), unsubscribe(&id), cursor_of(&id)",
        name: "Change-feed subscription manager",
        purpose: "Track one feed cursor per subscriber and poll each against a shared change feed.",
        assumption: "Starting at latest first drains retained history with a no-op pass. Lagged subscribers apply nothing.",
        example: "Fan record changes out to independent projectors.",
        requires: &["backend.change_feed@0.1.0", "backend.feed_projector@0.1.0"],
        aliases: &["subscription manager", "feed subscribers", "per-subscriber cursor"],
    }
    "backend.derived_view@0.1.0" => "derived_view.rs" {
        binding: stringify!(use app_components::derived_view::DerivedView;),
        interface: "DerivedView::new(), refresh(source_version, source, transform) -> bool, view(), invalidate()",
        name: "Version-gated derived view",
        purpose: "Cache a value transformed from a versioned source, rebuilding only when the version changes.",
        assumption: "The caller bumps the version whenever the source changes. The transform never runs while fresh.",
        example: "Recompute a summary only when records change.",
        requires: &[],
        aliases: &["derived view", "memoized projection", "versioned view"],
    }
}
