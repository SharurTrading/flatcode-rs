modules! {
    "storage.event_projection@0.1.0" => "event_projection.rs" {
        binding: stringify!(use app_components::event_projection::EventProjection;),
        interface: "EventProjection<S>::new(state,cursor); apply_page(events: &[(u64,T)], reduce) -> Result<(), ProjectionError<E>>; state(); cursor()",
        name: "Staged event projection update",
        purpose: "Stage an entire contiguous page through a reducer and publish state with its cursor only after success.",
        assumption: "Initial checkpoint is caller-validated. Reducer is pure and avoids external side effects.",
        example: "Rebuild a materialized view from a page of ordered events.",
        requires: &[],
        aliases: &[
            "projection checkpoint",
            "materialized event view",
            "event reducer",
            "replay transaction",
        ],
    }
    "storage.projection_runner@0.1.0" => "projection_runner.rs" {
        binding: stringify!(use app_components::projection_runner::ProjectionRunner;),
        interface: "ProjectionRunner::new(trigger), run_available(store, max_events, now_tick, apply) -> RunReport, mark_snapshot(now), position()",
        name: "Bounded projection runner",
        purpose: "Apply event-store events in global order in bounded runs and report when a snapshot is due.",
        assumption: "Position is the last applied global position. Byte thresholds never fire; events record as zero bytes.",
        example: "Catch a read model up in bounded slices and checkpoint its position.",
        requires: &["storage.event_store@0.1.0", "storage.snapshot_trigger@0.1.0"],
        aliases: &["projection runner", "event replay runner", "read model driver"],
    }
    "storage.snapshotting_projection@0.1.0" => "snapshotting_projection.rs" {
        binding: stringify!(use app_components::snapshotting_projection::SnapshottingProjection;),
        interface: "SnapshottingProjection::new(state, trigger), run(store, max_events, now, evolve) -> ProjectionRun, latest_snapshot(), from_snapshot(state, position, trigger)",
        name: "Snapshotting projection",
        purpose: "Own projection state, replay store events in order, and snapshot on the trigger's schedule.",
        assumption: "Restoring starts a fresh projection at the snapshot position; earlier events are not replayed.",
        example: "Checkpoint a read model so restarts replay only the tail.",
        requires: &["storage.event_store@0.1.0", "storage.snapshot_trigger@0.1.0"],
        aliases: &["snapshotting projection", "projection checkpoint", "read model snapshot"],
    }
    "storage.durable_projection@0.1.0" => "durable_projection.rs" {
        binding: stringify!(use app_components::durable_projection::DurableProjection;),
        interface: "DurableProjection::open(dir, name, trigger, initial, encode_state, decode_state), run(store, max_events, now, evolve), state(), position()",
        name: "Durable snapshotting projection",
        purpose: "Persist projection snapshots atomically so restarts resume from snapshot plus tail.",
        assumption: "Snapshot bytes carry an eight-byte position prefix owned by this component. Corrupt snapshots fail open.",
        example: "Restart a read model without replaying full history.",
        requires: &["storage.snapshotting_projection@0.1.0", "storage.atomic_snapshot_store@0.1.0", "storage.event_store@0.1.0"],
        aliases: &["durable projection", "persistent read model", "projection snapshots"],
    }
}
